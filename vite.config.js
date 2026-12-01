import { fileURLToPath } from 'node:url'
import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import ui from '@nuxt/ui/vite'

const projectRoot = fileURLToPath(new URL('.', import.meta.url))
// Must match build.devUrl in src-tauri/tauri.conf.json.
const DEV_PORT = 5174
// Must match DEFAULT_ADDR in crates/server/src/config.rs. In a browser, `npm run dev`
// sends room websockets to a local `npm run server`.
const SERVER_DEV_URL = 'ws://localhost:8787'
const WS_PATH = '/ws'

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
  server: { port: DEV_PORT, strictPort: true, proxy: { [WS_PATH]: { target: SERVER_DEV_URL, ws: true } } },
  build: { outDir: '../dist', emptyOutDir: true }
})
