import type { ReactionItem } from '../../utils/telegram'

export type { ReactionItem } from '../../utils/telegram'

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

// How a gift's animation file should be rendered: TGS (Lottie), WebM video or
// a static WebP/PNG image. Gifts can use any of the three depending on model.
export type GiftAnimKind = 'tgs' | 'video' | 'image'

export interface ProfileGift {
  id: string
  emoji: string
  thumbFileId?: number
  animFileId?: number
  animKind?: GiftAnimKind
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
  animKind?: GiftAnimKind
  background?: GiftBackground
  isUpgraded?: boolean
  title?: string
  number?: number
  modelName?: string
  backdropName?: string
}

export interface PollOptionItem {
  id: number
  text: string
  voterCount: number
  votePercentage: number
  isChosen: boolean
}

export interface PollItem {
  id: string
  question: string
  options: PollOptionItem[]
  totalVoterCount: number
  isQuiz: boolean
  isClosed: boolean
  canSeeResults: boolean
  explanation?: string
}

export interface LocationItem {
  latitude: number
  longitude: number
  title?: string
  address?: string
  live?: boolean
}

export interface ContactItem {
  name: string
  phoneNumber: string
  userId?: number
}

export interface InvoiceItem {
  title: string
  description: string
  amount: number
  currency: string
}

export interface GameItem {
  title: string
  description: string
  shortName: string
}

export interface CallItem {
  isVideo: boolean
  isMissed: boolean
  duration: number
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
  poll?: PollItem
  location?: LocationItem
  contact?: ContactItem
  invoice?: InvoiceItem
  game?: GameItem
  call?: CallItem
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
