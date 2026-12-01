<template>
  <div class="grid gap-5 lg:grid-cols-[1fr_300px]">
    <div class="space-y-5">
      <!-- Now playing -->
      <section :key="v.idx" class="relative animate-rise overflow-hidden rounded-3xl border border-default bg-default/55 p-5 backdrop-blur-xl sm:p-6">
        <div class="flex flex-col gap-5 sm:flex-row sm:items-center">
          <div class="relative shrink-0 self-center">
            <div
              class="absolute -inset-3 rounded-[1.75rem] bg-gradient-to-br from-primary to-secondary opacity-60 blur-xl transition-opacity duration-700"
              :class="clipRunning ? 'animate-pulse' : 'opacity-20'"
            />
            <img
              v-if="art"
              :src="art"
              alt=""
              class="relative size-40 rounded-2xl object-cover shadow-2xl sm:size-48"
            />
            <div v-else class="relative flex size-40 items-center justify-center rounded-2xl bg-elevated shadow-2xl sm:size-48">
              <UIcon name="i-lucide-disc-3" class="size-16 animate-spin-slow text-muted" />
            </div>
          </div>

          <div class="min-w-0 flex-1 space-y-2">
            <p class="text-sm font-semibold uppercase tracking-wider text-muted">
              Song {{ v.idx + 1 }} <span class="text-dimmed">/ {{ v.n }}</span>
            </p>
            <h1 class="truncate text-3xl font-black tracking-tight sm:text-4xl">{{ song.name }}</h1>
            <p class="truncate text-lg text-muted">{{ song.artists }}</p>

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
                <span v-else class="text-muted">{{ clipStatus }}</span>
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
          </div>
        </div>

        <div
          v-if="v.autoPlaced"
          class="mt-4 flex animate-pop items-center gap-2 rounded-xl bg-warning/10 px-3 py-2 text-sm text-warning"
        >
          <UIcon name="i-lucide-timer-off" class="size-4" />
          Time's up! It went to #{{ myAutoSpot }}.
        </div>
      </section>

      <!-- My board -->
      <section class="rounded-3xl border border-default bg-default/55 p-4 backdrop-blur-xl sm:p-5">
        <div class="mb-3 flex items-center justify-between px-1">
          <h2 class="text-lg font-bold">Your ranking</h2>
          <span v-if="placedNow" class="flex items-center gap-1.5 text-sm font-semibold text-success">
            <UIcon name="i-lucide-lock" class="size-4" /> Locked in
          </span>
          <span v-else class="hidden text-xs text-muted sm:block">
            <UKbd value="1" />–<UKbd value="9" /> pick · <UKbd value="enter" /> lock in
          </span>
        </div>

        <ol class="space-y-1.5">
          <li v-for="(si, k) in mySlots" :key="k" class="flex items-stretch gap-2">
            <button
              type="button"
              class="flex min-w-0 flex-1 items-center gap-3 rounded-xl border px-3 py-2.5 text-left transition-all"
              :class="slotClass(si, k)"
              :disabled="si != null || placedNow"
              @click="pick(k)"
            >
              <span class="w-7 shrink-0 text-right font-mono text-xl font-black" :class="si != null ? 'text-muted' : 'text-dimmed'">{{ k + 1 }}</span>
              <template v-if="si != null">
                <img v-if="v.songs[si].thumb" :src="v.songs[si].thumb" alt="" class="size-8 rounded object-cover" />
                <span class="min-w-0 flex-1 truncate">
                  <b>{{ v.songs[si].name }}</b> <span class="text-muted">· {{ v.songs[si].artists }}</span>
                </span>
                <UIcon v-if="si === v.idx" name="i-lucide-sparkle" class="size-4 animate-pop text-primary" />
              </template>
              <span v-else-if="selected === k" class="flex-1 truncate font-semibold text-primary">{{ song.name }}</span>
              <span v-else class="flex-1" />
            </button>
            <UButton
              v-if="selected === k && !placedNow"
              class="animate-pop bg-gradient-to-r from-primary to-secondary px-5 shadow-lg shadow-primary/30"
              icon="i-lucide-lock"
              label="Lock in"
              @click="lockIn"
            />
          </li>
        </ol>
      </section>
    </div>

    <!-- Everyone else -->
    <aside class="space-y-4">
      <section class="rounded-3xl border border-default bg-default/55 p-4 backdrop-blur-xl">
        <h2 class="mb-1 font-bold">Players</h2>
        <p class="mb-3 text-xs text-muted">
          {{ v.idx < v.half ? 'Boards stay hidden until halfway.' : 'You can see which spots are taken, not by what.' }}
        </p>
        <ul class="space-y-3">
          <li v-for="p in v.players" :key="p.id">
            <div class="flex items-center gap-2">
              <UChip :color="p.online ? 'success' : 'neutral'" inset position="bottom-right" size="sm">
                <UAvatar :alt="p.name" size="sm" />
              </UChip>
              <span class="min-w-0 flex-1 truncate text-sm font-medium">{{ p.id === v.you ? 'You' : p.name }}</span>
              <UIcon v-if="p.placed" name="i-lucide-circle-check" class="size-5 animate-pop text-success" />
              <UIcon v-else name="i-lucide-ellipsis" class="size-5 animate-pulse text-muted" />
              <UButton
                v-if="host && !p.online"
                color="neutral"
                variant="ghost"
                size="xs"
                icon="i-lucide-x"
                :aria-label="`Remove ${p.name}`"
                @click="act({ type: 'kick', target: p.id })"
              />
            </div>
            <div v-if="p.id !== v.you && p.slots" class="mt-1.5 flex gap-0.5 pl-9">
              <span
                v-for="(taken, k) in p.slots"
                :key="k"
                class="h-1.5 flex-1 rounded-full transition-colors"
                :class="taken ? 'bg-primary' : 'bg-accented'"
              />
            </div>
          </li>
        </ul>
      </section>
      <UButton block color="neutral" variant="ghost" icon="i-lucide-log-out" :label="host ? 'End game for everyone' : 'Leave game'" @click="confirmQuit = true" />
    </aside>

    <UModal v-model:open="confirmQuit" :title="host ? 'End the game for everyone?' : 'Leave this game?'">
      <template #footer>
        <div class="flex w-full justify-end gap-2">
          <UButton color="neutral" variant="ghost" label="Cancel" @click="confirmQuit = false" />
          <UButton color="error" :label="host ? 'End game' : 'Leave'" @click="quit" />
        </div>
      </template>
    </UModal>
  </div>
</template>

<script>
import { store, act, isHost, hostNow, placeSong, selectSlot } from '../store.js'
import { play as sfx } from '../sfx.js'

const CLOCK_TICK_MS = 100
/** Last seconds of think time that tick louder and turn red. */
const URGENT_AT_S = 5
/** Keys 1-9 pick spots 1-9, 0 picks spot 10. */
const DIGIT_TEN = 10

export default {
  data() {
    return { selected: null, clock: hostNow(), timer: null, confirmQuit: false, urgentAt: URGENT_AT_S, lastTick: null }
  },
  computed: {
    v() { return store.view },
    host() { return isHost() },
    me() { return this.v.players.find(p => p.id === this.v.you) },
    mySlots() { return this.me?.slots || [] },
    placedNow() { return !!this.me?.placed },
    song() { return this.v.songs[this.v.idx] || {} },
    art() { return this.song.art || this.song.thumb },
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
    clipStatus() {
      const v = this.v
      if (v.advancing) return v.idx + 1 >= v.n ? 'Revealing results…' : 'Next song coming up…'
      if (this.clipRunning) {
        return `${Math.ceil((v.play.clipMs - this.elapsed) / 1000)}s left · from ${formatTime(v.play.startMs)}`
      }
      const waiting = v.players.filter(p => !p.placed).map(p => (p.id === v.you ? 'you' : p.name))
      return waiting.length ? `Waiting on ${waiting.join(', ')}` : 'Everyone locked in'
    },
    myAutoSpot() {
      return this.mySlots.indexOf(this.v.idx) + 1
    }
  },
  watch: {
    'v.idx'() { this.selected = null },
    thinkLeft(left) {
      if (!this.thinking || this.placedNow || left === this.lastTick || left <= 0) return
      this.lastTick = left
      if (left <= URGENT_AT_S) sfx('urgent')
    }
  },
  mounted() {
    this.timer = setInterval(() => { this.clock = hostNow() }, CLOCK_TICK_MS)
    window.addEventListener('keydown', this.onKey)
  },
  unmounted() {
    clearInterval(this.timer)
    window.removeEventListener('keydown', this.onKey)
  },
  methods: {
    act,
    slotClass(si, k) {
      if (si != null) return 'border-transparent bg-elevated/70 cursor-default'
      if (this.selected === k) return 'border-primary bg-primary/10 ring-2 ring-primary/40 scale-[1.01]'
      if (this.placedNow) return 'border-dashed border-default opacity-50'
      return 'border-dashed border-accented hover:border-primary hover:bg-primary/5'
    },
    pick(k) {
      if (this.placedNow || this.mySlots[k] != null) return
      this.selected = this.selected === k ? null : k
      selectSlot(this.selected)
    },
    async lockIn() {
      if (this.selected == null || this.placedNow) return
      if (await placeSong(this.selected)) this.selected = null
    },
    onKey(e) {
      if (e.target.closest?.('input, textarea, [contenteditable]')) return
      if (/^[0-9]$/.test(e.key)) {
        const n = e.key === '0' ? DIGIT_TEN : Number(e.key)
        if (n <= this.mySlots.length) this.pick(n - 1)
      } else if (e.key === 'Enter') {
        this.lockIn()
      } else if (e.key === 'Escape' && this.selected != null) {
        this.selected = null
        selectSlot(null)
      }
    },
    quit() {
      this.confirmQuit = false
      act({ type: this.host ? 'endgame' : 'leave' })
    }
  }
}

function formatTime(ms) {
  const s = Math.floor(ms / 1000)
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`
}
</script>
