//! Server tunables. Room-hosting constants shared with the desktop app live in
//! `blind_rank_rooms::config`, game rules in `blind_rank_engine::rules`.

use std::time::Duration;

/// Address to listen on, from the environment, e.g. `BLIND_RANK_ADDR=127.0.0.1:8787`.
pub const ADDR_ENV: &str = "BLIND_RANK_ADDR";
pub const DEFAULT_ADDR: &str = "0.0.0.0:8787";
/// Folder of the built UI (`dist/`) to serve to browsers. Unset: websockets only.
pub const UI_DIR_ENV: &str = "BLIND_RANK_UI";

/// How often rooms check game deadlines (clip end, next song).
pub const TICK_INTERVAL: Duration = Duration::from_millis(100);
/// A new connection must say `create` or `hello` within this long.
pub const HELLO_TIMEOUT: Duration = Duration::from_secs(10);
/// How long a closing connection waits for its last message to go out.
pub const LEAVE_FLUSH: Duration = Duration::from_secs(2);
/// A room nobody is connected to is dropped after this long (players can rejoin until then).
pub const EMPTY_ROOM_TTL: Duration = Duration::from_secs(15 * 60);
/// Refuse new rooms past this many, so a flood can't eat the VPS.
pub const MAX_ROOMS: usize = 1000;
