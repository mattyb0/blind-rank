// Optional add-on: when the room is playing the K-pop genre, the page background becomes a
// moving collage. In the lobby and results it shows every group on the K-pop playlist; while a
// song plays it shows only that artist's photo and their album covers. Delete this file to remove it.
//
// Where the photos come from, on each device:
//  - Logged into Spotify with access to the playlist: every group on the playlist.
//  - Logged in without access: the groups of songs played so far in this game.
//  - Not logged in: album covers of songs played so far.
(() => {
  const CACHE_KEY = 'br.kpopArtistImages';
  const MAX_ARTISTS = 60;

  let cache = {};
  try { cache = JSON.parse(localStorage.getItem(CACHE_KEY)) || {}; } catch {}
  const saveCache = () => { try { localStorage.setItem(CACHE_KEY, JSON.stringify(cache)); } catch {} };

  const style = document.createElement('style');
  style.textContent = `
    #kpopBg { position: fixed; inset: 0; z-index: -1; overflow: hidden; opacity: 0; transition: opacity 1.2s ease; pointer-events: none; }
    html.kpop-bg-on #kpopBg { opacity: 1; }
    html.kpop-bg-on body { background: transparent; }
    #kpopBg .kb-scene { position: absolute; inset: -12% -8%; display: flex; gap: 10px; transform: rotate(-6deg);
      opacity: 0; transition: opacity 1.1s ease; }
    #kpopBg .kb-scene.show { opacity: 1; }
    #kpopBg .kb-col { flex: 1; min-width: 0; animation: kb-up var(--dur) linear infinite; will-change: transform; }
    #kpopBg .kb-col.down { animation-name: kb-down; }
    #kpopBg .kb-col img { display: block; width: 100%; aspect-ratio: 1; object-fit: cover; border-radius: 12px; margin-bottom: 10px; }
    #kpopBg .kb-shade { position: absolute; inset: 0;
      background: radial-gradient(ellipse at center, rgba(15,13,23,.74), rgba(15,13,23,.9)); }
    @keyframes kb-up { from { transform: translateY(0); } to { transform: translateY(-50%); } }
    @keyframes kb-down { from { transform: translateY(-50%); } to { transform: translateY(0); } }
    @media (prefers-reduced-motion: reduce) { #kpopBg .kb-col { animation: none; } }
  `;
  document.head.append(style);

  const layer = document.createElement('div');
  layer.id = 'kpopBg';
  layer.innerHTML = '<div class="kb-scene"></div><div class="kb-scene"></div><div class="kb-shade"></div>';
  document.body.prepend(layer);
  const scenes = [...layer.querySelectorAll('.kb-scene')];
  let front = 0;

  const groupImages = new Map(); // artist key -> photo url (for the "all groups" view)
  let playlistArtists = null, playlistTried = false, loadingAll = false;
  let mode = '', shownMode = '', shownKey = '', shownUrls = [];

  const isKpop = () => S?.playlist && S.playlist.name === genreMixName('kpop');
  const unique = urls => [...new Set(urls.filter(Boolean))];
  const shuffle = a => a.map(v => [Math.random(), v]).sort((x, y) => x[0] - y[0]).map(x => x[1]);

  /* ---------- Spotify lookups (cached in this browser) ---------- */
  async function readPlaylistArtists() {
    const out = new Map();
    for (const ep of ['items', 'tracks']) {
      try {
        let next = `/playlists/${GENRES.kpop.playlist}/${ep}?limit=50`;
        while (next) {
          const page = await api(next);
          for (const it of page.items || []) {
            for (const a of (it.item || it.track)?.artists || []) if (a.id && !out.has(a.id)) out.set(a.id, { id: a.id, name: a.name });
          }
          next = page.next;
        }
        return [...out.values()];
      } catch (e) { if (![403, 404, 410].includes(e.status)) return []; }
    }
    return [];
  }

  // { id, photo } for an artist, found by id or by name.
  async function artistInfo(a) {
    const key = a.id || 'name:' + a.name.toLowerCase();
    if (cache[key] && typeof cache[key] === 'object') return cache[key];
    let artist = a.id ? await api(`/artists/${a.id}`).catch(() => null) : null;
    if (!artist?.images?.length) {
      const known = playlistArtists?.find(p => p.name.toLowerCase() === a.name.toLowerCase());
      if (known && !a.id) return artistInfo(known);
      const r = await api(`/search?type=artist&limit=1&q=${encodeURIComponent(a.name)}`).catch(() => null);
      artist = r?.artists?.items?.[0];
    }
    cache[key] = { id: artist?.id || a.id || null, photo: artist?.images?.[0]?.url || null };
    saveCache();
    return cache[key];
  }

  async function albumCovers(id, name) {
    const key = 'albums:' + (id || name.toLowerCase());
    if (Array.isArray(cache[key])) return cache[key];
    let items = [];
    if (id) items = (await api(`/artists/${id}/albums?include_groups=album,single&limit=20`).catch(() => null))?.items || [];
    if (!items.length) items = (await api(`/search?type=album&limit=10&q=${encodeURIComponent(`artist:"${name}"`)}`).catch(() => null))?.albums?.items || [];
    cache[key] = unique(items.map(al => al.images?.[0]?.url));
    saveCache();
    return cache[key];
  }

  /* ---------- what to show ---------- */
  async function loadAllGroups(loggedIn) {
    if (loadingAll) return;
    loadingAll = true;
    try {
      if (loggedIn && !playlistTried) { playlistTried = true; playlistArtists = await readPlaylistArtists(); }
      if (loggedIn) {
        const artists = playlistArtists?.length ? playlistArtists
          : (S.songs || []).flatMap(s => s.artists.split(', ')).filter(Boolean).map(name => ({ name }));
        const todo = artists.filter(a => !groupImages.has(a.id || a.name)).slice(0, MAX_ARTISTS - groupImages.size);
        for (let i = 0; i < todo.length; i += 4) { // a few at a time, to go easy on Spotify's rate limits
          const batch = todo.slice(i, i + 4);
          const infos = await Promise.all(batch.map(artistInfo));
          batch.forEach((a, j) => groupImages.set(a.id || a.name, infos[j].photo));
          if (mode === 'all' && (shownMode !== 'all' || i + 4 >= todo.length)) show('all', unique([...groupImages.values()]));
        }
      } else {
        for (const s of S.songs || []) if (s.art) groupImages.set(s.uri, s.art);
      }
      if (mode === 'all') show('all', unique([...groupImages.values()]));
    } finally { loadingAll = false; }
  }

  // Only the artist(s) of the song playing: their photo, sprinkled between their album covers.
  async function focusImages(song, loggedIn) {
    if (!loggedIn) return unique([song.art]);
    const photos = [], covers = [song.art];
    for (const name of song.artists.split(', ').filter(Boolean).slice(0, 3)) {
      const info = await artistInfo({ name });
      photos.push(info.photo);
      covers.push(...await albumCovers(info.id, name));
    }
    const p = unique(photos), c = unique(covers);
    if (!p.length) return c;
    const out = [];
    c.forEach((url, i) => { if (i % 2 === 0) out.push(p[(i / 2) % p.length]); out.push(url); });
    return out.length ? out : p;
  }

  /* ---------- drawing ---------- */
  function buildScene(el, urls) {
    const cols = Math.max(3, Math.round(innerWidth / 190));
    const colW = (innerWidth * 1.16) / cols;
    const perCol = Math.ceil((innerHeight * 1.5) / (colW + 10)) + 1;
    const list = urls.length > 1 ? shuffle(urls) : urls;
    el.innerHTML = Array.from({ length: cols }, (_, c) => {
      const seq = Array.from({ length: perCol }, (_, i) => list[(c * 3 + i) % list.length]);
      const imgs = seq.map(u => `<img src="${esc(u)}" alt="">`).join('');
      const dur = 30 + ((c * 7) % 5) * 6; // 30–54s per loop, varied per column
      return `<div class="kb-col ${c % 2 ? 'down' : ''}" style="--dur:${dur}s">${imgs}${imgs}</div>`;
    }).join('');
  }

  function show(forMode, urls, force) {
    if (forMode !== mode || !urls.length) return;
    const key = forMode + '|' + urls.join('|');
    if (key === shownKey && !force) return;
    shownKey = key;
    shownUrls = urls;
    const next = scenes[1 - front];
    buildScene(next, urls);
    next.classList.add('show');
    scenes[front].classList.remove('show');
    front = 1 - front;
    shownMode = forMode;
  }

  async function update() {
    const on = !!isKpop();
    document.documentElement.classList.toggle('kpop-bg-on', on && !!shownMode);
    if (!on) { mode = shownMode = shownKey = ''; return; }
    const loggedIn = !DEMO && !!(await getToken());
    const song = S.phase === 'playing' ? S.songs?.[S.idx] : null;
    const want = song ? 'song:' + song.uri : 'all';
    if (want === 'all') { if (mode !== 'all') mode = 'all'; return loadAllGroups(loggedIn); }
    if (want === mode) return;
    mode = want;
    const urls = await focusImages(song, loggedIn).catch(() => unique([song.art]));
    show(want, urls);
  }

  setInterval(update, 1000);
  let resizeTimer;
  addEventListener('resize', () => {
    clearTimeout(resizeTimer);
    resizeTimer = setTimeout(() => { if (shownMode) show(mode, shownUrls, true); }, 400);
  });
})();
