# Roadmap

Status as of the rewrite branch. Update this when you finish or start something big.

## Done

- [x] Rust engine with the old server's rules, plus tests
- [x] Tauri 2 shell, Spotify PKCE login through a loopback redirect, token cache
- [x] Playlist loading (handles Spotify's 2026 `/items` rename)
- [x] Spotify Connect playback (device picker, play from position, pause at clip end)
- [x] Nuxt UI screens: home, lobby, game, results
- [x] Online rooms over iroh: the host shares a ticket, guests join by pasting it, with reconnects and kicks (loopback-tested)
- [x] `cargo build-app`: one shareable file per OS (Windows .exe, Linux AppImage, macOS .dmg)

## Next

1. **Verify on real hardware.** Login, devices and clip playback on Linux, Windows and macOS, plus an online game between two networks.
2. **Clock sync.** Guests estimate the host clock offset (ping/pong) so clips line up. Today a guest assumes zero latency.
3. **Short room codes.** A ticket is a 64-character key. A small lookup service on the VPS could map 4-letter codes to tickets.
4. **Self-hosted iroh relay** on the VPS, so we don't depend on n0's public relays.
5. **CI release builds** running `cargo build-app` on Windows, macOS and Linux runners, with the Client ID as a secret.

## Later

- Hosted version: a headless Rust server (axum + websockets) running the same engine, serving `ui/` to browsers. Browser players could use the Web Playback SDK.
- Host migration when the host drops (snapshot the `Room` and elect a new host).
- Web Playback SDK inside the Windows webview (WebView2 has Widevine) as a second playback option.
- Spectator mode, more than 8 players, custom chorus timing.

## Open questions

- Should guests without Premium hear anything? Today they rely on the host's speaker.
- Spotify Development Mode allows 5 allowlisted users per Client ID. Do we ask everyone to bring their own Client ID, or apply for an extended quota?
