# Blind Rank

Blind-rank songs from a Spotify playlist with friends. Every song plays a clip, and everyone locks it into a spot on their board before the next one, with no moving it later. At the end comes the big reveal: everyone's lists, a group ranking, and which songs were unanimous or most divisive.

This is a desktop app (Tauri 2 + Rust + Vue/Nuxt UI), currently being rewritten. Today a room runs on one computer; online play is next. See [docs/roadmap.md](docs/roadmap.md).

## Run it

```bash
npm install
npm run app
```

You need Rust, Node 18+ and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS.

To try it without Spotify, create a room and choose **Use demo songs**.

## Spotify

Set up a Spotify app once and paste its Client ID into the app. Playback goes through Spotify Connect, so each player needs Premium and Spotify open on some device. Full steps: [docs/spotify.md](docs/spotify.md).

## Docs

- [AGENTS.md](AGENTS.md): how to work in this repo (people and AI agents)
- [docs/architecture.md](docs/architecture.md): layers, engine contract, game rules
- [docs/decisions.md](docs/decisions.md): why things are the way they are
- [docs/roadmap.md](docs/roadmap.md): what's done and what's next
