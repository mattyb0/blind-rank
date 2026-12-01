<template>
  <div class="relative space-y-6 pb-28">
    <!-- Confetti -->
    <div class="pointer-events-none fixed inset-0 z-30 overflow-hidden" aria-hidden="true">
      <span
        v-for="c in confetti"
        :key="c.id"
        class="absolute -top-4 block animate-confetti rounded-sm motion-reduce:hidden"
        :class="c.color"
        :style="{ left: c.left + '%', width: c.size + 'px', height: c.size * 1.6 + 'px', animationDelay: c.delay + 's', animationDuration: c.dur + 's' }"
      />
    </div>

    <header class="animate-rise text-center">
      <p class="text-sm font-semibold uppercase tracking-[0.3em] text-muted">The big reveal</p>
      <h1 class="mt-1 bg-gradient-to-r from-primary via-secondary to-primary bg-clip-text text-4xl font-black tracking-tight text-transparent sm:text-5xl">
        {{ multi ? 'Group ranking' : 'Your ranking' }}
      </h1>
    </header>

    <!-- Podium -->
    <section class="grid grid-cols-3 items-end gap-3 sm:gap-5">
      <div
        v-for="p in podium"
        :key="p.row.song"
        class="flex animate-rise flex-col items-center text-center"
        :class="p.order"
        :style="{ animationDelay: p.delay + 'ms' }"
      >
        <div class="relative">
          <img
            v-if="songOf(p.row).art || songOf(p.row).thumb"
            :src="songOf(p.row).art || songOf(p.row).thumb"
            alt=""
            class="rounded-2xl object-cover shadow-2xl"
            :class="p.size"
          />
          <div v-else class="flex items-center justify-center rounded-2xl bg-elevated shadow-2xl" :class="p.size">
            <UIcon name="i-lucide-music" class="size-10 text-muted" />
          </div>
          <span class="absolute -right-3 -top-3 text-3xl drop-shadow sm:text-4xl">{{ p.medal }}</span>
        </div>
        <p class="mt-3 line-clamp-2 font-black leading-tight sm:text-lg">{{ songOf(p.row).name }}</p>
        <p class="line-clamp-1 text-sm text-muted">{{ songOf(p.row).artists }}</p>
        <div class="mt-1 flex flex-wrap justify-center gap-1">
          <UBadge v-if="p.row.unanimous" color="success" variant="subtle" size="sm" label="unanimous" />
          <UBadge v-if="p.row.divisive" color="warning" variant="subtle" size="sm" label="divisive" />
        </div>
      </div>
    </section>

    <!-- The rest -->
    <section v-if="rest.length" class="rounded-3xl border border-default bg-default/55 p-4 backdrop-blur-xl sm:p-5">
      <ol class="space-y-1.5">
        <li
          v-for="(row, i) in rest"
          :key="row.song"
          class="flex animate-rise items-center gap-3 rounded-xl px-2 py-1.5 hover:bg-elevated/50"
          :style="{ animationDelay: revealDelay + i * restStagger + 'ms' }"
        >
          <span class="w-7 text-right font-mono text-lg font-black text-muted">{{ i + podiumSize + 1 }}</span>
          <img v-if="songOf(row).thumb" :src="songOf(row).thumb" alt="" class="size-10 rounded-lg object-cover" />
          <div class="min-w-0 flex-1">
            <p class="truncate font-semibold">
              {{ songOf(row).name }}
              <UBadge v-if="row.unanimous" class="ml-1" color="success" variant="subtle" size="sm" label="unanimous" />
              <UBadge v-if="row.divisive" class="ml-1" color="warning" variant="subtle" size="sm" label="most divisive" />
            </p>
            <p class="truncate text-sm text-muted">{{ songOf(row).artists }}</p>
          </div>
          <div v-if="multi" class="hidden flex-wrap justify-end gap-1 md:flex">
            <UTooltip v-for="(spot, pi) in row.spots" :key="pi" :text="v.players[pi].name">
              <span class="flex size-7 items-center justify-center rounded-full bg-elevated font-mono text-xs font-bold">
                {{ spot ?? '–' }}
              </span>
            </UTooltip>
          </div>
        </li>
      </ol>
    </section>

    <!-- Everyone's boards -->
    <section v-if="multi" class="space-y-3">
      <h2 class="text-lg font-bold">Everyone's lists</h2>
      <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <div v-for="p in v.players" :key="p.id" class="rounded-2xl border border-default bg-default/55 p-4 backdrop-blur-xl">
          <div class="mb-2 flex items-center gap-2">
            <UAvatar :alt="p.name" size="sm" />
            <h3 class="font-bold">{{ p.id === v.you ? 'You' : p.name }}</h3>
          </div>
          <ol class="space-y-1 text-sm">
            <li v-for="(si, k) in p.slots" :key="k" class="flex gap-2">
              <span class="w-5 text-right font-mono text-muted">{{ k + 1 }}</span>
              <span class="truncate">{{ si != null ? v.songs[si].name : '–' }}</span>
            </li>
          </ol>
        </div>
      </div>
    </section>

    <div class="fixed inset-x-0 bottom-0 z-10 border-t border-default/50 bg-default/60 backdrop-blur-xl">
      <div class="mx-auto flex max-w-6xl items-center gap-3 px-4 py-3">
        <UButton color="neutral" variant="ghost" icon="i-lucide-log-out" label="Leave" @click="act({ type: 'leave' })" />
        <div class="flex-1" />
        <span v-if="!host" class="text-sm text-muted">The host can start another round.</span>
        <template v-else>
          <UButton color="neutral" variant="outline" icon="i-lucide-settings-2" label="Change settings" @click="act({ type: 'lobby' })" />
          <UButton
            size="lg"
            icon="i-lucide-shuffle"
            label="Play again"
            class="bg-gradient-to-r from-primary to-secondary shadow-lg shadow-primary/30"
            @click="act({ type: 'start' })"
          />
        </template>
      </div>
    </div>
  </div>
</template>

<script>
import { store, act, isHost } from '../store.js'

const PODIUM = 3
const CONFETTI_COUNT = 60
const CONFETTI_COLORS = ['bg-primary', 'bg-secondary', 'bg-warning', 'bg-success', 'bg-info']
/** Podium reveal delay by place (1st, 2nd, 3rd): 3rd shows first, the winner last. */
const PODIUM_DELAY_MS = [900, 500, 100]
const REST_START_MS = 1300
const REST_STAGGER_MS = 60

export default {
  data() {
    return {
      podiumSize: PODIUM,
      revealDelay: REST_START_MS,
      restStagger: REST_STAGGER_MS,
      confetti: Array.from({ length: CONFETTI_COUNT }, (_, id) => ({
        id,
        left: Math.random() * 100,
        size: 6 + Math.random() * 6,
        delay: Math.random() * 1.5,
        dur: 2.5 + Math.random() * 2,
        color: CONFETTI_COLORS[id % CONFETTI_COLORS.length]
      }))
    }
  },
  computed: {
    v() { return store.view },
    host() { return isHost() },
    multi() { return this.v.players.length > 1 },
    rows() { return this.v.results || [] },
    podium() {
      // Laid out 2nd, 1st, 3rd so the winner stands in the middle.
      const layout = [
        { place: 0, order: 'order-2', size: 'size-28 sm:size-44', medal: '🥇' },
        { place: 1, order: 'order-1', size: 'size-24 sm:size-36', medal: '🥈' },
        { place: 2, order: 'order-3', size: 'size-20 sm:size-32', medal: '🥉' }
      ]
      return layout
        .filter(l => this.rows[l.place])
        .map(l => ({ ...l, row: this.rows[l.place], delay: PODIUM_DELAY_MS[l.place] }))
    },
    rest() { return this.rows.slice(PODIUM) }
  },
  methods: {
    act,
    songOf(row) { return this.v.songs[row.song] }
  }
}
</script>
