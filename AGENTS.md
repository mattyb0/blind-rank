# AGENTS.md

Instructions for anyone working in this repo, human or AI agent, whatever the tool. Read this first, then the docs that matter for your task.

## What this is

Blind Rank: friends rank songs from a Spotify playlist "blind". Each song plays a clip, and everyone locks it into a spot on their board before the next one, with no moving it later. It's a desktop app (Tauri 2) with a Rust game engine and a Vue + Nuxt UI frontend. Players connect peer to peer over iroh, or play in a room on a server (`crates/server`, websockets), which browsers can join too.

## Map

| Path | What |
|---|---|
| `crates/engine/` | Pure game rules: state, actions, per-player views, results. No I/O, no timers, no networking. |
| `crates/rooms/` | Room hosting for any transport: `RoomHost`, wire messages, links. No networking. |
| `crates/server/` | Hosted server: rooms over websockets, optionally serving the UI. |
| `src-tauri/` | Desktop app: Spotify (`spotify.rs`), this device's room (`session.rs`), transports (`p2p.rs` iroh, `ws.rs` server). |
| `xtask/` | Project commands behind cargo aliases (`cargo build-app`). |
| `ui/` | Frontend (Vite + Vue 3 + Nuxt UI). Built to `dist/`. |
| `docs/` | Architecture, roadmap, decisions, Spotify notes, releasing. Planning lives here. |
| `.github/` | The manual release workflow. See `docs/releasing.md`. |

## Commands

```bash
npm install                 # once
cp .env.example .env        # optional: bake in your SPOTIFY_CLIENT_ID (players can also paste one in the app; docs/spotify.md)
npm run app                 # run the desktop app in dev mode (Vite + Tauri)
cargo test --workspace      # all Rust tests (offline)
npx vitest run              # UI tests (npm test runs both)
cargo test -p blind-rank -- --ignored   # also the internet test (join by code via n0 relays)
npm run build               # frontend only
cargo build-app             # one shareable file for this OS, in release/
npm run server              # the hosted server on :8787 (rooms over websockets)
```

To test online play on one machine, start the app normally, then run a second copy with its own identity: `BLIND_RANK_INSTANCE=2 ./target/debug/blind-rank` (it uses the first copy's dev server).

Linux needs the Tauri system packages (webkit2gtk-4.1, libsoup3). See https://v2.tauri.app/start/prerequisites/.

## Rules of the codebase

- **Game rules go in `crates/engine` and nowhere else.** The UI and transports only send actions and render views. If you're writing an `if` about game state in the UI or in `src-tauri`, it probably belongs in the engine.
- **The engine stays pure.** Time comes in as a `now` argument (ms), randomness comes from the room's seeded `Rng`, and deadlines come out through `next_deadline()` / `tick()`. No `std::time`, threads or I/O inside it.
- **Hidden information is enforced by `Room::view`.** Never send a player more than their view. Every transport relies on this.
- **Transports stay dumb.** A transport turns connections into `Link`s and nothing else. Room logic goes in `crates/rooms` (shared by the desktop and the server), never in `p2p.rs`, `ws.rs` or the server's socket code. The UI only talks to `ui/src/api.js`, never to Tauri or a websocket directly.
- **Every rule change gets a test** in `crates/engine/src/tests.rs`, and every UI behaviour change a test in `ui/test/`.
- **No magic numbers.** Game tunables live in `crates/engine/src/rules.rs`, room-hosting constants in `crates/rooms/src/config.rs`, server tunables in `crates/server/src/config.rs`, app tunables in `src-tauri/src/config.rs`. `ui/src/rules.js` mirrors the engine limits for input bounds only.
- **Frontend style:** Vue Options API (no `<script setup>`), `<template>` before `<script>`, Nuxt UI components first, Tailwind classes, and every custom color needs light and dark values. Check Nuxt UI component APIs in their docs (https://ui.nuxt.com) rather than guessing.
- **Spotify tokens never leave the device they were issued on.** Never log them, send them to peers or commit them. Never commit secrets or `.env` files. A Spotify Client ID isn't a secret (login uses PKCE, and every build contains it): the release workflow sets the owner's ID, and the repo is private, so keep it out of anything public.
- **Don't use librespot** or any other unofficial Spotify streaming. See `docs/decisions.md`.

## Working with others

Several people, and their agents, may work here at once.

- Work on a branch. Keep commits small and focused, with messages that say what changed and why.
- Before starting a sizeable piece, check `docs/roadmap.md` and open PRs, so two people don't build the same thing.
- When you make a design decision, add a short entry to `docs/decisions.md`: the decision, why, and what was rejected.
- When you finish a roadmap item, update `docs/roadmap.md` in the same PR.
- Keep docs short and current. Delete outdated text rather than piling notes on top.
- Run `cargo test --workspace` and `npm run build` before you push.
