//! Spotify login (PKCE through a loopback redirect) and Spotify Connect playback.
//! Tokens stay on this device, in the app data folder.

use std::collections::HashSet;
use std::path::PathBuf;

use rspotify::model::{ArtistId, Market, PlayableId, PlayableItem, PlaylistId, SearchResult, SearchType, TrackId};
use rspotify::prelude::*;
use rspotify::{AuthCodePkceSpotify, Config, Credentials, OAuth};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_oauth::OauthConfig;
use tauri_plugin_opener::OpenerExt;
use tokio::sync::Mutex;

use crate::config::*;

#[derive(Default)]
pub struct SpotifyState {
    client: Mutex<Option<AuthCodePkceSpotify>>,
    /// Port of a login listener still waiting, so a retry can close it first.
    oauth_port: std::sync::Mutex<Option<u16>>,
    /// Artist id -> photo URL (`None` if the artist has none). Lives for the session.
    artist_images: std::sync::Mutex<std::collections::HashMap<String, Option<String>>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// True once there's a Client ID to log in with: this player's own, or one built in.
    pub configured: bool,
    /// The Client ID in use, so the UI can show which Spotify app this is.
    pub client_id: Option<String>,
    /// True when the ID is the one this player pasted in, false when it's built in.
    pub own_client_id: bool,
    /// What to register as the Redirect URI in the Spotify dashboard.
    pub redirect_uri: String,
    pub user: Option<Profile>,
}

/// This player's own settings, in the app's config folder.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AppSettings {
    client_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Profile {
    pub name: String,
    // No Premium flag: Spotify stopped sharing `product` in February 2026. A playback
    // call failing with 403 is how we find out.
}

#[derive(Debug, Serialize)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub active: bool,
    /// 0–100. `None` when the device doesn't report it (often it can't be changed either).
    pub volume: Option<u32>,
}

/// Matches `blind_rank_engine::TrackInput`, so the UI can pass it straight to a `playlist` action.
#[derive(Debug, Serialize)]
pub struct Track {
    pub uri: String,
    pub name: String,
    pub artists: String,
    pub art: String,
    pub thumb: String,
    pub dur: u64,
    #[serde(rename = "artistId")]
    pub artist_id: String,
}

#[derive(Debug, Serialize)]
pub struct LoadedPlaylist {
    pub name: String,
    pub tracks: Vec<Track>,
}

type CmdResult<T> = Result<T, String>;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/* ---------- settings + client ---------- */

fn settings_path(app: &AppHandle) -> CmdResult<PathBuf> {
    Ok(app.path().app_config_dir().map_err(err)?.join(SETTINGS_FILE))
}

fn read_settings(app: &AppHandle) -> AppSettings {
    settings_path(app)
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// The Client ID to log in with: the player's own (pasted in the app) first, else one built in from `.env`
/// (handy for local builds; release builds ship without one, so every player brings their own).
/// Returns the ID and whether it's the player's own.
fn client_id(app: &AppHandle) -> Option<(String, bool)> {
    let own = read_settings(app).client_id.filter(|s| !s.is_empty());
    own.map(|id| (id, true)).or_else(|| BUILTIN_CLIENT_ID.filter(|s| !s.is_empty()).map(|id| (id.to_string(), false)))
}

/// A pasted Client ID, trimmed: 32 hex characters, or empty to go back to the built-in one.
fn check_client_id(input: &str) -> CmdResult<Option<String>> {
    let id = input.trim();
    if id.is_empty() {
        return Ok(None);
    }
    if id.len() != CLIENT_ID_LEN || !id.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!(
            "That doesn't look like a Client ID. It's {CLIENT_ID_LEN} letters and numbers, under your app's name on the Spotify dashboard."
        ));
    }
    Ok(Some(id.to_ascii_lowercase()))
}

const NOT_CONFIGURED: &str = "Set up your Spotify Client ID first (the steps are right here).";

/// Spotify answers 403 to "who is this?" when the account isn't on the Spotify app's User Management list.
const NOT_ALLOWED: &str = "Spotify won't let this account use this Spotify app: it isn't on the app's User Management \
list. Use your own Client ID (\"Use a different Spotify app\"), or ask whoever owns this one to add your Spotify email.";

fn me_err(e: impl std::fmt::Display) -> String {
    let s = e.to_string();
    if s.contains("403") { NOT_ALLOWED.into() } else { s }
}

fn new_client(app: &AppHandle, client_id: &str) -> CmdResult<AuthCodePkceSpotify> {
    let data_dir = app.path().app_data_dir().map_err(err)?;
    std::fs::create_dir_all(&data_dir).map_err(err)?;
    let oauth = OAuth {
        redirect_uri: redirect_uri(),
        scopes: SCOPES.iter().map(|s| s.to_string()).collect(),
        ..Default::default()
    };
    let config = Config {
        token_cached: true,
        token_refreshing: true,
        cache_path: data_dir.join(TOKEN_CACHE_FILE),
        ..Default::default()
    };
    Ok(AuthCodePkceSpotify::with_config(Credentials::new_pkce(client_id), oauth, config))
}

/// The logged-in client, restoring a cached token on first use.
async fn client<'a>(
    app: &AppHandle,
    state: &'a SpotifyState,
) -> CmdResult<tokio::sync::MutexGuard<'a, Option<AuthCodePkceSpotify>>> {
    let mut guard = state.client.lock().await;
    if guard.is_none()
        && let Some((id, _)) = client_id(app)
    {
        let c = new_client(app, &id)?;
        if let Ok(Some(token)) = c.read_token_cache(true).await {
            *c.get_token().lock().await.map_err(|_| "token lock poisoned")? = Some(token);
            *guard = Some(c);
        }
    }
    Ok(guard)
}

async fn profile(c: &AuthCodePkceSpotify) -> CmdResult<Profile> {
    let me = c.me().await.map_err(me_err)?;
    Ok(Profile { name: me.display_name.unwrap_or_else(|| me.id.to_string()) })
}

/* ---------- commands ---------- */

#[tauri::command]
pub async fn spotify_status(app: AppHandle, state: State<'_, SpotifyState>) -> CmdResult<Status> {
    let guard = client(&app, &state).await?;
    let user = match guard.as_ref() {
        Some(c) => profile(c).await.ok(),
        None => None,
    };
    let id = client_id(&app);
    Ok(Status {
        configured: id.is_some(),
        own_client_id: id.as_ref().is_some_and(|(_, own)| *own),
        client_id: id.map(|(id, _)| id),
        redirect_uri: redirect_uri(),
        user,
    })
}

/// Saves this player's own Client ID (empty: back to the built-in one, if any). A different Spotify app means
/// logging in again, so this also logs out.
#[tauri::command]
pub async fn spotify_set_client_id(app: AppHandle, state: State<'_, SpotifyState>, client_id: String) -> CmdResult<()> {
    let settings = AppSettings { client_id: check_client_id(&client_id)? };
    let path = settings_path(&app)?;
    std::fs::create_dir_all(path.parent().expect("settings file has a parent")).map_err(err)?;
    std::fs::write(&path, serde_json::to_string_pretty(&settings).map_err(err)?).map_err(err)?;
    spotify_logout(app, state).await
}

/// Opens the Spotify developer dashboard in the browser, for the Client ID setup.
#[tauri::command]
pub fn spotify_open_dashboard(app: AppHandle) -> CmdResult<()> {
    app.opener().open_url(DASHBOARD_URL, None::<&str>).map_err(err)
}

#[tauri::command]
pub async fn spotify_login(app: AppHandle, state: State<'_, SpotifyState>) -> CmdResult<Profile> {
    let (id, _) = client_id(&app).ok_or(NOT_CONFIGURED)?;
    let mut c = new_client(&app, &id)?;
    let url = c.get_authorize_url(None).map_err(err)?;

    if let Some(old) = state.oauth_port.lock().expect("port lock").take() {
        let _ = tauri_plugin_oauth::cancel(old);
    }
    let (tx, rx) = tokio::sync::oneshot::channel::<String>();
    let mut tx = Some(tx);
    let port = tauri_plugin_oauth::start_with_config(
        OauthConfig { ports: Some(vec![REDIRECT_PORT]), response: Some(LOGIN_DONE_HTML.into()), redirect_uri: None },
        move |url| {
            if let Some(tx) = tx.take() {
                let _ = tx.send(url);
            }
        },
    )
    .map_err(|e| format!("Couldn't listen on port {REDIRECT_PORT} for the Spotify login: {e}"))?;
    *state.oauth_port.lock().expect("port lock") = Some(port);

    app.opener().open_url(url, None::<&str>).map_err(err)?;
    let got = tokio::time::timeout(LOGIN_TIMEOUT, rx).await;
    state.oauth_port.lock().expect("port lock").take();
    let url = got.map_err(|_| "Spotify login timed out.")?.map_err(|_| "Spotify login was interrupted.")?;

    let code = c.parse_response_code(&url).ok_or("Spotify login was cancelled.")?;
    c.request_token(&code).await.map_err(err)?;
    let p = profile(&c).await?;
    *state.client.lock().await = Some(c);
    Ok(p)
}

#[tauri::command]
pub async fn spotify_logout(app: AppHandle, state: State<'_, SpotifyState>) -> CmdResult<()> {
    *state.client.lock().await = None;
    let cache = app.path().app_data_dir().map_err(err)?.join(TOKEN_CACHE_FILE);
    match std::fs::remove_file(cache) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(err(e)),
        _ => Ok(()),
    }
}

#[tauri::command]
pub async fn spotify_devices(app: AppHandle, state: State<'_, SpotifyState>) -> CmdResult<Vec<Device>> {
    let guard = client(&app, &state).await?;
    let c = guard.as_ref().ok_or("Log into Spotify first.")?;
    let devices = c.device().await.map_err(err)?;
    Ok(devices
        .into_iter()
        .filter(|d| !d.is_restricted)
        .filter_map(|d| {
            Some(Device {
                id: d.id?,
                name: d.name,
                kind: format!("{:?}", d._type),
                active: d.is_active,
                volume: d.volume_percent,
            })
        })
        .collect())
}

/// Play `uri` from `position_ms` on a Spotify Connect device (Premium only).
#[tauri::command]
pub async fn spotify_play(
    app: AppHandle,
    state: State<'_, SpotifyState>,
    device_id: Option<String>,
    uri: String,
    position_ms: i64,
) -> CmdResult<()> {
    let guard = client(&app, &state).await?;
    let c = guard.as_ref().ok_or("Log into Spotify first.")?;
    let track = TrackId::from_uri(&uri).map_err(|_| "That's not a Spotify track.")?;
    c.start_uris_playback(
        [PlayableId::Track(track)],
        device_id.as_deref(),
        None,
        Some(chrono::Duration::milliseconds(position_ms)),
    )
    .await
    .map_err(playback_err)
}

#[tauri::command]
pub async fn spotify_pause(app: AppHandle, state: State<'_, SpotifyState>, device_id: Option<String>) -> CmdResult<()> {
    let guard = client(&app, &state).await?;
    let c = guard.as_ref().ok_or("Log into Spotify first.")?;
    c.pause_playback(device_id.as_deref()).await.map_err(playback_err)
}

/// Set a Spotify Connect device's volume, 0–100 (Premium only).
#[tauri::command]
pub async fn spotify_volume(
    app: AppHandle,
    state: State<'_, SpotifyState>,
    device_id: Option<String>,
    percent: u8,
) -> CmdResult<()> {
    let guard = client(&app, &state).await?;
    let c = guard.as_ref().ok_or("Log into Spotify first.")?;
    c.volume(percent.min(MAX_VOLUME), device_id.as_deref()).await.map_err(|e| {
        let s = e.to_string();
        if s.contains("403") {
            "This Spotify device doesn't let apps change its volume. Use its own volume control.".into()
        } else {
            playback_err(e)
        }
    })
}

fn playback_err(e: rspotify::ClientError) -> String {
    let s = e.to_string();
    if s.contains("404") {
        "No active Spotify device. Open Spotify on this computer or your phone, then pick it here.".into()
    } else if s.contains("403") {
        "Spotify refused playback. Playing through Spotify Connect needs Premium.".into()
    } else {
        s
    }
}

#[tauri::command]
pub async fn spotify_playlist(app: AppHandle, state: State<'_, SpotifyState>, link: String) -> CmdResult<LoadedPlaylist> {
    let id = parse_playlist_id(&link).ok_or("That doesn't look like a Spotify playlist link.")?;
    let guard = client(&app, &state).await?;
    let c = guard.as_ref().ok_or("Log into Spotify first.")?;
    load_playlist(c, id).await
}

async fn load_playlist(c: &AuthCodePkceSpotify, id: &str) -> CmdResult<LoadedPlaylist> {
    let pid = PlaylistId::from_id(id).map_err(err)?;
    let playlist = c.playlist(pid.clone(), None, Some(Market::FromToken)).await.map_err(playlist_err)?;
    let mut seen = HashSet::new();
    let mut tracks = Vec::new();
    let mut offset = 0;
    loop {
        let page = c
            .playlist_items_manual(pid.clone(), None, Some(Market::FromToken), Some(PAGE_SIZE), Some(offset))
            .await
            .map_err(playlist_err)?;
        for item in &page.items {
            if let Some(PlayableItem::Track(t)) = &item.item
                && let Some(track) = normalize(t)
                && seen.insert(track.uri.clone())
            {
                tracks.push(track);
            }
        }
        if page.next.is_none() {
            break;
        }
        offset += PAGE_SIZE;
    }
    Ok(LoadedPlaylist { name: playlist.name, tracks })
}

/// A random mix for a genre in `config::GENRES`, named "<Genre> (random mix)".
#[tauri::command]
pub async fn spotify_genre(app: AppHandle, state: State<'_, SpotifyState>, key: String) -> CmdResult<LoadedPlaylist> {
    let genre = GENRES.iter().find(|g| g.key == key).ok_or("Unknown genre.")?;
    let guard = client(&app, &state).await?;
    let c = guard.as_ref().ok_or("Log into Spotify to use genres.")?;
    let name = format!("{} (random mix)", genre.name);

    if let Some(id) = genre.playlist
        && let Ok(pl) = load_playlist(c, id).await
        && pl.tracks.len() >= MIN_TRACKS
    {
        return Ok(LoadedPlaylist { name, tracks: pl.tracks });
    }

    // Spotify search has no "random", so read pages from random spots in the top results.
    let mut offsets: Vec<u32> = (0..SEARCH_DEPTH / SEARCH_PAGE).map(|i| i * SEARCH_PAGE).collect();
    shuffle(&mut offsets);
    let mut seen = HashSet::new();
    let mut tracks = Vec::new();
    let mut last_err = None;
    for offset in offsets.into_iter().take(SEARCH_PAGES) {
        match c.search(genre.query, SearchType::Track, Some(Market::FromToken), None, Some(SEARCH_PAGE), Some(offset)).await {
            Ok(SearchResult::Tracks(page)) => {
                for t in &page.items {
                    // Skip duplicate versions of the same song too.
                    if let Some(track) = normalize(t)
                        && seen.insert(track.uri.clone())
                        && seen.insert(format!("{}|{}", track.name.to_lowercase(), track.artists.to_lowercase()))
                    {
                        tracks.push(track);
                    }
                }
            }
            Ok(_) => {}
            Err(e) => last_err = Some(e.to_string()),
        }
    }
    if tracks.len() < MIN_TRACKS {
        return Err(last_err.unwrap_or_else(|| format!("Spotify didn't return enough {} songs. Try again.", genre.name)));
    }
    Ok(LoadedPlaylist { name, tracks })
}

/// Fewest songs a mix needs (matches the engine's rule).
const MIN_TRACKS: usize = blind_rank_engine::rules::MIN_TRACKS;

fn shuffle<T>(items: &mut [T]) {
    let mut rng = blind_rank_engine::rng::Rng::new(getrandom::u64().unwrap_or(0));
    rng.shuffle(items);
}

/// Artist photo URLs by artist id, for backgrounds. Unknown ids map to nothing.
#[tauri::command]
pub async fn spotify_artist_images(
    app: AppHandle,
    state: State<'_, SpotifyState>,
    ids: Vec<String>,
) -> CmdResult<std::collections::HashMap<String, String>> {
    let mut out = std::collections::HashMap::new();
    let mut missing = Vec::new();
    {
        let cache = state.artist_images.lock().expect("cache lock");
        for id in ids.into_iter().take(ARTIST_BATCH) {
            match cache.get(&id) {
                Some(Some(url)) => {
                    out.insert(id, url.clone());
                }
                Some(None) => {}
                None => missing.push(id),
            }
        }
    }
    if missing.is_empty() {
        return Ok(out);
    }
    let guard = client(&app, &state).await?;
    let Some(c) = guard.as_ref() else { return Ok(out) };
    for id in missing {
        let Ok(aid) = ArtistId::from_id(id.as_str()) else { continue };
        let url = c.artist(aid).await.ok().and_then(|a| a.images.first().map(|i| i.url.clone()));
        if let Some(u) = &url {
            out.insert(id.clone(), u.clone());
        }
        state.artist_images.lock().expect("cache lock").insert(id, url);
    }
    Ok(out)
}

/// Most artist lookups per call, to go easy on Spotify's rate limits.
const ARTIST_BATCH: usize = 20;

/// Spotify's max page size for playlist items.
const PAGE_SIZE: u32 = 50;

fn playlist_err(e: rspotify::ClientError) -> String {
    let s = e.to_string();
    if s.contains("404") || s.contains("403") {
        "Spotify won't share that playlist with this app. Apps in Development Mode can only read \
         playlists the logged-in user owns or collaborates on."
            .into()
    } else {
        s
    }
}

fn normalize(t: &rspotify::model::FullTrack) -> Option<Track> {
    if t.is_local || t.is_playable == Some(false) {
        return None;
    }
    let id = t.id.as_ref()?;
    let images = &t.album.images;
    Some(Track {
        uri: id.uri(),
        name: t.name.clone(),
        artists: t.artists.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", "),
        art: images.first().map(|i| i.url.clone()).unwrap_or_default(),
        thumb: images.last().map(|i| i.url.clone()).unwrap_or_default(),
        dur: t.duration.num_milliseconds().max(0) as u64,
        artist_id: t.artists.first().and_then(|a| a.id.as_ref()).map(|id| id.id().to_string()).unwrap_or_default(),
    })
}

/// Accepts a playlist link, a `spotify:playlist:` URI, or a bare 22-character id.
pub fn parse_playlist_id(s: &str) -> Option<&str> {
    const MIN_ID_LEN: usize = 10;
    const BARE_ID_LEN: usize = 22;
    let s = s.trim();
    for marker in ["playlist/", "playlist:"] {
        if let Some(i) = s.find(marker) {
            let rest = &s[i + marker.len()..];
            let end = rest.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(rest.len());
            return (end >= MIN_ID_LEN).then(|| &rest[..end]);
        }
    }
    (s.len() == BARE_ID_LEN && s.chars().all(|c| c.is_ascii_alphanumeric())).then_some(s)
}

#[cfg(test)]
mod tests {
    use super::{NOT_ALLOWED, check_client_id, me_err, parse_playlist_id};

    #[test]
    fn client_ids() {
        let id = "ec03472bda0149ffb502fe08bfc3b4b0";
        assert_eq!(check_client_id(&format!("  {id}\n")), Ok(Some(id.to_string())));
        assert_eq!(check_client_id(&id.to_uppercase()), Ok(Some(id.to_string())));
        assert_eq!(check_client_id("   "), Ok(None)); // back to the built-in one
        assert!(check_client_id("ec03472bda0149ffb502fe08bfc3b4b").is_err()); // 31
        assert!(check_client_id("zz03472bda0149ffb502fe08bfc3b4b0").is_err()); // not hex
        assert!(check_client_id("my client secret is hunter2hunter2").is_err());
    }

    #[test]
    fn a_403_on_login_explains_the_allow_list() {
        assert_eq!(me_err("http error: status code 403 Forbidden"), NOT_ALLOWED);
        assert_eq!(me_err("http error: status code 500"), "http error: status code 500");
    }

    #[test]
    fn playlist_links() {
        let id = "37i9dQZF1DXcBWIGoYBM5M";
        assert_eq!(parse_playlist_id(&format!("https://open.spotify.com/playlist/{id}?si=abc")), Some(id));
        assert_eq!(parse_playlist_id(&format!("spotify:playlist:{id}")), Some(id));
        assert_eq!(parse_playlist_id(id), Some(id));
        assert_eq!(parse_playlist_id("https://open.spotify.com/album/xyz"), None);
        assert_eq!(parse_playlist_id("playlist/short"), None);
    }
}
