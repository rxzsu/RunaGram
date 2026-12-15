import { createApp, vaporInteropPlugin } from 'vue'
import { createPinia } from 'pinia'
import './style.css'
import App from './App.vue'

const app = createApp(App)
app.use(vaporInteropPlugin)
app.use(createPinia())
app.mount('#app')
