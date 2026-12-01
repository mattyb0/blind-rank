//! This device's place in a room: hosting one (running the engine) or a guest in someone
//! else's (relaying actions and views over iroh). The UI only sees `View` JSON either way.
//!
//! Player ids are iroh `EndpointId`s, which QUIC authenticates, so a guest can't act as
//! someone else and keeps their board when they reconnect.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use blind_rank_engine::rng::Rng;
use blind_rank_engine::{Action, Effect, Room, Settings};
use iroh::endpoint::{Connection, presets};
use iroh::protocol::{AcceptError, ProtocolHandler, Router};
use iroh::{Endpoint, EndpointAddr, EndpointId, RelayMode, SecretKey};
use serde_json::Value;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

use crate::config::*;
use crate::net::*;

/// Where room updates go (the UI, or a test).
pub trait Sink: Send + Sync + 'static {
    /// `None` means this device is no longer in a room.
    fn view(&self, view: Option<Value>);
    fn error(&self, message: String);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Network {
    /// n0's public relays and address lookup: works across the internet and through NAT.
    Public,
    /// Loopback only, no relays. For tests.
    #[cfg_attr(not(test), allow(dead_code))]
    LocalOnly,
}

#[derive(Clone)]
pub struct Session(Arc<Inner>);

struct Inner {
    mode: Mutex<Mode>,
    sink: Arc<dyn Sink>,
    key: SecretKey,
    network: Network,
    router: tokio::sync::OnceCell<Router>,
    next_conn: AtomicU64,
}

enum Mode {
    Idle,
    Host(Host),
    Guest(Guest),
}

struct Host {
    room: Room,
    me: String,
    peers: HashMap<String, Peer>,
}

struct Peer {
    /// Tells a stale connection's cleanup apart from a newer reconnect.
    conn_id: u64,
    tx: UnboundedSender<ToGuest>,
}

struct Guest {
    conn_id: u64,
    tx: UnboundedSender<ToHost>,
    last_view: Option<Value>,
}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn json<T: serde::Serialize>(v: &T) -> Value {
    serde_json::to_value(v).expect("views serialize")
}

fn room_code(rng: &mut Rng) -> String {
    (0..ROOM_CODE_LEN)
        .map(|_| ROOM_CODE_ALPHABET[rng.below(ROOM_CODE_ALPHABET.len() as u64) as usize] as char)
        .collect()
}

impl Session {
    pub fn new(sink: Arc<dyn Sink>, key: SecretKey, network: Network) -> Self {
        Self(Arc::new(Inner {
            mode: Mutex::new(Mode::Idle),
            sink,
            key,
            network,
            router: tokio::sync::OnceCell::new(),
            next_conn: AtomicU64::new(0),
        }))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Mode> {
        self.0.mode.lock().expect("session lock")
    }

    /// The iroh endpoint, started on first use. It also accepts guests while we host.
    async fn router(&self) -> Result<&Router, String> {
        self.0
            .router
            .get_or_try_init(|| async {
                let builder = match self.0.network {
                    Network::Public => Endpoint::builder(presets::N0),
                    Network::LocalOnly => Endpoint::builder(presets::Minimal)
                        .relay_mode(RelayMode::Disabled)
                        .bind_addr(SocketAddr::from(([127, 0, 0, 1], 0)))
                        .map_err(|e| e.to_string())?,
                };
                let endpoint = builder
                    .secret_key(self.0.key.clone())
                    .bind()
                    .await
                    .map_err(|e| format!("Couldn't start networking: {e}"))?;
                Ok::<_, String>(Router::builder(endpoint).accept(ALPN, Accept(self.clone())).spawn())
            })
            .await
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub async fn endpoint_addr(&self) -> Result<EndpointAddr, String> {
        Ok(self.router().await?.endpoint().addr())
    }

    /// What guests paste to join: this device's EndpointId.
    pub async fn ticket(&self) -> Result<String, String> {
        Ok(self.router().await?.endpoint().id().to_string())
    }

    pub async fn host(&self, name: &str) -> Result<Value, String> {
        let me = self.ticket().await?;
        let mut rng = Rng::new(getrandom::u64().unwrap_or_else(|_| now_ms()));
        let room = Room::new(room_code(&mut rng), me.clone(), name, Settings::default(), rng.next_u64());
        let view = json(&room.view(&me, now_ms()));
        let mut mode = self.lock();
        self.leave_current(&mut mode);
        *mode = Mode::Host(Host { room, me, peers: HashMap::new() });
        Ok(view)
    }

    pub async fn join(&self, ticket: &str, name: &str) -> Result<Value, String> {
        let id: EndpointId = ticket.trim().parse().map_err(|_| "That room ticket doesn't look right.")?;
        self.join_addr(id.into(), name).await
    }

    pub async fn join_addr(&self, addr: EndpointAddr, name: &str) -> Result<Value, String> {
        let endpoint = self.router().await?.endpoint().clone();
        if addr.id == endpoint.id() {
            return Err("That's your own room.".into());
        }
        let conn = tokio::time::timeout(JOIN_TIMEOUT, endpoint.connect(addr, ALPN))
            .await
            .map_err(|_| "Couldn't reach that room. Is the host still open?")?
            .map_err(|e| format!("Couldn't reach that room: {e}"))?;
        let (mut send, mut recv) = conn.open_bi().await.map_err(|e| e.to_string())?;
        write_frame(&mut send, &ToHost::Hello { name: name.to_string() }).await?;
        let first = tokio::time::timeout(JOIN_TIMEOUT, read_frame::<_, ToGuest>(&mut recv)).await;
        let view = match first {
            Ok(Ok(ToGuest::View { view })) => view,
            Ok(Ok(ToGuest::Error { message })) => return Err(message),
            _ => return Err("The host didn't answer.".into()),
        };

        let conn_id = self.0.next_conn.fetch_add(1, Ordering::Relaxed);
        let (tx, mut rx) = unbounded_channel::<ToHost>();
        {
            let mut mode = self.lock();
            self.leave_current(&mut mode);
            *mode = Mode::Guest(Guest { conn_id, tx, last_view: Some(view.clone()) });
        }

        // Writer: our actions to the host. Ends when we leave (the sender is dropped).
        let writer_conn = conn.clone();
        tokio::spawn(async move {
            while let Some(msg) = rx.recv().await {
                if write_frame(&mut send, &msg).await.is_err() {
                    break;
                }
            }
            let _ = send.finish();
            // Give a final "leave" time to arrive before closing.
            let _ = tokio::time::timeout(LEAVE_FLUSH, send.stopped()).await;
            writer_conn.close(0u32.into(), b"bye");
        });

        // Reader: views and notices from the host.
        let this = self.clone();
        tokio::spawn(async move {
            let ended = loop {
                match read_frame::<_, ToGuest>(&mut recv).await {
                    Ok(ToGuest::View { view }) => {
                        if let Mode::Guest(g) = &mut *this.lock()
                            && g.conn_id == conn_id
                        {
                            g.last_view = Some(view.clone());
                            this.0.sink.view(Some(view));
                        }
                    }
                    Ok(ToGuest::Error { message }) => this.0.sink.error(message),
                    Ok(ToGuest::Kicked) => break "The host removed you from the room.",
                    Ok(ToGuest::Closed) => break "The host closed the room.",
                    Err(_) => break "Lost the connection to the host.",
                }
            };
            let mut mode = this.lock();
            if matches!(&*mode, Mode::Guest(g) if g.conn_id == conn_id) {
                *mode = Mode::Idle;
                this.0.sink.view(None);
                this.0.sink.error(ended.into());
            }
        });
        Ok(view)
    }

    /// The current view, for a UI that just loaded.
    pub fn view(&self) -> Option<Value> {
        match &*self.lock() {
            Mode::Idle => None,
            Mode::Host(h) => Some(json(&h.room.view(&h.me, now_ms()))),
            Mode::Guest(g) => g.last_view.clone(),
        }
    }

    /// An action from this device's player. Returns the new view (`None` once out of the room).
    /// As a guest the update arrives later through the sink; this returns the last view.
    pub fn act(&self, action: Value) -> Result<Option<Value>, String> {
        let mut mode = self.lock();
        match &mut *mode {
            Mode::Idle => Err("You're not in a room.".into()),
            Mode::Guest(g) => {
                let leaving = action.get("type").and_then(Value::as_str) == Some("leave");
                let _ = g.tx.send(ToHost::Act { action });
                if leaving {
                    *mode = Mode::Idle; // drops the sender, so the writer flushes and closes
                    return Ok(None);
                }
                Ok(g.last_view.clone())
            }
            Mode::Host(h) => {
                let action: Action = serde_json::from_value(action).map_err(|_| "Unknown action.")?;
                if matches!(action, Action::Leave) {
                    // This machine runs the game, so the room ends with it.
                    self.leave_current(&mut mode);
                    *mode = Mode::Idle;
                    return Ok(None);
                }
                let me = h.me.clone();
                let effect = h.room.act(&me, action, now_ms()).map_err(|e| e.0)?;
                self.apply(h, effect);
                self.broadcast(h);
                Ok(Some(json(&h.room.view(&h.me, now_ms()))))
            }
        }
    }

    /// Run room deadlines. Call often (see `TICK_INTERVAL`).
    pub fn tick(&self) {
        if let Mode::Host(h) = &mut *self.lock()
            && h.room.tick(now_ms())
        {
            self.broadcast(h);
        }
    }

    fn apply(&self, h: &mut Host, effect: Effect) {
        if let Effect::Kicked(target) = effect
            && let Some(peer) = h.peers.remove(&target)
        {
            let _ = peer.tx.send(ToGuest::Kicked);
        }
    }

    fn broadcast(&self, h: &Host) {
        let now = now_ms();
        self.0.sink.view(Some(json(&h.room.view(&h.me, now))));
        for (pid, peer) in &h.peers {
            let _ = peer.tx.send(ToGuest::View { view: json(&h.room.view(pid, now)) });
        }
    }

    /// Tell everyone the current room is over for us.
    fn leave_current(&self, mode: &mut Mode) {
        match std::mem::replace(mode, Mode::Idle) {
            Mode::Host(h) => {
                for peer in h.peers.values() {
                    let _ = peer.tx.send(ToGuest::Closed);
                }
            }
            Mode::Guest(g) => {
                let _ = g.tx.send(ToHost::Act { action: serde_json::json!({ "type": "leave" }) });
            }
            Mode::Idle => {}
        }
    }

    /// One guest's connection, for as long as it lasts.
    async fn serve_guest(&self, conn: Connection) {
        let pid = conn.remote_id().to_string();
        let Ok((mut send, mut recv)) = conn.accept_bi().await else { return };
        let Ok(ToHost::Hello { name }) = read_frame::<_, ToHost>(&mut recv).await else { return };

        let conn_id = self.0.next_conn.fetch_add(1, Ordering::Relaxed);
        let (tx, mut rx) = unbounded_channel::<ToGuest>();
        let admitted = match &mut *self.lock() {
            Mode::Host(h) => {
                let joined = if h.room.player(&pid).is_some() {
                    h.room.set_online(&pid, true);
                    Ok(())
                } else {
                    h.room.join(pid.clone(), &name).map_err(|e| e.0)
                };
                if joined.is_ok() {
                    h.peers.insert(pid.clone(), Peer { conn_id, tx });
                    self.broadcast(h);
                }
                joined
            }
            _ => Err("That room has closed.".into()),
        };
        if let Err(message) = admitted {
            let _ = write_frame(&mut send, &ToGuest::Error { message }).await;
            let _ = send.finish();
            let _ = tokio::time::timeout(LEAVE_FLUSH, conn.closed()).await;
            return;
        }

        let writer = tokio::spawn(async move {
            while let Some(msg) = rx.recv().await {
                let last = matches!(msg, ToGuest::Kicked | ToGuest::Closed);
                if write_frame(&mut send, &msg).await.is_err() || last {
                    break;
                }
            }
            let _ = send.finish();
        });

        while let Ok(msg) = read_frame::<_, ToHost>(&mut recv).await {
            if let ToHost::Act { action } = msg {
                self.guest_act(&pid, action);
            }
        }

        if let Mode::Host(h) = &mut *self.lock()
            && h.peers.get(&pid).is_some_and(|p| p.conn_id == conn_id)
        {
            h.peers.remove(&pid);
            h.room.set_online(&pid, false);
            self.broadcast(h);
        }
        let _ = tokio::time::timeout(LEAVE_FLUSH, writer).await;
    }

    fn guest_act(&self, pid: &str, action: Value) {
        let Mode::Host(h) = &mut *self.lock() else { return };
        let reply_err = |h: &Host, message: String| {
            if let Some(peer) = h.peers.get(pid) {
                let _ = peer.tx.send(ToGuest::Error { message });
            }
        };
        let Ok(action) = serde_json::from_value::<Action>(action) else {
            return reply_err(h, "Unknown action.".into());
        };
        let leaving = matches!(action, Action::Leave);
        match h.room.act(pid, action, now_ms()) {
            Ok(effect) => {
                self.apply(h, effect);
                if leaving {
                    h.peers.remove(pid);
                }
                self.broadcast(h);
            }
            Err(e) => reply_err(h, e.0),
        }
    }
}

#[derive(Clone)]
struct Accept(Session);

impl std::fmt::Debug for Accept {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Accept")
    }
}

impl ProtocolHandler for Accept {
    async fn accept(&self, connection: Connection) -> Result<(), AcceptError> {
        self.0.serve_guest(connection).await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::time::Duration;
    use tokio::sync::mpsc::UnboundedReceiver;

    /// Long enough for loopback QUIC, short enough to fail fast.
    const WAIT: Duration = Duration::from_secs(10);

    enum Event {
        View(Option<Value>),
        Error(String),
    }

    struct TestSink(UnboundedSender<Event>);

    impl Sink for TestSink {
        fn view(&self, view: Option<Value>) {
            let _ = self.0.send(Event::View(view));
        }
        fn error(&self, message: String) {
            let _ = self.0.send(Event::Error(message));
        }
    }

    fn session() -> (Session, UnboundedReceiver<Event>) {
        let (tx, rx) = unbounded_channel();
        (Session::new(Arc::new(TestSink(tx)), SecretKey::generate(), Network::LocalOnly), rx)
    }

    /// Wait for a view matching `pred` (skipping others).
    async fn view_where(rx: &mut UnboundedReceiver<Event>, pred: impl Fn(&Value) -> bool) -> Value {
        tokio::time::timeout(WAIT, async {
            loop {
                match rx.recv().await.expect("sink open") {
                    Event::View(Some(v)) if pred(&v) => return v,
                    _ => {}
                }
            }
        })
        .await
        .expect("timed out waiting for view")
    }

    fn demo_tracks() -> Value {
        json!((0..5).map(|i| json!({ "uri": format!("demo:{i}"), "name": format!("Song {i}"), "dur": 200000 })).collect::<Vec<_>>())
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn guest_joins_plays_and_gets_kicked() {
        let (host, mut host_rx) = session();
        let (guest, mut guest_rx) = session();

        host.host("Hosty").await.unwrap();
        let addr = host.endpoint_addr().await.unwrap();
        let first = guest.join_addr(addr, "Guesty").await.unwrap();
        assert_eq!(first["players"].as_array().unwrap().len(), 2);
        let guest_id = first["you"].as_str().unwrap().to_string();
        view_where(&mut host_rx, |v| v["players"].as_array().unwrap().len() == 2).await;

        // Guests can't run the game.
        guest.act(json!({ "type": "start" })).unwrap();
        tokio::time::timeout(WAIT, async {
            loop {
                if let Some(Event::Error(m)) = guest_rx.recv().await {
                    assert!(m.contains("host"), "{m}");
                    break;
                }
            }
        })
        .await
        .expect("guest should get an error");

        host.act(json!({ "type": "settings", "settings": { "count": 3 } })).unwrap();
        host.act(json!({ "type": "playlist", "name": "Demo", "tracks": demo_tracks() })).unwrap();
        host.act(json!({ "type": "start" })).unwrap();
        view_where(&mut guest_rx, |v| v["phase"] == "playing").await;

        // The guest's placement reaches the host.
        guest.act(json!({ "type": "place", "slot": 1 })).unwrap();
        view_where(&mut host_rx, |v| {
            v["players"].as_array().unwrap().iter().any(|p| p["id"] == guest_id.as_str() && p["placed"] == true)
        })
        .await;
        // Boards stay hidden from the guest in the first half.
        let gv = view_where(&mut guest_rx, |_| true).await;
        let host_entry = gv["players"].as_array().unwrap().iter().find(|p| p["id"] != guest_id.as_str()).unwrap().clone();
        assert!(host_entry["slots"].is_null());

        host.act(json!({ "type": "kick", "target": guest_id })).unwrap();
        tokio::time::timeout(WAIT, async {
            loop {
                if let Some(Event::View(None)) = guest_rx.recv().await {
                    break;
                }
            }
        })
        .await
        .expect("guest should leave the room");
        assert!(guest.view().is_none());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn joining_a_full_or_closed_room_fails() {
        let (host, _host_rx) = session();
        let (guest, _guest_rx) = session();
        host.host("Hosty").await.unwrap();
        let addr = host.endpoint_addr().await.unwrap();
        host.act(json!({ "type": "leave" })).unwrap();
        let err = guest.join_addr(addr, "Guesty").await.unwrap_err();
        assert!(err.contains("closed"), "{err}");
    }
}
