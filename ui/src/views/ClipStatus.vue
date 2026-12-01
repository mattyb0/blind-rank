<template>
  <div class="pt-2">
    <UProgress :model-value="progress" size="sm" :color="thinking ? 'warning' : 'primary'" />
    <div class="mt-2 flex items-center gap-3 text-sm">
      <template v-if="thinking">
        <span
          class="font-mono text-2xl font-black tabular-nums"
          :class="thinkLeft <= urgentAt ? 'animate-pulse text-error' : 'text-warning'"
        >{{ thinkLeft }}s</span>
        <span class="text-muted">to lock in, then it's placed for you</span>
      </template>
      <span v-else class="text-muted">{{ status }}</span>
      <div class="flex-1" />
      <template v-if="host && clipRunning">
        <UTooltip text="Skip 15s further into the song">
          <UButton size="sm" color="neutral" variant="ghost" icon="i-lucide-fast-forward" aria-label="Skip ahead 15 seconds" @click="act({ type: 'skip' })" />
        </UTooltip>
        <UTooltip text="End this clip now">
          <UButton size="sm" color="neutral" variant="ghost" icon="i-lucide-skip-forward" aria-label="End clip" @click="act({ type: 'endclip' })" />
        </UTooltip>
      </template>
    </div>
  </div>
</template>

<script>
// The only part of the game screen that changes every tick, kept separate so the rest of
// the screen doesn't redraw with it.
import { store, act, isHost, hostNow } from '../store.js'
import { play as sfx } from '../sfx.js'

const CLOCK_TICK_MS = 100
/** Last seconds of think time that tick and turn red. */
const URGENT_AT_S = 5

export default {
  data() {
    return { clock: hostNow(), timer: null, urgentAt: URGENT_AT_S, lastTick: null }
  },
  computed: {
    v() { return store.view },
    host() { return isHost() },
    placedNow() { return !!this.v.players.find(p => p.id === this.v.you)?.placed },
    elapsed() {
      const play = this.v.play
      return play ? Math.max(0, this.clock - play.startedAt) : 0
    },
    clipRunning() {
      const play = this.v.play
      return !!play && !this.v.clipDone && this.elapsed < play.clipMs
    },
    thinking() { return !!this.v.thinkEndsAt && !this.v.advancing },
    thinkLeft() {
      return this.v.thinkEndsAt ? Math.max(0, Math.ceil((this.v.thinkEndsAt - this.clock) / 1000)) : 0
    },
    progress() {
      const v = this.v
      if (this.thinking) {
        const total = v.settings.think * 1000
        return Math.max(0, Math.min(100, ((v.thinkEndsAt - this.clock) / total) * 100))
      }
      if (!v.play || v.clipDone) return 100
      return Math.min(100, (this.elapsed / v.play.clipMs) * 100)
    },
    status() {
      const v = this.v
      if (v.advancing) return v.idx + 1 >= v.n ? 'Revealing results…' : 'Next song coming up…'
      if (this.clipRunning) return `${Math.ceil((v.play.clipMs - this.elapsed) / 1000)}s left · from ${formatTime(v.play.startMs)}`
      const waiting = v.players.filter(p => !p.placed).map(p => (p.id === v.you ? 'you' : p.name))
      return waiting.length ? `Waiting on ${waiting.join(', ')}` : 'Everyone locked in'
    }
  },
  watch: {
    thinkLeft(left) {
      if (!this.thinking || this.placedNow || left === this.lastTick || left <= 0) return
      this.lastTick = left
      if (left <= URGENT_AT_S) sfx('urgent')
    }
  },
  mounted() {
    this.timer = setInterval(() => { this.clock = hostNow() }, CLOCK_TICK_MS)
  },
  unmounted() {
    clearInterval(this.timer)
  },
  methods: { act }
}

function formatTime(ms) {
  const s = Math.floor(ms / 1000)
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`
}
</script>
