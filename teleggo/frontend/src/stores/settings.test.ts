import { afterAll, beforeAll, beforeEach, describe, expect, test } from 'bun:test'
import { nextTick } from 'vue'
import { createPinia, setActivePinia } from 'pinia'

const STORAGE_KEY = 'teleggo:settings:v1'
const storageData = new Map<string, string>()
let throwOnSet = false

const styleProps = new Map<string, string>()
const rootClasses = new Set<string>()

beforeAll(() => {
  ;(globalThis as any).localStorage = {
    getItem: (key: string) => (storageData.has(key) ? storageData.get(key)! : null),
    setItem: (key: string, value: string) => {
      if (throwOnSet) throw new Error('quota exceeded')
      storageData.set(key, value)
    },
    removeItem: (key: string) => storageData.delete(key),
    clear: () => storageData.clear(),
  }
  ;(globalThis as any).document = {
    documentElement: {
      style: { setProperty: (key: string, value: string) => styleProps.set(key, value) },
      classList: {
        toggle: (name: string, force?: boolean) => {
          const on = force === undefined ? !rootClasses.has(name) : !!force
          if (on) rootClasses.add(name)
          else rootClasses.delete(name)
          return on
        },
      },
    },
  }
})

afterAll(() => {
  delete (globalThis as any).localStorage
  delete (globalThis as any).document
})

import { useSettingsStore } from './settings'
import { useI18n } from '../utils/i18n'

beforeEach(() => {
  storageData.clear()
  styleProps.clear()
  rootClasses.clear()
  throwOnSet = false
  setActivePinia(createPinia())
})

describe('settings store', () => {
  test('uses defaults when storage is empty', () => {
    const settings = useSettingsStore()
    expect(settings.state).toEqual({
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
      dogUsername: false,
    })
  })

  test('merges partial stored settings over defaults', () => {
    storageData.set(STORAGE_KEY, JSON.stringify({ language: 'en', messageFontSize: 18 }))
    const settings = useSettingsStore()
    expect(settings.state.language).toBe('en')
    expect(settings.state.messageFontSize).toBe(18)
    expect(settings.state.sidebarWidth).toBe(300)
    expect(settings.state.soundEnabled).toBe(true)
  })

  test('falls back to defaults on corrupt stored JSON', () => {
    storageData.set(STORAGE_KEY, '{broken json')
    const settings = useSettingsStore()
    expect(settings.state.language).toBe('ru')
    expect(settings.state.messageFontSize).toBe(14)
  })

  test('applies DOM variables and classes on creation', () => {
    storageData.set(
      STORAGE_KEY,
      JSON.stringify({ messageFontSize: 16, animationsEnabled: false, blurEnabled: false })
    )
    useSettingsStore()
    expect(styleProps.get('--msg-font-size')).toBe('16px')
    expect(rootClasses.has('no-animations')).toBe(true)
    expect(rootClasses.has('no-blur')).toBe(true)
  })

  test('persists changes and updates DOM flags', async () => {
    const settings = useSettingsStore()
    settings.state.messageFontSize = 20
    settings.state.animationsEnabled = false
    await nextTick()

    expect(styleProps.get('--msg-font-size')).toBe('20px')
    expect(rootClasses.has('no-animations')).toBe(true)
    expect(rootClasses.has('no-blur')).toBe(false)

    const saved = JSON.parse(storageData.get(STORAGE_KEY) || '{}')
    expect(saved.messageFontSize).toBe(20)
    expect(saved.animationsEnabled).toBe(false)

    settings.state.animationsEnabled = true
    settings.state.blurEnabled = false
    await nextTick()
    expect(rootClasses.has('no-animations')).toBe(false)
    expect(rootClasses.has('no-blur')).toBe(true)
  })

  test('reset restores defaults and persists them', async () => {
    const settings = useSettingsStore()
    settings.state.language = 'en'
    settings.state.sidebarWidth = 420
    await nextTick()

    settings.reset()
    await nextTick()
    expect(settings.state.language as string).toBe('ru')
    expect(settings.state.sidebarWidth).toBe(300)
    expect(JSON.parse(storageData.get(STORAGE_KEY) || '{}').language).toBe('ru')
  })

  test('ignores storage quota errors', async () => {
    const settings = useSettingsStore()
    throwOnSet = true
    settings.state.messageFontSize = 22
    await expect(nextTick()).resolves.toBeUndefined()
    expect(styleProps.get('--msg-font-size')).toBe('22px')
  })
})

describe('i18n', () => {
  test('returns russian by default and switches to english', () => {
    const settings = useSettingsStore()
    const { isEn, t } = useI18n()
    expect(isEn.value).toBe(false)
    expect(t('Привет', 'Hello')).toBe('Привет')

    settings.state.language = 'en'
    expect(isEn.value).toBe(true)
    expect(t('Привет', 'Hello')).toBe('Hello')
  })
})

describe('features: dog instead of @', () => {
  test('dogUsername defaults to false, persists and resets', async () => {
    const settings = useSettingsStore()
    expect(settings.state.dogUsername).toBe(false)

    settings.state.dogUsername = true
    settings.state.dogUsernameTouched = true
    await nextTick()
    expect(JSON.parse(storageData.get(STORAGE_KEY) || '{}').dogUsername).toBe(true)

    settings.reset()
    await nextTick()
    expect(settings.state.dogUsername).toBe(false)
  })
})
