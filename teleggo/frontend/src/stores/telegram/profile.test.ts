import { beforeEach, describe, expect, mock, test } from 'bun:test'
import { ref } from 'vue'

const calls: any[] = []
let failing: string | null = null

mock.module('../../../bindings/teleggo', () => ({
  TeleggoService: {
    SendRaw: async (raw: string) => {
      calls.push(JSON.parse(raw))
    },
  },
}))

mock.module('../../tdlib/api', () => ({
  tdlib: new Proxy(
    {},
    {
      get: (_target, prop: string) => async (params: any) => {
        if (failing === prop) throw new Error(`${prop} failed`)
        calls.push({ '@type': prop, ...(params ?? {}) })
        return undefined
      },
    }
  ),
}))

import { createProfileController } from './profile'
import type { ChatItem, MessageItem, UserProfile } from './types'

function makeController() {
  const chats = ref<Record<number, ChatItem>>({})
  const users = ref<Record<number, string>>({})
  const messages = ref<Record<number, MessageItem[]>>({})
  const profiles = ref<Record<number, UserProfile>>({})
  const userAvatars = ref<Record<number, string>>({})
  const collectibleInfos = ref<Record<string, any>>({})
  const profileUserId = ref<number | null>(null)
  const profileLoading = ref(false)
  const profileGifts = ref<any[]>([])
  const profileGiftsLoading = ref(false)
  const profileAudios = ref<any[]>([])
  const profileAudioUrls = ref<Record<number, string>>({})
  const profileAudiosLoading = ref(false)
  const availableGifts = ref<any[]>([])
  const availableGiftsLoading = ref(false)
  const giftImages = ref<Record<number, string>>({})
  const pendingGiftSend = ref(false)
  const pendingFullInfo: number[] = []
  const avatarRequests: number[] = []
  const giftImageRequests: any[] = []
  const errors: string[] = []

  const ctrl = createProfileController({
    chats,
    users,
    messages,
    profiles,
    userAvatars,
    collectibleInfos,
    profileUserId,
    profileLoading,
    profileGifts,
    profileGiftsLoading,
    profileAudios,
    profileAudioUrls,
    profileAudiosLoading,
    availableGifts,
    availableGiftsLoading,
    giftImages,
    pendingGiftSend,
    pendingFullInfo,
    ensureChatAvatar: (chatId) => avatarRequests.push(chatId),
    ensureGiftImage: (file) => giftImageRequests.push(file),
    notifyError: (m) => errors.push(m),
    errorMessage: (e) => (e instanceof Error ? e.message : String(e)),
  })

  return {
    ctrl,
    chats,
    users,
    messages,
    profiles,
    userAvatars,
    collectibleInfos,
    profileUserId,
    profileLoading,
    profileGifts,
    profileGiftsLoading,
    profileAudios,
    profileAudioUrls,
    profileAudiosLoading,
    availableGifts,
    availableGiftsLoading,
    giftImages,
    pendingGiftSend,
    pendingFullInfo,
    avatarRequests,
    giftImageRequests,
    errors,
  }
}

beforeEach(() => {
  calls.length = 0
  failing = null
})

describe('profile: collectible usernames', () => {
  test('normalizes, dedupes and requests collectible info once', () => {
    const ctx = makeController()
    ctx.ctrl.loadCollectibleUsernames([' @Durov ', 'durov', '', '  ', 'Collector'])
    ctx.ctrl.loadCollectibleUsernames(['durov', '@collector'])

    expect(calls).toEqual([
      {
        '@type': 'getCollectibleItemInfo',
        type: { '@type': 'collectibleItemTypeUsername', username: 'durov' },
        '@extra': 'collectible:durov',
      },
      {
        '@type': 'getCollectibleItemInfo',
        type: { '@type': 'collectibleItemTypeUsername', username: 'collector' },
        '@extra': 'collectible:collector',
      },
    ])
  })

  test('applyCollectibleItemInfo maps matching extras and ignores others', () => {
    const ctx = makeController()
    ctx.ctrl.applyCollectibleItemInfo({
      '@extra': 'collectible:Durov',
      purchase_date: 100,
      currency: 'USD',
      amount: 500,
      cryptocurrency: 'TON',
      cryptocurrency_amount: '12.5',
      url: 'https://fragment.com/username/durov',
    })
    expect(ctx.collectibleInfos.value.durov).toEqual({
      username: 'durov',
      purchaseDate: 100,
      currency: 'USD',
      amount: 500,
      cryptocurrency: 'TON',
      cryptocurrencyAmount: '12.5',
      url: 'https://fragment.com/username/durov',
    })

    ctx.ctrl.applyCollectibleItemInfo({ '@extra': 'something-else', amount: 1 })
    ctx.ctrl.applyCollectibleItemInfo({ '@extra': 'collectible:', amount: 1 })
    expect(Object.keys(ctx.collectibleInfos.value)).toEqual(['durov'])
  })
})

describe('profile: opening and closing', () => {
  test('openUserProfile shows cached data immediately and requests full info', () => {
    const ctx = makeController()
    ctx.chats.value[1] = {
      id: 1,
      title: 'Chat Title',
      isPrivate: true,
      privateUserId: 5,
      isBot: true,
      avatarUrl: 'http://media/chat-avatar',
    } as ChatItem
    ctx.users.value[5] = 'User Five'

    ctx.ctrl.openUserProfile(5)

    expect(ctx.profileUserId.value).toBe(5)
    expect(ctx.profileLoading.value).toBe(true)
    expect(ctx.profiles.value[5]).toMatchObject({
      id: 5,
      name: 'Chat Title',
      avatarUrl: 'http://media/chat-avatar',
      isBot: true,
    })
    expect(ctx.pendingFullInfo).toEqual([5])
    expect(ctx.avatarRequests).toEqual([1])
    expect(calls.map((c) => c['@type'])).toEqual([
      'getUser',
      'getUserFullInfo',
      'getReceivedGifts',
      'getUserProfileAudios',
    ])
    expect(calls[3]).toEqual({
      '@type': 'getUserProfileAudios',
      user_id: 5,
      offset: 0,
      limit: 50,
      '@extra': 'audios:5',
    })

    ctx.ctrl.closeUserProfile()
    expect(ctx.profileUserId.value).toBeNull()
    expect(ctx.profileLoading.value).toBe(false)
    expect(ctx.profileGifts.value).toEqual([])
    expect(ctx.profileGiftsLoading.value).toBe(false)
  })

  test('openUserProfile ignores empty ids and falls back to the users map', () => {
    const ctx = makeController()
    ctx.ctrl.openUserProfile(undefined)
    expect(ctx.profileUserId.value).toBeNull()
    expect(calls).toEqual([])

    ctx.users.value[8] = 'Fallback Name'
    ctx.ctrl.openUserProfile(8)
    expect(ctx.profiles.value[8]?.name).toBe('Fallback Name')
    expect(ctx.avatarRequests).toEqual([])
  })
})

describe('profile: audio', () => {
  test('applyProfileAudiosUpdate maps items and keeps the completed url', () => {
    const ctx = makeController()
    ctx.profileUserId.value = 5
    ctx.profileAudiosLoading.value = true
    ctx.ctrl.applyProfileAudiosUpdate({
      '@extra': 'audios:5',
      audios: [
        {
          title: 'Track',
          performer: 'Artist',
          duration: 120,
          audio: {
            id: 10,
            size: 2048,
            local: { is_downloading_completed: true, path: 'C:\\files\\track.ogg' },
          },
          album_cover_thumbnail: { file: { id: 11 } },
        },
        { audio: { id: 12, expected_size: 99, local: { is_downloading_completed: false } } },
        { title: 'no file' },
      ],
    })

    expect(ctx.profileAudiosLoading.value).toBe(false)
    expect(ctx.profileAudios.value).toEqual([
      {
        fileId: 10,
        title: 'Track',
        performer: 'Artist',
        duration: 120,
        size: 2048,
        thumbFileId: 11,
        audioUrl: '/tdmedia/?path=' + encodeURIComponent('C:\\files\\track.ogg'),
        downloading: false,
      },
      {
        fileId: 12,
        title: 'Без названия',
        performer: 'Неизвестный исполнитель',
        duration: 0,
        size: 99,
        thumbFileId: undefined,
        audioUrl: undefined,
        downloading: false,
      },
    ])
    expect(ctx.giftImageRequests).toEqual([{ id: 11 }])
  })

  test('applyProfileAudiosUpdate ignores results for another profile', () => {
    const ctx = makeController()
    ctx.profileUserId.value = 6
    ctx.profileAudiosLoading.value = true
    ctx.ctrl.applyProfileAudiosUpdate({
      '@extra': 'audios:5',
      audios: [{ audio: { id: 10 } }],
    })
    expect(ctx.profileAudios.value).toEqual([])
    expect(ctx.profileAudiosLoading.value).toBe(true)
  })

  test('downloadProfileAudio guards duplicates and resets on failure', async () => {
    const ctx = makeController()
    const item: any = { fileId: 10, downloading: false }
    ctx.ctrl.downloadProfileAudio(item)
    expect(item.downloading).toBe(true)
    expect(calls[0]).toEqual({
      '@type': 'downloadFile',
      file_id: 10,
      priority: 32,
      offset: 0,
      limit: 0,
      synchronous: false,
    })
    await Promise.resolve()
    ctx.ctrl.downloadProfileAudio(item)
    expect(calls).toHaveLength(1)

    failing = 'downloadFile'
    const failingItem: any = { fileId: 11, downloading: false }
    ctx.ctrl.downloadProfileAudio(failingItem)
    await Promise.resolve()
    await Promise.resolve()
    expect(failingItem.downloading).toBe(false)

    failing = null
    const done: any = { fileId: 12, downloading: false }
    ctx.ctrl.downloadProfileAudio(done)
    ctx.ctrl.downloadProfileAudio({ fileId: 0, downloading: false } as any)
    expect(calls.filter((c) => c['@type'] === 'downloadFile')).toHaveLength(2)
  })

  test('handleProfileAudioFile updates profile items, urls and message tracks', () => {
    const ctx = makeController()
    ctx.profileAudios.value = [{ fileId: 10, audioUrl: undefined, downloading: true }]
    ctx.messages.value[1] = [
      { id: 1, audioTrack: { fileId: 10, audioUrl: undefined, downloading: true } } as any,
      { id: 2, audioTrack: { fileId: 99, audioUrl: undefined, downloading: false } } as any,
    ]

    ctx.ctrl.handleProfileAudioFile({ id: 10, local: { is_downloading_active: true } })
    expect(ctx.profileAudios.value[0].downloading).toBe(true)
    expect(ctx.messages.value[1][0].audioTrack?.downloading).toBe(true)

    ctx.ctrl.handleProfileAudioFile({
      id: 10,
      local: { is_downloading_completed: true, path: 'C:\\files\\track.ogg' },
    })
    const url = '/tdmedia/?path=' + encodeURIComponent('C:\\files\\track.ogg')
    expect(ctx.profileAudioUrls.value[10]).toBe(url)
    expect(ctx.profileAudios.value[0]).toMatchObject({ audioUrl: url, downloading: false })
    expect(ctx.messages.value[1][0].audioTrack).toMatchObject({ audioUrl: url, downloading: false })
    expect(ctx.messages.value[1][1].audioTrack).toMatchObject({
      fileId: 99,
      audioUrl: undefined,
      downloading: false,
    })
  })
})

describe('profile: gifts', () => {
  test('applyAvailableGiftsUpdate hides non-regular gifts and keeps int64 ids as strings', () => {
    const ctx = makeController()
    ctx.availableGiftsLoading.value = true
    ctx.ctrl.applyAvailableGiftsUpdate({
      gifts: [
        {
          title: 'Bear',
          gift: {
            id: '9007199254740993',
            star_count: 50,
            is_premium: true,
            is_new: true,
            sticker: { emoji: '🧸', thumbnail: { file: { id: 21 } } },
            user_limits: { remaining_count: 3 },
            backdrop: { colors: { center_color: 0x101010, edge_color: 0x202020, text_color: 0xffffff } },
          },
        },
        { title: 'Auction', gift: { id: '2', auction_info: {} } },
        { title: 'Limited', gift: { id: '3', overall_limits: {} } },
        { title: 'Upgradable', gift: { id: '4', upgrade_star_count: 10 } },
        { title: 'Zero', gift: { id: '0' } },
      ],
    })

    expect(ctx.availableGiftsLoading.value).toBe(false)
    expect(ctx.availableGifts.value).toEqual([
      {
        id: '9007199254740993',
        title: 'Bear',
        emoji: '🧸',
        starCount: 50,
        thumbFileId: 21,
        isPremium: true,
        isNew: true,
        isForBirthday: false,
        remaining: 3,
        background: { center: '#101010', edge: '#202020', text: '#ffffff' },
      },
    ])
    expect(ctx.giftImageRequests).toEqual([{ id: 21 }])
  })

  test('applyReceivedGiftsUpdate maps gifts, builds synthetic ids and requests senders', () => {
    const ctx = makeController()
    ctx.profileUserId.value = 5
    ctx.ctrl.loadProfileGifts(5)
    ctx.profileGiftsLoading.value = true

    ctx.ctrl.applyReceivedGiftsUpdate({
      gifts: [
        {
          received_gift_id: '555',
          date: 1700,
          sender_id: { '@type': 'messageSenderUser', user_id: 77 },
          text: { text: 'nice' },
          gift: {
            '@type': 'sentGiftRegular',
            gift: {
              id: 1,
              is_premium: true,
              sticker: { emoji: '🎁', thumbnail: { file: { id: 31 } } },
            },
          },
        },
        {
          received_gift_id: '',
          date: 1800,
          sender_id: { '@type': 'messageSenderChat', chat_id: 88 },
          gift: {
            '@type': 'sentGiftUpgraded',
            gift: {
              id: 2,
              title: 'Unicorn',
              number: 4,
              model: { name: 'unicorn-model', sticker: { emoji: '🦄', sticker: { id: 33 } } },
              backdrop: { name: 'sky', colors: { center_color: 1, edge_color: 2, text_color: 3 } },
            },
          },
        },
        { gift: null },
      ],
    })

    expect(ctx.profileGiftsLoading.value).toBe(false)
    expect(ctx.profileGifts.value).toEqual([
      {
        id: '555',
        emoji: '🎁',
        thumbFileId: 31,
        animFileId: undefined,
        isPremium: true,
        isUpgraded: false,
        title: undefined,
        number: undefined,
        modelName: undefined,
        backdropName: undefined,
        symbolName: undefined,
        date: 1700,
        senderUserId: 77,
        senderChatId: undefined,
        text: 'nice',
        background: undefined,
      },
      {
        id: 'g:2:88:1800',
        emoji: '🦄',
        thumbFileId: undefined,
        animFileId: 33,
        animKind: 'image',
        isPremium: false,
        isUpgraded: true,
        title: 'Unicorn',
        number: 4,
        modelName: 'unicorn-model',
        backdropName: 'sky',
        symbolName: undefined,
        date: 1800,
        senderUserId: undefined,
        senderChatId: 88,
        text: undefined,
        background: { center: '#000001', edge: '#000002', text: '#000003' },
      },
    ])
    expect(ctx.giftImageRequests).toEqual([{ id: 31 }])
    expect(calls.filter((c) => c['@type'] === 'getUser')).toEqual([
      { '@type': 'getUser', user_id: 77 },
    ])
    expect(calls.filter((c) => c['@type'] === 'getChat')).toEqual([
      { '@type': 'getChat', chat_id: 88 },
    ])
  })

  test('applyReceivedGiftsUpdate drops responses for a closed profile', () => {
    const ctx = makeController()
    ctx.profileUserId.value = 5
    ctx.ctrl.loadProfileGifts(5)
    ctx.ctrl.closeUserProfile()
    ctx.ctrl.applyReceivedGiftsUpdate({
      gifts: [{ received_gift_id: '1', gift: { id: 1, sticker: { emoji: '🎁' } } }],
    })
    expect(ctx.profileGifts.value).toEqual([])
  })

  test('applyReceivedGiftsUpdate requests each unknown sender only once', () => {
    const ctx = makeController()
    ctx.profileUserId.value = 5
    ctx.ctrl.loadProfileGifts(5)
    ctx.ctrl.applyReceivedGiftsUpdate({
      gifts: [
        {
          received_gift_id: '1',
          sender_id: { '@type': 'messageSenderUser', user_id: 77 },
          gift: { id: 1, sticker: { emoji: '🎁' } },
        },
      ],
    })
    ctx.ctrl.loadProfileGifts(5)
    ctx.ctrl.applyReceivedGiftsUpdate({
      gifts: [
        {
          received_gift_id: '2',
          sender_id: { '@type': 'messageSenderUser', user_id: 77 },
          gift: { id: 2, sticker: { emoji: '🎁' } },
        },
      ],
    })
    expect(calls.filter((c) => c['@type'] === 'getUser')).toHaveLength(1)
  })

  test('sendProfileGift rejects unavailable gifts and failures', async () => {
    const ctx = makeController()
    expect(await ctx.ctrl.sendProfileGift('1')).toBe(false)
    expect(ctx.errors).toEqual([])

    ctx.profileUserId.value = 5
    ctx.availableGifts.value = [{ id: '1', title: 'Bear' } as any]
    expect(await ctx.ctrl.sendProfileGift('missing')).toBe(false)
    expect(ctx.errors).toEqual(['Этот подарок недоступен — можно отправлять только обычные подарки.'])

    failing = 'sendGift'
    expect(await ctx.ctrl.sendProfileGift('1', '  hi  ')).toBe(false)
    expect(ctx.errors.at(-1)).toBe('sendGift failed')
    expect(ctx.pendingGiftSend.value).toBe(false)
  })

  test('sendProfileGift succeeds and clears the pending flag', async () => {
    const ctx = makeController()
    ctx.profileUserId.value = 5
    ctx.availableGifts.value = [{ id: '1', title: 'Bear' } as any]
    expect(await ctx.ctrl.sendProfileGift('1', '  hi  ')).toBe(true)
    expect(ctx.pendingGiftSend.value).toBe(false)
    expect(calls.at(-1)).toEqual({
      '@type': 'sendGift',
      gift_id: '1',
      owner_id: { '@type': 'messageSenderUser', user_id: 5 },
      text: { '@type': 'formattedText', text: 'hi', entities: [] },
      is_private: false,
      pay_for_upgrade: false,
    })
    ctx.ctrl.closeUserProfile()
  })

  test('loadAvailableGifts skips while loading or cached and resets on error', async () => {
    const ctx = makeController()
    ctx.availableGifts.value = [{ id: '1' } as any]
    ctx.ctrl.loadAvailableGifts()
    expect(calls).toEqual([])

    ctx.ctrl.loadAvailableGifts(true)
    expect(ctx.availableGiftsLoading.value).toBe(true)
    expect(calls).toEqual([{ '@type': 'getAvailableGifts' }])
    ctx.ctrl.loadAvailableGifts()
    expect(calls).toHaveLength(1)

    const fresh = makeController()
    failing = 'getAvailableGifts'
    fresh.ctrl.loadAvailableGifts()
    await Promise.resolve()
    await Promise.resolve()
    expect(fresh.availableGiftsLoading.value).toBe(false)
  })

  test('ensureGiftAnimation requests only uncached animation files', () => {
    const ctx = makeController()
    ctx.ctrl.ensureGiftAnimation(undefined)
    ctx.ctrl.ensureGiftAnimation(0)
    ctx.giftImages.value[5] = 'http://media/5.tgs'
    ctx.ctrl.ensureGiftAnimation(5)
    expect(ctx.giftImageRequests).toEqual([])

    ctx.ctrl.ensureGiftAnimation(6)
    expect(ctx.giftImageRequests).toEqual([{ id: 6 }])
  })
})

describe('profile: gift animation kinds', () => {
  test('maps TGS, WebM and static stickers to animKind', () => {
    const ctx = makeController()
    ctx.profileUserId.value = 5
    ctx.ctrl.loadProfileGifts(5)
    ctx.ctrl.applyReceivedGiftsUpdate({
      gifts: [
        {
          received_gift_id: 'tgs',
          date: 1,
          gift: {
            '@type': 'sentGiftRegular',
            gift: {
              id: 1,
              sticker: {
                emoji: '🎁',
                format: { '@type': 'stickerFormatTgs' },
                sticker: { id: 41 },
                thumbnail: { file: { id: 40 } },
              },
            },
          },
        },
        {
          received_gift_id: 'webm',
          date: 2,
          gift: {
            '@type': 'sentGiftRegular',
            gift: {
              id: 2,
              sticker: {
                emoji: '🎬',
                format: { '@type': 'stickerFormatWebm' },
                sticker: { id: 43 },
                thumbnail: { file: { id: 42 } },
              },
            },
          },
        },
        {
          received_gift_id: 'static',
          date: 3,
          gift: {
            '@type': 'sentGiftRegular',
            gift: {
              id: 3,
              sticker: { emoji: '🧸', thumbnail: { file: { id: 44 } } },
            },
          },
        },
      ],
    })

    expect(ctx.profileGifts.value[0]).toMatchObject({
      animFileId: 41,
      animKind: 'tgs',
      thumbFileId: 40,
    })
    expect(ctx.profileGifts.value[1]).toMatchObject({
      animFileId: 43,
      animKind: 'video',
      thumbFileId: 42,
    })
    expect(ctx.profileGifts.value[2].animFileId).toBeUndefined()
    expect(ctx.profileGifts.value[2].animKind).toBeUndefined()
    expect(ctx.profileGifts.value[2].thumbFileId).toBe(44)
  })
})
