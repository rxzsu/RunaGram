import { defineStore } from 'pinia'
import { reactive, watch } from 'vue'

export interface AppSettings {
  notificationsEnabled: boolean
  soundEnabled: boolean
  badgeEnabled: boolean
  hidePreview: boolean
  messageFontSize: number
  sendOnEnter: boolean
  autoplayGifs: boolean
  autoplayVideoNotes: boolean
  animationsEnabled: boolean
  blurEnabled: boolean
  language: 'ru' | 'en'
  sidebarWidth: number
}

const STORAGE_KEY = 'teleggo:settings:v1'

const DEFAULTS: AppSettings = {
  notificationsEnabled: false,
  soundEnabled: true,
  badgeEnabled: true,
  hidePreview: false,
  messageFontSize: 14,
  sendOnEnter: true,
  autoplayGifs: true,
  autoplayVideoNotes: true,
  animationsEnabled: true,
  blurEnabled: true,
  language: 'ru',
  sidebarWidth: 300,
}

function loadSettings(): AppSettings {
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (!raw) return { ...DEFAULTS }
    return { ...DEFAULTS, ...JSON.parse(raw) }
  } catch {
    return { ...DEFAULTS }
  }
}

export const useSettingsStore = defineStore('settings', () => {
  const state = reactive<AppSettings>(loadSettings())

  function applyDom() {
    if (typeof document === 'undefined') return
    const root = document.documentElement
    root.style.setProperty('--msg-font-size', `${state.messageFontSize}px`)
    root.classList.toggle('no-animations', !state.animationsEnabled)
    root.classList.toggle('no-blur', !state.blurEnabled)
  }

  applyDom()

  watch(
    state,
    (val) => {
      try {
        localStorage.setItem(STORAGE_KEY, JSON.stringify(val))
      } catch {
        // ignore storage quota errors
      }
      applyDom()
    },
    { deep: true }
  )

  function reset() {
    Object.assign(state, DEFAULTS)
  }

  return { state, reset }
})
