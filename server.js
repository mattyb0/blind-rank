// Blind Rank sync server. Zero dependencies: plain HTTP + Server-Sent Events.
// Rooms live in memory; each player's view is filtered so nobody sees other boards early.
const http = require('http');
const fs = require('fs');
const path = require('path');
const crypto = require('crypto');

const PORT = Number(process.env.PORT) || 5173;
const HOST = process.env.HOST || '0.0.0.0';
const CLIENT_ID = process.env.SPOTIFY_CLIENT_ID || '';
const MAX_PLAYERS = 8;
const ADVANCE_DELAY = 1500;
const ROOM_TTL = 3 * 60 * 60 * 1000;

const rooms = new Map();

/* ---------------- helpers ---------------- */
const newId = () => crypto.randomBytes(12).toString('hex');
function newCode() {
  const A = 'ABCDEFGHJKMNPQRSTUVWXYZ';
  let c;
  do c = Array.from({ length: 4 }, () => A[crypto.randomInt(A.length)]).join('');
  while (rooms.has(c));
  return c;
}
const str = (v, n = 200) => (typeof v === 'string' ? v.slice(0, n) : '');
const url = v => (typeof v === 'string' && v.startsWith('https://') ? v.slice(0, 500) : '');
const clamp = (v, lo, hi, d) => (Number.isFinite(+v) ? Math.min(hi, Math.max(lo, Math.round(+v))) : d);

function cleanTrack(t) {
  if (!t || typeof t.uri !== 'string' || !/^(spotify:track:[A-Za-z0-9]+|demo:\d+)$/.test(t.uri)) return null;
  return { uri: t.uri, name: str(t.name) || 'Unknown', artists: str(t.artists), art: url(t.art), thumb: url(t.thumb),
    dur: clamp(t.dur, 30000, 3600000, 180000) };
}

function cleanSettings(s = {}, prev = {}) {
  return {
    count: clamp(s.count, 3, 50, prev.count ?? 10),
    clip: clamp(s.clip, 5, 60, prev.clip ?? 15),
    startMode: ['auto', 'fixed', 'random'].includes(s.startMode) ? s.startMode : (prev.startMode ?? 'auto'),
    startSec: clamp(s.startSec, 0, 600, prev.startSec ?? 45),
    think: clamp(s.think, 3, 120, prev.think ?? 15),
  };
}

function shuffle(a) {
  for (let i = a.length - 1; i > 0; i--) { const j = crypto.randomInt(i + 1); [a[i], a[j]] = [a[j], a[i]]; }
  return a;
}

// Spotify no longer gives new apps song-section data, so the chorus is estimated:
// first choruses usually land ~30% into a track, somewhere between 0:40 and 1:15.
function clipStart(room, song) {
  const { clip, startMode, startSec } = room.settings;
  const clipMs = clip * 1000, d = song.dur;
  let ms;
  if (startMode === 'fixed') ms = startSec * 1000;
  else if (startMode === 'random') ms = song.randomStart ??= Math.random() * Math.max(0, d - clipMs);
  else ms = Math.min(75000, Math.max(40000, d * 0.3));
  ms += room.nudge;
  return Math.round(Math.max(0, Math.min(ms, d - clipMs - 1500)));
}

/* ---------------- game flow ---------------- */
const placedCurrent = (room, p) => p.slots.includes(room.idx);
const allPlaced = room => [...room.players.values()].every(p => placedCurrent(room, p));

function clearTimers(room) {
  clearTimeout(room.clipTimer); clearTimeout(room.advanceTimer); clearTimeout(room.thinkTimer);
  room.clipTimer = room.advanceTimer = room.thinkTimer = null;
  room.thinkEndsAt = null;
}

function startSong(room, i) {
  clearTimers(room);
  room.phase = 'playing';
  room.idx = i;
  room.nudge = 0;
  startClip(room);
}

function startClip(room) {
  clearTimers(room);
  const song = room.songs[room.idx];
  const clipMs = room.settings.clip * 1000;
  room.play = { id: ++room.playSeq, uri: song.uri, startMs: clipStart(room, song), startedAt: Date.now(), clipMs };
  room.clipDone = false;
  room.clipTimer = setTimeout(() => { endClip(room); broadcast(room); }, clipMs);
}

// When the clip ends, anyone still deciding gets the think timer. When it runs out, they're
// placed in the spot they had selected, or a random open spot.
function endClip(room) {
  clearTimeout(room.clipTimer);
  room.clipDone = true;
  if (!allPlaced(room) && !room.thinkTimer) {
    const ms = room.settings.think * 1000;
    room.thinkEndsAt = Date.now() + ms;
    room.thinkTimer = setTimeout(() => { room.thinkTimer = null; autoPlace(room); broadcast(room); }, ms);
  }
  checkAdvance(room);
}

function autoPlace(room) {
  for (const p of room.players.values()) {
    if (placedCurrent(room, p)) continue;
    const open = p.slots.map((v, k) => (v == null ? k : -1)).filter(k => k >= 0);
    const t = p.tentative;
    const k = t && t.idx === room.idx && p.slots[t.slot] == null ? t.slot : open[crypto.randomInt(open.length)];
    p.slots[k] = room.idx;
    p.autoPlaced = room.idx;
  }
  checkAdvance(room);
}

// A song ends only when its clip has finished AND everyone has placed it.
function checkAdvance(room) {
  if (room.phase !== 'playing' || !room.clipDone || !allPlaced(room) || room.advanceTimer) return;
  clearTimeout(room.thinkTimer);
  room.thinkTimer = room.thinkEndsAt = null;
  room.advanceTimer = setTimeout(() => {
    room.advanceTimer = null;
    const done = room.idx + 1;
    if (done >= room.songs.length) room.phase = 'results';
    else startSong(room, done);
    broadcast(room);
  }, ADVANCE_DELAY);
}

/* ---------------- views ---------------- */
function view(room, pid) {
  const { phase } = room;
  const showAll = phase === 'results';
  const half = Math.floor(room.songs.length / 2);
  const showOccupancy = phase === 'playing' && room.idx >= half;
  const visibleSongs = phase === 'lobby' ? [] : showAll ? room.songs : room.songs.slice(0, room.idx + 1);
  return {
    serverNow: Date.now(), code: room.code, you: pid, hostId: room.hostId, clientId: room.clientId,
    phase, settings: room.settings, playlist: room.playlist ? { name: room.playlist.name, count: room.playlist.tracks.length } : null,
    N: room.songs.length, idx: room.idx, half, songs: visibleSongs, play: phase === 'playing' ? room.play : null,
    clipDone: room.clipDone, advancing: !!room.advanceTimer, thinkEndsAt: room.thinkEndsAt,
    autoPlaced: room.players.get(pid)?.autoPlaced === room.idx,
    players: [...room.players.values()].map(p => ({
      id: p.id, name: p.name, online: p.conns.size > 0,
      placed: phase === 'playing' && placedCurrent(room, p),
      // Own board always. Others: hidden for the first half, then which spots are taken (not by
      // what, and not counting the song being placed right now), then everything at results.
      slots: p.id === pid || showAll ? p.slots : showOccupancy ? p.slots.map(s => s != null && s !== room.idx) : null,
    })),
  };
}

function send(room, p, res) { res.write(`data: ${JSON.stringify(view(room, p.id))}\n\n`); }
function broadcast(room) {
  room.lastActive = Date.now();
  for (const p of room.players.values()) for (const res of p.conns) send(room, p, res);
}

/* ---------------- actions ---------------- */
function act(room, p, a) {
  const isHost = p.id === room.hostId;
  const need = (cond, msg) => { if (!cond) throw Object.assign(new Error(msg), { status: 400 }); };
  switch (a.type) {
    case 'settings':
      need(isHost && room.phase !== 'playing', 'Only the host can change rules between games.');
      room.settings = cleanSettings(a.settings, room.settings);
      break;
    case 'playlist': {
      need(isHost && room.phase !== 'playing', 'Only the host can pick the playlist.');
      const tracks = (Array.isArray(a.tracks) ? a.tracks.slice(0, 3000) : []).map(cleanTrack).filter(Boolean);
      need(tracks.length >= 3, 'Need at least 3 playable songs.');
      room.playlist = { name: str(a.name) || 'Playlist', tracks };
      break;
    }
    case 'start': {
      need(isHost && room.phase !== 'playing', 'Only the host can start.');
      need(room.playlist, 'Load a playlist first.');
      const n = Math.min(room.settings.count, room.playlist.tracks.length);
      room.songs = shuffle(room.playlist.tracks.map(t => ({ ...t }))).slice(0, n);
      for (const pl of room.players.values()) pl.slots = Array(n).fill(null);

      startSong(room, 0);
      break;
    }
    case 'place': {
      need(room.phase === 'playing', 'Not placing songs right now.');
      need(!placedCurrent(room, p), "You've already placed this song.");
      const k = a.slot;
      need(Number.isInteger(k) && k >= 0 && k < p.slots.length && p.slots[k] == null, 'That spot is taken.');
      p.slots[k] = room.idx;
      checkAdvance(room);
      break;
    }
    case 'select': // the spot a player is leaning towards, used if their think time runs out
      p.tentative = Number.isInteger(a.slot) ? { idx: room.idx, slot: a.slot } : null;
      return;
    case 'skip':
      need(isHost && room.phase === 'playing' && !room.clipDone, 'Only the host can skip ahead.');
      room.nudge += 15000;
      startClip(room);
      break;
    case 'endclip':
      need(isHost && room.phase === 'playing', 'Only the host can end the clip.');
      endClip(room);
      break;
    case 'endgame':
      need(isHost && room.phase === 'playing', 'Only the host can end the game.');
      clearTimers(room);
      room.phase = 'lobby';
      break;
    case 'lobby':
      need(isHost && room.phase === 'results', 'Only the host can do that.');
      room.phase = 'lobby';
      break;
    case 'kick': {
      need(isHost && a.target !== p.id, 'Only the host can remove players.');
      const t = room.players.get(a.target);
      if (t) {
        for (const res of t.conns) { res.write(`data: ${JSON.stringify({ kicked: true })}\n\n`); res.end(); }
        room.players.delete(a.target);
        checkAdvance(room);
      }
      break;
    }
    case 'leave':
      if (isHost) { // hand the room to someone else
        room.players.delete(p.id);
        const next = room.players.keys().next().value;
        if (!next) { clearTimers(room); rooms.delete(room.code); return; }
        room.hostId = next;
      } else room.players.delete(p.id);
      for (const res of p.conns) res.end();
      checkAdvance(room);
      break;
    default:
      need(false, 'Unknown action.');
  }
  broadcast(room);
}

function addPlayer(room, name) {
  const p = { id: newId(), name: str(name, 24).trim() || `Player ${room.players.size + 1}`, slots: [], conns: new Set() };
  room.players.set(p.id, p);
  return p;
}

/* ---------------- HTTP ---------------- */
const ADDONS_DIR = path.join(__dirname, 'addons');
function listAddons() {
  try { return fs.readdirSync(ADDONS_DIR).filter(f => /^[\w-]+\.js$/.test(f)).sort(); } catch { return []; }
}

function json(res, status, body) {
  res.writeHead(status, { 'Content-Type': 'application/json', 'Cache-Control': 'no-store' });
  res.end(JSON.stringify(body));
}

function readBody(req) {
  return new Promise((resolve, reject) => {
    let size = 0; const chunks = [];
    req.on('data', c => { size += c.length; if (size > 5e6) { reject(new Error('Too large')); req.destroy(); } else chunks.push(c); });
    req.on('end', () => { try { resolve(JSON.parse(Buffer.concat(chunks).toString() || '{}')); } catch { reject(new Error('Bad JSON')); } });
  });
}

http.createServer(async (req, res) => {
  const u = new URL(req.url, 'http://x');
  try {
    if (req.method === 'GET' && u.pathname === '/') {
      // Optional add-ons: any .js file in ./addons is loaded after the app. Delete a file to remove it.
      const addons = listAddons().map(f => `<script src="/addons/${f}"></script>`).join('\n');
      const html = fs.readFileSync(path.join(__dirname, 'index.html'), 'utf8').replace('</body>', `${addons}\n</body>`);
      res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8', 'Cache-Control': 'no-store' });
      return res.end(html);
    }
    const addon = u.pathname.match(/^\/addons\/([\w-]+\.js)$/);
    if (req.method === 'GET' && addon && listAddons().includes(addon[1])) {
      res.writeHead(200, { 'Content-Type': 'text/javascript; charset=utf-8', 'Cache-Control': 'no-store' });
      return fs.createReadStream(path.join(ADDONS_DIR, addon[1])).pipe(res);
    }
    if (req.method === 'GET' && u.pathname === '/api/config') return json(res, 200, { clientId: CLIENT_ID });

    if (req.method === 'GET' && u.pathname === '/api/events') {
      const room = rooms.get(u.searchParams.get('room'));
      const p = room?.players.get(u.searchParams.get('pid'));
      if (!p) return json(res, 404, { error: 'Room or player not found' });
      res.writeHead(200, { 'Content-Type': 'text/event-stream', 'Cache-Control': 'no-cache', Connection: 'keep-alive', 'X-Accel-Buffering': 'no' });
      res.write('retry: 2000\n\n');
      p.conns.add(res);
      req.on('close', () => { p.conns.delete(res); broadcast(room); });
      return broadcast(room);
    }

    if (req.method === 'POST' && u.pathname.startsWith('/api/')) {
      const body = await readBody(req);
      if (u.pathname === '/api/create') {
        const room = { code: newCode(), clientId: str(body.clientId, 64) || CLIENT_ID, players: new Map(), phase: 'lobby',
          settings: cleanSettings(body.settings), playlist: null, songs: [], idx: 0, play: null, playSeq: 0,
          clipDone: false, nudge: 0, lastActive: Date.now() };
        const p = addPlayer(room, body.name);
        room.hostId = p.id;
        rooms.set(room.code, room);
        return json(res, 200, { room: room.code, pid: p.id });
      }
      const room = rooms.get(str(body.room, 8).toUpperCase());
      if (!room) return json(res, 404, { error: "That room doesn't exist (or it ended)." });
      if (u.pathname === '/api/join') {
        if (room.phase === 'playing') return json(res, 409, { error: 'That game already started. Join after this round.' });
        if (room.players.size >= MAX_PLAYERS) return json(res, 409, { error: 'That room is full.' });
        const p = addPlayer(room, body.name);
        broadcast(room);
        return json(res, 200, { room: room.code, pid: p.id });
      }
      if (u.pathname === '/api/action') {
        const p = room.players.get(body.pid);
        if (!p) return json(res, 403, { error: 'You are not in this room.' });
        act(room, p, body);
        return json(res, 200, { ok: true });
      }
    }
    json(res, 404, { error: 'Not found' });
  } catch (e) {
    json(res, e.status || 500, { error: e.message });
  }
}).listen(PORT, HOST, () => {
  console.log(`Blind Rank is running at http://127.0.0.1:${PORT}/`);
});

// Keep SSE connections alive through proxies, and drop abandoned rooms.
setInterval(() => {
  const now = Date.now();
  for (const room of rooms.values()) {
    const online = [...room.players.values()].some(p => p.conns.size);
    if (!online && now - room.lastActive > ROOM_TTL) { clearTimers(room); rooms.delete(room.code); continue; }
    for (const p of room.players.values()) for (const res of p.conns) res.write(': ping\n\n');
  }
}, 25000);
