//! Blind Rank's hosted server. It runs every room itself (the same `RoomHost` the desktop
//! app uses for peer-to-peer rooms) and talks to players over websockets: browsers, and
//! desktop apps joining a server room. Optionally it also serves the built UI.
//!
//! Players prove who they are with a secret token they make themselves; their player id
//! is derived from it (`blind_rank_rooms::player_id`), so rejoining keeps their board.

pub mod config;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::Response;
use axum::routing::get;
use blind_rank_engine::rng::Rng;
use blind_rank_engine::{Room, Settings};
use blind_rank_rooms::config::{MAX_MESSAGE_BYTES, WS_PATH};
use blind_rank_rooms::{HostLink, HostSlot, RoomHost, ToGuest, ToHost, normalize_code, now_ms, player_id, room_code, serve};
use futures_util::stream::SplitStream;
use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpListener;
use tokio::sync::mpsc::unbounded_channel;

use config::*;

/// Every room on this server, by code.
#[derive(Clone, Default)]
pub struct Server(Arc<Mutex<HashMap<String, Entry>>>);

struct Entry {
    host: RoomHost,
    /// When the last connection went away, if nobody's connected.
    empty_since: Option<u64>,
}

impl Server {
    fn rooms(&self) -> std::sync::MutexGuard<'_, HashMap<String, Entry>> {
        self.0.lock().expect("rooms lock")
    }

    /// Start a room hosted by `pid` and return its code.
    fn create(&self, pid: &str, name: &str) -> Result<String, String> {
        let mut rooms = self.rooms();
        if rooms.len() >= MAX_ROOMS {
            return Err("The server is full. Try again later.".into());
        }
        let mut rng = Rng::new(getrandom::u64().unwrap_or_else(|_| now_ms()));
        let code = loop {
            let code = room_code(&mut rng);
            if !rooms.contains_key(&code) {
                break code;
            }
        };
        let room = Room::new(code.clone(), pid.to_string(), name, Settings::default(), rng.next_u64());
        rooms.insert(code.clone(), Entry { host: RoomHost::new(room), empty_since: None });
        Ok(code)
    }

    /// Run deadlines in every room and drop rooms that have been empty too long.
    fn tick(&self) {
        let now = now_ms();
        let ttl = EMPTY_ROOM_TTL.as_millis() as u64;
        self.rooms().retain(|_, e| {
            e.host.tick(now);
            e.empty_since = if e.host.connected() == 0 { Some(e.empty_since.unwrap_or(now)) } else { None };
            e.empty_since.is_none_or(|since| now - since < ttl)
        });
    }

    /// How many rooms are open (for tests and logs).
    pub fn room_count(&self) -> usize {
        self.rooms().len()
    }
}

/// One room on the server, as seen by a player's connection.
struct RoomSlot {
    server: Server,
    code: String,
}

impl HostSlot for RoomSlot {
    fn with_host<R>(&self, f: impl FnOnce(&mut RoomHost) -> R) -> Option<R> {
        self.server.rooms().get_mut(&self.code).map(|e| f(&mut e.host))
    }

    fn room_closed(&self) {
        self.server.rooms().remove(&self.code);
    }
}

/// The server's routes: websockets at `WS_PATH`, and the UI from `ui_dir` if given.
pub fn router(server: Server, ui_dir: Option<PathBuf>) -> Router {
    let app = Router::new().route(WS_PATH, get(upgrade)).with_state(server);
    match ui_dir {
        Some(dir) => app.fallback_service(tower_http::services::ServeDir::new(dir)),
        None => app,
    }
}

/// Serve until the listener fails. Rooms tick in the background.
pub async fn run(listener: TcpListener, ui_dir: Option<PathBuf>) -> std::io::Result<()> {
    let server = Server::default();
    let ticker = server.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(TICK_INTERVAL);
        loop {
            interval.tick().await;
            ticker.tick();
        }
    });
    axum::serve(listener, router(server, ui_dir)).await
}

async fn upgrade(ws: WebSocketUpgrade, State(server): State<Server>) -> Response {
    ws.max_message_size(MAX_MESSAGE_BYTES as usize).on_upgrade(move |socket| connection(server, socket))
}

/// The next protocol message, or `None` once the socket closes.
async fn next_message(stream: &mut SplitStream<WebSocket>) -> Option<ToHost> {
    while let Some(Ok(msg)) = stream.next().await {
        match msg {
            Message::Text(text) => match serde_json::from_str(&text) {
                Ok(msg) => return Some(msg),
                Err(_) => continue,
            },
            Message::Close(_) => return None,
            _ => {}
        }
    }
    None
}

async fn connection(server: Server, socket: WebSocket) {
    let (mut sink, mut stream) = socket.split();
    let first = tokio::time::timeout(HELLO_TIMEOUT, next_message(&mut stream)).await.ok().flatten();

    let (tx, mut out) = unbounded_channel::<ToGuest>();
    let (inc, rx) = unbounded_channel::<ToHost>();
    let writer = tokio::spawn(async move {
        while let Some(msg) = out.recv().await {
            let text = serde_json::to_string(&msg).expect("messages serialize");
            if sink.send(Message::text(text)).await.is_err() || msg.is_last() {
                break;
            }
        }
        let _ = sink.close().await;
    });
    tokio::spawn(async move {
        while let Some(msg) = next_message(&mut stream).await {
            if inc.send(msg).is_err() {
                break;
            }
        }
    });
    let link = HostLink { tx, rx };

    let refuse = |link: HostLink, message: String| {
        let _ = link.tx.send(ToGuest::Error { message });
    };
    match first {
        Some(ToHost::Create { name, token }) => match player_id(&token).and_then(|pid| Ok((server.create(&pid, &name)?, pid))) {
            Ok((code, pid)) => serve(&RoomSlot { server, code }, &pid, &name, link).await,
            Err(message) => refuse(link, message),
        },
        Some(ToHost::Hello { name, code: Some(code), token: Some(token) }) => {
            let code = normalize_code(&code).filter(|c| server.rooms().contains_key(c));
            match (code, player_id(&token)) {
                (Some(code), Ok(pid)) => serve(&RoomSlot { server, code }, &pid, &name, link).await,
                (None, _) => refuse(link, "No room has that code.".into()),
                (_, Err(message)) => refuse(link, message),
            }
        }
        _ => refuse(link, "Start with a create or hello message.".into()),
    }
    let _ = tokio::time::timeout(LEAVE_FLUSH, writer).await;
}

#[cfg(test)]
mod tests;
