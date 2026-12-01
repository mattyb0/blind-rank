# Blind Rank

Blind-rank songs from a Spotify playlist with friends. Every song plays a clip, and everyone locks it into a spot on their board before the next one, with no moving it later. At the end comes the big reveal: everyone's lists, a group ranking, and which songs were unanimous or most divisive.

This is a desktop app (Tauri 2 + Rust + Vue/Nuxt UI). One player hosts a room and shares its 6-letter code, and friends join over the internet. No server and no port forwarding needed. See [docs/roadmap.md](docs/roadmap.md).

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

This builds for the OS you run it on and puts one file in `release/`: a `.exe` on Windows, an `.AppImage` on Linux, a `.dmg` on macOS. Send that file to friends on the same OS. The Spotify Client ID from `.env` is baked in.

## Spotify

Whoever builds the app sets up a Spotify developer app once and puts its Client ID in `.env` (copy `.env.example`). Friends just click **Log in with Spotify**. Playback goes through Spotify Connect, so each player needs Premium and Spotify open on some device. Full steps: [docs/spotify.md](docs/spotify.md).

## Docs

- [AGENTS.md](AGENTS.md): how to work in this repo (people and AI agents)
- [docs/architecture.md](docs/architecture.md): layers, engine contract, game rules
- [docs/decisions.md](docs/decisions.md): why things are the way they are
- [docs/roadmap.md](docs/roadmap.md): what's done and what's next
