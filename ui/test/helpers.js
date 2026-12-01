// Building blocks for UI tests: a room view like the engine sends, and mounting with Nuxt UI.
import { h } from 'vue'
import { mount } from '@vue/test-utils'
import ui from '@nuxt/ui/vue-plugin'
import UApp from '@nuxt/ui/components/App.vue'
import directives from '../src/directives.js'
import { store } from '../src/store.js'

export const ME = 'me'
export const FRIEND = 'friend'

/** A view mid-game, as `Room::view` would send it to ME. Override any field. */
export function playingView(over = {}) {
  const n = over.n ?? 4
  return {
    now: Date.now(),
    code: 'ABCDEF',
    you: ME,
    hostId: ME,
    phase: 'playing',
    settings: { count: n, clip: 15, startMode: 'auto', startSec: 45, think: 15, boards: 'halfway' },
    playlist: { name: 'Demo', count: 6, covers: [], artists: [] },
    n,
    idx: 0,
    half: Math.floor(n / 2),
    songs: Array.from({ length: n }, (_, i) => ({ uri: `demo:${i}`, name: `Song ${i}`, artists: 'Band', art: '', thumb: '', dur: 200000 })),
    play: { id: 1, uri: 'demo:0', startMs: 45000, startedAt: Date.now(), clipMs: 15000 },
    clipDone: false,
    thinkEndsAt: null,
    autoPlaced: false,
    selected: null,
    advancing: false,
    players: [
      { id: ME, name: 'Me', online: true, placed: false, slots: Array(n).fill(null) },
      { id: FRIEND, name: 'Friend', online: true, placed: false, slots: null }
    ],
    results: null,
    ...over
  }
}

/** Put a view in the store, the way a room update does. */
export function showView(view) {
  store.view = view
  store.lastView = view
  store.clockOffset = 0
}

/** Mount inside <UApp>, like the real app, so tooltips, toasts and popovers work.
 *  Returns the app wrapper; `.findComponent(component)` reaches the component itself. */
export function mountWithUi(component, props = {}) {
  const Root = { render: () => h(UApp, null, { default: () => h(component, props) }) }
  return mount(Root, { attachTo: document.body, global: { plugins: [ui, directives] } })
}

/** Count how often a mounted component renders from now on. */
export function countRenders(wrapper, component) {
  const inst = wrapper.findComponent(component).vm.$
  const render = inst.render
  const counter = { count: 0 }
  inst.render = function (...args) {
    counter.count++
    return render.apply(this, args)
  }
  return counter
}

/** Let fake time pass in steps, letting Vue flush between them. */
export async function passTime(ms, step = 100) {
  const { vi } = await import('vitest')
  const { nextTick } = await import('vue')
  for (let t = 0; t < ms; t += step) {
    vi.advanceTimersByTime(step)
    await nextTick()
  }
}
