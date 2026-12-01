# Architecture

## Layers

```
 UI (ui/, Vue + Nuxt UI)
   │  ui/src/api.js: one backend interface
   ├─ backend/tauri.js  desktop: Tauri commands + "room-view" events
   └─ backend/web.js    browser: websocket to the server that served the page
   ▼
 Desktop app (src-tauri/)                       Server (crates/server/)
   ├─ spotify.rs  login, playback (this device)    axum: websockets at /ws,
   ├─ game.rs     Tauri commands + events           optionally the built UI
   ├─ session.rs  this device's place in a room    one RoomHost per room code
   ├─ p2p.rs      iroh transport  ◀── QUIC ──▶ other desktop apps
   └─ ws.rs       websocket transport ──────────▶ server
         │                                          │
         ▼                                          ▼
 Rooms (crates/rooms/)  RoomHost, serve(), Link, wire messages. No networking.
         │
         ▼
 Engine (crates/engine/)  pure rules: Room, Action, View
```

**A room runs in exactly one place**: on the host's desktop (peer to peer) or on the server. Wherever it runs, a `RoomHost` owns the engine `Room` and one `Link` per connected player, and sends each player only their own view. Transports just turn their connections into links (`frames.rs` for byte streams, websocket pumps in `ws.rs` and the server), so adding a transport doesn't touch game code.

`session.rs` holds this device's place in a room: **hosting peer to peer** (it owns a `RoomHost`, and its own player is a link straight to the UI), or **a player** in a room run elsewhere, reached over iroh or on a server. Creating a room on a server makes you a player there; the server runs the engine.

## Wire protocol

The same JSON messages on every transport (`crates/rooms/src/protocol.rs`), tagged on `t`:

- Player → host: `hello { name, code?, token? }`, `create { name, token }` (servers only), `act { action }`.
- Host → player: `view { view }`, `error { message }`, `kicked`, `closed`.
- iroh: ALPN `blind-rank/1`, one bidirectional stream per player, frames of `u32` big-endian length + JSON. The connection picks the room and proves the player id, so `hello` carries just a name.
- Websockets: one JSON text message each, at `/ws`. The first message is `create` or `hello` with the room `code`. Players send a secret `token`; their id is `SHA-256("blind-rank/player-id/v1:" + token)` cut to 16 bytes, so rejoining keeps their board.

## Online play, peer to peer (iroh)

- Every install has an iroh keypair (`iroh_secret.key` in the app data folder). Its public key, the **EndpointId**, is the device's player id when it joins rooms. QUIC authenticates it, so nobody can act as another player, and reconnecting keeps your board. Its server token is derived from the same key.
- A hosted room gets its **own endpoint**, keyed by `SHA-256("blind-rank/room-key/v1:" + code)`. Guests derive the same key from the **6-letter room code** they type, and iroh's default setup (n0 DNS/pkarr lookup) finds the host's relay and addresses from it.
- A connection starts through a **relay** (encrypted end to end; the relay can't read it) and upgrades to a direct UDP path by hole punching when the network allows. No port forwarding.
- The host's machine *is* the game. If the host leaves, the room closes for everyone.
- Testing two players on one machine: run a second copy with `BLIND_RANK_INSTANCE=2` so it gets its own key.

## Online play on a server

- `npm run server` (or `cargo run -p blind-rank-server`) listens on `BLIND_RANK_ADDR` (default `0.0.0.0:8787`). `BLIND_RANK_UI=dist` also serves the built UI, so a browser can play.
- If the host leaves, the next player becomes host (the engine's handover). The last one out closes the room, and a room nobody is connected to is dropped after 15 minutes.
- Desktop: `api.createRoom(name, server)` / `api.joinRoom(code, name, server)` with a server URL. There's no UI for picking a server yet.
- Browser dev: `npm run server` plus `npm run dev`, then open http://localhost:5174 in a browser (Vite forwards `/ws`). Spotify isn't available in the browser yet; use the demo playlist.

## Engine contract

- `Room::new(code, host_id, host_name, settings, seed)`
- `room.join(id, name)` / `room.set_online(id, bool)`
- `room.act(actor_id, Action, now_ms) -> Result<Effect, GameError>`. `Effect::Kicked(id)` and `Effect::Closed` tell the transport what to do.
- `room.tick(now_ms) -> bool` runs passed deadlines (clip end, next song). Call it when `room.next_deadline()` passes, or on a short interval.
- `room.view(player_id, now_ms) -> View` is everything that player may see, as JSON-ready camelCase.

Actions are JSON tagged on `type`: `settings`, `playlist`, `start`, `place`, `select`, `skip`, `endclip`, `endgame`, `lobby`, `kick`, `leave`.

## Game rules (summary)

- The host picks the playlist and rules: song count (3–50), clip length (5–60 s), and where clips start (around the chorus, a fixed point, or random).
- A song moves on only when its clip is over **and** every player has placed it, then 1.5 s later.
- After a clip ends, anyone who hasn't locked in gets **think time** (3–120 s). When it runs out they're placed automatically: in the spot they had selected (`select` action), or a random open spot.
- The host can skip 15 s ahead, end a clip early, end the game, or remove players.
- What players see of each other's boards is a host setting (`boards`): **hidden** until the results, **halfway** (hidden for the first half, then which spots are taken; the default), or **always** (taken spots from the first song). "Taken" never says by what, and never counts the song being placed right now. Everything shows at results.
- Think time players see ends at `thinkEndsAt`; undecided players are placed 800 ms later (`THINK_GRACE_MS`), so a guest whose countdown lags the host's by network delay still gets the spot they picked. When a player's own countdown hits zero with a spot selected, their app also locks it in.
- Results: songs sorted by average spot, with unanimous songs and the most divisive one(s) flagged.
- At most 8 players. Nobody joins mid-game. If the host leaves, the first remaining player becomes host.

## Playback

Each device plays audio on its own Spotify account through **Spotify Connect**: the app tells that user's Spotify client (desktop, phone or speaker) to play the track from a given position. The engine only says what should be playing (`view.play`: uri, startMs, startedAt, clipMs). Each device works out its own offset from the host clock (`view.now`). See `spotify.md`.

## Trust model

The host's machine runs the engine, so the host could in principle read everyone's boards. That's fine for a game among friends. If that changes, the fix is a commit–reveal scheme for placements.

## UI

- `ui/src/store.js` holds the view and plays sound effects for what changed between views (`ui/src/sfx.js`, synthesized with Web Audio, no audio files).
- `ui/src/views/Backdrop.vue` draws the background: two slow theme-coloured gradients and a glow of the current album art (a 32px image scaled up), which cross-fades only when the song changes.
- Phases change through Vue's `<Transition mode="out-in">` in `App.vue`. A screen fading out reads `roomView()` (the last room view), since `store.view` is already null after leaving.
- Keep re-renders cheap: anything that follows the clock lives in `ClipStatus.vue`, which only re-renders when its text changes; the progress bar animates itself with the `v-countdown-bar` directive (`ui/src/directives.js`). List rows that rarely change use `v-memo`.
- Errors show as Nuxt UI toasts (`store.error` → `App.vue`), so they go away by themselves.

## UI tests

`npm run test:ui` (watch) or `npx vitest run`: Vitest + Vue Test Utils in happy-dom, mounting real components with Nuxt UI inside `UApp` (`ui/test/helpers.js`). The backend is mocked (`ui/test/setup.js`). Tests cover what players see (notices, board modes, picks) and render counts, so a change that starts redrawing on every clock tick fails a test.
- Genre mixes are defined twice: `GENRES` in `src-tauri/src/config.rs` (queries, playlists) and `ui/src/store.js` (emoji, colours). Keys must match.
