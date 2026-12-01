import { describe, it, expect } from 'vitest'
import { flushPromises } from '@vue/test-utils'
import { api } from '../src/api.js'
import GameView from '../src/views/GameView.vue'
import ClipStatus from '../src/views/ClipStatus.vue'
import { mountWithUi, playingView, showView, FRIEND } from './helpers.js'

async function game(over = {}) {
  showView(playingView(over))
  const w = mountWithUi(GameView)
  await flushPromises()
  return w
}

const friendBars = (w) => w.findAll('[aria-label="Spots Friend has taken"] span')

describe('GameView boards', () => {
  it.each([
    ['hidden', 3, 'Boards stay hidden until the results.'],
    ['halfway', 0, 'Boards stay hidden until halfway.'],
    ['halfway', 2, 'You can see which spots are taken, not by what.'],
    ['always', 0, 'You can see which spots are taken, not by what.']
  ])('mode %s at song %i says "%s"', async (boards, idx, hint) => {
    const view = playingView({ idx })
    view.settings.boards = boards
    const w = await game(view)
    expect(w.text()).toContain(hint)
  })

  it('shows taken-spot bars only when the host sends them', async () => {
    const hidden = await game()
    expect(friendBars(hidden)).toHaveLength(0)

    const view = playingView()
    view.players.find(p => p.id === FRIEND).slots = [true, false, false, false]
    const shown = await game(view)
    const bars = friendBars(shown)
    expect(bars).toHaveLength(4)
    expect(bars[0].classes()).toContain('bg-primary')
  })
})

describe('GameView picking', () => {
  it('tells the host about a pick right away', async () => {
    const w = await game()
    await w.findAll('ol button')[2].trigger('click')
    expect(api.act).toHaveBeenCalledWith({ type: 'select', slot: 2 })
  })

  it('shows the pick the host remembers after a reload', async () => {
    const w = await game({ selected: 1 })
    expect(w.findAll('ol li')[1].text()).toContain('Song 0')
    expect(w.text()).toContain('Lock in')
  })

  it('locks in the pick when our countdown runs out', async () => {
    const w = await game({ selected: 3, clipDone: true, thinkEndsAt: Date.now() })
    w.findComponent(ClipStatus).vm.$emit('time-up')
    await flushPromises()
    expect(api.act).toHaveBeenCalledWith({ type: 'place', slot: 3 })
  })

  it('does nothing at time-up without a pick (the host places it)', async () => {
    const w = await game({ clipDone: true, thinkEndsAt: Date.now() })
    w.findComponent(ClipStatus).vm.$emit('time-up')
    await flushPromises()
    expect(api.act).not.toHaveBeenCalledWith(expect.objectContaining({ type: 'place' }))
  })
})
