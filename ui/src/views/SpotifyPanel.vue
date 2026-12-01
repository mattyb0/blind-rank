<template>
  <UModal v-model:open="open" title="Spotify" description="Each player logs in on their own device. Tokens never leave it.">
    <UButton
      :color="user ? 'primary' : 'neutral'"
      variant="subtle"
      icon="i-lucide-music"
      :label="user ? user.name : 'Spotify: not connected'"
    />

    <template #body>
      <div class="space-y-5">
        <UFormField label="Client ID" help="From developer.spotify.com/dashboard. Leave as is if it's already set.">
          <div class="flex gap-2">
            <UInput v-model="clientId" class="flex-1" placeholder="32-character Client ID" />
            <UButton color="neutral" variant="outline" label="Save" :loading="busy === 'save'" @click="saveClientId" />
          </div>
        </UFormField>

        <p v-if="status" class="text-sm text-muted">
          In your Spotify app, add this Redirect URI exactly:
          <code class="rounded bg-elevated px-1">{{ status.redirectUri }}</code>
        </p>

        <div class="flex items-center gap-2">
          <UButton
            v-if="!user"
            icon="i-lucide-log-in"
            label="Log into Spotify"
            :disabled="!status?.clientId"
            :loading="busy === 'login'"
            @click="login"
          />
          <template v-else>
            <span class="text-sm">Logged in as <b>{{ user.name }}</b></span>
            <UButton color="neutral" variant="ghost" label="Log out" @click="logout" />
          </template>
        </div>
        <p v-if="busy === 'login'" class="text-sm text-muted">Finish logging in in your browser, then come back.</p>

        <UFormField v-if="user" label="Play on" help="Open Spotify on this computer or your phone so it shows up here. Needs Premium.">
          <div class="flex gap-2">
            <USelect
              class="flex-1"
              :model-value="s.prefs.deviceId"
              :items="deviceItems"
              placeholder="No Spotify devices found"
              @update:model-value="pickDevice"
            />
            <UButton color="neutral" variant="outline" icon="i-lucide-refresh-cw" aria-label="Refresh devices" @click="refreshDevices" />
          </div>
        </UFormField>
      </div>
    </template>
  </UModal>
</template>

<script>
import { api } from '../api.js'
import { store, savePrefs, showError, refreshSpotify, refreshDevices } from '../store.js'

export default {
  data() {
    return { open: false, clientId: '', busy: '' }
  },
  computed: {
    s() { return store },
    status() { return store.spotify },
    user() { return store.spotify?.user },
    deviceItems() {
      return store.devices.map(d => ({ label: `${d.name} (${d.kind})`, value: d.id }))
    }
  },
  watch: {
    open(isOpen) {
      if (isOpen) {
        this.clientId = this.status?.clientId || ''
        if (this.user) refreshDevices()
      }
    }
  },
  methods: {
    refreshDevices,
    pickDevice(id) {
      savePrefs({ deviceId: id })
    },
    async run(name, fn) {
      this.busy = name
      try { await fn() } catch (e) { showError(e) } finally { this.busy = '' }
      await refreshSpotify()
    },
    saveClientId() {
      return this.run('save', () => api.setClientId(this.clientId))
    },
    login() {
      return this.run('login', () => api.login())
    },
    logout() {
      return this.run('logout', () => api.logout())
    }
  }
}
</script>
