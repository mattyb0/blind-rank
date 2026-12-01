//! The websocket transport: rooms hosted on a server (the VPS). Each message is one JSON
//! text frame. The server runs the engine, so this device is a player like any other, even
//! in a room it created.

use blind_rank_rooms::config::WS_PATH;
use blind_rank_rooms::{GuestLink, ToGuest, ToHost};
use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc::unbounded_channel;
use tokio_tungstenite::tungstenite::Message;

use crate::config::JOIN_TIMEOUT;

/// The websocket URL for a server given as `https://host`, `host:port`, `ws://…` and so on.
/// Without a scheme it's `wss://`.
pub fn ws_url(server: &str) -> String {
    let server = server.trim().trim_end_matches('/');
    let base = if let Some(rest) = server.strip_prefix("https://") {
        format!("wss://{rest}")
    } else if let Some(rest) = server.strip_prefix("http://") {
        format!("ws://{rest}")
    } else if server.starts_with("ws://") || server.starts_with("wss://") {
        server.to_string()
    } else {
        format!("wss://{server}")
    };
    format!("{base}{WS_PATH}")
}

/// Connect to a server and send `first` (`create` or `hello`). The reply arrives on the link.
pub async fn connect(server: &str, first: ToHost) -> Result<GuestLink, String> {
    let url = ws_url(server);
    let (socket, _) = tokio::time::timeout(JOIN_TIMEOUT, tokio_tungstenite::connect_async(url.as_str()))
        .await
        .map_err(|_| "Couldn't reach the server.")?
        .map_err(|e| format!("Couldn't reach the server: {e}"))?;
    let (mut sink, mut stream) = socket.split();

    let (tx, mut out) = unbounded_channel::<ToHost>();
    let (inc, rx) = unbounded_channel::<ToGuest>();
    tx.send(first).expect("receiver is held");

    // Writer: ends when we stop sending (we left), then closes politely.
    tokio::spawn(async move {
        while let Some(msg) = out.recv().await {
            let text = serde_json::to_string(&msg).expect("messages serialize");
            if sink.send(Message::text(text)).await.is_err() {
                return;
            }
        }
        let _ = sink.close().await;
    });
    // Reader: ends when the server hangs up or we stop listening.
    tokio::spawn(async move {
        while let Some(Ok(msg)) = stream.next().await {
            match msg {
                Message::Text(text) => {
                    let Ok(msg) = serde_json::from_str::<ToGuest>(&text) else {
                        continue;
                    };
                    if inc.send(msg).is_err() {
                        break;
                    }
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
    });
    Ok(GuestLink { tx, rx })
}

#[cfg(test)]
mod tests {
    use super::ws_url;

    #[test]
    fn server_urls() {
        assert_eq!(ws_url("https://br.example.com/"), "wss://br.example.com/ws");
        assert_eq!(ws_url("http://127.0.0.1:8787"), "ws://127.0.0.1:8787/ws");
        assert_eq!(ws_url("br.example.com"), "wss://br.example.com/ws");
        assert_eq!(ws_url("ws://localhost:8787"), "ws://localhost:8787/ws");
    }
}
