# Spotify

## One-time setup (only whoever builds the app)

1. Go to https://developer.spotify.com/dashboard and open your app, or **Create app**.
2. Add this Redirect URI exactly: `http://127.0.0.1:43821/callback`. `127.0.0.1` means "this computer", so this one entry works for every player's copy. The port is `REDIRECT_PORT` in `src-tauri/src/config.rs`.
3. Tick **Web API**, then save.
4. Copy `.env.example` to `.env` in the repo root and set `SPOTIFY_CLIENT_ID` to your **Client ID**. Never put the client secret anywhere: the app uses PKCE and doesn't need it.
5. Build: `cargo build-app` (or `npm run app` for development). The ID is baked in, and players never type it.
6. Under **User Management**, add the Spotify email of each friend who'll log in (5 max).

A build without a Client ID shows players an error asking whoever built it to do the steps above. Everyone can still join and rank without Spotify, and listen on the host's speaker.

## Limits (Development Mode, 2026)

- At most 5 allowlisted users per Client ID, and the app owner needs Premium.
- Playback through Spotify Connect needs Premium on that player's account.
- Apps can only read playlists the logged-in user owns or collaborates on. Only the host needs that access, because the host shares the track list.
- `/me` no longer returns `product`, so the app can't tell in advance whether someone has Premium. A 403 on playback is the signal.
- Spotify no longer gives new apps song-section data, so "around the chorus" is estimated at 30% into the track, clamped to 0:40–1:15.

## How playback works

1. Log in once per device. The token is cached in the app data folder and refreshed automatically.
2. Pick a device under "Play on". It lists Spotify clients that are open on your account.
3. When a clip starts, the app calls Start Playback with the track and position. When the clip ends, it pauses.

## Research notes

| Option | Verdict |
|---|---|
| rspotify (Rust Web API client) | Used, for auth, playlists and playback control |
| tauri-plugin-oauth | Used, for the loopback redirect listener |
| Web Playback SDK in the webview | Windows only (WebView2 has Widevine). Optional later. |
| librespot (embedded player) | Not used, because of the terms risk |
| Real browser tab running the SDK on 127.0.0.1 | Fallback idea if Connect isn't enough |
