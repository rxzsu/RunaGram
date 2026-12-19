import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { Events } from '@wailsio/runtime'
import { TeleggoService } from '../../bindings/teleggo'
import { tdlib } from '../tdlib/api'
import { useSettingsStore } from './settings'
import {
  PRIVACY_SETTING_KEYS,
  cssColor,
  giftSticker,
  parsePrivacyMode,
  unwrapGiftObj,
} from './telegram/helpers'
import {
  documentMessageContent,
  extractText,
  formatChatAction,
  formatUserStatus,
  historyKey,
  isRegularGift,
  isUpgradedGiftMessage,
  lastMessageInfo,
  messageGiftCard,
  minithumbnailUrl,
  parseReactions,
  pickPhotoSize,
  pickPhotoSizeEntry,
  toTopicId,
  voiceNoteMessageContent,
  type ReactionItem,
} from '../utils/telegram'
import {
  collectCustomEmojiIds,
  emojiSpan,
  formatTextHtml,
  renderRichBlocks,
  richMessagePlainText,
  type CustomEmojiAsset,
  type CustomEmojiKind,
} from '../utils/richtext'
import { createMediaController } from './telegram/media'

export type { ReactionItem } from '../utils/telegram'

export interface ChatItem {
  id: number
  title: string
  lastMessage?: string
  lastMessageDate?: number
  lastMessageId?: number
  lastMessageOutgoing?: boolean
  unreadCount: number
  order: string
  isPinned: boolean
  isPrivate: boolean
  isBot: boolean
  privateUserId?: number
  isArchived: boolean
  inMainList: boolean
  inArchiveList: boolean
  isMarkedAsUnread: boolean
  canBeDeletedForAllUsers: boolean
  isForum: boolean
  isChannel: boolean
  supergroupId?: number
  memberCount?: number
  lastMessagePhotoUrl?: string
  canSendMessages: boolean
  isMuted: boolean
  lastReadOutboxMessageId: number
  photoFileId?: number
  photoFile?: any
  avatarUrl?: string
  // Resolved only to show a forwarded-from avatar/title; not part of any list.
  isDirectoryOnly?: boolean
}

export interface ForumTopicItem {
  id: number
  name: string
  unreadCount: number
  isPinned: boolean
  lastMessage?: string
  lastMessageDate?: number
  lastMessageId?: number
  lastMessageOutgoing?: boolean
  lastMessagePhotoUrl?: string
  order: string
  lastReadOutboxMessageId: number
}

export interface CollectibleInfo {
  username: string
  purchaseDate?: number
  currency?: string
  amount?: number
  cryptocurrency?: string
  cryptocurrencyAmount?: string
  url?: string
}

export interface UserProfile {
  id: number
  name: string
  firstName?: string
  lastName?: string
  username?: string
  activeUsernames?: string[]
  collectibleUsernames?: string[]
  phone?: string
  bio?: string
  birthdate?: string
  photoFileId?: number
  photoFile?: any
  avatarUrl?: string
  isBot?: boolean
  isPremium?: boolean
  isSupport?: boolean
  isContact?: boolean
  isMutualContact?: boolean
  commonChats?: number
  giftCount?: number
  canBeCalled?: boolean
}

export interface ProfileAudio {
  fileId: number
  title: string
  performer: string
  duration: number
  size: number
  thumbFileId?: number
  audioUrl?: string
  downloading?: boolean
}

export interface StickerSetSummary {
  id: string
  title: string
  thumbFileId?: number
}

export interface StickerItem {
  fileId: number
  thumbFileId?: number
  width: number
  height: number
  emoji: string
  isAnimated: boolean
  isVideo: boolean
}

export interface SavedAnimationItem {
  fileId: number
  thumbFileId?: number
  width: number
  height: number
  duration: number
}

export interface GiftBackground {
  center: string
  edge: string
  text: string
}

export interface ProfileGift {
  id: string
  emoji: string
  thumbFileId?: number
  animFileId?: number
  isPremium?: boolean
  isUpgraded?: boolean
  title?: string
  number?: number
  modelName?: string
  backdropName?: string
  symbolName?: string
  date?: number
  senderUserId?: number
  senderChatId?: number
  text?: string
  background?: GiftBackground
}

export interface CatalogGift {
  // TDLib encodes int64 ids as strings; Number() would silently lose precision.
  id: string
  title: string
  emoji: string
  starCount: number
  thumbFileId?: number
  animFileId?: number
  isPremium?: boolean
  isNew?: boolean
  isForBirthday?: boolean
  remaining?: number
  background?: GiftBackground
}

export type ForwardKind = 'user' | 'chat' | 'channel' | 'hidden'

export interface ForwardInfo {
  kind: ForwardKind
  title: string
  userId?: number
  chatId?: number
  authorSignature?: string
}

export interface GiftMessageInfo {
  emoji: string
  thumbFileId?: number
  animFileId?: number
  background?: GiftBackground
  isUpgraded?: boolean
  title?: string
  number?: number
  modelName?: string
  backdropName?: string
}

export interface MessageItem {
  mediaAlbumId?: string
  id: number
  chatId: number
  topicId?: number
  isOutgoing: boolean
  senderName?: string
  senderUserId?: number
  forward?: ForwardInfo
  giftInfo?: GiftMessageInfo
  text: string
  html?: string
  date: number
  photoFileId?: number
  photoFile?: any
  photoUrl?: string
  photoWidth?: number
  photoHeight?: number
  photoFullFile?: any
  photoFullUrl?: string
  hasSpoiler?: boolean
  isVideo?: boolean
  isAnimation?: boolean
  isVideoNote?: boolean
  videoFile?: any
  videoUrl?: string
  videoLoading?: boolean
  videoProgress?: number
  videoError?: boolean
  videoNoteDuration?: number
  isVoiceNote?: boolean
  voiceFile?: any
  voiceUrl?: string
  voiceDuration?: number
  voiceWaveform?: number[]
  isSticker?: boolean
  isAnimatedEmoji?: boolean
  stickerFile?: any
  stickerUrl?: string
  stickerIsVideo?: boolean
  documentFile?: any
  documentName?: string
  documentSize?: number
  documentUrl?: string
  audioTrack?: ProfileAudio
  commentCount?: number
  viewCount?: number
  authorSignature?: string
  replyToMessageId?: number
  isPinned?: boolean
  reactions?: ReactionItem[]
}

export type AuthState =
  | 'uninitialized'
  | 'missing_credentials'
  | 'wait_phone'
  | 'wait_qr'
  | 'qr_success'
  | 'wait_code'
  | 'wait_password'
  | 'ready'

// TDLib thumbnail size used in the chat flow. Big enough to look sharp at the
// displayed size without downloading the original for every message; the
// original is only fetched when the fullscreen preview is opened.
const PHOTO_MAX_SIDE = 800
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
  const messages = ref<Record<number, MessageItem[]>>({})
  const pinnedMessages = ref<Record<number, MessageItem | null>>({})
  const allPinnedMessages = ref<Record<number, MessageItem[]>>({})
  const pinnedMessagesLoading = ref<Record<number, boolean>>({})
  const pinnedMessagesError = ref<Record<number, string>>({})
  const activeVideoNote = ref<{ msgId: number; senderName: string; currentTime: number; duration: number; progress: number } | null>(null)
  const activeSessions = ref<any[]>([])
  const chatSearchResults = ref<MessageItem[]>([])
  const chatSearchLoading = ref(false)
  const chatSearchTotal = ref(0)
  let chatSearchSeq = 0
  const privacyRules = ref<Record<string, 'all' | 'contacts' | 'nobody'>>({})
  const privacyLoading = ref(false)
  const privacySaving = ref<Record<string, boolean>>({})
  const storageSizeBytes = ref<number | null>(null)
  const replyPreviews = ref<Record<string, MessageItem>>({})
  const me = ref<{ id: number; name: string; username?: string; phone?: string } | null>(null)
  const profiles = ref<Record<number, UserProfile>>({})
  const collectibleInfos = ref<Record<string, CollectibleInfo>>({})
  const collectibleRequested = new Set<string>()
  // Avatars of users that are shown outside a full profile (forwards, gift
  // senders, own account). Kept apart from `profiles` so startup does not
  // create a profile object for every user in the account.
  const userAvatars = ref<Record<number, string>>({})
  const profileUserId = ref<number | null>(null)
  const profileLoading = ref(false)
  const profileGifts = ref<ProfileGift[]>([])
  const profileGiftsLoading = ref(false)
  const profileAudios = ref<ProfileAudio[]>([])
  const profileAudioUrls = ref<Record<number, string>>({})
  const profileAudiosLoading = ref(false)
  const stickerSets = ref<StickerSetSummary[]>([])
  const stickerSetItems = ref<Record<string, StickerItem[]>>({})
  const stickerSetsLoading = ref(false)
  const savedAnimations = ref<SavedAnimationItem[]>([])
  const savedAnimationsLoading = ref(false)
  const pendingAudioOwners: { userId: number; at: number }[] = []
  const availableGifts = ref<CatalogGift[]>([])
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
  const requestedCustomEmojis = new Set<string>()
  const pendingCustomEmojiIds: string[] = []
  let customEmojiFlushTimer: ReturnType<typeof setTimeout> | undefined
  // Sticker file id -> emoji id + rendering kind, so updateFile completions can
  // be routed straight to the inline emoji asset map.
  const customEmojiFiles = new Map<number, { id: string; kind: CustomEmojiKind }>()
  const CUSTOM_EMOJI_BATCH = 100
  const CUSTOM_EMOJI_PRIORITY = 24

  function customEmojiKind(format: string | undefined): CustomEmojiKind {
    if (format === 'stickerFormatTgs') return 'tgs'
    if (format === 'stickerFormatWebm') return 'video'
    return 'image'
  }

  function customEmojiIdOf(sticker: any): string {
    const full = sticker?.full_type
    if (full?.['@type'] === 'stickerFullTypeCustomEmoji' && full.custom_emoji_id != null) {
      return String(full.custom_emoji_id)
    }
    return sticker?.id != null ? String(sticker.id) : ''
  }

  function applyCustomEmojiFile(id: string, kind: CustomEmojiKind, file: any) {
    if (!id || !file?.id) return
    const cached = getCachedMedia(file.id)
    if (cached) {
      if (customEmojiAssets.value[id]?.url !== cached) customEmojiAssets.value[id] = { url: cached, kind }
      return
    }
    customEmojiFiles.set(file.id, { id, kind })
    if (file.local?.is_downloading_completed && file.local.path) {
      const url = localMediaUrl(file.local.path)
      cacheMedia(file.id, url)
      customEmojiAssets.value[id] = { url, kind }
      return
    }
    requestFileDownload(file.id, CUSTOM_EMOJI_PRIORITY)
  }

  // Registers a sticker object that is already known (e.g. messageAnimatedEmoji)
  // without asking TDLib for it again.
  function registerCustomEmojiSticker(sticker: any) {
    const id = customEmojiIdOf(sticker)
    if (!id) return
    requestedCustomEmojis.add(id)
    const kind = customEmojiKind(sticker?.format?.['@type'])
    const file = sticker?.sticker
    if (file?.id) applyCustomEmojiFile(id, kind, file)
  }

  function flushCustomEmojiRequests() {
    customEmojiFlushTimer = undefined
    if (pendingCustomEmojiIds.length === 0) return
    const batch = pendingCustomEmojiIds.splice(0, CUSTOM_EMOJI_BATCH)
    if (pendingCustomEmojiIds.length > 0) {
      customEmojiFlushTimer = setTimeout(flushCustomEmojiRequests, 0)
    }
    void tdlib.getCustomEmojiStickers({
      custom_emoji_ids: batch,
      '@extra': 'custom-emoji',
    } as any)
  }

  // Scans message HTML for inline custom emoji placeholders and resolves their
  // sticker files once per emoji id.
  function registerCustomEmojis(html: string | undefined) {
    const ids = collectCustomEmojiIds(html)
    if (ids.length === 0) return
    let queued = false
    for (const id of ids) {
      if (!id || requestedCustomEmojis.has(id)) continue
      requestedCustomEmojis.add(id)
      pendingCustomEmojiIds.push(id)
      queued = true
    }
    if (queued && customEmojiFlushTimer === undefined) {
      customEmojiFlushTimer = setTimeout(flushCustomEmojiRequests, 0)
    }
  }

  function handleCustomEmojiFile(file: any) {
    if (!file?.id) return
    const ref = customEmojiFiles.get(file.id)
    if (!ref) return
    if (!file.local?.is_downloading_completed || !file.local.path) return
    const url = localMediaUrl(file.local.path)
    cacheMedia(file.id, url)
    if (customEmojiAssets.value[ref.id]?.url !== url) {
      customEmojiAssets.value[ref.id] = { url, kind: ref.kind }
    }
  }

  function applyCustomEmojiStickers(stickers: any[]) {
    for (const sticker of stickers || []) {
      if (!sticker) continue
      const id = customEmojiIdOf(sticker)
      if (!id) continue
      const kind = customEmojiKind(sticker.format?.['@type'])
      const file = sticker.sticker?.id ? sticker.sticker : sticker.thumbnail?.file
      if (file?.id) applyCustomEmojiFile(id, kind, file)
    }
  }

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
  let profileLoadingTimer: ReturnType<typeof setTimeout> | undefined
  let profileChatTarget: number | null = null
  let profileChatTimer: ReturnType<typeof setTimeout> | undefined
  const pendingGiftOwners: { userId: number; at: number }[] = []
  let giftsLoadingTimer: ReturnType<typeof setTimeout> | undefined
  const pendingFullInfo: number[] = []
  let pinnedSeq = 0
  const pinnedRequestSeq = new Map<number, number>()
  const pinnedPageState = new Map<number, { seq: number; items: MessageItem[]; total: number; pages: number }>()
  // Jump-to-message state: one in-flight context request per chat.
  let jumpSeq = 0
  const jumpRequestSeq = new Map<number, number>()
  const jumpWaiters = new Map<number, { seq: number; resolve: (ok: boolean) => void; timer: ReturnType<typeof setTimeout> }>()
  const JUMP_CONTEXT = 20
  const JUMP_TIMEOUT = 6000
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
  const giftSenderUsers = new Set<number>()
  const giftSenderChats = new Set<number>()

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
        if (activeTab.value === 'private' && (!c.isPrivate || c.isBot || botUserIds.value.has(c.privateUserId || 0))) return false
        if (activeTab.value === 'groups' && (c.isPrivate || c.isChannel)) return false
        if (activeTab.value === 'channels' && !c.isChannel) return false
        if (activeTab.value === 'unread' && c.unreadCount <= 0) return false
        return true
      })
      .filter((c) => !q || c.title.toLowerCase().includes(q))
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
    while (pendingUpdates.length > 0) {
      const update = pendingUpdates.shift()
      try {
        handleUpdate(update)
      } catch (e) {
        console.error('[tdlib:update]', e, update)
      }
      // Yield to the renderer between bursts so the window keeps painting and
      // the first chats appear immediately instead of after the whole burst.
      if (performance.now() - started >= 8) break
    }
    flushingUpdates = false
    if (pendingUpdates.length > 0) scheduleUpdateFlush(0)
  }

  function enqueueRawUpdate(raw: string) {
    try {
      const parsed = JSON.parse(raw)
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
    Events.On('tdlib:update', (ev: { data: string }) => {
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
          const [, rawChatId, rawSeq] = pinnedExtra.split(':')
          const chatId = Number(rawChatId)
          const seq = Number(rawSeq)
          if (chatId && jumpRequestSeq.get(chatId) === seq) {
            settleJump(chatId, false)
          }
          console.debug('[TDLib jump error]', chatId, u.message)
          break
        }
        if (pinnedExtra.startsWith('pinned-list:')) {
          const [, rawChatId, rawSeq] = pinnedExtra.split(':')
          const chatId = Number(rawChatId)
          const seq = Number(rawSeq)
          if (chatId && pinnedRequestSeq.get(chatId) === seq) {
            const state = pinnedPageState.get(chatId)
            pinnedPageState.delete(chatId)
            allPinnedMessages.value[chatId] = state?.items.length
              ? state.items
              : pinnedMessages.value[chatId]
                ? [pinnedMessages.value[chatId]!]
                : []
            pinnedMessagesLoading.value[chatId] = false
            pinnedMessagesError.value[chatId] = 'Не удалось загрузить закреплённые сообщения'
            console.debug('[TDLib pinned list error]', chatId, u.message)
          }
          break
        }
        const historyExtra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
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
        const arr = Array.isArray(u.animations) ? u.animations : []
        savedAnimations.value = arr
          .filter((a: any) => a?.animation?.id)
          .map((a: any): SavedAnimationItem => {
            const thumb = a.thumbnail?.file
            if (thumb) ensureGiftImage(thumb)
            return {
              fileId: a.animation.id,
              thumbFileId: thumb?.id,
              width: a.width || 320,
              height: a.height || 320,
              duration: a.duration || 0,
            }
          })
        savedAnimationsLoading.value = false
        break
      }

      case 'stickerSets': {
        const sets = Array.isArray(u.sets) ? u.sets : []
        stickerSets.value = sets.map((s: any) => {
          const thumb = s.thumbnail?.file
          if (thumb) ensureGiftImage(thumb)
          return {
            id: String(s.id ?? ''),
            title: s.title || s.name || 'Стикеры',
            thumbFileId: thumb?.id,
          }
        }).filter((s: StickerSetSummary) => !!s.id)
        stickerSetsLoading.value = false
        break
      }

      case 'stickerSet': {
        const id = String(u.id ?? '')
        if (!id) break
        const arr = Array.isArray(u.stickers) ? u.stickers : []
        stickerSetItems.value[id] = arr
          .filter((st: any) => st?.sticker?.id)
          .map((st: any): StickerItem => {
            const thumb = st.thumbnail?.file
            if (thumb) ensureGiftImage(thumb)
            const fmt = st.format?.['@type']
            return {
              fileId: st.sticker.id,
              thumbFileId: thumb?.id ?? st.sticker.id,
              width: st.width || 512,
              height: st.height || 512,
              emoji: st.emoji || '',
              isAnimated: fmt === 'stickerFormatTgs',
              isVideo: fmt === 'stickerFormatWebm',
            }
          })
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
          messages.value[u.chat_id] = list.filter((m) => !del.has(m.id))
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
        applyChat(u, !chats.value[u.id] && !isCreateTarget)
        if (giftSenderChats.has(u.id) || forwardChatIds.has(u.id)) ensureChatAvatar(u.id)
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
        // Collectible / auction / upgradable (NFT-like) gifts are intentionally
        // hidden: only plain regular gifts can be picked and sent.
        const list = (Array.isArray(u.gifts) ? u.gifts : []).filter((a: any) => isRegularGift(a?.gift))
        availableGifts.value = list
          .map(mapCatalogGift)
          .filter((g: CatalogGift) => !!g.id && g.id !== '0')
        availableGiftsLoading.value = false
        for (const gift of list) {
          const file = giftThumb(gift?.gift)
          if (file) ensureGiftImage(file)
        }
        break
      }

      case 'audios': {
        const extra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
        let owner = 0
        if (extra.startsWith('audios:')) {
          owner = Number(extra.slice(7))
        } else {
          owner = pendingAudioOwners.shift()?.userId || 0
        }
        if (owner && profileUserId.value !== owner) break
        const arr = Array.isArray(u.audios) ? u.audios : []
        profileAudios.value = arr
          .filter((a: any) => a?.audio?.id)
          .map((a: any): ProfileAudio => {
            const file = a.audio
            const localPath = file?.local?.is_downloading_completed ? file.local.path : ''
            const thumb = a.album_cover_thumbnail?.file
            if (thumb) ensureGiftImage(thumb)
            return {
              fileId: file.id,
              title: a.title || a.file_name || 'Без названия',
              performer: a.performer || 'Неизвестный исполнитель',
              duration: Number(a.duration || 0),
              size: Number(file.size || file.expected_size || 0),
              thumbFileId: thumb?.id,
              audioUrl: localPath ? `/tdmedia/?path=${encodeURIComponent(localPath)}` : undefined,
              downloading: false,
            }
          })
        profileAudiosLoading.value = false
        break
      }

      case 'receivedGifts': {
        const pending = pendingGiftOwners.shift()
        if (!pending) break
        const owner = pending.userId
        // Response for a profile the user already closed/switched away from.
        if (profileUserId.value !== owner) break
        const list = (Array.isArray(u.gifts) ? u.gifts : []).filter((g: any) => !!g?.gift)
        profileGifts.value = list.map(mapProfileGift).filter((g: ProfileGift) => !!g.id)
        profileGiftsLoading.value = false
        if (giftsLoadingTimer) {
          clearTimeout(giftsLoadingTimer)
          giftsLoadingTimer = undefined
        }
        for (const gift of list) {
          requestGiftSender(gift)
          const raw = unwrapGiftObj(gift?.gift)
          const file = giftSticker(raw)?.thumbnail?.file
          if (file) ensureGiftImage(file)
        }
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
          list.push(item)
          messages.value[m.chat_id] = list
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
        const extra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
        if (extra.startsWith('collectible:')) {
          const uname = extra.slice(12).toLowerCase()
          if (uname) {
            collectibleInfos.value[uname] = {
              username: uname,
              purchaseDate: u.purchase_date || undefined,
              currency: u.currency || undefined,
              amount: typeof u.amount === 'number' ? u.amount : undefined,
              cryptocurrency: u.cryptocurrency || undefined,
              cryptocurrencyAmount: u.cryptocurrency_amount ? String(u.cryptocurrency_amount) : undefined,
              url: u.url || undefined,
            }
          }
        }
        break
      }

      case 'sessions': {
        activeSessions.value = Array.isArray(u.sessions) ? u.sessions : []
        break
      }

      case 'userPrivacySettingRules': {
        const extra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
        if (extra.startsWith('privacy:')) {
          const key = extra.slice(8)
          privacyRules.value[key] = parsePrivacyMode(u.rules)
          privacyLoading.value = false
        }
        break
      }

      case 'updateUserPrivacySettingRules': {
        const settingType = u.setting?.['@type']
        if (typeof settingType === 'string' && u.rules) {
          privacyRules.value[settingType] = parsePrivacyMode(u.rules)
        }
        break
      }

      case 'storageStatistics': {
        storageSizeBytes.value = typeof u.size === 'number' ? u.size : 0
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
        const arr = Array.isArray(u.messages) ? u.messages : []
        if (extra.startsWith('search:')) {
          const [, rawChatId, rawSeq] = extra.split(':')
          const seq = Number(rawSeq)
          const chatId = Number(rawChatId)
          if (chatId === activeChatId.value && seq === chatSearchSeq) {
            chatSearchResults.value = arr
              .filter((m: any) => !!m)
              .map((m: any) => {
                try {
                  return mapMessage(m)
                } catch {
                  return null
                }
              })
              .filter((m: MessageItem | null): m is MessageItem => m !== null)
            chatSearchTotal.value = typeof u.total_count === 'number' ? u.total_count : chatSearchResults.value.length
            chatSearchLoading.value = false
          }
          break
        }
        let chatId = 0
        let seq = 0
        if (extra.startsWith('pinned-list:')) {
          const [, rawChatId, rawSeq] = extra.split(':')
          chatId = Number(rawChatId)
          seq = Number(rawSeq)
        } else if (arr[0]?.chat_id && pinnedMessagesLoading.value[arr[0].chat_id]) {
          chatId = arr[0].chat_id
          seq = pinnedRequestSeq.get(chatId) || 0
        }
        if (!chatId || pinnedRequestSeq.get(chatId) !== seq) break
        const state = pinnedPageState.get(chatId) ?? {
          seq,
          items: [],
          total: Math.max(0, Number(u.total_count) || 0),
          pages: 0,
        }
        if (state.seq !== seq) break
        state.pages += 1
        state.total = Math.max(state.total, Number(u.total_count) || arr.length)
        const mapped = arr
          .filter((m: any) => !!m)
          .map((m: any) => {
            try {
              return mapMessage(m)
            } catch (e) {
              console.error('[mapMessage]', e, m)
              return null
            }
          })
          .filter((m: MessageItem | null): m is MessageItem => m !== null)
        const seen = new Set(state.items.map((item) => item.id))
        for (const item of mapped) {
          if (!seen.has(item.id)) {
            seen.add(item.id)
            state.items.push(item)
          }
        }
        pinnedPageState.set(chatId, state)
        const nextFrom = Number(u.next_from_message_id) || 0
        const canLoadMore =
          state.pages < 10 &&
          arr.length > 0 &&
          nextFrom > 0 &&
          state.items.length < state.total
        if (canLoadMore) {
          requestPinnedPage(chatId, seq, nextFrom, 0)
          break
        }
        pinnedPageState.delete(chatId)
        allPinnedMessages.value[chatId] = state.items
        pinnedMessagesLoading.value[chatId] = false
        pinnedMessagesError.value[chatId] = ''
        break
      }

      case 'messages': {
        const arr = u.messages as any[] | undefined
        const extra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
        if (extra.startsWith('jump:')) {
          // A context window fetched around a pinned message. It is merged into
          // the loaded list instead of replacing it, so nothing already on
          // screen is lost.
          const [, rawChatId, rawSeq] = extra.split(':')
          const jumpChatId = Number(rawChatId)
          const jumpSeqValue = Number(rawSeq)
          if (jumpChatId && jumpRequestSeq.get(jumpChatId) === jumpSeqValue) {
            const mappedJump = (arr ?? [])
              .filter((m: any) => !!m)
              .map((m: any) => {
                try {
                  return mapMessage(m)
                } catch (e) {
                  console.error('[mapMessage]', e, m)
                  return null
                }
              })
              .filter((m: MessageItem | null): m is MessageItem => m !== null)
            mergeJumpMessages(jumpChatId, mappedJump)
            settleJump(jumpChatId, true)
          }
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
        const isInitialLoad = !historyLoaded.has(key)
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
        messages.value[chatId] = [...incoming, ...existing]
        const foundPinned = messages.value[chatId].find((m) => m.isPinned)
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

  function applyMessageContent(msg: MessageItem, content: any) {
    const type = content?.['@type']
    let text = extractText(content)
    let html: string | undefined
    if (type === 'messagePhoto' || type === 'messageVideo') {
      msg.hasSpoiler = !!content.has_spoiler
      text = content.caption?.text || ''
      html = formatTextHtml(text, content.caption?.entities)
    } else if (type === 'messageText') {
      text = content.text?.text || ''
      html = formatTextHtml(text, content.text?.entities)
    } else if (type === 'messageRichMessage') {
      const rich = content.message || {}
      text = richMessagePlainText(rich)
      html = renderRichBlocks(rich.blocks)
      const key = `${msg.chatId}:${msg.id}`
      if (rich.is_full === false && !fullRichRequested.has(key)) {
        fullRichRequested.add(key)
        fullRichTarget = { chatId: msg.chatId, messageId: msg.id }
        void tdlib.getFullRichMessage({ chat_id: msg.chatId, message_id: msg.id })
      }
    } else if (type === 'messageGift' || type === 'messageUpgradedGift' || type === 'messageRefundedUpgradedGift') {
      text = content.text?.text || ''
      html = formatTextHtml(text, content.text?.entities)
      const gift = messageGiftCard(content)
      if (gift) {
        const isUpgraded = type === 'messageUpgradedGift' || isUpgradedGiftMessage(content) || !!gift.model
        const sticker = giftSticker(gift)
        const file = sticker?.thumbnail?.file
        if (file) ensureGiftImage(file)
        const anim = sticker?.sticker
        if (anim?.id) ensureGiftImage(anim)
        msg.giftInfo = {
          emoji: sticker?.emoji || '🎁',
          thumbFileId: file?.id,
          animFileId: anim?.id,
          background: giftBackground(gift),
          isUpgraded,
          title: gift.title || undefined,
          number: typeof gift.number === 'number' ? gift.number : (typeof content.unique_gift_number === 'number' && content.unique_gift_number > 0 ? content.unique_gift_number : undefined),
          modelName: gift.model?.name || undefined,
          backdropName: gift.backdrop?.name || undefined,
        }
      } else {
        msg.giftInfo = undefined
      }
    } else if (type === 'messageAnimatedEmoji') {
      const animated = content.animated_emoji
      const sticker = animated?.sticker
      const emoji = content.emoji || sticker?.emoji || ''
      const emojiId = customEmojiIdOf(sticker)
      msg.isAnimatedEmoji = true
      text = emoji
      html = emojiId ? emojiSpan(emojiId, emoji, true) : undefined
      if (sticker) registerCustomEmojiSticker(sticker)
    } else if (type === 'messageVideoNote') {
      text = ''
      msg.giftInfo = undefined
    } else {
      msg.giftInfo = undefined
    }
    msg.text = text
    msg.html = html
    registerCustomEmojis(html)
  }

  function mapMessage(m: any): MessageItem {
    let photoFileId: number | undefined
    let photoFile: any
    let photoUrl: string | undefined
    let photoWidth: number | undefined
    let photoHeight: number | undefined
    let photoFullFile: any
    let photoFullUrl: string | undefined
    let hasSpoiler = false
    let html: string | undefined
    let isVideo = false
    let isAnimation = false
    let isVideoNote = false
    let videoFile: any
    let videoUrl: string | undefined
    let videoNoteDuration: number | undefined
    let isVoiceNote = false
    let audioTrack: ProfileAudio | undefined
    let voiceUrl: string | undefined
    let voiceDuration: number | undefined
    let voiceWaveform: number[] | undefined
    let isSticker = false
    let isAnimatedEmoji = false
    let stickerFile: any
    let stickerUrl: string | undefined
    let stickerIsVideo = false
    let documentFile: any
    let documentName: string | undefined
    let documentSize: number | undefined
    let documentUrl: string | undefined
    let voiceFile: any
    let giftInfo: GiftMessageInfo | undefined
    let text = extractText(m.content)
    if (m.content?.['@type'] === 'messagePhoto') {
      text = m.content.caption?.text || ''
      html = formatTextHtml(text, m.content.caption?.entities)
      hasSpoiler = !!m.content.has_spoiler
      const photo = m.content.photo
      const size = pickPhotoSizeEntry(photo, PHOTO_MAX_SIDE)
      const file = size?.photo
      if (file?.id) {
        photoFileId = file.id
        photoFile = file
        photoWidth = size.width || undefined
        photoHeight = size.height || undefined
        photoUrl = getCachedMedia(file.id) || minithumbnailUrl(photo)
        // Keep the original only as a reference; it is downloaded on preview.
        photoFullFile = pickPhotoSize(photo, Number.POSITIVE_INFINITY)
        if (photoFullFile?.id) photoFullUrl = getCachedMedia(photoFullFile.id)
      }
    } else if (m.content?.['@type'] === 'messageVideo') {
      isVideo = true
      hasSpoiler = !!m.content.has_spoiler
      text = m.content.caption?.text || ''
      html = formatTextHtml(text, m.content.caption?.entities)
      const video = m.content.video
      // messageVideo.video is the playable file itself in TDLib 1.8.72.
      // Older schemas wrapped it as { file }; support both shapes.
      videoFile = video?.video?.file ?? video?.video
      if (videoFile?.id) {
        const cachedVideo = getCachedMedia(videoFile.id)
        if (cachedVideo) {
          videoUrl = cachedVideo
        } else if (videoFile.local?.is_downloading_completed && videoFile.local.path) {
          videoUrl = media.localMediaUrl(videoFile.local.path)
          cacheMedia(videoFile.id, videoUrl)
        }
      }
      const file = video?.thumbnail?.file
      if (file?.id) {
        photoFileId = file.id
        photoFile = file
        photoWidth = video.thumbnail?.width || video.width || undefined
        photoHeight = video.thumbnail?.height || video.height || undefined
        photoUrl = getCachedMedia(file.id) || minithumbnailUrl(video)
        // Download starts only when the message scrolls into view.
        trackMessagePhoto(m.chat_id, m.id, file)
      } else {
        photoUrl = minithumbnailUrl(video)
      }
    } else if (m.content?.['@type'] === 'messageVideoNote') {
      isVideo = true
      isVideoNote = true
      text = ''
      const note = m.content.video_note
      videoNoteDuration = note?.duration || undefined
      // In TDLib 1.8.72 videoNote.video is the file itself; older schemas
      // wrapped it as { file }. Support both shapes.
      videoFile = note?.video?.file ?? note?.video
      if (videoFile?.id) {
        // Already downloaded (or still in the URL cache): show the video
        // right away instead of the static thumbnail.
        const cachedVideo = getCachedMedia(videoFile.id)
        if (cachedVideo) {
          videoUrl = cachedVideo
        } else if (videoFile.local?.is_downloading_completed && videoFile.local.path) {
          videoUrl = media.localMediaUrl(videoFile.local.path)
          cacheMedia(videoFile.id, videoUrl)
        }
      }
      const file = note?.thumbnail?.file
      if (file?.id) {
        photoFileId = file.id
        photoFile = file
        photoWidth = note.thumbnail?.width || undefined
        photoHeight = note.thumbnail?.height || undefined
        photoUrl = getCachedMedia(file.id) || minithumbnailUrl(note)
        // Download starts only when the message scrolls into view.
        trackMessagePhoto(m.chat_id, m.id, file)
      } else {
        photoUrl = minithumbnailUrl(note)
      }
    } else if (m.content?.['@type'] === 'messageGift') {
      text = m.content.text?.text || ''
      html = formatTextHtml(text, m.content.text?.entities)
      const gift = messageGiftCard(m.content)
      if (gift) {
        const sticker = gift.sticker
        const file = sticker?.thumbnail?.file
        if (file) ensureGiftImage(file)
        giftInfo = {
          emoji: sticker?.emoji || '🎁',
          thumbFileId: file?.id,
          background: giftBackground(gift),
        }
      }
    } else if (m.content?.['@type'] === 'messageAudio') {
      const a = m.content.audio
      const file = a?.audio
      if (file?.id) {
        const localPath = file?.local?.is_downloading_completed ? file.local.path : ''
        const thumb = a?.album_cover_thumbnail?.file
        if (thumb) ensureGiftImage(thumb)
        audioTrack = {
          fileId: file.id,
          title: a?.title || a?.file_name || 'Без названия',
          performer: a?.performer || 'Неизвестный исполнитель',
          duration: Number(a?.duration || 0),
          size: Number(file.size || file.expected_size || 0),
          thumbFileId: thumb?.id,
          audioUrl: localPath ? media.localMediaUrl(localPath) : profileAudioUrls.value[file.id],
          downloading: false,
        }
        text = m.content.caption?.text || ''
        html = text ? formatTextHtml(text, m.content.caption?.entities) : undefined
      }
    } else if (m.content?.['@type'] === 'messageVoiceNote') {
      isVoiceNote = true
      const vn = m.content.voice_note
      voiceDuration = vn?.duration
      if (typeof vn?.waveform === 'string' && vn.waveform.length > 0) {
        try {
          const bin = atob(vn.waveform)
          const totalBits = bin.length * 8
          const count = Math.floor(totalBits / 5)
          const samples: number[] = []
          for (let i = 0; i < count; i++) {
            const bit = i * 5
            const byteIdx = bit >> 3
            const offset = bit & 7
            const lo = bin.charCodeAt(byteIdx)
            const hi = byteIdx + 1 < bin.length ? bin.charCodeAt(byteIdx + 1) : 0
            const val = ((lo | (hi << 8)) >> offset) & 0x1f
            samples.push(Math.round(14 + (val / 31) * 86))
          }
          if (samples.length > 0) {
            voiceWaveform = Array.from({ length: 36 }, (_, i) => {
              const idx = Math.min(samples.length - 1, Math.floor((i * samples.length) / 36))
              return samples[idx]
            })
          }
        } catch {
          // ignore invalid waveform
        }
      }
      const vf = vn?.voice
      voiceFile = vf
      if (vf?.local?.is_downloading_completed && vf.local.path) {
        voiceUrl = media.localMediaUrl(vf.local.path)
      } else if (vf?.id) {
        // Tracked here, downloaded only when the voice note scrolls into view.
        trackFileField(m.chat_id, m.id, vf, 'voiceUrl')
      }
      text = m.content.caption?.text || ''
      html = text ? formatTextHtml(text, m.content.caption?.entities) : ''
    } else if (m.content?.['@type'] === 'messageSticker') {
      isSticker = true
      const st = m.content.sticker
      const fmt = st?.format?.['@type']
      stickerIsVideo = fmt === 'stickerFormatWebm'
      const sf = fmt === 'stickerFormatTgs' ? (st?.thumbnail?.file || st?.sticker) : st?.sticker
      stickerFile = sf
      if (sf?.local?.is_downloading_completed && sf.local.path) {
        stickerUrl = media.localMediaUrl(sf.local.path)
      } else if (sf?.id) {
        // Tracked here, downloaded only when the sticker scrolls into view.
        trackFileField(m.chat_id, m.id, sf, 'stickerUrl')
      }
      text = st?.emoji || ''
    } else if (m.content?.['@type'] === 'messageAnimation') {
      isAnimation = true
      isVideo = true
      const anim = m.content.animation
      videoFile = anim?.animation
      if (videoFile?.local?.is_downloading_completed && videoFile.local.path) {
        videoUrl = media.localMediaUrl(videoFile.local.path)
      }
      // GIFs are downloaded on visibility (or on click), not for the whole
      // history at once — animations are large and most of them are off-screen.
      if (anim?.minithumbnail?.data) {
        photoUrl = minithumbnailUrl(anim.minithumbnail.data)
      }
      text = m.content.caption?.text || ''
      html = text ? formatTextHtml(text, m.content.caption?.entities) : ''
    } else if (m.content?.['@type'] === 'messageDocument') {
      const doc = m.content.document
      documentName = doc?.file_name || 'Документ'
      documentFile = doc?.document
      documentSize = documentFile?.size || documentFile?.expected_size
      if (documentFile?.local?.is_downloading_completed && documentFile.local.path) {
        documentUrl = media.localMediaUrl(documentFile.local.path)
      }
      text = m.content.caption?.text || ''
      html = text ? formatTextHtml(text, m.content.caption?.entities) : ''
    } else if (m.content?.['@type'] === 'messageText') {
      text = m.content.text?.text || ''
      html = formatTextHtml(text, m.content.text?.entities)
    } else if (m.content?.['@type'] === 'messageRichMessage') {
      const rich = m.content.message || {}
      text = richMessagePlainText(rich)
      html = renderRichBlocks(rich.blocks)
      const key = `${m.chat_id}:${m.id}`
      if (rich.is_full === false && !fullRichRequested.has(key)) {
        fullRichRequested.add(key)
        fullRichTarget = { chatId: m.chat_id, messageId: m.id }
        void tdlib.getFullRichMessage({ chat_id: m.chat_id, message_id: m.id })
      }
    } else if (m.content?.['@type'] === 'messageAnimatedEmoji') {
      // A big animated emoji message: the sticker object is embedded, so it can
      // be downloaded right away without an extra getCustomEmojiStickers call.
      const animated = m.content.animated_emoji
      const sticker = animated?.sticker
      const emoji = m.content.emoji || sticker?.emoji || ''
      const emojiId = customEmojiIdOf(sticker)
      isAnimatedEmoji = true
      text = emoji
      html = emojiId ? emojiSpan(emojiId, emoji, true) : undefined
      if (sticker) registerCustomEmojiSticker(sticker)
    }
    // Resolve any inline custom emoji referenced by the rendered HTML.
    registerCustomEmojis(html)
    if (m.reply_to?.['@type'] === 'messageReplyToMessage' && m.reply_to.message_id) {
      const rKey = `${m.chat_id}:${m.id}`
      const inList = messages.value[m.chat_id]?.some((x) => x.id === m.reply_to.message_id)
      if (!inList && !replyPreviews.value[rKey]) {
        void tdlib.getRepliedMessage({
          chat_id: m.chat_id,
          message_id: m.id,
          '@extra': `reply:${rKey}`,
        } as any)
      }
    }
    return {
      id: m.id,
      chatId: m.chat_id,
      topicId: toTopicId(m.topic_id),
      isOutgoing: !!m.is_outgoing,
      senderName: resolveSender(m.sender_id),
      senderUserId: m.sender_id?.['@type'] === 'messageSenderUser' ? m.sender_id.user_id : undefined,
      forward: mapForward(m),
      text,
      html,
      date: m.date,
      photoFileId,
      photoFile,
      photoUrl,
      photoWidth,
      photoHeight,
      photoFullFile,
      photoFullUrl,
      hasSpoiler,
      isVideo,
      isAnimation,
      isVideoNote,
      videoFile,
      videoUrl,
      videoNoteDuration,
      isVoiceNote,
      voiceFile,
      voiceUrl,
      voiceDuration,
      voiceWaveform,
      isSticker,
      isAnimatedEmoji,
      stickerFile,
      stickerUrl,
      stickerIsVideo,
      documentFile,
      documentName,
      documentSize,
      documentUrl,
      audioTrack,
      giftInfo,
      commentCount: m.interaction_info?.reply_info?.reply_count || undefined,
      viewCount: m.interaction_info?.view_count || undefined,
      authorSignature: m.author_signature || undefined,
      replyToMessageId: m.reply_to?.message_id,
      isPinned: !!m.is_pinned,
      mediaAlbumId: m.media_album_id && String(m.media_album_id) !== '0' ? String(m.media_album_id) : undefined,
      reactions: parseReactions(m.interaction_info?.reactions?.reactions),
    }
  }

  function resolveSender(sender: any): string {
    if (!sender) return ''
    if (sender['@type'] === 'messageSenderUser') {
      return users.value[sender.user_id] || `User ${sender.user_id}`
    }
    if (sender['@type'] === 'messageSenderChat') {
      return chats.value[sender.chat_id]?.title || ''
    }
    return ''
  }

  function requestForwardChat(chatId: number) {
    if (chats.value[chatId] || forwardChatIds.has(chatId)) return
    forwardChatIds.add(chatId)
    void tdlib.getChat({ chat_id: chatId })
  }

  function mapForward(m: any): ForwardInfo | undefined {
    const origin = m.forward_info?.origin
    if (!origin) return undefined
    switch (origin['@type']) {
      case 'messageOriginUser': {
        const userId = origin.sender_user_id
        if (!forwardUserIds.has(userId)) {
          forwardUserIds.add(userId)
          void tdlib.getUser({ user_id: userId })
        }
        return { kind: 'user', userId, title: users.value[userId] || 'Пользователь' }
      }
      case 'messageOriginHiddenUser':
        return {
          kind: 'hidden',
          title: origin.sender_name || 'Скрытый пользователь',
        }
      case 'messageOriginChat': {
        const chatId = origin.sender_chat_id
        requestForwardChat(chatId)
        return {
          kind: 'chat',
          chatId,
          title: chats.value[chatId]?.title || origin.author_signature || 'Чат',
          authorSignature: origin.author_signature || undefined,
        }
      }
      case 'messageOriginChannel': {
        const chatId = origin.chat_id
        requestForwardChat(chatId)
        return {
          kind: 'channel',
          chatId,
          title: chats.value[chatId]?.title || origin.author_signature || 'Канал',
          authorSignature: origin.author_signature || undefined,
        }
      }
      default:
        return undefined
    }
  }

  function chatListKind(list: any): 'main' | 'archive' | null {
    const type = list?.['@type']
    if (type === 'chatListMain') return 'main'
    if (type === 'chatListArchive') return 'archive'
    return null
  }

  // Positions describe ordering inside a list only. TDLib can send a non-zero
  // position for a list the chat does not actually belong to (e.g. stale Main
  // position of an archived chat), so membership is never derived from here.
  function applyChatPositions(chatId: number, positions: any[] | undefined): boolean {
    if (!Array.isArray(positions)) return false
    if (positions.length === 0) {
      const had = mainPositions.has(chatId) || archivePositions.has(chatId)
      mainPositions.delete(chatId)
      archivePositions.delete(chatId)
      return had
    }
    let touched = false
    for (const position of positions) {
      const kind = chatListKind(position?.list)
      if (!kind) continue
      touched = true
      const order = String(position.order ?? '0')
      const target = kind === 'main' ? mainPositions : archivePositions
      if (order === '0') {
        target.delete(chatId)
      } else {
        target.set(chatId, { order, isPinned: !!position.is_pinned })
      }
    }
    return touched
  }

  function refreshChatListState(chatId: number) {
    const chat = chats.value[chatId]
    if (!chat) return
    const inArchive = archiveMembers.has(chatId)
    const inMain = mainMembers.has(chatId) && !inArchive
    chat.inArchiveList = inArchive
    chat.inMainList = inMain
    chat.isArchived = inArchive
    const position = inArchive
      ? archivePositions.get(chatId)
      : inMain
        ? mainPositions.get(chatId)
        : undefined
    if (position) {
      chat.order = position.order
      chat.isPinned = position.isPinned
    } else {
      chat.isPinned = false
    }
  }

  function applyChat(c: any, directoryOnly = false) {
    const id = c.id
    const previous = chats.value[id]
    // Membership comes only from chat_lists (authoritative) and from
    // updateChatAddedToList / updateChatRemovedFromList. updateNewChat in
    // TDLib 1.8.72 always carries empty chat_lists/positions, so an empty
    // snapshot must not wipe membership that was already reported.
    if (Array.isArray(c.chat_lists) && c.chat_lists.length > 0) {
      mainMembers.delete(id)
      archiveMembers.delete(id)
      for (const list of c.chat_lists) {
        const kind = chatListKind(list)
        if (kind === 'main') mainMembers.add(id)
        else if (kind === 'archive') archiveMembers.add(id)
      }
    }
    applyChatPositions(id, c.positions)
    const inArchive = archiveMembers.has(id)
    const inMain = mainMembers.has(id) && !inArchive
    const pos = inArchive ? archivePositions.get(id) : inMain ? mainPositions.get(id) : undefined
    const small = c.photo?.small
    const isPrivate = c.type?.['@type'] === 'chatTypePrivate'
    const isChannel = c.type?.['@type'] === 'chatTypeSupergroup' && !!c.type.is_channel
    const supergroupId = c.type?.['@type'] === 'chatTypeSupergroup' ? c.type.supergroup_id : previous?.supergroupId
    const privateUserId = isPrivate ? c.type?.user_id : undefined
    chats.value[id] = {
      ...(previous ?? {}),
      id,
      title: c.title || 'Без названия',
      unreadCount: c.unread_count || 0,
      order: pos?.order || previous?.order || '0',
      isPinned: pos ? pos.isPinned : false,
      isPrivate,
      isBot: privateUserId ? botUserIds.value.has(privateUserId) : false,
      privateUserId,
      isArchived: inArchive,
      inMainList: inMain,
      inArchiveList: inArchive,
      isMarkedAsUnread: !!c.is_marked_as_unread,
      canBeDeletedForAllUsers: !!c.can_be_deleted_for_all_users,
      isForum: !!c.view_as_topics,
      isChannel,
      supergroupId,
      canSendMessages: c.permissions?.can_send_basic_messages !== false,
      isMuted: (c.notification_settings?.mute_for || 0) > 0,
      lastReadOutboxMessageId: c.last_read_outbox_message_id || 0,
      photoFileId: small?.id,
      isDirectoryOnly: directoryOnly || !!chats.value[id]?.isDirectoryOnly,
      ...lastMessageInfo(c.last_message?.content),
      lastMessageDate: c.last_message?.date || undefined,
      lastMessageId: c.last_message?.id || undefined,
      lastMessageOutgoing: typeof c.last_message?.is_outgoing === 'boolean' ? c.last_message.is_outgoing : undefined,
    }
    if (small) {
      // Remember the photo file, but decode it lazily when the row scrolls
      // into view. Decoding ~150 avatars during startup blocked the chat list.
      chatAvatarFiles.set(id, small)
    }
    if (c.notification_settings) chatNotifSettings.set(id, c.notification_settings)
  }

  function ensureChatAvatar(chatId: number) {
    const chat = chats.value[chatId]
    if (!chat || chat.avatarUrl) return
    const file = chatAvatarFiles.get(chatId)
    if (file) ensureAvatar(chatId, file)
  }

  function userDisplayName(usr: any): string {
    return (
      [usr.first_name, usr.last_name].filter(Boolean).join(' ') ||
      usr.usernames?.active_usernames?.[0] ||
      usr.username ||
      (usr.id ? `User ${usr.id}` : 'Пользователь')
    )
  }

  function applyUser(usr: any) {
    if (!usr?.id) return
    const name = userDisplayName(usr)
    if (users.value[usr.id] !== name) users.value[usr.id] = name
    if (usr.type?.['@type'] === 'userTypeBot' && !botUserIds.value.has(usr.id)) {
      botUserIds.value.add(usr.id)
      // Chats may have arrived before the user type was known.
      for (const chat of Object.values(chats.value)) {
        if (chat.privateUserId === usr.id) chat.isBot = true
      }
    }
    const status = formatUserStatus(usr.status)
    if (userStatuses.value[usr.id] !== status) userStatuses.value[usr.id] = status

    const small = usr.profile_photo?.small ?? usr.photo?.small
    const existing = profiles.value[usr.id]
    // Startup sends ~160 users at once. Writing a full profile object for every
    // one of them caused a storm of reactive updates; only keep profiles that
    // are actually displayed or already cached.
    const profileWanted =
      !!existing || profileUserId.value === usr.id || giftSenderUsers.has(usr.id)
    if (profileWanted) {
      const activeUsernames: string[] = Array.isArray(usr.usernames?.active_usernames)
        ? usr.usernames.active_usernames.filter((u: any) => typeof u === 'string' && u.length > 0)
        : []
      const editableUsername = typeof usr.usernames?.editable_username === 'string' ? usr.usernames.editable_username.toLowerCase() : ''
      const collectibleUsernames = activeUsernames.filter((u) => u.toLowerCase() !== editableUsername)
      profiles.value[usr.id] = {
        ...existing,
        id: usr.id,
        name,
        firstName: usr.first_name || '',
        lastName: usr.last_name || '',
        username: activeUsernames[0] || usr.username || undefined,
        activeUsernames: activeUsernames.length ? activeUsernames : existing?.activeUsernames,
        collectibleUsernames: collectibleUsernames.length ? collectibleUsernames : existing?.collectibleUsernames,
        phone: usr.phone_number ? `+${usr.phone_number}` : existing?.phone,
        isBot: usr.type?.['@type'] === 'userTypeBot',
        isPremium: !!usr.is_premium,
        isSupport: !!usr.is_support,
        isContact: !!usr.is_contact,
        isMutualContact: !!usr.is_mutual_contact,
        photoFileId: small?.id ?? existing?.photoFileId,
      }
      if (profileUserId.value === usr.id && collectibleUsernames.length > 0) {
        loadCollectibleUsernames(collectibleUsernames)
      }
    }
    // Avatars are also shown without a profile: forwards, gift senders and the
    // account owner in the sidebar.
    const avatarWanted =
      profileWanted ||
      forwardUserIds.has(usr.id) ||
      giftSenderUsers.has(usr.id) ||
      me.value?.id === usr.id
    if (avatarWanted && small && !userAvatars.value[usr.id] && !existing?.avatarUrl) {
      ensureUserAvatar(usr.id, small)
    }

    if (profileUserId.value === usr.id) finishProfileLoading()
  }

  function formatBirthdate(birthdate: any): string | undefined {
    if (!birthdate?.day || !birthdate?.month) return undefined
    const month = new Date(2024, birthdate.month - 1, 1).toLocaleDateString('ru-RU', { month: 'long' })
    return birthdate.year ? `${birthdate.day} ${month} ${birthdate.year}` : `${birthdate.day} ${month}`
  }

  function applyUserFullInfo(userId: number, full: any) {
    if (!userId || !full) return
    const existing = profiles.value[userId]
    // Full info is emitted for many users; keep it only for opened profiles.
    if (!existing && profileUserId.value !== userId) return
    profiles.value[userId] = {
      ...existing,
      id: userId,
      name: existing?.name || users.value[userId] || 'Пользователь',
      bio: full.bio?.text || existing?.bio || '',
      birthdate: formatBirthdate(full.birthdate) || existing?.birthdate,
      commonChats: full.group_in_common_count ?? existing?.commonChats,
      giftCount: full.gift_count ?? existing?.giftCount,
      canBeCalled: full.can_be_called ?? existing?.canBeCalled,
    }
    const photo = full.personal_photo?.small ?? full.photo?.small ?? full.public_photo?.small
    if (photo?.id) {
      profiles.value[userId].photoFileId = photo.id
      ensureUserAvatar(userId, photo)
    }
    if (profileUserId.value === userId) finishProfileLoading()
  }

  function finishProfileLoading() {
    profileLoading.value = false
    if (profileLoadingTimer) {
      clearTimeout(profileLoadingTimer)
      profileLoadingTimer = undefined
    }
  }

  function loadCollectibleUsernames(list: string[]) {
    for (const raw of list) {
      const uname = raw.trim().replace(/^@/, '').toLowerCase()
      if (!uname || collectibleRequested.has(uname)) continue
      collectibleRequested.add(uname)
      void TeleggoService.SendRaw(
        JSON.stringify({
          '@type': 'getCollectibleItemInfo',
          type: { '@type': 'collectibleItemTypeUsername', username: uname },
          '@extra': `collectible:${uname}`,
        })
      )
    }
  }

  function openUserProfile(userId?: number) {
    if (!userId) return
    profileUserId.value = userId
    const chat = Object.values(chats.value).find(
      (c) => c.isPrivate && c.privateUserId === userId
    )
    const existing = profiles.value[userId]
    // Show the cached name/avatar immediately while TDLib fetches the rest.
    profiles.value[userId] = {
      ...existing,
      id: userId,
      name: existing?.name || chat?.title || users.value[userId] || 'Пользователь',
      avatarUrl: existing?.avatarUrl || userAvatars.value[userId] || chat?.avatarUrl,
      isBot: existing?.isBot || chat?.isBot,
    }
    if (chat) ensureChatAvatar(chat.id)
    profileLoading.value = true
    if (profileLoadingTimer) clearTimeout(profileLoadingTimer)
    profileLoadingTimer = setTimeout(() => {
      profileLoading.value = false
      profileLoadingTimer = undefined
    }, 8000)
    pendingFullInfo.push(userId)
    void tdlib.getUser({ user_id: userId })
    void tdlib.getUserFullInfo({ user_id: userId })
    loadProfileGifts(userId)
    loadProfileAudios(userId)
  }

  function handleProfileAudioFile(file: any) {
    if (!file?.id) return
    if (file.local?.is_downloading_completed && file.local?.path) {
      const url = `/tdmedia/?path=${encodeURIComponent(file.local.path)}`
      profileAudioUrls.value[file.id] = url
      const item = profileAudios.value.find((a) => a.fileId === file.id)
      if (item) {
        item.audioUrl = url
        item.downloading = false
      }
      for (const list of Object.values(messages.value)) {
        for (const msg of list) {
          const track = msg.audioTrack
          if (track && track.fileId === file.id) {
            track.audioUrl = url
            track.downloading = false
          }
        }
      }
      return
    }
    const item = profileAudios.value.find((a) => a.fileId === file.id)
    if (item && file.local?.is_downloading_active) {
      item.downloading = true
    }
    if (file.local?.is_downloading_active) {
      for (const list of Object.values(messages.value)) {
        for (const msg of list) {
          const track = msg.audioTrack
          if (track && track.fileId === file.id) {
            track.downloading = true
          }
        }
      }
    }
  }

  function loadProfileAudios(userId = profileUserId.value) {
    if (!userId) return
    profileAudios.value = []
    profileAudiosLoading.value = true
    pendingAudioOwners.push({ userId, at: Date.now() })
    void TeleggoService.SendRaw(
      JSON.stringify({
        '@type': 'getUserProfileAudios',
        user_id: userId,
        offset: 0,
        limit: 50,
        '@extra': `audios:${userId}`,
      })
    )
    setTimeout(() => {
      if (profileUserId.value === userId) profileAudiosLoading.value = false
    }, 5000)
  }

  function downloadProfileAudio(item: ProfileAudio) {
    if (!item?.fileId || item.audioUrl || item.downloading) return
    item.downloading = true
    void tdlib.downloadFile({
      file_id: item.fileId,
      priority: 32,
      offset: 0,
      limit: 0,
      synchronous: false,
    }).catch(() => {
      item.downloading = false
    })
  }

  function loadSavedAnimations() {
    if (savedAnimations.value.length > 0 || savedAnimationsLoading.value) return
    savedAnimationsLoading.value = true
    void tdlib.getSavedAnimations()
    setTimeout(() => {
      savedAnimationsLoading.value = false
    }, 5000)
  }

  function ensurePickerAsset(fileId?: number) {
    if (!fileId || giftImages.value[fileId]) return
    ensureGiftImage({ id: fileId })
  }

  async function sendAnimation(chatId: number, item: SavedAnimationItem) {
    const topicId = activeTopicId.value
    await tdlib.sendMessage({
      chat_id: chatId,
      ...(topicId
        ? { topic_id: { '@type': 'messageTopicForum', forum_topic_id: topicId } }
        : {}),
      input_message_content: {
        '@type': 'inputMessageAnimation',
        animation: { '@type': 'inputFileId', id: item.fileId },
        width: item.width,
        height: item.height,
        duration: item.duration,
      },
    } as any)
  }

  function loadInstalledStickerSets() {
    if (stickerSets.value.length > 0 || stickerSetsLoading.value) return
    stickerSetsLoading.value = true
    void tdlib.getInstalledStickerSets({ sticker_type: { '@type': 'stickerTypeRegular' } })
    setTimeout(() => {
      stickerSetsLoading.value = false
    }, 5000)
  }

  function loadStickerSet(setId: string) {
    if (!setId || stickerSetItems.value[setId]) return
    void tdlib.getStickerSet({ set_id: setId })
  }

  async function sendSticker(chatId: number, item: StickerItem) {
    const topicId = activeTopicId.value
    await tdlib.sendMessage({
      chat_id: chatId,
      ...(topicId
        ? { topic_id: { '@type': 'messageTopicForum', forum_topic_id: topicId } }
        : {}),
      input_message_content: {
        '@type': 'inputMessageSticker',
        sticker: { '@type': 'inputFileId', id: item.fileId },
        width: item.width,
        height: item.height,
        emoji: item.emoji,
      },
    } as any)
  }

  function giftBackground(gift: any): GiftBackground | undefined {
    const bg = gift?.backdrop?.colors || gift?.background
    if (!bg) return undefined
    return {
      center: cssColor(bg.center_color),
      edge: cssColor(bg.edge_color),
      text: cssColor(bg.text_color),
    }
  }

  function giftThumb(gift: any): any {
    return giftSticker(gift)?.thumbnail?.file
  }

  function requestGiftSender(g: any) {
    const sender = g?.sender_id
    if (sender?.['@type'] === 'messageSenderUser') {
      const userId = sender.user_id
      if (!userId || users.value[userId] || giftSenderUsers.has(userId)) return
      giftSenderUsers.add(userId)
      void tdlib.getUser({ user_id: userId }).catch(() => giftSenderUsers.delete(userId))
    } else if (sender?.['@type'] === 'messageSenderChat') {
      const chatId = sender.chat_id
      if (!chatId || chats.value[chatId] || giftSenderChats.has(chatId)) return
      giftSenderChats.add(chatId)
      void tdlib.getChat({ chat_id: chatId }).catch(() => giftSenderChats.delete(chatId))
    }
  }

  function mapProfileGift(g: any): ProfileGift {
    const sent = g?.gift || {}
    const isUpgraded = sent['@type'] === 'sentGiftUpgraded' || sent['@type'] === 'upgradedGift' || !!sent?.model
    const raw = unwrapGiftObj(sent)
    const sticker = giftSticker(raw)
    const sender = g?.sender_id
    const senderUserId = sender?.['@type'] === 'messageSenderUser' ? sender.user_id : undefined
    const senderChatId = sender?.['@type'] === 'messageSenderChat' ? sender.chat_id : undefined
    // TDLib returns received_gift_id === "" for gifts on other users' profiles
    // (it is only filled for the receiver). Build a stable synthetic key so
    // those gifts are not dropped.
    const giftId = String(raw?.id || sent?.id || '')
    const id =
      String(g?.received_gift_id || '') ||
      `g:${giftId}:${senderUserId ?? senderChatId ?? 0}:${g?.date || 0}`
    return {
      id,
      emoji: sticker?.emoji || '🎁',
      thumbFileId: sticker?.thumbnail?.file?.id,
      animFileId: sticker?.sticker?.id,
      isPremium: !!raw?.is_premium,
      isUpgraded,
      title: raw?.title || undefined,
      number: typeof raw?.number === 'number' ? raw.number : undefined,
      modelName: raw?.model?.name || undefined,
      backdropName: raw?.backdrop?.name || undefined,
      symbolName: raw?.symbol?.name || undefined,
      date: g?.date || undefined,
      senderUserId,
      senderChatId,
      text: g?.text?.text || undefined,
      background: giftBackground(raw),
    }
  }

  function mapCatalogGift(a: any): CatalogGift {
    const gift = a?.gift || {}
    return {
      // Keep int64 ids as strings: Number() rounds them and sendGift fails.
      id: String(gift.id ?? ''),
      title: a?.title || 'Подарок',
      emoji: gift.sticker?.emoji || '🎁',
      starCount: Number(gift.star_count || 0),
      thumbFileId: giftThumb(gift)?.id,
      isPremium: !!gift.is_premium,
      isNew: !!gift.is_new,
      isForBirthday: !!gift.is_for_birthday,
      remaining: gift.user_limits?.remaining_count,
      background: giftBackground(gift),
    }
  }

  function loadProfileGifts(userId = profileUserId.value) {
    if (!userId) return
    const now = Date.now()
    // Drop requests that never got a response (e.g. rejected by TDLib) so the
    // FIFO queue stays aligned with actual responses.
    while (pendingGiftOwners.length > 0 && now - pendingGiftOwners[0].at > 10000) {
      pendingGiftOwners.shift()
    }
    pendingGiftOwners.push({ userId, at: now })
    profileGifts.value = []
    profileGiftsLoading.value = true
    if (giftsLoadingTimer) clearTimeout(giftsLoadingTimer)
    giftsLoadingTimer = setTimeout(() => {
      if (profileUserId.value === userId) profileGiftsLoading.value = false
      giftsLoadingTimer = undefined
    }, 8000)
    void tdlib
      .getReceivedGifts({
        business_connection_id: '',
        owner_id: { '@type': 'messageSenderUser', user_id: userId },
        collection_id: 0,
        exclude_unsaved: false,
        exclude_saved: false,
        exclude_unlimited: false,
        exclude_upgradable: false,
        exclude_non_upgradable: false,
        exclude_upgraded: false,
        exclude_without_colors: false,
        exclude_hosted: false,
        sort_by_price: false,
        offset: '',
        limit: 100,
      })
      .catch(() => {
        if (profileUserId.value === userId) profileGiftsLoading.value = false
      })
  }

  function ensureGiftAnimation(fileId?: number) {
    if (!fileId || giftImages.value[fileId]) return
    ensureGiftImage({ id: fileId })
  }

  function loadAvailableGifts(force = false) {
    if (availableGiftsLoading.value) return
    if (availableGifts.value.length > 0 && !force) return
    availableGiftsLoading.value = true
    void tdlib
      .getAvailableGifts()
      .catch(() => {
        availableGiftsLoading.value = false
      })
    setTimeout(() => {
      availableGiftsLoading.value = false
    }, 8000)
  }

  async function sendProfileGift(giftId: string, text = '') {
    const userId = profileUserId.value
    if (!userId || pendingGiftSend.value || !giftId) return false
    const gift = availableGifts.value.find((g) => g.id === giftId)
    if (!gift) {
      notifyError('Этот подарок недоступен — можно отправлять только обычные подарки.')
      return false
    }
    pendingGiftSend.value = true
    try {
      await tdlib.sendGift({
        gift_id: giftId,
        owner_id: { '@type': 'messageSenderUser', user_id: userId },
        text: { '@type': 'formattedText', text: text.trim(), entities: [] },
        is_private: false,
        pay_for_upgrade: false,
      })
      setTimeout(() => {
        if (profileUserId.value === userId) loadProfileGifts(userId)
      }, 1500)
      return true
    } catch (e) {
      notifyError(errorMessage(e))
      return false
    } finally {
      pendingGiftSend.value = false
    }
  }

  function closeUserProfile() {
    profileUserId.value = null
    profileLoading.value = false
    profileGifts.value = []
    profileGiftsLoading.value = false
    if (profileLoadingTimer) {
      clearTimeout(profileLoadingTimer)
      profileLoadingTimer = undefined
    }
    if (giftsLoadingTimer) {
      clearTimeout(giftsLoadingTimer)
      giftsLoadingTimer = undefined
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

  // Fullscreen preview starts with the already-loaded thumbnail and upgrades
  // to the original file as soon as it is available locally.
  function loadPrivacySettings() {
    privacyLoading.value = true
    for (const key of PRIVACY_SETTING_KEYS) {
      void TeleggoService.SendRaw(
        JSON.stringify({
          '@type': 'getUserPrivacySettingRules',
          setting: { '@type': key },
          '@extra': `privacy:${key}`,
        })
      )
    }
    // Safety fallback in case a TDLib build omits a response
    setTimeout(() => {
      privacyLoading.value = false
    }, 1500)
  }

  async function setPrivacySetting(key: string, mode: 'all' | 'contacts' | 'nobody') {
    const prev = privacyRules.value[key]
    privacyRules.value[key] = mode
    privacySaving.value[key] = true
    const ruleType =
      mode === 'all'
        ? 'userPrivacySettingRuleAllowAll'
        : mode === 'contacts'
          ? 'userPrivacySettingRuleAllowContacts'
          : 'userPrivacySettingRuleRestrictAll'
    try {
      await tdlib.setUserPrivacySettingRules({
        setting: { '@type': key },
        rules: { '@type': 'userPrivacySettingRules', rules: [{ '@type': ruleType }] },
      })
    } catch {
      if (prev) privacyRules.value[key] = prev
      notifyError('Не удалось сохранить настройку приватности')
    } finally {
      privacySaving.value[key] = false
    }
  }

  function searchChatMessages(chatId: number, query: string) {
    const q = query.trim()
    const seq = ++chatSearchSeq
    if (!chatId || !q) {
      chatSearchResults.value = []
      chatSearchTotal.value = 0
      chatSearchLoading.value = false
      return
    }
    chatSearchLoading.value = true
    void TeleggoService.SendRaw(
      JSON.stringify({
        '@type': 'searchChatMessages',
        chat_id: chatId,
        topic_id: activeTopicId.value
          ? { '@type': 'messageTopicForum', forum_topic_id: activeTopicId.value }
          : undefined,
        query: q,
        from_message_id: 0,
        offset: 0,
        limit: 50,
        '@extra': `search:${chatId}:${seq}`,
      })
    )
    setTimeout(() => {
      if (seq === chatSearchSeq) chatSearchLoading.value = false
    }, 5000)
  }

  function clearChatSearch() {
    chatSearchSeq++
    chatSearchResults.value = []
    chatSearchTotal.value = 0
    chatSearchLoading.value = false
  }

  function loadActiveSessions() {
    void tdlib.getActiveSessions()
  }

  async function terminateSession(sessionId: string) {
    await tdlib.terminateSession({ session_id: sessionId })
    activeSessions.value = activeSessions.value.filter((s) => String(s.id) !== String(sessionId))
  }

  async function terminateAllOtherSessions() {
    await tdlib.terminateAllOtherSessions()
    activeSessions.value = activeSessions.value.filter((s) => s.is_current)
  }

  function loadStorageStats() {
    void tdlib.getStorageStatistics({ chat_limit: 20 })
  }

  async function clearStorage() {
    await tdlib.optimizeStorage({
      size: 0,
      ttl: 0,
      count: 0,
      immunity_delay: 0,
      file_types: [],
      chat_ids: [],
      exclude_chat_ids: [],
      return_deleted_file_statistics: false,
      chat_limit: 20,
    })
    loadStorageStats()
  }

  async function sendVoiceNote(chatId: number, path: string, duration: number) {
    const topicId = activeTopicId.value
    await tdlib.sendMessage({
      chat_id: chatId,
      ...(topicId
        ? { topic_id: { '@type': 'messageTopicForum', forum_topic_id: topicId } }
        : {}),
      input_message_content: voiceNoteMessageContent(path, duration),
    } as any)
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
  }

  async function sendMessage(text: string) {
    if (!activeChatId.value || !text.trim()) return
    const reply = replyingTo.value
    const topicId = activeTopicId.value
    replyingTo.value = null
    try {
      await tdlib.sendMessage({
        chat_id: activeChatId.value,
        ...(topicId
          ? { topic_id: { '@type': 'messageTopicForum', forum_topic_id: topicId } }
          : {}),
        ...(reply
          ? { reply_to: { '@type': 'inputMessageReplyToMessage', message_id: reply.id } }
          : {}),
        input_message_content: {
          '@type': 'inputMessageText',
          text: { '@type': 'formattedText', text },
        },
      })
    } catch (e) {
      notifyError(errorMessage(e))
    }
  }

  async function editMessage(messageId: number, text: string) {
    if (!activeChatId.value || !text.trim()) return
    try {
      await tdlib.editMessageText({
        chat_id: activeChatId.value,
        message_id: messageId,
        input_message_content: {
          '@type': 'inputMessageText',
          text: { '@type': 'formattedText', text },
        },
      })
    } catch (e) {
      notifyError(errorMessage(e))
    }
  }

  async function forwardMessage(fromChatId: number, messageId: number, toChatId: number) {
    try {
      await tdlib.forwardMessages({
        chat_id: toChatId,
        from_chat_id: fromChatId,
        message_ids: [messageId],
        options: {},
        send_copy: false,
        remove_caption: false,
      })
    } catch (e) {
      notifyError(errorMessage(e))
    }
  }

  async function sendPhoto(filePath: string, caption = '') {
    if (!activeChatId.value || !filePath?.trim()) return
    try {
      await TeleggoService.SendPhoto(activeChatId.value, filePath.trim(), caption, activeTopicId.value ?? 0)
    } catch (e) {
      notifyError(errorMessage(e))
    }
  }

  async function sendDocument(filePath: string, caption = '') {
    if (!activeChatId.value || !filePath?.trim()) return
    const topicId = activeTopicId.value
    try {
      await tdlib.sendMessage({
        chat_id: activeChatId.value,
        ...(topicId
          ? { topic_id: { '@type': 'messageTopicForum', forum_topic_id: topicId } }
          : {}),
        input_message_content: documentMessageContent(filePath.trim(), caption),
      })
    } catch (e) {
      notifyError(errorMessage(e))
    }
  }

  async function toggleReaction(chatId: number, messageId: number, emoji: string) {
    const msg = findMessage(chatId, messageId)
    const snapshot = msg?.reactions ? JSON.parse(JSON.stringify(msg.reactions)) as ReactionItem[] : undefined
    const existing = msg?.reactions?.find((r) => r.emoji === emoji)
    const chosen = existing?.isChosen
    if (msg) {
      if (!msg.reactions) msg.reactions = []
      if (chosen && existing) {
        existing.count = Math.max(0, existing.count - 1)
        existing.isChosen = false
        msg.reactions = msg.reactions.filter((r) => r.count > 0)
      } else if (existing) {
        existing.count += 1
        existing.isChosen = true
      } else {
        msg.reactions.push({ emoji, count: 1, isChosen: true })
      }
    }
    try {
      if (chosen) {
        await tdlib.removeMessageReaction({
          chat_id: chatId,
          message_id: messageId,
          reaction_type: { '@type': 'reactionTypeEmoji', emoji },
        })
      } else {
        await tdlib.addMessageReaction({
          chat_id: chatId,
          message_id: messageId,
          reaction_type: { '@type': 'reactionTypeEmoji', emoji },
          is_big: false,
        })
      }
    } catch (e) {
      if (msg) msg.reactions = snapshot
      notifyError(errorMessage(e))
    }
  }

  async function loadMoreHistory(chatId: number) {
    const list = messages.value[chatId]
    if (!list || list.length === 0) return
    const topicId = activeTopicId.value
    const visible = topicId ? list.filter((m) => m.topicId === topicId) : list
    if (visible.length === 0) return
    requestHistory(chatId, topicId, visible[0].id, HISTORY_MORE)
  }

  function settleJump(chatId: number, ok: boolean) {
    const waiter = jumpWaiters.get(chatId)
    if (!waiter) return
    clearTimeout(waiter.timer)
    jumpWaiters.delete(chatId)
    waiter.resolve(ok)
  }

  function mergeJumpMessages(chatId: number, mapped: MessageItem[]) {
    if (mapped.length === 0) return
    const existing = messages.value[chatId] ?? []
    const seen = new Set(existing.map((m) => m.id))
    const fresh = mapped.filter((m) => !seen.has(m.id))
    if (fresh.length === 0) return
    // Message ids grow with time inside a chat, so a sorted merge keeps the
    // whole list in chronological order even when the window lands far back.
    const merged = [...existing, ...fresh].sort((a, b) => a.id - b.id)
    messages.value[chatId] = merged
    const foundPinned = merged.find((m) => m.isPinned)
    if (foundPinned) pinnedMessages.value[chatId] = foundPinned
  }

  // Loads a window of messages around `messageId` in a single TDLib request
  // instead of paging through the whole history from the top. Resolves true as
  // soon as the response (or an error) arrives, so the UI never polls.
  function loadHistoryAround(chatId: number, messageId: number): Promise<boolean> {
    if (!chatId || !messageId) return Promise.resolve(false)
    const existing = messages.value[chatId]
    if (existing?.some((m) => m.id === messageId)) return Promise.resolve(true)
    // A new click supersedes an unfinished jump in the same chat.
    const previous = jumpWaiters.get(chatId)
    if (previous) {
      clearTimeout(previous.timer)
      jumpWaiters.delete(chatId)
      previous.resolve(false)
    }
    const seq = ++jumpSeq
    jumpRequestSeq.set(chatId, seq)
    return new Promise<boolean>((resolve) => {
      const timer = setTimeout(() => {
        if (jumpWaiters.get(chatId)?.seq === seq) {
          console.debug('[TDLib jump timeout]', chatId, messageId)
          settleJump(chatId, false)
        }
      }, JUMP_TIMEOUT)
      jumpWaiters.set(chatId, { seq, resolve, timer })
      void tdlib.getChatHistory({
        chat_id: chatId,
        from_message_id: messageId,
        // Negative offset also returns the newer messages around the target,
        // giving the user context on both sides of the pinned message.
        offset: -JUMP_CONTEXT,
        limit: JUMP_CONTEXT * 2,
        only_local: false,
        '@extra': `jump:${chatId}:${seq}`,
      } as any)
    })
  }

  function requestPinnedPage(chatId: number, seq: number, fromMessageId = 0, offset = 0) {
    void tdlib.searchChatMessages({
      chat_id: chatId,
      topic_id: null,
      query: '',
      sender_id: null,
      from_message_id: fromMessageId,
      offset,
      limit: 100,
      filter: { '@type': 'searchMessagesFilterPinned' },
      '@extra': `pinned-list:${chatId}:${seq}`,
    } as any)
  }

  function loadPinnedMessages(chatId: number) {
    if (!chatId || pinnedMessagesLoading.value[chatId]) return
    const seq = ++pinnedSeq
    pinnedRequestSeq.set(chatId, seq)
    pinnedPageState.delete(chatId)
    pinnedMessagesLoading.value[chatId] = true
    pinnedMessagesError.value[chatId] = ''
    // Keep the previous list visible while refreshing so the archive window
    // doesn't flash empty on every reopen.
    if (!allPinnedMessages.value[chatId]?.length) allPinnedMessages.value[chatId] = []
    requestPinnedPage(chatId, seq, 0, 0)
  }

  // Re-reads the newest pinned message after pin/unpin so the bar either shows
  // the next pinned message or disappears when the last one was unpinned.
  function refreshChatPinned(chatId: number) {
    if (!chatId) return
    void tdlib.getChatPinnedMessage({ chat_id: chatId, '@extra': `pinned:${chatId}` } as any)
  }

  async function togglePin(chatId: number, messageId: number, shouldPin: boolean) {
    try {
      if (shouldPin) {
        await tdlib.pinChatMessage({
          chat_id: chatId,
          message_id: messageId,
          disable_notification: true,
          only_for_self: false,
        })
      } else {
        await tdlib.unpinChatMessage({ chat_id: chatId, message_id: messageId })
      }
    } catch (e) {
      notifyError(errorMessage(e))
    }
  }

  async function toggleMute(chatId: number) {
    const chat = chats.value[chatId]
    if (!chat) return
    const nextMuted = !chat.isMuted
    chat.isMuted = nextMuted
    const stored = chatNotifSettings.get(chatId)
    const defaults = {
      '@type': 'chatNotificationSettings',
      use_default_mute_for: false,
      mute_for: nextMuted ? 2147483647 : 0,
      use_default_sound: true,
      sound_id: '0',
      use_default_show_preview: true,
      show_preview: true,
      use_default_mute_stories: true,
      mute_stories: false,
      use_default_story_sound: true,
      story_sound_id: '0',
      use_default_show_story_poster: true,
      show_story_poster: true,
      use_default_disable_pinned_message_notifications: true,
      disable_pinned_message_notifications: false,
      use_default_disable_mention_notifications: true,
      disable_mention_notifications: false,
    }
    // TDLib expects the complete settings object, so merge the last known
    // server-side values and only override the mute fields.
    const settings = {
      ...defaults,
      ...(stored || {}),
      '@type': 'chatNotificationSettings',
      use_default_mute_for: false,
      mute_for: nextMuted ? 2147483647 : 0,
    }
    try {
      await tdlib.setChatNotificationSettings({
        chat_id: chatId,
        notification_settings: settings,
      })
    } catch (e) {
      chat.isMuted = !nextMuted
      notifyError(errorMessage(e))
    }
  }

  async function toggleChatPin(chatId: number) {
    const chat = chats.value[chatId]
    if (!chat) return
    const nextPinned = !chat.isPinned
    const archive = chat.inArchiveList
    const positions = archive ? archivePositions : mainPositions
    const previousPos = positions.get(chatId)
    chat.isPinned = nextPinned
    positions.set(chatId, { order: previousPos?.order || chat.order || '0', isPinned: nextPinned })
    try {
      await tdlib.toggleChatIsPinned({
        chat_list: { '@type': archive ? 'chatListArchive' : 'chatListMain' },
        chat_id: chatId,
        is_pinned: nextPinned,
      })
    } catch (e) {
      chat.isPinned = !nextPinned
      if (previousPos) positions.set(chatId, previousPos)
      else positions.delete(chatId)
      notifyError(errorMessage(e))
    }
  }

  async function toggleChatUnread(chatId: number) {
    const chat = chats.value[chatId]
    if (!chat) return
    const next = !chat.isMarkedAsUnread
    chat.isMarkedAsUnread = next
    try {
      await tdlib.toggleChatIsMarkedAsUnread({
        chat_id: chatId,
        is_marked_as_unread: next,
      })
    } catch (e) {
      chat.isMarkedAsUnread = !next
      notifyError(errorMessage(e))
    }
  }

  function removeChatLocally(chatId: number) {
    mainMembers.delete(chatId)
    archiveMembers.delete(chatId)
    mainPositions.delete(chatId)
    archivePositions.delete(chatId)
    chatAvatarFiles.delete(chatId)
    chatNotifSettings.delete(chatId)
    delete chats.value[chatId]
    delete messages.value[chatId]
    delete pinnedMessages.value[chatId]
    delete allPinnedMessages.value[chatId]
    delete pinnedMessagesLoading.value[chatId]
    delete pinnedMessagesError.value[chatId]
    pinnedRequestSeq.delete(chatId)
    pinnedPageState.delete(chatId)
    if (activeChatId.value === chatId) activeChatId.value = null
    if (activeForumChatId.value === chatId) activeForumChatId.value = null
  }

  async function deleteChat(chatId: number) {
    const chat = chats.value[chatId]
    if (!chat) return
    // Remove locally right away so the row disappears without waiting for
    // TDLib's list updates; the request below makes it permanent.
    removeChatLocally(chatId)
    try {
      if (chat.canBeDeletedForAllUsers) {
        await tdlib.deleteChat({ chat_id: chatId })
      } else {
        await tdlib.deleteChatHistory({
          chat_id: chatId,
          remove_from_chat_list: true,
          revoke: false,
        })
      }
    } catch (e) {
      notifyError(errorMessage(e))
    }
  }

  function applyArchiveState(chatId: number, archived: boolean) {
    const chat = chats.value[chatId]
    if (!chat) return
    if (archived) {
      mainMembers.delete(chatId)
      mainPositions.delete(chatId)
      archiveMembers.add(chatId)
      if (!archivePositions.has(chatId)) {
        archivePositions.set(chatId, { order: chat.order || '0', isPinned: false })
      }
    } else {
      archiveMembers.delete(chatId)
      archivePositions.delete(chatId)
      mainMembers.add(chatId)
      if (!mainPositions.has(chatId)) {
        mainPositions.set(chatId, { order: chat.order || '0', isPinned: false })
      }
    }
    refreshChatListState(chatId)
  }

  async function toggleArchive(chatId: number) {
    const chat = chats.value[chatId]
    if (!chat) return
    const previous = {
      inArchive: archiveMembers.has(chatId),
      inMain: mainMembers.has(chatId),
      archivePos: archivePositions.get(chatId),
      mainPos: mainPositions.get(chatId),
      order: chat.order,
    }
    const targetArchive = !chat.inArchiveList
    applyArchiveState(chatId, targetArchive)
    try {
      await tdlib.addChatToList({
        chat_id: chatId,
        chat_list: { '@type': targetArchive ? 'chatListArchive' : 'chatListMain' },
      })
    } catch (e) {
      mainMembers.delete(chatId)
      archiveMembers.delete(chatId)
      if (previous.inMain) mainMembers.add(chatId)
      if (previous.inArchive) archiveMembers.add(chatId)
      if (previous.mainPos) mainPositions.set(chatId, previous.mainPos)
      else mainPositions.delete(chatId)
      if (previous.archivePos) archivePositions.set(chatId, previous.archivePos)
      else archivePositions.delete(chatId)
      refreshChatListState(chatId)
      chat.order = previous.order
      notifyError(errorMessage(e))
    }
  }

  async function deleteMessage(chatId: number, messageId: number) {
    try {
      await tdlib.deleteMessages({ chat_id: chatId, message_ids: [messageId], revoke: true })
      // Remove immediately instead of waiting for updateDeleteMessages; this
      // avoids deleted messages lingering in the list if the update is late.
      const list = messages.value[chatId]
      if (list) {
        messages.value[chatId] = list.filter((m) => m.id !== messageId)
      }
      if (pinnedMessages.value[chatId]?.id === messageId) {
        pinnedMessages.value[chatId] = null
      }
      const pinnedList = allPinnedMessages.value[chatId]
      if (pinnedList?.some((item) => item.id === messageId)) {
        allPinnedMessages.value[chatId] = pinnedList.filter((item) => item.id !== messageId)
      }
    } catch (e) {
      notifyError(errorMessage(e))
    }
  }

  function isMessageRead(messageId: number): boolean {
    if (activeTopicId.value && activeChatId.value) {
      const topic = topics.value[activeChatId.value]?.find((t) => t.id === activeTopicId.value)
      return messageId <= (topic?.lastReadOutboxMessageId || 0)
    }
    return messageId <= (activeChat.value?.lastReadOutboxMessageId || 0)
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
      pinnedRequestSeq.clear()
      pinnedPageState.clear()
      replyPreviews.value = {}
      topics.value = {}
      profiles.value = {}
      userAvatars.value = {}
      profileUserId.value = null
      profileGifts.value = []
      availableGifts.value = []
      giftImages.value = {}
      customEmojiAssets.value = {}
      requestedCustomEmojis.clear()
      pendingCustomEmojiIds.length = 0
      customEmojiFiles.clear()
      if (customEmojiFlushTimer !== undefined) {
        clearTimeout(customEmojiFlushTimer)
        customEmojiFlushTimer = undefined
      }
      for (const waiter of jumpWaiters.values()) {
        clearTimeout(waiter.timer)
        waiter.resolve(false)
      }
      jumpWaiters.clear()
      jumpRequestSeq.clear()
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
      pendingGiftOwners.length = 0
      pendingUpdates.length = 0
      if (flushTimer !== undefined) {
        clearTimeout(flushTimer)
        flushTimer = undefined
      }
      giftSenderUsers.clear()
      giftSenderChats.clear()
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
    openPhotoPreview,
    loadMessagePhoto,
    sendVoiceNote,
    loadMessageAnimation,
    loadMessageAttachment,
    downloadDocument,
    loadActiveSessions,
    searchChatMessages,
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
