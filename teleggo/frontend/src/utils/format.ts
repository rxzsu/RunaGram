const timeFormatter = new Intl.DateTimeFormat('ru-RU', { hour: '2-digit', minute: '2-digit' })
const shortDateFormatter = new Intl.DateTimeFormat('ru-RU', { day: 'numeric', month: 'short' })
const longDateFormatter = new Intl.DateTimeFormat('ru-RU', { day: 'numeric', month: 'long' })

export function getInitials(title: string): string {
  const trimmed = title.trim()
  const parts = trimmed.split(/\s+/)
  if (parts.length >= 2) return (parts[0][0] + parts[1][0]).toUpperCase()
  return trimmed.slice(0, 2).toUpperCase() || '?'
}

export function formatTime(unix: number): string {
  if (!unix) return ''
  return timeFormatter.format(new Date(unix * 1000))
}

export function formatFeedDate(unix: number): string {
  if (!unix) return ''
  const d = new Date(unix * 1000)
  const time = timeFormatter.format(d)
  const today = new Date()
  if (d.toDateString() === today.toDateString()) return `Сегодня, ${time}`
  return `${shortDateFormatter.format(d)}, ${time}`
}

// Same as formatFeedDate but omits the "Сегодня," prefix: today shows only the
// clock, older posts show a short date with the time.
export function formatFeedDateShort(unix: number): string {
  if (!unix) return ''
  const d = new Date(unix * 1000)
  const time = timeFormatter.format(d)
  const today = new Date()
  if (d.toDateString() === today.toDateString()) return time
  return `${shortDateFormatter.format(d)}, ${time}`
}

export function formatCount(value: number): string {
  if (value >= 1_000_000) return `${(value / 1_000_000).toFixed(1).replace('.0', '')}M`
  if (value >= 1_000) return `${(value / 1_000).toFixed(1).replace('.0', '')}K`
  return String(value)
}

export function formatDateLabel(unix: number): string {
  if (!unix) return ''
  const d = new Date(unix * 1000)
  const today = new Date()
  if (d.toDateString() === today.toDateString()) return 'Сегодня'
  const yesterday = new Date(today)
  yesterday.setDate(today.getDate() - 1)
  if (d.toDateString() === yesterday.toDateString()) return 'Вчера'
  return longDateFormatter.format(d)
}
