<template>
  <div class="space-y-4">
    <!-- Browser version: no Spotify yet -->
    <UAlert
      v-if="status && status.browser"
      color="info"
      variant="subtle"
      icon="i-lucide-info"
      title="Spotify works in the desktop app"
      description="The browser version doesn't connect to Spotify yet. You can still join rooms, rank, and hear the host's speaker, or host with the demo playlist."
    />

    <!-- Built without a Client ID -->
    <UAlert
      v-else-if="status && !status.configured"
      color="error"
      variant="subtle"
      icon="i-lucide-circle-alert"
      title="Spotify isn't set up in this build"
      description="Whoever built this app: copy .env.example to .env, set SPOTIFY_CLIENT_ID, and rebuild. See docs/spotify.md. You can still play along without Spotify."
    />

    <!-- Logged in -->
    <template v-else-if="user">
      <div class="flex items-center gap-2">
        <UIcon name="i-lucide-circle-check" class="size-5 text-success" />
        <span class="flex-1">Logged in as <b>{{ user.name }}</b></span>
        <UButton color="neutral" variant="ghost" size="sm" label="Log out" @click="logout" />
      </div>
      <UFormField label="Play music on" help="Open Spotify on this computer or your phone so it shows up here. Needs Premium.">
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
    </template>

    <!-- Ready to log in -->
    <template v-else-if="status">
      <UButton
        block
        size="lg"
        icon="i-simple-icons-spotify"
        label="Log in with Spotify"
        :loading="busy === 'login'"
        @click="login"
      />
      <p v-if="busy === 'login'" class="text-center text-sm text-muted">
        Your browser opened Spotify's login page. Log in there, then come back here.
      </p>
      <p v-else class="text-center text-xs text-muted">
        No Spotify? Skip this. You can still join, rank, and hear the host's speaker.
      </p>
    </template>
  </div>
</template>

<script>
import { api } from '../api.js'
import { store, savePrefs, showError, refreshSpotify, refreshDevices } from '../store.js'

export default {
  data() {
    return { busy: '' }
  },
  computed: {
    s() { return store },
    status() { return store.spotify },
    user() { return store.spotify?.user },
    deviceItems() {
      return store.devices.map(d => ({ label: `${d.name} (${d.kind})`, value: d.id }))
    }
  },
  mounted() {
    if (this.user) refreshDevices()
  },
  methods: {
    refreshDevices,
    pickDevice(id) {
      savePrefs({ deviceId: id })
      store.deviceVolume = store.devices.find(d => d.id === id)?.volume ?? null
    },
    async run(name, fn) {
      this.busy = name
      try { await fn() } catch (e) { showError(e) } finally { this.busy = '' }
      await refreshSpotify()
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
