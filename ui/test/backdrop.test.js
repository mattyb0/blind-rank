import { describe, it, expect } from 'vitest'
import { flushPromises } from '@vue/test-utils'
import { nextTick } from 'vue'
import { store } from '../src/store.js'
import Backdrop from '../src/views/Backdrop.vue'
import { mountWithUi, playingView, showView, countRenders } from './helpers.js'

function withArt(view) {
  view.songs = view.songs.map((s, i) => ({ ...s, thumb: `https://img/${i}.jpg` }))
  return view
}

describe('Backdrop', () => {
  it('keeps the same picture while room updates arrive for the same song', async () => {
    showView(withArt(playingView()))
    const w = mountWithUi(Backdrop)
    await flushPromises()
    const img = w.find('img').element
    const renders = countRenders(w, Backdrop)
    for (let i = 0; i < 5; i++) {
      store.view = { ...store.view, now: store.view.now + 1000, players: store.view.players.map(p => ({ ...p, placed: i % 2 === 0 })) }
      await nextTick()
    }
    expect(w.find('img').element).toBe(img)
    expect(renders.count).toBe(0)
  })

  it('changes the picture when the song changes', async () => {
    showView(withArt(playingView()))
    const w = mountWithUi(Backdrop)
    await flushPromises()
    store.view = { ...store.view, idx: 1 }
    await flushPromises()
    expect(w.findAll('img').map(i => i.attributes('src'))).toContain('https://img/1.jpg')
  })
})
