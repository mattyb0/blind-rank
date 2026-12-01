<template>
  <div class="pointer-events-none fixed inset-0 -z-10 overflow-hidden bg-default" aria-hidden="true">
    <!-- Two soft colour fields from the theme. Gradients, not blur filters, so they're cheap. -->
    <div
      class="absolute -left-1/4 -top-1/4 size-[70vmax] rounded-full bg-[radial-gradient(circle,var(--ui-primary)_0%,transparent_65%)] opacity-20 dark:opacity-25 motion-reduce:animate-none"
      :class="effects ? 'animate-drift will-change-transform' : ''"
    />
    <div
      class="absolute -bottom-1/3 -right-1/4 size-[60vmax] rounded-full bg-[radial-gradient(circle,var(--ui-secondary)_0%,transparent_65%)] opacity-20 dark:opacity-25 [animation-delay:-12s] motion-reduce:animate-none"
      :class="effects ? 'animate-drift will-change-transform' : ''"
    />

    <!-- The current album art as a glow: a tiny image blown up, which blurs it for free.
         It only changes with the song, cross-fading between the old and new art. -->
    <Transition
      enter-active-class="transition-opacity duration-1000"
      enter-from-class="opacity-0"
      leave-active-class="transition-opacity duration-1000"
      leave-to-class="opacity-0"
    >
      <div v-if="glow" :key="glow" class="absolute inset-0 flex items-center justify-center">
        <img
          :src="glow"
          alt=""
          class="size-8 opacity-45 blur-[2px] saturate-150 dark:opacity-35"
          :style="{ transform: `scale(${glowScale})` }"
        />
      </div>
    </Transition>

    <!-- Shade, so the UI stays readable in both colour modes -->
    <div class="absolute inset-0 bg-[radial-gradient(ellipse_at_center,transparent_10%,var(--ui-bg)_90%)]" />
  </div>
</template>

<script>
import { store } from '../store.js'

/** The glow image is 32px; this blows it up past the window's longest side. */
const GLOW_PX = 32
const GLOW_OVERSCAN = 1.4

export default {
  data() {
    return { glowScale: 1 }
  },
  computed: {
    /** Small art for the glow: the song playing, else the first result, else the playlist. */
    glow() {
      const v = store.view
      if (!v) return ''
      const song = v.phase === 'playing' ? v.songs[v.idx] : v.phase === 'results' ? v.songs[0] : null
      if (song) return song.thumb || song.art || ''
      return v.playlist?.covers?.[0] || ''
    },
    effects() {
      return store.prefs.effects !== false
    }
  },
  mounted() {
    this.sizeGlow()
    window.addEventListener('resize', this.sizeGlow, { passive: true })
  },
  unmounted() {
    window.removeEventListener('resize', this.sizeGlow)
  },
  methods: {
    sizeGlow() {
      this.glowScale = (Math.max(window.innerWidth, window.innerHeight) / GLOW_PX) * GLOW_OVERSCAN
    }
  }
}
</script>
