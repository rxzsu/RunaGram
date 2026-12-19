import { beforeEach, describe, expect, mock, test } from 'bun:test'
import { ref } from 'vue'

const stickerRequests: any[] = []

mock.module('../../../bindings/teleggo', () => ({
  TeleggoService: {},
}))

mock.module('../../tdlib/api', () => ({
  tdlib: new Proxy(
    {},
    {
      get: (_target, prop: string) => async (params: any) => {
        stickerRequests.push({ '@type': prop, ...(params ?? {}) })
        return undefined
      },
    }
  ),
}))

import { createCustomEmojiController } from './customEmoji'
import type { CustomEmojiAsset } from '../../utils/richtext'

const wait = (ms = 0) => new Promise((resolve) => setTimeout(resolve, ms))

function makeController() {
  const customEmojiAssets = ref<Record<string, CustomEmojiAsset>>({})
  const cache = new Map<number, string>()
  const downloads: { fileId: number; priority: number }[] = []
  const ctrl = createCustomEmojiController({
    customEmojiAssets,
    getCachedMedia: (fileId) => cache.get(fileId),
    cacheMedia: (fileId, url) => cache.set(fileId, url),
    localMediaUrl: (path) => `http://media/tdmedia/?path=${encodeURIComponent(path)}`,
    requestFileDownload: (fileId, priority) => downloads.push({ fileId, priority }),
  })
  return { ctrl, customEmojiAssets, cache, downloads }
}

function span(id: string | number) {
  return `<span class="rt-emoji" data-emoji-id="${id}">😀</span>`
}

beforeEach(() => {
  stickerRequests.length = 0
})

describe('customEmoji: ids', () => {
  test('customEmojiIdOf prefers custom_emoji_id and falls back to sticker id', () => {
    const { ctrl } = makeController()
    expect(
      ctrl.customEmojiIdOf({
        id: 10,
        full_type: { '@type': 'stickerFullTypeCustomEmoji', custom_emoji_id: 9007199254740993n },
      })
    ).toBe('9007199254740993')
    expect(ctrl.customEmojiIdOf({ id: 11 })).toBe('11')
    expect(ctrl.customEmojiIdOf({ full_type: { '@type': 'stickerFullTypeRegular' } })).toBe('')
    expect(ctrl.customEmojiIdOf(null)).toBe('')
  })
})

describe('customEmoji: sticker registration', () => {
  test('registers an embedded completed sticker file without a download', () => {
    const { ctrl, customEmojiAssets, cache, downloads } = makeController()
    ctrl.registerCustomEmojiSticker({
      id: 77,
      full_type: { '@type': 'stickerFullTypeCustomEmoji', custom_emoji_id: '555' },
      format: { '@type': 'stickerFormatTgs' },
      sticker: { id: 700, local: { is_downloading_completed: true, path: 'C:\\files\\e.tgs' } },
    })
    expect(customEmojiAssets.value['555']).toEqual({
      url: 'http://media/tdmedia/?path=' + encodeURIComponent('C:\\files\\e.tgs'),
      kind: 'tgs',
    })
    expect(cache.get(700)).toBe(customEmojiAssets.value['555'].url)
    expect(downloads).toEqual([])
  })

  test('requests a pending sticker file with emoji priority', () => {
    const { ctrl, downloads, customEmojiAssets } = makeController()
    ctrl.registerCustomEmojiSticker({
      id: 78,
      full_type: { '@type': 'stickerFullTypeCustomEmoji', custom_emoji_id: '556' },
      format: { '@type': 'stickerFormatWebm' },
      sticker: { id: 701, local: { is_downloading_completed: false, path: '' } },
    })
    expect(downloads).toEqual([{ fileId: 701, priority: 24 }])
    expect(customEmojiAssets.value['556']).toBeUndefined()
  })

  test('a sticker registered without a file is not requested again by html', async () => {
    const { ctrl } = makeController()
    ctrl.registerCustomEmojiSticker({
      id: 79,
      full_type: { '@type': 'stickerFullTypeCustomEmoji', custom_emoji_id: '557' },
    })
    ctrl.registerCustomEmojis(span('557'))
    await wait(5)
    expect(stickerRequests).toEqual([])
  })

  test('registerCustomEmojis dedupes ids and requests stickers in one batch', async () => {
    const { ctrl } = makeController()
    ctrl.registerCustomEmojis(`${span('1')}${span('2')}${span('1')}`)
    ctrl.registerCustomEmojis(span('2') + span('3'))
    expect(stickerRequests).toEqual([])

    await wait(5)
    expect(stickerRequests).toEqual([
      {
        '@type': 'getCustomEmojiStickers',
        custom_emoji_ids: ['1', '2', '3'],
        '@extra': 'custom-emoji',
      },
    ])

    ctrl.registerCustomEmojis(span('3'))
    await wait(5)
    expect(stickerRequests).toHaveLength(1)
  })

  test('splits large emoji requests into batches of 100', async () => {
    const { ctrl } = makeController()
    const html = Array.from({ length: 150 }, (_, i) => span(String(i + 1))).join('')
    ctrl.registerCustomEmojis(html)
    await wait(10)
    expect(stickerRequests).toHaveLength(2)
    expect(stickerRequests[0].custom_emoji_ids).toHaveLength(100)
    expect(stickerRequests[1].custom_emoji_ids).toHaveLength(50)
    expect(stickerRequests[1].custom_emoji_ids[0]).toBe('101')
  })
})

describe('customEmoji: sticker responses', () => {
  test('applyCustomEmojiStickers maps formats and resolves cached files', () => {
    const { ctrl, customEmojiAssets, cache, downloads } = makeController()
    cache.set(810, 'http://media/cached.png')

    ctrl.applyCustomEmojiStickers([
      null,
      { id: 1 }, // no custom emoji id -> fallback to sticker id
      {
        id: 2,
        full_type: { '@type': 'stickerFullTypeCustomEmoji', custom_emoji_id: '201' },
        format: { '@type': 'stickerFormatTgs' },
        thumbnail: { file: { id: 821, local: { is_downloading_completed: true, path: 'C:\\files\\t.tgs' } } },
      },
      {
        id: 3,
        full_type: { '@type': 'stickerFullTypeCustomEmoji', custom_emoji_id: '202' },
        format: { '@type': 'stickerFormatWebm' },
        sticker: { id: 830, local: { is_downloading_completed: false, path: '' } },
      },
      {
        id: 5,
        full_type: { '@type': 'stickerFullTypeCustomEmoji', custom_emoji_id: '204' },
        sticker: { id: 825, local: { is_downloading_completed: false, path: '' } },
      },
      {
        id: 4,
        full_type: { '@type': 'stickerFullTypeCustomEmoji', custom_emoji_id: '203' },
        thumbnail: { file: { id: 810 } },
      },
    ])

    expect(customEmojiAssets.value['1']).toBeUndefined()
    // Without a sticker file the thumbnail is used as the fallback.
    expect(customEmojiAssets.value['201']).toEqual({
      url: 'http://media/tdmedia/?path=' + encodeURIComponent('C:\\files\\t.tgs'),
      kind: 'tgs',
    })
    expect(customEmojiAssets.value['202']).toBeUndefined()
    expect(downloads).toEqual([
      { fileId: 830, priority: 24 },
      { fileId: 825, priority: 24 },
    ])
    expect(customEmojiAssets.value['203']).toEqual({ url: 'http://media/cached.png', kind: 'image' })
  })

  test('handleCustomEmojiFile ignores unknown or incomplete files and applies completed ones', () => {
    const { ctrl, customEmojiAssets, cache } = makeController()
    ctrl.applyCustomEmojiStickers([
      {
        id: 5,
        full_type: { '@type': 'stickerFullTypeCustomEmoji', custom_emoji_id: '205' },
        format: { '@type': 'stickerFormatWebm' },
        sticker: { id: 840, local: { is_downloading_completed: false, path: '' } },
      },
    ])
    ctrl.handleCustomEmojiFile({ id: 999, local: { is_downloading_completed: true, path: 'x' } })
    ctrl.handleCustomEmojiFile({ id: 840, local: { is_downloading_completed: false, path: '' } })
    expect(customEmojiAssets.value['205']).toBeUndefined()

    ctrl.handleCustomEmojiFile({
      id: 840,
      local: { is_downloading_completed: true, path: 'C:\\files\\v.webm' },
    })
    expect(customEmojiAssets.value['205']).toEqual({
      url: 'http://media/tdmedia/?path=' + encodeURIComponent('C:\\files\\v.webm'),
      kind: 'video',
    })
    expect(cache.get(840)).toBe(customEmojiAssets.value['205'].url)
  })
})

describe('customEmoji: reset', () => {
  test('resetCustomEmojiState cancels pending requests and allows re-requesting ids', async () => {
    const { ctrl } = makeController()
    ctrl.registerCustomEmojis(span('42'))
    ctrl.resetCustomEmojiState()
    await wait(5)
    expect(stickerRequests).toEqual([])

    ctrl.registerCustomEmojis(span('42'))
    await wait(5)
    expect(stickerRequests).toHaveLength(1)
    expect(stickerRequests[0].custom_emoji_ids).toEqual(['42'])
  })
})
