import { computed, reactive, watch } from 'vue'
import { defineStore } from 'pinia'

export interface ThemePreset {
  id: string
  name: string
  dark: boolean
  appBg: string
  panel: string
  surface: string
  surface2: string
  text: string
  accent: string
  accent2: string
  overlay: string
  background: string
}

// Every preset is a complete palette, not a filter: light themes get dark
// overlays and text, dark themes get light overlays.
export const THEMES: ThemePreset[] = [
  {
    id: 'dark', name: 'Dark', dark: true,
    appBg: '#0b0b0d', panel: '#111114', surface: '#1c1c20', surface2: '#232329',
    text: '#f5f5f7', accent: '#0a84ff', accent2: '#64d2ff', overlay: '255,255,255',
    background: 'radial-gradient(1200px 600px at 15% -10%, rgba(10,132,255,0.12), transparent 60%), #0b0b0d',
  },
  {
    id: 'light', name: 'Light', dark: false,
    appBg: '#eef0f5', panel: '#ffffff', surface: '#ffffff', surface2: '#e9ecf3',
    text: '#17171c', accent: '#0a84ff', accent2: '#007aff', overlay: '0,0,0',
    background: 'linear-gradient(160deg, #f7f8fc 0%, #e6ebf4 100%)',
  },
  {
    id: 'amoled', name: 'AMOLED', dark: true,
    appBg: '#000000', panel: '#050505', surface: '#101014', surface2: '#17171c',
    text: '#ffffff', accent: '#0a84ff', accent2: '#64d2ff', overlay: '255,255,255',
    background: '#000000',
  },
  {
    id: 'midnight', name: 'Midnight', dark: true,
    appBg: '#070b1a', panel: '#0d1226', surface: '#151b38', surface2: '#1d2448',
    text: '#e8ecff', accent: '#5b8cff', accent2: '#9db4ff', overlay: '210,220,255',
    background: 'linear-gradient(160deg, #070b1a, #101735 60%, #070b1a)',
  },
  {
    id: 'neon', name: 'Neon', dark: true,
    appBg: '#08080f', panel: '#101018', surface: '#17172a', surface2: '#22223b',
    text: '#eafff2', accent: '#39ff14', accent2: '#00e5ff', overlay: '180,255,210',
    background: 'radial-gradient(900px 500px at 80% 0%, rgba(57,255,20,0.10), transparent 60%), #08080f',
  },
  {
    id: 'cyberpunk', name: 'Cyberpunk', dark: true,
    appBg: '#0b0413', panel: '#14071f', surface: '#1d0b2b', surface2: '#2a1240',
    text: '#ffeaff', accent: '#ff2bd6', accent2: '#00f0ff', overlay: '255,190,255',
    background: 'linear-gradient(135deg, #0b0413 0%, #1a0733 50%, #061020 100%)',
  },
  {
    id: 'glass', name: 'Glass', dark: true,
    appBg: '#10131a', panel: 'rgba(22,27,38,0.72)', surface: 'rgba(38,45,62,0.62)', surface2: 'rgba(52,60,80,0.65)',
    text: '#f2f6ff', accent: '#7aa2ff', accent2: '#b6d4ff', overlay: '235,242,255',
    background: 'linear-gradient(135deg, #141a2a 0%, #243154 45%, #10131a 100%)',
  },
  {
    id: 'frost', name: 'Frost', dark: false,
    appBg: '#dbe7f2', panel: 'rgba(255,255,255,0.78)', surface: 'rgba(255,255,255,0.72)', surface2: 'rgba(226,236,247,0.85)',
    text: '#16293b', accent: '#0a84ff', accent2: '#0aa6a6', overlay: '20,45,75',
    background: 'linear-gradient(145deg, #eaf4ff 0%, #d3e4f5 50%, #e7f3f7 100%)',
  },
  {
    id: 'aurora', name: 'Aurora', dark: true,
    appBg: '#06131b', panel: '#0a1c26', surface: '#102b35', surface2: '#163b45',
    text: '#e6fff7', accent: '#4ade80', accent2: '#22d3ee', overlay: '200,255,235',
    background: 'radial-gradient(800px 500px at 20% 0%, rgba(74,222,128,0.16), transparent 60%), radial-gradient(800px 500px at 90% 100%, rgba(34,211,238,0.14), transparent 60%), #06131b',
  },
  {
    id: 'ocean', name: 'Ocean', dark: true,
    appBg: '#04141f', panel: '#082033', surface: '#0b2b42', surface2: '#103853',
    text: '#e4f6ff', accent: '#38bdf8', accent2: '#2dd4bf', overlay: '200,240,255',
    background: 'linear-gradient(170deg, #04141f 0%, #0a2b42 55%, #04141f 100%)',
  },
  {
    id: 'sunset', name: 'Sunset', dark: true,
    appBg: '#1b0e12', panel: '#2a141a', surface: '#3a1d24', surface2: '#4a2730',
    text: '#fff1e8', accent: '#ff8a5b', accent2: '#ffd166', overlay: '255,220,200',
    background: 'linear-gradient(150deg, #1b0e12 0%, #4a1f2e 55%, #2a141a 100%)',
  },
  {
    id: 'sakura', name: 'Sakura', dark: true,
    appBg: '#180f14', panel: '#24151d', surface: '#331f2a', surface2: '#422936',
    text: '#ffeaf2', accent: '#ff8fab', accent2: '#ffc2d1', overlay: '255,210,230',
    background: 'radial-gradient(900px 500px at 100% 0%, rgba(255,143,171,0.16), transparent 60%), #180f14',
  },
  {
    id: 'lavender', name: 'Lavender', dark: true,
    appBg: '#100e1d', panel: '#1a1730', surface: '#241f42', surface2: '#2f2855',
    text: '#f0eaff', accent: '#a78bfa', accent2: '#c4b5fd', overlay: '230,220,255',
    background: 'linear-gradient(145deg, #100e1d, #241f42 55%, #100e1d)',
  },
  {
    id: 'forest', name: 'Forest', dark: true,
    appBg: '#08120c', panel: '#0d1c13', surface: '#14291b', surface2: '#1c3624',
    text: '#eaffef', accent: '#4ade80', accent2: '#a3e635', overlay: '210,255,220',
    background: 'radial-gradient(900px 500px at 0% 0%, rgba(74,222,128,0.14), transparent 60%), #08120c',
  },
  {
    id: 'crimson', name: 'Crimson', dark: true,
    appBg: '#18090c', panel: '#250d12', surface: '#33131a', surface2: '#431a23',
    text: '#ffe8ec', accent: '#ff4d6d', accent2: '#ff8fa3', overlay: '255,210,215',
    background: 'linear-gradient(150deg, #18090c, #3a121c 60%, #18090c)',
  },
  {
    id: 'gold', name: 'Gold', dark: true,
    appBg: '#15110a', panel: '#201a0f', surface: '#2c2415', surface2: '#3a301c',
    text: '#fff6df', accent: '#ffd166', accent2: '#f4b942', overlay: '255,240,200',
    background: 'radial-gradient(900px 500px at 80% 0%, rgba(255,209,102,0.13), transparent 60%), #15110a',
  },
  {
    id: 'mono', name: 'Mono', dark: true,
    appBg: '#0c0c0c', panel: '#141414', surface: '#1e1e1e', surface2: '#292929',
    text: '#f2f2f2', accent: '#d0d0d0', accent2: '#ffffff', overlay: '255,255,255',
    background: '#0c0c0c',
  },
  {
    id: 'mint', name: 'Mint', dark: true,
    appBg: '#071512', panel: '#0b211c', surface: '#103129', surface2: '#164137',
    text: '#e6fff8', accent: '#34d399', accent2: '#6ee7b7', overlay: '205,255,240',
    background: 'linear-gradient(150deg, #071512, #103129 60%, #071512)',
  },
  {
    id: 'deepblue', name: 'Deep Blue', dark: true,
    appBg: '#040a18', panel: '#081229', surface: '#0d1c3a', surface2: '#12264d',
    text: '#e8f0ff', accent: '#3b82f6', accent2: '#60a5fa', overlay: '210,225,255',
    background: 'radial-gradient(900px 500px at 50% -10%, rgba(59,130,246,0.18), transparent 60%), #040a18',
  },
  {
    id: 'solar', name: 'Solar', dark: true,
    appBg: '#1a1205', panel: '#261b08', surface: '#33240c', surface2: '#423010',
    text: '#fff5dd', accent: '#ffb703', accent2: '#fb8500', overlay: '255,240,200',
    background: 'linear-gradient(150deg, #1a1205, #423010 60%, #1a1205)',
  },
]

export type MessageStyle = 'bubbles' | 'compact' | 'flat'

export interface AppearanceSettings {
  theme: string
  accent: string
  accent2: string
  background: string
  radius: number
  glass: number
  transparency: number
  shadow: number
  glow: boolean
  textScale: number
  messageStyle: MessageStyle
  animation: number
  // Festive effects
  effectsEnabled: boolean
  snow: boolean
  hats: boolean
  lights: boolean
  festiveBackground: boolean
}

const STORAGE_KEY = 'teleggo.appearance.v1'

const defaults: AppearanceSettings = {
  theme: 'dark',
  accent: '',
  accent2: '',
  background: '',
  radius: 16,
  glass: 18,
  transparency: 0,
  shadow: 55,
  glow: true,
  textScale: 1,
  messageStyle: 'bubbles',
  animation: 100,
  effectsEnabled: true,
  snow: true,
  hats: true,
  lights: true,
  festiveBackground: false,
}

function hexToRgb(hex: string): [number, number, number] | null {
  const clean = hex.replace('#', '').trim()
  if (!/^[0-9a-f]{6}$/i.test(clean)) return null
  return [parseInt(clean.slice(0, 2), 16), parseInt(clean.slice(2, 4), 16), parseInt(clean.slice(4, 6), 16)]
}

function withAlpha(color: string, alpha: number): string {
  const rgb = hexToRgb(color)
  if (rgb) return `rgba(${rgb[0]}, ${rgb[1]}, ${rgb[2]}, ${alpha})`
  // A preset surface may already be an rgba() string; keep it as-is.
  return color
}

function load(): AppearanceSettings {
  const result: AppearanceSettings = { ...defaults }
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (!raw) return result
    const saved = JSON.parse(raw) as Partial<AppearanceSettings>
    for (const key of Object.keys(defaults) as (keyof AppearanceSettings)[]) {
      const value = saved[key]
      if (value === undefined || value === null) continue
      if (typeof defaults[key] === typeof value) {
        // Keep the selected theme inside the known list.
        if (key === 'theme' && !THEMES.some((t) => t.id === value)) continue
        if (key === 'messageStyle' && !['bubbles', 'compact', 'flat'].includes(String(value))) continue
        ;(result as any)[key] = value
      }
    }
  } catch {
    // A corrupted settings blob must never block the app from starting.
  }
  return result
}

export const useAppearanceStore = defineStore('appearance', () => {
  const settings = reactive<AppearanceSettings>(load())
  const preset = computed(() => THEMES.find((t) => t.id === settings.theme) ?? THEMES[0])
  const isLight = computed(() => !preset.value.dark)

  function apply() {
    if (typeof document === 'undefined') return
    const root = document.documentElement
    const p = preset.value
    const accent = settings.accent || p.accent
    const accent2 = settings.accent2 || p.accent2
    const overlay = p.overlay
    const textRgb = hexToRgb(p.text)?.join(', ') ?? '245,245,247'
    const surfaceAlpha = 1 - (settings.transparency / 100) * 0.55

    root.dataset.themed = 'true'
    root.dataset.theme = p.id
    root.dataset.messageStyle = settings.messageStyle
    root.dataset.festive = settings.effectsEnabled ? 'true' : 'false'
    root.classList.toggle('festive-snow', settings.effectsEnabled && settings.snow)
    root.classList.toggle('festive-lights', settings.effectsEnabled && settings.lights)
    root.classList.toggle('festive-background', settings.effectsEnabled && settings.festiveBackground)
    root.classList.toggle('festive-hats', settings.effectsEnabled && settings.hats)
    root.classList.toggle('animations-off', settings.animation === 0)

    root.style.setProperty('--app-bg', p.appBg)
    root.style.setProperty('--panel-bg', withAlpha(p.panel, surfaceAlpha))
    root.style.setProperty('--surface', withAlpha(p.surface, surfaceAlpha))
    root.style.setProperty('--surface-2', withAlpha(p.surface2, surfaceAlpha))
    root.style.setProperty('--text', p.text)
    root.style.setProperty('--text-soft', `rgba(${textRgb}, 0.82)`)
    root.style.setProperty('--text-muted', `rgba(${textRgb}, 0.55)`)
    root.style.setProperty('--text-faint', `rgba(${textRgb}, 0.32)`)
    root.style.setProperty('--accent', accent)
    root.style.setProperty('--accent-2', accent2)
    root.style.setProperty('--overlay-rgb', overlay)
    root.style.setProperty('--overlay-1', `rgba(${overlay}, 0.04)`)
    root.style.setProperty('--overlay-2', `rgba(${overlay}, 0.07)`)
    root.style.setProperty('--overlay-3', `rgba(${overlay}, 0.12)`)
    root.style.setProperty('--border', `rgba(${overlay}, 0.11)`)
    root.style.setProperty('--app-background', settings.background || p.background)
    root.style.setProperty('--radius', `${settings.radius}px`)
    root.style.setProperty('--radius-sm', `${Math.max(6, Math.round(settings.radius * 0.6))}px`)
    root.style.setProperty('--glass-blur', `${settings.glass}px`)
    root.style.setProperty('--shadow-alpha', String(settings.shadow / 100))
    root.style.setProperty('--glow-size', settings.glow ? `${Math.round(settings.shadow / 4)}px` : '0px')
    root.style.setProperty('--font-scale', String(settings.textScale))
    root.style.setProperty('--anim-scale', String(Math.max(0.1, settings.animation / 100)))
  }

  function selectTheme(id: string) {
    const theme = THEMES.find((t) => t.id === id)
    if (!theme) return
    settings.theme = id
    // Switching a preset clears manual accent overrides so the theme reads
    // exactly as designed. Users can set custom colors again afterwards.
    settings.accent = ''
    settings.accent2 = ''
    settings.background = ''
  }

  function reset() {
    Object.assign(settings, defaults)
  }

  apply()
  watch(settings, apply, { deep: true, flush: 'post' })
  watch(
    settings,
    () => {
      try {
        localStorage.setItem(STORAGE_KEY, JSON.stringify(settings))
      } catch {
        // Storage can be unavailable in a private WebView profile.
      }
    },
    { deep: true },
  )

  return { settings, preset, isLight, apply, selectTheme, reset, themes: THEMES }
})
