mod config;
mod game;
mod net;
mod session;
mod spotify;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(spotify::SpotifyState::default())
        .setup(|app| game::setup(app.handle()))
        .invoke_handler(tauri::generate_handler![
            spotify::spotify_status,
            spotify::spotify_set_client_id,
            spotify::spotify_login,
            spotify::spotify_logout,
            spotify::spotify_devices,
            spotify::spotify_play,
            spotify::spotify_pause,
            spotify::spotify_playlist,
            game::game_create,
            game::game_join,
            game::game_ticket,
            game::game_view,
            game::game_act,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Blind Rank");
}
