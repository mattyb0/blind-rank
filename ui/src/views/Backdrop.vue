<template>
  <div class="pointer-events-none fixed inset-0 -z-10 overflow-hidden bg-default" aria-hidden="true">
    <!-- No art yet: slow colour blobs -->
    <div class="absolute inset-0 transition-opacity duration-1000" :class="hasArt ? 'opacity-0' : 'opacity-100'">
      <div class="absolute -left-1/4 -top-1/4 size-[70vmax] animate-blob rounded-full bg-primary/25 blur-3xl motion-reduce:animate-none" />
      <div class="absolute -bottom-1/3 -right-1/4 size-[60vmax] animate-blob rounded-full bg-secondary/25 blur-3xl [animation-delay:-9s] motion-reduce:animate-none" />
    </div>

    <!-- Ambient glow from the current album art -->
    <img
      v-for="g in glows"
      :key="g.url"
      :src="g.url"
      alt=""
      class="absolute inset-0 size-full scale-125 object-cover blur-3xl saturate-150 transition-opacity duration-1000"
      :class="g.url === glow ? 'opacity-50 dark:opacity-40' : 'opacity-0'"
    />

    <!-- Collage: two scenes that cross-fade when the pictures change -->
    <div
      v-for="(scene, i) in scenes"
      :key="i"
      class="absolute -inset-x-[8%] -inset-y-[12%] flex -rotate-6 gap-3 transition-opacity duration-1000"
      :class="i === front && scene.cols.length ? 'opacity-100' : 'opacity-0'"
    >
      <div
        v-for="(col, c) in scene.cols"
        :key="c"
        class="min-w-0 flex-1 motion-reduce:animate-none"
        :class="c % 2 ? 'animate-scroll-down' : 'animate-scroll-up'"
        :style="{ animationDuration: col.dur + 's' }"
      >
        <img
          v-for="(url, k) in col.urls"
          :key="k"
          :src="url"
          alt=""
          class="mb-3 block aspect-square w-full rounded-2xl object-cover shadow-lg"
          loading="lazy"
        />
      </div>
    </div>

    <!-- Shade so the UI stays readable, in both colour modes -->
    <div class="absolute inset-0 bg-default/70 dark:bg-default/75" />
    <div class="absolute inset-0 bg-[radial-gradient(ellipse_at_center,transparent_20%,var(--ui-bg)_95%)]" />
  </div>
</template>

<script>
import { store, loadArtistImages } from '../store.js'

const TILE_PX = 190
const OVERSCAN_W = 1.16
const OVERSCAN_H = 1.5
const MIN_COLS = 3
const BASE_DUR_S = 34
const DUR_STEP_S = 6
const REBUILD_DEBOUNCE_MS = 300

function shuffled(list) {
  return list.map(v => [Math.random(), v]).sort((a, b) => a[0] - b[0]).map(x => x[1])
}

export default {
  data() {
    return {
      scenes: [{ cols: [] }, { cols: [] }],
      front: 0,
      shownKey: '',
      glows: [],
      timer: null
    }
  },
  computed: {
    v() { return store.view },
    song() {
      const v = this.v
      return v?.phase === 'playing' ? v.songs[v.idx] : null
    },
    photo() {
      const id = this.song?.artistId
      return id ? store.artistImages[id] : null
    },
    /** The pictures to show right now. */
    urls() {
      const v = this.v
      if (!v) return []
      const unique = list => [...new Set(list.filter(Boolean))]
      if (this.song) {
        // Focus on the song playing: its cover, and the artist's photo if we have it.
        const art = this.song.art || this.song.thumb
        return unique(this.photo ? [art, this.photo] : [art])
      }
      if (v.phase === 'results') return unique(v.songs.map(s => s.art || s.thumb))
      const covers = v.playlist?.covers || []
      const photos = (v.playlist?.artists || []).map(id => store.artistImages[id])
      return unique([...covers, ...photos])
    },
    glow() {
      return this.song?.art || this.urls[0] || ''
    },
    hasArt() {
      return this.urls.length > 0
    }
  },
  watch: {
    urls() { this.schedule() },
    glow: {
      immediate: true,
      handler(url) {
        if (url && !this.glows.some(g => g.url === url)) this.glows = [...this.glows.slice(-1), { url }]
      }
    },
    'song.artistId': {
      immediate: true,
      handler(id) { if (id) loadArtistImages([id]) }
    },
    'v.playlist.artists': {
      immediate: true,
      handler(ids) { if (ids?.length) loadArtistImages(ids) }
    }
  },
  mounted() {
    this.rebuild()
    window.addEventListener('resize', this.onResize)
  },
  unmounted() {
    window.removeEventListener('resize', this.onResize)
    clearTimeout(this.timer)
  },
  methods: {
    schedule() {
      clearTimeout(this.timer)
      this.timer = setTimeout(() => this.rebuild(), REBUILD_DEBOUNCE_MS)
    },
    onResize() {
      this.shownKey = ''
      this.schedule()
    },
    rebuild() {
      const urls = this.urls
      const key = urls.join('|') + '@' + window.innerWidth
      if (key === this.shownKey) return
      this.shownKey = key
      const back = 1 - this.front
      this.scenes[back] = { cols: urls.length ? this.layout(urls) : [] }
      this.front = back
    },
    layout(urls) {
      const cols = Math.max(MIN_COLS, Math.round(window.innerWidth / TILE_PX))
      const colW = (window.innerWidth * OVERSCAN_W) / cols
      const perCol = Math.ceil((window.innerHeight * OVERSCAN_H) / colW) + 1
      const list = urls.length > 1 ? shuffled(urls) : urls
      return Array.from({ length: cols }, (_, c) => {
        const seq = Array.from({ length: perCol }, (_, i) => list[(c * 3 + i) % list.length])
        // Doubled so the scroll loops seamlessly.
        return { urls: [...seq, ...seq], dur: BASE_DUR_S + ((c * 7) % 5) * DUR_STEP_S }
      })
    }
  }
}
</script>
