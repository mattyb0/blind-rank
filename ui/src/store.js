// Shared app state. Components read it through a `s` computed and change it through
// the functions here.
import { reactive } from 'vue'
import { api } from './api.js'

const PREFS_KEY = 'blind-rank:prefs'

function loadPrefs() {
  try { return JSON.parse(localStorage.getItem(PREFS_KEY)) || {} } catch { return {} }
}

export function savePrefs(patch) {
  Object.assign(store.prefs, patch)
  try { localStorage.setItem(PREFS_KEY, JSON.stringify(store.prefs)) } catch { /* private mode */ }
}

export const store = reactive({
  view: null,
  /** host clock minus local clock, from the last view */
  clockOffset: 0,
  spotify: null,
  devices: [],
  prefs: { name: '', deviceId: null, playlist: '', ...loadPrefs() },
  error: '',
  /** play.id we last started on Spotify, so each clip starts once */
  playingId: null
})

export function showError(e) {
  store.error = typeof e === 'string' ? e : (e?.message || String(e))
}

export function setView(view) {
  store.view = view
  if (view) store.clockOffset = view.now - Date.now()
  syncPlayback()
}

export function hostNow() {
  return Date.now() + store.clockOffset
}

export async function act(action) {
  try {
    setView(await api.act(action))
    return true
  } catch (e) {
    showError(e)
    return false
  }
}

export async function refreshSpotify() {
  try {
    store.spotify = await api.status()
    if (store.spotify.user) await refreshDevices()
  } catch (e) {
    showError(e)
  }
}

export async function refreshDevices() {
  try {
    store.devices = await api.devices()
    const known = store.devices.some(d => d.id === store.prefs.deviceId)
    if (!known) savePrefs({ deviceId: (store.devices.find(d => d.active) || store.devices[0])?.id ?? null })
  } catch (e) {
    showError(e)
  }
}

// Start each clip on this device's Spotify once, and pause when it's over.
async function syncPlayback() {
  const v = store.view
  const play = v?.phase === 'playing' && !v.clipDone ? v.play : null
  const canPlay = !!store.spotify?.user
  if (!play) {
    if (store.playingId != null) {
      store.playingId = null
      if (canPlay) api.pause(store.prefs.deviceId).catch(() => {})
    }
    return
  }
  if (play.id === store.playingId) return
  store.playingId = play.id
  if (!canPlay || !play.uri.startsWith('spotify:')) return
  const elapsed = Math.max(0, hostNow() - play.startedAt)
  try {
    await api.play(store.prefs.deviceId, play.uri, play.startMs + elapsed)
  } catch (e) {
    showError(e)
  }
}

export async function start() {
  api.onRoom(setView)
  api.onError(showError)
  setView(await api.view())
  refreshSpotify()
}

export const demoPlaylist = {
  name: 'Demo playlist (no audio)',
  tracks: ['Neon Rain', 'Paper Planets', 'Midnight Static', 'Velvet Engine', 'Glass Harbor', 'Satellite Hearts',
    'Lemon Smoke', 'Northbound', 'Silver Tongue', 'Cold Coffee', 'Golden Hour Riot', 'Wildfire Choir'].map((name, i) => ({
    uri: `demo:${i}`,
    name,
    artists: ['The Static Hearts', 'Moon Arcade', 'Juniper Vale', 'Dusk Motel', 'Kite Theory'][i % 5],
    dur: 150000 + i * 9000
  }))
}
