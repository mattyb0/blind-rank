//! Hosts a room on this machine. For now only this device plays in it; the network
//! transport (iroh) will feed remote players' actions into the same `Room`.

use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use blind_rank_engine::rng::Rng;
use blind_rank_engine::{Action, Effect, Room, Settings, View};
use tauri::{AppHandle, Emitter, State};

use crate::config::*;

#[derive(Default)]
pub struct Hosted {
    room: Option<Room>,
    /// This device's player id.
    me: String,
}

#[derive(Default, Clone)]
pub struct GameState(Arc<Mutex<Hosted>>);

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn seed() -> u64 {
    getrandom::u64().unwrap_or_else(|_| now_ms())
}

fn new_id(rng: &mut Rng) -> String {
    format!("{:016x}", rng.next_u64())
}

fn room_code(rng: &mut Rng) -> String {
    (0..ROOM_CODE_LEN)
        .map(|_| ROOM_CODE_ALPHABET[rng.below(ROOM_CODE_ALPHABET.len() as u64) as usize] as char)
        .collect()
}

impl GameState {
    /// Run room deadlines (clip end, next song) and push the new view to the UI.
    pub fn spawn_ticker(&self, app: AppHandle) {
        let state = self.clone();
        tauri::async_runtime::spawn(async move {
            let mut interval = tokio::time::interval(TICK_INTERVAL);
            loop {
                interval.tick().await;
                let view = {
                    let mut h = state.0.lock().expect("game lock");
                    let me = h.me.clone();
                    let now = now_ms();
                    h.room.as_mut().and_then(|room| room.tick(now).then(|| room.view(&me, now)))
                };
                if let Some(view) = view {
                    let _ = app.emit(ROOM_EVENT, view);
                }
            }
        });
    }
}

#[tauri::command]
pub fn game_create(state: State<'_, GameState>, name: String) -> View {
    let mut rng = Rng::new(seed());
    let me = new_id(&mut rng);
    let room = Room::new(room_code(&mut rng), me.clone(), &name, Settings::default(), rng.next_u64());
    let mut h = state.0.lock().expect("game lock");
    let view = room.view(&me, now_ms());
    *h = Hosted { room: Some(room), me };
    view
}

#[tauri::command]
pub fn game_view(state: State<'_, GameState>) -> Option<View> {
    let h = state.0.lock().expect("game lock");
    h.room.as_ref().map(|r| r.view(&h.me, now_ms()))
}

/// Apply one action from this device's player. Returns the new view, or `None` if the room closed.
#[tauri::command]
pub fn game_act(state: State<'_, GameState>, action: Action) -> Result<Option<View>, String> {
    let mut h = state.0.lock().expect("game lock");
    let me = h.me.clone();
    let now = now_ms();
    let room = h.room.as_mut().ok_or("You're not in a room.")?;
    match room.act(&me, action, now).map_err(|e| e.0)? {
        Effect::Closed => {
            h.room = None;
            Ok(None)
        }
        Effect::None | Effect::Kicked(_) => Ok(Some(room.view(&me, now))),
    }
}
