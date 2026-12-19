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
})
