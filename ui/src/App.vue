<template>
  <UApp>
    <Backdrop />
    <div class="flex min-h-screen flex-col text-default">
      <header class="sticky top-0 z-20 border-b border-default/50 bg-default/85">
        <div class="mx-auto flex max-w-6xl items-center gap-3 px-4 py-2.5">
          <div class="flex size-8 items-center justify-center rounded-lg bg-gradient-to-br from-primary to-secondary text-inverted shadow-lg shadow-primary/30">
            <UIcon name="i-lucide-list-ordered" class="size-5" />
          </div>
          <span class="text-lg font-black tracking-tight">Blind Rank</span>
          <UButton
            v-if="s.view"
            color="neutral"
            variant="soft"
            size="sm"
            class="font-mono tracking-widest"
            :icon="copied ? 'i-lucide-check' : 'i-lucide-hash'"
            :label="s.view.code"
            @click="copyCode"
          />
          <div class="flex-1" />
          <UTooltip :text="effectsOn ? 'Turn off background motion (faster)' : 'Turn on background motion'">
            <UButton
              color="neutral"
              variant="ghost"
              :icon="effectsOn ? 'i-lucide-sparkles' : 'i-lucide-sparkle'"
              :aria-label="effectsOn ? 'Turn off background motion' : 'Turn on background motion'"
              @click="savePrefs({ effects: !effectsOn })"
            />
          </UTooltip>
          <UButton
            color="neutral"
            variant="ghost"
            :icon="s.prefs.muted ? 'i-lucide-volume-x' : 'i-lucide-volume-2'"
            :aria-label="s.prefs.muted ? 'Turn sounds on' : 'Mute sounds'"
            @click="toggleMute"
          />
          <SpotifyPanel />
          <UColorModeButton />
        </div>
      </header>

      <main class="mx-auto w-full max-w-6xl flex-1 px-4 py-6">
        <UAlert
          v-if="s.error"
          class="mb-4 animate-rise"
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
import { store, savePrefs } from './store.js'
import Backdrop from './views/Backdrop.vue'
import SpotifyPanel from './views/SpotifyPanel.vue'
import HomeView from './views/HomeView.vue'
import LobbyView from './views/LobbyView.vue'
import GameView from './views/GameView.vue'
import ResultsView from './views/ResultsView.vue'

const COPIED_MS = 1500

export default {
  components: { Backdrop, SpotifyPanel, HomeView, LobbyView, GameView, ResultsView },
  data() {
    return { copied: false }
  },
  computed: {
    s() { return store },
    effectsOn() { return store.prefs.effects !== false }
  },
  methods: {
    savePrefs,
    toggleMute() {
      savePrefs({ muted: !store.prefs.muted })
    },
    async copyCode() {
      try {
        await navigator.clipboard.writeText(store.view.code)
        this.copied = true
        setTimeout(() => { this.copied = false }, COPIED_MS)
      } catch { /* the code is on screen anyway */ }
    }
  }
}
</script>
