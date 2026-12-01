//! Hosting Blind Rank rooms, whatever carries the messages.
//!
//! Every connection, whether it's an iroh stream, a websocket or an in-memory channel, is turned
//! into a [`Link`]: a pair of channels carrying [`protocol`] messages. A [`RoomHost`] runs
//! one engine `Room` for the links attached to it, and [`serve`] drives one player's link.
//! The desktop app (P2P host) and the VPS server both build on these, so a room behaves
//! the same wherever it runs.

pub mod config;
pub mod frames;
pub mod host;
pub mod link;
pub mod protocol;

pub use host::{HostSlot, RoomHost, serve};
pub use link::{GuestLink, HostLink, Link};
pub use protocol::{ToGuest, ToHost};

use std::time::{SystemTime, UNIX_EPOCH};

use blind_rank_engine::rng::Rng;
use config::*;

/// Wall-clock ms, the time base every room runs on.
pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// A random room code.
pub fn room_code(rng: &mut Rng) -> String {
    (0..ROOM_CODE_LEN).map(|_| ROOM_CODE_ALPHABET[rng.below(ROOM_CODE_ALPHABET.len() as u64) as usize] as char).collect()
}

/// Uppercase, drop spaces and dashes, and check it could be a room code.
pub fn normalize_code(input: &str) -> Option<String> {
    let code: String = input.chars().filter(|c| !c.is_whitespace() && *c != '-').collect::<String>().to_uppercase();
    (code.len() == ROOM_CODE_LEN && code.bytes().all(|b| ROOM_CODE_ALPHABET.contains(&b))).then_some(code)
}

/// The player id a server gives the holder of `token`. Tokens are secret, so only the
/// holder can act as this player, and reconnecting with the same token keeps their board.
pub fn player_id(token: &str) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    if !(TOKEN_MIN_LEN..=TOKEN_MAX_LEN).contains(&token.len()) {
        return Err("Bad player token.".into());
    }
    let digest = Sha256::digest(format!("{PLAYER_ID_CONTEXT}{token}"));
    Ok(digest[..PLAYER_ID_BYTES].iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests;
