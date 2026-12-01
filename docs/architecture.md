# Architecture

## Layers

```
 UI (ui/, Vue + Nuxt UI)
   │  invoke commands / listen for "room-view"
   ▼
 Desktop app (src-tauri/)
   ├─ spotify.rs  login, playlists, Spotify Connect playback (this device only)
   ├─ game.rs     Tauri commands + events for rooms
   ├─ session.rs  host (runs a Room, ticks it) or guest (relays to a host)
   └─ net.rs      iroh wire protocol  ◀──── QUIC ────▶  other players' apps
         │
         ▼
 Engine (crates/engine/)  pure rules: Room, Action, View
```

`session.rs` holds this device's place in a room: **host** (runs the `Room`) or **guest** (relays to a remote host). `net.rs` is the wire protocol. `game.rs` turns both into Tauri commands and events.

## Online play (iroh)

- Every install has an iroh keypair (`iroh_secret.key` in the app data folder). Its public key, the **EndpointId**, is the device's player id when it joins rooms. QUIC authenticates it, so nobody can act as another player, and reconnecting keeps your board.
- A hosted room gets its **own endpoint**, keyed by `SHA-256("blind-rank/room-key/v1:" + code)`. Guests derive the same key from the **6-letter room code** they type, and iroh's default setup (n0 DNS/pkarr lookup) finds the host's relay and addresses from it.
- A connection starts through a **relay** (encrypted end to end; the relay can't read it) and upgrades to a direct UDP path by hole punching when the network allows. No port forwarding.
- Protocol: ALPN `blind-rank/1`, one bidirectional stream per guest, frames of `u32` big-endian length + JSON. Guest → host: `hello`, `act`. Host → guest: `view`, `error`, `kicked`, `closed`.
- The host's machine *is* the game. If the host leaves, the room closes for everyone (the engine's host handover only applies to a future server-hosted mode).
- Testing two players on one machine: run a second copy with `BLIND_RANK_INSTANCE=2` so it gets its own key.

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
- Boards are hidden for the first half of the game. After that, others see which spots are taken (not by what, and not the song being placed right now). Everything shows at results.
- Results: songs sorted by average spot, with unanimous songs and the most divisive one(s) flagged.
- At most 8 players. Nobody joins mid-game. If the host leaves, the first remaining player becomes host.

## Playback

Each device plays audio on its own Spotify account through **Spotify Connect**: the app tells that user's Spotify client (desktop, phone or speaker) to play the track from a given position. The engine only says what should be playing (`view.play`: uri, startMs, startedAt, clipMs). Each device works out its own offset from the host clock (`view.now`). See `spotify.md`.

## Trust model

The host's machine runs the engine, so the host could in principle read everyone's boards. That's fine for a game among friends. If that changes, the fix is a commit–reveal scheme for placements.

## UI

- `ui/src/store.js` holds the view and plays sound effects for what changed between views (`ui/src/sfx.js`, synthesized with Web Audio, no audio files).
- `ui/src/views/Backdrop.vue` draws the background: a scrolling collage of the playlist's covers and artist photos (from `view.playlist.covers` / `artists`), focused on the current song's cover and artist while a clip plays, with a blurred glow of the album art.
- Genre mixes are defined twice: `GENRES` in `src-tauri/src/config.rs` (queries, playlists) and `ui/src/store.js` (emoji, colours). Keys must match.
