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
          <VolumeControl />
          <SpotifyPanel />
          <UColorModeButton />
        </div>
      </header>

      <main class="mx-auto w-full max-w-6xl flex-1 px-4 py-6">
        <!-- One screen per phase. Vue's Transition fades the old one out before the new one
             comes in, so phases change smoothly instead of jumping. -->
        <Transition
          mode="out-in"
          enter-active-class="transition duration-300 ease-out"
          enter-from-class="opacity-0 translate-y-3"
          leave-active-class="transition duration-200 ease-in"
          leave-to-class="opacity-0 -translate-y-3"
        >
          <component :is="screen" :key="screen" />
        </Transition>
      </main>
    </div>
  </UApp>
</template>

<script>
import { store, savePrefs } from './store.js'
import Backdrop from './views/Backdrop.vue'
import SpotifyPanel from './views/SpotifyPanel.vue'
import VolumeControl from './views/VolumeControl.vue'
import HomeView from './views/HomeView.vue'
import LobbyView from './views/LobbyView.vue'
import GameView from './views/GameView.vue'
import ResultsView from './views/ResultsView.vue'

const COPIED_MS = 1500

export default {
  components: { Backdrop, SpotifyPanel, VolumeControl, HomeView, LobbyView, GameView, ResultsView },
  setup() {
    return { toast: useToast() }
  },
  data() {
    return { copied: false }
  },
  computed: {
    s() { return store },
    effectsOn() { return store.prefs.effects !== false },
    screen() {
      const phase = store.view?.phase
      return phase === 'lobby' ? 'LobbyView' : phase === 'playing' ? 'GameView' : phase === 'results' ? 'ResultsView' : 'HomeView'
    }
  },
  watch: {
    // Errors show as toasts that go away by themselves, so a fixed problem doesn't linger.
    // The same message again replaces its toast instead of stacking.
    's.error'(message) {
      if (!message) return
      this.toast.add({ id: message, title: message, color: 'error', icon: 'i-lucide-circle-alert' })
      store.error = ''
    }
  },
  methods: {
    savePrefs,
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
