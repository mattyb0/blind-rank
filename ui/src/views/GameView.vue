<template>
  <div class="grid gap-5 lg:grid-cols-[1fr_300px]">
    <div class="space-y-5">
      <!-- Now playing -->
      <section :key="v.idx" class="relative animate-rise overflow-hidden rounded-3xl border border-default bg-default/85 p-5 sm:p-6">
        <div class="flex flex-col gap-5 sm:flex-row sm:items-center">
          <div class="relative shrink-0 self-center">
            <div
              class="absolute -inset-1.5 rounded-[1.4rem] bg-gradient-to-br from-primary to-secondary transition-opacity duration-700"
              :class="v.clipDone ? 'opacity-25' : 'opacity-90'"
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

            <ClipStatus @time-up="lockInSelection" />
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
      <section class="rounded-3xl border border-default bg-default/85 p-4 sm:p-5">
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
          <li
            v-for="(si, k) in mySlots"
            :key="k"
            v-memo="[si, selected === k, placedNow, si != null && si === v.idx, song.name]"
            class="flex items-stretch gap-2"
          >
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
      <section class="rounded-3xl border border-default bg-default/85 p-4">
        <h2 class="mb-1 font-bold">Players</h2>
        <p class="mb-3 text-xs text-muted">
          {{ boardsHint }}
        </p>
        <ul class="space-y-3">
          <li v-for="p in v.players" :key="p.id" v-memo="[p.name, p.online, p.placed, slotsKey(p), host]">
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
            <div v-if="p.id !== v.you && p.slots" class="mt-1.5 flex gap-0.5 pl-9" role="img" :aria-label="`Spots ${p.name} has taken`">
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
import { store, roomView, act, isHost, placeSong, selectSlot } from '../store.js'
import ClipStatus from './ClipStatus.vue'

/** Keys 1-9 pick spots 1-9, 0 picks spot 10. */
const DIGIT_TEN = 10

export default {
  components: { ClipStatus },
  data() {
    // The host remembers our pick, so it survives a reload.
    return { selected: roomView().selected ?? null, confirmQuit: false }
  },
  computed: {
    v() { return roomView() },
    host() { return isHost() },
    me() { return this.v.players.find(p => p.id === this.v.you) },
    mySlots() { return this.me?.slots || [] },
    placedNow() { return !!this.me?.placed },
    song() { return this.v.songs[this.v.idx] || {} },
    art() { return this.song.art || this.song.thumb },
    myAutoSpot() {
      return this.mySlots.indexOf(this.v.idx) + 1
    },
    boardsHint() {
      const v = this.v
      if (v.settings.boards === 'hidden') return 'Boards stay hidden until the results.'
      if (v.settings.boards === 'always' || v.idx >= v.half) return 'You can see which spots are taken, not by what.'
      return 'Boards stay hidden until halfway.'
    }
  },
  watch: {
    'v.idx'() { this.selected = null }
  },
  mounted() {
    window.addEventListener('keydown', this.onKey)
  },
  unmounted() {
    window.removeEventListener('keydown', this.onKey)
  },
  methods: {
    act,
    /** A cheap stand-in for a player's board, so unchanged rows skip re-rendering. */
    slotsKey(p) {
      return p.slots ? p.slots.map(x => (x == null || x === false ? 0 : 1)).join('') : '-'
    },
    /** Our countdown hit zero: lock in the spot we picked, as we see it, without waiting
     *  for the host to place it (the host gives late picks a short grace). */
    lockInSelection() {
      if (this.selected != null && !this.placedNow) this.lockIn()
    },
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

</script>
