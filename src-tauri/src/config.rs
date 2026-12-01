//! App-level tunables. Game rules live in `blind_rank_engine::rules`.

use std::time::Duration;

/// Fixed loopback port for the Spotify login redirect. Spotify needs the exact URI
/// registered in the dashboard, so this can't be a random free port.
pub const REDIRECT_PORT: u16 = 43821;
pub const REDIRECT_PATH: &str = "/callback";

pub fn redirect_uri() -> String {
    format!("http://127.0.0.1:{REDIRECT_PORT}{REDIRECT_PATH}")
}

/// Give up waiting for the browser login after this long.
pub const LOGIN_TIMEOUT: Duration = Duration::from_secs(300);

/// Page the browser shows once Spotify redirects back.
pub const LOGIN_DONE_HTML: &str = "<html><body style=\"font-family:sans-serif;text-align:center;padding:4em\">\
<h2>Logged into Spotify</h2><p>You can close this tab and go back to Blind Rank.</p></body></html>";

pub const SCOPES: &[&str] = &[
    "user-read-private",
    "user-read-playback-state",
    "user-modify-playback-state",
    "playlist-read-private",
    "playlist-read-collaborative",
];

/// Optionally baked in at build time from `.env` or the environment (see build.rs), for
/// local builds. A Client ID the player pastes in the app wins. Release builds ship
/// without one: Spotify's Development Mode only lets 5 allow-listed accounts use an app,
/// so every player brings their own.
pub const BUILTIN_CLIENT_ID: Option<&str> = option_env!("SPOTIFY_CLIENT_ID");
pub const TOKEN_CACHE_FILE: &str = "spotify_token.json";
/// The player's own settings (their Client ID), in the app's config folder.
pub const SETTINGS_FILE: &str = "settings.json";
/// Spotify Client IDs are 32 hex characters.
pub const CLIENT_ID_LEN: usize = 32;
/// Where players make their own Spotify app.
pub const DASHBOARD_URL: &str = "https://developer.spotify.com/dashboard";

/// How often the host checks game deadlines (clip end, next song).
pub const TICK_INTERVAL: Duration = Duration::from_millis(100);

/// Event name the UI listens on for room updates.
pub const ROOM_EVENT: &str = "room-view";

/// A room's iroh key is SHA-256(ROOM_KEY_CONTEXT + code). Anyone with the code can
/// derive the host's address, so no lookup server is needed. Bump on breaking changes.
pub const ROOM_KEY_CONTEXT: &str = "blind-rank/room-key/v1:";
/// How long creating a room waits for its endpoint to reach a relay (so guests can find it).
pub const HOST_ONLINE_TIMEOUT: Duration = Duration::from_secs(10);

/// Event name for errors the UI should show (e.g. a refused action from the host).
pub const ERROR_EVENT: &str = "room-error";

/// Give up connecting to a host, or waiting for its first reply, after this long.
pub const JOIN_TIMEOUT: Duration = Duration::from_secs(20);
/// How long a closing connection waits for its last message to go out.
pub const LEAVE_FLUSH: Duration = Duration::from_secs(2);

/// This device's server token is SHA-256(SERVER_TOKEN_CONTEXT + its iroh secret key), so
/// servers know it across restarts without ever seeing the iroh key.
pub const SERVER_TOKEN_CONTEXT: &str = "blind-rank/server-token/v1:";

/// This device's iroh identity (its player id in online rooms), in the app data folder.
pub const KEY_FILE: &str = "iroh_secret.key";
/// Set to run a second copy on one machine with its own identity, e.g. `BLIND_RANK_INSTANCE=2`.
pub const INSTANCE_ENV: &str = "BLIND_RANK_INSTANCE";

/// Genre mixes the host can pick instead of a playlist. A hand-picked playlist is used when
/// Spotify shares it with this app; otherwise a random spread of search results.
pub struct Genre {
    pub key: &'static str,
    pub name: &'static str,
    pub query: &'static str,
    pub playlist: Option<&'static str>,
}

pub const GENRES: &[Genre] = &[
    Genre { key: "rock", name: "Rock", query: "genre:rock", playlist: None },
    Genre { key: "kpop", name: "K-pop", query: "genre:k-pop", playlist: Some("5eBfNd6RJp1r9EqUnH5tIe") },
    Genre { key: "pop2010s", name: "2010s pop", query: "genre:pop year:2010-2019", playlist: None },
];

/// Spotify's volume scale is 0–100.
pub const MAX_VOLUME: u8 = 100;

/// Spotify caps search pages at 10 results for Development Mode apps (2026).
pub const SEARCH_PAGE: u32 = 10;
/// Pages are drawn from the first SEARCH_DEPTH results, at random offsets.
pub const SEARCH_DEPTH: u32 = 300;
pub const SEARCH_PAGES: usize = 8;
