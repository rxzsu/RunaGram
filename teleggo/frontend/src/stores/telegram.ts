import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { Events } from '@wailsio/runtime'
import { TeleggoService } from '../../bindings/teleggo'
import { tdlib } from '../tdlib/api'
import {
  documentMessageContent,
  extractText,
  formatChatAction,
  formatUserStatus,
  historyKey,
  lastMessageInfo,
  minithumbnailUrl,
  parseReactions,
  pickPhotoSize,
  toTopicId,
  type ReactionItem,
} from '../utils/telegram'
import { formatTextHtml, renderRichBlocks, richMessagePlainText } from '../utils/richtext'
import { createMediaController } from './telegram/media'

export type { ReactionItem } from '../utils/telegram'

export interface ChatItem {
  id: number
  title: string
  lastMessage?: string
  unreadCount: number
  order: string
  isPinned: boolean
  isPrivate: boolean
  isBot: boolean
  privateUserId?: number
  isArchived: boolean
  isForum: boolean
  isChannel: boolean
  lastMessagePhotoUrl?: string
  canSendMessages: boolean
  isMuted: boolean
  lastReadOutboxMessageId: number
  photoFileId?: number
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
  lastMessagePhotoUrl?: string
  order: string
  lastReadOutboxMessageId: number
}

export interface UserProfile {
  id: number
  name: string
  firstName?: string
  lastName?: string
  username?: string
  phone?: string
  bio?: string
  birthdate?: string
  photoFileId?: number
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

export interface GiftBackground {
  center: string
  edge: string
  text: string
}

export interface ProfileGift {
  id: string
  emoji: string
  thumbFileId?: number
  isPremium?: boolean
  date?: number
  number?: number
  background?: GiftBackground
}

export interface CatalogGift {
  id: number
  title: string
  emoji: string
  starCount: number
  thumbFileId?: number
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
  background?: GiftBackground
}

export interface MessageItem {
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
  photoUrl?: string
  isVideo?: boolean
  isVideoNote?: boolean
  videoFile?: any
  videoUrl?: string
  videoLoading?: boolean
  videoProgress?: number
  videoError?: boolean
  videoNoteDuration?: number
  commentCount?: number
  viewCount?: number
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

// Maximum number of decoded media data URLs kept in memory. Messages keep
// their own photoUrl reference, so this bounds the number of full images that
// can be loaded by scrolling through many chats.
const PHOTO_MAX_SIDE = 800
const HISTORY_PAGE = 80
const HISTORY_MORE = 50

export const useTelegramStore = defineStore('telegram', () => {
  const authState = ref<AuthState>('uninitialized')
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
  const me = ref<{ id: number; name: string; username?: string; phone?: string } | null>(null)
  const profiles = ref<Record<number, UserProfile>>({})
  const profileUserId = ref<number | null>(null)
  const profileLoading = ref(false)
  const profileGifts = ref<ProfileGift[]>([])
  const profileGiftsLoading = ref(false)
  const availableGifts = ref<CatalogGift[]>([])
  const availableGiftsLoading = ref(false)
  const giftImages = ref<Record<number, string>>({})
  const starBalance = ref(0)
  const pendingGiftSend = ref(false)
  const replyingTo = ref<MessageItem | null>(null)
  const searchQuery = ref('')
  const activeTab = ref<'all' | 'private' | 'archive'>('all')

  const media = createMediaController(chats, messages, profiles, giftImages)
  const { cacheMedia, getCachedMedia, ensureMessagePhoto, ensureAvatar, ensureUserAvatar, loadVideoNote, ensureGiftImage } = media

  // History loading state, per chat or per forum topic ("<chatId>:<topicId>").
  const loadingHistory = new Set<string>()
  const historyExhausted = new Set<string>()
  const historyLoaded = new Set<string>()
  const historyRequestLimit = new Map<string, number>()
  const pendingHistory: string[] = []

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
  let pendingGiftOwner: number | null = null
  let giftsLoadingTimer: ReturnType<typeof setTimeout> | undefined
  const pendingFullInfo: number[] = []
  const forwardUserIds = new Set<number>()
  const forwardChatIds = new Set<number>()
  const typingTimers = new Map<number, ReturnType<typeof setTimeout>>()
  // Track each list position separately: a chat can be in "Main" and "Archive"
  // at different times, and a zero order in one list must not clear the other.
  const mainPositions = new Map<number, { order: string; isPinned: boolean }>()
  const archivePositions = new Map<number, { order: string; isPinned: boolean }>()

  const sortedChats = computed(() => {
    const q = searchQuery.value.trim().toLowerCase()
    return Object.values(chats.value)
      .filter((c) => {
        if (c.isDirectoryOnly) return false
        if (activeTab.value === 'archive') return c.isArchived
        if (c.isArchived) return false
        if (activeTab.value === 'private' && (!c.isPrivate || c.isBot || botUserIds.value.has(c.privateUserId || 0))) return false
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
      .filter((c) => !c.isDirectoryOnly)
      .sort((a, b) => (a.order === b.order ? 0 : b.order > a.order ? 1 : -1))
  )

  const archivedChats = computed(() =>
    Object.values(chats.value)
      .filter((c) => c.isArchived && !c.isDirectoryOnly)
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
      .filter((c) => !c.isArchived && !c.isDirectoryOnly)
      .reduce((sum, c) => sum + c.unreadCount, 0)
  )

  const activeChat = computed(() =>
    activeChatId.value ? chats.value[activeChatId.value] ?? null : null
  )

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

  function bindEvents() {
    if (eventsBound) return
    eventsBound = true
    Events.On('tdlib:update', (ev: { data: string }) => {
      try {
        const update = JSON.parse(ev.data)
        handleUpdate(update)
      } catch (e) {
        console.error('[tdlib:update]', e, ev.data)
      }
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
    tdlib.loadChats({ chat_list: { '@type': 'chatListMain' }, limit: 50 })
    tdlib.loadChats({ chat_list: { '@type': 'chatListArchive' }, limit: 20 })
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
          TeleggoService.SendTdlibParameters()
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
            }, 900)
          } else {
            authState.value = 'ready'
            loadInitialChats()
          }
        } else if (st === 'authorizationStateClosing' || st === 'authorizationStateClosed') {
          clearAuthTransition()
          authState.value = 'wait_phone'
        }
        break
      }

      case 'error': {
        console.error('[TDLib error]', u)
        if (channelCheckChat !== null) {
          // Auxiliary rights check (e.g. "Member list is inaccessible") must
          // never surface as a toast or block the composer.
          channelCheckChat = null
          break
        }
        const raw = String(u.message || '').trim()
        const key = raw.split(/[:\s]/)[0].toUpperCase()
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
        }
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
        const msg = messages.value[u.chat_id]?.find((m) => m.id === u.message_id)
        if (msg) msg.isPinned = !!u.is_pinned
        if (u.is_pinned && msg) {
          pinnedMessages.value[u.chat_id] = msg
        } else if (pinnedMessages.value[u.chat_id]?.id === u.message_id) {
          pinnedMessages.value[u.chat_id] = null
        }
        break
      }

      case 'updateMessageText': {
        const msg = messages.value[u.chat_id]?.find((m) => m.id === u.message_id)
        if (msg) {
          msg.text = u.new_text?.text || ''
          msg.html = formatTextHtml(msg.text, u.new_text?.entities)
        }
        break
      }

      case 'updateMessageInteractionInfo': {
        const msg = messages.value[u.chat_id]?.find((m) => m.id === u.message_id)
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
        const chat = chats.value[u.chat_id]
        if (!chat || !u.position) return
        const listType = u.position.list?.['@type']
        const order = u.position.order || '0'
        if (listType === 'chatListMain') {
          mainPositions.set(u.chat_id, { order, isPinned: !!u.position.is_pinned })
        } else if (listType === 'chatListArchive') {
          archivePositions.set(u.chat_id, { order, isPinned: !!u.position.is_pinned })
        } else {
          return
        }
        const main = mainPositions.get(u.chat_id)
        const arch = archivePositions.get(u.chat_id)
        const mainActive = !!main && main.order !== '0'
        const archActive = !!arch && arch.order !== '0'
        if (archActive) {
          chat.isArchived = true
          chat.order = arch!.order
          chat.isPinned = arch!.isPinned
        } else if (mainActive) {
          chat.isArchived = false
          chat.order = main!.order
          chat.isPinned = main!.isPinned
        } else if (main && arch) {
          // Both lists report zero: the chat is hidden from the lists but its
          // archive membership must not flip, otherwise it leaks into "Все чаты".
          chat.order = '0'
          chat.isPinned = false
        }
        break
      }

      case 'updateChatPhoto': {
        const chat = chats.value[u.chat_id]
        if (chat && u.photo?.small) {
          chat.photoFileId = u.photo.small.id
          ensureAvatar(u.chat_id, u.photo.small)
        }
        break
      }

      case 'updateFile': {
        media.handleFileUpdate(u.file)
        break
      }

      case 'file': {
        media.handleFileUpdate(u)
        break
      }

      case 'updateDeleteMessages': {
        if (u.from_cache) break
        const list = messages.value[u.chat_id]
        if (list && Array.isArray(u.message_ids)) {
          const del = new Set<number>(u.message_ids)
          messages.value[u.chat_id] = list.filter((m) => !del.has(m.id))
          if (del.has(pinnedMessages.value[u.chat_id]?.id ?? -1)) {
            pinnedMessages.value[u.chat_id] = null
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
          meRequested = false
        }
        break
      }

      case 'updateChatLastMessage': {
        const chat = chats.value[u.chat_id]
        if (chat) {
          const preview = lastMessageInfo(u.last_message?.content)
          chat.lastMessage = preview.text
          chat.lastMessagePhotoUrl = preview.photoUrl
          const mainPos = u.positions?.find((p: any) => p.list?.['@type'] === 'chatListMain')
          const archPos = u.positions?.find((p: any) => p.list?.['@type'] === 'chatListArchive')
          const pos = mainPos || archPos || u.positions?.[0]
          if (pos?.order) {
            chat.order = pos.order
          }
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
        const list = Array.isArray(u.gifts) ? u.gifts : []
        availableGifts.value = list
          .filter((a: any) => !a?.gift?.auction_info?.id)
          .map(mapCatalogGift)
          .filter((g: CatalogGift) => g.id > 0)
        availableGiftsLoading.value = false
        for (const gift of list) {
          const file = giftThumb(gift?.gift)
          if (file) ensureGiftImage(file)
        }
        break
      }

      case 'receivedGifts': {
        if (pendingGiftOwner === null) break
        const list = Array.isArray(u.gifts) ? u.gifts : []
        profileGifts.value = list.map(mapProfileGift).filter((g: ProfileGift) => !!g.id)
        profileGiftsLoading.value = false
        for (const gift of list) {
          const sent = gift?.gift || {}
          const regular = sent['@type'] === 'sentGiftRegular' ? sent.gift : undefined
          const file = giftThumb(regular)
          if (file) ensureGiftImage(file)
        }
        pendingGiftOwner = null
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
        if (item.isPinned) pinnedMessages.value[m.chat_id] = item
        if (!m.is_outgoing && isMessageInActiveView(item)) {
          tdlib.viewMessages({ chat_id: m.chat_id, message_ids: [m.id], force_read: true })
        }
        break
      }

      case 'richMessage': {
        const target = fullRichTarget
        if (!target) break
        const msg = messages.value[target.chatId]?.find((m) => m.id === target.messageId)
        if (msg) {
          msg.text = richMessagePlainText(u)
          msg.html = renderRichBlocks(u.blocks)
        }
        fullRichTarget = null
        break
      }

      case 'messages': {
        const arr = u.messages as any[] | undefined
        if (!arr || arr.length === 0) {
          const pending = pendingHistory.shift()
          if (pending) {
            historyLoaded.add(pending)
            loadingHistory.delete(pending)
            historyRequestLimit.delete(pending)
          }
          return
        }
        const chatId = arr[0].chat_id
        const rawTopicId = arr[0].topic_id ? toTopicId(arr[0].topic_id) ?? null : null
        const key = historyKey(chatId, rawTopicId)
        const requested = historyRequestLimit.get(key)
        historyRequestLimit.delete(key)
        historyLoaded.add(key)
        loadingHistory.delete(key)
        const pendingIndex = pendingHistory.indexOf(key)
        if (pendingIndex >= 0) pendingHistory.splice(pendingIndex, 1)
        if (requested !== undefined && arr.length < requested) {
          historyExhausted.add(key)
        }

        const mapped = arr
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
        pinnedMessages.value[chatId] = messages.value[chatId].find((m) => m.isPinned) ?? null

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

  function mapMessage(m: any): MessageItem {
    let photoFileId: number | undefined
    let photoUrl: string | undefined
    let html: string | undefined
    let isVideo = false
    let isVideoNote = false
    let videoFile: any
    let videoNoteDuration: number | undefined
    let giftInfo: GiftMessageInfo | undefined
    let text = extractText(m.content)
    if (m.content?.['@type'] === 'messagePhoto') {
      text = m.content.caption?.text || ''
      html = formatTextHtml(text, m.content.caption?.entities)
      const photo = m.content.photo
      const file = pickPhotoSize(photo, PHOTO_MAX_SIDE)
      if (file?.id) {
        photoFileId = file.id
        photoUrl = getCachedMedia(file.id) || minithumbnailUrl(photo)
        ensureMessagePhoto(m.chat_id, m.id, file)
      }
    } else if (m.content?.['@type'] === 'messageVideo') {
      isVideo = true
      text = m.content.caption?.text || ''
      html = formatTextHtml(text, m.content.caption?.entities)
      const video = m.content.video
      const file = video?.thumbnail?.file
      if (file?.id) {
        photoUrl = getCachedMedia(file.id) || minithumbnailUrl(video)
        ensureMessagePhoto(m.chat_id, m.id, file)
      } else {
        photoUrl = minithumbnailUrl(video)
      }
    } else if (m.content?.['@type'] === 'messageVideoNote') {
      isVideo = true
      isVideoNote = true
      text = ''
      const note = m.content.video_note
      videoNoteDuration = note?.duration || undefined
      videoFile = note?.video?.file
      const file = note?.thumbnail?.file
      if (file?.id) {
        photoUrl = getCachedMedia(file.id) || minithumbnailUrl(note)
        ensureMessagePhoto(m.chat_id, m.id, file)
      } else {
        photoUrl = minithumbnailUrl(note)
      }
    } else if (m.content?.['@type'] === 'messageGift') {
      const gift = m.content.gift || {}
      const sticker = gift.sticker
      const file = sticker?.thumbnail?.file
      if (file) ensureGiftImage(file)
      text = m.content.text?.text || ''
      html = formatTextHtml(text, m.content.text?.entities)
      giftInfo = {
        emoji: sticker?.emoji || '🎁',
        thumbFileId: file?.id,
        background: giftBackground(gift),
      }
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
      photoUrl,
      isVideo,
      isVideoNote,
      videoFile,
      videoNoteDuration,
      giftInfo,
      commentCount: m.interaction_info?.reply_info?.reply_count || undefined,
      viewCount: m.interaction_info?.view_count || undefined,
      replyToMessageId: m.reply_to?.message_id,
      isPinned: !!m.is_pinned,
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

  function applyChat(c: any, directoryOnly = false) {
    const mainPos = c.positions?.find((p: any) => p.list?.['@type'] === 'chatListMain')
    const archPos = c.positions?.find((p: any) => p.list?.['@type'] === 'chatListArchive')
    const previous = chats.value[c.id]
    if (c.positions?.length) {
      if (mainPos) mainPositions.set(c.id, { order: mainPos.order || '0', isPinned: !!mainPos.is_pinned })
      else mainPositions.delete(c.id)
      if (archPos) archivePositions.set(c.id, { order: archPos.order || '0', isPinned: !!archPos.is_pinned })
      else archivePositions.delete(c.id)
    }
    const mainActive = !!mainPos && mainPos.order !== '0'
    const archActive = !!archPos && archPos.order !== '0'
    // Keep the previous archive flag when TDLib sends a partial update without
    // positions; opening an archived chat must not move it into "All chats".
    let isArchived = previous?.isArchived ?? false
    if (c.positions?.length) {
      if (archActive) isArchived = true
      else if (mainActive) isArchived = false
    }
    const pos = isArchived ? archPos || mainPos : mainPos || archPos
    const small = c.photo?.small
    const isPrivate = c.type?.['@type'] === 'chatTypePrivate'
    const isChannel = c.type?.['@type'] === 'chatTypeSupergroup' && !!c.type.is_channel
    const privateUserId = isPrivate ? c.type?.user_id : undefined
    chats.value[c.id] = {
      ...(chats.value[c.id] ?? {}),
      id: c.id,
      title: c.title || 'Без названия',
      unreadCount: c.unread_count || 0,
      order: pos?.order || chats.value[c.id]?.order || '0',
      isPinned: !!pos?.is_pinned,
      isPrivate,
      isBot: privateUserId ? botUserIds.value.has(privateUserId) : false,
      privateUserId,
      isArchived,
      isForum: !!c.view_as_topics,
      isChannel,
      canSendMessages: c.permissions?.can_send_basic_messages !== false,
      isMuted: (c.notification_settings?.mute_for || 0) > 0,
      lastReadOutboxMessageId: c.last_read_outbox_message_id || 0,
      photoFileId: small?.id,
      isDirectoryOnly: directoryOnly || !!chats.value[c.id]?.isDirectoryOnly,
      ...lastMessageInfo(c.last_message?.content),
    }
    if (small) ensureAvatar(c.id, small)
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
    users.value[usr.id] = name
    if (usr.type?.['@type'] === 'userTypeBot') {
      botUserIds.value.add(usr.id)
      // Chats may have arrived before the user type was known.
      for (const chat of Object.values(chats.value)) {
        if (chat.privateUserId === usr.id) chat.isBot = true
      }
    }
    userStatuses.value[usr.id] = formatUserStatus(usr.status)

    const small = usr.profile_photo?.small ?? usr.photo?.small
    const existing = profiles.value[usr.id]
    const avatarWanted =
      !!existing || profileUserId.value === usr.id || forwardUserIds.has(usr.id)
    profiles.value[usr.id] = {
      ...existing,
      id: usr.id,
      name,
      firstName: usr.first_name || '',
      lastName: usr.last_name || '',
      username: usr.usernames?.active_usernames?.[0] || usr.username || undefined,
      phone: usr.phone_number ? `+${usr.phone_number}` : existing?.phone,
      isBot: usr.type?.['@type'] === 'userTypeBot',
      isPremium: !!usr.is_premium,
      isSupport: !!usr.is_support,
      isContact: !!usr.is_contact,
      isMutualContact: !!usr.is_mutual_contact,
      photoFileId: small?.id ?? existing?.photoFileId,
    }
    if (small && avatarWanted) ensureUserAvatar(usr.id, small)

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
      avatarUrl: existing?.avatarUrl || chat?.avatarUrl,
      isBot: existing?.isBot || chat?.isBot,
    }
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
  }

  function cssColor(value: number | undefined): string {
    const n = Number(value || 0) & 0xffffff
    return `#${n.toString(16).padStart(6, '0')}`
  }

  function giftBackground(gift: any): GiftBackground | undefined {
    const bg = gift?.background
    if (!bg) return undefined
    return {
      center: cssColor(bg.center_color),
      edge: cssColor(bg.edge_color),
      text: cssColor(bg.text_color),
    }
  }

  function giftThumb(gift: any): any {
    return gift?.sticker?.thumbnail?.file
  }

  function mapProfileGift(g: any): ProfileGift {
    const sent = g?.gift || {}
    const regular = sent['@type'] === 'sentGiftRegular' ? sent.gift : undefined
    return {
      id: String(g?.received_gift_id || ''),
      emoji: regular?.sticker?.emoji || '🎁',
      thumbFileId: giftThumb(regular)?.id,
      isPremium: !!regular?.is_premium,
      date: g?.date || undefined,
      number: g?.unique_gift_number || 0,
      background: giftBackground(regular),
    }
  }

  function mapCatalogGift(a: any): CatalogGift {
    const gift = a?.gift || {}
    return {
      id: Number(gift.id || 0),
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
    pendingGiftOwner = userId
    profileGifts.value = []
    profileGiftsLoading.value = true
    if (giftsLoadingTimer) clearTimeout(giftsLoadingTimer)
    giftsLoadingTimer = setTimeout(() => {
      if (pendingGiftOwner === userId) profileGiftsLoading.value = false
      giftsLoadingTimer = undefined
    }, 8000)
    void tdlib.getReceivedGifts({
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
      limit: 12,
    })
  }

  function loadAvailableGifts(force = false) {
    if (availableGiftsLoading.value) return
    if (availableGifts.value.length > 0 && !force) return
    availableGiftsLoading.value = true
    void tdlib.getAvailableGifts()
    setTimeout(() => {
      availableGiftsLoading.value = false
    }, 8000)
  }

  async function sendProfileGift(giftId: number, text = '') {
    const userId = profileUserId.value
    if (!userId || pendingGiftSend.value || !giftId) return false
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
    pendingGiftOwner = null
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

  function requestHistory(chatId: number, topicId: number | null, fromMessageId: number, limit: number) {
    const key = historyKey(chatId, topicId)
    if (fromMessageId === 0 && historyLoaded.has(key)) return
    if (loadingHistory.has(key)) return
    if (fromMessageId > 0 && historyExhausted.has(key)) return
    if (fromMessageId === 0) historyExhausted.delete(key)
    loadingHistory.add(key)
    historyRequestLimit.set(key, limit)
    pendingHistory.push(key)
    if (topicId) {
      tdlib.getMessageThreadHistory({
        chat_id: chatId,
        message_id: topicId,
        from_message_id: fromMessageId,
        offset: 0,
        limit,
      })
    } else {
      tdlib.getChatHistory({
        chat_id: chatId,
        from_message_id: fromMessageId,
        offset: 0,
        limit,
        only_local: false,
      })
    }
    // A response normally arrives quickly; if TDLib rejects the request, make
    // sure the view can be retried instead of staying locked forever.
    setTimeout(() => {
      if (loadingHistory.delete(key)) {
        historyRequestLimit.delete(key)
        const index = pendingHistory.indexOf(key)
        if (index >= 0) pendingHistory.splice(index, 1)
      }
    }, 15000)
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
    void tdlib.openChat({ chat_id: chatId })
    if (chat?.isChannel) refreshChannelRights(chatId)
    requestHistory(chatId, null, 0, HISTORY_PAGE)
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
    const msg = messages.value[chatId]?.find((m) => m.id === messageId)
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
    try {
      await tdlib.setChatNotificationSettings({
        chat_id: chatId,
        notification_settings: {
          '@type': 'chatNotificationSettings',
          use_default_mute_for: false,
          mute_for: nextMuted ? 2147483647 : 0,
        },
      })
    } catch (e) {
      chat.isMuted = !nextMuted
      notifyError(errorMessage(e))
    }
  }

  async function deleteMessage(chatId: number, messageId: number) {
    try {
      await tdlib.deleteMessages({ chat_id: chatId, message_ids: [messageId], revoke: true })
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
      topics.value = {}
      profiles.value = {}
      profileUserId.value = null
      profileGifts.value = []
      availableGifts.value = []
      giftImages.value = {}
      starBalance.value = 0
      pendingGiftOwner = null
      historyLoaded.clear()
      loadingHistory.clear()
      historyExhausted.clear()
      historyRequestLimit.clear()
      pendingHistory.length = 0
      mainPositions.clear()
      archivePositions.clear()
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
    activeChat,
    activeMessages,
    userStatuses,
    typingChats,
    me,
    profile,
    profileUserId,
    profileLoading,
    profileHasChat,
    profileGifts,
    profileGiftsLoading,
    availableGifts,
    availableGiftsLoading,
    giftImages,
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
    toggleMute,
    loadMoreHistory,
    deleteMessage,
    isMessageRead,
    openUserProfile,
    closeUserProfile,
    openProfileChat,
    openVideoNote,
    loadProfileGifts,
    loadAvailableGifts,
    sendProfileGift,
    notifyError,
    logout,
  }
})
