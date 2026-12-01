// Optional add-on: when the room is playing the K-pop genre, the page background becomes a
// moving collage. In the lobby and results it shows every group on the K-pop playlist; while a
// song plays it shows only that artist's photo and their album covers from the playlist.
// Delete this file to remove it.
//
// Everything comes from the K-pop playlist itself: each song's main artist (not featured
// artists) and the covers of albums that are on the playlist. Nothing is searched for.
//  - Logged into Spotify with access to the playlist: artist photos + playlist album covers.
//  - Otherwise: just the album covers of songs played so far.
(() => {
  const CACHE_KEY = 'br.kpopArtistPhotos';
  const MAX_ARTISTS = 60;

  try { localStorage.removeItem('br.kpopArtistImages'); } catch {} // older cache that could hold non-playlist images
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

  // From the playlist: track uri -> main artist id, and artist id -> { name, covers on the playlist }.
  let playlist = null, playlistTried = false, loadingAll = false;
  const photos = new Map(); // artist id -> photo url
  let mode = '', shownMode = '', shownKey = '', shownUrls = [];

  const isKpop = () => S?.playlist && S.playlist.name === genreMixName('kpop');
  const unique = urls => [...new Set(urls.filter(Boolean))];
  const shuffle = a => a.map(v => [Math.random(), v]).sort((x, y) => x[0] - y[0]).map(x => x[1]);

  /* ---------- Spotify lookups ---------- */
  async function readPlaylist() {
    for (const ep of ['items', 'tracks']) {
      try {
        const byUri = new Map(), artists = new Map();
        let next = `/playlists/${GENRES.kpop.playlist}/${ep}?limit=50`;
        while (next) {
          const page = await api(next);
          for (const it of page.items || []) {
            const t = it.item || it.track;
            const main = t?.artists?.[0];
            if (!t?.uri || !main?.id) continue;
            byUri.set(t.uri, main.id);
            if (!artists.has(main.id)) artists.set(main.id, { id: main.id, name: main.name, covers: new Set() });
            const cover = t.album?.images?.[0]?.url;
            if (cover) artists.get(main.id).covers.add(cover);
          }
          next = page.next;
        }
        return { byUri, artists };
      } catch (e) { if (![403, 404, 410].includes(e.status)) return null; }
    }
    return null;
  }

  async function artistPhoto(id) {
    if (photos.has(id)) return photos.get(id);
    if (!(id in cache)) {
      const artist = await api(`/artists/${id}`).catch(() => null);
      cache[id] = artist?.images?.[0]?.url || null;
      saveCache();
    }
    photos.set(id, cache[id]);
    return cache[id];
  }

  async function ensurePlaylist(loggedIn) {
    if (loggedIn && !playlistTried) { playlistTried = true; playlist = await readPlaylist(); }
    return playlist;
  }

  /* ---------- what to show ---------- */
  async function loadAllGroups(loggedIn) {
    if (loadingAll) return;
    loadingAll = true;
    try {
      const pl = await ensurePlaylist(loggedIn);
      if (pl) {
        const ids = [...pl.artists.keys()].slice(0, MAX_ARTISTS);
        for (let i = 0; i < ids.length; i += 4) { // a few at a time, to go easy on Spotify's rate limits
          await Promise.all(ids.slice(i, i + 4).map(artistPhoto));
          if (mode === 'all' && shownMode !== 'all') show('all', unique(ids.map(id => photos.get(id))));
        }
        if (mode === 'all') show('all', unique(ids.map(id => photos.get(id))));
      } else if (mode === 'all') {
        show('all', unique((S.songs || []).map(s => s.art)));
      }
    } finally { loadingAll = false; }
  }

  // Only the main artist of the song playing: their photo, sprinkled between their playlist covers.
  async function focusImages(song, loggedIn) {
    const pl = await ensurePlaylist(loggedIn);
    const id = pl?.byUri.get(song.uri);
    if (!id) return unique([song.art]);
    const photo = await artistPhoto(id);
    const covers = unique([song.art, ...pl.artists.get(id).covers]);
    if (!photo) return covers;
    const out = [];
    covers.forEach((url, i) => { if (i % 2 === 0) out.push(photo); out.push(url); });
    return out;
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
