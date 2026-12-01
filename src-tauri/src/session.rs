//! This device's place in a room. The UI only sees `View` JSON, whichever way the room runs:
//!
//! - **Hosting peer to peer**: this machine runs the room (`RoomHost`) and guests reach it
//!   over iroh (`p2p.rs`).
//! - **A player in someone else's room**: reached over iroh, or on a server (`ws.rs`).
//!   Rooms created on a server are this too, because the server runs the engine.
//!
//! Every connection is a `Link`, so everything below is the same for both transports.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use blind_rank_engine::rng::Rng;
use blind_rank_engine::{Room, Settings};
use blind_rank_rooms::config::ROOM_CODE_LEN;
use blind_rank_rooms::protocol::is_leave;
use blind_rank_rooms::{GuestLink, HostSlot, RoomHost, ToGuest, ToHost, normalize_code, now_ms, room_code};
use iroh::protocol::Router;
use iroh::{Endpoint, EndpointAddr, SecretKey};
use serde_json::Value;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

use crate::config::*;
use crate::p2p::{self, Accept, Network, room_key};
use crate::ws;

/// Where room updates go (the UI, or a test).
pub trait Sink: Send + Sync + 'static {
    /// `None` means this device is no longer in a room.
    fn view(&self, view: Option<Value>);
    fn error(&self, message: String);
}

/// Where a room runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Via {
    /// On the host's machine, reached over iroh.
    P2p,
    /// On a server, e.g. `https://blindrank.example.com`.
    Server(String),
}

impl Via {
    pub fn from_option(server: Option<String>) -> Self {
        match server.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
            Some(s) => Via::Server(s),
            None => Via::P2p,
        }
    }
}

#[derive(Clone)]
pub struct Session(Arc<Inner>);

struct Inner {
    mode: Mutex<Mode>,
    sink: Arc<dyn Sink>,
    /// This device's identity, used when joining other rooms over iroh.
    key: SecretKey,
    /// This device's identity on servers. Derived from `key`, so it survives restarts.
    token: String,
    network: Network,
    device: tokio::sync::OnceCell<Endpoint>,
    next_conn: AtomicU64,
}

enum Mode {
    Idle,
    Host(Hosted),
    Guest(Guest),
}

struct Hosted {
    host: RoomHost,
    me: String,
    /// Accepts guests on the room's code-derived key. Shut down when the room ends.
    router: Router,
}

struct Guest {
    /// Tells this connection's cleanup apart from a later one's.
    conn_id: u64,
    tx: UnboundedSender<ToHost>,
    last_view: Option<Value>,
}

/// This device's server token: a secret only it can make, from its iroh key.
fn server_token(key: &SecretKey) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(SERVER_TOKEN_CONTEXT.as_bytes());
    hasher.update(key.to_bytes());
    hasher.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

impl Session {
    pub fn new(sink: Arc<dyn Sink>, key: SecretKey, network: Network) -> Self {
        let token = server_token(&key);
        Self(Arc::new(Inner {
            mode: Mutex::new(Mode::Idle),
            sink,
            key,
            token,
            network,
            device: tokio::sync::OnceCell::new(),
            next_conn: AtomicU64::new(0),
        }))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Mode> {
        self.0.mode.lock().expect("session lock")
    }

    /// This device's endpoint, for joining rooms. Started on first use.
    async fn device(&self) -> Result<&Endpoint, String> {
        self.0.device.get_or_try_init(|| p2p::bind(self.0.network, self.0.key.clone())).await
    }

    /// The hosted room's address, for tests that can't use DNS lookup.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn room_addr(&self) -> Option<EndpointAddr> {
        match &*self.lock() {
            Mode::Host(h) => Some(h.router.endpoint().addr()),
            _ => None,
        }
    }

    /// Start a room and return its first view.
    pub async fn host(&self, name: &str, via: Via) -> Result<Value, String> {
        match via {
            Via::P2p => self.host_p2p(name).await,
            Via::Server(server) => {
                let first = ToHost::Create { name: name.to_string(), token: self.0.token.clone() };
                self.attach(ws::connect(&server, first).await?).await
            }
        }
    }

    async fn host_p2p(&self, name: &str) -> Result<Value, String> {
        let mut rng = Rng::new(getrandom::u64().unwrap_or_else(|_| now_ms()));
        let code = room_code(&mut rng);
        let endpoint = p2p::bind(self.0.network, room_key(&code)).await?;
        if self.0.network == Network::Public {
            // Reach a relay first, so the room is findable by the time someone types the code.
            let _ = tokio::time::timeout(HOST_ONLINE_TIMEOUT, endpoint.online()).await;
        }
        let me = endpoint.id().to_string();
        let slot = RoomSlot { session: self.clone(), code: code.clone() };
        let router = Router::builder(endpoint).accept(p2p::ALPN, Accept(slot)).spawn();
        let mut host = RoomHost::new(Room::new(code, me.clone(), name, Settings::default(), rng.next_u64()));

        // This device's own player is linked like any other, straight to the UI.
        let (tx, mut rx) = unbounded_channel::<ToGuest>();
        host.connect(&me, name, tx, now_ms())?;
        let sink = self.0.sink.clone();
        tokio::spawn(async move {
            while let Some(msg) = rx.recv().await {
                match msg {
                    ToGuest::View { view } => sink.view(Some(view)),
                    ToGuest::Error { message } => sink.error(message),
                    // Only sent when we end the room ourselves; `act` already told the UI.
                    ToGuest::Kicked | ToGuest::Closed => {}
                }
            }
        });

        let view = host.view(&me, now_ms());
        let mut mode = self.lock();
        self.leave_current(&mut mode);
        *mode = Mode::Host(Hosted { host, me, router });
        Ok(view)
    }

    pub async fn join(&self, code: &str, name: &str, via: Via) -> Result<Value, String> {
        let code = normalize_code(code).ok_or(format!("Room codes are {ROOM_CODE_LEN} letters."))?;
        match via {
            Via::P2p => {
                if matches!(&*self.lock(), Mode::Host(h) if h.host.code() == code) {
                    return Err("That's your own room.".into());
                }
                self.join_addr(room_key(&code).public().into(), name).await
            }
            Via::Server(server) => {
                let hello = ToHost::Hello { name: name.to_string(), code: Some(code), token: Some(self.0.token.clone()) };
                self.attach(ws::connect(&server, hello).await?).await
            }
        }
    }

    pub async fn join_addr(&self, addr: EndpointAddr, name: &str) -> Result<Value, String> {
        let endpoint = self.device().await?.clone();
        self.attach(p2p::connect(&endpoint, addr, name).await?).await
    }

    /// Wait for the host's first reply on a fresh link, then follow the room through it.
    async fn attach(&self, link: GuestLink) -> Result<Value, String> {
        let GuestLink { tx, mut rx } = link;
        let view = match tokio::time::timeout(JOIN_TIMEOUT, rx.recv()).await {
            Ok(Some(ToGuest::View { view })) => view,
            Ok(Some(ToGuest::Error { message })) => return Err(message),
            _ => return Err("The host didn't answer.".into()),
        };

        let conn_id = self.0.next_conn.fetch_add(1, Ordering::Relaxed);
        {
            let mut mode = self.lock();
            self.leave_current(&mut mode);
            *mode = Mode::Guest(Guest { conn_id, tx, last_view: Some(view.clone()) });
        }

        let this = self.clone();
        tokio::spawn(async move {
            let ended = loop {
                match rx.recv().await {
                    Some(ToGuest::View { view }) => {
                        if let Mode::Guest(g) = &mut *this.lock()
                            && g.conn_id == conn_id
                        {
                            g.last_view = Some(view.clone());
                            this.0.sink.view(Some(view));
                        }
                    }
                    Some(ToGuest::Error { message }) => this.0.sink.error(message),
                    Some(ToGuest::Kicked) => break "The host removed you from the room.",
                    Some(ToGuest::Closed) => break "The host closed the room.",
                    None => break "Lost the connection to the host.",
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
            Mode::Host(h) => Some(h.host.view(&h.me, now_ms())),
            Mode::Guest(g) => g.last_view.clone(),
        }
    }

    /// An action from this device's player. Returns the new view (`None` once out of the room).
    /// As a guest the update arrives later through the sink; this returns the last view.
    pub fn act(&self, action: Value) -> Result<Option<Value>, String> {
        let mut mode = self.lock();
        if matches!(&*mode, Mode::Host(_)) && is_leave(&action) {
            // This machine runs the game, so the room ends with it.
            self.leave_current(&mut mode);
            return Ok(None);
        }
        match &mut *mode {
            Mode::Idle => Err("You're not in a room.".into()),
            Mode::Guest(g) => {
                let leaving = is_leave(&action);
                let _ = g.tx.send(ToHost::Act { action });
                if leaving {
                    *mode = Mode::Idle; // drops the sender, so the transport flushes and hangs up
                    return Ok(None);
                }
                Ok(g.last_view.clone())
            }
            Mode::Host(h) => {
                let now = now_ms();
                h.host.act(&h.me, action, now)?;
                Ok(Some(h.host.view(&h.me, now)))
            }
        }
    }

    /// Run room deadlines. Call often (see `TICK_INTERVAL`).
    pub fn tick(&self) {
        if let Mode::Host(h) = &mut *self.lock() {
            h.host.tick(now_ms());
        }
    }

    /// Tell everyone the current room is over for us.
    fn leave_current(&self, mode: &mut Mode) {
        match std::mem::replace(mode, Mode::Idle) {
            Mode::Host(mut h) => {
                h.host.close();
                // Give the "closed" notices a moment to go out, then free the room's key.
                tokio::spawn(async move {
                    tokio::time::sleep(LEAVE_FLUSH).await;
                    let _ = h.router.shutdown().await;
                });
            }
            Mode::Guest(g) => {
                let _ = g.tx.send(ToHost::Act { action: serde_json::json!({ "type": "leave" }) });
            }
            Mode::Idle => {}
        }
    }
}

/// One room this device hosts, as seen by its guests' connections. Stops reaching the
/// session once it hosts a different room (or none).
#[derive(Clone)]
struct RoomSlot {
    session: Session,
    code: String,
}

impl HostSlot for RoomSlot {
    fn with_host<R>(&self, f: impl FnOnce(&mut RoomHost) -> R) -> Option<R> {
        match &mut *self.session.lock() {
            Mode::Host(h) if h.host.code() == self.code => Some(f(&mut h.host)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
