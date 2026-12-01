// Every test gets a fresh store and a fake backend: no Tauri, no websockets.
import { vi, beforeEach, afterEach } from 'vitest'
import { enableAutoUnmount } from '@vue/test-utils'

// Unmount after each test, so no component's timers outlive its test.
enableAutoUnmount(afterEach)

vi.mock('../src/api.js', () => ({
  isDesktop: true,
  api: {
    act: vi.fn(async () => null),
    view: vi.fn(async () => null),
    status: vi.fn(async () => ({ configured: true, user: null })),
    setClientId: vi.fn(async () => {}),
    openDashboard: vi.fn(async () => {}),
    login: vi.fn(async () => ({ name: 'Me' })),
    logout: vi.fn(async () => {}),
    devices: vi.fn(async () => []),
    play: vi.fn(async () => {}),
    pause: vi.fn(async () => {}),
    volume: vi.fn(async () => {}),
    artistImages: vi.fn(async () => ({})),
    onRoom: vi.fn(),
    onError: vi.fn()
  }
}))

beforeEach(async () => {
  const { api } = await import('../src/api.js')
  Object.values(api).forEach(fn => fn.mockClear?.())
})
