//! Bakes the Spotify Client ID into the app. It comes from the SPOTIFY_CLIENT_ID
//! environment variable, or else from a `.env` file in the repo root (gitignored).
//! Only the Client ID: the app uses PKCE, so it never needs (and must never ship) a
//! client secret.

use std::path::Path;

const VAR: &str = "SPOTIFY_CLIENT_ID";

fn main() {
    let env_file = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(".env");
    println!("cargo:rerun-if-env-changed={VAR}");
    println!("cargo:rerun-if-changed={}", env_file.display());

    if std::env::var_os(VAR).is_none()
        && let Some(id) = read_dotenv(&env_file, VAR)
    {
        println!("cargo:rustc-env={VAR}={id}");
    }
    tauri_build::build()
}

/// Minimal `.env` reader: `KEY=value` lines, optional quotes, `#` comments.
fn read_dotenv(path: &Path, key: &str) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    text.lines().find_map(|line| {
        let line = line.trim();
        let line = line.strip_prefix("export ").unwrap_or(line);
        let (k, v) = line.split_once('=')?;
        (k.trim() == key).then(|| v.trim().trim_matches(['"', '\'']).to_string()).filter(|v| !v.is_empty())
    })
}
