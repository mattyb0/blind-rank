<template>
  <div class="space-y-5 pb-28">
    <!-- Room code -->
    <section class="flex animate-rise flex-wrap items-center justify-between gap-4">
      <div>
        <p class="text-sm font-semibold uppercase tracking-wider text-muted">Room code</p>
        <div class="mt-1 flex gap-1.5">
          <span
            v-for="(ch, i) in v.code"
            :key="i"
            class="flex size-12 animate-pop items-center justify-center rounded-xl border border-default bg-default/85 font-mono text-3xl font-black shadow-sm sm:size-14"
            :style="{ animationDelay: i * 50 + 'ms' }"
          >{{ ch }}</span>
        </div>
      </div>
      <p class="max-w-xs text-sm text-muted">
        Friends type this under <b>Got a code?</b> Works over the internet, no setup.
      </p>
    </section>

    <div class="grid gap-5 lg:grid-cols-[1fr_1.4fr]">
      <!-- Players -->
      <section class="animate-rise rounded-2xl border border-default bg-default/85 p-5 [animation-delay:80ms]">
        <div class="mb-4 flex items-baseline justify-between">
          <h2 class="text-lg font-bold">Players</h2>
          <span class="text-sm text-muted">{{ v.players.length }} / {{ maxPlayers }}</span>
        </div>
        <TransitionGroup
          tag="ul"
          class="relative grid grid-cols-2 gap-2 sm:grid-cols-3 lg:grid-cols-2"
          enter-active-class="transition duration-300 ease-out"
          enter-from-class="opacity-0 scale-90"
          leave-active-class="absolute transition duration-200 ease-in"
          leave-to-class="opacity-0 scale-90"
          move-class="transition-transform duration-300"
        >
          <li
            v-for="p in v.players"
            :key="p.id"
            class="group relative flex items-center gap-2.5 rounded-xl bg-elevated/60 p-2.5"
          >
            <UChip :color="p.online ? 'success' : 'neutral'" inset position="bottom-right">
              <UAvatar :alt="p.name" size="md" />
            </UChip>
            <div class="min-w-0 flex-1">
              <p class="truncate font-semibold" :class="p.online ? '' : 'text-dimmed'">{{ p.name }}</p>
              <p class="text-xs text-muted">{{ p.id === v.hostId ? 'Host' : p.id === v.you ? 'You' : p.online ? 'Ready' : 'Offline' }}</p>
            </div>
            <UButton
              v-if="host && p.id !== v.you"
              class="opacity-0 transition-opacity group-hover:opacity-100"
              color="neutral"
              variant="ghost"
              size="xs"
              icon="i-lucide-x"
              :aria-label="`Remove ${p.name}`"
              @click="act({ type: 'kick', target: p.id })"
            />
          </li>
        </TransitionGroup>
      </section>

      <!-- Music -->
      <section class="animate-rise rounded-2xl border border-default bg-default/85 p-5 [animation-delay:160ms]">
        <h2 class="mb-3 text-lg font-bold">Music</h2>

        <div v-if="v.playlist" class="mb-4 flex items-center gap-3 rounded-xl bg-elevated/60 p-3">
          <div class="flex -space-x-4">
            <img
              v-for="(url, i) in v.playlist.covers.slice(0, coverStack)"
              :key="url"
              :src="url"
              alt=""
              class="size-11 rounded-lg object-cover shadow-md ring-2 ring-default"
              :style="{ zIndex: coverStack - i }"
            />
            <div v-if="!v.playlist.covers.length" class="flex size-11 items-center justify-center rounded-lg bg-accented">
              <UIcon name="i-lucide-music" class="size-5 text-muted" />
            </div>
          </div>
          <div class="min-w-0">
            <p class="truncate font-bold">{{ v.playlist.name }}</p>
            <p class="text-sm text-muted">{{ v.playlist.count }} songs</p>
          </div>
        </div>

        <template v-if="host">
          <UTabs v-model="tab" :items="tabs" variant="link" class="w-full">
            <template #genre>
              <div class="grid grid-cols-3 gap-2 pt-3">
                <button
                  v-for="g in genres"
                  :key="g.key"
                  type="button"
                  class="relative overflow-hidden rounded-xl bg-gradient-to-br p-3 text-left text-white shadow-md transition-transform hover:-translate-y-0.5 disabled:opacity-60"
                  :class="[g.gradient, isCurrent(g) ? 'ring-2 ring-offset-2 ring-offset-default ring-primary' : '']"
                  :disabled="!!loading"
                  @click="loadGenre(g)"
                >
                  <span class="text-2xl">{{ g.emoji }}</span>
                  <p class="mt-1 font-bold leading-tight">{{ g.name }}</p>
                  <UIcon v-if="loading === g.key" name="i-lucide-loader-circle" class="absolute right-2 top-2 size-4 animate-spin" />
                </button>
              </div>
              <p class="mt-2 text-xs text-muted">A fresh random mix each time. Needs a Spotify login.</p>
            </template>
            <template #playlist>
              <form class="flex gap-2 pt-3" @submit.prevent="loadPlaylist">
                <UInput v-model="link" class="flex-1" icon="i-lucide-link" placeholder="https://open.spotify.com/playlist/…" />
                <UButton type="submit" label="Load" :loading="loading === 'playlist'" />
              </form>
              <p class="mt-2 text-xs text-muted">A playlist you own or collaborate on.</p>
            </template>
            <template #demo>
              <div class="pt-3">
                <UButton color="neutral" variant="outline" icon="i-lucide-flask-conical" label="Use demo songs" @click="loadDemo" />
                <p class="mt-2 text-xs text-muted">Made-up songs, no audio. For trying the game.</p>
              </div>
            </template>
          </UTabs>
        </template>
        <p v-else-if="!v.playlist" class="text-sm text-muted">Waiting for the host to pick the music…</p>
      </section>
    </div>

    <!-- Rules -->
    <section class="animate-rise rounded-2xl border border-default bg-default/85 p-5 [animation-delay:240ms]">
      <div class="mb-4 flex items-baseline justify-between">
        <h2 class="text-lg font-bold">Rules</h2>
        <span class="text-sm text-muted">{{ host ? 'Everyone sees these live.' : 'The host sets these.' }}</span>
      </div>
      <div class="grid gap-6 sm:grid-cols-2 lg:grid-cols-4">
        <div v-for="r in sliders" :key="r.key">
          <div class="mb-2 flex items-baseline justify-between">
            <span class="text-sm font-medium">{{ r.label }}</span>
            <span class="font-mono text-lg font-bold tabular-nums">{{ local[r.key] }}<span class="text-sm text-muted">{{ r.unit }}</span></span>
          </div>
          <USlider
            v-model="local[r.key]"
            :min="r.min"
            :max="r.max"
            :disabled="!host"
            @change="push(r.key)"
          />
          <p class="mt-1.5 text-xs text-muted">{{ r.help }}</p>
        </div>
        <div>
          <p class="mb-2 text-sm font-medium">Clips start</p>
          <USelect
            :model-value="v.settings.startMode"
            :items="startModes"
            :disabled="!host"
            class="w-full"
            @update:model-value="set('startMode', $event)"
          />
          <UInputNumber
            v-if="v.settings.startMode === 'fixed'"
            class="mt-2"
            :model-value="v.settings.startSec"
            :min="rules.START_SEC_MIN"
            :max="rules.START_SEC_MAX"
            :disabled="!host"
            @update:model-value="set('startSec', $event)"
          />
        </div>
      </div>

      <div class="mt-6 border-t border-default/60 pt-5">
        <p class="mb-2 text-sm font-medium">What you see of other boards</p>
        <div class="grid gap-2 sm:grid-cols-3" role="radiogroup" aria-label="What you see of other boards">
          <button
            v-for="m in boardModes"
            :key="m.value"
            type="button"
            role="radio"
            :aria-checked="v.settings.boards === m.value"
            :disabled="!host"
            :data-mode="m.value"
            class="flex items-start gap-3 rounded-xl border p-3 text-left transition-colors disabled:cursor-default"
            :class="v.settings.boards === m.value ? 'border-primary bg-primary/10' : 'border-default hover:border-accented enabled:hover:bg-elevated/60'"
            @click="set('boards', m.value)"
          >
            <UIcon :name="m.icon" class="mt-0.5 size-5 shrink-0" :class="v.settings.boards === m.value ? 'text-primary' : 'text-muted'" />
            <span>
              <span class="block text-sm font-semibold">{{ m.label }}</span>
              <span class="block text-xs text-muted">{{ m.help }}</span>
            </span>
          </button>
        </div>
      </div>
    </section>

    <!-- Action bar -->
    <div class="fixed inset-x-0 bottom-0 z-10 border-t border-default/50 bg-default/85">
      <div class="mx-auto flex max-w-6xl items-center gap-3 px-4 py-3">
        <UButton color="neutral" variant="ghost" icon="i-lucide-log-out" label="Leave" @click="act({ type: 'leave' })" />
        <div class="flex-1" />
        <span v-if="!host" class="text-sm text-muted">Waiting for the host to start…</span>
        <span v-else-if="!v.playlist" class="hidden text-sm text-muted sm:inline">Pick some music first</span>
        <UButton
          v-if="host"
          size="xl"
          icon="i-lucide-play"
          label="Start ranking"
          class="bg-gradient-to-r from-primary to-secondary shadow-lg shadow-primary/30"
          :disabled="!v.playlist"
          @click="act({ type: 'start' })"
        />
      </div>
    </div>
  </div>
</template>

<script>
import { api } from '../api.js'
import { store, roomView, act, isHost, loadMusic, savePrefs, showError, demoPlaylist, GENRES, genreMixName } from '../store.js'
import * as rules from '../rules.js'

const MAX_PLAYERS = 8 // engine rules::MAX_PLAYERS
const COVER_STACK = 5

export default {
  data() {
    const s = roomView().settings
    return {
      rules,
      maxPlayers: MAX_PLAYERS,
      coverStack: COVER_STACK,
      link: store.prefs.playlist,
      loading: '',
      tab: 'genre',
      genres: GENRES,
      local: { count: s.count, clip: s.clip, think: s.think },
      tabs: [
        { label: 'Genre mix', value: 'genre', slot: 'genre', icon: 'i-lucide-shuffle' },
        { label: 'Playlist', value: 'playlist', slot: 'playlist', icon: 'i-lucide-list-music' },
        { label: 'Demo', value: 'demo', slot: 'demo', icon: 'i-lucide-flask-conical' }
      ],
      boardModes: [
        { value: 'hidden', label: 'Hidden', icon: 'i-lucide-eye-off', help: 'Nothing until the results.' },
        { value: 'halfway', label: 'From halfway', icon: 'i-lucide-eye-closed', help: 'Taken spots show after half the songs.' },
        { value: 'always', label: 'Always', icon: 'i-lucide-eye', help: 'Taken spots show from the first song.' }
      ],
      startModes: [
        { label: 'Around the chorus', value: 'auto' },
        { label: 'Same point in every song', value: 'fixed' },
        { label: 'Random point', value: 'random' }
      ]
    }
  },
  computed: {
    v() { return roomView() },
    host() { return isHost() },
    sliders() {
      const maxCount = Math.min(rules.COUNT_MAX, this.v.playlist?.count || rules.COUNT_MAX)
      return [
        { key: 'count', label: 'Songs', unit: '', min: rules.COUNT_MIN, max: maxCount, help: 'How many songs to rank.' },
        { key: 'clip', label: 'Listening time', unit: 's', min: rules.CLIP_MIN_S, max: rules.CLIP_MAX_S, help: 'How long each clip plays.' },
        { key: 'think', label: 'Think time', unit: 's', min: rules.THINK_MIN_S, max: rules.THINK_MAX_S, help: 'After the clip. Then undecided players get placed automatically.' }
      ]
    }
  },
  watch: {
    // Guests (and the host, after a refresh) follow the room's settings.
    'v.settings': {
      deep: true,
      handler(s) {
        this.local = { count: s.count, clip: s.clip, think: s.think }
      }
    }
  },
  methods: {
    act,
    isCurrent(g) {
      return this.v.playlist?.name === genreMixName(g)
    },
    set(key, value) {
      if (value == null) return
      act({ type: 'settings', settings: { [key]: value } })
    },
    push(key) {
      this.set(key, this.local[key])
    },
    async load(kind, fetcher) {
      this.loading = kind
      try {
        await loadMusic(fetcher)
      } catch (e) {
        showError(e)
      } finally {
        this.loading = ''
      }
    },
    loadPlaylist() {
      savePrefs({ playlist: this.link.trim() })
      return this.load('playlist', () => api.playlist(this.link))
    },
    loadGenre(g) {
      return this.load(g.key, () => api.genre(g.key))
    },
    loadDemo() {
      return this.load('demo', async () => demoPlaylist)
    }
  }
}
</script>
