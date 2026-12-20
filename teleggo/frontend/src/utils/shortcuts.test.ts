import { describe, expect, test } from 'bun:test'
import { isShortcut } from './shortcuts'

const key = (value: string, mods: Partial<KeyboardEvent> = {}) =>
  ({ key: value, ctrlKey: false, metaKey: false, shiftKey: false, altKey: false, ...mods }) as KeyboardEvent

describe('isShortcut', () => {
  test('requires exactly the requested modifiers', () => {
    expect(isShortcut(key('k', { ctrlKey: true }), 'k', { ctrl: true })).toBe(true)
    expect(isShortcut(key('K', { metaKey: true }), 'k', { ctrl: true })).toBe(true)
    expect(isShortcut(key('k'), 'k', { ctrl: true })).toBe(false)
    expect(isShortcut(key('k', { ctrlKey: true, shiftKey: true }), 'k', { ctrl: true })).toBe(false)
    expect(isShortcut(key('m', { ctrlKey: true, shiftKey: true }), 'm', { ctrl: true, shift: true })).toBe(true)
  })

  test('plain keys must not carry modifiers', () => {
    expect(isShortcut(key('Escape'), 'Escape')).toBe(true)
    expect(isShortcut(key('Escape', { ctrlKey: true }), 'Escape')).toBe(false)
    expect(isShortcut(key('ArrowDown'), 'ArrowDown', {})).toBe(true)
  })

  test('does not match a different key', () => {
    expect(isShortcut(key('f', { ctrlKey: true }), 'k', { ctrl: true })).toBe(false)
  })
})
