<template>
  <div class="mx-auto max-w-3xl space-y-8 pt-6 sm:pt-12">
    <section class="animate-rise text-center">
      <h1 class="bg-gradient-to-r from-primary via-secondary to-primary bg-clip-text text-5xl font-black tracking-tight text-transparent sm:text-7xl">
        Blind Rank
      </h1>
      <p class="mx-auto mt-3 max-w-md text-lg text-muted">
        Hear a clip. Lock it into your ranking. No take-backs. Then see how your friends ranked it.
      </p>
    </section>

    <section class="animate-rise [animation-delay:80ms]">
      <UInput
        v-model="name"
        size="xl"
        icon="i-lucide-user-round"
        maxlength="24"
        :placeholder="spotifyName || 'Your name'"
        class="mx-auto block w-full max-w-sm"
        :ui="{ base: 'text-center' }"
      />
    </section>

    <section class="grid animate-rise gap-4 [animation-delay:160ms] sm:grid-cols-2">
      <button
        type="button"
        class="group relative overflow-hidden rounded-2xl bg-gradient-to-br from-primary to-secondary p-6 text-left text-inverted shadow-xl shadow-primary/25 transition-transform hover:-translate-y-0.5 disabled:opacity-60"
        :disabled="!!busy"
        @click="create"
      >
        <UIcon name="i-lucide-sparkles" class="absolute -right-4 -top-4 size-28 opacity-20 transition-transform group-hover:rotate-12" />
        <p class="text-sm font-semibold uppercase tracking-wider opacity-80">Host</p>
        <p class="mt-1 text-2xl font-black">Create a room</p>
        <p class="mt-2 text-sm opacity-80">Pick the music, set the rules, share the code.</p>
        <UIcon v-if="busy === 'create'" name="i-lucide-loader-circle" class="mt-3 size-5 animate-spin" />
      </button>

      <div class="rounded-2xl border border-default bg-default/85 p-6">
        <p class="text-sm font-semibold uppercase tracking-wider text-muted">Join</p>
        <p class="mt-1 text-2xl font-black">Got a code?</p>
        <UPinInput
          v-model="code"
          :length="codeLength"
          size="lg"
          placeholder="·"
          class="mt-4"
          :ui="{ base: 'uppercase font-mono font-bold' }"
          :disabled="!!busy"
          @complete="join"
        />
        <p class="mt-2 h-5 text-sm text-muted">
          <span v-if="busy === 'join'" class="inline-flex items-center gap-1.5">
            <UIcon name="i-lucide-loader-circle" class="size-4 animate-spin" /> Finding the room…
          </span>
        </p>
      </div>
    </section>

    <section class="animate-rise rounded-2xl border border-default bg-default/85 p-5 [animation-delay:240ms]">
      <div class="mb-3 flex items-center gap-2">
        <UIcon name="i-simple-icons-spotify" class="size-5 text-[#1DB954] dark:text-[#1ED760]" />
        <h2 class="font-bold">Spotify</h2>
      </div>
      <SpotifySetup />
    </section>
  </div>
</template>

<script>
import { api } from '../api.js'
import { store, savePrefs, setView, showError } from '../store.js'
import { ROOM_CODE_LEN } from '../rules.js'
import SpotifySetup from './SpotifySetup.vue'

export default {
  components: { SpotifySetup },
  data() {
    return { name: store.prefs.name, code: [], busy: '', codeLength: ROOM_CODE_LEN }
  },
  computed: {
    spotifyName() { return store.spotify?.user?.name || '' },
    /** What we join as: the typed name, else the Spotify name (the room picks one if both are empty). */
    playerName() { return this.name.trim() || this.spotifyName }
  },
  methods: {
    async run(kind, fn) {
      this.busy = kind
      savePrefs({ name: this.name.trim() })
      try {
        setView(await fn())
      } catch (e) {
        showError(e)
      } finally {
        this.busy = ''
      }
    },
    create() {
      return this.run('create', () => api.createRoom(this.playerName))
    },
    join() {
      const code = this.code.join('')
      if (code.length !== this.codeLength) return
      return this.run('join', () => api.joinRoom(code, this.playerName))
    }
  }
}
</script>
