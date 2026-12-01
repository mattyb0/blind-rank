//! `cargo build-app` builds one shareable file for the OS it runs on and puts it in `release/`:
//!
//! - Windows: a single `.exe` (needs WebView2, which ships with Windows 10 and 11)
//! - Linux:   an `.AppImage`
//! - macOS:   a `.dmg`
//!
//! Needs Node/npm for the UI. Set `SPOTIFY_CLIENT_ID` to bake a Client ID in.

use std::env::consts::{ARCH, OS};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const OUT_DIR: &str = "release";
const APP_NAME: &str = "Blind-Rank";
/// The app crate's binary name (package name in src-tauri/Cargo.toml).
const BIN_NAME: &str = "blind-rank";

fn main() -> ExitCode {
    let task = std::env::args().nth(1);
    let result = match task.as_deref() {
        Some("build-app") => build_app(),
        _ => Err("usage: cargo build-app".into()),
    };
    match result {
        Ok(path) => {
            println!("\nBuilt {}", path.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("\nbuild-app failed: {e}");
            ExitCode::FAILURE
        }
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits in the workspace").to_path_buf()
}

/// npm and npx are .cmd scripts on Windows.
fn node_tool(name: &str) -> String {
    if cfg!(windows) { format!("{name}.cmd") } else { name.to_string() }
}

fn run(cmd: &mut Command) -> Result<(), String> {
    println!("> {cmd:?}");
    let status = cmd.status().map_err(|e| format!("couldn't start {:?}: {e}", cmd.get_program()))?;
    if status.success() { Ok(()) } else { Err(format!("{:?} exited with {status}", cmd.get_program())) }
}

fn build_app() -> Result<PathBuf, String> {
    let root = root();
    let target = root.join("target").join("release");

    if !root.join("node_modules").exists() {
        run(Command::new(node_tool("npm")).arg("ci").current_dir(&root))?;
    }

    // (extra `tauri build` args, where the result lands, file extension)
    let (args, ext): (&[&str], &str) = match OS {
        "windows" => (&["--no-bundle"], "exe"),
        "linux" => (&["--bundles", "appimage"], "AppImage"),
        "macos" => (&["--bundles", "dmg"], "dmg"),
        other => return Err(format!("no build recipe for {other}")),
    };

    let mut tauri = Command::new(node_tool("npx"));
    tauri.args(["tauri", "build"]).args(args).current_dir(&root);
    if OS == "linux" && std::env::var_os("NO_STRIP").is_none() {
        // linuxdeploy's bundled strip can't read newer ELF sections (e.g. .relr.dyn on Arch).
        tauri.env("NO_STRIP", "1");
    }
    run(&mut tauri)?;

    let built = match OS {
        "windows" => target.join(format!("{BIN_NAME}.exe")),
        "linux" => newest_with_ext(&target.join("bundle").join("appimage"), ext)?,
        _ => newest_with_ext(&target.join("bundle").join("dmg"), ext)?,
    };

    let out_dir = root.join(OUT_DIR);
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    let out = out_dir.join(format!("{APP_NAME}-{OS}-{ARCH}.{ext}"));
    fs::copy(&built, &out).map_err(|e| format!("copying {}: {e}", built.display()))?;
    Ok(out)
}

fn newest_with_ext(dir: &Path, ext: &str) -> Result<PathBuf, String> {
    fs::read_dir(dir)
        .map_err(|e| format!("reading {}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == ext))
        .max_by_key(|p| fs::metadata(p).and_then(|m| m.modified()).ok())
        .ok_or_else(|| format!("no .{ext} found in {}", dir.display()))
}
