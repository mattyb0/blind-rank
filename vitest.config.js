// UI tests: components mounted in happy-dom with the real Nuxt UI, through the app's own
// Vite config (so auto-imported components resolve the same way).
import { defineConfig, mergeConfig } from 'vitest/config'
import viteConfig from './vite.config.js'

export default mergeConfig(viteConfig, defineConfig({
  test: {
    environment: 'happy-dom',
    include: ['test/**/*.test.js'],
    setupFiles: ['test/setup.js']
  }
}))
