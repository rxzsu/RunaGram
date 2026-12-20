import { beforeAll, describe, expect, mock, test } from 'bun:test'
import { createPinia, setActivePinia } from 'pinia'
import { watchEffect } from 'vue'

let eventHandler: ((ev: { data: unknown }) => void) | null = null
const sentRequests: any[] = []

mock.module('@wailsio/runtime', () => ({
  Events: {
    On: (name: string, cb: (ev: { data: unknown }) => void) => {
      if (name === 'tdlib:update') eventHandler = cb
    },
  },
  Call: { ByID: async () => undefined },
  CancellablePromise: class {},
}))

mock.module('../../bindings/teleggo', () => ({
  TeleggoService: {
    HasCredentials: async () => false,
    Start: async () => undefined,
    SendRaw: async (raw: string) => {
      sentRequests.push(JSON.parse(raw))
    },
    DownloadFiles: async (ids: number[] | null, priority: number) => {
      for (const id of ids ?? []) {
        sentRequests.push({ '@type': 'downloadFile', file_id: id, priority, offset: 0, limit: 0, synchronous: false })
      }
    },
    ReadLocalFileDataURL: async () => '',
  },
}))

mock.module('../tdlib/api', () => ({
  tdlib: new Proxy(
    {},
    {
      get: (_target, prop: string) => async (params: any) => {
        sentRequests.push({ '@type': prop, ...(params ?? {}) })
        return undefined
      },
    }
  ),
}))

let useTelegramStore: typeof import('./telegram').useTelegramStore

beforeAll(async () => {
  ;({ useTelegramStore } = await import('./telegram'))
})

function chat(id: number, title: string, extra: Record<string, any> = {}) {
  return {
    '@type': 'chat',
    id,
    title,
    chat_lists: [],
    positions: [],
    type: { '@type': 'chatTypePrivate', user_id: 1000 + id },
    permissions: { can_send_basic_messages: true },
    ...extra,
  }
}

function flushBatch(updates: any[]) {
  eventHandler?.({ data: JSON.stringify(updates) })
}

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms))

describe('chat list membership', () => {
  test('archived chats and chats outside all lists never leak into main', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    expect(eventHandler).not.toBeNull()

    flushBatch([
      // updateNewChat always arrives with empty chat_lists/positions in TDLib 1.8.72
      { '@type': 'updateNewChat', chat: chat(1, 'Main chat') },
      { '@type': 'updateNewChat', chat: chat(2, 'Archived bot') },
      { '@type': 'updateNewChat', chat: chat(3, 'Обсуждалка') },
      { '@type': 'updateNewChat', chat: chat(4, 'Removed from main') },
      // Membership arrives separately
      { '@type': 'updateChatAddedToList', chat_id: 1, chat_list: { '@type': 'chatListMain' } },
      {
        '@type': 'updateChatPosition',
        chat_id: 1,
        position: { list: { '@type': 'chatListMain' }, order: '10', is_pinned: false },
      },
      { '@type': 'updateChatAddedToList', chat_id: 2, chat_list: { '@type': 'chatListArchive' } },
      {
        '@type': 'updateChatPosition',
        chat_id: 2,
        position: { list: { '@type': 'chatListArchive' }, order: '20', is_pinned: false },
      },
      // Stale Main position for an archived chat must only affect ordering
      {
        '@type': 'updateChatLastMessage',
        chat_id: 2,
        last_message: null,
        positions: [
          { list: { '@type': 'chatListArchive' }, order: '20', is_pinned: false },
          { list: { '@type': 'chatListMain' }, order: '999', is_pinned: true },
        ],
      },
      { '@type': 'updateChatAddedToList', chat_id: 4, chat_list: { '@type': 'chatListMain' } },
      { '@type': 'updateChatRemovedFromList', chat_id: 4, chat_list: { '@type': 'chatListMain' } },
    ])
    await wait(120)

    expect(tg.sortedChats.map((c) => c.id)).toEqual([1])
    expect(tg.archivedChats.map((c) => c.id)).toEqual([2])
    expect(tg.allChats.map((c) => c.id).sort()).toEqual([1, 2])
    expect(tg.chats[3].inMainList).toBe(false)
    expect(tg.chats[3].inArchiveList).toBe(false)
    expect(tg.chats[4].inMainList).toBe(false)
    expect(tg.chats[2].isArchived).toBe(true)
    expect(tg.chats[2].isPinned).toBe(false)

    // Right-click "В архив" on a main chat
    await tg.toggleArchive(1)
    expect(sentRequests.some((r) => r['@type'] === 'addChatToList' && r.chat_id === 1 && r.chat_list['@type'] === 'chatListArchive')).toBe(true)
    expect(tg.sortedChats).toEqual([])
    expect(tg.archivedChats.map((c) => c.id).sort()).toEqual([1, 2])

    // Right-click "Вернуть из архива" on an archived chat
    await tg.toggleArchive(2)
    expect(sentRequests.some((r) => r['@type'] === 'addChatToList' && r.chat_id === 2 && r.chat_list['@type'] === 'chatListMain')).toBe(true)
    expect(tg.sortedChats.map((c) => c.id)).toEqual([2])
    expect(tg.archivedChats.map((c) => c.id)).toEqual([1])
  })
})

describe('gifts in store', () => {
  const regular = {
    '@type': 'gift',
    id: '5992502615223568003',
    star_count: 25,
    sticker: { emoji: '🎁', thumbnail: { file: { id: 77 } } },
  }
  const auction = {
    '@type': 'gift',
    id: '5992502615223568004',
    star_count: 100,
    auction_info: { start_star_count: 100 },
    sticker: { emoji: '💎' },
  }
  const upgradable = {
    '@type': 'gift',
    id: '5992502615223568005',
    star_count: 50,
    upgrade_star_count: 25,
    upgrade_variant_count: 4,
    sticker: { emoji: '🐻' },
  }
  const limited = {
    '@type': 'gift',
    id: '5992502615223568006',
    star_count: 150,
    overall_limits: { '@type': 'giftPurchaseLimits', total_count: 500000, remaining_count: 0 },
    sticker: { emoji: '🌟' },
  }

  test('catalog hides NFT-like and limited gifts and keeps int64 ids as strings', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()

    flushBatch([
      {
        '@type': 'availableGifts',
        gifts: [
          { '@type': 'availableGift', gift: regular, title: 'Heart' },
          { '@type': 'availableGift', gift: auction, title: 'Auction' },
          { '@type': 'availableGift', gift: upgradable, title: 'Limited' },
          { '@type': 'availableGift', gift: limited, title: 'Limited edition' },
        ],
      },
    ])
    await wait(80)

    expect(tg.availableGifts.map((g) => g.id)).toEqual(['5992502615223568003'])
  })

  test('profile gifts render for other users even with empty received_gift_id', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()

    tg.openUserProfile(555)
    flushBatch([
      {
        '@type': 'userFullInfo',
        personal_photo: null,
        photo: null,
        public_photo: null,
        bio: { text: 'hi' },
        gift_count: 2,
        group_in_common_count: 0,
      },
      {
        '@type': 'receivedGifts',
        total_count: 2,
        gifts: [
          {
            '@type': 'receivedGift',
            received_gift_id: '',
            sender_id: { '@type': 'messageSenderUser', user_id: 9 },
            date: 1700000000,
            gift: { '@type': 'sentGiftRegular', gift: regular },
            text: { '@type': 'formattedText', text: 'Happy!' },
          },
          {
            '@type': 'receivedGift',
            received_gift_id: '',
            sender_id: { '@type': 'messageSenderUser', user_id: 9 },
            date: 1700000001,
            gift: { '@type': 'sentGiftRegular', gift: upgradable },
            text: { '@type': 'formattedText', text: '' },
          },
        ],
      },
    ])
    await wait(100)

    expect(tg.profile?.giftCount).toBe(2)
    expect(tg.profileGifts.length).toBe(2)
    expect(tg.profileGifts[0].emoji).toBe('🎁')
    expect(tg.profileGifts[0].id).toBeTruthy()
    expect(tg.profileGifts[0].text).toBe('Happy!')
    expect(tg.profileGifts[0].senderUserId).toBe(9)
    expect(tg.profileGifts[0].thumbFileId).toBe(77)
  })
})


describe('chat actions', () => {
  test('pin, mute, mark unread and delete update state and send TDLib requests', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0

    flushBatch([
      { '@type': 'updateNewChat', chat: chat(10, 'Main chat') },
      { '@type': 'updateChatAddedToList', chat_id: 10, chat_list: { '@type': 'chatListMain' } },
      {
        '@type': 'updateChatPosition',
        chat_id: 10,
        position: { list: { '@type': 'chatListMain' }, order: '10', is_pinned: false },
      },
    ])
    await wait(100)

    await tg.toggleChatPin(10)
    expect(tg.chats[10].isPinned).toBe(true)
    expect(sentRequests.some((r) => r['@type'] === 'toggleChatIsPinned' && r.is_pinned === true && r.chat_id === 10)).toBe(true)
    await tg.toggleChatPin(10)
    expect(tg.chats[10].isPinned).toBe(false)

    await tg.toggleMute(10)
    expect(tg.chats[10].isMuted).toBe(true)
    const muteReq = sentRequests.find((r) => r['@type'] === 'setChatNotificationSettings')
    expect(muteReq.notification_settings.mute_for).toBeGreaterThan(0)
    expect(muteReq.notification_settings.use_default_sound).toBe(true)
    await tg.toggleMute(10)
    expect(tg.chats[10].isMuted).toBe(false)

    await tg.toggleChatUnread(10)
    expect(tg.chats[10].isMarkedAsUnread).toBe(true)
    expect(sentRequests.some((r) => r['@type'] === 'toggleChatIsMarkedAsUnread' && r.is_marked_as_unread === true)).toBe(true)

    await tg.deleteChat(10)
    expect(tg.chats[10]).toBeUndefined()
    expect(tg.sortedChats).toEqual([])
    expect(sentRequests.some((r) => r['@type'] === 'deleteChatHistory' && r.chat_id === 10 && r.remove_from_chat_list === true)).toBe(true)
  })
})

test('gift sender profile and avatar are requested for gift modal', async () => {
  setActivePinia(createPinia())
  const tg = useTelegramStore()
  await tg.init()

  const regular = {
    '@type': 'gift',
    id: '5992502615223568003',
    star_count: 25,
    sticker: { emoji: '🎁', thumbnail: { file: { id: 77 } } },
  }
  tg.openUserProfile(777)
  flushBatch([
    {
      '@type': 'receivedGifts',
      total_count: 1,
      gifts: [
        {
          '@type': 'receivedGift',
          received_gift_id: '',
          sender_id: { '@type': 'messageSenderUser', user_id: 9 },
          date: 1700000000,
          gift: { '@type': 'sentGiftRegular', gift: regular },
          text: { '@type': 'formattedText', text: '' },
        },
      ],
    },
    {
      '@type': 'user',
      id: 9,
      first_name: 'Аня',
      last_name: '',
      type: { '@type': 'userTypeRegular' },
      profile_photo: { small: { id: 555, local: { is_downloading_completed: false } } },
      status: { '@type': 'userStatusRecently' },
    },
  ])
  await wait(100)

  expect(tg.profileGifts.length).toBe(1)
  expect(tg.profiles[9]).toBeTruthy()
  expect(tg.profiles[9].name).toBe('Аня')
  expect(tg.profiles[9].photoFileId).toBe(555)
  expect(sentRequests.some((r) => r['@type'] === 'getUser' && r.user_id === 9)).toBe(true)
  expect(sentRequests.some((r) => r['@type'] === 'downloadFile' && r.file_id === 555)).toBe(true)
})

describe('media urls and video notes', () => {
  test('downloaded chat avatar is exposed as a local media url without base64 ipc', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()

    flushBatch([
      {
        '@type': 'updateNewChat',
        chat: chat(21, 'Avatar chat', {
          photo: {
            small: {
              id: 901,
              local: { is_downloading_completed: true, path: 'C:\\td\\photos\\901.jpg' },
            },
          },
        }),
      },
      { '@type': 'updateChatAddedToList', chat_id: 21, chat_list: { '@type': 'chatListMain' } },
    ])
    await wait(80)

    tg.ensureChatAvatar(21)
    expect(tg.chats[21].avatarUrl).toContain('/tdmedia/?path=')
    expect(tg.chats[21].avatarUrl).not.toContain('data:')
  })

  test('round video note downloads with top priority and switches to the video url', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0

    flushBatch([
      { '@type': 'updateNewChat', chat: chat(31, 'Notes') },
      { '@type': 'updateChatAddedToList', chat_id: 31, chat_list: { '@type': 'chatListMain' } },
    ])
    await wait(60)
    await tg.selectChat(31)

    flushBatch([
      {
        '@type': 'messages',
        total_count: 1,
        messages: [
          {
            '@type': 'message',
            id: 5,
            chat_id: 31,
            date: 1700000000,
            is_outgoing: false,
            sender_id: { '@type': 'messageSenderUser', user_id: 1 },
            content: {
              '@type': 'messageVideoNote',
              video_note: {
                '@type': 'videoNote',
                duration: 12,
                length: 400,
                video: { '@type': 'file', id: 880, local: { is_downloading_completed: false } },
                thumbnail: {
                  file: {
                    id: 881,
                    local: { is_downloading_completed: true, path: 'C:\\td\\thumb.jpg' },
                  },
                },
              },
            },
          },
        ],
      },
    ])
    await wait(80)

    const msg = tg.activeMessages.find((m) => m.id === 5)
    expect(msg?.isVideoNote).toBe(true)
    expect(msg?.videoUrl).toBeUndefined()

    tg.openVideoNote(msg!)
    await wait(20)
    expect(
      sentRequests.some((r) => r['@type'] === 'downloadFile' && r.file_id === 880 && r.priority === 32)
    ).toBe(true)
    expect(msg?.videoLoading).toBe(true)

    flushBatch([
      {
        '@type': 'updateFile',
        file: {
          id: 880,
          size: 100,
          local: {
            is_downloading_completed: true,
            path: 'C:\\td\\videos\\880.mp4',
            downloaded_size: 100,
          },
        },
      },
    ])
    await wait(80)
    expect(msg?.videoUrl).toContain('/tdmedia/?path=')
    expect(msg?.videoLoading).toBe(false)
  })

  test('already downloaded video note is mapped with a video url right away', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()

    flushBatch([
      { '@type': 'updateNewChat', chat: chat(32, 'Cached notes') },
      { '@type': 'updateChatAddedToList', chat_id: 32, chat_list: { '@type': 'chatListMain' } },
    ])
    await wait(60)
    await tg.selectChat(32)
    flushBatch([
      {
        '@type': 'messages',
        total_count: 1,
        messages: [
          {
            '@type': 'message',
            id: 6,
            chat_id: 32,
            date: 1700000001,
            is_outgoing: false,
            sender_id: { '@type': 'messageSenderUser', user_id: 1 },
            content: {
              '@type': 'messageVideoNote',
              video_note: {
                '@type': 'videoNote',
                duration: 9,
                length: 400,
                video: {
                  '@type': 'file',
                  id: 990,
                  local: { is_downloading_completed: true, path: 'C:\\td\\videos\\990.mp4' },
                },
              },
            },
          },
        ],
      },
    ])
    await wait(80)
    const msg = tg.activeMessages.find((m) => m.id === 6)
    expect(msg?.videoUrl).toContain('/tdmedia/?path=')
  })

  test('normal videos map the playable file lazily and download on preview', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0

    flushBatch([
      { '@type': 'updateNewChat', chat: chat(33, 'Clips') },
      { '@type': 'updateChatAddedToList', chat_id: 33, chat_list: { '@type': 'chatListMain' } },
    ])
    await wait(40)
    await tg.selectChat(33)

    flushBatch([
      {
        '@type': 'messages',
        total_count: 2,
        messages: [
          {
            '@type': 'message',
            id: 70,
            chat_id: 33,
            date: 1700000002,
            is_outgoing: false,
            sender_id: { '@type': 'messageSenderUser', user_id: 1 },
            content: {
              '@type': 'messageVideo',
              caption: { '@type': 'formattedText', text: 'Мой клип', entities: [] },
              video: {
                duration: 12,
                width: 640,
                height: 360,
                video: {
                  '@type': 'file',
                  id: 1910,
                  size: 1000,
                  local: { is_downloading_completed: false },
                },
                thumbnail: {
                  file: { '@type': 'file', id: 1911, local: { is_downloading_completed: false } },
                },
              },
            },
          },
          {
            '@type': 'message',
            id: 71,
            chat_id: 33,
            date: 1700000001,
            is_outgoing: false,
            sender_id: { '@type': 'messageSenderUser', user_id: 1 },
            content: {
              '@type': 'messageVideo',
              video: {
                video: { file: { '@type': 'file', id: 1912, local: { is_downloading_completed: false } } },
              },
            },
          },
        ],
      },
    ])
    await wait(80)

    const video = tg.activeMessages.find((m) => m.id === 70)!
    expect(video.isVideo).toBe(true)
    expect(video.text).toBe('Мой клип')
    expect(video.videoFile?.id).toBe(1910)
    expect(video.videoUrl).toBeUndefined()
    expect(video.photoFileId).toBe(1911)
    expect(sentRequests.some((r) => r['@type'] === 'downloadFile' && r.file_id === 1910)).toBe(false)

    const legacy = tg.activeMessages.find((m) => m.id === 71)!
    expect(legacy.videoFile?.id).toBe(1912)

    tg.openVideoNote(video)
    await wait(20)
    expect(
      sentRequests.some((r) => r['@type'] === 'downloadFile' && r.file_id === 1910 && r.priority === 32)
    ).toBe(true)
    expect(video.videoLoading).toBe(true)

    flushBatch([
      {
        '@type': 'updateFile',
        file: {
          id: 1910,
          size: 1000,
          local: {
            is_downloading_completed: true,
            path: 'C:\\td\\videos\\1910.mp4',
            downloaded_size: 1000,
          },
        },
      },
    ])
    await wait(60)
    expect(video.videoUrl).toContain('/tdmedia/?path=')
    expect(video.videoLoading).toBe(false)
  })
})

describe('history loading lifecycle', () => {
  test('error with @extra releases loading and allows a retry', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0

    flushBatch([
      { '@type': 'updateNewChat', chat: chat(50, 'History chat') },
      { '@type': 'updateChatAddedToList', chat_id: 50, chat_list: { '@type': 'chatListMain' } },
    ])
    await wait(60)
    await tg.selectChat(50)
    await wait(30)

    expect(tg.activeHistoryLoading).toBe(true)
    const first = sentRequests.filter((r) => r['@type'] === 'getChatHistory' && r.chat_id === 50)
    expect(first.length).toBe(1)
    expect(first[0]['@extra']).toBe('history:50')

    flushBatch([
      { '@type': 'error', code: 500, message: 'Network down', '@extra': 'history:50' },
    ])
    await wait(60)
    expect(tg.activeHistoryLoading).toBe(false)

    // A failed request must not be remembered as loaded, otherwise the pane
    // would stay empty forever after a transient error.
    await tg.selectChat(50)
    await wait(30)
    const retries = sentRequests.filter((r) => r['@type'] === 'getChatHistory' && r.chat_id === 50)
    expect(retries.length).toBe(2)
    expect(tg.activeHistoryLoading).toBe(true)

    flushBatch([
      {
        '@type': 'messages',
        total_count: 1,
        '@extra': 'history:50',
        messages: [
          {
            '@type': 'message',
            id: 77,
            chat_id: 50,
            date: 1700000010,
            is_outgoing: true,
            sender_id: { '@type': 'messageSenderUser', user_id: 1 },
            content: { '@type': 'messageText', text: { '@type': 'formattedText', text: 'Привет', entities: [] } },
          },
        ],
      },
    ])
    await wait(60)
    expect(tg.activeHistoryLoading).toBe(false)
    expect(tg.activeMessages.map((m) => m.id)).toContain(77)
  })

  test('empty history response clears loading and shows no duplicate page request', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0

    flushBatch([
      { '@type': 'updateNewChat', chat: chat(51, 'Empty chat') },
      { '@type': 'updateChatAddedToList', chat_id: 51, chat_list: { '@type': 'chatListMain' } },
    ])
    await wait(60)
    await tg.selectChat(51)
    await wait(30)
    expect(tg.activeHistoryLoading).toBe(true)

    flushBatch([{ '@type': 'messages', total_count: 0, messages: [], '@extra': 'history:51' }])
    await wait(60)
    expect(tg.activeHistoryLoading).toBe(false)

    await tg.selectChat(51)
    await wait(30)
    const requests = sentRequests.filter((r) => r['@type'] === 'getChatHistory' && r.chat_id === 51)
    expect(requests.length).toBe(1)
  })
})

describe('photo preview', () => {
  test('preview downloads the original and upgrades the viewer url', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0

    flushBatch([
      { '@type': 'updateNewChat', chat: chat(60, 'Photos') },
      { '@type': 'updateChatAddedToList', chat_id: 60, chat_list: { '@type': 'chatListMain' } },
    ])
    await wait(60)
    await tg.selectChat(60)
    sentRequests.length = 0
    flushBatch([
      {
        '@type': 'messages',
        total_count: 1,
        messages: [
          {
            '@type': 'message',
            id: 90,
            chat_id: 60,
            date: 1700000020,
            is_outgoing: false,
            sender_id: { '@type': 'messageSenderUser', user_id: 1 },
            content: {
              '@type': 'messagePhoto',
              has_spoiler: true,
              photo: {
                sizes: [
                  { width: 640, height: 480, photo: { '@type': 'file', id: 601 } },
                  { width: 2400, height: 1800, photo: { '@type': 'file', id: 602 } },
                ],
                minithumbnail: { data: 'AAA=' },
              },
            },
          },
        ],
      },
    ])
    await wait(80)
    const msg = tg.activeMessages.find((m) => m.id === 90)!
    expect(msg.photoFileId).toBe(601)
    expect(msg.photoWidth).toBe(640)
    expect(msg.photoHeight).toBe(480)
    expect(msg.photoFullFile?.id).toBe(602)
    expect(msg.hasSpoiler).toBe(true)

    tg.openPhotoPreview(msg)
    await wait(30)
    expect(
      sentRequests.some((r) => r['@type'] === 'downloadFile' && r.file_id === 602 && r.priority === 24)
    ).toBe(true)

    flushBatch([
      {
        '@type': 'updateFile',
        file: {
          '@type': 'file',
          id: 602,
          local: { is_downloading_completed: true, path: 'C:\\td\\photos\\original.jpg' },
        },
      },
    ])
    await wait(50)
    expect(msg.photoFullUrl).toContain('/tdmedia/?path=')
  })
})

describe('lazy media loading', () => {
  test('history photos are not downloaded until they become visible', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0

    flushBatch([
      { '@type': 'updateNewChat', chat: chat(41, 'Photos') },
      { '@type': 'updateChatAddedToList', chat_id: 41, chat_list: { '@type': 'chatListMain' } },
    ])
    await wait(40)
    await tg.selectChat(41)

    flushBatch([
      {
        '@type': 'messages',
        total_count: 1,
        messages: [
          {
            '@type': 'message',
            id: 7,
            chat_id: 41,
            date: 1700000000,
            is_outgoing: false,
            sender_id: { '@type': 'messageSenderUser', user_id: 1 },
            content: {
              '@type': 'messagePhoto',
              photo: {
                sizes: [{ width: 640, height: 480, photo: { '@type': 'file', id: 701 } }],
                minithumbnail: { data: 'AAA=' },
              },
            },
          },
        ],
      },
    ])
    await wait(60)
    const msg = tg.activeMessages.find((m) => m.id === 7)!
    expect(msg.photoFileId).toBe(701)
    expect(sentRequests.some((r) => r['@type'] === 'downloadFile' && r.file_id === 701)).toBe(false)

    tg.loadMessagePhoto(msg)
    await wait(20)
    expect(
      sentRequests.some((r) => r['@type'] === 'downloadFile' && r.file_id === 701 && r.priority === 32)
    ).toBe(true)
  })

  test('video thumbnails and GIFs wait for visibility instead of downloading eagerly', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0

    flushBatch([
      { '@type': 'updateNewChat', chat: chat(42, 'Videos') },
      { '@type': 'updateChatAddedToList', chat_id: 42, chat_list: { '@type': 'chatListMain' } },
    ])
    await wait(40)
    await tg.selectChat(42)

    flushBatch([
      {
        '@type': 'messages',
        total_count: 2,
        messages: [
          {
            '@type': 'message',
            id: 8,
            chat_id: 42,
            date: 1700000000,
            is_outgoing: false,
            sender_id: { '@type': 'messageSenderUser', user_id: 1 },
            content: {
              '@type': 'messageVideo',
              video: {
                width: 640,
                height: 360,
                thumbnail: { file: { '@type': 'file', id: 801, local: { is_downloading_completed: false } } },
                video: { '@type': 'file', id: 802, local: { is_downloading_completed: false } },
              },
            },
          },
          {
            '@type': 'message',
            id: 9,
            chat_id: 42,
            date: 1700000001,
            is_outgoing: false,
            sender_id: { '@type': 'messageSenderUser', user_id: 1 },
            content: {
              '@type': 'messageAnimation',
              animation: {
                minithumbnail: { data: 'AAA=' },
                animation: { '@type': 'file', id: 803, local: { is_downloading_completed: false } },
              },
            },
          },
        ],
      },
    ])
    await wait(80)

    const video = tg.activeMessages.find((m) => m.id === 8)!
    const gif = tg.activeMessages.find((m) => m.id === 9)!
    expect(video.photoFileId).toBe(801)
    expect(sentRequests.some((r) => r['@type'] === 'downloadFile' && r.file_id === 801)).toBe(false)
    expect(sentRequests.some((r) => r['@type'] === 'downloadFile' && r.file_id === 803)).toBe(false)

    tg.loadMessagePhoto(video)
    tg.loadMessageAnimation(gif)
    await wait(20)
    expect(
      sentRequests.some((r) => r['@type'] === 'downloadFile' && r.file_id === 801 && r.priority === 32)
    ).toBe(true)
    expect(
      sentRequests.some((r) => r['@type'] === 'downloadFile' && r.file_id === 803 && r.priority === 32)
    ).toBe(true)
  })

  test('video progress updates are throttled to avoid re-rendering on every chunk', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0

    flushBatch([
      { '@type': 'updateNewChat', chat: chat(43, 'Notes') },
      { '@type': 'updateChatAddedToList', chat_id: 43, chat_list: { '@type': 'chatListMain' } },
    ])
    await wait(40)
    await tg.selectChat(43)

    flushBatch([
      {
        '@type': 'messages',
        total_count: 1,
        messages: [
          {
            '@type': 'message',
            id: 10,
            chat_id: 43,
            date: 1700000000,
            is_outgoing: false,
            sender_id: { '@type': 'messageSenderUser', user_id: 1 },
            content: {
              '@type': 'messageVideoNote',
              video_note: {
                duration: 5,
                length: 240,
                video: { '@type': 'file', id: 880, local: { is_downloading_completed: false } },
              },
            },
          },
        ],
      },
    ])
    await wait(60)
    const msg = tg.activeMessages.find((m) => m.id === 10)!
    tg.openVideoNote(msg)
    await wait(20)

    const progress = (size: number, done: number) =>
      flushBatch([
        { '@type': 'updateFile', file: { '@type': 'file', id: 880, size, local: { is_downloading_completed: false, downloaded_size: done } } },
      ])

    progress(100, 10)
    await wait(20)
    expect(msg.videoProgress).toBe(10)

    progress(100, 20)
    await wait(20)
    expect(msg.videoProgress).toBe(10)

    flushBatch([
      {
        '@type': 'updateFile',
        file: {
          '@type': 'file',
          id: 880,
          size: 100,
          local: { is_downloading_completed: true, path: 'C://td//videos//880.mp4', downloaded_size: 100 },
        },
      },
    ])
    await wait(20)
    expect(msg.videoProgress).toBe(100)
    expect(msg.videoUrl).toContain('/tdmedia/?path=')
  })
})

function textMessage(chatId: number, id: number, text: string, isPinned = true) {
  return {
    '@type': 'message',
    id,
    chat_id: chatId,
    date: 1700000000 + id,
    is_outgoing: false,
    is_pinned: isPinned,
    sender_id: { '@type': 'messageSenderUser', user_id: 1 },
    content: { '@type': 'messageText', text: { '@type': 'formattedText', text, entities: [] } },
  }
}

describe('pinned message archive', () => {
  test('loads every pinned message across pages without duplicates', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0

    flushBatch([
      { '@type': 'updateNewChat', chat: chat(45, 'Pinned chat') },
      { '@type': 'updateChatAddedToList', chat_id: 45, chat_list: { '@type': 'chatListMain' } },
    ])
    await wait(40)

    tg.loadPinnedMessages(45)
    expect(tg.pinnedMessagesLoading[45]).toBe(true)
    const first = sentRequests.find(
      (r) => r['@type'] === 'searchChatMessages' && r.filter?.['@type'] === 'searchMessagesFilterPinned'
    )
    expect(first).toBeTruthy()
    expect(first.chat_id).toBe(45)
    expect(first.topic_id).toBeNull()
    expect(first.sender_id).toBeNull()
    expect(first.from_message_id).toBe(0)
    const extra = first['@extra']
    expect(extra).toMatch(/^pinned-list:45:\d+$/)

    flushBatch([
      {
        '@type': 'foundChatMessages',
        total_count: 3,
        next_from_message_id: 15,
        '@extra': extra,
        messages: [textMessage(45, 30, 'Первое'), textMessage(45, 29, 'Второе')],
      },
    ])
    await wait(40)

    const pages = sentRequests.filter((r) => r['@type'] === 'searchChatMessages')
    expect(pages.length).toBe(2)
    expect(pages[1].from_message_id).toBe(15)
    expect(pages[1]['@extra']).toBe(extra)
    expect(tg.pinnedMessagesLoading[45]).toBe(true)

    flushBatch([
      {
        '@type': 'foundChatMessages',
        total_count: 3,
        next_from_message_id: 0,
        '@extra': extra,
        messages: [textMessage(45, 28, 'Третье'), textMessage(45, 29, 'Второе')],
      },
    ])
    await wait(40)

    expect(tg.pinnedMessagesLoading[45]).toBe(false)
    expect(tg.pinnedMessagesError[45]).toBe('')
    expect(tg.allPinnedMessages[45].map((item) => item.id)).toEqual([30, 29, 28])

    // Newly pinned messages join the cached archive, unpinning removes them.
    flushBatch([
      {
        '@type': 'updateNewMessage',
        message: textMessage(45, 31, 'Новое'),
      },
    ])
    await wait(20)
    expect(tg.allPinnedMessages[45].map((item) => item.id)).toEqual([31, 30, 29, 28])

    flushBatch([{ '@type': 'updateMessageIsPinned', chat_id: 45, message_id: 31, is_pinned: false }])
    await wait(20)
    expect(tg.allPinnedMessages[45].map((item) => item.id)).toEqual([30, 29, 28])
  })

  test('a pinned list error releases loading and allows retry', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0

    tg.loadPinnedMessages(46)
    const first = sentRequests.find((r) => r['@type'] === 'searchChatMessages')!
    const extra = first['@extra']
    expect(tg.pinnedMessagesLoading[46]).toBe(true)

    flushBatch([{ '@type': 'error', code: 500, message: 'Network down', '@extra': extra }])
    await wait(20)
    expect(tg.pinnedMessagesLoading[46]).toBe(false)
    expect(tg.pinnedMessagesError[46]).toBeTruthy()
    expect(tg.allPinnedMessages[46]).toEqual([])

    tg.loadPinnedMessages(46)
    expect(tg.pinnedMessagesLoading[46]).toBe(true)
    expect(tg.pinnedMessagesError[46]).toBe('')
    expect(sentRequests.filter((r) => r['@type'] === 'searchChatMessages').length).toBe(2)
  })

  test('unpinning the newest pinned message asks TDLib for the next one', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0

    flushBatch([{ ...textMessage(70, 5, 'Закреплённое'), '@extra': 'pinned:70' }])
    await wait(20)
    expect(tg.pinnedMessages[70]?.id).toBe(5)

    flushBatch([{ '@type': 'updateMessageIsPinned', chat_id: 70, message_id: 5, is_pinned: false }])
    await wait(20)
    const refresh = sentRequests.find(
      (r) => r['@type'] === 'getChatPinnedMessage' && r['@extra'] === 'pinned:70'
    )
    expect(refresh).toBeTruthy()

    // Nothing is pinned any more: TDLib answers 404 and the bar disappears.
    flushBatch([{ '@type': 'error', code: 404, message: 'Not Found', '@extra': 'pinned:70' }])
    await wait(20)
    expect(tg.pinnedMessages[70]).toBeNull()
  })
})

describe('jump to message', () => {
  async function openJumpChat() {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0
    flushBatch([
      { '@type': 'updateNewChat', chat: chat(61, 'Jump chat') },
      { '@type': 'updateChatAddedToList', chat_id: 61, chat_list: { '@type': 'chatListMain' } },
    ])
    await wait(40)
    await tg.selectChat(61)
    await wait(40)
    const history = sentRequests.find(
      (r) => r['@type'] === 'getChatHistory' && String(r['@extra'] || '').startsWith('history:')
    )!
    flushBatch([
      {
        '@type': 'messages',
        '@extra': history['@extra'],
        messages: [textMessage(61, 100, 'Новейшее', false), textMessage(61, 99, 'Последнее', false)],
      },
    ])
    await wait(40)
    sentRequests.length = 0
    return tg
  }

  test('loads a context window in one request and merges it in order', async () => {
    const tg = await openJumpChat()
    expect(tg.activeMessages.map((m) => m.id)).toEqual([99, 100])

    const promise = tg.loadHistoryAround(61, 50)
    const req = sentRequests.find((r) => r['@type'] === 'getChatHistory')!
    expect(req).toBeTruthy()
    expect(req.from_message_id).toBe(50)
    expect(req.offset).toBe(-20)
    expect(req.limit).toBe(40)
    expect(req['@extra']).toMatch(/^jump:61:\d+$/)

    flushBatch([
      {
        '@type': 'messages',
        '@extra': req['@extra'],
        messages: [
          textMessage(61, 49, 'Старше', false),
          textMessage(61, 50, 'Цель', false),
          textMessage(61, 51, 'Новее цели', false),
        ],
      },
    ])
    await expect(promise).resolves.toBe(true)
    await wait(20)
    expect(tg.activeMessages.map((m) => m.id)).toEqual([49, 50, 51, 99, 100])
  })

  test('resolves immediately without a request when the message is already loaded', async () => {
    const tg = await openJumpChat()
    await expect(tg.loadHistoryAround(61, 99)).resolves.toBe(true)
    expect(sentRequests.filter((r) => r['@type'] === 'getChatHistory').length).toBe(0)
  })

  test('resolves false when TDLib rejects the request', async () => {
    const tg = await openJumpChat()
    const promise = tg.loadHistoryAround(61, 40)
    const req = sentRequests.find((r) => r['@type'] === 'getChatHistory')!
    flushBatch([{ '@type': 'error', code: 400, message: 'Message not found', '@extra': req['@extra'] }])
    await expect(promise).resolves.toBe(false)
  })
})

describe('custom emoji', () => {
  test('inline custom emoji requests stickers and exposes the downloaded file', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0

    const emojiText = 'hi 😀'
    flushBatch([
      { '@type': 'updateNewChat', chat: chat(51, 'Emoji chat') },
      { '@type': 'updateChatAddedToList', chat_id: 51, chat_list: { '@type': 'chatListMain' } },
      {
        '@type': 'updateNewMessage',
        message: {
          ...textMessage(51, 1, emojiText, false),
          content: {
            '@type': 'messageText',
            text: {
              '@type': 'formattedText',
              text: emojiText,
              entities: [
                {
                  offset: 3,
                  length: 2,
                  type: { '@type': 'textEntityTypeCustomEmoji', custom_emoji_id: '9001' },
                },
              ],
            },
          },
        },
      },
    ])
    await wait(60)
    await tg.selectChat(51)
    await wait(40)

    const req = sentRequests.find((r) => r['@type'] === 'getCustomEmojiStickers')
    expect(req).toBeTruthy()
    expect(req.custom_emoji_ids).toEqual(['9001'])
    expect(req['@extra']).toBe('custom-emoji')

    const msg = tg.activeMessages.find((m) => m.id === 1)!
    expect(msg.html).toContain('data-emoji-id="9001"')
    expect(tg.customEmojiAssets['9001']).toBeUndefined()

    flushBatch([
      {
        '@type': 'stickers',
        '@extra': 'custom-emoji',
        stickers: [
          {
            '@type': 'sticker',
            id: '9001',
            format: { '@type': 'stickerFormatTgs' },
            full_type: { '@type': 'stickerFullTypeCustomEmoji', custom_emoji_id: '9001', needs_repainting: false },
            sticker: {
              id: 501,
              size: 1000,
              local: { is_downloading_completed: false, is_downloading_active: true, path: '' },
            },
          },
        ],
      },
    ])
    await wait(60)
    expect(sentRequests.some((r) => r['@type'] === 'downloadFile' && r.file_id === 501)).toBe(true)

    flushBatch([
      {
        '@type': 'updateFile',
        file: { id: 501, size: 1000, local: { is_downloading_completed: true, path: 'C:/td/emoji/9001.tgs' } },
      },
    ])
    await wait(40)
    expect(tg.customEmojiAssets['9001']?.kind).toBe('tgs')
    expect(tg.customEmojiAssets['9001']?.url).toContain('/tdmedia/?path=')
  })

  test('messageAnimatedEmoji renders big and uses the embedded sticker', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0

    flushBatch([
      { '@type': 'updateNewChat', chat: chat(52, 'Big emoji') },
      { '@type': 'updateChatAddedToList', chat_id: 52, chat_list: { '@type': 'chatListMain' } },
      {
        '@type': 'updateNewMessage',
        message: {
          ...textMessage(52, 2, '😀', false),
          content: {
            '@type': 'messageAnimatedEmoji',
            emoji: '😀',
            animated_emoji: {
              '@type': 'animatedEmoji',
              sticker: {
                '@type': 'sticker',
                id: '777',
                format: { '@type': 'stickerFormatWebm' },
                full_type: { '@type': 'stickerFullTypeCustomEmoji', custom_emoji_id: '777', needs_repainting: false },
                sticker: {
                  id: 601,
                  local: { is_downloading_completed: true, path: 'C:/td/emoji/777.webm' },
                },
              },
            },
          },
        },
      },
    ])
    await wait(60)
    await tg.selectChat(52)
    await wait(40)

    const msg = tg.activeMessages.find((m) => m.id === 2)!
    expect(msg.html).toContain('rt-emoji rt-emoji-big')
    expect(msg.html).toContain('data-emoji-id="777"')
    expect(tg.customEmojiAssets['777']?.kind).toBe('video')
    expect(tg.customEmojiAssets['777']?.url).toContain('/tdmedia/?path=')
    // The sticker was embedded in the message, no extra lookup is needed.
    expect(sentRequests.some((r) => r['@type'] === 'getCustomEmojiStickers')).toBe(false)
  })
})

describe('update handlers', () => {
  async function boot(extraUpdates: any[] = []) {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0
    if (extraUpdates.length) {
      flushBatch(extraUpdates)
      await wait(60)
    }
    return tg
  }

  test('chat metadata, read counters, mute and photo updates are applied', async () => {
    const tg = await boot([
      { '@type': 'updateNewChat', chat: chat(10, 'Meta chat') },
      { '@type': 'updateChatAddedToList', chat_id: 10, chat_list: { '@type': 'chatListMain' } },
    ])

    flushBatch([
      { '@type': 'updateChatTitle', chat_id: 10, title: 'Renamed' },
      { '@type': 'updateChatReadInbox', chat_id: 10, unread_count: 5, last_read_inbox_message_id: 1 },
      { '@type': 'updateChatReadOutbox', chat_id: 10, last_read_outbox_message_id: 42 },
      { '@type': 'updateChatIsMarkedAsUnread', chat_id: 10, is_marked_as_unread: true },
      {
        '@type': 'updateChatNotificationSettings',
        chat_id: 10,
        notification_settings: { mute_for: 3600 },
      },
      {
        '@type': 'updateChatPhoto',
        chat_id: 10,
        photo: { small: { id: 901, local: { is_downloading_completed: true, path: 'C:/td/photo.jpg' } } },
      },
      { '@type': 'updateUserStatus', user_id: 5, status: { '@type': 'userStatusOnline' } },
    ])
    await wait(60)

    expect(tg.chats[10].title).toBe('Renamed')
    expect(tg.chats[10].unreadCount).toBe(5)
    expect(tg.chats[10].lastReadOutboxMessageId).toBe(42)
    expect(tg.chats[10].isMarkedAsUnread).toBe(true)
    expect(tg.chats[10].isMuted).toBe(true)
    expect(tg.chats[10].photoFileId).toBe(901)
    expect(tg.chats[10].avatarUrl).toContain('/tdmedia/?path=')
    expect(tg.userStatuses[5]).toBe('в сети')

    flushBatch([
      { '@type': 'updateChatTitle', chat_id: 10, title: '' },
      { '@type': 'updateChatReadInbox', chat_id: 10, unread_count: 0 },
      { '@type': 'updateChatNotificationSettings', chat_id: 10, notification_settings: { mute_for: 0 } },
    ])
    await wait(60)
    expect(tg.chats[10].title).toBe('Без названия')
    expect(tg.chats[10].unreadCount).toBe(0)
    expect(tg.chats[10].isMuted).toBe(false)
  })

  test('updateChatLastMessage updates preview and positions', async () => {
    const tg = await boot([
      { '@type': 'updateNewChat', chat: chat(11, 'Preview chat') },
      { '@type': 'updateChatAddedToList', chat_id: 11, chat_list: { '@type': 'chatListMain' } },
    ])

    flushBatch([
      {
        '@type': 'updateChatLastMessage',
        chat_id: 11,
        last_message: {
          id: 77,
          date: 1700000100,
          is_outgoing: true,
          content: { '@type': 'messageText', text: { text: 'preview' } },
        },
        positions: [{ list: { '@type': 'chatListMain' }, order: '5', is_pinned: true }],
      },
    ])
    await wait(60)

    expect(tg.chats[11]).toMatchObject({
      lastMessage: 'preview',
      lastMessageDate: 1700000100,
      lastMessageId: 77,
      lastMessageOutgoing: true,
      order: '5',
      isPinned: true,
    })
  })

  test('typing indicators appear and clear on cancel or unknown actions', async () => {
    const tg = await boot([
      { '@type': 'updateNewChat', chat: chat(12, 'Typing chat') },
      { '@type': 'updateChatAddedToList', chat_id: 12, chat_list: { '@type': 'chatListMain' } },
    ])

    flushBatch([{ '@type': 'updateChatAction', chat_id: 12, action: { '@type': 'chatActionTyping' } }])
    await wait(40)
    expect(tg.typingChats[12]).toBe('печатает…')

    flushBatch([{ '@type': 'updateChatAction', chat_id: 12, action: { '@type': 'chatActionCancel' } }])
    await wait(40)
    expect(tg.typingChats[12]).toBeUndefined()

    flushBatch([
      { '@type': 'updateChatAction', chat_id: 12, action: { '@type': 'chatActionUploadingPhoto' } },
    ])
    await wait(40)
    expect(tg.typingChats[12]).toBe('отправляет фото…')

    flushBatch([
      { '@type': 'updateChatAction', chat_id: 12, action: { '@type': 'chatActionUnknown' } },
    ])
    await wait(40)
    expect(tg.typingChats[12]).toBeUndefined()
  })

  test('incoming messages are deduped and only active view messages are marked read', async () => {
    const tg = await boot([
      { '@type': 'updateNewChat', chat: chat(31, 'Active chat') },
      { '@type': 'updateChatAddedToList', chat_id: 31, chat_list: { '@type': 'chatListMain' } },
      { '@type': 'updateNewChat', chat: chat(32, 'Other chat') },
      { '@type': 'updateChatAddedToList', chat_id: 32, chat_list: { '@type': 'chatListMain' } },
    ])
    await tg.selectChat(31)
    await wait(40)
    sentRequests.length = 0

    const incoming = textMessage(31, 1, 'hello', false)
    flushBatch([{ '@type': 'updateNewMessage', message: incoming }])
    await wait(60)
    expect(tg.activeMessages.map((m) => m.id)).toEqual([1])
    const views = sentRequests.filter((r) => r['@type'] === 'viewMessages')
    expect(views).toHaveLength(1)
    expect(views[0]).toMatchObject({ chat_id: 31, message_ids: [1], force_read: true })

    // A repeated update must not duplicate the message in the list.
    flushBatch([{ '@type': 'updateNewMessage', message: incoming }])
    await wait(60)
    expect(tg.activeMessages.map((m) => m.id)).toEqual([1])

    sentRequests.length = 0
    flushBatch([
      { '@type': 'updateNewMessage', message: { ...textMessage(31, 2, 'mine', false), is_outgoing: true } },
    ])
    await wait(60)
    expect(sentRequests.filter((r) => r['@type'] === 'viewMessages')).toHaveLength(0)

    // A message for a chat that is not open must not be marked read.
    flushBatch([
      { '@type': 'updateNewMessage', message: textMessage(32, 3, 'background', false) },
    ])
    await wait(60)
    expect(sentRequests.filter((r) => r['@type'] === 'viewMessages')).toHaveLength(0)

    await tg.selectChat(32)
    await wait(40)
    expect(tg.activeMessages.map((m) => m.id)).toEqual([3])
  })

  test('message content, legacy text and reaction updates are applied', async () => {
    const tg = await boot([
      { '@type': 'updateNewChat', chat: chat(33, 'Edit chat') },
      { '@type': 'updateChatAddedToList', chat_id: 33, chat_list: { '@type': 'chatListMain' } },
    ])
    await tg.selectChat(33)
    await wait(40)

    flushBatch([{ '@type': 'updateNewMessage', message: textMessage(33, 1, 'old', false) }])
    await wait(60)

    flushBatch([
      {
        '@type': 'updateMessageContent',
        chat_id: 33,
        message_id: 1,
        new_content: {
          '@type': 'messageText',
          text: {
            text: 'edited',
            entities: [{ offset: 0, length: 6, type: { '@type': 'textEntityTypeBold' } }],
          },
        },
      },
    ])
    await wait(60)
    expect(tg.activeMessages[0].text).toBe('edited')
    expect(tg.activeMessages[0].html).toContain('<strong>edited</strong>')

    flushBatch([
      { '@type': 'updateMessageText', chat_id: 33, message_id: 1, new_text: { text: 'legacy' } },
    ])
    await wait(60)
    expect(tg.activeMessages[0].text).toBe('legacy')

    flushBatch([
      {
        '@type': 'updateMessageInteractionInfo',
        chat_id: 33,
        message_id: 1,
        interaction_info: {
          reactions: {
            reactions: [
              { type: { '@type': 'reactionTypeEmoji', emoji: '👍' }, total_count: 2, is_chosen: true },
            ],
          },
        },
      },
    ])
    await wait(60)
    expect(tg.activeMessages[0].reactions).toEqual([{ emoji: '👍', count: 2, isChosen: true }])
  })

  test('pinning, unpinning and deleting messages updates pinned lists', async () => {
    const tg = await boot([
      { '@type': 'updateNewChat', chat: chat(34, 'Pin chat') },
      { '@type': 'updateChatAddedToList', chat_id: 34, chat_list: { '@type': 'chatListMain' } },
    ])
    await tg.selectChat(34)
    await wait(40)
    sentRequests.length = 0

    flushBatch([
      { '@type': 'updateNewMessage', message: textMessage(34, 1, 'one', false) },
      { '@type': 'updateNewMessage', message: textMessage(34, 2, 'two', false) },
    ])
    await wait(60)

    tg.loadPinnedMessages(34)
    const pinnedReq = sentRequests.find((r) => r['@type'] === 'searchChatMessages')!
    flushBatch([
      {
        '@type': 'foundChatMessages',
        '@extra': pinnedReq['@extra'],
        messages: [textMessage(34, 1, 'one')],
        total_count: 1,
        next_from_message_id: 0,
      },
    ])
    await wait(60)
    expect(tg.allPinnedMessages[34].map((m) => m.id)).toEqual([1])

    flushBatch([{ '@type': 'updateMessageIsPinned', chat_id: 34, message_id: 1, is_pinned: true }])
    await wait(40)
    expect(tg.pinnedMessages[34]?.id).toBe(1)
    expect(tg.activeMessages.find((m) => m.id === 1)?.isPinned).toBe(true)

    flushBatch([{ '@type': 'updateMessageIsPinned', chat_id: 34, message_id: 2, is_pinned: true }])
    await wait(40)
    expect(tg.allPinnedMessages[34].map((m) => m.id)).toEqual([2, 1])
    expect(tg.pinnedMessages[34]?.id).toBe(2)

    flushBatch([{ '@type': 'updateMessageIsPinned', chat_id: 34, message_id: 2, is_pinned: false }])
    await wait(40)
    expect(tg.pinnedMessages[34]).toBeNull()
    expect(tg.allPinnedMessages[34].map((m) => m.id)).toEqual([1])
    expect(
      sentRequests.some((r) => r['@type'] === 'getChatPinnedMessage' && r.chat_id === 34)
    ).toBe(true)

    flushBatch([{ '@type': 'updateDeleteMessages', chat_id: 34, message_ids: [1] }])
    await wait(40)
    expect(tg.activeMessages.map((m) => m.id)).toEqual([2])
    expect(tg.allPinnedMessages[34]).toEqual([])
  })

  test('rich messages request full content and reply previews are cached', async () => {
    const tg = await boot([
      { '@type': 'updateNewChat', chat: chat(35, 'Rich chat') },
      { '@type': 'updateChatAddedToList', chat_id: 35, chat_list: { '@type': 'chatListMain' } },
    ])
    await tg.selectChat(35)
    await wait(40)
    sentRequests.length = 0

    flushBatch([
      {
        '@type': 'updateNewMessage',
        message: {
          ...textMessage(35, 9, '', false),
          content: {
            '@type': 'messageRichMessage',
            message: {
              is_full: false,
              blocks: [
                { '@type': 'pageBlockParagraph', text: { '@type': 'richTextPlain', text: 'short' } },
              ],
            },
          },
        },
      },
    ])
    await wait(60)
    expect(
      sentRequests.some((r) => r['@type'] === 'getFullRichMessage' && r.chat_id === 35 && r.message_id === 9)
    ).toBe(true)
    expect(tg.activeMessages[0].text).toBe('short')

    flushBatch([
      {
        '@type': 'richMessage',
        blocks: [
          { '@type': 'pageBlockParagraph', text: { '@type': 'richTextPlain', text: 'full text' } },
        ],
      },
    ])
    await wait(60)
    expect(tg.activeMessages[0].text).toBe('full text')
    expect(tg.activeMessages[0].html).toBe('<p>full text</p>')

    flushBatch([
      {
        '@type': 'updateNewMessage',
        message: {
          ...textMessage(35, 10, 'reply', false),
          reply_to: { '@type': 'messageReplyToMessage', message_id: 99 },
        },
      },
    ])
    await wait(60)
    const replyReq = sentRequests.find((r) => r['@type'] === 'getRepliedMessage')!
    expect(replyReq).toMatchObject({ chat_id: 35, message_id: 10, '@extra': 'reply:35:10' })

    flushBatch([
      { ...textMessage(35, 99, 'quoted', false), '@extra': 'reply:35:10' },
    ])
    await wait(60)
    expect(tg.replyPreviews['35:10']?.text).toBe('quoted')
  })

  test('forum topics load, filter active messages and track read state', async () => {
    const tg = await boot([
      { '@type': 'updateNewChat', chat: chat(36, 'Forum', { view_as_topics: true }) },
      { '@type': 'updateChatAddedToList', chat_id: 36, chat_list: { '@type': 'chatListMain' } },
    ])
    await tg.selectChat(36)
    await wait(40)
    expect(tg.activeForumChatId).toBe(36)
    expect(sentRequests.some((r) => r['@type'] === 'getForumTopics' && r.chat_id === 36)).toBe(true)

    flushBatch([
      {
        '@type': 'forumTopics',
        topics: [
          {
            info: { forum_topic_id: 5, name: 'General' },
            unread_count: 2,
            is_pinned: true,
            order: '1',
            last_read_outbox_message_id: 0,
            last_message: {
              date: 1700000000,
              content: { '@type': 'messageText', text: { text: 'topic preview' } },
            },
          },
        ],
      },
    ])
    await wait(60)
    expect(tg.topics[36]).toHaveLength(1)
    expect(tg.topics[36][0]).toMatchObject({
      id: 5,
      name: 'General',
      unreadCount: 2,
      isPinned: true,
      text: 'topic preview',
    })

    sentRequests.length = 0
    await tg.selectTopic(36, 5)
    await wait(40)
    expect(tg.activeChatId).toBe(36)
    expect(tg.activeTopicId).toBe(5)
    expect(
      sentRequests.some(
        (r) => r['@type'] === 'getMessageThreadHistory' && r.chat_id === 36 && r.message_id === 5
      )
    ).toBe(true)

    flushBatch([
      { '@type': 'updateNewMessage', message: { ...textMessage(36, 1, 'in topic', false), topic_id: { '@type': 'messageTopicForum', forum_topic_id: 5 } } },
      { '@type': 'updateNewMessage', message: { ...textMessage(36, 2, 'other topic', false), topic_id: { '@type': 'messageTopicForum', forum_topic_id: 6 } } },
    ])
    await wait(60)
    expect(tg.activeMessages.map((m) => m.id)).toEqual([1])
    expect(
      sentRequests.some((r) => r['@type'] === 'viewMessages' && r.message_ids.includes(1))
    ).toBe(true)

    flushBatch([
      { '@type': 'updateForumTopic', chat_id: 36, forum_topic_id: 5, is_pinned: false, last_read_outbox_message_id: 77 },
    ])
    await wait(40)
    expect(tg.topics[36][0].isPinned).toBe(false)
    expect(tg.isMessageRead(50)).toBe(true)
    expect(tg.isMessageRead(80)).toBe(false)
  })

  test('supergroup member counts update chats and channel rights gate sending', async () => {
    const tg = await boot([
      {
        '@type': 'updateNewChat',
        chat: chat(37, 'Channel', {
          type: { '@type': 'chatTypeSupergroup', supergroup_id: 500, is_channel: true },
        }),
      },
      { '@type': 'updateChatAddedToList', chat_id: 37, chat_list: { '@type': 'chatListMain' } },
      // Sets `me`, which the channel rights check needs.
      { '@type': 'user', id: 1, first_name: 'Me', type: { '@type': 'userTypeRegular' } },
    ])

    flushBatch([
      { '@type': 'updateSupergroup', supergroup: { id: 500, member_count: 123 } },
      { '@type': 'supergroupFullInfo', '@extra': 'sgfull:37', member_count: 321 },
    ])
    await wait(60)
    expect(tg.chats[37].memberCount).toBe(321)

    await tg.selectChat(37)
    await wait(40)
    flushBatch([
      {
        '@type': 'chatMember',
        status: { '@type': 'chatMemberStatusAdministrator', rights: { can_post_messages: false } },
      },
    ])
    await wait(40)
    expect(tg.chats[37].canSendMessages).toBe(false)

    await tg.selectChat(37)
    await wait(40)
    flushBatch([{ '@type': 'chatMember', status: { '@type': 'chatMemberStatusCreator' } }])
    await wait(40)
    expect(tg.chats[37].canSendMessages).toBe(true)
  })

  test('authorization states and error mapping drive the auth screen', async () => {
    const tg = await boot()
    expect(tg.authState).toBe('missing_credentials')

    flushBatch([
      { '@type': 'updateAuthorizationState', authorization_state: { '@type': 'authorizationStateWaitPhoneNumber' } },
    ])
    await wait(40)
    expect(tg.authState).toBe('wait_phone')

    flushBatch([
      {
        '@type': 'updateAuthorizationState',
        authorization_state: { '@type': 'authorizationStateWaitOtherDeviceConfirmation', link: 'tg://login?token=abc' },
      },
    ])
    await wait(40)
    expect(tg.authState).toBe('wait_qr')
    expect(tg.qrLink).toBe('tg://login?token=abc')

    flushBatch([
      { '@type': 'error', code: 400, message: 'PHONE_NUMBER_INVALID' },
    ])
    await wait(40)
    expect(tg.authError).toContain('Telegram не принял номер')

    flushBatch([{ '@type': 'error', code: 420, message: 'FLOOD_WAIT_125' }])
    await wait(40)
    expect(tg.authError).toBe('Слишком много попыток. Подожди ~3 мин.')

    // Benign and 404 errors never surface on the auth screen.
    flushBatch([
      { '@type': 'error', code: 400, message: 'MESSAGE_NOT_FOUND' },
      { '@type': 'error', code: 404, message: 'Not Found' },
    ])
    await wait(40)
    expect(tg.authError).toBe('Слишком много попыток. Подожди ~3 мин.')

    flushBatch([
      { '@type': 'updateAuthorizationState', authorization_state: { '@type': 'authorizationStateWaitPassword' } },
    ])
    await wait(40)
    expect(tg.authState).toBe('qr_success')
    await wait(950)
    expect(tg.authState).toBe('wait_password')
  })

  test('authorizationStateReady loads chats and requests the current user', async () => {
    const tg = await boot()
    flushBatch([
      { '@type': 'updateAuthorizationState', authorization_state: { '@type': 'authorizationStateReady' } },
    ])
    await wait(60)
    expect(tg.authState).toBe('ready')
    expect(sentRequests.some((r) => r['@type'] === 'getMe')).toBe(true)
    expect(
      sentRequests.some(
        (r) => r['@type'] === 'loadChats' && r.chat_list?.['@type'] === 'chatListMain'
      )
    ).toBe(true)
    expect(
      sentRequests.some(
        (r) => r['@type'] === 'loadChats' && r.chat_list?.['@type'] === 'chatListArchive'
      )
    ).toBe(true)
    expect(
      sentRequests.some(
        (r) => r['@type'] === 'setOption' && r.name === 'prefer_ipv6'
      )
    ).toBe(true)
  })

  test('logout clears chats, messages and resets auth state', async () => {
    const tg = await boot([
      { '@type': 'updateNewChat', chat: chat(40, 'Temp chat') },
      { '@type': 'updateChatAddedToList', chat_id: 40, chat_list: { '@type': 'chatListMain' } },
      { '@type': 'updateNewMessage', message: textMessage(40, 1, 'hi', false) },
    ])
    await tg.selectChat(40)
    await wait(40)

    await tg.logout()
    expect(sentRequests.some((r) => r['@type'] === 'logOut')).toBe(true)
    expect(tg.chats).toEqual({})
    expect(tg.activeChatId).toBeNull()
    expect(tg.authState).toBe('wait_phone')
  })
})

describe('saved messages, counters and search pagination in store', () => {
  async function bootWith(updates: any[]) {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0
    flushBatch(updates)
    await wait(60)
    return tg
  }

  test('saved messages chat is treated as a regular chat, not a person', async () => {
    const tg = await bootWith([
      { '@type': 'user', id: 1, first_name: 'Me', type: { '@type': 'userTypeRegular' } },
      {
        '@type': 'updateNewChat',
        chat: chat(70, 'Избранное', { type: { '@type': 'chatTypePrivate', user_id: 1 } }),
      },
      { '@type': 'updateChatAddedToList', chat_id: 70, chat_list: { '@type': 'chatListMain' } },
      {
        '@type': 'updateNewChat',
        chat: chat(71, 'Аня', { type: { '@type': 'chatTypePrivate', user_id: 2 } }),
      },
      { '@type': 'updateChatAddedToList', chat_id: 71, chat_list: { '@type': 'chatListMain' } },
    ])

    expect(tg.me?.id).toBe(1)
    tg.activeTab = 'all'
    expect(tg.sortedChats.map((c) => c.id).sort()).toEqual([70, 71])

    // The "Личные" tab lists real people only; Saved Messages is not a person.
    tg.activeTab = 'private'
    expect(tg.sortedChats.map((c) => c.id)).toEqual([71])

    tg.activeTab = 'all'
    await tg.selectChat(70)
    await wait(40)
    expect(tg.activeChatId).toBe(70)
    expect(tg.activeChat?.title).toBe('Избранное')
  })

  test('selectChat requests the chat message count and stores the response', async () => {
    const tg = await bootWith([
      { '@type': 'updateNewChat', chat: chat(80, 'Counted chat') },
      { '@type': 'updateChatAddedToList', chat_id: 80, chat_list: { '@type': 'chatListMain' } },
    ])
    sentRequests.length = 0
    await tg.selectChat(80)
    await wait(40)

    const req = sentRequests.find((r) => r['@type'] === 'getChatMessageCount')!
    expect(req).toMatchObject({
      chat_id: 80,
      topic_id: null,
      filter: { '@type': 'searchMessagesFilterEmpty' },
      return_local: true,
      '@extra': 'msgcount:80',
    })

    flushBatch([{ '@type': 'messageCount', '@extra': 'msgcount:80', message_count: 42 }])
    await wait(40)
    expect(tg.chatMessageCounts['80']).toBe(42)

    // msgcount errors stay silent and never touch the auth error banner.
    flushBatch([{ '@type': 'error', code: 400, message: 'CHAT_NOT_FOUND', '@extra': 'msgcount:80' }])
    await wait(40)
    expect(tg.authError).toBe('')
  })

  test('search results paginate through foundChatMessages updates', async () => {
    const tg = await bootWith([
      { '@type': 'updateNewChat', chat: chat(81, 'Search chat') },
      { '@type': 'updateChatAddedToList', chat_id: 81, chat_list: { '@type': 'chatListMain' } },
    ])
    await tg.selectChat(81)
    await wait(40)
    sentRequests.length = 0

    tg.searchChatMessages(81, 'hi')
    await wait(20)
    const first = sentRequests.find((r) => r['@type'] === 'searchChatMessages')!
    expect(first).toMatchObject({ from_message_id: 0, limit: 20, '@extra': 'search:81:1' })

    flushBatch([
      {
        '@type': 'foundChatMessages',
        '@extra': first['@extra'],
        messages: [textMessage(81, 5, 'hi one', false), textMessage(81, 4, 'hi two', false)],
        total_count: 3,
        next_from_message_id: 4,
      },
    ])
    await wait(40)
    expect(tg.chatSearchResults.map((m) => m.id)).toEqual([5, 4])
    expect(tg.chatSearchTotal).toBe(3)
    expect(tg.chatSearchHasMore).toBe(true)

    tg.loadMoreChatSearch()
    await wait(20)
    const second = sentRequests.filter((r) => r['@type'] === 'searchChatMessages')[1]
    expect(second).toMatchObject({ from_message_id: 4, limit: 20, '@extra': 'search:81:1' })
    expect(tg.chatSearchLoadingMore).toBe(true)

    flushBatch([
      {
        '@type': 'foundChatMessages',
        '@extra': second['@extra'],
        messages: [textMessage(81, 3, 'hi three', false)],
        total_count: 3,
        next_from_message_id: 0,
      },
    ])
    await wait(40)
    expect(tg.chatSearchResults.map((m) => m.id)).toEqual([5, 4, 3])
    expect(tg.chatSearchHasMore).toBe(false)
    expect(tg.chatSearchLoadingMore).toBe(false)
  })
})

describe('telegram links open in-app', () => {
  async function boot() {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0
    return tg
  }

  test('t.me username links resolve via searchPublicChat and open the profile', async () => {
    const tg = await boot()
    expect(tg.openTelegramLink('https://t.me/durov')).toBe(true)
    const req = sentRequests.find((r) => r['@type'] === 'searchPublicChat')!
    expect(req).toMatchObject({ username: 'durov', '@extra': 'mention:durov' })

    flushBatch([
      {
        '@type': 'chat',
        '@extra': 'mention:durov',
        id: 500,
        title: 'Pavel Durov',
        chat_lists: [],
        positions: [],
        type: { '@type': 'chatTypePrivate', user_id: 77 },
        permissions: { can_send_basic_messages: true },
      },
    ])
    await wait(60)
    expect(tg.profileUserId).toBe(77)
    expect(tg.profile?.name).toBe('Pavel Durov')
    expect(sentRequests.some((r) => r['@type'] === 'getUser' && r.user_id === 77)).toBe(true)
  })

  test('tg:// links and public channels are handled, foreign links stay external', async () => {
    const tg = await boot()
    expect(tg.openTelegramLink('https://example.com/page')).toBe(false)
    expect(tg.openTelegramLink('https://t.me/+invitehash')).toBe(false)
    expect(tg.openTelegramLink('https://t.me/hashtag/foo')).toBe(false)
    expect(tg.openTelegramLink('')).toBe(false)
    expect(sentRequests.filter((r) => r['@type'] === 'searchPublicChat')).toHaveLength(0)

    expect(tg.openTelegramLink('tg://resolve?domain=news')).toBe(true)
    const req = sentRequests.find((r) => r['@type'] === 'searchPublicChat')!
    expect(req).toMatchObject({ username: 'news', '@extra': 'mention:news' })

    flushBatch([
      {
        '@type': 'chat',
        '@extra': 'mention:news',
        id: 600,
        title: 'News',
        chat_lists: [],
        positions: [],
        type: { '@type': 'chatTypeSupergroup', supergroup_id: 900, is_channel: true },
        permissions: { can_send_basic_messages: true },
      },
    ])
    await wait(60)
    expect(tg.activeChatId).toBe(600)
    expect(tg.activeChat?.title).toBe('News')
  })

  test('failed username lookup reports an error instead of opening a browser', async () => {
    const tg = await boot()
    expect(tg.openTelegramLink('https://t.me/missing_user')).toBe(true)
    flushBatch([
      {
        '@type': 'error',
        code: 400,
        message: 'USERNAME_NOT_OCCUPIED',
        '@extra': 'mention:missing_user',
      },
    ])
    await wait(40)
    expect(tg.lastError).toBe('Не удалось открыть профиль по этой ссылке')
  })
})

describe('telegram links open in-app', () => {
  async function boot() {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0
    return tg
  }

  test('t.me username links resolve via searchPublicChat and open the profile', async () => {
    const tg = await boot()
    expect(tg.openTelegramLink('https://t.me/durov')).toBe(true)
    const req = sentRequests.find((r) => r['@type'] === 'searchPublicChat')!
    expect(req).toMatchObject({ username: 'durov', '@extra': 'mention:durov' })

    flushBatch([
      {
        '@type': 'chat',
        '@extra': 'mention:durov',
        id: 500,
        title: 'Pavel Durov',
        chat_lists: [],
        positions: [],
        type: { '@type': 'chatTypePrivate', user_id: 77 },
        permissions: { can_send_basic_messages: true },
      },
    ])
    await wait(60)
    expect(tg.profileUserId).toBe(77)
    expect(tg.profile?.name).toBe('Pavel Durov')
    expect(sentRequests.some((r) => r['@type'] === 'getUser' && r.user_id === 77)).toBe(true)
  })

  test('tg:// links and public channels are handled, foreign links stay external', async () => {
    const tg = await boot()
    expect(tg.openTelegramLink('https://example.com/page')).toBe(false)
    expect(tg.openTelegramLink('https://t.me/+invitehash')).toBe(false)
    expect(tg.openTelegramLink('https://t.me/hashtag/foo')).toBe(false)
    expect(tg.openTelegramLink('')).toBe(false)
    expect(sentRequests.filter((r) => r['@type'] === 'searchPublicChat')).toHaveLength(0)

    expect(tg.openTelegramLink('tg://resolve?domain=news')).toBe(true)
    const req = sentRequests.find((r) => r['@type'] === 'searchPublicChat')!
    expect(req).toMatchObject({ username: 'news', '@extra': 'mention:news' })

    flushBatch([
      {
        '@type': 'chat',
        '@extra': 'mention:news',
        id: 600,
        title: 'News',
        chat_lists: [],
        positions: [],
        type: { '@type': 'chatTypeSupergroup', supergroup_id: 900, is_channel: true },
        permissions: { can_send_basic_messages: true },
      },
    ])
    await wait(60)
    expect(tg.activeChatId).toBe(600)
    expect(tg.activeChat?.title).toBe('News')
  })

  test('failed username lookup reports an error instead of opening a browser', async () => {
    const tg = await boot()
    expect(tg.openTelegramLink('https://t.me/missing_user')).toBe(true)
    flushBatch([
      {
        '@type': 'error',
        code: 400,
        message: 'USERNAME_NOT_OCCUPIED',
        '@extra': 'mention:missing_user',
      },
    ])
    await wait(40)
    expect(tg.lastError).toBe('Не удалось открыть профиль по этой ссылке')
  })
})

describe('collectible usernames in profile', () => {
  test('opening a profile requests collectible info and stores prices', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0

    tg.openUserProfile(88)
    flushBatch([
      {
        '@type': 'user',
        id: 88,
        first_name: 'Collector',
        type: { '@type': 'userTypeRegular' },
        status: { '@type': 'userStatusRecently' },
        usernames: { active_usernames: ['collector', 'nftname'], editable_username: 'collector' },
      },
    ])
    await wait(60)

    expect(tg.profiles[88].collectibleUsernames).toEqual(['nftname'])
    expect(
      sentRequests.some(
        (r) =>
          r['@type'] === 'getCollectibleItemInfo' &&
          r.type?.username === 'nftname' &&
          r['@extra'] === 'collectible:nftname'
      )
    ).toBe(true)

    flushBatch([
      {
        '@type': 'collectibleItemInfo',
        '@extra': 'collectible:nftname',
        purchase_date: 1700000000,
        currency: 'USD',
        amount: 50000,
        cryptocurrency: 'TON',
        cryptocurrency_amount: '5000000000',
        url: 'https://fragment.com/username/nftname',
      },
    ])
    await wait(40)
    expect(tg.collectibleInfos.nftname).toMatchObject({
      username: 'nftname',
      currency: 'USD',
      amount: 50000,
      cryptocurrency: 'TON',
      cryptocurrencyAmount: '5000000000',
      purchaseDate: 1700000000,
      url: 'https://fragment.com/username/nftname',
    })
  })
})

describe('collectible usernames in profile', () => {
  test('opening a profile requests collectible info and stores prices', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0

    tg.openUserProfile(88)
    flushBatch([
      {
        '@type': 'user',
        id: 88,
        first_name: 'Collector',
        type: { '@type': 'userTypeRegular' },
        status: { '@type': 'userStatusRecently' },
        usernames: { active_usernames: ['collector', 'nftname'], editable_username: 'collector' },
      },
    ])
    await wait(60)

    expect(tg.profiles[88].collectibleUsernames).toEqual(['nftname'])
    expect(
      sentRequests.some(
        (r) =>
          r['@type'] === 'getCollectibleItemInfo' &&
          r.type?.username === 'nftname' &&
          r['@extra'] === 'collectible:nftname'
      )
    ).toBe(true)

    flushBatch([
      {
        '@type': 'collectibleItemInfo',
        '@extra': 'collectible:nftname',
        purchase_date: 1700000000,
        currency: 'USD',
        amount: 50000,
        cryptocurrency: 'TON',
        cryptocurrency_amount: '5000000000',
        url: 'https://fragment.com/username/nftname',
      },
    ])
    await wait(40)
    expect(tg.collectibleInfos.nftname).toMatchObject({
      username: 'nftname',
      currency: 'USD',
      amount: 50000,
      cryptocurrency: 'TON',
      cryptocurrencyAmount: '5000000000',
      purchaseDate: 1700000000,
      url: 'https://fragment.com/username/nftname',
    })
  })
})

describe('update payload formats', () => {
  async function boot() {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0
    return tg
  }

  test('batches emitted as already-decoded arrays are applied', async () => {
    const tg = await boot()
    flushBatch([
      { '@type': 'updateNewChat', chat: chat(90, 'Array chat') },
      { '@type': 'updateChatAddedToList', chat_id: 90, chat_list: { '@type': 'chatListMain' } },
    ])
    await wait(60)
    expect(tg.chats[90]?.title).toBe('Array chat')

    // Go now sends JSON arrays that the Wails runtime has already parsed.
    eventHandler?.({
      data: [{ '@type': 'updateChatTitle', chat_id: 90, title: 'From array' }],
    })
    await wait(60)
    expect(tg.chats[90]?.title).toBe('From array')
  })

  test('single update objects are accepted too', async () => {
    const tg = await boot()
    flushBatch([
      { '@type': 'updateNewChat', chat: chat(91, 'Object chat') },
      { '@type': 'updateChatAddedToList', chat_id: 91, chat_list: { '@type': 'chatListMain' } },
    ])
    await wait(60)
    eventHandler?.({ data: { '@type': 'updateChatTitle', chat_id: 91, title: 'Single' } })
    await wait(60)
    expect(tg.chats[91]?.title).toBe('Single')
  })
})

describe('update queue draining', () => {
  test('processes long update bursts past the compaction threshold in order', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    flushBatch([
      { '@type': 'updateNewChat', chat: chat(95, 'Burst chat') },
      { '@type': 'updateChatAddedToList', chat_id: 95, chat_list: { '@type': 'chatListMain' } },
    ])
    await wait(60)

    const burst: any[] = []
    for (let i = 0; i < 1200; i++) {
      burst.push({ '@type': 'updateChatTitle', chat_id: 95, title: `Title ${i}` })
    }
    eventHandler?.({ data: burst })
    // Give the time-sliced flush enough ticks to drain the whole burst.
    for (let i = 0; i < 40 && tg.chats[95]?.title !== 'Title 1199'; i++) await wait(25)
    expect(tg.chats[95]?.title).toBe('Title 1199')
  })
})

describe('update queue draining', () => {
  test('processes long update bursts past the compaction threshold in order', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    flushBatch([
      { '@type': 'updateNewChat', chat: chat(95, 'Burst chat') },
      { '@type': 'updateChatAddedToList', chat_id: 95, chat_list: { '@type': 'chatListMain' } },
    ])
    await wait(60)

    const burst: any[] = []
    for (let i = 0; i < 1200; i++) {
      burst.push({ '@type': 'updateChatTitle', chat_id: 95, title: `Title ${i}` })
    }
    eventHandler?.({ data: burst })
    // Give the time-sliced flush enough ticks to drain the whole burst.
    for (let i = 0; i < 40 && tg.chats[95]?.title !== 'Title 1199'; i++) await wait(25)
    expect(tg.chats[95]?.title).toBe('Title 1199')
  })
})

describe('shallow messages reactivity', () => {
  test('computed readers update on add, edit and delete', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    flushBatch([
      { '@type': 'updateNewChat', chat: chat(96, 'Shallow chat') },
      { '@type': 'updateChatAddedToList', chat_id: 96, chat_list: { '@type': 'chatListMain' } },
    ])
    await wait(60)
    await tg.selectChat(96)
    await wait(40)

    const counts: number[] = []
    const stopCounts = watchEffect(() => counts.push(tg.activeMessages.length), { flush: 'sync' })

    flushBatch([{ '@type': 'updateNewMessage', message: textMessage(96, 1, 'hi', false) }])
    await wait(60)
    expect(tg.activeMessages.map((m) => m.id)).toEqual([1])
    expect(counts.at(-1)).toBe(1)

    // Field edits go through the per-message shallowReactive proxy.
    const texts: string[] = []
    const stopTexts = watchEffect(() => texts.push(tg.activeMessages[0]?.text ?? ''), { flush: 'sync' })
    flushBatch([
      { '@type': 'updateMessageText', chat_id: 96, message_id: 1, new_text: { text: 'edited' } },
    ])
    await wait(60)
    expect(texts.at(-1)).toBe('edited')

    // Structural removal invalidates the computed list reader.
    flushBatch([{ '@type': 'updateDeleteMessages', chat_id: 96, message_ids: [1] }])
    await wait(60)
    expect(tg.activeMessages.length).toBe(0)
    expect(counts.at(-1)).toBe(0)
    stopCounts()
    stopTexts()
  })
})

describe('shallow messages reactivity', () => {
  test('computed readers update on add, edit and delete', async () => {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    flushBatch([
      { '@type': 'updateNewChat', chat: chat(96, 'Shallow chat') },
      { '@type': 'updateChatAddedToList', chat_id: 96, chat_list: { '@type': 'chatListMain' } },
    ])
    await wait(60)
    await tg.selectChat(96)
    await wait(40)

    const counts: number[] = []
    const stopCounts = watchEffect(() => counts.push(tg.activeMessages.length), { flush: 'sync' })

    flushBatch([{ '@type': 'updateNewMessage', message: textMessage(96, 1, 'hi', false) }])
    await wait(60)
    expect(tg.activeMessages.map((m) => m.id)).toEqual([1])
    expect(counts.at(-1)).toBe(1)

    // Field edits go through the per-message shallowReactive proxy.
    const texts: string[] = []
    const stopTexts = watchEffect(() => texts.push(tg.activeMessages[0]?.text ?? ''), { flush: 'sync' })
    flushBatch([
      { '@type': 'updateMessageText', chat_id: 96, message_id: 1, new_text: { text: 'edited' } },
    ])
    await wait(60)
    expect(texts.at(-1)).toBe('edited')

    // Structural removal invalidates the computed list reader.
    flushBatch([{ '@type': 'updateDeleteMessages', chat_id: 96, message_ids: [1] }])
    await wait(60)
    expect(tg.activeMessages.length).toBe(0)
    expect(counts.at(-1)).toBe(0)
    stopCounts()
    stopTexts()
  })
})

describe('folders, global search and poll voting in store', () => {
  async function boot(updates: any[]) {
    setActivePinia(createPinia())
    const tg = useTelegramStore()
    await tg.init()
    sentRequests.length = 0
    flushBatch(updates)
    await wait(60)
    return tg
  }

  test('folder infos and folder membership drive the folder tab', async () => {
    const tg = await boot([
      { '@type': 'updateChatFolders', chat_folders: [{ id: 4, name: { text: 'Личное' } }] },
      { '@type': 'updateNewChat', chat: chat(70, 'Folder chat') },
      {
        '@type': 'updateChatAddedToList',
        chat_id: 70,
        chat_list: { '@type': 'chatListMain' },
      },
      {
        '@type': 'updateChatAddedToList',
        chat_id: 70,
        chat_list: { '@type': 'chatListFolder', chat_folder_id: 4 },
      },
      { '@type': 'updateNewChat', chat: chat(71, 'Other chat') },
      { '@type': 'updateChatAddedToList', chat_id: 71, chat_list: { '@type': 'chatListMain' } },
    ])
    expect(tg.chatFolders).toEqual([{ id: 4, name: 'Личное', icon: undefined, colorId: undefined }])

    tg.selectFolder(4)
    expect(tg.activeTab).toBe('folder')
    expect(tg.sortedChats.map((c) => c.id)).toEqual([70])

    tg.selectFolder(null)
    expect(tg.activeTab).toBe('all')
    expect(tg.sortedChats.map((c) => c.id).sort()).toEqual([70, 71])
  })

  test('global search results arrive through foundMessages and open a message', async () => {
    const tg = await boot([
      { '@type': 'updateNewChat', chat: chat(72, 'Search target') },
      { '@type': 'updateChatAddedToList', chat_id: 72, chat_list: { '@type': 'chatListMain' } },
    ])
    tg.openGlobalSearch('test')
    const req = sentRequests.find((r) => r['@type'] === 'searchMessages')!
    expect(req).toMatchObject({ query: 'test', '@extra': 'globalsearch:1' })

    flushBatch([
      {
        '@type': 'foundMessages',
        '@extra': 'globalsearch:1',
        total_count: 1,
        messages: [textMessage(72, 33, 'found', false)],
        next_offset: '',
      },
    ])
    await wait(60)
    expect(tg.globalSearchResults.map((m) => m.id)).toEqual([33])
    expect(tg.globalSearchTotal).toBe(1)

    // Don't await: loadHistoryAround resolves only when TDLib answers.
    void tg.gotoGlobalSearchResult(tg.globalSearchResults[0])
    await wait(60)
    expect(tg.globalSearchOpen).toBe(false)
    expect(tg.activeChatId).toBe(72)
    expect(sentRequests.some((r) => r['@type'] === 'getChatHistory' && r.from_message_id === 33)).toBe(true)
  })

  test('votePoll sends setPollAnswer and updates the chosen option', async () => {
    const tg = await boot([
      { '@type': 'updateNewChat', chat: chat(73, 'Poll chat') },
      { '@type': 'updateChatAddedToList', chat_id: 73, chat_list: { '@type': 'chatListMain' } },
    ])
    await tg.selectChat(73)
    await wait(40)
    flushBatch([
      {
        '@type': 'updateNewMessage',
        message: {
          ...textMessage(73, 1, 'Опрос', false),
          content: {
            '@type': 'messagePoll',
            poll: {
              id: 99,
              question: { text: 'Опрос' },
              options: [
                { id: 0, text: { text: 'a' }, voter_count: 0, vote_percentage: 0 },
                { id: 1, text: { text: 'b' }, voter_count: 0, vote_percentage: 0 },
              ],
              total_voter_count: 0,
              can_see_results: true,
            },
          },
        },
      },
    ])
    await wait(60)
    await tg.votePoll(73, 1, '99', 1)
    expect(sentRequests).toContainEqual({
      '@type': 'setPollAnswer',
      chat_id: 73,
      message_id: 1,
      option_ids: [1],
    })
    expect(tg.activeMessages[0].poll?.options.map((o) => o.isChosen)).toEqual([false, true])
  })
})
