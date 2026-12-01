<template>
  <UApp>
    <div class="min-h-screen bg-default text-default">
      <header class="flex items-center gap-3 border-b border-default px-4 py-3">
        <UIcon name="i-lucide-list-ordered" class="size-6 text-primary" />
        <span class="text-lg font-bold">Blind Rank</span>
        <UBadge v-if="s.view" variant="subtle" color="neutral" :label="`Room ${s.view.code}`" />
        <div class="flex-1" />
        <SpotifyPanel />
        <UColorModeButton />
      </header>

      <main class="mx-auto max-w-5xl p-4">
        <UAlert
          v-if="s.error"
          class="mb-4"
          color="error"
          variant="subtle"
          icon="i-lucide-circle-alert"
          :title="s.error"
          close
          @update:open="s.error = ''"
        />
        <HomeView v-if="!s.view" />
        <LobbyView v-else-if="s.view.phase === 'lobby'" />
        <GameView v-else-if="s.view.phase === 'playing'" />
        <ResultsView v-else />
      </main>
    </div>
  </UApp>
</template>

<script>
import { store } from './store.js'
import SpotifyPanel from './views/SpotifyPanel.vue'
import HomeView from './views/HomeView.vue'
import LobbyView from './views/LobbyView.vue'
import GameView from './views/GameView.vue'
import ResultsView from './views/ResultsView.vue'

export default {
  components: { SpotifyPanel, HomeView, LobbyView, GameView, ResultsView },
  computed: {
    s() { return store }
  }
}
</script>
