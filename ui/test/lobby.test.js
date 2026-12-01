import { describe, it, expect } from 'vitest'
import { flushPromises } from '@vue/test-utils'
import { nextTick } from 'vue'
import { api } from '../src/api.js'
import { store } from '../src/store.js'
import LobbyView from '../src/views/LobbyView.vue'
import { mountWithUi, playingView, showView, FRIEND } from './helpers.js'

function lobbyView(over = {}) {
  return playingView({ phase: 'lobby', idx: 0, songs: [], play: null, ...over })
}

const mode = (w, m) => w.find(`[data-mode="${m}"]`)

describe('Lobby board modes', () => {
  it('sends the mode the host clicks', async () => {
    showView(lobbyView())
    const w = mountWithUi(LobbyView)
    await flushPromises()
    await mode(w, 'hidden').trigger('click')
    expect(api.act).toHaveBeenCalledWith({ type: 'settings', settings: { boards: 'hidden' } })
  })

  it('follows the room as the mode switches on and off', async () => {
    showView(lobbyView())
    const w = mountWithUi(LobbyView)
    await flushPromises()
    for (const m of ['hidden', 'always', 'halfway', 'hidden']) {
      store.view = { ...store.view, settings: { ...store.view.settings, boards: m } }
      await nextTick()
      for (const other of ['hidden', 'halfway', 'always']) {
        expect(mode(w, other).attributes('aria-checked')).toBe(String(other === m))
      }
    }
  })

  it('lets guests see the mode but not change it', async () => {
    showView(lobbyView({ hostId: FRIEND }))
    const w = mountWithUi(LobbyView)
    await flushPromises()
    expect(mode(w, 'always').attributes('disabled')).toBeDefined()
    await mode(w, 'always').trigger('click')
    expect(api.act).not.toHaveBeenCalled()
  })
})

describe('Leaving the room', () => {
  it('keeps the fading-out screen intact when the room view goes away', async () => {
    const { setView } = await import('../src/store.js')
    showView(lobbyView())
    const w = mountWithUi(LobbyView)
    await flushPromises()
    setView(null)
    await flushPromises()
    // Still shows the room it's fading out of, instead of throwing on a null view.
    expect(w.text()).toContain('Room code')
  })
})
