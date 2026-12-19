import { createApp, vaporInteropPlugin } from 'vue'
import { createPinia } from 'pinia'
import { auto as initLiquidGlass } from '@millkivey/liquid-glass'
import '@millkivey/apple-buttons'
import './style.css'
import App from './App.vue'
import { loadEmojiAssets } from './utils/emoji'

const app = createApp(App)
app.use(vaporInteropPlugin)
app.use(createPinia())
app.mount('#app')
initLiquidGlass()
// Emoji sprites load in the background: mounting right away keeps first paint
// fast, and emojiVersion re-renders whatever was painted before the map came.
void loadEmojiAssets()
