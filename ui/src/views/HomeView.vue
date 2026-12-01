<template>
  <div class="mx-auto mt-6 grid max-w-4xl items-start gap-4 md:grid-cols-2">
    <UCard>
      <template #header>
        <h2 class="flex items-center gap-2 font-bold">
          <UIcon name="i-simple-icons-spotify" class="size-5 text-primary" /> Spotify
        </h2>
        <p class="mt-1 text-sm text-muted">Log in to hear the songs on your own speakers. You can also just play along with the host's.</p>
      </template>
      <SpotifySetup />
    </UCard>

    <UCard>
      <template #header>
        <h1 class="text-xl font-bold">Rank songs blind, together</h1>
        <p class="mt-1 text-sm text-muted">
          Every song plays a clip. Lock it into a spot before the next one, no moving it later.
        </p>
      </template>

      <div class="space-y-5">
        <UFormField label="Your name">
          <UInput v-model="name" class="w-full" maxlength="24" placeholder="e.g. Sam" autofocus />
        </UFormField>

        <UButton block size="lg" icon="i-lucide-plus" label="Create a room" :loading="busy === 'create'" :disabled="!!busy" @click="create" />

        <USeparator label="or join a friend" />

        <form class="space-y-2" @submit.prevent="join">
          <UInput
            v-model="code"
            class="w-full font-mono uppercase tracking-widest"
            :maxlength="codeLength"
            placeholder="Room code"
            @update:model-value="code = $event.toUpperCase()"
          />
          <UButton
            type="submit"
            block
            color="neutral"
            variant="outline"
            icon="i-lucide-log-in"
            label="Join"
            :loading="busy === 'join'"
            :disabled="!!busy || code.trim().length !== codeLength"
          />
          <p v-if="busy === 'join'" class="text-sm text-muted">Connecting… this can take a few seconds the first time.</p>
        </form>
      </div>
    </UCard>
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
    return { name: store.prefs.name, code: '', busy: '', codeLength: ROOM_CODE_LEN }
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
      return this.run('create', () => api.createRoom(this.name.trim()))
    },
    join() {
      return this.run('join', () => api.joinRoom(this.code.trim(), this.name.trim()))
    }
  }
}
</script>
