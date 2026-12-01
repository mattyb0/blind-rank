fn main() {
    // config.rs bakes SPOTIFY_CLIENT_ID in with option_env!, so rebuild when it changes.
    println!("cargo:rerun-if-env-changed=SPOTIFY_CLIENT_ID");
    tauri_build::build()
}
