# Architecture

## Layers

```
 UI (ui/, Vue + Nuxt UI)
   │  invoke commands / listen for "room-view"
   ▼
 Desktop app (src-tauri/)
   ├─ spotify.rs  login, playlists, Spotify Connect playback (this device only)
   └─ game.rs     hosts a Room, ticks its deadlines, sends views
         │
         ▼
 Engine (crates/engine/)  pure rules: Room, Action, View
```

Planned: a **transport** layer between `game.rs` and remote players (iroh P2P for desktop, websockets for the hosted version). It carries `Action`s in and `View`s out. The engine doesn't change.

## Engine contract

- `Room::new(code, host_id, host_name, settings, seed)`
- `room.join(id, name)` / `room.set_online(id, bool)`
- `room.act(actor_id, Action, now_ms) -> Result<Effect, GameError>`. `Effect::Kicked(id)` and `Effect::Closed` tell the transport what to do.
- `room.tick(now_ms) -> bool` runs passed deadlines (clip end, next song). Call it when `room.next_deadline()` passes, or on a short interval.
- `room.view(player_id, now_ms) -> View` is everything that player may see, as JSON-ready camelCase.

Actions are JSON tagged on `type`: `settings`, `playlist`, `start`, `place`, `skip`, `endclip`, `endgame`, `lobby`, `kick`, `leave`.

## Game rules (summary)

- The host picks the playlist and rules: song count (3–50), clip length (5–60 s), and where clips start (around the chorus, a fixed point, or random).
- A song moves on only when its clip is over **and** every player has placed it, then 1.5 s later.
- The host can skip 15 s ahead, end a clip early, end the game, or remove players.
- Boards are hidden for the first half of the game. After that, others see which spots are taken (not by what, and not the song being placed right now). Everything shows at results.
- Results: songs sorted by average spot, with unanimous songs and the most divisive one(s) flagged.
- At most 8 players. Nobody joins mid-game. If the host leaves, the first remaining player becomes host.

## Playback

Each device plays audio on its own Spotify account through **Spotify Connect**: the app tells that user's Spotify client (desktop, phone or speaker) to play the track from a given position. The engine only says what should be playing (`view.play`: uri, startMs, startedAt, clipMs). Each device works out its own offset from the host clock (`view.now`). See `spotify.md`.

## Trust model

The host's machine runs the engine, so the host could in principle read everyone's boards. That's fine for a game among friends. If that changes, the fix is a commit–reveal scheme for placements.
