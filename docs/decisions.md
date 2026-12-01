# Decisions

Newest first. Each entry: the decision, why, and what was rejected.

## 2026-12-01: Every player brings their own Spotify Client ID

Release builds ship without a Client ID, and the home screen walks each player through making a free Spotify app and pasting its Client ID (saved in the app's config folder; a built-in `.env` ID still works for local builds, and a pasted one wins). Why: in Development Mode a Spotify app only works for 5 accounts its owner adds by hand, so the release with the owner's ID baked in gave everyone else a 403 at login (seen on Windows, 2026-12-01). A 403 at login now says so in plain words. This replaces the two Client ID entries below. Rejected: one shared app (the 5-account cap), and Spotify's extended quota (needs a registered business and a review).

## 2026-12-01: Calendar versions, picked by the release workflow

Releases are numbered YEAR.MONTH.N (2026.12.1, 2026.12.2, then 2027.1.1), worked out when the Release workflow runs and stamped into the build, rather than bumped by hand in three files. Nobody has to remember to bump anything, the number says when a build is from, and it can't drift from the tag. Months have no leading zero so the version stays valid semver. Rejected: manual semver (three files to keep in sync, and the old workflow only warned on a mismatch), and committing the stamped version back (noise commits and a write token in every run).

## 2026-12-01: The Spotify Client ID lives in the release workflow, not a secret

The owner's Client ID is set as `SPOTIFY_CLIENT_ID` at the top of `.github/workflows/release.yml`. A Client ID isn't a secret: login uses PKCE with no client secret, and every build contains the ID anyway. In the file it's visible to collaborators and changes with a normal commit; the repo is private, so it isn't public. Rejected: a repo secret (only changeable through settings, and invisible to collaborators checking which Spotify app a build uses). Local builds still take the ID from `.env`.

## 2026-11-30: Release builds: a manual workflow that runs `cargo build-app`

`.github/workflows/release.yml` runs only from `workflow_dispatch`, because the repo is private and macOS minutes cost ten times Linux ones. It tests once on Linux, then runs `cargo build-app` on one runner per OS, so CI and local builds can't drift, and publishes with `gh release`. macOS is Apple Silicon only: a universal build compiles everything twice, roughly doubling the macOS minutes, for Intel Macs that are almost gone. The app is ad-hoc signed (`signingIdentity: "-"`), because a completely unsigned app is reported as "damaged" on Apple Silicon. Notarizing needs a paid Apple account, so it's left for later. The AppImage is built on Ubuntu 22.04 for older glibc, and every file goes through `.github/scripts/check-release.sh` after a broken AppRun download once ended up inside an AppImage. Rejected: `tauri-apps/tauri-action` (a second build recipe beside the xtask, with its own file names and bundles), building the frontend once and sharing it (Vite takes seconds, less than an extra job), and running on push (pays for every commit).

## 2026-11-30: A calm backdrop, Vue's own transitions, and UI tests with render counts

The scrolling cover/artist collage was dropped. It rebuilt and cross-faded whenever its picture list changed (an artist photo loading was enough), tiled one or two pictures over and over, and kept large layers animating, which made the app laggy. The backdrop is now two slow gradients and an album-art glow that only changes with the song. Phase changes use Vue's `<Transition>`, and list changes `<TransitionGroup>`, rather than a rewrite or a custom animation system. Timer-driven UI re-renders only when its text changes, and the progress bar runs as a Web Animation from a directive. Vitest component tests check what players see and how often things render. Rejected: Playwright-style browser tests for now (slower, and Tauri's webview differs from the test browser anyway).

## 2026-11-30: One room layer, any transport (peer to peer and the VPS)

Room hosting lives in `crates/rooms`, with no networking in it. Every connection is turned into a `Link` (a pair of message channels), and one `RoomHost` runs the engine for whatever links are attached. The desktop app hosts peer to peer over iroh; `crates/server` hosts on the VPS over websockets; both use the same `RoomHost`, the same messages (`blind-rank/1`) and the same views. A desktop app can also play in a server room, and the UI talks to a backend interface (`ui/src/api.js`): Tauri on the desktop, a websocket to the server in a browser. So a server room can mix desktop and browser players. Server players are identified by a secret token they make (a desktop app derives it from its iroh key, a browser keeps a random one), and the server derives their player id from it. Rejected: a separate protocol for the server (desktop and browser players couldn't meet), browsers speaking iroh (they can't hole-punch, so it would be relay-only anyway), and accounts on the server (not needed for friends' games).

## 2026-11-30: The Spotify Client ID only comes from the build

`build.rs` bakes in `SPOTIFY_CLIENT_ID` from the environment or `.env`. Players never see or type a Client ID. A build without one shows a single error pointing to the setup. Rejected: an in-app Client ID field (confusing for friends). Only the Client ID is baked in, because PKCE needs no secret, and a secret in a shipped binary would be extractable.

## 2026-11-30: `cargo build-app` through an xtask

A collaborator on any OS should build a shareable copy with one cargo command. An `xtask` crate behind a cargo alias runs `tauri build` with the right bundle for the host OS and copies one file to `release/`. On Windows that's the plain `.exe` (WebView2 ships with Windows 10 and 11). Cross-compiling was rejected: Tauri bundles need the target OS's toolchain.

## 2026-11-30: NVIDIA + Wayland: turn off explicit sync, not WebKit's GPU renderer

WebKitGTK crashes with "Error 71 (Protocol error) dispatching to Wayland display" on NVIDIA + Wayland. The common fix, `WEBKIT_DISABLE_DMABUF_RENDERER=1`, works but forces slow CPU rendering, and the app lagged badly. `main.rs` instead sets `__NV_DISABLE_EXPLICIT_SYNC=1` when the NVIDIA driver is loaded, which avoids the crash and keeps the GPU renderer. Variables the user sets themselves win. Also: no `backdrop-filter` or large `blur` filters in the UI. They're slow in WebKitGTK.

## 2026-11-30: Room codes are iroh keys (no lookup server)

A room is hosted on an iroh key derived from its 6-letter code (`SHA-256("blind-rank/room-key/v1:" + code)`). A guest who types the code derives the same public key and connects. iroh's DNS lookup finds the relay and addresses, so no server of ours is involved. Trade-offs: anyone who knows a code can derive its key and could pose as that room's host, and two rooms worldwide with the same live code would clash (1 in 148 million per code). Fine for friends' games. If it ever isn't, a lookup service on the VPS can map codes to real host keys. Rejected: pasting a 64-character EndpointId ticket, because it was unintuitive.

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
