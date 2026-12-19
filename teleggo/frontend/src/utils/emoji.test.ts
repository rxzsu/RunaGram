import { afterAll, beforeAll, describe, expect, test } from 'bun:test'
import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const mapPath = fileURLToPath(new URL('../../public/emoji/emoji-map.json', import.meta.url))
const originalFetch = (globalThis as any).fetch

let emoji: typeof import('./emoji')

beforeAll(async () => {
  ;(globalThis as any).fetch = async () => ({
    ok: true,
    json: async () => JSON.parse(readFileSync(mapPath, 'utf8')),
  })
  emoji = await import('./emoji')
  await emoji.loadEmojiAssets()
})

afterAll(() => {
  ;(globalThis as any).fetch = originalFetch
})

describe('Apple-style emoji rendering', () => {
  test('loads the sprite map', () => {
    expect(emoji.hasEmojiAssets()).toBe(true)
  })

  test('renderEmojiText turns emoji into sprite spans', () => {
    const html = emoji.renderEmojiText('hi 😀!')
    expect(html).toContain('class="tg-emoji"')
    expect(html).toContain('/emoji/sheet-')
    expect(html).toContain('background-position:-')
    expect(html).toContain('hi ')
    expect(html).toContain('!')
  })

  test('renderEmojiText escapes HTML and handles variation selectors', () => {
    const html = emoji.renderEmojiText('<b>❤️</b>')
    expect(html).toContain('&lt;b&gt;')
    expect(html).toContain('&lt;/b&gt;')
    expect(html).toContain('class="tg-emoji"')
    expect(html).not.toContain('<b>')
  })

  test('renderEmojiText leaves plain text untouched', () => {
    expect(emoji.renderEmojiText('просто текст')).toBe('просто текст')
    expect(emoji.renderEmojiText('')).toBe('')
  })

  test('renderEmojiHtml keeps tags, attributes and custom emoji spans intact', () => {
    const custom = '<span class="rt-emoji rt-emoji-tgs" data-tgs-src="/tdmedia/?path=a.tgs">😀</span>'
    const html = emoji.renderEmojiHtml(`<a href="https://t.me/x" title="😀">😀 link</a>${custom}<strong>🔥</strong>`)
    // Attribute emoji must stay in the href/title, not be replaced by markup.
    expect(html).toContain('<a href="https://t.me/x" title="😀">')
    expect(html).toContain('class="tg-emoji"')
    // Custom emoji placeholder is protected so Lottie can mount into it.
    expect(html).toContain(custom)
    expect(html).toContain('<strong>')
    expect(html).toContain('</strong>')
  })

  test('renderEmojiHtml is a no-op for empty input', () => {
    expect(emoji.renderEmojiHtml('')).toBe('')
  })
})

describe('emoji rendering cache', () => {
  test('memoizes rendered markup per input and bumps the version after load', () => {
    const first = emoji.renderEmojiHtml('cache 😀 test')
    const second = emoji.renderEmojiHtml('cache 😀 test')
    expect(second).toBe(first)
    expect(second).toContain('class="tg-emoji"')
    expect(emoji.emojiVersion.value).toBeGreaterThan(0)
    // Distinct inputs are not aliased to the first cached value.
    expect(emoji.renderEmojiHtml('cache 😀 other')).not.toBe(first)
  })
})
