# Decisions

Newest first. Each entry: the decision, why, and what was rejected.

## 2026-11-30: Spotify Connect for playback, not librespot or the Web Playback SDK

The Web Playback SDK needs Widevine. Tauri's webviews only have it on Windows (WebView2); macOS WKWebView and Linux WebKitGTK don't. librespot works everywhere, but its own README says it's probably against Spotify's terms, and a ban would take out the shared Client ID. Spotify Connect through the official Web API works on every platform. The costs: Premium is needed, and a Spotify client has to be open somewhere.

## 2026-11-30: rspotify + tauri-plugin-oauth for Spotify

rspotify 0.16 supports PKCE (no client secret) and Spotify's February 2026 API changes. tauri-plugin-oauth runs a one-shot 127.0.0.1 listener for the redirect, which Spotify accepts. Deep-link redirects were rejected because they're flaky across platforms.

## 2026-11-30: Tauri 2 + Rust engine + Vue/Nuxt UI, rewriting the single-file app

Goal: a downloadable app first, a hosted version later. Tauri keeps the UI as web code, so the hosted version can serve the same UI. A Rust engine runs unchanged on a desktop host or a server. Rejected: **Nuxt** (server-first, and doesn't fit a desktop host), **egui** (no web UI to reuse, everything drawn by hand), **crossws/Nitro websockets** (would mean writing the rules in JS on the server).

## 2026-11-30: P2P via iroh (planned)

iroh gives QUIC connections with hole punching and a relay fallback that can be self-hosted. That covers playing over the internet without running a game server. Rejected for now: raw WebRTC (it needs a signaling server plus STUN/TURN) and trystero (depends on public trackers).

## 2026-11-30: The engine is pure and owns hidden information

All rules, deadlines and view filtering live in `crates/engine`. Time and randomness come in from outside (or from a seeded RNG inside the room). This makes it testable, and every transport gets "you can't see other boards" for free.
