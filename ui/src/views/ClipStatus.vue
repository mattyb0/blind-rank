<template>
  <div class="pt-2">
    <div class="h-1.5 overflow-hidden rounded-full bg-accented">
      <div
        v-countdown-bar="bar"
        class="h-full origin-left rounded-full will-change-transform"
        :class="thinking ? 'bg-warning' : 'bg-primary'"
      />
    </div>
    <div class="mt-2 flex items-center gap-3 text-sm">
      <template v-if="thinking && !placedNow">
        <span
          class="font-mono text-2xl font-black tabular-nums"
          :class="thinkLeft <= urgentAt ? 'animate-pulse text-error' : 'text-warning'"
        >{{ thinkLeft }}s</span>
        <span class="text-muted">{{ v.selected != null ? `to lock in, or it goes to #${v.selected + 1}` : "to lock in, then it's placed for you" }}</span>
      </template>
      <template v-else-if="thinking">
        <span class="font-mono text-2xl font-black tabular-nums text-muted">{{ thinkLeft }}s</span>
        <span class="text-muted">until {{ waitingText }} {{ waiting.length === 1 ? 'is' : 'are' }} placed automatically</span>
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
// The only part of the game screen that follows the clock. It checks the time often, but
// only re-renders when something it shows changes (about once a second); the progress
// bar animates itself (v-countdown-bar).
import { store, roomView, act, isHost, hostNow } from '../store.js'
import { play as sfx } from '../sfx.js'

const CLOCK_CHECK_MS = 100
const MS_PER_S = 1000
/** Last seconds of think time that tick and turn red. */
const URGENT_AT_S = 5

/** Everything the template shows that depends on the time, as one comparable string. */
function shownAt(v, now) {
  if (!v) return ''
  const think = v.thinkEndsAt ? Math.ceil((v.thinkEndsAt - now) / MS_PER_S) : ''
  const play = v.play
  const clip = play && !v.clipDone ? Math.ceil((play.startedAt + play.clipMs - now) / MS_PER_S) : ''
  return `${v.idx}|${think}|${clip}`
}

export default {
  emits: ['time-up'],
  data() {
    return { clock: hostNow(), timer: null, urgentAt: URGENT_AT_S, lastTick: null }
  },
  computed: {
    v() { return roomView() },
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
      return this.v.thinkEndsAt ? Math.max(0, Math.ceil((this.v.thinkEndsAt - this.clock) / MS_PER_S)) : 0
    },
    /** What the progress bar animates: think time draining, or the clip filling up. */
    bar() {
      const v = this.v
      if (this.thinking) {
        return { start: v.thinkEndsAt - v.settings.think * MS_PER_S, end: v.thinkEndsAt, now: this.clock, drain: true }
      }
      if (v.play && !v.clipDone) {
        return { start: v.play.startedAt, end: v.play.startedAt + v.play.clipMs, now: this.clock, drain: false }
      }
      return null
    },
    status() {
      const v = this.v
      if (v.advancing) return v.idx + 1 >= v.n ? 'Revealing results…' : 'Next song coming up…'
      if (this.clipRunning) return `${Math.ceil((v.play.clipMs - this.elapsed) / MS_PER_S)}s left · from ${formatTime(v.play.startMs)}`
      return this.waiting.length ? `Waiting on ${this.waitingText}` : 'Everyone locked in'
    },
    waiting() {
      return this.v.players.filter(p => !p.placed).map(p => (p.id === this.v.you ? 'you' : p.name))
    },
    waitingText() { return this.waiting.join(', ') }
  },
  watch: {
    thinkLeft(left) {
      if (!this.thinking || this.placedNow || left === this.lastTick) return
      this.lastTick = left
      if (left <= 0) this.$emit('time-up')
      else if (left <= URGENT_AT_S) sfx('urgent')
    }
  },
  mounted() {
    this.timer = setInterval(this.check, CLOCK_CHECK_MS)
  },
  unmounted() {
    clearInterval(this.timer)
  },
  methods: {
    act,
    /** Move the clock only when that changes what's on screen. */
    check() {
      const now = hostNow()
      if (shownAt(this.v, now) !== shownAt(this.v, this.clock)) this.clock = now
    }
  }
}

function formatTime(ms) {
  const s = Math.floor(ms / MS_PER_S)
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`
}
</script>
