# Releasing

`.github/workflows/release.yml` builds the app for Linux, Windows and macOS. It only runs when someone starts it by hand.

## Start a release

1. On GitHub, open **Actions > Release > Run workflow**, and pick the branch (usually `main`).
2. Choose **release**:
   - `none`: just build. The three files appear under **Artifacts** on the run page for 14 days.
   - `draft`: also make a draft GitHub Release, which only collaborators see until someone publishes it.
   - `published`: make a public release straight away.
3. For `draft` or `published`, set **tag** (e.g. `v0.1.0`). The workflow creates the tag on the commit it built. Bump `version` in `src-tauri/tauri.conf.json` first, or the run warns that they don't match.

Or from a terminal: `gh workflow run release.yml -f release=draft -f tag=v0.1.0`.

The run tests the workspace on Linux, then runs `cargo build-app` on each OS, the same command as a local build. It checks each file (`.github/scripts/check-release.sh`) before uploading it. You can run that check on a local build too: `bash .github/scripts/check-release.sh release/*`.

## Spotify Client ID

The builds bake in the `SPOTIFY_CLIENT_ID` repo secret. A repo admin adds it under **Settings > Secrets and variables > Actions > New repository secret**. Without it the builds still succeed, but they can't log in to Spotify, and the run summary says so.

## What friends see

None of the files are signed by a paid certificate, so each OS warns the first time:

- **Windows:** SmartScreen says "Windows protected your PC". Click **More info**, then **Run anyway**. The `.exe` needs WebView2, which ships with Windows 10 and 11.
- **macOS:** Apple Silicon only. The app is ad-hoc signed but not notarized, so the first open is blocked. Open **System Settings > Privacy & Security** and click **Open Anyway**. If macOS says the app is damaged, run `xattr -dr com.apple.quarantine "/Applications/Blind Rank.app"`.
- **Linux:** `chmod +x` the AppImage first. It's built on Ubuntu 22.04, so it runs on that and newer distros.
