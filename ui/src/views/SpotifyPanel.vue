<template>
  <UModal v-model:open="open" title="Spotify" description="Each player logs in on their own device. Tokens never leave it.">
    <UButton
      :color="user ? 'primary' : 'neutral'"
      variant="subtle"
      icon="i-simple-icons-spotify"
      :label="user ? user.name : 'Log in'"
    />
    <template #body>
      <SpotifySetup />
    </template>
  </UModal>
</template>

<script>
import { store } from '../store.js'
import SpotifySetup from './SpotifySetup.vue'

export default {
  components: { SpotifySetup },
  data() {
    return { open: false }
  },
  computed: {
    user() { return store.spotify?.user }
  }
}
</script>
