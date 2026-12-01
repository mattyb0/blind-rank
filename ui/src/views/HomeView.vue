<template>
  <UCard class="mx-auto mt-10 max-w-md">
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
        <UInput v-model="ticket" class="w-full" placeholder="Paste the room ticket" />
        <UButton
          type="submit"
          block
          color="neutral"
          variant="outline"
          icon="i-lucide-log-in"
          label="Join"
          :loading="busy === 'join'"
          :disabled="!!busy || !ticket.trim()"
        />
        <p v-if="busy === 'join'" class="text-sm text-muted">Connecting… this can take a few seconds the first time.</p>
      </form>
    </div>
  </UCard>
</template>

<script>
import { api } from '../api.js'
import { store, savePrefs, setView, showError } from '../store.js'

export default {
  data() {
    return { name: store.prefs.name, ticket: '', busy: '' }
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
      return this.run('join', () => api.joinRoom(this.ticket.trim(), this.name.trim()))
    }
  }
}
</script>
