import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest'
import { flushPromises } from '@vue/test-utils'
import ClipStatus from '../src/views/ClipStatus.vue'
import { mountWithUi, playingView, showView, countRenders, passTime, ME } from './helpers.js'

const THINK_S = 15

function thinkingView(over = {}) {
  const now = Date.now()
  return playingView({ clipDone: true, thinkEndsAt: now + THINK_S * 1000, ...over })
}

function placed(view, id = ME) {
  view.players.find(p => p.id === id).placed = true
  return view
}

describe('ClipStatus', () => {
  beforeEach(() => vi.useFakeTimers())
  afterEach(() => vi.useRealTimers())

  it('re-renders about once a second during a clip, not on every clock check', async () => {
    showView(playingView({ play: { id: 1, uri: 'demo:0', startMs: 45000, startedAt: Date.now(), clipMs: 15000 } }))
    const w = mountWithUi(ClipStatus)
    await flushPromises()
    const renders = countRenders(w, ClipStatus)
    await passTime(3000)
    // 30 clock checks; the "Ns left" text changes 3 times.
    expect(renders.count).toBeGreaterThanOrEqual(2)
    expect(renders.count).toBeLessThanOrEqual(4)
  })

  it('re-renders about once a second during think time', async () => {
    showView(thinkingView())
    const w = mountWithUi(ClipStatus)
    await flushPromises()
    const renders = countRenders(w, ClipStatus)
    await passTime(5000)
    expect(renders.count).toBeLessThanOrEqual(6)
  })

  it('tells an undecided player they must lock in', async () => {
    showView(thinkingView())
    const w = mountWithUi(ClipStatus)
    await flushPromises()
    expect(w.text()).toContain("to lock in, then it's placed for you")
  })

  it('says where an undecided player\'s pick will go', async () => {
    showView(thinkingView({ selected: 2 }))
    const w = mountWithUi(ClipStatus)
    await flushPromises()
    expect(w.text()).toContain('to lock in, or it goes to #3')
  })

  it('does not tell a player who locked in to lock in', async () => {
    showView(placed(thinkingView()))
    const w = mountWithUi(ClipStatus)
    await flushPromises()
    expect(w.text()).not.toContain('to lock in')
    expect(w.text()).toContain('until Friend is placed automatically')
  })

  it('asks the game to lock in when our countdown hits zero', async () => {
    showView(thinkingView({ thinkEndsAt: Date.now() + 2000 }))
    const w = mountWithUi(ClipStatus)
    await flushPromises()
    await passTime(2500)
    expect(w.findComponent(ClipStatus).emitted('time-up')).toHaveLength(1)
  })

  it('does not fire time-up for a player who already locked in', async () => {
    showView(placed(thinkingView({ thinkEndsAt: Date.now() + 1000 })))
    const w = mountWithUi(ClipStatus)
    await flushPromises()
    await passTime(1500)
    expect(w.findComponent(ClipStatus).emitted('time-up')).toBeUndefined()
  })
})
