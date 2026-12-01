# Roadmap

Status as of the rewrite branch. Update this when you finish or start something big.

## Done

- [x] Rust engine with the old server's rules, plus tests
- [x] Tauri 2 shell, Spotify PKCE login through a loopback redirect, token cache
- [x] Playlist loading (handles Spotify's 2026 `/items` rename)
- [x] Spotify Connect playback (device picker, play from position, pause at clip end)
- [x] Nuxt UI screens: home, lobby, game, results
- [x] Online rooms over iroh: 6-letter room codes with no lookup server, plus reconnects and kicks (tested on loopback and over n0's public relays)
- [x] Ported from upstream main: think timer with auto-place, genre mixes (Rock, K-pop, 2010s pop), artist-photo background (now for every game, not just K-pop)
- [x] UX remake: animated collage backdrop with album glow, glass panels, pin-input join, sliders, keyboard picking (1–9, Enter), podium reveal with confetti, synthesized sound effects, and a volume control for music (Spotify device volume) and effects
- [x] Spotify login on the home screen, with the one-time Client ID setup inline
- [x] `cargo build-app`: one shareable file per OS (Windows .exe, Linux AppImage, macOS .dmg)
- [x] Manual release workflow (`.github/workflows/release.yml`, see `docs/releasing.md`): `cargo build-app` on Linux, Windows and macOS runners, optional GitHub Release
- [x] Transport-agnostic rooms (`crates/rooms`): the same room code runs peer to peer and on a server. A first headless server (`crates/server`, axum websockets) that desktop apps and browsers can both play on

## Next

1. **Verify on real hardware.** Login, devices and clip playback on Linux, Windows and macOS, plus an online game between two networks.
2. **Clock sync.** Guests estimate the host clock offset (ping/pong) so clips line up. Today a guest assumes zero latency.
3. **Self-hosted iroh relay** on the VPS, so we don't depend on n0's public relays.
4. **Server rooms in the UI.** A way to pick "on the server" when creating or joining, plus deploying `crates/server` to the VPS (Docker, behind Traefik on wss).
5. **First release run.** A repo admin adds the `SPOTIFY_CLIENT_ID` secret, then someone runs the Release workflow and tries each file on its OS. The workflow hasn't run on GitHub yet.
6. **PR checks.** A cheap workflow on pull requests: `cargo test --workspace` and `npm run build` on Linux.

## Later

- Hosted version, the rest: Spotify login and Web Playback SDK for browser players (the server already serves `ui/` and runs rooms).
- Host migration when the host drops (snapshot the `Room` and elect a new host).
- Web Playback SDK inside the Windows webview (WebView2 has Widevine) as a second playback option.
- Spectator mode, more than 8 players, custom chorus timing.

## Open questions

- Should guests without Premium hear anything? Today they rely on the host's speaker.
- Spotify Development Mode allows 5 allowlisted users per Client ID. Do we ask everyone to bring their own Client ID, or apply for an extended quota?
