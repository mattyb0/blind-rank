// Everything the UI asks of a backend. Inside the desktop app that's Tauri (rooms peer to
// peer or on a server); in a plain browser it's the server that served the page.
// Both backends have the same methods and the same view JSON, so components don't care.
import { tauriBackend } from './backend/tauri.js'
import { webBackend } from './backend/web.js'

export const isDesktop = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window

export const api = isDesktop ? tauriBackend : webBackend
