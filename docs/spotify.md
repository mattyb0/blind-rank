# Spotify

## One-time setup

1. Go to https://developer.spotify.com/dashboard and choose **Create app**.
2. Add this Redirect URI exactly: `http://127.0.0.1:43821/callback`. The port is `REDIRECT_PORT` in `src-tauri/src/config.rs`.
3. Tick **Web API**, then save.
4. Copy the **Client ID**. Either paste it in the app (Spotify button → Client ID → Save), or bake it into a build with `SPOTIFY_CLIENT_ID=<id> npm run tauri build`.
5. Under **User Management**, add the Spotify account of everyone who will log in.

## Who needs what

- **Only the person who builds and shares the app** needs a Spotify developer app. Build with `SPOTIFY_CLIENT_ID=<id> cargo build-app` and friends just click **Log in with Spotify**.
- **Friends** need a Spotify account added under User Management (5 max), and Premium if they want audio on their own device.
- **Logging in is optional.** Anyone can join and rank without Spotify and listen on the host's speaker.
- A friend group over the limit can paste its own Client ID in the app ("change").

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
