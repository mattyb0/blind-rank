import { fileURLToPath } from 'node:url'
import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import ui from '@nuxt/ui/vite'

const projectRoot = fileURLToPath(new URL('.', import.meta.url))
// Must match build.devUrl in src-tauri/tauri.conf.json.
const DEV_PORT = 5174

export default defineConfig({
  root: 'ui',
  clearScreen: false,
  plugins: [
    vue(),
    ui({
      router: false,
      root: projectRoot,
      ui: { colors: { primary: 'pink', secondary: 'violet', neutral: 'zinc' } }
    })
  ],
  server: { port: DEV_PORT, strictPort: true },
  build: { outDir: '../dist', emptyOutDir: true }
})
