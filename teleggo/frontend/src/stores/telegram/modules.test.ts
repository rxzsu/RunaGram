import { beforeEach, describe, expect, mock, test } from 'bun:test'
import { ref } from 'vue'

const sentCalls: any[] = []
let shouldFailPrivacy = false

mock.module('../../../bindings/teleggo', () => ({
  TeleggoService: {
    SendRaw: async (raw: string) => {
      sentCalls.push(JSON.parse(raw))
    },
    SendPhoto: async (...args: any[]) => {
      sentCalls.push({ '@type': 'SendPhoto', args })
    },
  },
}))

mock.module('../../tdlib/api', () => ({
  tdlib: new Proxy(
    {},
    {
      get: (_target, prop: string) => async (params: any) => {
        if (prop === 'setUserPrivacySettingRules' && shouldFailPrivacy) {
          throw new Error('privacy error')
        }
        sentCalls.push({ '@type': prop, ...(params ?? {}) })
        return undefined
      },
    }
  ),
}))

import { chatListKind, createDirectoryController, userDisplayName } from './directory'
import { cssColor, giftSticker, parsePrivacyMode, unwrapGiftObj } from './helpers'
import { createStickersController } from './stickers'
import { createSettingsPrivacyController } from './settingsPrivacy'
import { createSearchController } from './search'
import type {
  ChatItem,
  MessageItem,
  SavedAnimationItem,
  StickerItem,
  StickerSetSummary,
  UserProfile,
} from './types'

beforeEach(() => {
  sentCalls.length = 0
  shouldFailPrivacy = false
})

describe('directory helpers', () => {
  test('chatListKind recognizes main and archive lists only', () => {
    expect(chatListKind({ '@type': 'chatListMain' })).toBe('main')
    expect(chatListKind({ '@type': 'chatListArchive' })).toBe('archive')
    expect(chatListKind({ '@type': 'chatListFolder' })).toBeNull()
    expect(chatListKind(undefined)).toBeNull()
  })

  test('userDisplayName falls back through name, username, and id', () => {
    expect(userDisplayName({ first_name: 'Ivan', last_name: 'Petrov' })).toBe('Ivan Petrov')
    expect(userDisplayName({ usernames: { active_usernames: ['ivan'] } })).toBe('ivan')
    expect(userDisplayName({ username: 'legacy_ivan' })).toBe('legacy_ivan')
    expect(userDisplayName({ id: 42 })).toBe('User 42')
    expect(userDisplayName({})).toBe('Пользователь')
  })

  test('applyChatPositions manages main/archive order and clears zero orders', () => {
    const mainPositions = new Map<number, { order: string; isPinned: boolean }>()
    const archivePositions = new Map<number, { order: string; isPinned: boolean }>()
    const dir = createDirectoryController({
      chats: ref<Record<number, ChatItem>>({}),
      users: ref<Record<number, string>>({}),
      userStatuses: ref<Record<number, string>>({}),
      botUserIds: ref<Set<number>>(new Set()),
      profiles: ref<Record<number, UserProfile>>({}),
      userAvatars: ref<Record<number, string>>({}),
      profileUserId: ref<number | null>(null),
      me: ref(null),
      mainMembers: new Set<number>(),
      archiveMembers: new Set<number>(),
      mainPositions,
      archivePositions,
      chatAvatarFiles: new Map<number, any>(),
      chatNotifSettings: new Map<number, any>(),
      forwardUserIds: new Set<number>(),
      giftSenderUsers: new Set<number>(),
      ensureAvatar: () => {},
      ensureUserAvatar: () => {},
      loadCollectibleUsernames: () => {},
      finishProfileLoading: () => {},
    })

    expect(
      dir.applyChatPositions(1, [
        { list: { '@type': 'chatListMain' }, order: '100', is_pinned: true },
        { list: { '@type': 'chatListFolder' }, order: '999', is_pinned: false },
      ])
    ).toBe(true)
    expect(mainPositions.get(1)).toEqual({ order: '100', isPinned: true })

    dir.applyChatPositions(1, [{ list: { '@type': 'chatListMain' }, order: '0', is_pinned: false }])
    expect(mainPositions.has(1)).toBe(false)

    dir.applyChatPositions(2, [{ list: { '@type': 'chatListArchive' }, order: '50', is_pinned: false }])
    expect(archivePositions.has(2)).toBe(true)
    expect(dir.applyChatPositions(2, [])).toBe(true)
    expect(archivePositions.has(2)).toBe(false)
  })

  test('applyChat keeps existing membership when updateNewChat sends empty chat_lists', () => {
    const chats = ref<Record<number, ChatItem>>({})
    const mainMembers = new Set<number>([10])
    const archiveMembers = new Set<number>()
    const mainPositions = new Map<number, { order: string; isPinned: boolean }>([
      [10, { order: '777', isPinned: true }],
    ])
    const dir = createDirectoryController({
      chats,
      users: ref<Record<number, string>>({}),
      userStatuses: ref<Record<number, string>>({}),
      botUserIds: ref<Set<number>>(new Set()),
      profiles: ref<Record<number, UserProfile>>({}),
      userAvatars: ref<Record<number, string>>({}),
      profileUserId: ref<number | null>(null),
      me: ref(null),
      mainMembers,
      archiveMembers,
      mainPositions,
      archivePositions: new Map(),
      chatAvatarFiles: new Map(),
      chatNotifSettings: new Map(),
      forwardUserIds: new Set(),
      giftSenderUsers: new Set(),
      ensureAvatar: () => {},
      ensureUserAvatar: () => {},
      loadCollectibleUsernames: () => {},
      finishProfileLoading: () => {},
    })

    dir.applyChat({
      id: 10,
      title: 'Saved',
      chat_lists: [],
      type: { '@type': 'chatTypePrivate', user_id: 10 },
    })

    expect(chats.value[10]?.inMainList).toBe(true)
    expect(chats.value[10]?.isPinned).toBe(true)
    expect(chats.value[10]?.order).toBe('777')
  })
})

describe('telegram store helpers', () => {
  test('cssColor formats integer RGB values as hex', () => {
    expect(cssColor(0x0a1b2c)).toBe('#0a1b2c')
    expect(cssColor(0)).toBe('#000000')
  })

  test('parsePrivacyMode maps TDLib rules accurately', () => {
    expect(parsePrivacyMode({ rules: [{ '@type': 'userPrivacySettingRuleAllowAll' }] })).toBe('all')
    expect(parsePrivacyMode({ rules: [{ '@type': 'userPrivacySettingRuleAllowContacts' }] })).toBe(
      'contacts'
    )
    expect(parsePrivacyMode({ rules: [{ '@type': 'userPrivacySettingRuleRestrictAll' }] })).toBe(
      'nobody'
    )
    expect(parsePrivacyMode({})).toBe('nobody')
  })

  test('unwrapGiftObj and giftSticker support regular and upgraded gift shapes', () => {
    const inner = { sticker: { emoji: '🎁' } }
    expect(unwrapGiftObj({ '@type': 'sentGiftRegular', gift: inner })).toBe(inner)
    expect(unwrapGiftObj({ '@type': 'sentGiftUpgraded', gift: inner })).toBe(inner)
    expect(unwrapGiftObj(inner)).toBe(inner)
    expect(unwrapGiftObj(null)).toEqual({})
    expect(giftSticker({ model: { sticker: { emoji: '✨' } }, sticker: { emoji: '🎁' } })).toEqual({
      emoji: '✨',
    })
    expect(giftSticker(inner)).toEqual({ emoji: '🎁' })
  })
})

describe('stickers controller', () => {
  test('maps animations, sticker sets, and individual sticker formats', () => {
    const stickerSets = ref<StickerSetSummary[]>([])
    const stickerSetItems = ref<Record<string, StickerItem[]>>({})
    const stickerSetsLoading = ref(true)
    const savedAnimations = ref<SavedAnimationItem[]>([])
    const savedAnimationsLoading = ref(true)
    const giftImages = ref<Record<number, string>>({})
    const requestedThumbs: number[] = []

    const ctrl = createStickersController({
      stickerSets,
      stickerSetItems,
      stickerSetsLoading,
      savedAnimations,
      savedAnimationsLoading,
      giftImages,
      activeTopicId: ref(null),
      ensureGiftImage: (file) => requestedThumbs.push(file.id),
    })

    ctrl.applyAnimationsUpdate({
      animations: [
        { animation: { id: 1 }, thumbnail: { file: { id: 11 } }, width: 200, height: 150, duration: 3 },
        { width: 100 }, // missing animation.id should be skipped
      ],
    })
    expect(savedAnimationsLoading.value).toBe(false)
    expect(savedAnimations.value).toEqual([
      { fileId: 1, thumbFileId: 11, width: 200, height: 150, duration: 3 },
    ])

    ctrl.applyStickerSetsUpdate({
      sets: [
        { id: '123', title: 'Cats', thumbnail: { file: { id: 22 } } },
        { title: 'NoId' },
      ],
    })
    expect(stickerSetsLoading.value).toBe(false)
    expect(stickerSets.value).toEqual([{ id: '123', title: 'Cats', thumbFileId: 22 }])

    ctrl.applyStickerSetUpdate({
      id: '123',
      stickers: [
        { sticker: { id: 101 }, format: { '@type': 'stickerFormatTgs' }, emoji: '😺' },
        { sticker: { id: 102 }, format: { '@type': 'stickerFormatWebm' }, emoji: '🔥' },
      ],
    })
    expect(stickerSetItems.value['123']).toEqual([
      { fileId: 101, thumbFileId: 101, width: 512, height: 512, emoji: '😺', isAnimated: true, isVideo: false },
      { fileId: 102, thumbFileId: 102, width: 512, height: 512, emoji: '🔥', isAnimated: false, isVideo: true },
    ])
    expect(requestedThumbs).toEqual([11, 22])
  })
})

describe('settingsPrivacy controller', () => {
  test('optimistically updates privacy rule and rolls back on failure', async () => {
    const privacyRules = ref<Record<string, 'all' | 'contacts' | 'nobody'>>({
      privacySettingShowStatus: 'all',
    })
    const privacySaving = ref<Record<string, boolean>>({})
    const errors: string[] = []

    const ctrl = createSettingsPrivacyController({
      activeSessions: ref<any[]>([]),
      privacyRules,
      privacyLoading: ref(false),
      privacySaving,
      storageSizeBytes: ref<number | null>(null),
      notifyError: (m) => errors.push(m),
    })

    await ctrl.setPrivacySetting('privacySettingShowStatus', 'contacts')
    expect(privacyRules.value.privacySettingShowStatus).toBe('contacts')
    expect(privacySaving.value.privacySettingShowStatus).toBe(false)

    shouldFailPrivacy = true
    await ctrl.setPrivacySetting('privacySettingShowStatus', 'nobody')
    expect(privacyRules.value.privacySettingShowStatus).toBe('contacts')
    expect(errors.length).toBe(1)
  })
})

describe('search controller', () => {
  test('applies results only for the active chat and latest sequence', () => {
    const activeChatId = ref<number | null>(55)
    const chatSearchResults = ref<MessageItem[]>([])
    const chatSearchLoading = ref(false)
    const chatSearchTotal = ref(0)

    const ctrl = createSearchController({
      activeChatId,
      activeTopicId: ref(null),
      chatSearchResults,
      chatSearchLoading,
      chatSearchTotal,
      mapMessage: (m) => ({
        id: m.id,
        chatId: m.chat_id,
        isOutgoing: false,
        text: m.text,
        date: 1,
      }),
    })

    ctrl.searchChatMessages(55, 'hello')
    expect(chatSearchLoading.value).toBe(true)

    // Stale seq should be ignored
    ctrl.applySearchResponse('search:55:999', { messages: [{ id: 1, chat_id: 55, text: 'stale' }], total_count: 1 })
    expect(chatSearchResults.value).toEqual([])
    expect(chatSearchLoading.value).toBe(true)

    // Matching seq should update state
    ctrl.applySearchResponse('search:55:1', { messages: [{ id: 2, chat_id: 55, text: 'match' }], total_count: 7 })
    expect(chatSearchResults.value.map((m) => m.text)).toEqual(['match'])
    expect(chatSearchTotal.value).toBe(7)
    expect(chatSearchLoading.value).toBe(false)
  })

  test('empty query clears results and does not send a request', () => {
    const chatSearchResults = ref<MessageItem[]>([{ id: 1 } as MessageItem])
    const chatSearchLoading = ref(true)
    const chatSearchTotal = ref(5)
    const ctrl = createSearchController({
      activeChatId: ref(55),
      activeTopicId: ref(null),
      chatSearchResults,
      chatSearchLoading,
      chatSearchTotal,
      mapMessage: (m) => m,
    })

    ctrl.searchChatMessages(55, '   ')
    expect(chatSearchResults.value).toEqual([])
    expect(chatSearchTotal.value).toBe(0)
    expect(chatSearchLoading.value).toBe(false)
    expect(sentCalls).toEqual([])
  })

  test('includes forum topic in the request and filters failing mappings', () => {
    const chatSearchResults = ref<MessageItem[]>([])
    const chatSearchLoading = ref(false)
    const chatSearchTotal = ref(0)
    const ctrl = createSearchController({
      activeChatId: ref(55),
      activeTopicId: ref(9),
      chatSearchResults,
      chatSearchLoading,
      chatSearchTotal,
      mapMessage: (m) => {
        if (m.id === 2) throw new Error('bad message')
        return { id: m.id, chatId: m.chat_id, isOutgoing: false, text: m.text, date: 1 }
      },
    })

    ctrl.searchChatMessages(55, '  query  ')
    expect(sentCalls[0]).toMatchObject({
      '@type': 'searchChatMessages',
      chat_id: 55,
      topic_id: { '@type': 'messageTopicForum', forum_topic_id: 9 },
      query: 'query',
      '@extra': 'search:55:1',
    })

    ctrl.applySearchResponse('search:55:1', {
      messages: [{ id: 1, chat_id: 55, text: 'ok' }, { id: 2, chat_id: 55, text: 'bad' }, null],
    })
    expect(chatSearchResults.value.map((m) => m.id)).toEqual([1])
    // Without total_count the result count is used.
    expect(chatSearchTotal.value).toBe(1)
  })

  test('clearChatSearch invalidates an in-flight response', () => {
    const chatSearchResults = ref<MessageItem[]>([])
    const chatSearchLoading = ref(false)
    const chatSearchTotal = ref(0)
    const ctrl = createSearchController({
      activeChatId: ref(55),
      activeTopicId: ref(null),
      chatSearchResults,
      chatSearchLoading,
      chatSearchTotal,
      mapMessage: (m) => m,
    })

    ctrl.searchChatMessages(55, 'hello')
    ctrl.clearChatSearch()
    ctrl.applySearchResponse('search:55:1', {
      messages: [{ id: 1, chat_id: 55, text: 'late' }],
      total_count: 1,
    })
    expect(chatSearchResults.value).toEqual([])
    expect(chatSearchTotal.value).toBe(0)
    expect(chatSearchLoading.value).toBe(false)
  })
})

describe('directory controller', () => {
  function makeDirectory() {
    const chats = ref<Record<number, ChatItem>>({})
    const users = ref<Record<number, string>>({})
    const userStatuses = ref<Record<number, string>>({})
    const botUserIds = ref<Set<number>>(new Set())
    const profiles = ref<Record<number, UserProfile>>({})
    const userAvatars = ref<Record<number, string>>({})
    const profileUserId = ref<number | null>(null)
    const mainMembers = new Set<number>()
    const archiveMembers = new Set<number>()
    const mainPositions = new Map<number, { order: string; isPinned: boolean }>()
    const archivePositions = new Map<number, { order: string; isPinned: boolean }>()
    const chatAvatarFiles = new Map<number, any>()
    const chatNotifSettings = new Map<number, any>()
    const avatarRequests: number[] = []
    const userAvatarRequests: number[] = []
    const collectibleRequests: string[][] = []
    let profileFinished = 0

    const dir = createDirectoryController({
      chats,
      users,
      userStatuses,
      botUserIds,
      profiles,
      userAvatars,
      profileUserId,
      me: ref(null),
      mainMembers,
      archiveMembers,
      mainPositions,
      archivePositions,
      chatAvatarFiles,
      chatNotifSettings,
      forwardUserIds: new Set(),
      giftSenderUsers: new Set(),
      ensureAvatar: (chatId) => avatarRequests.push(chatId),
      ensureUserAvatar: (userId) => userAvatarRequests.push(userId),
      loadCollectibleUsernames: (list) => collectibleRequests.push(list),
      finishProfileLoading: () => {
        profileFinished += 1
      },
    })

    return {
      dir,
      chats,
      users,
      userStatuses,
      botUserIds,
      profiles,
      userAvatars,
      profileUserId,
      mainMembers,
      archiveMembers,
      mainPositions,
      archivePositions,
      chatAvatarFiles,
      avatarRequests,
      userAvatarRequests,
      collectibleRequests,
      profileFinished: () => profileFinished,
    }
  }

  test('refreshChatListState prefers archive membership and applies positions', () => {
    const ctx = makeDirectory()
    ctx.chats.value[1] = { id: 1, title: 'A', isPinned: true, order: '1' } as ChatItem
    ctx.mainMembers.add(1)
    ctx.archiveMembers.add(1)
    ctx.archivePositions.set(1, { order: '77', isPinned: true })
    ctx.dir.refreshChatListState(1)
    expect(ctx.chats.value[1]).toMatchObject({
      isArchived: true,
      inArchiveList: true,
      inMainList: false,
      order: '77',
      isPinned: true,
    })

    ctx.archiveMembers.delete(1)
    ctx.dir.refreshChatListState(1)
    expect(ctx.chats.value[1]).toMatchObject({ inMainList: true, isPinned: false })
  })

  test('applyUser updates names, statuses, bots and materializes only wanted profiles', () => {
    const ctx = makeDirectory()
    ctx.chats.value[1] = { id: 1, isPrivate: true, privateUserId: 42, isBot: false } as ChatItem

    ctx.dir.applyUser({
      id: 42,
      first_name: 'Bot',
      type: { '@type': 'userTypeBot' },
      status: { '@type': 'userStatusOnline' },
      usernames: { active_usernames: ['bot'], editable_username: 'bot' },
      profile_photo: { small: { id: 900 } },
    })

    expect(ctx.users.value[42]).toBe('Bot')
    expect(ctx.userStatuses.value[42]).toBe('в сети')
    expect(ctx.botUserIds.value.has(42)).toBe(true)
    expect(ctx.chats.value[1].isBot).toBe(true)
    // No profile is open, so no profile object or avatar download is created.
    expect(ctx.profiles.value[42]).toBeUndefined()
    expect(ctx.userAvatarRequests).toEqual([])

    ctx.profileUserId.value = 42
    ctx.dir.applyUser({
      id: 42,
      first_name: 'Bot',
      type: { '@type': 'userTypeBot' },
      status: { '@type': 'userStatusOnline' },
      usernames: { active_usernames: ['bot', 'collectible_name'], editable_username: 'bot' },
      profile_photo: { small: { id: 900 } },
    })

    expect(ctx.profiles.value[42]).toMatchObject({
      id: 42,
      name: 'Bot',
      isBot: true,
      photoFileId: 900,
    })
    expect(ctx.collectibleRequests).toEqual([['collectible_name']])
    expect(ctx.userAvatarRequests).toEqual([42])
    expect(ctx.profileFinished()).toBe(1)
  })

  test('applyUserFullInfo keeps only opened profiles and requests the photo', () => {
    const ctx = makeDirectory()
    ctx.dir.applyUserFullInfo(7, { bio: { text: 'hidden' } })
    expect(ctx.profiles.value[7]).toBeUndefined()

    ctx.profileUserId.value = 7
    ctx.users.value[7] = 'Seven'
    const month = new Date(2024, 4, 1).toLocaleDateString('ru-RU', { month: 'long' })
    ctx.dir.applyUserFullInfo(7, {
      bio: { text: 'hello' },
      birthdate: { day: 5, month: 5, year: 1990 },
      group_in_common_count: 3,
      gift_count: 2,
      can_be_called: true,
      personal_photo: { small: { id: 901 } },
    })

    expect(ctx.profiles.value[7]).toMatchObject({
      id: 7,
      name: 'Seven',
      bio: 'hello',
      birthdate: `5 ${month} 1990`,
      commonChats: 3,
      giftCount: 2,
      canBeCalled: true,
      photoFileId: 901,
    })
    expect(ctx.userAvatarRequests).toEqual([7])
    expect(ctx.profileFinished()).toBe(1)
  })
})

describe('search pagination', () => {
  function makeSearch() {
    const chatSearchResults = ref<MessageItem[]>([])
    const chatSearchLoading = ref(false)
    const chatSearchTotal = ref(0)
    const ctrl = createSearchController({
      activeChatId: ref(55),
      activeTopicId: ref(null),
      chatSearchResults,
      chatSearchLoading,
      chatSearchTotal,
      mapMessage: (m) => ({ id: m.id, chatId: m.chat_id, isOutgoing: false, text: m.text, date: 1 }),
    })
    return { ctrl, chatSearchResults, chatSearchLoading, chatSearchTotal }
  }

  test('loads pages of 20 and appends results without duplicates', () => {
    const ctx = makeSearch()
    ctx.ctrl.searchChatMessages(55, 'hi')
    expect(sentCalls[0]).toMatchObject({
      '@type': 'searchChatMessages',
      chat_id: 55,
      query: 'hi',
      from_message_id: 0,
      limit: 20,
      '@extra': 'search:55:1',
    })

    ctx.ctrl.applySearchResponse('search:55:1', {
      messages: [{ id: 10, chat_id: 55, text: 'a' }, { id: 9, chat_id: 55, text: 'b' }],
      total_count: 4,
      next_from_message_id: 9,
    })
    expect(ctx.chatSearchResults.value.map((m) => m.id)).toEqual([10, 9])
    expect(ctx.chatSearchTotal.value).toBe(4)
    expect(ctx.ctrl.chatSearchHasMore.value).toBe(true)

    ctx.ctrl.loadMoreChatSearch()
    expect(sentCalls[1]).toMatchObject({
      '@type': 'searchChatMessages',
      from_message_id: 9,
      limit: 20,
      '@extra': 'search:55:1',
    })
    expect(ctx.ctrl.chatSearchLoadingMore.value).toBe(true)
    // A second load while the page is in flight is ignored.
    ctx.ctrl.loadMoreChatSearch()
    expect(sentCalls).toHaveLength(2)

    ctx.ctrl.applySearchResponse('search:55:1', {
      messages: [
        { id: 9, chat_id: 55, text: 'dup' },
        { id: 8, chat_id: 55, text: 'c' },
        { id: 7, chat_id: 55, text: 'd' },
      ],
      total_count: 4,
      next_from_message_id: 0,
    })
    expect(ctx.chatSearchResults.value.map((m) => m.id)).toEqual([10, 9, 8, 7])
    expect(ctx.ctrl.chatSearchHasMore.value).toBe(false)
    expect(ctx.ctrl.chatSearchLoadingMore.value).toBe(false)

    // Nothing left to load.
    ctx.ctrl.loadMoreChatSearch()
    expect(sentCalls).toHaveLength(2)
  })

  test('hasMore stays true until total_count is reached and resets on clear', () => {
    const ctx = makeSearch()
    ctx.ctrl.searchChatMessages(55, 'hi')
    ctx.ctrl.applySearchResponse('search:55:1', {
      messages: [{ id: 10, chat_id: 55, text: 'a' }],
      total_count: 30,
      next_from_message_id: 10,
    })
    expect(ctx.ctrl.chatSearchHasMore.value).toBe(true)

    ctx.ctrl.clearChatSearch()
    expect(ctx.ctrl.chatSearchHasMore.value).toBe(false)
    expect(ctx.ctrl.chatSearchLoadingMore.value).toBe(false)
    expect(ctx.chatSearchResults.value).toEqual([])
    ctx.ctrl.loadMoreChatSearch()
    expect(sentCalls).toHaveLength(1)

    // A new query resets pagination and starts from the first page.
    ctx.ctrl.searchChatMessages(55, 'other')
    expect(sentCalls[1]).toMatchObject({ query: 'other', from_message_id: 0, limit: 20 })
  })
})

describe('giftAnimKind', () => {
  test('maps sticker formats to animation kinds', async () => {
    const { giftAnimKind } = await import('./helpers')
    expect(giftAnimKind({ format: { '@type': 'stickerFormatTgs' }, sticker: { id: 1 } })).toBe('tgs')
    expect(giftAnimKind({ format: { '@type': 'stickerFormatWebm' }, sticker: { id: 2 } })).toBe('video')
    expect(giftAnimKind({ format: { '@type': 'stickerFormatWebp' }, sticker: { id: 3 } })).toBe('image')
    expect(giftAnimKind({ sticker: { id: 4 } })).toBe('image')
    expect(giftAnimKind({ thumbnail: { file: { id: 5 } } })).toBeUndefined()
    expect(giftAnimKind(null)).toBeUndefined()
  })
})

describe('stickers: sending payloads', () => {
  function makeStickers(activeTopicId: number | null = null) {
    return createStickersController({
      stickerSets: ref<StickerSetSummary[]>([]),
      stickerSetItems: ref<Record<string, StickerItem[]>>({}),
      stickerSetsLoading: ref(false),
      savedAnimations: ref<SavedAnimationItem[]>([]),
      savedAnimationsLoading: ref(false),
      giftImages: ref<Record<number, string>>({}),
      activeTopicId: ref(activeTopicId),
      ensureGiftImage: () => {},
    })
  }

  test('sendSticker wraps the file in inputSticker and keeps the emoji', async () => {
    const ctrl = makeStickers()
    await ctrl.sendSticker(10, {
      fileId: 501,
      thumbFileId: 501,
      width: 512,
      height: 512,
      emoji: '😺',
      isAnimated: true,
      isVideo: false,
    })
    expect(sentCalls.at(-1)).toEqual({
      '@type': 'sendMessage',
      chat_id: 10,
      input_message_content: {
        '@type': 'inputMessageSticker',
        sticker: {
          '@type': 'inputSticker',
          sticker: { '@type': 'inputFileId', id: 501 },
          thumbnail: null,
          width: 512,
          height: 512,
        },
        emoji: '😺',
      },
    })
  })

  test('sendAnimation wraps the file in inputAnimation and passes the forum topic', async () => {
    const ctrl = makeStickers(7)
    await ctrl.sendAnimation(10, {
      fileId: 601,
      thumbFileId: 600,
      width: 320,
      height: 240,
      duration: 3,
    })
    expect(sentCalls.at(-1)).toEqual({
      '@type': 'sendMessage',
      chat_id: 10,
      topic_id: { '@type': 'messageTopicForum', forum_topic_id: 7 },
      input_message_content: {
        '@type': 'inputMessageAnimation',
        animation: {
          '@type': 'inputAnimation',
          animation: { '@type': 'inputFileId', id: 601 },
          thumbnail: null,
          added_sticker_file_ids: [],
          duration: 3,
          width: 320,
          height: 240,
        },
        caption: null,
        show_caption_above_media: false,
        has_spoiler: false,
      },
    })
  })
})

describe('stickers: sending payloads', () => {
  function makeStickers(activeTopicId: number | null = null) {
    return createStickersController({
      stickerSets: ref<StickerSetSummary[]>([]),
      stickerSetItems: ref<Record<string, StickerItem[]>>({}),
      stickerSetsLoading: ref(false),
      savedAnimations: ref<SavedAnimationItem[]>([]),
      savedAnimationsLoading: ref(false),
      giftImages: ref<Record<number, string>>({}),
      activeTopicId: ref(activeTopicId),
      ensureGiftImage: () => {},
    })
  }

  test('sendSticker wraps the file in inputSticker and keeps the emoji', async () => {
    const ctrl = makeStickers()
    await ctrl.sendSticker(10, {
      fileId: 501,
      thumbFileId: 501,
      width: 512,
      height: 512,
      emoji: '😺',
      isAnimated: true,
      isVideo: false,
    })
    expect(sentCalls.at(-1)).toEqual({
      '@type': 'sendMessage',
      chat_id: 10,
      input_message_content: {
        '@type': 'inputMessageSticker',
        sticker: {
          '@type': 'inputSticker',
          sticker: { '@type': 'inputFileId', id: 501 },
          thumbnail: null,
          width: 512,
          height: 512,
        },
        emoji: '😺',
      },
    })
  })

  test('sendAnimation wraps the file in inputAnimation and passes the forum topic', async () => {
    const ctrl = makeStickers(7)
    await ctrl.sendAnimation(10, {
      fileId: 601,
      thumbFileId: 600,
      width: 320,
      height: 240,
      duration: 3,
    })
    expect(sentCalls.at(-1)).toEqual({
      '@type': 'sendMessage',
      chat_id: 10,
      topic_id: { '@type': 'messageTopicForum', forum_topic_id: 7 },
      input_message_content: {
        '@type': 'inputMessageAnimation',
        animation: {
          '@type': 'inputAnimation',
          animation: { '@type': 'inputFileId', id: 601 },
          thumbnail: null,
          added_sticker_file_ids: [],
          duration: 3,
          width: 320,
          height: 240,
        },
        caption: null,
        show_caption_above_media: false,
        has_spoiler: false,
      },
    })
  })
})
