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

    <!-- One-time setup: every player uses their own free Spotify developer app (Spotify only lets
         5 accounts use someone else's), so the steps are right here. -->
    <template v-else-if="status && (!status.configured || editing)">
      <p class="text-sm">
        <b>One-time setup:</b> Spotify only lets an app work for people its owner adds by hand, so make
        your own free Spotify app (about 2 minutes) and paste its Client ID here.
      </p>
      <ol class="list-decimal space-y-1.5 pl-5 text-sm text-muted">
        <li>
          Open the
          <UButton variant="link" size="xs" class="p-0" label="Spotify developer dashboard" data-test="dashboard" @click="openDashboard" />,
          log in, and choose <b>Create app</b>. Any name and description will do.
        </li>
        <li>
          Under <b>Redirect URIs</b>, add exactly
          <code class="rounded bg-elevated px-1 text-default select-all" data-test="redirect">{{ status.redirectUri }}</code>
        </li>
        <li>Tick <b>Web API</b>, accept the terms, and save.</li>
        <li>Copy the <b>Client ID</b> shown on your app's page (not the client secret) and paste it below.</li>
        <li>Friends who want to log in with your app instead: add their Spotify email under <b>User Management</b> (up to 5).</li>
      </ol>
      <form class="flex gap-2" @submit.prevent="saveClientId">
        <UInput v-model="clientId" class="flex-1 font-mono" placeholder="32-character Client ID" aria-label="Spotify Client ID" />
        <UButton type="submit" label="Save" :loading="busy === 'save'" :disabled="!clientId.trim()" />
      </form>
      <div class="flex items-center justify-between gap-2">
        <p class="text-xs text-muted">
          No Spotify? Skip this. You can still join, rank, and hear the host's speaker.
        </p>
        <UButton v-if="editing" color="neutral" variant="link" size="xs" label="Cancel" @click="editing = false" />
      </div>
    </template>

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

    <!-- Which Spotify app this copy uses, and a way to switch (a 403 at login means this account isn't on its list) -->
    <p v-if="status?.clientId && !editing" class="text-center text-xs text-dimmed" data-test="app-id">
      {{ status.ownClientId ? 'Your' : 'Built-in' }} Spotify app <code>{{ status.clientId.slice(0, 6) }}…</code>
      <UButton color="neutral" variant="link" size="xs" label="Use a different Spotify app" @click="startEditing" />
    </p>
  </div>
</template>

<script>
import { api } from '../api.js'
import { store, savePrefs, showError, refreshSpotify, refreshDevices } from '../store.js'

export default {
  data() {
    return { busy: '', editing: false, clientId: '' }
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
      let ok = false
      try { await fn(); ok = true } catch (e) { showError(e) } finally { this.busy = '' }
      await refreshSpotify()
      return ok
    },
    startEditing() {
      this.clientId = store.spotify?.ownClientId ? store.spotify.clientId : ''
      this.editing = true
    },
    openDashboard() {
      api.openDashboard().catch(showError)
    },
    async saveClientId() {
      if (await this.run('save', () => api.setClientId(this.clientId))) {
        this.editing = false
        this.clientId = ''
      }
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
