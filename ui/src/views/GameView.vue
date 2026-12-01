<template>
  <div class="grid gap-4 lg:grid-cols-[1fr_320px]">
    <div class="space-y-4">
      <UCard>
        <div class="flex gap-4">
          <img v-if="song.art || song.thumb" :src="song.art || song.thumb" alt="" class="size-24 shrink-0 rounded-md object-cover" />
          <div v-else class="flex size-24 shrink-0 items-center justify-center rounded-md bg-elevated">
            <UIcon name="i-lucide-music" class="size-8 text-muted" />
          </div>
          <div class="min-w-0 flex-1 space-y-1">
            <p class="text-sm text-muted">Song {{ v.idx + 1 }} of {{ v.n }}</p>
            <p class="truncate text-xl font-bold">{{ song.name }}</p>
            <p class="truncate text-muted">{{ song.artists }}</p>
            <UProgress :model-value="progress" size="sm" class="pt-2" />
            <p class="text-sm text-muted">{{ clipStatus }}</p>
          </div>
        </div>
        <div v-if="isHost" class="mt-4 flex flex-wrap gap-2">
          <UButton size="sm" color="neutral" variant="outline" icon="i-lucide-fast-forward" label="Skip ahead 15s" :disabled="v.clipDone" @click="act({ type: 'skip' })" />
          <UButton size="sm" color="neutral" variant="outline" icon="i-lucide-skip-forward" label="End clip" :disabled="v.clipDone" @click="act({ type: 'endclip' })" />
        </div>
      </UCard>

      <UCard>
        <template #header>
          <div class="flex items-center justify-between">
            <h2 class="font-bold">Your ranking</h2>
            <UButton
              v-if="!placedNow"
              icon="i-lucide-lock"
              label="Lock it in"
              :disabled="pick == null"
              @click="lockIn"
            />
            <UBadge v-else color="success" variant="subtle" icon="i-lucide-check" label="Locked in" />
          </div>
        </template>
        <ol class="space-y-1.5">
          <li v-for="(si, k) in mySlots" :key="k">
            <button
              type="button"
              class="flex w-full items-center gap-3 rounded-md border px-3 py-2 text-left transition-colors"
              :class="slotClass(si, k)"
              :disabled="si != null || placedNow"
              @click="pick = pick === k ? null : k"
            >
              <span class="w-6 text-right font-mono text-sm text-muted">{{ k + 1 }}</span>
              <span v-if="si != null" class="min-w-0 flex-1 truncate">
                <b>{{ v.songs[si].name }}</b> <span class="text-muted">· {{ v.songs[si].artists }}</span>
              </span>
              <span v-else-if="pick === k" class="flex-1 font-semibold text-primary">{{ song.name }} goes here</span>
              <span v-else class="flex-1 text-dimmed">empty</span>
            </button>
          </li>
        </ol>
      </UCard>
    </div>

    <div class="space-y-4">
      <UCard>
        <template #header>
          <h2 class="font-bold">Players</h2>
          <p class="text-sm text-muted">
            {{ v.idx < v.half ? 'Boards stay hidden until halfway.' : 'You can see which spots are taken, not by what.' }}
          </p>
        </template>
        <ul class="space-y-3">
          <li v-for="p in others" :key="p.id">
            <div class="flex items-center gap-2">
              <span class="flex-1 truncate">{{ p.name }}</span>
              <UBadge v-if="!p.online" color="neutral" variant="outline" label="Offline" />
              <UButton
                v-if="isHost && !p.online"
                color="neutral"
                variant="ghost"
                size="xs"
                icon="i-lucide-x"
                :aria-label="`Remove ${p.name}`"
                @click="act({ type: 'kick', target: p.id })"
              />
              <UBadge v-if="p.placed" color="success" variant="subtle" label="Locked" />
              <UBadge v-else color="neutral" variant="subtle" label="Thinking" />
            </div>
            <div v-if="p.slots" class="mt-1 flex gap-0.5">
              <span v-for="(taken, k) in p.slots" :key="k" class="h-2 flex-1 rounded-sm" :class="taken ? 'bg-primary' : 'bg-elevated'" />
            </div>
          </li>
          <li v-if="!others.length" class="text-sm text-muted">Just you for now.</li>
        </ul>
      </UCard>
      <UButton block color="neutral" variant="outline" :label="isHost ? 'End game for everyone' : 'Leave game'" @click="quit" />
    </div>

    <UModal v-model:open="confirmQuit" :title="isHost ? 'End the game for everyone?' : 'Leave this game?'">
      <template #footer>
        <div class="flex w-full justify-end gap-2">
          <UButton color="neutral" variant="ghost" label="Cancel" @click="confirmQuit = false" />
          <UButton color="error" :label="isHost ? 'End game' : 'Leave'" @click="doQuit" />
        </div>
      </template>
    </UModal>
  </div>
</template>

<script>
import { store, act, hostNow } from '../store.js'

const CLOCK_TICK_MS = 100

export default {
  data() {
    return { pick: null, clock: hostNow(), timer: null, confirmQuit: false }
  },
  computed: {
    v() { return store.view },
    isHost() { return this.v.you === this.v.hostId },
    me() { return this.v.players.find(p => p.id === this.v.you) },
    others() { return this.v.players.filter(p => p.id !== this.v.you) },
    mySlots() { return this.me?.slots || [] },
    placedNow() { return !!this.me?.placed },
    song() { return this.v.songs[this.v.idx] || {} },
    elapsed() {
      const play = this.v.play
      return play ? Math.max(0, this.clock - play.startedAt) : 0
    },
    progress() {
      const play = this.v.play
      if (!play || this.v.clipDone) return 100
      return Math.min(100, (this.elapsed / play.clipMs) * 100)
    },
    clipStatus() {
      const play = this.v.play
      if (this.v.advancing) return 'Next song coming up…'
      if (!play || this.v.clipDone) return 'Clip over. Lock it in to move on.'
      const left = Math.ceil((play.clipMs - this.elapsed) / 1000)
      return `${Math.max(0, left)}s left · from ${formatTime(play.startMs)}`
    }
  },
  watch: {
    'v.idx'() { this.pick = null }
  },
  mounted() {
    this.timer = setInterval(() => { this.clock = hostNow() }, CLOCK_TICK_MS)
  },
  unmounted() {
    clearInterval(this.timer)
  },
  methods: {
    act,
    slotClass(si, k) {
      if (si != null) return 'border-default bg-elevated/50 cursor-default'
      if (this.pick === k) return 'border-primary bg-primary/10'
      if (this.placedNow) return 'border-dashed border-default opacity-60'
      return 'border-dashed border-accented hover:border-primary hover:bg-primary/5'
    },
    async lockIn() {
      if (await act({ type: 'place', slot: this.pick })) this.pick = null
    },
    quit() {
      this.confirmQuit = true
    },
    doQuit() {
      this.confirmQuit = false
      act({ type: this.isHost ? 'endgame' : 'leave' })
    }
  }
}

function formatTime(ms) {
  const s = Math.floor(ms / 1000)
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`
}
</script>
