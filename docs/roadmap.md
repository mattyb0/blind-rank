# Roadmap

Status as of the rewrite branch. Update this when you finish or start something big.

## Done

- [x] Rust engine with the old server's rules, plus tests
- [x] Tauri 2 shell, Spotify PKCE login through a loopback redirect, token cache
- [x] Playlist loading (handles Spotify's 2026 `/items` rename)
- [x] Spotify Connect playback (device picker, play from position, pause at clip end)
- [x] Nuxt UI screens: home, lobby, game, results (single device)

## Next

1. **Verify the spike on real hardware.** Login, device list and clip playback on Linux, Windows and macOS.
2. **P2P transport with iroh.** The host shares a ticket or room code; guests connect, send actions and receive their views. Handle reconnects (`set_online`) and kicks (`Effect::Kicked`). The relay falls back to n0's public relays; self-host one later.
3. **Join flow in the UI.** Enter a code or ticket, and show connection state.
4. **Clock sync.** Guests estimate the host clock offset (ping/pong) so clips line up.
5. **Packaging.** CI builds for Linux (AppImage/deb), Windows (msi) and macOS (dmg), with the Client ID baked in at build time.

## Later

- Hosted version: a headless Rust server (axum + websockets) running the same engine, serving `ui/` to browsers. Browser players could use the Web Playback SDK.
- Host migration when the host drops (snapshot the `Room` and elect a new host).
- Web Playback SDK inside the Windows webview (WebView2 has Widevine) as a second playback option.
- Spectator mode, more than 8 players, custom chorus timing.

## Open questions

- Should guests without Premium hear anything? Today they rely on the host's speaker.
- Spotify Development Mode allows 5 allowlisted users per Client ID. Do we ask everyone to bring their own Client ID, or apply for an extended quota?
