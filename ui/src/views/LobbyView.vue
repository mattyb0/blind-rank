<template>
  <div class="grid gap-4 md:grid-cols-2">
    <UCard class="md:col-span-2">
      <div class="flex flex-wrap items-center gap-4">
        <div class="flex-1">
          <p class="text-sm text-muted">Room code</p>
          <p class="font-mono text-4xl font-bold tracking-[0.3em]">{{ v.code }}</p>
        </div>
        <p class="text-sm text-muted sm:max-w-xs">
          Friends enter this under "join a friend". Works across the internet, no setup.
        </p>
        <UButton :icon="copied ? 'i-lucide-check' : 'i-lucide-copy'" :label="copied ? 'Copied' : 'Copy code'" color="neutral" variant="outline" @click="copyCode" />
      </div>
    </UCard>

    <UCard>
      <template #header>
        <h2 class="font-bold">Players</h2>
      </template>
      <ul class="space-y-2">
        <li v-for="p in v.players" :key="p.id" class="flex items-center gap-2">
          <UAvatar :alt="p.name" size="sm" />
          <span class="flex-1" :class="p.online ? '' : 'text-dimmed'">{{ p.name }}</span>
          <UBadge v-if="!p.online" color="neutral" variant="outline" label="Offline" />
          <UBadge v-if="p.id === v.hostId" variant="subtle" label="Host" />
          <UButton
            v-else-if="isHost"
            color="neutral"
            variant="ghost"
            size="xs"
            icon="i-lucide-x"
            :aria-label="`Remove ${p.name}`"
            @click="act({ type: 'kick', target: p.id })"
          />
        </li>
      </ul>
      <template #footer>
        <UButton color="neutral" variant="ghost" icon="i-lucide-log-out" label="Leave room" @click="leave" />
      </template>
    </UCard>

    <UCard>
      <template #header>
        <h2 class="font-bold">Playlist</h2>
      </template>
      <div v-if="isHost" class="space-y-3">
        <form class="flex gap-2" @submit.prevent="loadPlaylist">
          <UInput v-model="link" class="flex-1" placeholder="https://open.spotify.com/playlist/…" />
          <UButton type="submit" label="Load" :loading="loading" />
        </form>
        <UButton color="neutral" variant="link" size="sm" label="Use demo songs (no audio)" @click="loadDemo" />
      </div>
      <p class="mt-2 text-sm" :class="v.playlist ? '' : 'text-muted'">
        <template v-if="v.playlist"><b>{{ v.playlist.name }}</b> · {{ v.playlist.count }} songs</template>
        <template v-else-if="isHost">Paste a playlist you own or collaborate on.</template>
        <template v-else>Waiting for the host to pick a playlist.</template>
      </p>
    </UCard>

    <UCard class="md:col-span-2">
      <template #header>
        <h2 class="font-bold">Rules</h2>
      </template>
      <div class="grid gap-4 sm:grid-cols-3">
        <UFormField label="Songs" :help="v.playlist ? `of ${v.playlist.count}` : ''">
          <UInputNumber :model-value="v.settings.count" :min="rules.COUNT_MIN" :max="rules.COUNT_MAX" :disabled="!isHost" @update:model-value="set('count', $event)" />
        </UFormField>
        <UFormField label="Clip length" :help="`seconds (${rules.CLIP_MIN_S}–${rules.CLIP_MAX_S})`">
          <UInputNumber :model-value="v.settings.clip" :min="rules.CLIP_MIN_S" :max="rules.CLIP_MAX_S" :disabled="!isHost" @update:model-value="set('clip', $event)" />
        </UFormField>
        <UFormField label="Clips start">
          <USelect :model-value="v.settings.startMode" :items="startModes" :disabled="!isHost" class="w-full" @update:model-value="set('startMode', $event)" />
        </UFormField>
        <UFormField v-if="v.settings.startMode === 'fixed'" label="Seconds in">
          <UInputNumber :model-value="v.settings.startSec" :min="rules.START_SEC_MIN" :max="rules.START_SEC_MAX" :disabled="!isHost" @update:model-value="set('startSec', $event)" />
        </UFormField>
      </div>
      <template #footer>
        <div class="flex items-center justify-end gap-3">
          <span v-if="!isHost" class="text-sm text-muted">The host starts the game.</span>
          <UButton v-else size="lg" icon="i-lucide-play" label="Start ranking" :disabled="!v.playlist" @click="act({ type: 'start' })" />
        </div>
      </template>
    </UCard>
  </div>
</template>

<script>
import { api } from '../api.js'
import { store, act, savePrefs, showError, demoPlaylist } from '../store.js'
import * as rules from '../rules.js'

const COPIED_MS = 2000

export default {
  data() {
    return {
      link: store.prefs.playlist,
      loading: false,
      rules,
      copied: false,
      startModes: [
        { label: 'Around the chorus', value: 'auto' },
        { label: 'Same point in every song', value: 'fixed' },
        { label: 'Random point', value: 'random' }
      ]
    }
  },
  computed: {
    v() { return store.view },
    isHost() { return store.view.you === store.view.hostId }
  },
  methods: {
    act,
    async copyCode() {
      try {
        await navigator.clipboard.writeText(this.v.code)
        this.copied = true
        setTimeout(() => { this.copied = false }, COPIED_MS)
      } catch {
        showError('Couldn\'t copy. Type the code out instead.')
      }
    },
    set(key, value) {
      if (value == null) return
      act({ type: 'settings', settings: { [key]: value } })
    },
    async loadPlaylist() {
      this.loading = true
      savePrefs({ playlist: this.link.trim() })
      try {
        const pl = await api.playlist(this.link)
        await act({ type: 'playlist', name: pl.name, tracks: pl.tracks })
      } catch (e) {
        showError(e)
      } finally {
        this.loading = false
      }
    },
    loadDemo() {
      act({ type: 'playlist', ...demoPlaylist })
    },
    async leave() {
      await act({ type: 'leave' })
    }
  }
}
</script>
