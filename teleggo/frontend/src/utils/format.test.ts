import { describe, expect, test } from 'bun:test'
import { formatCount, formatDateLabel, formatFeedDate, formatFeedDateShort, formatTime, getInitials } from './format'

describe('getInitials', () => {
  test('uses first letters of two words', () => {
    expect(getInitials('Иван Петров')).toBe('ИП')
  })

  test('falls back to first two characters', () => {
    expect(getInitials('Telegram')).toBe('TE')
    expect(getInitials('')).toBe('?')
  })
})

test('formatTime returns empty string for missing date', () => {
  expect(formatTime(0)).toBe('')
})

describe('formatDateLabel', () => {
  test('handles today, yesterday and empty values', () => {
    const now = new Date()
    const today = new Date(now.getFullYear(), now.getMonth(), now.getDate(), 12).getTime() / 1000
    const yesterday = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1, 12).getTime() / 1000

    expect(formatDateLabel(0)).toBe('')
    expect(formatDateLabel(today)).toBe('Сегодня')
    expect(formatDateLabel(yesterday)).toBe('Вчера')
  })
})

describe('format: extra coverage', () => {
  test('getInitials trims spaces and handles single characters', () => {
    expect(getInitials('  Иван   Петров ')).toBe('ИП')
    expect(getInitials('A')).toBe('A')
    expect(getInitials('   ')).toBe('?')
  })

  test('formatTime formats unix seconds with the russian clock', () => {
    const ts = new Date(2024, 4, 5, 9, 7).getTime() / 1000
    const expected = new Intl.DateTimeFormat('ru-RU', { hour: '2-digit', minute: '2-digit' }).format(
      new Date(ts * 1000)
    )
    expect(formatTime(ts)).toBe(expected)
    expect(formatTime(ts)).toContain('09:07')
  })

  test('formatFeedDate prefixes today and formats older dates', () => {
    const time = new Intl.DateTimeFormat('ru-RU', { hour: '2-digit', minute: '2-digit' })
    const shortDate = new Intl.DateTimeFormat('ru-RU', { day: 'numeric', month: 'short' })
    const now = new Date()
    const todayNoon = new Date(now.getFullYear(), now.getMonth(), now.getDate(), 12, 30).getTime() / 1000
    expect(formatFeedDate(0)).toBe('')
    expect(formatFeedDate(todayNoon)).toBe(`Сегодня, ${time.format(new Date(todayNoon * 1000))}`)

    const old = new Date(2020, 0, 15, 8, 5).getTime() / 1000
    expect(formatFeedDate(old)).toBe(`${shortDate.format(new Date(old * 1000))}, ${time.format(new Date(old * 1000))}`)
  })

  test('formatCount abbreviates thousands and millions', () => {
    expect(formatCount(0)).toBe('0')
    expect(formatCount(999)).toBe('999')
    expect(formatCount(1000)).toBe('1K')
    expect(formatCount(1500)).toBe('1.5K')
    expect(formatCount(2000)).toBe('2K')
    expect(formatCount(1_250_000)).toBe('1.3M')
    expect(formatCount(2_000_000)).toBe('2M')
  })

  test('formatDateLabel formats older dates with the long date formatter', () => {
    const old = new Date(2019, 6, 3, 10).getTime() / 1000
    const expected = new Intl.DateTimeFormat('ru-RU', { day: 'numeric', month: 'long' }).format(
      new Date(old * 1000)
    )
    expect(formatDateLabel(old)).toBe(expected)
  })
})

describe('formatFeedDateShort', () => {
  test('shows only time for today and short date otherwise', () => {
    const time = new Intl.DateTimeFormat('ru-RU', { hour: '2-digit', minute: '2-digit' })
    const shortDate = new Intl.DateTimeFormat('ru-RU', { day: 'numeric', month: 'short' })
    const now = new Date()
    const todayNoon = new Date(now.getFullYear(), now.getMonth(), now.getDate(), 12, 30).getTime() / 1000
    expect(formatFeedDateShort(0)).toBe('')
    expect(formatFeedDateShort(todayNoon)).toBe(time.format(new Date(todayNoon * 1000)))
    expect(formatFeedDateShort(todayNoon)).not.toContain('Сегодня')

    const old = new Date(2020, 0, 15, 8, 5).getTime() / 1000
    expect(formatFeedDateShort(old)).toBe(
      `${shortDate.format(new Date(old * 1000))}, ${time.format(new Date(old * 1000))}`
    )
  })
})
