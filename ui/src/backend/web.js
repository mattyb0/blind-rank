// The browser backend: rooms on the server that served this page (crates/server), over a
// websocket. Messages are the same as the desktop app's (crates/rooms/src/protocol.rs).
// Spotify isn't wired up in the browser yet, so music calls refuse.

// Must match WS_PATH and TOKEN_MIN_LEN in crates/rooms/src/config.rs.
const WS_PATH = '/ws'
const TOKEN_BYTES = 24
const TOKEN_KEY = 'blind-rank:token'
const NO_SPOTIFY = "Spotify isn't available in the browser version yet. Try the demo playlist."

let socket = null
let lastView = null
const viewHandlers = []
const errorHandlers = []

const emitView = view => viewHandlers.forEach(h => h(view))
const emitError = message => errorHandlers.forEach(h => h(message))

/** This browser's secret player token: the server derives our player id from it, so
 *  rejoining a room keeps our board. */
function token() {
  try {
    const saved = localStorage.getItem(TOKEN_KEY)
    if (saved) return saved
  } catch { /* private mode */ }
  const bytes = crypto.getRandomValues(new Uint8Array(TOKEN_BYTES))
  const fresh = Array.from(bytes, b => b.toString(16).padStart(2, '0')).join('')
  try { localStorage.setItem(TOKEN_KEY, fresh) } catch { /* private mode: new player each visit */ }
  return fresh
}

function wsUrl(server) {
  const base = server || location.origin
  return base.replace(/^http/, 'ws').replace(/\/$/, '') + WS_PATH
}

/** Open a connection, send `first`, and resolve with the first view. */
function connect(first, server) {
  leaveRoom()
  return new Promise((resolve, reject) => {
    const ws = new WebSocket(wsUrl(server))
    let joined = false
    ws.onopen = () => ws.send(JSON.stringify(first))
    ws.onmessage = e => {
      const msg = JSON.parse(e.data)
      if (!joined) {
        if (msg.t === 'view') {
          joined = true
          socket = ws
          lastView = msg.view
          resolve(msg.view)
        } else {
          reject(msg.message || 'The server refused.')
          ws.close()
        }
        return
      }
      if (ws !== socket) return
      if (msg.t === 'view') {
        lastView = msg.view
        emitView(msg.view)
      } else if (msg.t === 'error') {
        emitError(msg.message)
      } else {
        ended(msg.t === 'kicked' ? 'The host removed you from the room.' : 'The room closed.')
      }
    }
    ws.onerror = () => { if (!joined) reject("Couldn't reach the server.") }
    ws.onclose = () => {
      if (!joined) reject("Couldn't reach the server.")
      else if (ws === socket) ended('Lost the connection to the server.')
    }
  })
}

function ended(message) {
  socket = null
  lastView = null
  emitView(null)
  emitError(message)
}

function leaveRoom() {
  if (!socket) return
  const ws = socket
  socket = null
  lastView = null
  ws.send(JSON.stringify({ t: 'act', action: { type: 'leave' } }))
  ws.close()
}

const refuse = () => Promise.reject(NO_SPOTIFY)

export const webBackend = {
  status: async () => ({ configured: false, browser: true, user: null }),
  setClientId: refuse,
  openDashboard: refuse,
  login: refuse,
  logout: refuse,
  devices: async () => [],
  play: refuse,
  pause: refuse,
  volume: refuse,
  playlist: refuse,
  genre: refuse,
  artistImages: async () => ({}),

  createRoom: (name, server = null) => connect({ t: 'create', name, token: token() }, server),
  joinRoom: (code, name, server = null) => connect({ t: 'hello', name, code, token: token() }, server),
  view: async () => lastView,
  async act(action) {
    if (!socket) throw "You're not in a room."
    if (action.type === 'leave') {
      leaveRoom()
      return null
    }
    socket.send(JSON.stringify({ t: 'act', action }))
    return lastView
  },
  onRoom: handler => viewHandlers.push(handler),
  onError: handler => errorHandlers.push(handler)
}
