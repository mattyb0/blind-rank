// Thin wrapper over the Tauri commands in src-tauri/src.
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'

// Must match ROOM_EVENT and ERROR_EVENT in src-tauri/src/config.rs.
const ROOM_EVENT = 'room-view'
const ERROR_EVENT = 'room-error'

export const api = {
  status: () => invoke('spotify_status'),
  setClientId: clientId => invoke('spotify_set_client_id', { clientId }),
  login: () => invoke('spotify_login'),
  logout: () => invoke('spotify_logout'),
  devices: () => invoke('spotify_devices'),
  play: (deviceId, uri, positionMs) => invoke('spotify_play', { deviceId, uri, positionMs: Math.round(positionMs) }),
  pause: deviceId => invoke('spotify_pause', { deviceId }),
  playlist: link => invoke('spotify_playlist', { link }),

  createRoom: name => invoke('game_create', { name }),
  joinRoom: (ticket, name) => invoke('game_join', { ticket, name }),
  ticket: () => invoke('game_ticket'),
  view: () => invoke('game_view'),
  act: action => invoke('game_act', { action }),
  onRoom: handler => listen(ROOM_EVENT, e => handler(e.payload)),
  onError: handler => listen(ERROR_EVENT, e => handler(e.payload))
}
