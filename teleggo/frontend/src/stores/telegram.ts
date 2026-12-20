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
import { createFoldersController, type ChatFolderInfo } from './telegram/folders'
import { createGlobalSearchController } from './telegram/globalSearch'
import { createAuthController } from './telegram/auth'
import { openMention, openTelegramLink } from './telegram/links'
import { handleAuthUpdate } from './telegram/updateAuth'
import { handleErrorUpdate } from './telegram/updateErrors'
import { handleChatUpdate } from './telegram/updateChats'
import { handleMessageUpdate } from './telegram/updateMessages'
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
  const chatFolders = ref<ChatFolderInfo[]>([])
  const activeFolderId = ref<number | null>(null)
  const globalSearchOpen = ref(false)
  const globalSearchQuery = ref('')
  const globalSearchResults = shallowRef<MessageItem[]>([])
  const globalSearchTotal = ref(0)
  const globalSearchLoading = ref(false)
  const globalSearchLoadingMore = ref(false)
  const activeTab = ref<'all' | 'private' | 'groups' | 'channels' | 'unread' | 'archive' | 'folder'>('all')

  const {
    applyFolderInfos,
    applyChatLists,
    setMembership,
    belongs: chatInFolder,
    selectFolder,
    reset: resetFolders,
  } = createFoldersController({ chatFolders, activeFolderId, activeTab })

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

  // ---- Global search across chats ----------------------------------------
  const {
    search: searchGlobal,
    loadMore: loadMoreGlobalSearch,
    applyResponse: applyGlobalSearchResponse,
    applyError: applyGlobalSearchError,
    clear: clearGlobalSearch,
    hasMore: hasGlobalSearchMore,
  } = createGlobalSearchController({
    results: globalSearchResults,
    total: globalSearchTotal,
    loading: globalSearchLoading,
    loadingMore: globalSearchLoadingMore,
    mapMessage: (m) => mapMessage(m),
    notifyError: (msg) => notifyError(msg),
  })

  function openGlobalSearch(query = '') {
    globalSearchOpen.value = true
    globalSearchQuery.value = query
    if (query.trim()) searchGlobal(query)
  }

  function closeGlobalSearch() {
    globalSearchOpen.value = false
    clearGlobalSearch()
  }

  async function votePoll(chatId: number, messageId: number, pollId: string, optionId: number) {
    void pollId
    try {
      await tdlib.setPollAnswer({ chat_id: chatId, message_id: messageId, option_ids: [optionId] })
      const msg = findMessage(chatId, messageId)
      if (msg?.poll) {
        msg.poll.options = msg.poll.options.map((o) => ({ ...o, isChosen: o.id === optionId }))
      }
    } catch (e) {
      notifyError(errorMessage(e))
    }
  }

  async function gotoGlobalSearchResult(m: MessageItem) {
    globalSearchOpen.value = false
    await selectChat(m.chatId)
    await loadHistoryAround(m.chatId, m.id)
  }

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
    applyChatLists,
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
        if (activeTab.value === 'folder') {
          if (!c.inMainList || c.isArchived || !chatInFolder(c.id)) return false
          return !q || c.title.toLowerCase().includes(q)
        }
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

  // Shared context for the extracted update handlers. Built once: TDLib can
  // emit thousands of updates during startup and a fresh object per update is
  // pure garbage.
  const updateCtx = {
    authState,
    authError,
    qrLink,
    pinnedMessages,
    chats,
    messages,
    allPinnedMessages,
    replyPreviews,
    chatMessageCounts,
    topics,
    activeForumChatId,
    activeChatId,
    sessionStartSec,
    findMessage,
    setChatMessages,
    applyMessageContent,
    registerCustomEmojis,
    refreshChatPinned,
    mapMessage,
    isMessageInActiveView,
    applyGlobalSearchResponse,
    applySearchResponse,
    handlePinnedListResponse,
    handleJumpMessages,
    pendingHistory,
    historyLoaded,
    historyExhausted,
    setHistoryLoading,
    historyRequestLimit,
    getFullRichTarget: () => fullRichTarget,
    clearFullRichTarget: () => { fullRichTarget = null },
    typingChats,
    typingTimers,
    chatNotifSettings,
    chatAvatarFiles,
    mainMembers,
    archiveMembers,
    mainPositions,
    archivePositions,
    applyChat,
    applyChatPositions,
    refreshChatListState,
    setMembership,
    ensureChatAvatar,
    clearAuthTransition,
    setAuthTransitionTimer: (fn: () => void) => {
      if (authTransitionTimer) clearTimeout(authTransitionTimer)
      authTransitionTimer = setTimeout(fn, 900)
    },
    loadInitialChats,
    preloadTopChats,
    setOption: (value: boolean) => {
      void tdlib.setOption({ name: 'prefer_ipv6', value: { '@type': 'optionValueBoolean', value } })
    },
    handleJumpError,
    handlePinnedListError,
    applyGlobalSearchError,
    notifyError,
    getChannelCheck: () => channelCheckChat,
    clearChannelCheck: () => { channelCheckChat = null },
  }

  function handleUpdate(u: any) {
    if (handleChatUpdate(u, updateCtx)) return
    if (handleMessageUpdate(u, updateCtx)) return
    switch (u['@type']) {
      case 'updateAuthorizationState': {
        handleAuthUpdate(u, updateCtx)
        break
      }

      case 'error': {
        handleErrorUpdate(u, updateCtx)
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

      case 'updateChatFolders': {
        applyFolderInfos(u.chat_folders)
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

  const {
    showPhoneAuth,
    requestQrAuth,
    refreshQr,
    submitPhone,
    submitCode,
    submitPassword,
  } = createAuthController({ authState, authError, clearAuthTransition })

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
      resetFolders()
      closeGlobalSearch()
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
    chatFolders,
    activeFolderId,
    selectFolder,
    globalSearchOpen,
    globalSearchQuery,
    globalSearchResults,
    globalSearchTotal,
    globalSearchLoading,
    globalSearchLoadingMore,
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
    openGlobalSearch,
    closeGlobalSearch,
    gotoGlobalSearchResult,
    votePoll,
    searchGlobal,
    loadMoreGlobalSearch,
    hasGlobalSearchMore,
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
