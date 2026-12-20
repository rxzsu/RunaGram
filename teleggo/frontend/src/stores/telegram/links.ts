import { tdlib } from '../../tdlib/api'

// Resolves @username mentions and t.me / tg:// links via TDLib so they open
// inside the app instead of in the system browser.
export function openMention(username: string) {
  const name = (username || '').trim().replace(/^@/, '')
  if (!name) return
  void tdlib.searchPublicChat({
    username: name,
    '@extra': `mention:${name.toLowerCase()}`,
  } as any)
}

const RESERVED_PATHS = new Set([
  'joinchat', 'addstickers', 'addemoji', 'addtheme', 'addlist', 'proxy', 'socks',
  'share', 'iv', 'login', 'confirmphone', 'giftcode', 'invoice', 'bg',
  'setlanguage', 'contact', 'boost', 'hashtag', 's',
])

export function openTelegramLink(href: string): boolean {
  const raw = (href || '').trim()
  if (!raw) return false
  let url: URL
  try {
    url = new URL(raw.startsWith('http') || raw.startsWith('tg:') ? raw : `https://${raw}`)
  } catch {
    return false
  }
  if (url.protocol === 'tg:') {
    const domain = url.searchParams.get('domain') || ''
    if (domain) {
      openMention(domain)
      return true
    }
    return false
  }
  if (url.protocol !== 'http:' && url.protocol !== 'https:') return false
  const host = url.hostname.toLowerCase().replace(/^(www\.|web\.)/, '')
  if (host !== 't.me' && host !== 'telegram.me' && host !== 'telegram.dog') return false
  const parts = url.pathname.split('/').filter(Boolean)
  const first = parts[0] || ''
  if (!first) return false
  if (RESERVED_PATHS.has(first.toLowerCase()) || first.startsWith('+')) return false
  if (!/^[A-Za-z][A-Za-z0-9_]{2,31}$/.test(first)) return false
  openMention(first)
  return true
}
