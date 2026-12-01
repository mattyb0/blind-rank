mod config;
mod game;
mod p2p;
mod session;
mod spotify;
mod ws;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(spotify::SpotifyState::default())
        .setup(|app| game::setup(app.handle()))
        .invoke_handler(tauri::generate_handler![
            spotify::spotify_status,
            spotify::spotify_set_client_id,
            spotify::spotify_open_dashboard,
            spotify::spotify_login,
            spotify::spotify_logout,
            spotify::spotify_devices,
            spotify::spotify_play,
            spotify::spotify_pause,
            spotify::spotify_volume,
            spotify::spotify_playlist,
            spotify::spotify_genre,
            spotify::spotify_artist_images,
            game::game_create,
            game::game_join,
            game::game_view,
            game::game_act,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Blind Rank");
}
