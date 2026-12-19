import { defineStore } from 'pinia'
import { ref, shallowRef, triggerRef, computed } from 'vue'
import { Events } from '@wailsio/runtime'
import { TeleggoService } from '../../bindings/teleggo'
import { tdlib } from '../tdlib/api'
import { useSettingsStore } from './settings'
import {
  formatChatAction,
  formatUserStatus,
  historyKey,
  lastMessageInfo,
  parseReactions,
  toTopicId,
} from '../utils/telegram'
import {
  formatTextHtml,
  renderRichBlocks,
  richMessagePlainText,
  type CustomEmojiAsset,
} from '../utils/richtext'
import { createMediaController } from './telegram/media'
import { createCustomEmojiController } from './telegram/customEmoji'
import { createStickersController } from './telegram/stickers'
import { createSettingsPrivacyController } from './telegram/settingsPrivacy'
import { createProfileController } from './telegram/profile'
import { createSearchController } from './telegram/search'
import { createPinnedController } from './telegram/pinned'
import { createMessageMapper } from './telegram/messageMapper'
import { createChatActionsController } from './telegram/chatActions'
import { chatListKind, createDirectoryController, userDisplayName } from './telegram/directory'
import { createComposerController } from './telegram/composer'
import type {
  AuthState,
  CatalogGift,
  ChatItem,
  CollectibleInfo,
  ForumTopicItem,
  ForwardInfo,
  GiftBackground,
  MessageItem,
  ProfileAudio,
  ProfileGift,
  SavedAnimationItem,
  StickerItem,
  StickerSetSummary,
  UserProfile,
} from './telegram/types'

export type {
  AuthState,
  CatalogGift,
  ChatItem,
  CollectibleInfo,
  ForumTopicItem,
  ForwardInfo,
  GiftBackground,
  MessageItem,
  ProfileAudio,
  ProfileGift,
  SavedAnimationItem,
  StickerItem,
  StickerSetSummary,
  UserProfile,
} from './telegram/types'

// History page sizes.
const HISTORY_PAGE = 80
const HISTORY_MORE = 50

export const useTelegramStore = defineStore('telegram', () => {
  const authState = ref<AuthState>('uninitialized')
  const sessionStartSec = Math.floor(Date.now() / 1000)
  const authError = ref('')
  const lastError = ref('')
  const qrLink = ref('')
  const chats = ref<Record<number, ChatItem>>({})
  const activeChatId = ref<number | null>(null)
  const activeForumChatId = ref<number | null>(null)
  const activeTopicId = ref<number | null>(null)
  const topics = ref<Record<number, ForumTopicItem[]>>({})
  const users = ref<Record<number, string>>({})
  const userStatuses = ref<Record<number, string>>({})
  const typingChats = ref<Record<number, string>>({})
  const botUserIds = ref<Set<number>>(new Set())
  // Messages are kept in a shallowRef: every MessageItem is already a
  // shallowReactive proxy (see messageMapper), so field updates notify on their
  // own, while the record and its arrays stay raw — no proxies for thousands
  // of list entries. Structural changes go through the helpers below.
  const messages = shallowRef<Record<number, MessageItem[]>>({})

  function setChatMessages(chatId: number, list: MessageItem[]) {
    messages.value[chatId] = list
    triggerRef(messages)
  }

  function touchMessages() {
    triggerRef(messages)
  }
  const pinnedMessages = ref<Record<number, MessageItem | null>>({})
  const allPinnedMessages = ref<Record<number, MessageItem[]>>({})
  const pinnedMessagesLoading = ref<Record<number, boolean>>({})
  const pinnedMessagesError = ref<Record<number, string>>({})
  const activeVideoNote = ref<{ msgId: number; senderName: string; currentTime: number; duration: number; progress: number } | null>(null)
  const activeSessions = shallowRef<any[]>([])
  const chatSearchResults = shallowRef<MessageItem[]>([])
  const chatSearchLoading = ref(false)
  const chatSearchTotal = ref(0)
  // Total number of messages in the active chat/topic, keyed by historyKey().
  const chatMessageCounts = ref<Record<string, number>>({})
  const privacyRules = ref<Record<string, 'all' | 'contacts' | 'nobody'>>({})
  const privacyLoading = ref(false)
  const privacySaving = ref<Record<string, boolean>>({})
  const storageSizeBytes = ref<number | null>(null)
  const replyPreviews = ref<Record<string, MessageItem>>({})
  const me = ref<{ id: number; name: string; username?: string; phone?: string } | null>(null)
  const profiles = ref<Record<number, UserProfile>>({})
  const collectibleInfos = ref<Record<string, CollectibleInfo>>({})
  // Avatars of users that are shown outside a full profile (forwards, gift
  // senders, own account). Kept apart from `profiles` so startup does not
  // create a profile object for every user in the account.
  const userAvatars = ref<Record<number, string>>({})
  const profileUserId = ref<number | null>(null)
  const profileLoading = ref(false)
  const profileGifts = shallowRef<ProfileGift[]>([])
  const profileGiftsLoading = ref(false)
  const profileAudios = ref<ProfileAudio[]>([])
  const profileAudioUrls = ref<Record<number, string>>({})
  const profileAudiosLoading = ref(false)
  const stickerSets = shallowRef<StickerSetSummary[]>([])
  const stickerSetItems = ref<Record<string, StickerItem[]>>({})
  const stickerSetsLoading = ref(false)
  const savedAnimations = shallowRef<SavedAnimationItem[]>([])
  const savedAnimationsLoading = ref(false)
  const availableGifts = shallowRef<CatalogGift[]>([])
  const availableGiftsLoading = ref(false)
  const giftImages = ref<Record<number, string>>({})
  // Downloaded custom / animated emoji assets keyed by custom_emoji_id (string,
  // because TDLib encodes int64 as JSON strings).
  const customEmojiAssets = ref<Record<string, CustomEmojiAsset>>({})
  const starBalance = ref(0)
  const pendingGiftSend = ref(false)
  const replyingTo = ref<MessageItem | null>(null)
  const searchQuery = ref('')
  const activeTab = ref<'all' | 'private' | 'groups' | 'channels' | 'unread' | 'archive'>('all')

  const media = createMediaController(chats, messages, profiles, giftImages, userAvatars)
  const {
    cacheMedia,
    getCachedMedia,
    findMessage,
    ensureMessagePhoto,
    trackMessagePhoto,
    ensureFullPhoto,
    ensureAvatar,
    ensureUserAvatar,
    loadVideoNote,
    ensureGiftImage,
    trackFileField,
    requestFileDownload,
    localMediaUrl,
  } = media

  // ---- Custom / animated emoji -------------------------------------------
  const {
    customEmojiIdOf,
    registerCustomEmojiSticker,
    registerCustomEmojis,
    handleCustomEmojiFile,
    applyCustomEmojiStickers,
    resetCustomEmojiState,
  } = createCustomEmojiController({
    customEmojiAssets,
    getCachedMedia,
    cacheMedia,
    localMediaUrl,
    requestFileDownload,
  })

  // ---- Stickers & saved GIFs ---------------------------------------------
  const {
    loadSavedAnimations,
    ensurePickerAsset,
    sendAnimation,
    loadInstalledStickerSets,
    loadStickerSet,
    sendSticker,
    applyAnimationsUpdate,
    applyStickerSetsUpdate,
    applyStickerSetUpdate,
  } = createStickersController({
    stickerSets,
    stickerSetItems,
    stickerSetsLoading,
    savedAnimations,
    savedAnimationsLoading,
    giftImages,
    activeTopicId,
    ensureGiftImage,
  })

  // ---- Sessions, privacy rules & storage ---------------------------------
  const {
    loadPrivacySettings,
    setPrivacySetting,
    applyPrivacyRulesResponse,
    applyPrivacyRulesUpdate,
    loadActiveSessions,
    terminateSession,
    terminateAllOtherSessions,
    applySessionsUpdate,
    loadStorageStats,
    clearStorage,
    applyStorageStatsUpdate,
  } = createSettingsPrivacyController({
    activeSessions,
    privacyRules,
    privacyLoading,
    privacySaving,
    storageSizeBytes,
    notifyError: (msg) => notifyError(msg),
  })

  const pendingFullInfo: number[] = []

  // ---- Profiles, collectibles, gifts & profile audio ---------------------
  const {
    giftSenderUsers,
    giftSenderChats,
    finishProfileLoading,
    loadCollectibleUsernames,
    applyCollectibleItemInfo,
    openUserProfile,
    closeUserProfile,
    handleProfileAudioFile,
    loadProfileAudios,
    applyProfileAudiosUpdate,
    downloadProfileAudio,
    giftBackground,
    loadProfileGifts,
    applyReceivedGiftsUpdate,
    ensureGiftAnimation,
    loadAvailableGifts,
    applyAvailableGiftsUpdate,
    sendProfileGift,
    resetProfileState,
  } = createProfileController({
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
    ensureChatAvatar: (id) => ensureChatAvatar(id),
    ensureGiftImage,
    notifyError: (msg) => notifyError(msg),
    errorMessage: (e) => errorMessage(e),
  })

  // ---- In-chat search ----------------------------------------------------
  const {
    searchChatMessages,
    loadMoreChatSearch,
    clearChatSearch,
    applySearchResponse,
    chatSearchLoadingMore,
    chatSearchHasMore,
  } = createSearchController({
    activeChatId,
    activeTopicId,
    chatSearchResults,
    chatSearchLoading,
    chatSearchTotal,
    mapMessage: (m) => mapMessage(m),
  })

  // ---- Pinned archive & jump-to-message ----------------------------------
  const {
    loadHistoryAround,
    handleJumpError,
    handleJumpMessages,
    loadPinnedMessages,
    handlePinnedListError,
    handlePinnedListResponse,
    refreshChatPinned,
    togglePin,
    clearChatPinnedState,
    resetPinnedAndJumpState,
  } = createPinnedController({
    messages,
    pinnedMessages,
    allPinnedMessages,
    pinnedMessagesLoading,
    pinnedMessagesError,
    mapMessage: (m) => mapMessage(m),
    touchMessages,
    notifyError: (msg) => notifyError(msg),
    errorMessage: (e) => errorMessage(e),
  })

  // History loading state, per chat or per forum topic ("<chatId>:<topicId>").
  const loadingHistory = new Set<string>()
  // Reactive mirror used by the UI to show that history is being fetched.
  const historyLoadingKeys = ref<Record<string, boolean>>({})
  const historyExhausted = new Set<string>()
  const historyLoaded = new Set<string>()
  const historyRequestLimit = new Map<string, number>()
  const pendingHistory: string[] = []
  const historyTimeouts = new Map<string, ReturnType<typeof setTimeout>>()

  // Keep the non-reactive Set (used for guards) and the reactive mirror in
  // sync so components can react to loading without watching the whole store.
  function setHistoryLoading(key: string, loading: boolean) {
    if (loading) {
      loadingHistory.add(key)
      historyLoadingKeys.value[key] = true
      return
    }
    // Any completion (response, error, or retry) invalidates the watchdog of
    // the request that started it, so it cannot cancel a later page request.
    const timer = historyTimeouts.get(key)
    if (timer) {
      clearTimeout(timer)
      historyTimeouts.delete(key)
    }
    loadingHistory.delete(key)
    delete historyLoadingKeys.value[key]
  }

  function clearHistoryLoading() {
    for (const timer of historyTimeouts.values()) clearTimeout(timer)
    historyTimeouts.clear()
    loadingHistory.clear()
    historyLoadingKeys.value = {}
  }

  let initialized = false
  let initPromise: Promise<void> | null = null
  let eventsBound = false
  let errorTimer: ReturnType<typeof setTimeout> | undefined
  let authTransitionTimer: ReturnType<typeof setTimeout> | undefined
  const fullRichRequested = new Set<string>()
  let fullRichTarget: { chatId: number; messageId: number } | null = null
  let channelCheckChat: number | null = null
  let meRequested = false
  let profileChatTarget: number | null = null
  let profileChatTimer: ReturnType<typeof setTimeout> | undefined
  const forwardUserIds = new Set<number>()
  const forwardChatIds = new Set<number>()
  const typingTimers = new Map<number, ReturnType<typeof setTimeout>>()
  // Track each list position separately. TDLib can move a chat between lists
  // with either updateChatPosition or updateChatAddedToList /
  // updateChatRemovedFromList, so membership and ordering are stored apart.
  const mainPositions = new Map<number, { order: string; isPinned: boolean }>()
  const archivePositions = new Map<number, { order: string; isPinned: boolean }>()
  const mainMembers = new Set<number>()
  const archiveMembers = new Set<number>()
  // Last known chat photo file object, so avatars can be requested lazily.
  const chatAvatarFiles = new Map<number, any>()
  // Full notification settings per chat, needed for valid setChatNotificationSettings.
  const chatNotifSettings = new Map<number, any>()

  // ---- Message mapping ---------------------------------------------------
  const { applyMessageContent, mapMessage } = createMessageMapper({
    chats,
    users,
    messages,
    replyPreviews,
    profileAudioUrls,
    forwardUserIds,
    forwardChatIds,
    fullRichRequested,
    setFullRichTarget: (t) => {
      fullRichTarget = t
    },
    getCachedMedia,
    cacheMedia,
    localMediaUrl,
    trackMessagePhoto,
    trackFileField,
    ensureGiftImage,
    giftBackground,
    customEmojiIdOf,
    registerCustomEmojiSticker,
    registerCustomEmojis,
  })

  // ---- Chat & user directory ---------------------------------------------
  const {
    applyChatPositions,
    refreshChatListState,
    applyChat,
    ensureChatAvatar,
    applyUser,
    applyUserFullInfo,
  } = createDirectoryController({
    chats,
    users,
    userStatuses,
    botUserIds,
    profiles,
    userAvatars,
    profileUserId,
    me,
    mainMembers,
    archiveMembers,
    mainPositions,
    archivePositions,
    chatAvatarFiles,
    chatNotifSettings,
    forwardUserIds,
    giftSenderUsers,
    ensureAvatar,
    ensureUserAvatar,
    loadCollectibleUsernames,
    finishProfileLoading,
  })

  // ---- Chat & message actions --------------------------------------------
  const {
    toggleMute,
    toggleChatPin,
    toggleChatUnread,
    removeChatLocally,
    deleteChat,
    toggleArchive,
    deleteMessage,
  } = createChatActionsController({
    chats,
    messages,
    pinnedMessages,
    allPinnedMessages,
    pinnedMessagesLoading,
    pinnedMessagesError,
    activeChatId,
    activeForumChatId,
    mainMembers,
    archiveMembers,
    mainPositions,
    archivePositions,
    chatAvatarFiles,
    chatNotifSettings,
    refreshChatListState: (id) => refreshChatListState(id),
    clearChatPinnedState,
    touchMessages,
    notifyError: (msg) => notifyError(msg),
    errorMessage: (e) => errorMessage(e),
  })

  // ---- Message composer & reactions --------------------------------------
  const {
    sendMessage,
    editMessage,
    forwardMessage,
    sendPhoto,
    sendDocument,
    sendVoiceNote,
    toggleReaction,
  } = createComposerController({
    activeChatId,
    activeTopicId,
    replyingTo,
    findMessage,
    notifyError: (msg) => notifyError(msg),
    errorMessage: (e) => errorMessage(e),
  })

  const sortedChats = computed(() => {
    const q = searchQuery.value.trim().toLowerCase()
    return Object.values(chats.value)
      .filter((c) => {
        if (c.isDirectoryOnly) return false
        if (activeTab.value === 'archive') return c.inArchiveList
        // Only chats that actually belong to the Main list are shown here.
        // TDLib also sends updateNewChat for chats that live only in folders
        // or are hidden from all lists; they must never leak into "Все чаты".
        if (!c.inMainList || c.isArchived) return false
        if (
          activeTab.value === 'private' &&
          (!c.isPrivate ||
            c.isBot ||
            botUserIds.value.has(c.privateUserId || 0) ||
            // Saved Messages is a private chat with yourself, not a "person".
            (!!me.value && c.privateUserId === me.value.id))
        ) {
          return false
        }
        if (activeTab.value === 'groups' && (c.isPrivate || c.isChannel)) return false
        if (activeTab.value === 'channels' && !c.isChannel) return false
        if (activeTab.value === 'unread' && c.unreadCount <= 0) return false
        return !q || c.title.toLowerCase().includes(q)
      })
      .sort((a, b) => {
        if (a.isPinned !== b.isPinned) return a.isPinned ? -1 : 1
        if (a.order === b.order) return 0
        return b.order > a.order ? 1 : -1
      })
  })

  const allChats = computed(() =>
    Object.values(chats.value)
      .filter((c) => !c.isDirectoryOnly && (c.inMainList || c.inArchiveList))
      .sort((a, b) => (a.order === b.order ? 0 : b.order > a.order ? 1 : -1))
  )

  const archivedChats = computed(() =>
    Object.values(chats.value)
      .filter((c) => c.inArchiveList && !c.isDirectoryOnly)
      .sort((a, b) => (a.order === b.order ? 0 : b.order > a.order ? 1 : -1))
  )

  const archivedUnread = computed(() =>
    archivedChats.value.reduce((sum, c) => sum + c.unreadCount, 0)
  )

  const archivedPreview = computed(() =>
    archivedChats.value
      .slice(0, 4)
      .map((c) => c.title)
      .join(', ')
  )

  const totalUnread = computed(() =>
    Object.values(chats.value)
      .filter((c) => c.inMainList && !c.isArchived && !c.isDirectoryOnly)
      .reduce((sum, c) => sum + c.unreadCount, 0)
  )

  const activeChat = computed(() =>
    activeChatId.value ? chats.value[activeChatId.value] ?? null : null
  )

  const activeHistoryLoading = computed(() => {
    if (!activeChatId.value) return false
    return !!historyLoadingKeys.value[historyKey(activeChatId.value, activeTopicId.value)]
  })

  const activeMessages = computed(() => {
    if (!activeChatId.value) return []
    const list = messages.value[activeChatId.value] ?? []
    const topicId = activeTopicId.value
    if (!topicId) return list
    return list.filter((m) => m.topicId === topicId)
  })

  const profile = computed(() =>
    profileUserId.value ? profiles.value[profileUserId.value] ?? null : null
  )

  const profileHasChat = computed(() => {
    const userId = profileUserId.value
    if (!userId) return false
    return Object.values(chats.value).some(
      (c) => c.isPrivate && c.privateUserId === userId && !c.isDirectoryOnly
    )
  })

  function notifyError(message: string) {
    lastError.value = message
    if (errorTimer) clearTimeout(errorTimer)
    errorTimer = setTimeout(() => {
      lastError.value = ''
    }, 5000)
  }

  function errorMessage(e: unknown): string {
    if (e instanceof Error) return e.message
    if (typeof e === 'string') return e
    return String((e as any)?.message ?? 'Неизвестная ошибка')
  }

  // TDLib emits ~1000 updates in the first second after authorization. Handling
  // every update synchronously in its own task makes Vue re-render and re-sort
  // the chat list hundreds of times, which is what made chat loading feel
  // endless. Parse immediately, then drain in small time-sliced batches.
  const pendingUpdates: any[] = []
  // Index of the next unprocessed update. shift() is O(n) and startup queues
  // thousands of updates, so the array is drained by cursor and compacted once
  // the processed prefix gets large.
  let pendingHead = 0
  let flushTimer: ReturnType<typeof setTimeout> | undefined
  let flushingUpdates = false

  function scheduleUpdateFlush(delay = 16) {
    if (flushingUpdates || flushTimer !== undefined) return
    flushTimer = setTimeout(() => {
      flushTimer = undefined
      flushUpdates()
    }, delay)
  }

  function flushUpdates() {
    flushingUpdates = true
    const started = performance.now()
    while (pendingHead < pendingUpdates.length) {
      const update = pendingUpdates[pendingHead++]
      try {
        handleUpdate(update)
      } catch (e) {
        console.error('[tdlib:update]', e, update)
      }
      // Yield to the renderer between bursts so the window keeps painting and
      // the first chats appear immediately instead of after the whole burst.
      if (performance.now() - started >= 8) break
    }
    if (pendingHead >= pendingUpdates.length) {
      pendingUpdates.length = 0
      pendingHead = 0
    } else if (pendingHead > 1024) {
      pendingUpdates.splice(0, pendingHead)
      pendingHead = 0
    }
    flushingUpdates = false
    if (pendingHead < pendingUpdates.length) scheduleUpdateFlush(0)
  }

  function enqueueRawUpdate(raw: unknown) {
    // Go emits batches as JSON arrays already decoded by the Wails runtime;
    // plain JSON strings are still accepted (older builds, tests).
    if (Array.isArray(raw)) {
      for (const item of raw) pendingUpdates.push(item)
      scheduleUpdateFlush()
      return
    }
    if (raw && typeof raw === 'object') {
      pendingUpdates.push(raw)
      scheduleUpdateFlush()
      return
    }
    try {
      const parsed = JSON.parse(String(raw))
      if (Array.isArray(parsed)) {
        for (const item of parsed) pendingUpdates.push(item)
      } else {
        pendingUpdates.push(parsed)
      }
    } catch (e) {
      console.error('[tdlib:update]', e, raw)
      return
    }
    scheduleUpdateFlush()
  }

  function bindEvents() {
    if (eventsBound) return
    eventsBound = true
    Events.On('tdlib:update', (ev: { data: unknown }) => {
      enqueueRawUpdate(ev.data)
    })
  }

  async function init() {
    if (initialized) return
    if (initPromise) return initPromise
    initPromise = (async () => {
      bindEvents()
      authError.value = ''
      try {
        const hasCreds = await TeleggoService.HasCredentials()
        if (!hasCreds) {
          authState.value = 'missing_credentials'
          return
        }
        await TeleggoService.Start()
        initialized = true
        // Go buffers TDLib updates until this call: it replays everything
        // emitted while the webview was starting and switches to live mode.
        await TeleggoService.SendRaw(JSON.stringify({ '@type': 'teleggoSubscribe' }))
        await tdlib.getAuthorizationState()
      } catch (e) {
        authState.value = 'uninitialized'
        authError.value = errorMessage(e)
      }
    })().finally(() => {
      initPromise = null
    })
    return initPromise
  }

  function clearAuthTransition() {
    if (authTransitionTimer) {
      clearTimeout(authTransitionTimer)
      authTransitionTimer = undefined
    }
  }

  function loadInitialChats() {
    meRequested = true
    tdlib.getMe()
    tdlib.loadChats({ chat_list: { '@type': 'chatListMain' }, limit: 100 })
    tdlib.loadChats({ chat_list: { '@type': 'chatListArchive' }, limit: 50 })
  }

  function isMessageInActiveView(m: { chatId: number; topicId?: number }): boolean {
    if (m.chatId !== activeChatId.value) return false
    if (activeTopicId.value) return m.topicId === activeTopicId.value
    return true
  }

  function handleUpdate(u: any) {
    switch (u['@type']) {
      case 'updateAuthorizationState': {
        const st = u.authorization_state?.['@type']
        authError.value = ''
        clearAuthTransition()
        if (st === 'authorizationStateWaitTdlibParameters') {
          // Go answers this automatically so the database opens in parallel
          // with webview startup; nothing to do here.
        } else if (st === 'authorizationStateWaitPhoneNumber') {
          authState.value = 'wait_phone'
        } else if (st === 'authorizationStateWaitOtherDeviceConfirmation') {
          authState.value = 'wait_qr'
          qrLink.value = u.authorization_state?.link || ''
        } else if (st === 'authorizationStateWaitCode') {
          authState.value = 'wait_code'
        } else if (st === 'authorizationStateWaitPassword') {
          if (authState.value === 'wait_qr') {
            authState.value = 'qr_success'
            authTransitionTimer = setTimeout(() => {
              authState.value = 'wait_password'
            }, 900)
          } else {
            authState.value = 'wait_password'
          }
        } else if (st === 'authorizationStateReady') {
          if (authState.value === 'wait_qr') {
            authState.value = 'qr_success'
            authTransitionTimer = setTimeout(() => {
              authState.value = 'ready'
              loadInitialChats()
              void preloadTopChats()
            }, 900)
          } else {
            authState.value = 'ready'
            void tdlib.setOption({ name: 'prefer_ipv6', value: { '@type': 'optionValueBoolean', value: false } })
            loadInitialChats()
            void preloadTopChats()
          }
        } else if (st === 'authorizationStateClosing' || st === 'authorizationStateClosed') {
          clearAuthTransition()
          authState.value = 'wait_phone'
        }
        break
      }

      case 'error': {
        const pinnedExtra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
        if (pinnedExtra === 'custom-emoji') {
          // Unavailable custom emoji simply keep their plain fallback glyph.
          console.debug('[TDLib custom emoji error]', u.message)
          break
        }
        if (pinnedExtra.startsWith('pinned:') && Number(pinnedExtra.slice(7))) {
          // getChatPinnedMessage returns 404 when nothing is pinned any more.
          pinnedMessages.value[Number(pinnedExtra.slice(7))] = null
          break
        }
        if (pinnedExtra.startsWith('jump:')) {
          handleJumpError(pinnedExtra, u)
          break
        }
        if (pinnedExtra.startsWith('pinned-list:')) {
          handlePinnedListError(pinnedExtra, u)
          break
        }
        const historyExtra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
        if (historyExtra.startsWith('mention:')) {
          notifyError('Не удалось открыть профиль по этой ссылке')
          break
        }
        if (historyExtra.startsWith('msgcount:')) {
          // Chat message counters are optional UI sugar; failures stay silent.
          console.debug('[TDLib msgcount error]', u.message)
          break
        }
        if (historyExtra.startsWith('history:')) {
          // A failed history request must release the loading lock, otherwise
          // the chat stays blank forever on the next scroll to the top.
          const key = historyExtra.slice(8)
          setHistoryLoading(key, false)
          historyRequestLimit.delete(key)
          // Do NOT mark as loaded: a failed request must be retryable, e.g.
          // when the user scrolls again after a transient network error.
          const index = pendingHistory.indexOf(key)
          if (index >= 0) pendingHistory.splice(index, 1)
          console.debug('[TDLib history error]', key, u.message)
          break
        }
        if (channelCheckChat !== null) {
          // Auxiliary rights check (e.g. "Member list is inaccessible") must
          // never surface as a toast or block the composer.
          console.debug('[TDLib ignored error]', u.message)
          channelCheckChat = null
          break
        }
        const raw = String(u.message || '').trim()
        const key = raw.split(/[:\s]/)[0].toUpperCase()
        // 404 is how TDLib reports "nothing more to load" for loadChats and
        // similar paginated requests — it must stay silent.
        if (u.code === 404) {
          console.debug('[TDLib ignored error]', raw)
          break
        }
        // Stale requests and already-deleted messages are normal while the UI
        // is catching up with TDLib. They must not pop up as error toasts.
        const benign = new Set([
          'MESSAGE_NOT_FOUND',
          'MESSAGE_ID_INVALID',
          'MESSAGE_NOT_MODIFIED',
          'MESSAGE_CANT_BE_DELETED',
          'MESSAGE_DELETE_FORBIDDEN',
          'MESSAGE_CANT_BE_EDITED',
          'MESSAGE_EDIT_TIME_EXPIRED',
          'MESSAGE_TOO_OLD',
          'MESSAGE_NOT_PINNED',
          'CHAT_NOT_FOUND',
          'CHAT_NOT_MODIFIED',
          'CHAT_EMPTY',
          'USER_NOT_FOUND',
          'USER_NOT_PARTICIPANT',
          'REQUEST_ABORTED',
          'QUERY_ID_INVALID',
          'FILE_REFERENCE_EXPIRED',
          'REACTION_INVALID',
        ])
        if (benign.has(key)) {
          console.debug('[TDLib ignored error]', raw)
          break
        }
        console.error('[TDLib error]', u)
        const known: Record<string, string> = {
          PHONE_NUMBER_INVALID:
            'Telegram не принял номер. Проверь код страны и цифры — нужно 11 цифр вида +7 999 123-45-67.',
          PHONE_NUMBER_BANNED: 'Этот номер заблокирован в Telegram.',
          PHONE_NUMBER_UNOCCUPIED: 'К этому номеру не привязан аккаунт Telegram.',
          PHONE_CODE_INVALID: 'Неверный код подтверждения.',
          PHONE_CODE_EXPIRED: 'Код истёк — запроси новый.',
          PASSWORD_HASH_INVALID: 'Неверный облачный пароль.',
          EMAIL_ADDRESS_INVALID: 'Такой email не подходит.',
          EMAIL_CODE_INVALID: 'Неверный код из письма.',
          EMAIL_CODE_EXPIRED: 'Код из письма истёк — запроси новый.',
        }
        let text = known[key]
        if (!text) {
          const flood = /^FLOOD_WAIT_(\d+)$/.exec(key)
          if (flood) text = `Слишком много попыток. Подожди ~${Math.ceil(Number(flood[1]) / 60)} мин.`
        }
        const msg = text || `${u.code || ''} ${raw || 'Ошибка TDLib'}`.trim()
        if (authState.value === 'ready') {
          notifyError(msg)
        } else {
          authError.value = msg
        }
        break
      }

      case 'updateChatReadOutbox': {
        const chat = chats.value[u.chat_id]
        if (chat) {
          chat.lastReadOutboxMessageId = u.last_read_outbox_message_id || 0
        }
        break
      }

      case 'updateChatNotificationSettings': {
        const chat = chats.value[u.chat_id]
        if (chat && u.notification_settings) {
          chat.isMuted = (u.notification_settings.mute_for || 0) > 0
          chatNotifSettings.set(u.chat_id, u.notification_settings)
        }
        break
      }

      case 'updateChatIsMarkedAsUnread': {
        const chat = chats.value[u.chat_id]
        if (chat) chat.isMarkedAsUnread = !!u.is_marked_as_unread
        break
      }

      case 'updateChatAction': {
        const chatId = u.chat_id
        const text = u.action?.['@type'] === 'chatActionCancel' ? '' : formatChatAction(u.action)
        const timer = typingTimers.get(chatId)
        if (timer) {
          clearTimeout(timer)
          typingTimers.delete(chatId)
        }
        if (!text) {
          delete typingChats.value[chatId]
          break
        }
        typingChats.value[chatId] = text
        typingTimers.set(
          chatId,
          setTimeout(() => {
            delete typingChats.value[chatId]
            typingTimers.delete(chatId)
          }, 6000)
        )
        break
      }

      case 'chatMember': {
        const chatId = channelCheckChat
        if (chatId === null) break
        channelCheckChat = null
        const status = u.status?.['@type']
        const canPost =
          status === 'chatMemberStatusCreator' ||
          (status === 'chatMemberStatusAdministrator' && !!u.status?.rights?.can_post_messages)
        const chat = chats.value[chatId]
        if (chat) chat.canSendMessages = canPost
        break
      }

      case 'updateMessageIsPinned': {
        const msg = findMessage(u.chat_id, u.message_id)
        if (msg) msg.isPinned = !!u.is_pinned
        if (u.is_pinned && msg) {
          pinnedMessages.value[u.chat_id] = msg
        } else if (pinnedMessages.value[u.chat_id]?.id === u.message_id) {
          // The newest pinned message is gone: ask TDLib which one is next
          // instead of hiding the bar while older pinned messages still exist.
          pinnedMessages.value[u.chat_id] = null
          refreshChatPinned(u.chat_id)
        }
        const cachedList = allPinnedMessages.value[u.chat_id]
        if (cachedList) {
          if (u.is_pinned) {
            const pinnedItem = msg ?? cachedList.find((item) => item.id === u.message_id)
            if (pinnedItem && !cachedList.some((item) => item.id === pinnedItem.id)) {
              allPinnedMessages.value[u.chat_id] = [pinnedItem, ...cachedList]
            }
          } else {
            allPinnedMessages.value[u.chat_id] = cachedList.filter((item) => item.id !== u.message_id)
          }
        }
        break
      }

      case 'updateMessageContent': {
        const msg = findMessage(u.chat_id, u.message_id)
        if (msg) {
          applyMessageContent(msg, u.new_content)
        }
        break
      }

      case 'updateMessageText': {
        // Kept for TDLib builds that still emit this legacy update.
        const msg = findMessage(u.chat_id, u.message_id)
        if (msg) {
          msg.text = u.new_text?.text || ''
          msg.html = formatTextHtml(msg.text, u.new_text?.entities)
          registerCustomEmojis(msg.html)
        }
        break
      }

      case 'updateMessageInteractionInfo': {
        const msg = findMessage(u.chat_id, u.message_id)
        if (msg) {
          msg.reactions = parseReactions(u.interaction_info?.reactions?.reactions)
        }
        break
      }

      case 'updateNewChat': {
        const c = u.chat
        if (!c) return
        applyChat(c)
        break
      }

      case 'updateChatPosition': {
        if (!u.chat_id || !u.position) break
        // Positions carry ordering only. Membership is owned exclusively by
        // updateChatAddedToList / updateChatRemovedFromList.
        if (applyChatPositions(u.chat_id, [u.position])) refreshChatListState(u.chat_id)
        break
      }

      case 'updateChatAddedToList': {
        if (!u.chat_id) break
        const kind = chatListKind(u.chat_list)
        if (kind === 'main') {
          mainMembers.add(u.chat_id)
          archiveMembers.delete(u.chat_id)
          archivePositions.delete(u.chat_id)
        } else if (kind === 'archive') {
          archiveMembers.add(u.chat_id)
          // A chat can't be in Main and Archive at the same time. Dropping the
          // main membership here removes the brief duplicate that used to make
          // archived chats reappear in "All chats".
          mainMembers.delete(u.chat_id)
          mainPositions.delete(u.chat_id)
        } else {
          break
        }
        refreshChatListState(u.chat_id)
        break
      }

      case 'updateChatRemovedFromList': {
        if (!u.chat_id) break
        const kind = chatListKind(u.chat_list)
        if (kind === 'main') {
          mainMembers.delete(u.chat_id)
          mainPositions.delete(u.chat_id)
        } else if (kind === 'archive') {
          archiveMembers.delete(u.chat_id)
          archivePositions.delete(u.chat_id)
        } else {
          break
        }
        refreshChatListState(u.chat_id)
        break
      }

      case 'updateChatTitle': {
        const chat = chats.value[u.chat_id]
        if (chat && typeof u.title === 'string') chat.title = u.title || 'Без названия'
        break
      }

      case 'updateChatReadInbox': {
        const chat = chats.value[u.chat_id]
        if (chat) chat.unreadCount = u.unread_count || 0
        break
      }

      case 'updateChatPhoto': {
        const chat = chats.value[u.chat_id]
        if (chat && u.photo?.small) {
          chat.photoFileId = u.photo.small.id
          chat.avatarUrl = undefined
          chatAvatarFiles.set(u.chat_id, u.photo.small)
          ensureChatAvatar(u.chat_id)
        }
        break
      }

      case 'updateFile': {
        media.handleFileUpdate(u.file)
        handleCustomEmojiFile(u.file)
        handleProfileAudioFile(u.file)
        break
      }

      case 'file': {
        media.handleFileUpdate(u)
        handleCustomEmojiFile(u)
        handleProfileAudioFile(u)
        break
      }

      case 'animations': {
        applyAnimationsUpdate(u)
        break
      }

      case 'stickerSets': {
        applyStickerSetsUpdate(u)
        break
      }

      case 'stickerSet': {
        applyStickerSetUpdate(u)
        break
      }

      case 'stickers': {
        const stickersExtra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
        if (stickersExtra === 'custom-emoji') {
          applyCustomEmojiStickers(Array.isArray(u.stickers) ? u.stickers : [])
        }
        break
      }

      case 'updateDeleteMessages': {
        // Cached deletes matter too: ignoring them leaves deleted messages
        // ("мусор") in the history until the app is restarted.
        const list = messages.value[u.chat_id]
        if (list && Array.isArray(u.message_ids)) {
          const del = new Set<number>(u.message_ids)
          setChatMessages(u.chat_id, list.filter((m) => !del.has(m.id)))
          if (del.has(pinnedMessages.value[u.chat_id]?.id ?? -1)) {
            pinnedMessages.value[u.chat_id] = null
          }
          const pinnedList = allPinnedMessages.value[u.chat_id]
          if (pinnedList?.some((item) => del.has(item.id))) {
            allPinnedMessages.value[u.chat_id] = pinnedList.filter((item) => !del.has(item.id))
          }
        }
        break
      }

      case 'userFullInfo': {
        const userId = pendingFullInfo.shift()
        if (userId) applyUserFullInfo(userId, u)
        break
      }

      case 'updateUserFullInfo': {
        if (u.user_id) applyUserFullInfo(u.user_id, u.user_full_info || u)
        break
      }

      case 'chat': {
        // createPrivateChat returns the chat object as a plain response.
        const userId = profileChatTarget
        const chatType = u.type?.['@type']
        const isCreateTarget =
          !!userId && chatType === 'chatTypePrivate' && u.type?.user_id === userId
        const chatExtra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
        const isMentionTarget = chatExtra.startsWith('mention:')
        applyChat(u, !chats.value[u.id] && !isCreateTarget && !isMentionTarget)
        if (giftSenderChats.has(u.id) || forwardChatIds.has(u.id)) ensureChatAvatar(u.id)
        if (isMentionTarget) {
          // searchPublicChat response for a clicked @username link: open the
          // user's profile in-app, or select a public chat/channel.
          const targetUserId = chatType === 'chatTypePrivate' ? u.type?.user_id : undefined
          if (targetUserId) {
            if (me.value && targetUserId === me.value.id) {
              closeUserProfile()
              void selectChat(u.id)
            } else {
              openUserProfile(targetUserId)
            }
          } else {
            void selectChat(u.id)
          }
          break
        }
        if (isCreateTarget) {
          profileChatTarget = null
          if (profileChatTimer) {
            clearTimeout(profileChatTimer)
            profileChatTimer = undefined
          }
          closeUserProfile()
          void selectChat(u.id)
        }
        break
      }

      case 'user': {
        applyUser(u)
        if (u.id && (!me.value || meRequested)) {
          me.value = {
            id: u.id,
            name: [u.first_name, u.last_name].filter(Boolean).join(' ') || 'User',
            username: u.usernames?.active_usernames?.[0] || u.username,
            phone: u.phone_number ? `+${u.phone_number}` : undefined,
          }
          const myPhoto = u.profile_photo?.small ?? u.photo?.small
          if (myPhoto) ensureUserAvatar(u.id, myPhoto)
          meRequested = false
        }
        break
      }

      case 'updateChatLastMessage': {
        const chat = chats.value[u.chat_id]
        if (chat) {
          const preview = lastMessageInfo(u.last_message?.content)
          chat.lastMessage = preview.text
          chat.lastMessageDate = u.last_message?.date || chat.lastMessageDate
          chat.lastMessageId = u.last_message?.id || chat.lastMessageId
          chat.lastMessageOutgoing = typeof u.last_message?.is_outgoing === 'boolean' ? u.last_message.is_outgoing : chat.lastMessageOutgoing
          chat.lastMessagePhotoUrl = preview.photoUrl
        }
        // positions here are ordering only; list membership is unchanged.
        if (applyChatPositions(u.chat_id, u.positions)) refreshChatListState(u.chat_id)
        break
      }

      case 'updateUser': {
        const usr = u.user
        if (usr?.id) {
          applyUser(usr)
        }
        break
      }

      case 'updateUserStatus': {
        if (u.user_id && u.status) {
          userStatuses.value[u.user_id] = formatUserStatus(u.status)
        }
        break
      }

      case 'updateOwnedStarCount': {
        starBalance.value = u.star_amount?.star_count || 0
        break
      }

      case 'availableGifts': {
        applyAvailableGiftsUpdate(u)
        break
      }

      case 'audios': {
        applyProfileAudiosUpdate(u)
        break
      }

      case 'receivedGifts': {
        applyReceivedGiftsUpdate(u)
        break
      }

      case 'forumTopics': {
        const fId = activeForumChatId.value
        if (!fId || !Array.isArray(u.topics)) break
        topics.value[fId] = u.topics.map((t: any) => ({
          id: t.info?.forum_topic_id || 0,
          name: t.info?.name || 'General',
          unreadCount: t.unread_count || 0,
          isPinned: !!t.is_pinned,
          ...lastMessageInfo(t.last_message?.content),
          order: String(t.order ?? 0),
          lastReadOutboxMessageId: t.last_read_outbox_message_id || 0,
        }))
        break
      }

      case 'updateForumTopic': {
        const list = topics.value[u.chat_id]
        const topic = list?.find((t) => t.id === u.forum_topic_id)
        if (topic) {
          topic.isPinned = !!u.is_pinned
          topic.lastReadOutboxMessageId = u.last_read_outbox_message_id || 0
        }
        break
      }

      case 'updateNewMessage': {
        const m = u.message
        if (!m) return
        let item: MessageItem
        try {
          item = mapMessage(m)
        } catch (e) {
          console.error('[mapMessage]', e, m)
          return
        }
        const list = messages.value[m.chat_id] ?? []
        if (!list.some((x) => x.id === m.id)) {
          setChatMessages(m.chat_id, [...list, item])
        }
        if (item.isPinned) {
          pinnedMessages.value[m.chat_id] = item
          const cachedPinned = allPinnedMessages.value[m.chat_id]
          if (cachedPinned && !cachedPinned.some((x) => x.id === item.id)) {
            allPinnedMessages.value[m.chat_id] = [item, ...cachedPinned]
          }
        }
        if (!m.is_outgoing && isMessageInActiveView(item)) {
          tdlib.viewMessages({ chat_id: m.chat_id, message_ids: [m.id], force_read: true })
        } else if (
          !m.is_outgoing &&
          authState.value === 'ready' &&
          m.chat_id !== activeChatId.value &&
          (m.date || 0) >= sessionStartSec &&
          typeof Notification !== 'undefined' &&
          Notification.permission === 'granted'
        ) {
          try {
            const settings = useSettingsStore()
            const enabled = !!settings.state.notificationsEnabled
            const hidePreview = !!settings.state.hidePreview
            const chat = chats.value[m.chat_id]
            if (enabled && chat && !chat.isMuted) {
              const body = hidePreview
                ? 'Новое сообщение'
                : item.text || (item.isVoiceNote ? 'Голосовое сообщение' : item.isSticker ? 'Стикер' : item.isAnimation ? 'GIF' : item.isVideo ? 'Видео' : item.photoUrl ? 'Фото' : item.audioTrack ? `${item.audioTrack.performer} – ${item.audioTrack.title}` : 'Новое сообщение')
              const notification = new Notification(chat.title, { body, tag: `teleggo-${m.chat_id}` })
              notification.onclick = () => {
                window.focus()
                void selectChat(m.chat_id)
                notification.close()
              }
            }
          } catch {
            // ignore notification errors
          }
        }
        break
      }

      case 'richMessage': {
        const target = fullRichTarget
        if (!target) break
        const msg = findMessage(target.chatId, target.messageId)
        if (msg) {
          msg.text = richMessagePlainText(u)
          msg.html = renderRichBlocks(u.blocks)
          registerCustomEmojis(msg.html)
        }
        fullRichTarget = null
        break
      }

      case 'supergroup':
      case 'updateSupergroup': {
        const sg = u.supergroup || u
        const sgId = sg?.id
        const count = typeof sg?.member_count === 'number' ? sg.member_count : 0
        if (sgId && count > 0) {
          for (const c of Object.values(chats.value)) {
            if (c.supergroupId === sgId) c.memberCount = count
          }
        }
        break
      }

      case 'supergroupFullInfo': {
        const extra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
        if (extra.startsWith('sgfull:')) {
          const chatId = Number(extra.slice(7))
          const count = typeof u.member_count === 'number' ? u.member_count : 0
          if (chatId && count > 0 && chats.value[chatId]) {
            chats.value[chatId].memberCount = count
          }
        }
        break
      }

      case 'collectibleItemInfo': {
        applyCollectibleItemInfo(u)
        break
      }

      case 'sessions': {
        applySessionsUpdate(u)
        break
      }

      case 'userPrivacySettingRules': {
        applyPrivacyRulesResponse(u)
        break
      }

      case 'updateUserPrivacySettingRules': {
        applyPrivacyRulesUpdate(u)
        break
      }

      case 'storageStatistics': {
        applyStorageStatsUpdate(u)
        break
      }

      case 'messageCount': {
        const extra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
        if (extra.startsWith('msgcount:')) {
          const key = extra.slice(9)
          if (key) chatMessageCounts.value[key] = Number(u.message_count) || 0
        }
        break
      }

      case 'message': {
        const extra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
        if (extra.startsWith('pinned:') && u.chat_id) {
          try {
            pinnedMessages.value[u.chat_id] = mapMessage(u)
          } catch {
            pinnedMessages.value[u.chat_id] = null
          }
        } else if (extra.startsWith('reply:')) {
          const key = extra.slice(6)
          try {
            replyPreviews.value[key] = mapMessage(u)
          } catch {
            // ignore unmappable reply
          }
        }
        break
      }

      case 'foundChatMessages': {
        const extra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
        if (extra.startsWith('search:')) {
          applySearchResponse(extra, u)
          break
        }
        handlePinnedListResponse(extra, u)
        break
      }

      case 'messages': {
        const arr = u.messages as any[] | undefined
        const extra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
        if (extra.startsWith('jump:')) {
          handleJumpMessages(extra, arr)
          return
        }
        if (!arr || arr.length === 0) {
          const key = extra.startsWith('history:')
            ? extra.slice(8)
            : pendingHistory.shift()
          if (key) {
            historyLoaded.add(key)
            historyExhausted.add(key)
            setHistoryLoading(key, false)
            historyRequestLimit.delete(key)
            const index = pendingHistory.indexOf(key)
            if (index >= 0) pendingHistory.splice(index, 1)
          }
          return
        }
        const chatId = arr[0].chat_id
        const rawTopicId = arr[0].topic_id ? toTopicId(arr[0].topic_id) ?? null : null
        const key = extra.startsWith('history:')
          ? extra.slice(8)
          : historyKey(chatId, rawTopicId)
        historyRequestLimit.delete(key)
        historyLoaded.add(key)
        setHistoryLoading(key, false)
        const pendingIndex = pendingHistory.indexOf(key)
        if (pendingIndex >= 0) pendingHistory.splice(pendingIndex, 1)

        const mapped = arr
          .filter((m) => !!m)
          .map((m) => {
            try {
              return mapMessage(m)
            } catch (e) {
              console.error('[mapMessage]', e, m)
              return null
            }
          })
          .filter((m): m is MessageItem => m !== null)
        if (mapped.length === 0) return

        const existing = messages.value[chatId] ?? []
        const seen = new Set(existing.map((x) => x.id))
        const incoming = mapped
          .filter((m) => !seen.has(m.id))
          .reverse()
        const next = [...incoming, ...existing]
        setChatMessages(chatId, next)
        const foundPinned = next.find((m) => m.isPinned)
        if (foundPinned) pinnedMessages.value[chatId] = foundPinned

        const visible = mapped.filter((m) => isMessageInActiveView(m))
        if (visible.length > 0) {
          tdlib.viewMessages({
            chat_id: chatId,
            message_ids: visible.map((m) => m.id),
            force_read: true,
          })
        }
        break
      }
    }
  }

  function openProfileChat(userId: number) {
    const existing = Object.values(chats.value).find(
      (c) => c.isPrivate && c.privateUserId === userId && !c.isDirectoryOnly
    )
    if (existing) {
      closeUserProfile()
      void selectChat(existing.id)
      return
    }
    profileChatTarget = userId
    if (profileChatTimer) clearTimeout(profileChatTimer)
    profileChatTimer = setTimeout(() => {
      profileChatTarget = null
      profileChatTimer = undefined
    }, 10000)
    void tdlib.createPrivateChat({ user_id: userId, force: false })
  }

  function openMention(username: string) {
    const name = (username || '').trim().replace(/^@/, '')
    if (!name) return
    void tdlib.searchPublicChat({
      username: name,
      '@extra': `mention:${name.toLowerCase()}`,
    } as any)
  }

  // Opens Telegram links (t.me/username, tg://resolve?domain=...) inside the
  // app instead of handing them to the system browser.
  function openTelegramLink(href: string): boolean {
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
    const reserved = new Set([
      'joinchat', 'addstickers', 'addemoji', 'addtheme', 'addlist', 'proxy', 'socks',
      'share', 'iv', 'login', 'confirmphone', 'giftcode', 'invoice', 'bg',
      'setlanguage', 'contact', 'boost', 'hashtag', 's',
    ])
    if (reserved.has(first.toLowerCase()) || first.startsWith('+')) return false
    if (!/^[A-Za-z][A-Za-z0-9_]{2,31}$/.test(first)) return false
    openMention(first)
    return true
  }

  function openVideoNote(msg: MessageItem) {
    if (!msg.videoFile?.id) return
    loadVideoNote(msg.chatId, msg.id, msg.videoFile)
  }

  function loadMessagePhoto(msg: MessageItem) {
    if (msg.photoFile?.id) ensureMessagePhoto(msg.chatId, msg.id, msg.photoFile)
  }

  // GIFs start downloading when they scroll into view instead of for every
  // animation in the loaded history.
  function loadMessageAnimation(msg: MessageItem) {
    if (msg.isAnimation && msg.videoFile?.id && !msg.videoUrl) {
      loadVideoNote(msg.chatId, msg.id, msg.videoFile)
    }
  }

  // Voice notes and stickers are tracked when the history is mapped and only
  // downloaded once their message is visible.
  function loadMessageAttachment(msg: MessageItem) {
    if (msg.isVoiceNote && msg.voiceFile?.id && !msg.voiceUrl) {
      media.ensureFileField(msg.chatId, msg.id, msg.voiceFile, 'voiceUrl')
    }
    if (msg.isSticker && msg.stickerFile?.id && !msg.stickerUrl) {
      media.ensureFileField(msg.chatId, msg.id, msg.stickerFile, 'stickerUrl')
    }
  }

  function downloadDocument(msg: MessageItem) {
    if (msg.documentFile?.id) media.ensureFileField(msg.chatId, msg.id, msg.documentFile, 'documentUrl')
  }

  function openPhotoPreview(msg: MessageItem) {
    if (msg.photoFullFile?.id) ensureFullPhoto(msg.chatId, msg.id, msg.photoFullFile)
  }

  function requestHistory(chatId: number, topicId: number | null, fromMessageId: number, limit: number) {
    const key = historyKey(chatId, topicId)
    if (fromMessageId === 0 && historyLoaded.has(key)) return
    if (loadingHistory.has(key)) return
    if (fromMessageId > 0 && historyExhausted.has(key)) return
    if (fromMessageId === 0) historyExhausted.delete(key)
    setHistoryLoading(key, true)
    historyRequestLimit.set(key, limit)
    pendingHistory.push(key)
    // TDLib echoes @extra back in both the response and error objects, so
    // responses can be matched to their request even if several pages are
    // in flight (opening a chat + scrolling up).
    const extra = `history:${key}`
    if (topicId) {
      tdlib.getMessageThreadHistory({
        chat_id: chatId,
        message_id: topicId,
        from_message_id: fromMessageId,
        offset: 0,
        limit,
        '@extra': extra,
      } as any)
    } else {
      tdlib.getChatHistory({
        chat_id: chatId,
        from_message_id: fromMessageId,
        offset: 0,
        limit,
        only_local: false,
        '@extra': extra,
      } as any)
    }
    // A response normally arrives quickly; if TDLib rejects the request, make
    // sure the view can be retried instead of staying locked forever.
    const previousTimer = historyTimeouts.get(key)
    if (previousTimer) clearTimeout(previousTimer)
    historyTimeouts.set(
      key,
      setTimeout(() => {
        historyTimeouts.delete(key)
        if (loadingHistory.has(key)) {
          setHistoryLoading(key, false)
          historyRequestLimit.delete(key)
          const index = pendingHistory.indexOf(key)
          if (index >= 0) pendingHistory.splice(index, 1)
        }
      }, 15000),
    )
  }

  let preloadStarted = false
  async function preloadTopChats() {
    if (preloadStarted) return
    preloadStarted = true
    await new Promise((r) => setTimeout(r, 2000))
    const ids = [...mainPositions.keys()].slice(0, 30)
    for (const chatId of ids) {
      if (authState.value !== 'ready') break
      const chat = chats.value[chatId]
      if (!chat || chat.isForum || chat.isDirectoryOnly) continue
      const key = historyKey(chatId, null)
      if (!historyLoaded.has(key) && !loadingHistory.has(key)) {
        requestHistory(chatId, null, 0, HISTORY_PAGE)
        await new Promise((r) => setTimeout(r, 150))
      }
    }
  }

  function showPhoneAuth() {
    clearAuthTransition()
    authError.value = ''
    authState.value = 'wait_phone'
  }

  async function requestQrAuth() {
    if (authState.value === 'wait_qr') return
    authError.value = ''
    authState.value = 'wait_qr'
    await tdlib.requestQrCodeAuthentication({ other_user_ids: [] })
  }

  async function refreshQr() {
    authError.value = ''
    await tdlib.requestQrCodeAuthentication({ other_user_ids: [] })
  }

  async function submitPhone(phone: string) {
    authError.value = ''
    await tdlib.setAuthenticationPhoneNumber({ phone_number: phone })
  }

  async function submitCode(code: string) {
    authError.value = ''
    await tdlib.checkAuthenticationCode({ code })
  }

  async function submitPassword(password: string) {
    authError.value = ''
    await tdlib.checkAuthenticationPassword({ password })
  }

  function refreshChannelRights(chatId: number) {
    const chat = chats.value[chatId]
    if (chat?.supergroupId) {
      void TeleggoService.SendRaw(
        JSON.stringify({ '@type': 'getSupergroup', supergroup_id: chat.supergroupId })
      )
      void TeleggoService.SendRaw(
        JSON.stringify({
          '@type': 'getSupergroupFullInfo',
          supergroup_id: chat.supergroupId,
          '@extra': `sgfull:${chatId}`,
        })
      )
    }
    const userId = me.value?.id
    if (!userId) return
    channelCheckChat = chatId
    void tdlib.getChatMember({
      chat_id: chatId,
      member_id: { '@type': 'messageSenderUser', user_id: userId },
    })
    setTimeout(() => {
      if (channelCheckChat === chatId) channelCheckChat = null
    }, 10000)
  }

  function requestChatMessageCount(chatId: number, topicId: number | null = null) {
    void tdlib.getChatMessageCount({
      chat_id: chatId,
      topic_id: topicId
        ? { '@type': 'messageTopicForum', forum_topic_id: topicId }
        : null,
      filter: { '@type': 'searchMessagesFilterEmpty' },
      return_local: true,
      '@extra': `msgcount:${historyKey(chatId, topicId)}`,
    } as any)
  }

  async function selectChat(chatId: number) {
    if (profileUserId.value) closeUserProfile()
    const chat = chats.value[chatId]
    if (chat?.isDirectoryOnly) return
    if (chat?.isForum) {
      activeForumChatId.value = chatId
      activeChatId.value = null
      activeTopicId.value = null
      replyingTo.value = null
      await tdlib.getForumTopics({
        chat_id: chatId,
        query: '',
        offset_date: 0,
        offset_message_id: 0,
        offset_forum_topic_id: 0,
        limit: 50,
      })
      return
    }
    activeForumChatId.value = null
    activeTopicId.value = null
    activeChatId.value = chatId
    replyingTo.value = null
    if (chat) {
      chat.unreadCount = 0
    }
    ensureChatAvatar(chatId)
    void tdlib.openChat({ chat_id: chatId })
    if (chat?.isChannel || chat?.supergroupId) refreshChannelRights(chatId)
    requestHistory(chatId, null, 0, HISTORY_PAGE)
    requestChatMessageCount(chatId, null)
    tdlib.getChatPinnedMessage({ chat_id: chatId, '@extra': `pinned:${chatId}` } as any)
  }

  async function selectTopic(chatId: number, topicId: number) {
    if (profileUserId.value) closeUserProfile()
    activeChatId.value = chatId
    activeTopicId.value = topicId
    replyingTo.value = null
    const topic = topics.value[chatId]?.find((t) => t.id === topicId)
    if (topic) topic.unreadCount = 0
    void tdlib.openChat({ chat_id: chatId })
    requestHistory(chatId, topicId, 0, HISTORY_PAGE)
    requestChatMessageCount(chatId, topicId)
  }

  async function loadMoreHistory(chatId: number) {
    const list = messages.value[chatId]
    if (!list || list.length === 0) return
    const topicId = activeTopicId.value
    const visible = topicId ? list.filter((m) => m.topicId === topicId) : list
    if (visible.length === 0) return
    requestHistory(chatId, topicId, visible[0].id, HISTORY_MORE)
  }

  // Cached read mark for the active chat/topic: the message list calls
  // isMessageRead() for every row on each render, and looking up the topic
  // with .find() per row is wasted work.
  const activeReadMark = computed(() => {
    const chatId = activeChatId.value
    if (!chatId) return 0
    if (activeTopicId.value) {
      const topic = topics.value[chatId]?.find((t) => t.id === activeTopicId.value)
      return topic?.lastReadOutboxMessageId || 0
    }
    return chats.value[chatId]?.lastReadOutboxMessageId || 0
  })

  function isMessageRead(messageId: number): boolean {
    return messageId <= activeReadMark.value
  }

  async function logout() {
    try {
      await tdlib.logOut()
    } catch (e) {
      notifyError(errorMessage(e))
    } finally {
      chats.value = {}
      messages.value = {}
      pinnedMessages.value = {}
      allPinnedMessages.value = {}
      pinnedMessagesLoading.value = {}
      pinnedMessagesError.value = {}
      replyPreviews.value = {}
      topics.value = {}
      profiles.value = {}
      userAvatars.value = {}
      profileUserId.value = null
      profileGifts.value = []
      availableGifts.value = []
      giftImages.value = {}
      customEmojiAssets.value = {}
      resetCustomEmojiState()
      resetPinnedAndJumpState()
      starBalance.value = 0
      historyLoaded.clear()
      clearHistoryLoading()
      historyExhausted.clear()
      historyRequestLimit.clear()
      pendingHistory.length = 0
      mainPositions.clear()
      archivePositions.clear()
      mainMembers.clear()
      archiveMembers.clear()
      chatAvatarFiles.clear()
      chatNotifSettings.clear()
      resetProfileState()
      pendingUpdates.length = 0
      pendingHead = 0
      if (flushTimer !== undefined) {
        clearTimeout(flushTimer)
        flushTimer = undefined
      }
      activeTab.value = 'all'
      typingChats.value = {}
      for (const timer of typingTimers.values()) clearTimeout(timer)
      typingTimers.clear()
      forwardUserIds.clear()
      forwardChatIds.clear()
      activeChatId.value = null
      activeForumChatId.value = null
      activeTopicId.value = null
      authState.value = 'wait_phone'
      initialized = false
      media.clear()
    }
  }

  return {
    authState,
    authError,
    lastError,
    qrLink,
    searchQuery,
    activeTab,
    chats,
    users,
    profiles,
    collectibleInfos,
    userAvatars,
    loadCollectibleUsernames,
    sortedChats,
    allChats,
    archivedChats,
    archivedUnread,
    archivedPreview,
    totalUnread,
    activeChatId,
    activeForumChatId,
    activeTopicId,
    topics,
    pinnedMessages,
    allPinnedMessages,
    pinnedMessagesLoading,
    pinnedMessagesError,
    activeVideoNote,
    activeSessions,
    chatSearchResults,
    chatSearchLoading,
    chatSearchTotal,
    chatSearchLoadingMore,
    chatSearchHasMore,
    chatMessageCounts,
    privacyRules,
    privacyLoading,
    privacySaving,
    storageSizeBytes,
    replyPreviews,
    activeChat,
    activeMessages,
    activeHistoryLoading,
    userStatuses,
    typingChats,
    me,
    profile,
    profileUserId,
    profileLoading,
    profileHasChat,
    profileGifts,
    profileGiftsLoading,
    profileAudios,
    profileAudioUrls,
    profileAudiosLoading,
    stickerSets,
    stickerSetItems,
    stickerSetsLoading,
    savedAnimations,
    savedAnimationsLoading,
    availableGifts,
    availableGiftsLoading,
    giftImages,
    customEmojiAssets,
    starBalance,
    pendingGiftSend,
    replyingTo,
    init,
    selectChat,
    selectTopic,
    showPhoneAuth,
    requestQrAuth,
    refreshQr,
    submitPhone,
    submitCode,
    submitPassword,
    sendMessage,
    editMessage,
    forwardMessage,
    sendPhoto,
    sendDocument,
    toggleReaction,
    togglePin,
    loadPinnedMessages,
    toggleMute,
    toggleArchive,
    toggleChatPin,
    toggleChatUnread,
    deleteChat,
    ensureChatAvatar,
    loadMoreHistory,
    loadHistoryAround,
    deleteMessage,
    isMessageRead,
    openUserProfile,
    closeUserProfile,
    openProfileChat,
    openVideoNote,
    openMention,
    openTelegramLink,
    openPhotoPreview,
    loadMessagePhoto,
    sendVoiceNote,
    loadMessageAnimation,
    loadMessageAttachment,
    downloadDocument,
    loadActiveSessions,
    searchChatMessages,
    loadMoreChatSearch,
    clearChatSearch,
    loadPrivacySettings,
    setPrivacySetting,
    terminateSession,
    terminateAllOtherSessions,
    loadStorageStats,
    clearStorage,
    loadProfileGifts,
    loadProfileAudios,
    downloadProfileAudio,
    loadInstalledStickerSets,
    loadStickerSet,
    sendSticker,
    loadSavedAnimations,
    sendAnimation,
    ensurePickerAsset,
    loadAvailableGifts,
    ensureGiftAnimation,
    sendProfileGift,
    notifyError,
    logout,
  }
})
