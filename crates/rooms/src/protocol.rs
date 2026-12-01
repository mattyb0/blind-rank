//! The messages between a player and whoever hosts their room. They're the same on
//! every transport: iroh (length-prefixed JSON frames) and websockets (one JSON text
//! message each). Tagged on `t`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Protocol id (iroh ALPN, websocket subprotocol). Bump the version on breaking changes,
/// so old and new apps refuse each other. Adding an optional field isn't breaking.
pub const PROTOCOL: &str = "blind-rank/1";

/// Player to host.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "camelCase")]
pub enum ToHost {
    /// First message: join (or rejoin) the room. Over iroh the connection itself picks the
    /// room and proves who you are, so `code` and `token` are left out. A server hosts many
    /// rooms and needs both.
    Hello {
        name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        code: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        token: Option<String>,
    },
    /// First message, servers only: start a new room hosted by this player.
    Create { name: String, token: String },
    /// An engine `Action` as JSON. Parsed by the host.
    Act { action: Value },
}

/// Host to player.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "camelCase")]
pub enum ToGuest {
    /// The player's current `View` as JSON.
    View { view: Value },
    /// An action of theirs was refused, or they couldn't join.
    Error { message: String },
    /// The host removed them.
    Kicked,
    /// The room is over.
    Closed,
}

impl ToGuest {
    /// Nothing follows this message, so the connection can close after it.
    pub fn is_last(&self) -> bool {
        matches!(self, ToGuest::Kicked | ToGuest::Closed)
    }
}

/// Is this action JSON a `leave`?
pub fn is_leave(action: &Value) -> bool {
    action.get("type").and_then(Value::as_str) == Some("leave")
}
