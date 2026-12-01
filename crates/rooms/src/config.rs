//! Room-hosting constants shared by every transport. Game rules live in
//! `blind_rank_engine::rules`.

/// Letters used in room codes (no I, L, O to avoid mix-ups).
pub const ROOM_CODE_ALPHABET: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ";
/// 23^6 ≈ 148 million codes, so two live rooms almost never share one.
pub const ROOM_CODE_LEN: usize = 6;

/// Biggest message we'll accept. Views are a few KB; this only guards against garbage.
pub const MAX_MESSAGE_BYTES: u32 = 1024 * 1024;

/// A server's player id is SHA-256(PLAYER_ID_CONTEXT + token), cut to PLAYER_ID_BYTES.
pub const PLAYER_ID_CONTEXT: &str = "blind-rank/player-id/v1:";
pub const PLAYER_ID_BYTES: usize = 16;
/// Player tokens are client-made secrets. Long enough to be unguessable, short enough to be sane.
pub const TOKEN_MIN_LEN: usize = 16;
pub const TOKEN_MAX_LEN: usize = 128;

/// Shown when a connection reaches a room that no longer exists.
pub const ROOM_GONE: &str = "That room has closed.";

/// Where a server accepts websocket players.
pub const WS_PATH: &str = "/ws";
