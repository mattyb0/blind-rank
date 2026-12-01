<template>
  <div class="space-y-4">
    <UCard>
      <template #header>
        <h2 class="text-xl font-bold">The big reveal</h2>
        <p class="text-sm text-muted">Group ranking by average spot.</p>
      </template>
      <ol class="space-y-2">
        <li v-for="(row, i) in v.results" :key="row.song" class="flex items-center gap-3">
          <span class="w-6 text-right font-mono font-bold">{{ i + 1 }}</span>
          <img v-if="songOf(row).thumb" :src="songOf(row).thumb" alt="" class="size-10 rounded object-cover" />
          <div class="min-w-0 flex-1">
            <p class="truncate font-semibold">
              {{ songOf(row).name }}
              <UBadge v-if="row.unanimous" class="ml-1" color="success" variant="subtle" size="sm" label="unanimous" />
              <UBadge v-if="row.divisive" class="ml-1" color="warning" variant="subtle" size="sm" label="most divisive" />
            </p>
            <p class="truncate text-sm text-muted">{{ songOf(row).artists }}</p>
          </div>
          <div v-if="v.players.length > 1" class="hidden flex-wrap justify-end gap-1 sm:flex">
            <UBadge
              v-for="(spot, pi) in row.spots"
              :key="pi"
              color="neutral"
              variant="outline"
              size="sm"
              :label="`${v.players[pi].name}: ${spot ? '#' + spot : '–'}`"
            />
          </div>
        </li>
      </ol>
    </UCard>

    <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      <UCard v-for="p in v.players" :key="p.id">
        <template #header>
          <h3 class="font-bold">{{ p.name }}</h3>
        </template>
        <ol class="space-y-1 text-sm">
          <li v-for="(si, k) in p.slots" :key="k" class="flex gap-2">
            <span class="w-5 text-right font-mono text-muted">{{ k + 1 }}</span>
            <span class="truncate">{{ si != null ? v.songs[si].name : '–' }}</span>
          </li>
        </ol>
      </UCard>
    </div>

    <div class="flex justify-end gap-2">
      <span v-if="!isHost" class="text-sm text-muted">The host can start another game.</span>
      <template v-else>
        <UButton color="neutral" variant="outline" label="Change settings" @click="act({ type: 'lobby' })" />
        <UButton icon="i-lucide-shuffle" label="Play again (new shuffle)" @click="act({ type: 'start' })" />
      </template>
    </div>
  </div>
</template>

<script>
import { store, act } from '../store.js'

export default {
  computed: {
    v() { return store.view },
    isHost() { return this.v.you === this.v.hostId }
  },
  methods: {
    act,
    songOf(row) { return this.v.songs[row.song] }
  }
}
</script>
