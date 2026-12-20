import { richMessagePlainText } from './richtext'

export interface ReactionItem {
  emoji: string
  count: number
  isChosen: boolean
}

// TDLib 1.8.72 expects inputDocument, not a bare inputFileLocal.
export function documentMessageContent(filePath: string, caption: string) {
  return {
    '@type': 'inputMessageDocument',
    document: {
      '@type': 'inputDocument',
      document: { '@type': 'inputFileLocal', path: filePath },
      thumbnail: null,
      disable_content_type_detection: false,
    },
    ...(caption ? { caption: { '@type': 'formattedText', text: caption } } : {}),
  }
}

// TDLib 1.8.72 expects inputVoiceNote, not a bare inputFileLocal.
export function voiceNoteMessageContent(filePath: string, duration: number) {
  return {
    '@type': 'inputMessageVoiceNote',
    voice_note: {
      '@type': 'inputVoiceNote',
      voice_note: { '@type': 'inputFileLocal', path: filePath },
      duration,
      waveform: '',
    },
  }
}

// TDLib's getAvailableGifts returns regular gifts, limited ("лимитки") gifts
// and collectible ones that can be upgraded into unique (NFT-like) ones. Only
// plain unlimited regular gifts are supported by TelegGo: no auctions, no
// limited editions, no resale, no upgrade.
export function isRegularGift(gift: any): boolean {
  if (!gift) return false
  if (gift.auction_info) return false
  if (gift.overall_limits) return false
  if ((gift.upgrade_star_count || 0) > 0) return false
  if ((gift.upgrade_variant_count || 0) > 0) return false
  return true
}

// Upgraded/unique gift messages are intentionally hidden together with all
// other NFT gift features. Regular gift messages that were later upgraded,
// converted to stars, refunded or won at an auction are hidden as well.
export function isUpgradedGiftMessage(content: any): boolean {
  const type = content?.['@type']
  if (typeof type !== 'string') return false
  if (type === 'messageGift') {
    return (
      !!content.is_from_auction ||
      !!content.was_upgraded ||
      !!content.was_converted ||
      !!content.was_refunded ||
      (content.unique_gift_number || 0) > 0
    )
  }
  return type.startsWith('messageUpgradedGift') || type === 'messageRefundedUpgradedGift'
}

// Unwraps regular and upgraded (NFT/collectible) gift message cards.
export function messageGiftCard(content: any): any | undefined {
  const type = content?.['@type']
  if (type === 'messageUpgradedGift' || type === 'messageRefundedUpgradedGift') {
    return content.gift || undefined
  }
  if (type !== 'messageGift') return undefined
  const raw = content.gift
  if (!raw) return undefined
  if (raw['@type'] === 'sentGiftRegular' || raw['@type'] === 'sentGiftUpgraded') return raw.gift
  if (raw['@type'] === 'gift' || raw['@type'] === 'upgradedGift' || raw['@type'] === undefined) return raw
  return undefined
}

// Chat/topic previews show a tiny thumbnail instead of the raw "[Photo]" label.
export function lastMessageInfo(content: any): { text: string; photoUrl?: string } {
  if (content?.['@type'] === 'messageRichMessage') {
    return { text: richMessagePlainText(content.message) }
  }
  if (content?.['@type'] === 'messageVideoNote') {
    return { text: '', photoUrl: minithumbnailUrl(content.video_note) }
  }
  if (content?.['@type'] === 'messageSticker') {
    return { text: content.sticker?.emoji || 'Стикер' }
  }
  if (content?.['@type'] === 'messageAnimation') {
    return { text: content.caption?.text || 'GIF' }
  }
  if (content?.['@type'] === 'messagePhoto' || content?.['@type'] === 'messageVideo') {
    return {
      text: content.caption?.text || '',
      photoUrl: minithumbnailUrl(content.photo ?? content.video),
    }
  }
  return { text: extractText(content) }
}

export function extractText(content: any): string {
  if (!content) return ''
  if (content['@type'] === 'messageText') {
    return content.text?.text || ''
  }
  if (content['@type'] === 'messageUpgradedGift') {
    const title = content.gift?.title
    const num = content.gift?.number
    if (title && num) return `🎁 ${title} #${num}`
    if (title) return `🎁 ${title}`
    return '🎁 Коллекционный подарок'
  }
  if (content['@type'] === 'messageRefundedUpgradedGift') return '🎁 Подарок'
  if (content['@type'] === 'messageVoiceNote') return content.caption?.text || ''
  if (content['@type'] === 'messageDocument') {
    const fileName = content.document?.file_name || ''
    const caption = content.caption?.text || ''
    if (fileName && caption) return `${fileName}, ${caption}`
    if (fileName) return fileName
    if (caption) return caption
    return 'Документ'
  }
  if (content['@type'] === 'messageGift') return '🎁 Подарок'
  if (content['@type'] === 'messagePoll') return content.poll?.question?.text || 'Опрос'
  if (content['@type'] === 'messageLocation' || content['@type'] === 'messageLiveLocation') {
    return content.venue?.title || '📍 Геопозиция'
  }
  if (content['@type'] === 'messageVenue') return content.venue?.title || '📍 Место'
  if (content['@type'] === 'messageContact') {
    return [content.contact?.first_name, content.contact?.last_name].filter(Boolean).join(' ') || 'Контакт'
  }
  if (content['@type'] === 'messageInvoice') return content.product_info?.title || '💳 Оплата'
  if (content['@type'] === 'messageGame') return content.game?.title || '🎮 Игра'
  if (content['@type'] === 'messageCall') {
    const reason = content.discard_reason?.['@type']
    return reason === 'callDiscardReasonMissed' || reason === 'callDiscardReasonDeclined'
      ? 'Пропущенный звонок'
      : content.is_video ? 'Видеозвонок' : 'Звонок'
  }
  return `[${content['@type']?.replace('message', '') || 'Media'}]`
}

export function parseReactions(raw: any[] | undefined): ReactionItem[] | undefined {
  if (!Array.isArray(raw) || raw.length === 0) return undefined
  return raw
    .filter((r) => r.type?.['@type'] === 'reactionTypeEmoji')
    .map((r) => ({
      emoji: r.type.emoji,
      count: r.total_count || 1,
      isChosen: !!r.is_chosen,
    }))
}

export function toTopicId(topic: any): number | undefined {
  if (!topic) return undefined
  if (topic['@type'] === 'messageTopicForum') return topic.forum_topic_id || undefined
  if (topic['@type'] === 'messageTopicThread') return topic.message_thread_id || undefined
  return undefined
}

export function minithumbnailUrl(photo: any): string | undefined {
  const data = photo?.minithumbnail?.data
  if (!data) return undefined
  return `data:image/jpeg;base64,${data}`
}

// Pick a reasonably sized photo instead of always loading the original.
// TDLib normally sends sizes in ascending order, but sorting makes this safe
// for saved/forwarded photos where the order is not guaranteed.
export function pickPhotoSizeEntry(photo: any, maxSide = 800): any {
  const sizes = [...((photo?.sizes as any[] | undefined) ?? [])]
    .filter((size) => !!size?.photo?.id)
    .sort((a, b) => Math.max(a.width || 0, a.height || 0) - Math.max(b.width || 0, b.height || 0))
  if (sizes.length === 0) return undefined
  const fitting = sizes.filter((size) => Math.max(size.width || 0, size.height || 0) <= maxSide)
  return fitting.length ? fitting[fitting.length - 1] : sizes[0]
}

export function pickPhotoSize(photo: any, maxSide = 800): any {
  return pickPhotoSizeEntry(photo, maxSide)?.photo
}

export function formatChatAction(action: any): string {
  if (!action) return ''
  switch (action['@type']) {
    case 'chatActionTyping':
      return 'печатает…'
    case 'chatActionRecordingVoiceNote':
      return 'записывает голосовое…'
    case 'chatActionRecordingVideoNote':
      return 'записывает видеосообщение…'
    case 'chatActionRecordingVideo':
      return 'записывает видео…'
    case 'chatActionUploadingVoiceNote':
      return 'отправляет голосовое…'
    case 'chatActionUploadingVideoNote':
      return 'отправляет видеосообщение…'
    case 'chatActionUploadingVideo':
      return 'отправляет видео…'
    case 'chatActionUploadingPhoto':
      return 'отправляет фото…'
    case 'chatActionUploadingDocument':
      return 'отправляет файл…'
    case 'chatActionChoosingSticker':
      return 'выбирает стикер…'
    case 'chatActionChoosingLocation':
      return 'выбирает геопозицию…'
    case 'chatActionChoosingContact':
      return 'выбирает контакт…'
    case 'chatActionStartPlayingGame':
      return 'играет…'
    case 'chatActionWatchingAnimations':
      return 'смотрит анимацию…'
    default:
      return ''
  }
}

// Creating Intl formatters on every call is surprisingly expensive; startup
// formats ~160 user statuses, so reuse module-level instances.
const statusTimeFormatter = new Intl.DateTimeFormat('ru-RU', { hour: '2-digit', minute: '2-digit' })
const statusDateFormatter = new Intl.DateTimeFormat('ru-RU', { day: 'numeric', month: 'long' })

export function formatUserStatus(status: any): string {
  if (!status) return ''
  switch (status['@type']) {
    case 'userStatusOnline':
      return 'в сети'
    case 'userStatusRecently':
      return 'был(а) недавно'
    case 'userStatusLastWeek':
      return 'был(а) на этой неделе'
    case 'userStatusLastMonth':
      return 'был(а) в этом месяце'
    case 'userStatusOffline': {
      if (!status.was_online) return 'был(а) недавно'
      const d = new Date(status.was_online * 1000)
      const time = statusTimeFormatter.format(d)
      const today = new Date()
      if (d.toDateString() === today.toDateString()) return `был(а) в ${time}`
      const yesterday = new Date(today)
      yesterday.setDate(today.getDate() - 1)
      if (d.toDateString() === yesterday.toDateString()) return `был(а) вчера в ${time}`
      const date = statusDateFormatter.format(d)
      return `был(а) ${date} в ${time}`
    }
    default:
      return ''
  }
}

export function historyKey(chatId: number, topicId: number | null): string {
  return topicId ? `${chatId}:${topicId}` : String(chatId)
}
