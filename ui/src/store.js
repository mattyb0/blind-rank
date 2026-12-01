// Shared app state. Components read it through a `s` computed and change it through
// the functions here.
import { reactive } from 'vue'
import { api } from './api.js'
import { play as sfx, setVolume as setSfxVolume } from './sfx.js'

const PREFS_KEY = 'blind-rank:prefs'
/** Volumes are 0–100, like Spotify's. */
const MAX_VOLUME = 100
/** Music volume to come back to after unmuting, when we never saw one. */
const DEFAULT_MUSIC_VOLUME = 60
/** Send Spotify at most one volume change this often while a slider is dragged. */
const VOLUME_SEND_MS = 250

function loadPrefs() {
  try { return JSON.parse(localStorage.getItem(PREFS_KEY)) || {} } catch { return {} }
}

export function savePrefs(patch) {
  Object.assign(store.prefs, patch)
  try { localStorage.setItem(PREFS_KEY, JSON.stringify(store.prefs)) } catch { /* private mode */ }
  applySfxVolume()
}

function applySfxVolume() {
  setSfxVolume(store.prefs.muted ? 0 : store.prefs.sfxVolume / MAX_VOLUME)
}

export const store = reactive({
  view: null,
  /** host clock minus local clock, from the last view */
  clockOffset: 0,
  spotify: null,
  devices: [],
  /** artist id -> photo url, for backgrounds */
  artistImages: {},
  prefs: { name: '', deviceId: null, playlist: '', muted: false, sfxVolume: MAX_VOLUME, musicVolume: DEFAULT_MUSIC_VOLUME, ...loadPrefs() },
  /** The picked Spotify device's volume, or null if it doesn't say (then we can't change it either). */
  deviceVolume: null,
  error: '',
  /** play.id we last started on Spotify, so each clip starts once */
  playingId: null
})
applySfxVolume()

export function showError(e) {
  store.error = typeof e === 'string' ? e : (e?.message || String(e))
}

export function isHost() {
  return !!store.view && store.view.you === store.view.hostId
}

export function setView(view) {
  const prev = store.view
  store.view = view
  if (view) store.clockOffset = view.now - Date.now()
  soundsFor(prev, view)
  syncPlayback()
}

// Play a sound for what changed between two views.
function soundsFor(prev, next) {
  if (!prev || !next) return
  if (next.players.length > prev.players.length) sfx('join')
  if (next.phase === 'playing' && prev.phase !== 'playing') sfx('start')
  else if (next.phase === 'playing' && next.idx !== prev.idx) sfx('song')
  if (next.phase === 'results' && prev.phase !== 'results') sfx('reveal')
  if (next.autoPlaced && !(prev.autoPlaced && prev.idx === next.idx)) sfx('timeup')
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

export async function placeSong(slot) {
  const ok = await act({ type: 'place', slot })
  if (ok) sfx('lock')
  return ok
}

/** Tell the host which spot we're leaning towards, in case think time runs out. */
export function selectSlot(slot) {
  sfx('select')
  api.act({ type: 'select', slot }).catch(() => {})
}

export async function loadMusic(fetcher) {
  const pl = await fetcher()
  return act({ type: 'playlist', name: pl.name, tracks: pl.tracks })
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
    const device = store.devices.find(d => d.id === store.prefs.deviceId)
    store.deviceVolume = device?.volume ?? null
  } catch (e) {
    showError(e)
  }
}

// Spotify volume changes go out at most every VOLUME_SEND_MS, always ending on the latest.
let volumeTimer = null
let pendingVolume = null

function sendMusicVolume(percent) {
  pendingVolume = percent
  if (!volumeTimer) flushMusicVolume()
}

function flushMusicVolume() {
  const percent = pendingVolume
  pendingVolume = null
  if (percent == null) {
    volumeTimer = null
    return
  }
  api.volume(store.prefs.deviceId, percent).catch(showError)
  volumeTimer = setTimeout(flushMusicVolume, VOLUME_SEND_MS)
}

/** Set the music volume on this device's Spotify (0–100). Moving it up unmutes. */
export function setMusicVolume(percent) {
  store.deviceVolume = percent
  if (percent > 0) savePrefs({ musicVolume: percent, muted: false })
  sendMusicVolume(percent)
}

export function setEffectsVolume(percent) {
  savePrefs({ sfxVolume: percent, muted: store.prefs.muted && percent === 0 })
}

/** Mute or unmute everything: sound effects, and the music on this device's Spotify. */
export function toggleMute() {
  const muted = !store.prefs.muted
  savePrefs({ muted })
  if (!store.spotify?.user || store.deviceVolume == null) return
  const percent = muted ? 0 : (store.prefs.musicVolume || DEFAULT_MUSIC_VOLUME)
  store.deviceVolume = percent
  sendMusicVolume(percent)
}

/** Fetch artist photos we don't have yet (needs a Spotify login on this device). */
export async function loadArtistImages(ids) {
  if (!store.spotify?.user) return
  const missing = ids.filter(id => id && !(id in store.artistImages))
  if (!missing.length) return
  for (const id of missing) store.artistImages[id] = null // don't ask twice
  try {
    Object.assign(store.artistImages, await api.artistImages(missing))
  } catch { /* backgrounds are optional */ }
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

export const GENRES = [
  { key: 'rock', name: 'Rock', emoji: '🎸', gradient: 'from-red-500 to-orange-400 dark:from-red-600 dark:to-orange-500' },
  { key: 'kpop', name: 'K-pop', emoji: '💜', gradient: 'from-fuchsia-500 to-violet-500 dark:from-fuchsia-600 dark:to-violet-600' },
  { key: 'pop2010s', name: '2010s pop', emoji: '📀', gradient: 'from-sky-500 to-cyan-400 dark:from-sky-600 dark:to-cyan-500' }
]
/** Must match the "(random mix)" naming in spotify.rs. */
export const genreMixName = g => `${g.name} (random mix)`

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
