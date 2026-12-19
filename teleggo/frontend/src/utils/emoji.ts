import { ref } from 'vue'
import emojiRegex from 'emoji-regex'
import { escapeHtml } from './richtext'

// [sheet index, column, row] in the generated Apple emoji spritesheets.
type EmojiPosition = [number, number, number]

let emojiMap: Record<string, EmojiPosition> = {}
let loadStarted = false

// Bumped once the sprite map is available. Render helpers read it so computed
// values and templates that rendered before the map arrived re-run afterwards
// instead of keeping raw system-font emoji.
export const emojiVersion = ref(0)

export async function loadEmojiAssets(): Promise<void> {
  if (loadStarted) return
  loadStarted = true
  try {
    const res = await fetch('/emoji/emoji-map.json')
    if (!res.ok) return
    emojiMap = await res.json()
    emojiVersion.value += 1
  } catch {
    emojiMap = {}
  }
}

export function hasEmojiAssets(): boolean {
  return Object.keys(emojiMap).length > 0
}

const CELL_EM = 1.3
const RT_EMOJI_RE = /<span class="rt-emoji[^"]*"[^>]*>[\s\S]*?<\/span>/g

function emojiSpanHtml(ch: string): string {
  const key = ch.replace(/\uFE0F/g, '')
  const pos = emojiMap[key] ?? emojiMap[ch]
  if (!pos) return ch
  const [sheet, col, row] = pos
  const x = -(col * CELL_EM).toFixed(2)
  const y = -(row * CELL_EM).toFixed(2)
  return `<span class="tg-emoji" style="background-image:url(/emoji/sheet-${sheet}.webp);background-position:${x}em ${y}em"></span>`
}

function replaceEmoji(text: string): string {
  if (!text || !hasEmojiAssets()) return text
  return text.replace(emojiRegex(), (match) => emojiSpanHtml(match))
}

// Same input HTML always renders to the same markup, so results are memoized:
// scrolling, reactions and read receipts re-run the computed without paying for
// regex + string building again.
const renderCache = new Map<string, string>()
const RENDER_CACHE_LIMIT = 800

// Replaces emoji characters inside already-rendered HTML with Apple-style
// sprite spans. Tags and inline custom emoji placeholders are left untouched.
export function renderEmojiHtml(html: string): string {
  // Reactive dependency: re-render when the sprite map finishes loading.
  void emojiVersion.value
  if (!html || !hasEmojiAssets()) return html
  const cached = renderCache.get(html)
  if (cached !== undefined) return cached
  const preserved: string[] = []
  const masked = html.replace(RT_EMOJI_RE, (match) => {
    const index = preserved.push(match) - 1
    return `\u0000${index}\u0000`
  })
  const parts = masked.split(/(<[^>]*>)/g)
  const rendered = parts
    .map((part) => {
      if (!part || part.startsWith('<')) return part
      return replaceEmoji(part)
    })
    .join('')
    .replace(/\u0000(\d+)\u0000/g, (_m, i) => preserved[Number(i)] ?? '')
  if (renderCache.size >= RENDER_CACHE_LIMIT) {
    // Drop the oldest quarter in insertion order; cheap approximation of LRU.
    let drop = Math.ceil(RENDER_CACHE_LIMIT / 4)
    for (const key of renderCache.keys()) {
      if (drop-- <= 0) break
      renderCache.delete(key)
    }
  }
  renderCache.set(html, rendered)
  return rendered
}

// Same as renderEmojiHtml but for plain text: escapes HTML first.
export function renderEmojiText(text: string | undefined | null): string {
  return renderEmojiHtml(escapeHtml(text ?? ''))
}
