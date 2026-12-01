<template>
  <UCard class="mx-auto mt-10 max-w-md">
    <template #header>
      <h1 class="text-xl font-bold">Rank songs blind, together</h1>
      <p class="mt-1 text-sm text-muted">
        Every song plays a clip. Lock it into a spot before the next one, no moving it later.
      </p>
    </template>

    <form class="space-y-4" @submit.prevent="create">
      <UFormField label="Your name">
        <UInput v-model="name" class="w-full" maxlength="24" placeholder="e.g. Sam" autofocus />
      </UFormField>
      <UButton type="submit" block size="lg" label="Create a room" :loading="busy" />
    </form>

    <template #footer>
      <p class="text-sm text-muted">
        Joining friends' rooms over the internet is coming next. For now, rooms run on this computer.
      </p>
    </template>
  </UCard>
</template>

<script>
import { api } from '../api.js'
import { store, savePrefs, setView, showError } from '../store.js'

export default {
  data() {
    return { name: store.prefs.name, busy: false }
  },
  methods: {
    async create() {
      this.busy = true
      savePrefs({ name: this.name.trim() })
      try {
        setView(await api.createRoom(this.name.trim()))
      } catch (e) {
        showError(e)
      } finally {
        this.busy = false
      }
    }
  }
}
</script>
