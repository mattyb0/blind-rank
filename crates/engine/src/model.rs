//! Game data types, and the cleaning that turns untrusted input into them.

use serde::{Deserialize, Serialize};

use crate::rules::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Lobby,
    Playing,
    Results,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StartMode {
    /// Around the estimated chorus.
    Auto,
    /// The same number of seconds into every song.
    Fixed,
    /// Anywhere in the song.
    Random,
}

/// What players see of each other's boards while playing. Everything shows at results.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Boards {
    /// Nothing until the results.
    Hidden,
    /// Nothing for the first half, then which spots are taken (not by what).
    #[default]
    Halfway,
    /// Which spots are taken (not by what), from the first song.
    Always,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    /// Songs per game.
    pub count: u32,
    /// Clip length in seconds.
    pub clip: u32,
    pub start_mode: StartMode,
    /// Start point for `StartMode::Fixed`, in seconds.
    pub start_sec: u32,
    /// Think time after each clip, in seconds.
    pub think: u32,
    /// What players see of each other's boards.
    #[serde(default)]
    pub boards: Boards,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            count: COUNT_DEFAULT,
            clip: CLIP_DEFAULT_S,
            start_mode: StartMode::Auto,
            start_sec: START_SEC_DEFAULT,
            think: THINK_DEFAULT_S,
            boards: Boards::default(),
        }
    }
}

/// Settings as they arrive from a client: any field may be missing or out of range.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsInput {
    pub count: Option<f64>,
    pub clip: Option<f64>,
    pub start_mode: Option<StartMode>,
    pub start_sec: Option<f64>,
    pub think: Option<f64>,
    pub boards: Option<Boards>,
}

impl SettingsInput {
    /// Clamp every field into range, keeping `prev` for anything missing.
    pub fn clean(&self, prev: &Settings) -> Settings {
        Settings {
            count: clamp(self.count, COUNT_MIN, COUNT_MAX, prev.count),
            clip: clamp(self.clip, CLIP_MIN_S, CLIP_MAX_S, prev.clip),
            start_mode: self.start_mode.unwrap_or(prev.start_mode),
            start_sec: clamp(self.start_sec, START_SEC_MIN, START_SEC_MAX, prev.start_sec),
            think: clamp(self.think, THINK_MIN_S, THINK_MAX_S, prev.think),
            boards: self.boards.unwrap_or(prev.boards),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    /// `spotify:track:<id>`, or `demo:<n>` for the no-audio demo.
    pub uri: String,
    pub name: String,
    pub artists: String,
    /// Large cover art (https only, may be empty).
    pub art: String,
    /// Small cover art (https only, may be empty).
    pub thumb: String,
    /// Track length in ms.
    pub dur: u64,
    /// Main artist's Spotify id (may be empty), for artist photos.
    #[serde(default)]
    pub artist_id: String,
}

/// A track as it arrives from a client.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TrackInput {
    pub uri: String,
    pub name: Option<String>,
    pub artists: Option<String>,
    pub art: Option<String>,
    pub thumb: Option<String>,
    pub dur: Option<f64>,
    #[serde(rename = "artistId")]
    pub artist_id: Option<String>,
}

impl TrackInput {
    pub fn clean(&self) -> Option<Track> {
        if !valid_uri(&self.uri) {
            return None;
        }
        let name = text(self.name.as_deref(), TEXT_MAX);
        Some(Track {
            uri: self.uri.clone(),
            name: if name.is_empty() { "Unknown".into() } else { name },
            artists: text(self.artists.as_deref(), TEXT_MAX),
            art: https(self.art.as_deref()),
            thumb: https(self.thumb.as_deref()),
            dur: clamp_ms(self.dur),
            artist_id: spotify_id(self.artist_id.as_deref()),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Playlist {
    pub name: String,
    pub tracks: Vec<Track>,
}

/// One song of a running game. `random_start_ms` is drawn when the game starts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Song {
    pub track: Track,
    pub random_start_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub id: String,
    pub name: String,
    /// `slots[k] = Some(i)` means song `i` is ranked at spot `k`.
    pub slots: Vec<Option<usize>>,
    pub online: bool,
    /// The spot they're leaning towards for song `.0`, used if think time runs out.
    #[serde(default)]
    pub tentative: Option<(usize, usize)>,
    /// The last song that was placed for them automatically.
    #[serde(default)]
    pub auto_placed: Option<usize>,
}

/// The clip every device should be playing right now.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Play {
    /// Changes every time a clip (re)starts, so devices know to seek again.
    pub id: u64,
    pub uri: String,
    pub start_ms: u64,
    /// Host clock time the clip started.
    pub started_at: u64,
    pub clip_ms: u64,
}

/// Something the transport has to act on after an action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    None,
    /// Disconnect this player and tell them they were removed.
    Kicked(String),
    /// The last player left; drop the room.
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GameError(pub String);

impl std::fmt::Display for GameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for GameError {}

/* ---------- cleaning helpers ---------- */

fn clamp(v: Option<f64>, lo: u32, hi: u32, default: u32) -> u32 {
    match v {
        Some(x) if x.is_finite() => x.round().clamp(lo as f64, hi as f64) as u32,
        _ => default,
    }
}

fn clamp_ms(v: Option<f64>) -> u64 {
    match v {
        Some(x) if x.is_finite() => x.round().clamp(TRACK_DUR_MIN_MS as f64, TRACK_DUR_MAX_MS as f64) as u64,
        _ => crate::rules::TRACK_DUR_DEFAULT_MS,
    }
}

/// First `max` characters of `s`.
pub fn text(s: Option<&str>, max: usize) -> String {
    s.unwrap_or("").chars().take(max).collect()
}

fn https(s: Option<&str>) -> String {
    match s {
        Some(u) if u.starts_with("https://") => text(Some(u), URL_MAX),
        _ => String::new(),
    }
}

fn spotify_id(s: Option<&str>) -> String {
    match s {
        Some(id) if !id.is_empty() && id.len() <= ID_MAX && id.chars().all(|c| c.is_ascii_alphanumeric()) => id.into(),
        _ => String::new(),
    }
}

fn valid_uri(uri: &str) -> bool {
    let alnum = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric());
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    match (uri.strip_prefix("spotify:track:"), uri.strip_prefix("demo:")) {
        (Some(id), _) => alnum(id),
        (_, Some(n)) => digits(n),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uri_validation() {
        assert!(valid_uri("spotify:track:4uLU6hMCjMI75M1A2tKUQC"));
        assert!(valid_uri("demo:12"));
        assert!(!valid_uri("spotify:track:"));
        assert!(!valid_uri("spotify:episode:abc"));
        assert!(!valid_uri("demo:x"));
        assert!(!valid_uri("spotify:track:ab/cd"));
    }

    #[test]
    fn settings_clamp_and_keep_previous() {
        let prev = Settings::default();
        let s = SettingsInput { count: Some(999.0), clip: Some(2.4), start_mode: None, start_sec: Some(f64::NAN), think: None, boards: None }.clean(&prev);
        assert_eq!(s.count, COUNT_MAX);
        assert_eq!(s.clip, CLIP_MIN_S);
        assert_eq!(s.start_mode, StartMode::Auto);
        assert_eq!(s.start_sec, START_SEC_DEFAULT);
    }

    #[test]
    fn track_cleaning() {
        let t = TrackInput {
            uri: "demo:1".into(),
            name: None,
            art: Some("http://insecure".into()),
            dur: Some(5.0),
            ..Default::default()
        }
        .clean()
        .unwrap();
        assert_eq!(t.name, "Unknown");
        assert_eq!(t.art, "");
        assert_eq!(t.dur, TRACK_DUR_MIN_MS);
        assert!(TrackInput { uri: "nope".into(), ..Default::default() }.clean().is_none());
    }
}
