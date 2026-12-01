# Blind Rank

Blind-rank songs from your own Spotify playlist with friends, each on their own device. Every song plays a clip (starting around the chorus) and everyone locks it into a spot on their board before the next one. No moving songs later.

## How a game works

1. The host creates a room and picks the songs: either a playlist link, or a genre (Rock, K-pop or 2010s pop) for a random mix found with Spotify search. Then the host sets the rules: how many songs, how long each clip plays (5–60s), think time (3–120s), and where clips start.
2. Friends join with the 4-letter code or the share link (up to 8 players).
3. Each song shows its title and artist. You get the **full clip** to decide, plus the **think time** once it ends. Anyone who hasn't locked in when think time runs out is placed automatically: in the spot they had selected, or a random open spot if they hadn't picked one. The host can skip ahead 15s or end a clip early.
4. For the first half of the game, other players' boards are hidden. You only see whether they've locked in yet.
5. From the halfway point on, other boards show a filled bar in every spot that has a song ranked in it, but not which song. The song being placed right now isn't shown until the next one starts.
6. **The big reveal** at the end: everyone's full lists, a group ranking, and which songs were unanimous or most divisive.

Anyone can quit mid-game. The host's **End game for everyone** sends the room back to the lobby, and anyone else's **Leave game** removes just them.

## Run it on your computer

```
node server.js
```

Open http://127.0.0.1:5173/ (use `127.0.0.1`, not `localhost`, because Spotify rejects `localhost` redirect URIs). Want to try it without Spotify? Open http://127.0.0.1:5173/?demo.

Other devices on your Wi-Fi can join at `http://<your-computer's-IP>:5173/?room=CODE` and rank, but **they can't log into Spotify** that way. Spotify only allows login on `https://` pages or `127.0.0.1`. That's fine if you're all in one room listening to the host's speaker. If everyone needs their own audio, host it online (below).

## Host it online (so everyone can log in and hear audio on their own device)

Any Node host with HTTPS works. With [Render](https://render.com) (free tier):

1. Put these files in a GitHub repo.
2. On Render: **New → Web Service**, then pick the repo. Build command: *(leave empty)*. Start command: `node server.js`.
3. Add the environment variable `SPOTIFY_CLIENT_ID` = your Client ID, so nobody has to paste it in.
4. Add `https://<your-app>.onrender.com/` as a Redirect URI in your Spotify app.

Rooms are kept in memory, so restarting the server ends any open games.

## One-time Spotify setup

1. Go to https://developer.spotify.com/dashboard and click **Create app**.
2. Redirect URIs: `http://127.0.0.1:5173/` and, if you host online, `https://<your-app>/`.
3. Tick **Web API** and **Web Playback SDK**, then save.
4. Copy the **Client ID**. Either set it as `SPOTIFY_CLIENT_ID` on the server, or paste it into the ⚙ menu when you host. Everyone who joins your room uses it automatically.
5. Under **User Management**, add the Spotify email of everyone who will log in.

## Can everyone log in with their own Spotify?

Yes. Each device logs in on its own, and its Spotify token never leaves that device. Spotify's 2026 Development Mode rules set the limits:

- **At most 5 Spotify accounts** can log in, and each must be added under User Management. Anyone else can still join and rank, just without audio on their device.
- **The app owner's account needs Premium.**
- **Full songs need Premium** on that device's account. Without it, the app falls back to Spotify's embed player. That plays full songs if you're logged into spotify.com in the same browser, and 30-second previews otherwise.
- **Only the host needs access to the playlist.** The app can only read playlists the logged-in user owns or collaborates on. The host's device loads it and shares the song list through the server.
- **Chorus timing is estimated.** Spotify no longer gives new apps song-section data, so "Around the chorus" starts ~30% into the track, clamped between 0:40 and 1:15.

## Add-ons

Any `.js` file in `addons/` is loaded after the app. Delete a file to remove it.

- `addons/kpop-bg.js`: in K-pop games, the background becomes a moving collage of group photos. While a song plays, it shows only that artist's photo and album covers. Everything comes from the K-pop playlist: each song's main artist (not featured artists) and only album covers that are on the playlist. Without access to the playlist, it shows the covers of songs played so far.
