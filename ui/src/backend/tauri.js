// The desktop backend: Tauri commands in src-tauri/src. Rooms run peer to peer on this
// machine, or on a server when `server` is given.
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'

// Must match ROOM_EVENT and ERROR_EVENT in src-tauri/src/config.rs.
const ROOM_EVENT = 'room-view'
const ERROR_EVENT = 'room-error'

export const tauriBackend = {
  status: () => invoke('spotify_status'),
  setClientId: clientId => invoke('spotify_set_client_id', { clientId }),
  openDashboard: () => invoke('spotify_open_dashboard'),
  login: () => invoke('spotify_login'),
  logout: () => invoke('spotify_logout'),
  devices: () => invoke('spotify_devices'),
  play: (deviceId, uri, positionMs) => invoke('spotify_play', { deviceId, uri, positionMs: Math.round(positionMs) }),
  pause: deviceId => invoke('spotify_pause', { deviceId }),
  volume: (deviceId, percent) => invoke('spotify_volume', { deviceId, percent: Math.round(percent) }),
  playlist: link => invoke('spotify_playlist', { link }),
  genre: key => invoke('spotify_genre', { key }),
  artistImages: ids => invoke('spotify_artist_images', { ids }),

  createRoom: (name, server = null) => invoke('game_create', { name, server }),
  joinRoom: (code, name, server = null) => invoke('game_join', { code, name, server }),
  view: () => invoke('game_view'),
  act: action => invoke('game_act', { action }),
  onRoom: handler => listen(ROOM_EVENT, e => handler(e.payload)),
  onError: handler => listen(ERROR_EVENT, e => handler(e.payload))
}
