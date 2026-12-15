import { beforeEach, describe, expect, test } from 'bun:test'
import { createPinia, setActivePinia } from 'pinia'

const storage = new Map<string, string>()
;(globalThis as any).localStorage = {
  getItem: (key: string) => storage.get(key) ?? null,
  setItem: (key: string, value: string) => void storage.set(key, value),
  removeItem: (key: string) => void storage.delete(key),
}

const appliedVars = new Map<string, string>()
const classStates = new Set<string>()
const rootStub = {
  dataset: {} as Record<string, string>,
  style: {
    setProperty: (key: string, value: string) => void appliedVars.set(key, value),
  },
  classList: {
    toggle: (name: string, on: boolean) => {
      if (on) classStates.add(name)
      else classStates.delete(name)
    },
  },
}
;(globalThis as any).document = { documentElement: rootStub }

let useAppearanceStore: typeof import('./appearance').useAppearanceStore

beforeEach(async () => {
  appliedVars.clear()
  classStates.clear()
  storage.clear()
  setActivePinia(createPinia())
  ;({ useAppearanceStore } = await import('./appearance'))
})

describe('appearance settings', () => {
  test('offers the full theme list and applies a preset immediately', async () => {
    const appearance = useAppearanceStore()
    expect(appearance.themes.length).toBeGreaterThanOrEqual(20)
    expect(appearance.themes.map((t) => t.id)).toContain('sunset')
    expect(appearance.themes.map((t) => t.id)).toContain('light')
    expect(appearance.preset.dark).toBe(true)

    appearance.selectTheme('light')
    await new Promise((resolve) => setTimeout(resolve, 0))
    expect(appearance.settings.theme).toBe('light')
    expect(appearance.preset.dark).toBe(false)
    expect(rootStub.dataset.theme).toBe('light')
    expect(appliedVars.get('--text')).toBe('#17171c')
    expect(appliedVars.get('--overlay-rgb')).toBe('0,0,0')
  })

  test('master switch removes every festive class', async () => {
    const appearance = useAppearanceStore()
    expect(classStates.has('festive-snow')).toBe(true)
    expect(classStates.has('festive-hats')).toBe(true)
    appearance.settings.effectsEnabled = false
    await new Promise((resolve) => setTimeout(resolve, 0))
    expect(classStates.has('festive-snow')).toBe(false)
    expect(classStates.has('festive-hats')).toBe(false)
    expect(classStates.has('festive-lights')).toBe(false)
  })

  test('changing a preset clears stale manual accent overrides', () => {
    const appearance = useAppearanceStore()
    appearance.settings.accent = '#123456'
    appearance.settings.accent2 = '#654321'
    appearance.selectTheme('ocean')
    expect(appearance.settings.accent).toBe('')
    expect(appearance.settings.accent2).toBe('')
  })

  test('settings are saved and restored from localStorage', async () => {
    const appearance = useAppearanceStore()
    appearance.settings.radius = 24
    appearance.settings.snow = false
    appearance.settings.messageStyle = 'flat'
    await new Promise((resolve) => setTimeout(resolve, 0))

    const saved = storage.get('teleggo.appearance.v1')
    expect(saved).toBeTruthy()
    const parsed = JSON.parse(saved!)
    expect(parsed.radius).toBe(24)
    expect(parsed.snow).toBe(false)
    expect(parsed.messageStyle).toBe('flat')

    setActivePinia(createPinia())
    const restored = useAppearanceStore()
    expect(restored.settings.radius).toBe(24)
    expect(restored.settings.snow).toBe(false)
    expect(restored.settings.messageStyle).toBe('flat')
  })

  test('reset restores defaults', () => {
    const appearance = useAppearanceStore()
    appearance.settings.theme = 'gold'
    appearance.settings.effectsEnabled = false
    appearance.reset()
    expect(appearance.settings.theme).toBe('dark')
    expect(appearance.settings.effectsEnabled).toBe(true)
  })
})
