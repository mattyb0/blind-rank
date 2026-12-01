<template>
  <UPopover @update:open="opened">
    <UButton color="neutral" variant="ghost" :icon="icon" aria-label="Volume" />
    <template #content>
      <div class="w-64 space-y-4 p-4">
        <div class="space-y-2">
          <div class="flex items-center gap-2 text-sm">
            <UIcon name="i-simple-icons-spotify" class="size-4 text-[#1DB954] dark:text-[#1ED760]" />
            <span class="flex-1 font-medium">Music</span>
            <span class="w-8 text-right font-mono text-muted">{{ musicLabel }}</span>
          </div>
          <USlider
            :model-value="music ?? 0"
            :disabled="music == null"
            size="sm"
            @update:model-value="setMusicVolume"
          />
          <p v-if="music == null" class="text-xs text-muted">{{ musicHint }}</p>
        </div>
        <div class="space-y-2">
          <div class="flex items-center gap-2 text-sm">
            <UIcon name="i-lucide-sparkles" class="size-4 text-primary" />
            <span class="flex-1 font-medium">Sound effects</span>
            <span class="w-8 text-right font-mono text-muted">{{ effects }}</span>
          </div>
          <USlider :model-value="effects" size="sm" color="secondary" @update:model-value="setEffectsVolume" />
        </div>
        <UButton
          block
          color="neutral"
          variant="soft"
          :icon="s.prefs.muted ? 'i-lucide-volume-2' : 'i-lucide-volume-x'"
          :label="s.prefs.muted ? 'Unmute' : 'Mute everything'"
          @click="toggleMute"
        />
      </div>
    </template>
  </UPopover>
</template>

<script>
import { store, refreshDevices, setMusicVolume, setEffectsVolume, toggleMute } from '../store.js'

/** Below this the icon shows one sound wave instead of two. */
const LOUD_FROM = 50

export default {
  computed: {
    s() { return store },
    /** The Spotify device's volume, or null when there's none we can change. */
    music() { return store.spotify?.user ? store.deviceVolume : null },
    effects() { return store.prefs.muted ? 0 : store.prefs.sfxVolume },
    musicLabel() { return this.music == null ? '–' : this.music },
    musicHint() {
      if (!store.spotify?.user) return 'Log into Spotify to control the music.'
      if (!store.prefs.deviceId) return 'Pick a Spotify device first.'
      return "This device doesn't share its volume. Use its own control."
    },
    icon() {
      const level = this.music ?? this.effects
      if (store.prefs.muted || level === 0) return 'i-lucide-volume-x'
      return level < LOUD_FROM ? 'i-lucide-volume-1' : 'i-lucide-volume-2'
    }
  },
  methods: {
    setMusicVolume,
    setEffectsVolume,
    toggleMute,
    /** Read the device's current volume each time the panel opens (it may have changed in Spotify). */
    opened(open) {
      if (open && store.spotify?.user) refreshDevices()
    }
  }
}
</script>
