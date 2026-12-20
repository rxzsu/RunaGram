import { shallowReactive } from 'vue'
import type { Ref } from 'vue'
import { tdlib } from '../../tdlib/api'
import {
  extractText,
  isUpgradedGiftMessage,
  messageGiftCard,
  minithumbnailUrl,
  parseReactions,
  pickPhotoSize,
  pickPhotoSizeEntry,
  toTopicId,
} from '../../utils/telegram'
import {
  emojiSpan,
  formatTextHtml,
  renderRichBlocks,
  richMessagePlainText,
} from '../../utils/richtext'
import { giftAnimKind, giftSticker } from './helpers'
import type {
  ChatItem,
  ForwardInfo,
  CallItem,
  ContactItem,
  GameItem,
  InvoiceItem,
  LocationItem,
  PollItem,
  GiftBackground,
  GiftMessageInfo,
  MessageItem,
  ProfileAudio,
} from './types'

// TDLib thumbnail size used in the chat flow. Big enough to look sharp at the
// displayed size without downloading the original for every message; the
// original is only fetched when the fullscreen preview is opened.
const PHOTO_MAX_SIDE = 800

interface MessageMapperDeps {
  chats: Ref<Record<number, ChatItem>>
  users: Ref<Record<number, string>>
  messages: Ref<Record<number, MessageItem[]>>
  replyPreviews: Ref<Record<string, MessageItem>>
  profileAudioUrls: Ref<Record<number, string>>
  forwardUserIds: Set<number>
  forwardChatIds: Set<number>
  fullRichRequested: Set<string>
  setFullRichTarget: (target: { chatId: number; messageId: number } | null) => void
  getCachedMedia: (fileId: number) => string | undefined
  cacheMedia: (fileId: number, url: string) => void
  localMediaUrl: (path: string) => string
  trackMessagePhoto: (chatId: number, messageId: number, file: any) => void
  trackFileField: (chatId: number, messageId: number, file: any, field: 'voiceUrl' | 'stickerUrl') => void
  ensureGiftImage: (file: any) => void
  giftBackground: (gift: any) => GiftBackground | undefined
  customEmojiIdOf: (sticker: any) => string
  registerCustomEmojiSticker: (sticker: any) => void
  registerCustomEmojis: (html: string | undefined) => void
}

// Content types that used to fall through to extractText() and render as an
// empty bubble. Mapping them into a few compact fields keeps the render layer
// simple and makes last-message previews readable.
function specialFromContent(content: any): { text: string; fields: Partial<MessageItem> } | undefined {
  const type = content?.['@type']
  if (type === 'messagePoll') {
    const poll = content.poll
    const question = poll?.question?.text || 'Опрос'
    const options = (Array.isArray(poll?.options) ? poll.options : []).map((o: any) => ({
      id: Number(o.id) || 0,
      text: o.text?.text || '',
      voterCount: Number(o.voter_count) || 0,
      votePercentage: Number(o.vote_percentage) || 0,
      isChosen: !!o.is_chosen,
    }))
    const info: PollItem = {
      id: String(poll?.id ?? ''),
      question,
      options,
      totalVoterCount: Number(poll?.total_voter_count) || 0,
      isQuiz: poll?.type?.['@type'] === 'pollTypeQuiz',
      isClosed: !!poll?.is_closed,
      canSeeResults: poll?.can_see_results !== false,
      explanation: poll?.type?.explanation?.text || undefined,
    }
    return { text: question, fields: { poll: info } }
  }
  if (type === 'messageLocation' || type === 'messageLiveLocation' || type === 'messageVenue') {
    const raw = content.location || content.venue?.location
    const info: LocationItem = {
      latitude: Number(raw?.latitude) || 0,
      longitude: Number(raw?.longitude) || 0,
      title: content.venue?.title || undefined,
      address: content.venue?.address || undefined,
      live: type === 'messageLiveLocation',
    }
    return { text: info.title || 'Геопозиция', fields: { location: info } }
  }
  if (type === 'messageContact') {
    const c = content.contact
    const info: ContactItem = {
      name: [c?.first_name, c?.last_name].filter(Boolean).join(' ') || 'Контакт',
      phoneNumber: c?.phone_number || '',
      userId: c?.user_id || undefined,
    }
    return { text: info.name, fields: { contact: info } }
  }
  if (type === 'messageInvoice') {
    const info: InvoiceItem = {
      title: content.product_info?.title || 'Оплата',
      description: content.product_info?.description?.text || '',
      amount: Number(content.total_amount) || 0,
      currency: content.currency || '',
    }
    return { text: info.title, fields: { invoice: info } }
  }
  if (type === 'messageGame') {
    const info: GameItem = {
      title: content.game?.title || 'Игра',
      description: content.game?.description?.text || '',
      shortName: content.game?.short_name || '',
    }
    return { text: info.title, fields: { game: info } }
  }
  if (type === 'messageCall') {
    const reason = content.discard_reason?.['@type']
    const info: CallItem = {
      isVideo: !!content.is_video,
      isMissed: reason === 'callDiscardReasonMissed' || reason === 'callDiscardReasonDeclined',
      duration: Number(content.duration) || 0,
    }
    return {
      text: info.isMissed ? 'Пропущенный звонок' : info.isVideo ? 'Видеозвонок' : 'Звонок',
      fields: { call: info },
    }
  }
  return undefined
}

export function createMessageMapper(deps: MessageMapperDeps) {
  const {
    chats,
    users,
    messages,
    replyPreviews,
    profileAudioUrls,
    forwardUserIds,
    forwardChatIds,
    fullRichRequested,
    setFullRichTarget,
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
  } = deps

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

  function applyMessageContent(msg: MessageItem, content: any) {
    const type = content?.['@type']
    const special = specialFromContent(content)
    let text = special?.text ?? extractText(content)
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
        setFullRichTarget({ chatId: msg.chatId, messageId: msg.id })
        void tdlib.getFullRichMessage({ chat_id: msg.chatId, message_id: msg.id })
      }
    } else if (
      type === 'messageGift' ||
      type === 'messageUpgradedGift' ||
      type === 'messageRefundedUpgradedGift'
    ) {
      text = content.text?.text || ''
      html = formatTextHtml(text, content.text?.entities)
      const gift = messageGiftCard(content)
      if (gift) {
        const isUpgraded =
          type === 'messageUpgradedGift' || isUpgradedGiftMessage(content) || !!gift.model
        const sticker = giftSticker(gift)
        const file = sticker?.thumbnail?.file
        if (file) ensureGiftImage(file)
        const anim = sticker?.sticker
        if (anim?.id) ensureGiftImage(anim)
        const animKind = giftAnimKind(sticker)
        msg.giftInfo = {
          emoji: sticker?.emoji || '🎁',
          thumbFileId: file?.id,
          animFileId: anim?.id,
          ...(animKind ? { animKind } : {}),
          background: giftBackground(gift),
          isUpgraded,
          title: gift.title || undefined,
          number:
            typeof gift.number === 'number'
              ? gift.number
              : typeof content.unique_gift_number === 'number' && content.unique_gift_number > 0
                ? content.unique_gift_number
                : undefined,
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
    } else if (type === 'messageSticker') {
      // A sticker has no caption text: show its emoji instead of the raw
      // "[Sticker]" placeholder from extractText().
      text = content.sticker?.emoji || ''
      html = undefined
      msg.giftInfo = undefined
    } else if (type === 'messageAnimation') {
      text = content.caption?.text || ''
      html = text ? formatTextHtml(text, content.caption?.entities) : undefined
      msg.giftInfo = undefined
    } else if (type === 'messageDocument' || type === 'messageAudio' || type === 'messageVoiceNote') {
      text = content.caption?.text || ''
      html = text ? formatTextHtml(text, content.caption?.entities) : undefined
      msg.giftInfo = undefined
    } else if (type === 'messageVideoNote') {
      text = ''
      msg.giftInfo = undefined
    } else {
      msg.giftInfo = undefined
    }
    msg.poll = undefined
    msg.location = undefined
    msg.contact = undefined
    msg.invoice = undefined
    msg.game = undefined
    msg.call = undefined
    if (special) Object.assign(msg, special.fields)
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
    const special = specialFromContent(m.content)
    let text = special?.text ?? extractText(m.content)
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
          videoUrl = localMediaUrl(videoFile.local.path)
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
          videoUrl = localMediaUrl(videoFile.local.path)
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
        const animKind = giftAnimKind(sticker)
        giftInfo = {
          emoji: sticker?.emoji || '🎁',
          thumbFileId: file?.id,
          ...(sticker?.sticker?.id ? { animFileId: sticker.sticker.id } : {}),
          ...(animKind ? { animKind } : {}),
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
          audioUrl: localPath ? localMediaUrl(localPath) : profileAudioUrls.value[file.id],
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
        voiceUrl = localMediaUrl(vf.local.path)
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
        stickerUrl = localMediaUrl(sf.local.path)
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
        videoUrl = localMediaUrl(videoFile.local.path)
      }
      // GIFs are downloaded on visibility (or on click), not for the whole
      // history at once — animations are large and most of them are off-screen.
      if (anim?.minithumbnail?.data) {
        photoUrl = minithumbnailUrl(anim)
      }
      text = m.content.caption?.text || ''
      html = text ? formatTextHtml(text, m.content.caption?.entities) : ''
    } else if (m.content?.['@type'] === 'messageDocument') {
      const doc = m.content.document
      documentName = doc?.file_name || 'Документ'
      documentFile = doc?.document
      documentSize = documentFile?.size || documentFile?.expected_size
      if (documentFile?.local?.is_downloading_completed && documentFile.local.path) {
        documentUrl = localMediaUrl(documentFile.local.path)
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
        setFullRichTarget({ chatId: m.chat_id, messageId: m.id })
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
    return shallowReactive({
      id: m.id,
      chatId: m.chat_id,
      topicId: toTopicId(m.topic_id),
      isOutgoing: !!m.is_outgoing,
      senderName: resolveSender(m.sender_id),
      senderUserId:
        m.sender_id?.['@type'] === 'messageSenderUser' ? m.sender_id.user_id : undefined,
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
      mediaAlbumId:
        m.media_album_id && String(m.media_album_id) !== '0'
          ? String(m.media_album_id)
          : undefined,
      reactions: parseReactions(m.interaction_info?.reactions?.reactions),
      ...special?.fields,
    })
  }

  return {
    applyMessageContent,
    mapMessage,
  }
}
