import { beforeAll, describe, expect, mock, test } from 'bun:test'
import { createPinia, setActivePinia } from 'pinia'

let eventHandler: ((ev: { data: string }) => void) | null = null
const sentRequests: any[] = []

mock.module('@wailsio/runtime', () => ({
  Events: {
    On: (name: string, cb: (ev: { data: string }) => void) => {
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
    expect(tg.profileGifts.length).toBe(1)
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
})
