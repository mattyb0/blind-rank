# Spotify

## One-time setup (each player)

A Spotify app in Development Mode only works for its owner and up to 5 accounts they add by hand; anyone else gets a 403 when logging in. So every player uses their own free Spotify app. The app's home screen shows these steps:

1. Open https://developer.spotify.com/dashboard (the app has a button for it), log in and **Create app**. Any name and description.
2. Add this Redirect URI exactly: `http://127.0.0.1:43821/callback`. The app shows it, ready to copy. The port is `REDIRECT_PORT` in `src-tauri/src/config.rs`.
3. Tick **Web API**, accept the terms, save.
4. Copy the **Client ID** (never the client secret: login uses PKCE and doesn't need it) and paste it in the app. It's saved in the app's config folder (`settings.json`) and wins over any built-in ID.
5. Optional: add friends' Spotify emails under **User Management** (5 max) so they can log in with your app instead of making their own.

"Use a different Spotify app" (under the login button) switches to another Client ID; a 403 at login says to do that. Logging in is optional: anyone can join and rank without Spotify and hear the host's speaker.

## Built-in Client ID (local builds)

For your own builds you can bake in an ID: copy `.env.example` to `.env`, set `SPOTIFY_CLIENT_ID`, and build (`cargo build-app` or `npm run app`). Players can still paste their own. Release builds ship without one (`SPOTIFY_CLIENT_ID: ""` in `.github/workflows/release.yml`).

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
