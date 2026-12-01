//! The server over real websockets on loopback, with raw protocol messages (what a
//! browser sends).

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

use super::*;

const WAIT: Duration = Duration::from_secs(5);
type Ws = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

async fn start() -> (Server, String) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}{WS_PATH}", listener.local_addr().unwrap());
    let server = Server::default();
    let app = router(server.clone(), None);
    tokio::spawn(async move { axum::serve(listener, app).await });
    (server, url)
}

async fn open(url: &str, first: Value) -> Ws {
    let (mut ws, _) = connect_async(url).await.unwrap();
    send(&mut ws, first).await;
    ws
}

async fn send(ws: &mut Ws, msg: Value) {
    ws.send(Message::text(msg.to_string())).await.unwrap();
}

/// The next protocol message, or `None` once the server hangs up.
async fn recv(ws: &mut Ws) -> Option<Value> {
    tokio::time::timeout(WAIT, async {
        while let Some(Ok(msg)) = ws.next().await {
            if let Message::Text(text) = msg {
                return Some(serde_json::from_str(&text).unwrap());
            }
        }
        None
    })
    .await
    .expect("timed out")
}

async fn view_where(ws: &mut Ws, pred: impl Fn(&Value) -> bool) -> Value {
    loop {
        let msg = recv(ws).await.expect("socket open");
        if msg["t"] == "view" && pred(&msg["view"]) {
            return msg["view"].clone();
        }
    }
}

fn token(n: u8) -> String {
    format!("test-token-{n:0>16}")
}

fn players(v: &Value) -> usize {
    v["players"].as_array().unwrap().len()
}

#[tokio::test]
async fn create_join_play_and_kick() {
    let (server, url) = start().await;
    let mut host = open(&url, json!({ "t": "create", "name": "Hosty", "token": token(1) })).await;
    let first = view_where(&mut host, |_| true).await;
    let code = first["code"].as_str().unwrap().to_string();
    assert_eq!(first["you"], first["hostId"]);
    assert_eq!(server.room_count(), 1);

    // Codes are forgiving about case, like on the desktop.
    let mut guest = open(&url, json!({ "t": "hello", "name": "Guesty", "code": code.to_lowercase(), "token": token(2) })).await;
    let gv = view_where(&mut guest, |v| players(v) == 2).await;
    let guest_id = gv["you"].as_str().unwrap().to_string();
    assert_eq!(guest_id, player_id(&token(2)).unwrap());
    view_where(&mut host, |v| players(v) == 2).await;

    send(&mut guest, json!({ "t": "act", "action": { "type": "start" } })).await;
    loop {
        let msg = recv(&mut guest).await.unwrap();
        if msg["t"] == "error" {
            assert!(msg["message"].as_str().unwrap().contains("host"));
            break;
        }
    }

    let tracks: Vec<Value> = (0..5).map(|i| json!({ "uri": format!("demo:{i}"), "name": format!("Song {i}"), "dur": 200000 })).collect();
    send(&mut host, json!({ "t": "act", "action": { "type": "settings", "settings": { "count": 3 } } })).await;
    send(&mut host, json!({ "t": "act", "action": { "type": "playlist", "name": "Demo", "tracks": tracks } })).await;
    send(&mut host, json!({ "t": "act", "action": { "type": "start" } })).await;
    view_where(&mut guest, |v| v["phase"] == "playing").await;

    send(&mut host, json!({ "t": "act", "action": { "type": "kick", "target": guest_id } })).await;
    loop {
        match recv(&mut guest).await {
            Some(msg) if msg["t"] == "kicked" => break,
            Some(_) => {}
            None => panic!("hung up before the kick notice"),
        }
    }
    assert!(recv(&mut guest).await.is_none(), "the server hangs up after a kick");
}

#[tokio::test]
async fn rejoining_keeps_your_player() {
    let (_server, url) = start().await;
    let mut host = open(&url, json!({ "t": "create", "name": "Hosty", "token": token(1) })).await;
    let code = view_where(&mut host, |_| true).await["code"].as_str().unwrap().to_string();
    let hello = json!({ "t": "hello", "name": "Guesty", "code": code, "token": token(2) });

    let mut guest = open(&url, hello.clone()).await;
    view_where(&mut guest, |v| players(v) == 2).await;
    drop(guest);
    view_where(&mut host, |v| v["players"].as_array().unwrap().iter().any(|p| p["online"] == false)).await;

    let mut again = open(&url, hello).await;
    let v = view_where(&mut again, |v| players(v) == 2).await;
    assert!(v["players"].as_array().unwrap().iter().all(|p| p["online"] == true));
}

#[tokio::test]
async fn bad_first_messages_are_refused() {
    let (_server, url) = start().await;
    for (first, expect) in [
        (json!({ "t": "hello", "name": "X", "code": "ZZZZZZ", "token": token(3) }), "No room"),
        (json!({ "t": "hello", "name": "X" }), "create or hello"),
        (json!({ "t": "create", "name": "X", "token": "short" }), "token"),
        (json!({ "t": "act", "action": { "type": "start" } }), "create or hello"),
    ] {
        let mut ws = open(&url, first).await;
        let msg = recv(&mut ws).await.unwrap();
        assert_eq!(msg["t"], "error");
        assert!(msg["message"].as_str().unwrap().contains(expect), "{msg}");
    }
}

#[tokio::test]
async fn last_one_out_closes_the_room() {
    let (server, url) = start().await;
    let mut host = open(&url, json!({ "t": "create", "name": "Hosty", "token": token(1) })).await;
    view_where(&mut host, |_| true).await;
    send(&mut host, json!({ "t": "act", "action": { "type": "leave" } })).await;
    tokio::time::timeout(WAIT, async {
        while server.room_count() > 0 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("room should close");
}
