import { createApp, vaporInteropPlugin } from 'vue'
import { createPinia } from 'pinia'
import { auto as initLiquidGlass } from '@millkivey/liquid-glass'
import '@millkivey/apple-buttons'
import './style.css'
import App from './App.vue'

const app = createApp(App)
app.use(vaporInteropPlugin)
app.use(createPinia())
app.mount('#app')
initLiquidGlass()
