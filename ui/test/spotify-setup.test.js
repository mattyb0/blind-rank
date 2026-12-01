import { describe, it, expect } from 'vitest'
import { flushPromises } from '@vue/test-utils'
import { api } from '../src/api.js'
import { store } from '../src/store.js'
import SpotifySetup from '../src/views/SpotifySetup.vue'
import { mountWithUi } from './helpers.js'

const ID = 'ec03472bda0149ffb502fe08bfc3b4b0'
const REDIRECT = 'http://127.0.0.1:43821/callback'
const status = over => ({ configured: false, clientId: null, ownClientId: false, redirectUri: REDIRECT, user: null, ...over })

async function mountWith(s) {
  store.spotify = s
  store.error = null
  const w = mountWithUi(SpotifySetup)
  await flushPromises()
  return w
}

describe('Spotify Client ID setup', () => {
  it('walks a player without a Client ID through making their own', async () => {
    const w = await mountWith(status())
    expect(w.text()).toContain('One-time setup')
    expect(w.find('[data-test="redirect"]').text()).toBe(REDIRECT)
    expect(w.text()).not.toContain('Log in with Spotify')
    await w.find('[data-test="dashboard"]').trigger('click')
    expect(api.openDashboard).toHaveBeenCalled()
  })

  it('saves the pasted Client ID, then offers the login', async () => {
    const w = await mountWith(status())
    api.status.mockResolvedValueOnce(status({ configured: true, clientId: ID, ownClientId: true }))
    await w.find('input[aria-label="Spotify Client ID"]').setValue(`  ${ID} `)
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(api.setClientId).toHaveBeenCalledWith(`  ${ID} `)
    expect(w.text()).toContain('Log in with Spotify')
    expect(w.find('[data-test="app-id"]').text()).toContain('Your Spotify app ec0347…')
  })

  it('keeps the form open and shows why when the Client ID is refused', async () => {
    const w = await mountWith(status())
    api.setClientId.mockRejectedValueOnce("That doesn't look like a Client ID.")
    api.status.mockResolvedValueOnce(status()) // still nothing saved
    await w.find('input[aria-label="Spotify Client ID"]').setValue('nope')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(store.error).toBe("That doesn't look like a Client ID.")
    expect(w.text()).toContain('One-time setup')
  })

  it('lets a player swap a built-in Spotify app for their own, and cancel', async () => {
    const w = await mountWith(status({ configured: true, clientId: ID, ownClientId: false }))
    expect(w.find('[data-test="app-id"]').text()).toContain('Built-in Spotify app')
    const change = w.findAll('button').find(b => b.text() === 'Use a different Spotify app')
    await change.trigger('click')
    expect(w.text()).toContain('One-time setup')
    await w.findAll('button').find(b => b.text() === 'Cancel').trigger('click')
    expect(w.text()).toContain('Log in with Spotify')
  })
})
