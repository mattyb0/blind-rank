//! Tauri commands for rooms. The work happens in `session.rs`; the transports are
//! `p2p.rs` (iroh) and `ws.rs` (a server).

use std::path::Path;
use std::sync::Arc;

use iroh::SecretKey;
use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::config::*;
use crate::p2p::Network;
use crate::session::{Session, Sink, Via};

struct UiSink(AppHandle);

impl Sink for UiSink {
    fn view(&self, view: Option<Value>) {
        let _ = self.0.emit(ROOM_EVENT, view);
    }

    fn error(&self, message: String) {
        let _ = self.0.emit(ERROR_EVENT, message);
    }
}

/// This device's iroh key, created on first run. A second copy on the same machine
/// (`BLIND_RANK_INSTANCE=2`) gets its own key so it counts as a different player.
fn load_key(data_dir: &Path) -> Result<SecretKey, String> {
    let file = match std::env::var(INSTANCE_ENV) {
        Ok(n) if !n.is_empty() => format!("{n}-{KEY_FILE}"),
        _ => KEY_FILE.to_string(),
    };
    let path = data_dir.join(file);
    if let Ok(bytes) = std::fs::read(&path)
        && let Ok(bytes) = <[u8; 32]>::try_from(bytes.as_slice())
    {
        return Ok(SecretKey::from_bytes(&bytes));
    }
    let key = SecretKey::generate();
    std::fs::create_dir_all(data_dir).map_err(|e| e.to_string())?;
    std::fs::write(&path, key.to_bytes()).map_err(|e| e.to_string())?;
    Ok(key)
}

pub fn setup(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let key = load_key(&app.path().app_data_dir()?)?;
    let session = Session::new(Arc::new(UiSink(app.clone())), key, Network::Public);
    let ticker = session.clone();
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(TICK_INTERVAL);
        loop {
            interval.tick().await;
            ticker.tick();
        }
    });
    app.manage(session);
    Ok(())
}

#[tauri::command]
/// `server` set: the room runs on that server. Unset: on this machine, peer to peer.
pub async fn game_create(session: State<'_, Session>, name: String, server: Option<String>) -> Result<Value, String> {
    session.host(&name, Via::from_option(server)).await
}

#[tauri::command]
pub async fn game_join(session: State<'_, Session>, code: String, name: String, server: Option<String>) -> Result<Value, String> {
    session.join(&code, &name, Via::from_option(server)).await
}

#[tauri::command]
pub fn game_view(session: State<'_, Session>) -> Option<Value> {
    session.view()
}

#[tauri::command]
pub fn game_act(session: State<'_, Session>, action: Value) -> Result<Option<Value>, String> {
    session.act(action)
}
