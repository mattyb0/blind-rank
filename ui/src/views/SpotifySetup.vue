<template>
  <div class="space-y-4">
    <!-- Logged in -->
    <template v-if="user">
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
    <template v-else-if="status?.clientId && !editing">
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
      <p class="text-center text-xs text-dimmed">
        Spotify app <code>{{ status.clientId.slice(0, 6) }}…</code>
        <UButton color="neutral" variant="link" size="xs" label="change" @click="editing = true" />
      </p>
    </template>

    <!-- One-time setup -->
    <template v-else>
      <p class="text-sm">
        One-time setup for whoever shares the app: create a free Spotify developer app.
        Builds made with <code>SPOTIFY_CLIENT_ID</code> set skip this, and friends just log in.
      </p>
      <p class="text-xs text-muted">
        No Spotify? Skip this. You can still join and rank, and hear the host's speaker.
      </p>
      <ol class="list-decimal space-y-1.5 pl-5 text-sm text-muted">
        <li>
          Open the
          <UButton variant="link" size="xs" class="p-0" label="Spotify developer dashboard" @click="openDashboard" />
          and create an app (or open the one you already have).
        </li>
        <li>
          Add this Redirect URI exactly:
          <code class="rounded bg-elevated px-1 text-default">{{ status?.redirectUri }}</code>
        </li>
        <li>Tick <b>Web API</b> and save.</li>
        <li>Under <b>User Management</b>, add the Spotify email of everyone who'll log in (up to 5).</li>
        <li>Copy the <b>Client ID</b> and paste it here.</li>
      </ol>
      <form class="flex gap-2" @submit.prevent="saveClientId">
        <UInput v-model="clientId" class="flex-1 font-mono" placeholder="32-character Client ID" />
        <UButton type="submit" label="Save" :loading="busy === 'save'" :disabled="!clientId.trim()" />
      </form>
      <UButton v-if="editing" color="neutral" variant="link" size="xs" label="Cancel" @click="editing = false" />
    </template>
  </div>
</template>

<script>
import { openUrl } from '@tauri-apps/plugin-opener'
import { api } from '../api.js'
import { store, savePrefs, showError, refreshSpotify, refreshDevices } from '../store.js'

const DASHBOARD_URL = 'https://developer.spotify.com/dashboard'

export default {
  data() {
    return { clientId: store.spotify?.clientId || '', busy: '', editing: false }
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
    },
    openDashboard() {
      openUrl(DASHBOARD_URL).catch(showError)
    },
    async run(name, fn) {
      this.busy = name
      try {
        await fn()
        this.editing = false
      } catch (e) {
        showError(e)
      } finally {
        this.busy = ''
      }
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
