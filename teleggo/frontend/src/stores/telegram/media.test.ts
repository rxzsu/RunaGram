import { beforeEach, describe, expect, mock, test } from 'bun:test'
import { ref } from 'vue'

const downloads: { ids: number[]; priority: number }[] = []
const tdlibCalls: any[] = []

mock.module('../../../bindings/teleggo', () => ({
  TeleggoService: {
    MediaBaseURL: async () => 'http://127.0.0.1:7777',
    DownloadFiles: async (ids: number[] | null, priority: number) => {
      downloads.push({ ids: ids ?? [], priority })
    },
  },
}))

mock.module('../../tdlib/api', () => ({
  tdlib: new Proxy(
    {},
    {
      get: (_target, prop: string) => async (params: any) => {
        tdlibCalls.push({ '@type': prop, ...(params ?? {}) })
        return undefined
      },
    }
  ),
}))

import { createMediaController } from './media'

const wait = (ms = 0) => new Promise((resolve) => setTimeout(resolve, ms))

async function makeController() {
  const chats = ref<Record<number, any>>({})
  const messages = ref<Record<number, any[]>>({})
  const profiles = ref<Record<number, any>>({})
  const giftImages = ref<Record<number, string>>({})
  const userAvatars = ref<Record<number, string>>({})
  const ctrl = createMediaController(chats, messages, profiles, giftImages, userAvatars)
  // Let MediaBaseURL() resolve so local URLs include the base.
  await wait(0)
  return { ctrl, chats, messages, profiles, giftImages, userAvatars }
}

function completed(id: number, path: string) {
  return { id, local: { is_downloading_completed: true, path } }
}

function pending(id: number) {
  return { id, local: { is_downloading_completed: false, path: '' } }
}

beforeEach(() => {
  downloads.length = 0
  tdlibCalls.length = 0
})

describe('media: cache and lookup', () => {
  test('cacheMedia evicts the least recently used entry beyond the limit', async () => {
    const { ctrl } = await makeController()
    for (let i = 1; i <= 600; i++) ctrl.cacheMedia(i, `/f/${i}`)
    // Touch entry 1 so entry 2 becomes the oldest.
    expect(ctrl.getCachedMedia(1)).toBe('/f/1')
    ctrl.cacheMedia(601, '/f/601')

    expect(ctrl.getCachedMedia(2)).toBeUndefined()
    expect(ctrl.getCachedMedia(1)).toBe('/f/1')
    expect(ctrl.getCachedMedia(601)).toBe('/f/601')
  })

  test('findMessage rebuilds the index when the list changes', async () => {
    const { ctrl, messages } = await makeController()
    messages.value[5] = [{ id: 1, text: 'a' }, { id: 2, text: 'b' }]
    expect(ctrl.findMessage(5, 2)?.text).toBe('b')
    expect(ctrl.findMessage(5, 99)).toBeUndefined()
    expect(ctrl.findMessage(404, 1)).toBeUndefined()

    messages.value[5] = [{ id: 3, text: 'c' }]
    expect(ctrl.findMessage(5, 2)).toBeUndefined()
    expect(ctrl.findMessage(5, 3)?.text).toBe('c')
  })
})

describe('media: photo downloads', () => {
  test('trackMessagePhoto registers pending files and resolves cached/completed ones', async () => {
    const { ctrl, messages } = await makeController()
    messages.value[1] = [{ id: 10 }, { id: 11 }]

    expect(ctrl.trackMessagePhoto(1, 10, pending(100))).toBe(true)
    expect(ctrl.trackMessagePhoto(1, 11, completed(101, 'C:\\files\\p.jpg'))).toBe(false)
    expect(messages.value[1][1].photoUrl).toBe(
      'http://127.0.0.1:7777/tdmedia/?path=' + encodeURIComponent('C:\\files\\p.jpg')
    )
    // cached now
    expect(ctrl.trackMessagePhoto(1, 11, pending(101))).toBe(false)
    expect(messages.value[1][1].photoUrl).toContain('/tdmedia/')
  })

  test('ensureMessagePhoto batches downloads once per tick and dedupes by priority', async () => {
    const { ctrl, messages } = await makeController()
    messages.value[1] = [{ id: 10 }, { id: 11 }]

    ctrl.ensureMessagePhoto(1, 10, pending(100))
    ctrl.ensureMessagePhoto(1, 10, pending(100))
    ctrl.ensureMessagePhoto(1, 11, pending(101))
    expect(downloads).toEqual([])

    await wait(5)
    expect(downloads).toEqual([{ ids: [100, 101], priority: 32 }])

    ctrl.ensureMessagePhoto(1, 10, pending(100))
    await wait(5)
    expect(downloads).toHaveLength(1)
  })

  test('a lower-priority request is upgraded when the file becomes visible', async () => {
    const { ctrl } = await makeController()
    ctrl.ensureGiftImage(pending(200))
    ctrl.ensureMessagePhoto(1, 10, pending(200))
    await wait(5)
    expect(downloads).toEqual([{ ids: [200], priority: 32 }])
  })

  test('ensureFullPhoto requests the original and upgrades the viewer url on completion', async () => {
    const { ctrl, messages } = await makeController()
    messages.value[1] = [{ id: 10 }]

    ctrl.ensureFullPhoto(1, 10, pending(300))
    ctrl.ensureFullPhoto(1, 10, pending(300))
    await wait(5)
    expect(downloads).toEqual([{ ids: [300], priority: 24 }])

    ctrl.handleFileUpdate(completed(300, 'C:\\files\\full.jpg'))
    expect(messages.value[1][0].photoFullUrl).toBe(
      'http://127.0.0.1:7777/tdmedia/?path=' + encodeURIComponent('C:\\files\\full.jpg')
    )

    messages.value[1] = [{ id: 11 }]
    ctrl.ensureFullPhoto(1, 11, pending(300))
    expect(messages.value[1][0].photoFullUrl).toContain('/tdmedia/')
    expect(downloads).toHaveLength(1)
  })

  test('handleFileUpdate delivers completed photo urls to registered messages', async () => {
    const { ctrl, messages } = await makeController()
    messages.value[1] = [{ id: 10 }]
    ctrl.trackMessagePhoto(1, 10, pending(400))
    ctrl.handleFileUpdate({ id: 400, local: { is_downloading_completed: false, path: '' } })
    expect(messages.value[1][0].photoUrl).toBeUndefined()

    ctrl.handleFileUpdate(completed(400, 'C:\\files\\photo.jpg'))
    expect(messages.value[1][0].photoUrl).toContain('/tdmedia/')
    expect(ctrl.getCachedMedia(400)).toContain('/tdmedia/')
  })
})

describe('media: avatars, gifts and attachments', () => {
  test('ensureAvatar resolves completed files immediately and downloads pending ones', async () => {
    const { ctrl, chats, profiles } = await makeController()
    chats.value[1] = { id: 1, privateUserId: 50 }
    profiles.value[50] = { id: 50, avatarUrl: '' }

    ctrl.ensureAvatar(1, completed(500, 'C:\\db\\profile_photos\\a.jpg'))
    expect(chats.value[1].avatarUrl).toContain('/tdmedia/')
    expect(profiles.value[50].avatarUrl).toContain('/tdmedia/')

    ctrl.ensureAvatar(2, pending(501))
    await wait(5)
    expect(downloads).toEqual([{ ids: [501], priority: 8 }])

    chats.value[2] = { id: 2 }
    ctrl.handleFileUpdate(completed(501, 'C:\\db\\profile_photos\\b.jpg'))
    expect(chats.value[2].avatarUrl).toContain('/tdmedia/')
  })

  test('ensureUserAvatar sets user avatars and profile avatars', async () => {
    const { ctrl, profiles, userAvatars } = await makeController()
    profiles.value[7] = { id: 7, avatarUrl: '' }
    ctrl.ensureUserAvatar(7, completed(600, 'C:\\db\\profile_photos\\u.jpg'))
    expect(userAvatars.value[7]).toContain('/tdmedia/')
    expect(profiles.value[7].avatarUrl).toContain('/tdmedia/')

    ctrl.ensureUserAvatar(8, pending(601))
    await wait(5)
    expect(downloads).toEqual([{ ids: [601], priority: 8 }])
    ctrl.handleFileUpdate(completed(601, 'C:\\db\\profile_photos\\v.jpg'))
    expect(userAvatars.value[8]).toContain('/tdmedia/')
  })

  test('ensureGiftImage dedupes pending requests and stores the url on completion', async () => {
    const { ctrl, giftImages } = await makeController()
    ctrl.ensureGiftImage(pending(700))
    ctrl.ensureGiftImage(pending(700))
    await wait(5)
    expect(downloads).toEqual([{ ids: [700], priority: 4 }])

    ctrl.handleFileUpdate(completed(700, 'C:\\files\\gift.tgs'))
    expect(giftImages.value[700]).toContain('/tdmedia/')
    expect(ctrl.getCachedMedia(700)).toContain('/tdmedia/')
  })

  test('ensureFileField tracks voice/sticker files and fills the field on completion', async () => {
    const { ctrl, messages } = await makeController()
    messages.value[3] = [{ id: 1 }]

    expect(ctrl.trackFileField(3, 1, pending(800), 'voiceUrl')).toBe(true)
    expect(ctrl.trackFileField(3, 1, completed(801, 'C:\\files\\voice.ogg'), 'stickerUrl')).toBe(false)
    expect(messages.value[3][0].stickerUrl).toContain('/tdmedia/')

    ctrl.ensureFileField(3, 1, pending(800), 'voiceUrl')
    await wait(5)
    expect(downloads).toEqual([{ ids: [800], priority: 24 }])
    ctrl.handleFileUpdate(completed(800, 'C:\\files\\voice.ogg'))
    expect(messages.value[3][0].voiceUrl).toContain('/tdmedia/')
  })
})

describe('media: video notes', () => {
  test('uses a cached video immediately without downloading', async () => {
    const { ctrl, messages } = await makeController()
    messages.value[1] = [{ id: 10 }]
    ctrl.cacheMedia(900, 'http://127.0.0.1:7777/tdmedia/?path=cached')

    ctrl.loadVideoNote(1, 10, pending(900))
    expect(messages.value[1][0]).toMatchObject({
      videoUrl: 'http://127.0.0.1:7777/tdmedia/?path=cached',
      videoLoading: false,
      videoError: false,
      videoProgress: 100,
    })
    expect(downloads).toEqual([])
  })

  test('downloads with top priority, reports progress and completes', async () => {
    const { ctrl, messages } = await makeController()
    messages.value[1] = [{ id: 10 }]

    ctrl.loadVideoNote(1, 10, { id: 901, size: 200, local: { is_downloading_completed: false } })
    expect(messages.value[1][0]).toMatchObject({ videoLoading: true, videoProgress: 0 })
    await wait(5)
    expect(downloads).toEqual([{ ids: [901], priority: 32 }])

    ctrl.handleFileUpdate({
      id: 901,
      size: 200,
      local: { is_downloading_completed: false, downloaded_size: 50 },
    })
    expect(messages.value[1][0]).toMatchObject({ videoLoading: true, videoProgress: 25 })

    // Same percent inside the throttle window is ignored.
    ctrl.handleFileUpdate({
      id: 901,
      size: 200,
      local: { is_downloading_completed: false, downloaded_size: 50 },
    })
    expect(messages.value[1][0].videoProgress).toBe(25)

    await wait(110)
    ctrl.handleFileUpdate({
      id: 901,
      size: 200,
      local: { is_downloading_completed: false, downloaded_size: 150 },
    })
    expect(messages.value[1][0].videoProgress).toBe(75)

    ctrl.handleFileUpdate(completed(901, 'C:\\files\\note.mp4'))
    expect(messages.value[1][0]).toMatchObject({
      videoLoading: false,
      videoError: false,
      videoProgress: 100,
    })
    expect(messages.value[1][0].videoUrl).toContain('/tdmedia/')
  })

  test('keeps an already downloaded video note url', async () => {
    const { ctrl, messages } = await makeController()
    messages.value[1] = [{ id: 10 }]
    ctrl.loadVideoNote(1, 10, completed(902, 'C:\\files\\note.mp4'))
    expect(messages.value[1][0].videoUrl).toContain('/tdmedia/')
    expect(downloads).toEqual([])
  })
})

describe('media: clear', () => {
  test('clear resets cache, refs and download priorities', async () => {
    const { ctrl, messages } = await makeController()
    messages.value[1] = [{ id: 10 }]
    ctrl.ensureMessagePhoto(1, 10, pending(1000))
    await wait(5)
    expect(downloads).toHaveLength(1)

    ctrl.clear()
    expect(ctrl.getCachedMedia(1000)).toBeUndefined()

    ctrl.ensureMessagePhoto(1, 10, pending(1000))
    await wait(5)
    expect(downloads).toHaveLength(2)
  })

  test('clear cancels queued downloads that have not been flushed yet', async () => {
    const { ctrl } = await makeController()
    ctrl.requestFileDownload(1100, 16)
    ctrl.clear()
    await wait(5)
    expect(downloads).toEqual([])
  })
})
