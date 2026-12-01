import './assets/main.css'

import { createApp } from 'vue'
import ui from '@nuxt/ui/vue-plugin'
import App from './App.vue'
import directives from './directives.js'
import { start } from './store.js'

createApp(App).use(ui).use(directives).mount('#app')
start()
