import { createApp } from 'vue'
import { createPinia } from 'pinia'
import './style.css'
import App from './App.vue'
import { useAppearanceStore } from './stores/appearance'

const app = createApp(App)
app.use(createPinia())
// Apply saved theme variables before the first paint to avoid a light flash.
useAppearanceStore()
app.mount('#app')
