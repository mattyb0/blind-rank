use std::time::Duration;

use serde_json::json;
use tokio::sync::mpsc::UnboundedReceiver;

use super::*;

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

async fn error(rx: &mut UnboundedReceiver<Event>) -> String {
    tokio::time::timeout(WAIT, async {
        loop {
            if let Some(Event::Error(m)) = rx.recv().await {
                return m;
            }
        }
    })
    .await
    .expect("timed out waiting for an error")
}

async fn left_room(rx: &mut UnboundedReceiver<Event>) {
    tokio::time::timeout(WAIT, async {
        loop {
            if let Some(Event::View(None)) = rx.recv().await {
                break;
            }
        }
    })
    .await
    .expect("should leave the room");
}

fn demo_tracks() -> Value {
    json!((0..5).map(|i| json!({ "uri": format!("demo:{i}"), "name": format!("Song {i}"), "dur": 200000 })).collect::<Vec<_>>())
}

/// The same game from two sessions, wherever the room runs: the host starts it, the guest
/// is refused host actions, places a song, can't see the host's board, and gets kicked.
async fn play_a_round(
    host: &Session,
    host_rx: &mut UnboundedReceiver<Event>,
    guest: &Session,
    guest_rx: &mut UnboundedReceiver<Event>,
    guest_id: &str,
) {
    guest.act(json!({ "type": "start" })).unwrap();
    let refused = error(guest_rx).await;
    assert!(refused.contains("host"), "{refused}");

    host.act(json!({ "type": "settings", "settings": { "count": 3 } })).unwrap();
    host.act(json!({ "type": "playlist", "name": "Demo", "tracks": demo_tracks() })).unwrap();
    host.act(json!({ "type": "start" })).unwrap();
    view_where(guest_rx, |v| v["phase"] == "playing").await;

    guest.act(json!({ "type": "place", "slot": 1 })).unwrap();
    view_where(host_rx, |v| v["players"].as_array().unwrap().iter().any(|p| p["id"] == guest_id && p["placed"] == true)).await;
    let gv = view_where(guest_rx, |_| true).await;
    let host_entry = gv["players"].as_array().unwrap().iter().find(|p| p["id"] != guest_id).unwrap().clone();
    assert!(host_entry["slots"].is_null());

    host.act(json!({ "type": "kick", "target": guest_id })).unwrap();
    left_room(guest_rx).await;
    assert!(guest.view().is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn p2p_guest_joins_plays_and_gets_kicked() {
    let (host, mut host_rx) = session();
    let (guest, mut guest_rx) = session();

    host.host("Hosty", Via::P2p).await.unwrap();
    let addr = host.room_addr().unwrap();
    let first = guest.join_addr(addr, "Guesty").await.unwrap();
    assert_eq!(first["players"].as_array().unwrap().len(), 2);
    let guest_id = first["you"].as_str().unwrap().to_string();
    view_where(&mut host_rx, |v| v["players"].as_array().unwrap().len() == 2).await;
    guest_rx_drain_errors(&mut guest_rx);
    play_a_round(&host, &mut host_rx, &guest, &mut guest_rx, &guest_id).await;
}

/// Desktop apps in a room on a server: the same session code, over websockets.
#[tokio::test(flavor = "multi_thread")]
async fn server_room_plays_the_same() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let server = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(blind_rank_server::run(listener, None));

    let (host, mut host_rx) = session();
    let (guest, mut guest_rx) = session();
    let view = host.host("Hosty", Via::Server(server.clone())).await.unwrap();
    assert_eq!(view["you"], view["hostId"]);
    let code = view["code"].as_str().unwrap();

    // This device's own room is on the server, so it isn't hosting anything itself.
    assert!(host.room_addr().is_none());

    let first = guest.join(code, "Guesty", Via::Server(server)).await.unwrap();
    let guest_id = first["you"].as_str().unwrap().to_string();
    view_where(&mut host_rx, |v| v["players"].as_array().unwrap().len() == 2).await;
    guest_rx_drain_errors(&mut guest_rx);
    play_a_round(&host, &mut host_rx, &guest, &mut guest_rx, &guest_id).await;
}

/// Errors from before the round starts aren't the round's.
fn guest_rx_drain_errors(rx: &mut UnboundedReceiver<Event>) {
    while rx.try_recv().is_ok() {}
}

#[test]
fn room_keys_follow_codes() {
    assert_eq!(room_key("KXBMQT").public(), room_key("KXBMQT").public());
    assert_ne!(room_key("KXBMQT").public(), room_key("KXBMQW").public());
}

#[test]
fn server_tokens_are_stable_and_valid() {
    let key = SecretKey::generate();
    assert_eq!(server_token(&key), server_token(&key));
    assert_ne!(server_token(&key), server_token(&SecretKey::generate()));
    assert!(blind_rank_rooms::player_id(&server_token(&key)).is_ok());
}

#[tokio::test(flavor = "multi_thread")]
async fn host_listens_on_the_code_key() {
    let (host, _rx) = session();
    let view = host.host("Hosty", Via::P2p).await.unwrap();
    let code = view["code"].as_str().unwrap();
    assert_eq!(code.len(), ROOM_CODE_LEN);
    assert_eq!(host.room_addr().unwrap().id, room_key(code).public());
    assert_eq!(view["you"], room_key(code).public().to_string());
}

#[tokio::test(flavor = "multi_thread")]
async fn joining_a_closed_room_fails() {
    let (host, _host_rx) = session();
    let (guest, _guest_rx) = session();
    host.host("Hosty", Via::P2p).await.unwrap();
    let addr = host.room_addr().unwrap();
    host.act(json!({ "type": "leave" })).unwrap();
    let err = guest.join_addr(addr, "Guesty").await.unwrap_err();
    assert!(err.contains("closed"), "{err}");
}

/// The real path: a guest finds the host from the room code alone, through n0's
/// public relays and DNS. Needs the internet, so it only runs when asked:
/// `cargo test -p blind-rank -- --ignored public_join_by_code`
#[tokio::test(flavor = "multi_thread")]
#[ignore]
async fn public_join_by_code() {
    let (htx, _hrx) = unbounded_channel();
    let (gtx, _grx) = unbounded_channel();
    let host = Session::new(Arc::new(TestSink(htx)), SecretKey::generate(), Network::Public);
    let guest = Session::new(Arc::new(TestSink(gtx)), SecretKey::generate(), Network::Public);
    let view = host.host("Hosty", Via::P2p).await.unwrap();
    let code = view["code"].as_str().unwrap().to_lowercase();
    let joined = guest.join(&code, "Guesty", Via::P2p).await.unwrap();
    assert_eq!(joined["players"].as_array().unwrap().len(), 2);
}
