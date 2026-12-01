use std::sync::{Arc, Mutex};
use std::time::Duration;

use blind_rank_engine::{Room, Settings};
use serde_json::{Value, json};

use crate::link::guest_pair;
use crate::*;

const WAIT: Duration = Duration::from_secs(5);
const HOST: &str = "host-id";

/// A room kept in memory, like a server keeps one per code.
#[derive(Clone)]
struct Slot(Arc<Mutex<Option<RoomHost>>>);

impl HostSlot for Slot {
    fn with_host<R>(&self, f: impl FnOnce(&mut RoomHost) -> R) -> Option<R> {
        self.0.lock().unwrap().as_mut().map(f)
    }
    fn room_closed(&self) {
        *self.0.lock().unwrap() = None;
    }
}

fn slot() -> Slot {
    let room = Room::new("ABCDEF".into(), HOST.into(), "Hosty", Settings::default(), 7);
    Slot(Arc::new(Mutex::new(Some(RoomHost::new(room)))))
}

/// Link a player to the room, the way a transport would after reading their hello.
fn link(slot: &Slot, pid: &str, name: &str) -> GuestLink {
    let (guest, host) = guest_pair();
    let (slot, pid, name) = (slot.clone(), pid.to_string(), name.to_string());
    tokio::spawn(async move { serve(&slot, &pid, &name, host).await });
    guest
}

async fn next(link: &mut GuestLink) -> ToGuest {
    tokio::time::timeout(WAIT, link.rx.recv()).await.expect("timed out").expect("link open")
}

async fn view_where(link: &mut GuestLink, pred: impl Fn(&Value) -> bool) -> Value {
    loop {
        if let ToGuest::View { view } = next(link).await
            && pred(&view)
        {
            return view;
        }
    }
}

fn act(link: &GuestLink, action: Value) {
    link.tx.send(ToHost::Act { action }).unwrap();
}

fn players(v: &Value) -> usize {
    v["players"].as_array().unwrap().len()
}

fn tracks() -> Value {
    json!((0..5).map(|i| json!({ "uri": format!("demo:{i}"), "name": format!("Song {i}"), "dur": 200000 })).collect::<Vec<_>>())
}

#[tokio::test]
async fn players_join_play_and_only_see_their_view() {
    let slot = slot();
    let mut host = link(&slot, HOST, "Hosty");
    let first = view_where(&mut host, |_| true).await;
    assert_eq!(first["you"], HOST);

    let mut guest = link(&slot, "guest-id", "Guesty");
    view_where(&mut guest, |v| players(v) == 2).await;
    view_where(&mut host, |v| players(v) == 2).await;

    // Guests can't run the game, and get the refusal back.
    act(&guest, json!({ "type": "start" }));
    loop {
        if let ToGuest::Error { message } = next(&mut guest).await {
            assert!(message.contains("host"), "{message}");
            break;
        }
    }

    act(&host, json!({ "type": "settings", "settings": { "count": 3 } }));
    act(&host, json!({ "type": "playlist", "name": "Demo", "tracks": tracks() }));
    act(&host, json!({ "type": "start" }));
    view_where(&mut guest, |v| v["phase"] == "playing").await;

    act(&guest, json!({ "type": "place", "slot": 1 }));
    let hv = view_where(&mut host, |v| v["players"].as_array().unwrap().iter().any(|p| p["id"] == "guest-id" && p["placed"] == true)).await;
    assert_eq!(hv["you"], HOST);
    // The guest can't see the host's board in the first half.
    let gv = view_where(&mut guest, |_| true).await;
    let other = gv["players"].as_array().unwrap().iter().find(|p| p["id"] == HOST).unwrap().clone();
    assert!(other["slots"].is_null());
}

#[tokio::test]
async fn kicked_player_is_told_and_dropped() {
    let slot = slot();
    let mut host = link(&slot, HOST, "Hosty");
    let mut guest = link(&slot, "guest-id", "Guesty");
    view_where(&mut host, |v| players(v) == 2).await;

    act(&host, json!({ "type": "kick", "target": "guest-id" }));
    loop {
        match tokio::time::timeout(WAIT, guest.rx.recv()).await.expect("timed out") {
            Some(ToGuest::Kicked) => break,
            Some(_) => {}
            None => panic!("closed before the kick notice"),
        }
    }
    // Nothing more comes, and the room no longer holds the connection.
    assert!(tokio::time::timeout(WAIT, guest.rx.recv()).await.expect("timed out").is_none());
    view_where(&mut host, |v| players(v) == 1).await;
}

#[tokio::test]
async fn reconnecting_keeps_the_player_and_drops_the_old_link() {
    let slot = slot();
    let mut host = link(&slot, HOST, "Hosty");
    let old = link(&slot, "guest-id", "Guesty");
    view_where(&mut host, |v| players(v) == 2).await;

    let mut new = link(&slot, "guest-id", "Guesty");
    view_where(&mut new, |v| players(v) == 2).await;
    // The old connection going away afterwards doesn't mark them offline.
    drop(old);
    tokio::time::sleep(Duration::from_millis(50)).await;
    let v = slot.with_host(|h| h.view(HOST, now_ms())).unwrap();
    let guest = v["players"].as_array().unwrap().iter().find(|p| p["id"] == "guest-id").unwrap().clone();
    assert_eq!(guest["online"], true);
    assert_eq!(players(&v), 2);
}

#[tokio::test]
async fn disconnect_marks_offline_and_last_leave_closes_the_room() {
    let slot = slot();
    let mut host = link(&slot, HOST, "Hosty");
    let guest = link(&slot, "guest-id", "Guesty");
    view_where(&mut host, |v| players(v) == 2).await;

    drop(guest);
    view_where(&mut host, |v| v["players"].as_array().unwrap().iter().any(|p| p["id"] == "guest-id" && p["online"] == false)).await;

    // On a server, the host leaving hands the room over; the last one out closes it.
    let mut guest = link(&slot, "guest-id", "Guesty");
    view_where(&mut guest, |_| true).await;
    act(&host, json!({ "type": "leave" }));
    let v = view_where(&mut guest, |v| players(v) == 1).await;
    assert_eq!(v["hostId"], "guest-id");
    act(&guest, json!({ "type": "leave" }));
    tokio::time::timeout(WAIT, async {
        while slot.0.lock().unwrap().is_some() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("room should close");
}

#[tokio::test]
async fn joining_a_gone_room_is_refused() {
    let slot = slot();
    slot.room_closed();
    let mut guest = link(&slot, "guest-id", "Guesty");
    assert!(matches!(next(&mut guest).await, ToGuest::Error { message } if message == config::ROOM_GONE));
}

#[tokio::test]
async fn frames_round_trip() {
    let (mut a, mut b) = tokio::io::duplex(64 * 1024);
    frames::write_frame(&mut a, &ToHost::Hello { name: "Sam".into(), code: None, token: None }).await.unwrap();
    frames::write_frame(&mut a, &ToGuest::Kicked).await.unwrap();
    assert!(matches!(frames::read_frame(&mut b).await.unwrap(), ToHost::Hello { name, code: None, .. } if name == "Sam"));
    assert!(matches!(frames::read_frame(&mut b).await.unwrap(), ToGuest::Kicked));
}

#[tokio::test]
async fn oversized_frame_is_refused() {
    use tokio::io::AsyncWriteExt;
    let (mut a, mut b) = tokio::io::duplex(64);
    a.write_all(&(config::MAX_MESSAGE_BYTES + 1).to_be_bytes()).await.unwrap();
    assert!(frames::read_frame::<_, ToGuest>(&mut b).await.is_err());
}

#[test]
fn old_hellos_still_parse() {
    // What a desktop app from before servers sends.
    let old: ToHost = serde_json::from_str(r#"{"t":"hello","name":"Sam"}"#).unwrap();
    assert!(matches!(old, ToHost::Hello { code: None, token: None, .. }));
    // And a new hello over iroh looks exactly like an old one.
    let new = serde_json::to_string(&ToHost::Hello { name: "Sam".into(), code: None, token: None }).unwrap();
    assert_eq!(new, r#"{"t":"hello","name":"Sam"}"#);
}

#[test]
fn room_codes_and_player_ids() {
    assert_eq!(normalize_code(" kxb-mqt ").as_deref(), Some("KXBMQT"));
    assert_eq!(normalize_code("KXBMQ"), None, "too short");
    assert_eq!(normalize_code("KXBMQI"), None, "I is not in the alphabet");
    let token = "0123456789abcdef0123";
    assert_eq!(player_id(token).unwrap(), player_id(token).unwrap());
    assert_ne!(player_id(token).unwrap(), player_id("0123456789abcdef0124").unwrap());
    assert_eq!(player_id(token).unwrap().len(), config::PLAYER_ID_BYTES * 2);
    assert!(player_id("short").is_err());
}
