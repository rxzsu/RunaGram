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

// Chat/topic previews show a tiny thumbnail instead of the raw "[Photo]" label.
export function lastMessageInfo(content: any): { text: string; photoUrl?: string } {
  if (content?.['@type'] === 'messageRichMessage') {
    return { text: richMessagePlainText(content.message) }
  }
  if (content?.['@type'] === 'messageVideoNote') {
    return { text: '', photoUrl: minithumbnailUrl(content.video_note) }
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

// Pick a reasonably sized photo instead of the original full-resolution one.
export function pickPhotoSize(photo: any, maxSide = 800): any {
  const sizes = (photo?.sizes as any[] | undefined) ?? []
  if (sizes.length === 0) return undefined
  let best = sizes[0]
  for (const size of sizes) {
    if (Math.max(size.width || 0, size.height || 0) <= maxSide) {
      best = size
    } else {
      break
    }
  }
  return best.photo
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
      const time = d.toLocaleTimeString('ru-RU', { hour: '2-digit', minute: '2-digit' })
      const today = new Date()
      if (d.toDateString() === today.toDateString()) return `был(а) в ${time}`
      const yesterday = new Date(today)
      yesterday.setDate(today.getDate() - 1)
      if (d.toDateString() === yesterday.toDateString()) return `был(а) вчера в ${time}`
      const date = d.toLocaleDateString('ru-RU', { day: 'numeric', month: 'long' })
      return `был(а) ${date} в ${time}`
    }
    default:
      return ''
  }
}

export function historyKey(chatId: number, topicId: number | null): string {
  return topicId ? `${chatId}:${topicId}` : String(chatId)
}
