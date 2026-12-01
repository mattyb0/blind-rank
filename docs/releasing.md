# Releasing

`.github/workflows/release.yml` builds the app for Linux, Windows and macOS. It only runs when someone starts it by hand.

## Start a release

1. On GitHub, open **Actions > Release > Run workflow**, and pick the branch (usually `main`).
2. Choose **release**:
   - `published` (the default): publish the GitHub Release as soon as the builds pass. The repo is private, so only people with access to it can see releases. Send friends the files themselves.
   - `draft`: make a draft GitHub Release instead, which only collaborators with write access see until someone publishes it (`gh release edit vYEAR.MONTH.N --draft=false`).
   - `none`: just build. The three files appear under **Artifacts** on the run page for 14 days.

Or from a terminal: `gh workflow run release.yml` (add `-f release=draft` or `-f release=none` for the others).

## Versions

Releases use calendar versions, picked when the workflow runs: **YEAR.MONTH.N**, where N counts that month's releases from 1. So December 2026 goes `2026.12.1`, `2026.12.2`, …, and January starts again at `2027.1.1`. Months have no leading zero, so every version is valid semver (Tauri, Cargo, Windows file versions and macOS bundles all need that).

- The first job lists every release, drafts included, and every tag, and takes the next number (`.github/scripts/next-version.sh`, tested by `next-version.test.sh`). Drafts count because they have no git tag until they're published. Two runs never get the same number, because runs queue one at a time.
- Each build stamps the version into `src-tauri/tauri.conf.json` on the runner before building, so it shows in the Windows file properties and in macOS's About. It isn't committed back: the `version` in the repo (`0.1.0`) is a placeholder that local builds carry.
- A `draft` or `published` run tags the built commit `vYEAR.MONTH.N` and names the release "Blind Rank YEAR.MONTH.N". A `none` run reports the number it would use, but doesn't use it up.
- The app version says nothing about which builds can play together. That's the protocol id (`blind-rank/1` in `crates/rooms/src/protocol.rs`), which only changes when the wire format breaks.

The run tests the workspace on Linux, then runs `cargo build-app` on each OS, the same command as a local build. It checks each file (`.github/scripts/check-release.sh`) before uploading it. You can run that check on a local build too: `bash .github/scripts/check-release.sh release/*`.

## Spotify Client ID

The builds bake in the Client ID set as `SPOTIFY_CLIENT_ID` at the top of `.github/workflows/release.yml` (the repo owner's Spotify app). To use a different Spotify app, change it there in a normal commit. It isn't a secret: login uses PKCE with no client secret, and every build contains the ID anyway. Anyone who logs in with a release build must be on that app's User Management list in the Spotify dashboard (5 people in development mode).

## What friends see

None of the files are signed by a paid certificate, so each OS warns the first time:

- **Windows:** SmartScreen says "Windows protected your PC". Click **More info**, then **Run anyway**. The `.exe` needs WebView2, which ships with Windows 10 and 11.
- **macOS:** Apple Silicon only. The app is ad-hoc signed but not notarized, so the first open is blocked. Open **System Settings > Privacy & Security** and click **Open Anyway**. If macOS says the app is damaged, run `xattr -dr com.apple.quarantine "/Applications/Blind Rank.app"`.
- **Linux:** `chmod +x` the AppImage first. It's built on Ubuntu 22.04, so it runs on that and newer distros.
