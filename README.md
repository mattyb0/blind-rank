# Blind Rank

Blind-rank songs from a Spotify playlist with friends. Every song plays a clip, and everyone locks it into a spot on their board before the next one, with no moving it later. At the end comes the big reveal: everyone's lists, a group ranking, and which songs were unanimous or most divisive.

This is a desktop app (Tauri 2 + Rust + Vue/Nuxt UI). One player hosts a room and shares its 6-letter code, and friends join over the internet. No server and no port forwarding needed. See [docs/roadmap.md](docs/roadmap.md).

## How a game works

1. The host creates a room and picks the music: a genre mix (Rock, K-pop, 2010s pop), a playlist, or demo songs. Then sets the rules: how many songs, listening time, think time and where clips start.
2. Friends join with the 6-letter room code (up to 8 players).
3. Each song plays a clip. Pick a spot and lock it in. When the clip ends, anyone still deciding gets the think time, then is placed automatically (in their selected spot, or a random open one).
4. Other boards stay hidden for the first half. After that you see which spots are taken, not by what.
5. **The big reveal:** a podium, the group ranking, and the unanimous and most divisive songs.

## Run it

```bash
npm install
npm run app
```

You need Rust, Node 18+ and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS.

To try it without Spotify, create a room and choose **Use demo songs**.

## Build a copy to share

```bash
cargo build-app
```

This builds for the OS you run it on and puts one file in `release/`: a `.exe` on Windows, an `.AppImage` on Linux, a `.dmg` on macOS. Send that file to friends on the same OS. A Spotify Client ID in `.env` is baked in, if you set one. To build all three at once on GitHub, see [docs/releasing.md](docs/releasing.md).

## Spotify

Each player makes a free Spotify developer app once and pastes its Client ID in the app; the home screen shows the steps (Spotify only lets 5 hand-added accounts use someone else's app). Playback goes through Spotify Connect, so each player needs Premium and Spotify open on some device. Full steps: [docs/spotify.md](docs/spotify.md).

## Docs

- [AGENTS.md](AGENTS.md): how to work in this repo (people and AI agents)
- [docs/architecture.md](docs/architecture.md): layers, engine contract, game rules
- [docs/decisions.md](docs/decisions.md): why things are the way they are
- [docs/roadmap.md](docs/roadmap.md): what's done and what's next
