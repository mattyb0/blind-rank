//! Every tunable number in the game lives here.

/// Most players in one room.
pub const MAX_PLAYERS: usize = 8;
/// Pause after the last player locks in a song before the next one starts.
pub const ADVANCE_DELAY_MS: u64 = 1_500;
/// How far the host's "skip ahead" jumps into the song.
pub const SKIP_MS: u64 = 15_000;
/// Fewest playable songs a playlist needs.
pub const MIN_TRACKS: usize = 3;
/// Most tracks kept from one playlist.
pub const MAX_PLAYLIST_TRACKS: usize = 3_000;

pub const COUNT_MIN: u32 = 3;
pub const COUNT_MAX: u32 = 50;
pub const COUNT_DEFAULT: u32 = 10;

pub const CLIP_MIN_S: u32 = 5;
pub const CLIP_MAX_S: u32 = 60;
pub const CLIP_DEFAULT_S: u32 = 15;

/// Think time after a clip ends, for anyone who hasn't locked in. Then they're placed
/// automatically (their selected spot, or a random open one).
pub const THINK_MIN_S: u32 = 3;
pub const THINK_MAX_S: u32 = 120;
pub const THINK_DEFAULT_S: u32 = 15;
/// Players see think time end at `think_ends_at`, but undecided players are only placed
/// this much later. A guest's countdown runs behind the host's by the network delay, so a
/// spot picked as their countdown hits zero still arrives in time and is used.
pub const THINK_GRACE_MS: u64 = 800;

pub const START_SEC_MIN: u32 = 0;
pub const START_SEC_MAX: u32 = 600;
pub const START_SEC_DEFAULT: u32 = 45;

pub const TRACK_DUR_MIN_MS: u64 = 30_000;
pub const TRACK_DUR_MAX_MS: u64 = 3_600_000;
pub const TRACK_DUR_DEFAULT_MS: u64 = 180_000;

/// Spotify no longer gives new apps song-section data, so the chorus is estimated:
/// first choruses usually land ~30% into a track, somewhere between 0:40 and 1:15.
pub const CHORUS_FRACTION: f64 = 0.3;
pub const CHORUS_MIN_MS: u64 = 40_000;
pub const CHORUS_MAX_MS: u64 = 75_000;
/// Keep this much of the song after the clip, so a clip never runs off the end.
pub const CLIP_END_MARGIN_MS: u64 = 1_500;

pub const NAME_MAX: usize = 24;
pub const TEXT_MAX: usize = 200;
/// Spotify ids are 22 characters; leave headroom.
pub const ID_MAX: usize = 64;
pub const URL_MAX: usize = 500;
/// Album covers shared with every player for backgrounds.
pub const COVER_SAMPLE: usize = 40;
