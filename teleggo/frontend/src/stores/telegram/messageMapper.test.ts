import { beforeEach, describe, expect, mock, test } from 'bun:test'
import { ref } from 'vue'

const calls: any[] = []

mock.module('../../../bindings/teleggo', () => ({
  TeleggoService: {},
}))

mock.module('../../tdlib/api', () => ({
  tdlib: new Proxy(
    {},
    {
      get: (_target, prop: string) => async (params: any) => {
        calls.push({ '@type': prop, ...(params ?? {}) })
        return undefined
      },
    }
  ),
}))

import { createMessageMapper } from './messageMapper'
import type { ChatItem, GiftBackground, MessageItem } from './types'

function makeMapper() {
  const chats = ref<Record<number, ChatItem>>({})
  const users = ref<Record<number, string>>({})
  const messages = ref<Record<number, MessageItem[]>>({})
  const replyPreviews = ref<Record<string, MessageItem>>({})
  const profileAudioUrls = ref<Record<number, string>>({})
  const cache = new Map<number, string>()
  const forwardUserIds = new Set<number>()
  const forwardChatIds = new Set<number>()
  const fullRichRequested = new Set<string>()
  const fullRichTargets: ({ chatId: number; messageId: number } | null)[] = []
  const trackedPhotos: any[] = []
  const trackedFields: any[] = []
  const giftImages: any[] = []
  const registeredStickers: any[] = []
  const registeredHtml: (string | undefined)[] = []

  const mapper = createMessageMapper({
    chats,
    users,
    messages,
    replyPreviews,
    profileAudioUrls,
    forwardUserIds,
    forwardChatIds,
    fullRichRequested,
    setFullRichTarget: (target) => fullRichTargets.push(target),
    getCachedMedia: (fileId) => cache.get(fileId),
    cacheMedia: (fileId, url) => cache.set(fileId, url),
    localMediaUrl: (path) => 'http://media/tdmedia/?path=' + encodeURIComponent(path),
    trackMessagePhoto: (chatId, messageId, file) => trackedPhotos.push({ chatId, messageId, file }),
    trackFileField: (chatId, messageId, file, field) =>
      trackedFields.push({ chatId, messageId, file, field }),
    ensureGiftImage: (file) => giftImages.push(file),
    giftBackground: (gift): GiftBackground | undefined =>
      gift?.backdrop?.colors
        ? { center: '#111111', edge: '#222222', text: '#ffffff' }
        : undefined,
    customEmojiIdOf: (sticker) => {
      const full = sticker?.full_type
      if (full?.['@type'] === 'stickerFullTypeCustomEmoji' && full.custom_emoji_id != null) {
        return String(full.custom_emoji_id)
      }
      return sticker?.id != null ? String(sticker.id) : ''
    },
    registerCustomEmojiSticker: (sticker) => registeredStickers.push(sticker),
    registerCustomEmojis: (html) => registeredHtml.push(html),
  })

  return {
    mapper,
    chats,
    users,
    messages,
    replyPreviews,
    profileAudioUrls,
    cache,
    forwardUserIds,
    forwardChatIds,
    fullRichRequested,
    fullRichTargets,
    trackedPhotos,
    trackedFields,
    giftImages,
    registeredStickers,
    registeredHtml,
  }
}

function baseMessage(extra: Record<string, any> = {}) {
  return {
    id: 10,
    chat_id: 1,
    date: 1700000000,
    is_outgoing: false,
    sender_id: { '@type': 'messageSenderUser', user_id: 42 },
    content: { '@type': 'messageText', text: { text: 'hello' } },
    ...extra,
  }
}

beforeEach(() => {
  calls.length = 0
})

describe('messageMapper: text and metadata', () => {
  test('maps text entities, sender, topic, reactions and counts', () => {
    const ctx = makeMapper()
    ctx.users.value[42] = 'Иван'
    const msg = ctx.mapper.mapMessage(
      baseMessage({
        is_outgoing: true,
        sender_id: { '@type': 'messageSenderUser', user_id: 42 },
        topic_id: { '@type': 'messageTopicForum', forum_topic_id: 7 },
        author_signature: 'sign',
        media_album_id: '99',
        interaction_info: {
          reply_info: { reply_count: 3 },
          view_count: 50,
          reactions: {
            reactions: [
              { type: { '@type': 'reactionTypeEmoji', emoji: '🔥' }, total_count: 2, is_chosen: true },
            ],
          },
        },
        content: {
          '@type': 'messageText',
          text: {
            text: 'hi emoji',
            entities: [
              { offset: 0, length: 2, type: { '@type': 'textEntityTypeBold' } },
              { offset: 3, length: 5, type: { '@type': 'textEntityTypeCustomEmoji', custom_emoji_id: '77' } },
            ],
          },
        },
      })
    )

    expect(msg.text).toBe('hi emoji')
    expect(msg.html).toBe(
      '<strong>hi</strong> <span class="rt-emoji" data-emoji-id="77">emoji</span>'
    )
    expect(msg.isOutgoing).toBe(true)
    expect(msg.senderName).toBe('Иван')
    expect(msg.senderUserId).toBe(42)
    expect(msg.topicId).toBe(7)
    expect(msg.authorSignature).toBe('sign')
    expect(msg.mediaAlbumId).toBe('99')
    expect(msg.commentCount).toBe(3)
    expect(msg.viewCount).toBe(50)
    expect(msg.reactions).toEqual([{ emoji: '🔥', count: 2, isChosen: true }])
    expect(ctx.registeredHtml).toContain(msg.html)
  })

  test('resolves chat senders, falls back for unknown users and drops empty album ids', () => {
    const ctx = makeMapper()
    ctx.chats.value[9] = { id: 9, title: 'Канал' } as ChatItem
    const fromChat = ctx.mapper.mapMessage(
      baseMessage({
        sender_id: { '@type': 'messageSenderChat', chat_id: 9 },
        media_album_id: '0',
      })
    )
    expect(fromChat.senderName).toBe('Канал')
    expect(fromChat.senderUserId).toBeUndefined()
    expect(fromChat.mediaAlbumId).toBeUndefined()

    const unknownUser = ctx.mapper.mapMessage(
      baseMessage({ sender_id: { '@type': 'messageSenderUser', user_id: 555 } })
    )
    expect(unknownUser.senderName).toBe('User 555')
  })

  test('requests a reply preview only when it is not loaded and not cached', () => {
    const ctx = makeMapper()
    ctx.mapper.mapMessage(
      baseMessage({
        id: 11,
        reply_to: { '@type': 'messageReplyToMessage', message_id: 5 },
      })
    )
    expect(calls).toEqual([
      { '@type': 'getRepliedMessage', chat_id: 1, message_id: 11, '@extra': 'reply:1:11' },
    ])

    calls.length = 0
    ctx.messages.value[1] = [{ id: 5 } as MessageItem]
    const loaded = ctx.mapper.mapMessage(
      baseMessage({ id: 12, reply_to: { '@type': 'messageReplyToMessage', message_id: 5 } })
    )
    expect(loaded.replyToMessageId).toBe(5)
    expect(calls).toEqual([])

    ctx.replyPreviews.value['1:13'] = { id: 5 } as MessageItem
    ctx.mapper.mapMessage(
      baseMessage({ id: 13, reply_to: { '@type': 'messageReplyToMessage', message_id: 5 } })
    )
    expect(calls).toEqual([])
  })
})

describe('messageMapper: media', () => {
  test('messagePhoto picks a capped preview, keeps the original and caption', () => {
    const ctx = makeMapper()
    ctx.cache.set(2, 'http://media/cached.jpg')
    const msg = ctx.mapper.mapMessage(
      baseMessage({
        content: {
          '@type': 'messagePhoto',
          has_spoiler: true,
          caption: { text: 'look', entities: [{ offset: 0, length: 4, type: { '@type': 'textEntityTypeItalic' } }] },
          photo: {
            minithumbnail: { data: 'AAAA' },
            sizes: [
              { width: 1280, height: 1280, photo: { id: 3 } },
              { width: 800, height: 600, photo: { id: 2 } },
              { width: 90, height: 90, photo: { id: 1 } },
            ],
          },
        },
      })
    )

    expect(msg.text).toBe('look')
    expect(msg.html).toBe('<em>look</em>')
    expect(msg.hasSpoiler).toBe(true)
    expect(msg.photoFileId).toBe(2)
    expect(msg.photoWidth).toBe(800)
    expect(msg.photoHeight).toBe(600)
    expect(msg.photoUrl).toBe('http://media/cached.jpg')
    expect(msg.photoFullFile).toEqual({ id: 3 })
    expect(msg.photoFullUrl).toBeUndefined()
    // Photos are tracked lazily, not tracked via the visibility helper here.
    expect(ctx.trackedPhotos).toEqual([])
  })

  test('messagePhoto falls back to the minithumbnail data url', () => {
    const ctx = makeMapper()
    const msg = ctx.mapper.mapMessage(
      baseMessage({
        content: {
          '@type': 'messagePhoto',
          photo: {
            minithumbnail: { data: 'AAAA' },
            sizes: [{ width: 100, height: 100, photo: { id: 5 } }],
          },
        },
      })
    )
    expect(msg.photoUrl).toBe('data:image/jpeg;base64,AAAA')
  })

  test('messageVideo supports flat and nested file shapes and tracks the thumbnail', () => {
    const ctx = makeMapper()
    ctx.cache.set(20, 'http://media/video.mp4')
    ctx.cache.set(21, 'http://media/thumb.jpg')
    const flat = ctx.mapper.mapMessage(
      baseMessage({
        id: 1,
        content: {
          '@type': 'messageVideo',
          caption: { text: 'clip' },
          video: {
            width: 640,
            height: 360,
            video: { id: 20, local: { is_downloading_completed: true, path: 'C:\\files\\v.mp4' } },
            thumbnail: { width: 320, height: 180, file: { id: 21 } },
          },
        },
      })
    )
    expect(flat.isVideo).toBe(true)
    expect(flat.videoFile).toEqual({ id: 20, local: { is_downloading_completed: true, path: 'C:\\files\\v.mp4' } })
    expect(flat.videoUrl).toBe('http://media/video.mp4')
    expect(flat.photoFileId).toBe(21)
    expect(flat.photoUrl).toBe('http://media/thumb.jpg')
    expect(flat.text).toBe('clip')
    expect(ctx.trackedPhotos).toEqual([{ chatId: 1, messageId: 1, file: { id: 21 } }])

    // Older schema: video.video is { file }.
    const nested = ctx.mapper.mapMessage(
      baseMessage({
        id: 2,
        content: {
          '@type': 'messageVideo',
          video: { video: { file: { id: 22, local: { is_downloading_completed: true, path: 'C:\\files\\w.mp4' } } } },
        },
      })
    )
    expect(nested.videoFile?.id).toBe(22)
    expect(nested.videoUrl).toBe('http://media/tdmedia/?path=' + encodeURIComponent('C:\\files\\w.mp4'))
  })

  test('messageVideoNote maps duration, thumbnail and completed video', () => {
    const ctx = makeMapper()
    const msg = ctx.mapper.mapMessage(
      baseMessage({
        content: {
          '@type': 'messageVideoNote',
          video_note: {
            duration: 9,
            video: { id: 30, local: { is_downloading_completed: true, path: 'C:\\files\\note.mp4' } },
            thumbnail: { width: 200, height: 200, file: { id: 31 } },
          },
        },
      })
    )
    expect(msg.isVideo).toBe(true)
    expect(msg.isVideoNote).toBe(true)
    expect(msg.videoNoteDuration).toBe(9)
    expect(msg.videoUrl).toContain('/tdmedia/')
    expect(msg.photoFileId).toBe(31)
    expect(ctx.trackedPhotos).toHaveLength(1)
  })

  test('messageVoiceNote decodes the 5-bit waveform and tracks pending files', () => {
    const ctx = makeMapper()
    const full = Buffer.from([255, 255, 255, 255, 255]).toString('base64')
    const silent = Buffer.from([0, 0, 0, 0, 0]).toString('base64')

    const pending = ctx.mapper.mapMessage(
      baseMessage({
        id: 3,
        content: {
          '@type': 'messageVoiceNote',
          caption: { text: 'listen' },
          voice_note: {
            duration: 5,
            waveform: full,
            voice: { id: 40, local: { is_downloading_completed: false, path: '' } },
          },
        },
      })
    )
    expect(pending.isVoiceNote).toBe(true)
    expect(pending.voiceDuration).toBe(5)
    expect(pending.voiceWaveform).toHaveLength(36)
    expect(pending.voiceWaveform?.every((v) => v === 100)).toBe(true)
    expect(pending.voiceFile?.id).toBe(40)
    expect(pending.voiceUrl).toBeUndefined()
    expect(pending.text).toBe('listen')
    expect(ctx.trackedFields).toEqual([
      { chatId: 1, messageId: 3, file: { id: 40, local: { is_downloading_completed: false, path: '' } }, field: 'voiceUrl' },
    ])

    const done = ctx.mapper.mapMessage(
      baseMessage({
        id: 4,
        content: {
          '@type': 'messageVoiceNote',
          voice_note: {
            duration: 2,
            waveform: silent,
            voice: { id: 41, local: { is_downloading_completed: true, path: 'C:\\files\\v.ogg' } },
          },
        },
      })
    )
    expect(done.voiceWaveform?.every((v) => v === 14)).toBe(true)
    expect(done.voiceUrl).toContain('/tdmedia/')
    expect(ctx.trackedFields).toHaveLength(1)

    const broken = ctx.mapper.mapMessage(
      baseMessage({
        id: 5,
        content: {
          '@type': 'messageVoiceNote',
          voice_note: { waveform: '!!!not base64!!!' },
        },
      })
    )
    expect(broken.voiceWaveform).toBeUndefined()
  })

  test('messageSticker handles TGS thumbnails and WebM video stickers', () => {
    const ctx = makeMapper()
    const tgs = ctx.mapper.mapMessage(
      baseMessage({
        id: 6,
        content: {
          '@type': 'messageSticker',
          sticker: {
            emoji: '😺',
            format: { '@type': 'stickerFormatTgs' },
            sticker: { id: 50 },
            thumbnail: { file: { id: 51, local: { is_downloading_completed: false, path: '' } } },
          },
        },
      })
    )
    expect(tgs.isSticker).toBe(true)
    expect(tgs.stickerIsVideo).toBe(false)
    expect(tgs.text).toBe('😺')
    expect(tgs.stickerFile?.id).toBe(51)
    expect(tgs.stickerUrl).toBeUndefined()

    const webm = ctx.mapper.mapMessage(
      baseMessage({
        id: 7,
        content: {
          '@type': 'messageSticker',
          sticker: {
            emoji: '🔥',
            format: { '@type': 'stickerFormatWebm' },
            sticker: { id: 52, local: { is_downloading_completed: true, path: 'C:\\files\\s.webm' } },
          },
        },
      })
    )
    expect(webm.stickerIsVideo).toBe(true)
    expect(webm.stickerFile?.id).toBe(52)
    expect(webm.stickerUrl).toContain('/tdmedia/')
    expect(ctx.trackedFields).toHaveLength(1)
    expect(ctx.trackedFields[0].field).toBe('stickerUrl')
  })

  test('messageDocument maps name, size, caption and completed url', () => {
    const ctx = makeMapper()
    const msg = ctx.mapper.mapMessage(
      baseMessage({
        content: {
          '@type': 'messageDocument',
          caption: { text: 'report' },
          document: {
            file_name: 'report.pdf',
            document: {
              id: 60,
              size: 1234,
              local: { is_downloading_completed: true, path: 'C:\\files\\report.pdf' },
            },
          },
        },
      })
    )
    expect(msg.documentName).toBe('report.pdf')
    expect(msg.documentSize).toBe(1234)
    expect(msg.documentUrl).toContain('/tdmedia/')
    expect(msg.text).toBe('report')
    expect(msg.html).toBe('report')

    const unnamed = ctx.mapper.mapMessage(
      baseMessage({
        content: { '@type': 'messageDocument', document: { document: { id: 61, expected_size: 99 } } },
      })
    )
    expect(unnamed.documentName).toBe('Документ')
    expect(unnamed.documentSize).toBe(99)
    expect(unnamed.documentUrl).toBeUndefined()
  })

  test('messageAudio builds the track from local or cached profile urls', () => {
    const ctx = makeMapper()
    ctx.profileAudioUrls.value[71] = 'http://media/profile/71.ogg'
    const remote = ctx.mapper.mapMessage(
      baseMessage({
        content: {
          '@type': 'messageAudio',
          audio: {
            duration: 180,
            audio: { id: 71, size: 4000, local: { is_downloading_completed: false, path: '' } },
            album_cover_thumbnail: { file: { id: 72 } },
          },
        },
      })
    )
    expect(remote.audioTrack).toEqual({
      fileId: 71,
      title: 'Без названия',
      performer: 'Неизвестный исполнитель',
      duration: 180,
      size: 4000,
      thumbFileId: 72,
      audioUrl: 'http://media/profile/71.ogg',
      downloading: false,
    })
    expect(remote.html).toBeUndefined()
    expect(ctx.giftImages).toEqual([{ id: 72 }])

    const local = ctx.mapper.mapMessage(
      baseMessage({
        content: {
          '@type': 'messageAudio',
          caption: { text: 'track' },
          audio: {
            title: 'Song',
            performer: 'Band',
            duration: 10,
            audio: { id: 73, local: { is_downloading_completed: true, path: 'C:\\files\\a.ogg' } },
          },
        },
      })
    )
    expect(local.audioTrack?.audioUrl).toContain('/tdmedia/')
    expect(local.audioTrack?.title).toBe('Song')
    expect(local.audioTrack?.performer).toBe('Band')
    expect(local.audioTrack?.size).toBe(0)
    expect(local.html).toBe('track')
  })

  test('messageAnimation marks GIFs and uses minithumbnail plus completed video', () => {
    const ctx = makeMapper()
    const msg = ctx.mapper.mapMessage(
      baseMessage({
        content: {
          '@type': 'messageAnimation',
          caption: { text: 'lol' },
          animation: {
            minithumbnail: { data: 'BBBB' },
            animation: { id: 80, local: { is_downloading_completed: true, path: 'C:\\files\\a.mp4' } },
          },
        },
      })
    )
    expect(msg.isAnimation).toBe(true)
    expect(msg.isVideo).toBe(true)
    expect(msg.photoUrl).toBe('data:image/jpeg;base64,BBBB')
    expect(msg.videoUrl).toContain('/tdmedia/')
    expect(msg.html).toBe('lol')
  })
})

describe('messageMapper: emoji, gifts and rich messages', () => {
  test('messageAnimatedEmoji renders big emoji markup and registers the sticker', () => {
    const ctx = makeMapper()
    const sticker = {
      id: 90,
      emoji: '🎉',
      full_type: { '@type': 'stickerFullTypeCustomEmoji', custom_emoji_id: '909' },
      format: { '@type': 'stickerFormatTgs' },
      sticker: { id: 91 },
    }
    const msg = ctx.mapper.mapMessage(
      baseMessage({
        content: { '@type': 'messageAnimatedEmoji', emoji: '🎉', animated_emoji: { sticker } },
      })
    )
    expect(msg.isAnimatedEmoji).toBe(true)
    expect(msg.text).toBe('🎉')
    expect(msg.html).toBe('<span class="rt-emoji rt-emoji-big" data-emoji-id="909">🎉</span>')
    expect(ctx.registeredStickers).toEqual([sticker])
    expect(ctx.registeredHtml).toContain(msg.html)
  })

  test('messageGift maps giftInfo and requests the thumb image', () => {
    const ctx = makeMapper()
    const msg = ctx.mapper.mapMessage(
      baseMessage({
        content: {
          '@type': 'messageGift',
          text: { text: 'gift!' },
          gift: {
            '@type': 'sentGiftRegular',
            gift: {
              title: 'Bear',
              sticker: { emoji: '🧸', thumbnail: { file: { id: 95 } } },
              backdrop: { colors: { center_color: 1, edge_color: 2, text_color: 3 } },
            },
          },
        },
      })
    )
    expect(msg.text).toBe('gift!')
    expect(msg.giftInfo).toEqual({
      emoji: '🧸',
      thumbFileId: 95,
      background: { center: '#111111', edge: '#222222', text: '#ffffff' },
    })
    expect(ctx.giftImages).toEqual([{ id: 95 }])
  })

  test('applyMessageContent maps upgraded gifts with model, number fallback and animation', () => {
    const ctx = makeMapper()
    const msg = { chatId: 1, id: 30 } as MessageItem
    ctx.mapper.applyMessageContent(msg, {
      '@type': 'messageUpgradedGift',
      unique_gift_number: 7,
      gift: {
        title: 'Star',
        model: {
          name: 'star-model',
          sticker: { emoji: '⭐', thumbnail: { file: { id: 96 } }, sticker: { id: 97 } },
        },
        backdrop: { name: 'plasma', colors: { center_color: 1, edge_color: 2, text_color: 3 } },
      },
    })
    expect(msg.giftInfo).toEqual({
      emoji: '⭐',
      thumbFileId: 96,
      animFileId: 97,
      animKind: 'image',
      background: { center: '#111111', edge: '#222222', text: '#ffffff' },
      isUpgraded: true,
      title: 'Star',
      number: 7,
      modelName: 'star-model',
      backdropName: 'plasma',
    })
    expect(ctx.giftImages.map((f) => f.id)).toEqual([96, 97])
  })

  test('messageRichMessage requests the full version once per message', () => {
    const ctx = makeMapper()
    const content = {
      '@type': 'messageRichMessage',
      message: {
        is_full: false,
        blocks: [
          { '@type': 'pageBlockParagraph', text: { '@type': 'richTextPlain', text: 'hello ' } },
          { '@type': 'pageBlockParagraph', text: { '@type': 'richTextBold', text: { '@type': 'richTextPlain', text: 'world' } } },
        ],
      },
    }
    const first = ctx.mapper.mapMessage(baseMessage({ id: 20, content }))
    expect(first.text).toBe('hello world')
    expect(first.html).toBe('<p>hello </p><p><strong>world</strong></p>')
    expect(ctx.fullRichTargets).toEqual([{ chatId: 1, messageId: 20 }])
    expect(calls).toEqual([{ '@type': 'getFullRichMessage', chat_id: 1, message_id: 20 }])

    ctx.mapper.mapMessage(baseMessage({ id: 20, content }))
    expect(calls).toHaveLength(1)

    const full = ctx.mapper.mapMessage(
      baseMessage({ id: 21, content: { ...content, message: { ...content.message, is_full: true } } })
    )
    expect(full.text).toBe('hello world')
    expect(calls).toHaveLength(1)
  })

  test('applyMessageContent keeps sticker emoji and media captions instead of labels', () => {
    const ctx = makeMapper()
    const stickerMsg = { text: 'old', html: 'old' } as MessageItem
    ctx.mapper.applyMessageContent(stickerMsg, {
      '@type': 'messageSticker',
      sticker: { emoji: '😺' },
    })
    expect(stickerMsg.text).toBe('😺')
    expect(stickerMsg.html).toBeUndefined()

    const gifMsg = { text: '[Sticker]', html: 'x' } as MessageItem
    ctx.mapper.applyMessageContent(gifMsg, {
      '@type': 'messageAnimation',
      caption: { text: 'funny', entities: [] },
      animation: {},
    })
    expect(gifMsg.text).toBe('funny')
    expect(gifMsg.html).toBe('funny')

    const docMsg = { text: '[Sticker]' } as MessageItem
    ctx.mapper.applyMessageContent(docMsg, {
      '@type': 'messageDocument',
      caption: { text: 'doc caption' },
      document: {},
    })
    expect(docMsg.text).toBe('doc caption')
  })

  test('applyMessageContent keeps sticker emoji and media captions instead of labels', () => {
    const ctx = makeMapper()
    const stickerMsg = { text: 'old', html: 'old' } as MessageItem
    ctx.mapper.applyMessageContent(stickerMsg, {
      '@type': 'messageSticker',
      sticker: { emoji: '😺' },
    })
    expect(stickerMsg.text).toBe('😺')
    expect(stickerMsg.html).toBeUndefined()

    const gifMsg = { text: '[Sticker]', html: 'x' } as MessageItem
    ctx.mapper.applyMessageContent(gifMsg, {
      '@type': 'messageAnimation',
      caption: { text: 'funny', entities: [] },
      animation: {},
    })
    expect(gifMsg.text).toBe('funny')
    expect(gifMsg.html).toBe('funny')

    const docMsg = { text: '[Sticker]' } as MessageItem
    ctx.mapper.applyMessageContent(docMsg, {
      '@type': 'messageDocument',
      caption: { text: 'doc caption' },
      document: {},
    })
    expect(docMsg.text).toBe('doc caption')
  })

  test('plain media messages clear stale gift info', () => {
    const ctx = makeMapper()
    const msg = { giftInfo: { emoji: '🎁' }, text: 'old', html: 'old' } as MessageItem
    ctx.mapper.applyMessageContent(msg, { '@type': 'messageVideoNote' })
    expect(msg.giftInfo).toBeUndefined()
    expect(msg.text).toBe('')
  })
})

describe('messageMapper: forwards', () => {
  test('maps user, hidden, chat and channel origins and caches lookups', () => {
    const ctx = makeMapper()
    ctx.users.value[100] = 'Анна'
    ctx.chats.value[200] = { id: 200, title: 'Группа' } as ChatItem
    ctx.chats.value[300] = { id: 300, title: 'Новости' } as ChatItem

    const userFwd = ctx.mapper.mapMessage(
      baseMessage({ forward_info: { origin: { '@type': 'messageOriginUser', sender_user_id: 100 } } })
    )
    expect(userFwd.forward).toEqual({ kind: 'user', userId: 100, title: 'Анна' })
    // Second message from the same user should not trigger another getUser.
    ctx.mapper.mapMessage(
      baseMessage({ id: 11, forward_info: { origin: { '@type': 'messageOriginUser', sender_user_id: 100 } } })
    )
    expect(calls.filter((c) => c['@type'] === 'getUser')).toHaveLength(1)

    const hidden = ctx.mapper.mapMessage(
      baseMessage({ id: 12, forward_info: { origin: { '@type': 'messageOriginHiddenUser', sender_name: 'Аноним' } } })
    )
    expect(hidden.forward).toEqual({ kind: 'hidden', title: 'Аноним' })

    const fromChat = ctx.mapper.mapMessage(
      baseMessage({
        id: 13,
        forward_info: {
          origin: { '@type': 'messageOriginChat', sender_chat_id: 200, author_signature: 'mod' },
        },
      })
    )
    expect(fromChat.forward).toEqual({
      kind: 'chat',
      chatId: 200,
      title: 'Группа',
      authorSignature: 'mod',
    })

    const fromChannel = ctx.mapper.mapMessage(
      baseMessage({
        id: 14,
        forward_info: {
          origin: { '@type': 'messageOriginChannel', chat_id: 300, author_signature: 'ред' },
        },
      })
    )
    expect(fromChannel.forward).toEqual({
      kind: 'channel',
      chatId: 300,
      title: 'Новости',
      authorSignature: 'ред',
    })
    // Both chats are already known, so no getChat lookup is needed.
    expect(calls.filter((c) => c['@type'] === 'getChat')).toHaveLength(0)

    const unknown = ctx.mapper.mapMessage(
      baseMessage({ id: 15, forward_info: { origin: { '@type': 'messageOriginUnknown' } } })
    )
    expect(unknown.forward).toBeUndefined()
  })

  test('unknown chat origin requests getChat once and falls back to signature', () => {
    const ctx = makeMapper()
    const msg = ctx.mapper.mapMessage(
      baseMessage({
        forward_info: {
          origin: { '@type': 'messageOriginChat', sender_chat_id: 777, author_signature: 'guest' },
        },
      })
    )
    expect(msg.forward).toEqual({
      kind: 'chat',
      chatId: 777,
      title: 'guest',
      authorSignature: 'guest',
    })
    ctx.mapper.mapMessage(
      baseMessage({
        id: 16,
        forward_info: { origin: { '@type': 'messageOriginChat', sender_chat_id: 777 } },
      })
    )
    expect(calls.filter((c) => c['@type'] === 'getChat')).toHaveLength(1)
  })
})

describe('messageMapper: gift animation kinds', () => {
  test('messageGift exposes the animation file and kind', () => {
    const ctx = makeMapper()
    const msg = ctx.mapper.mapMessage(
      baseMessage({
        content: {
          '@type': 'messageGift',
          text: { text: 'gift' },
          gift: {
            '@type': 'sentGiftRegular',
            gift: {
              sticker: {
                emoji: '🎬',
                format: { '@type': 'stickerFormatWebm' },
                sticker: { id: 501 },
                thumbnail: { file: { id: 500 } },
              },
            },
          },
        },
      })
    )
    expect(msg.giftInfo).toMatchObject({
      emoji: '🎬',
      thumbFileId: 500,
      animFileId: 501,
      animKind: 'video',
    })
  })
})

describe('messageMapper: polls, locations, contacts, invoices, games and calls', () => {
  test('maps poll content with options and quiz explanation', () => {
    const ctx = makeMapper()
    const msg = ctx.mapper.mapMessage(
      baseMessage({
        content: {
          '@type': 'messagePoll',
          poll: {
            id: 123,
            question: { text: 'Куда идём?' },
            options: [
              { id: 0, text: { text: 'В кино' }, voter_count: 2, vote_percentage: 40, is_chosen: true },
              { id: 1, text: { text: 'Домой' }, voter_count: 3, vote_percentage: 60, is_chosen: false },
            ],
            total_voter_count: 5,
            can_see_results: true,
            is_closed: false,
            type: { '@type': 'pollTypeQuiz', explanation: { text: 'Правильно — домой' } },
          },
        },
      })
    )
    expect(msg.text).toBe('Куда идём?')
    expect(msg.poll).toMatchObject({
      id: '123',
      question: 'Куда идём?',
      totalVoterCount: 5,
      isQuiz: true,
      explanation: 'Правильно — домой',
    })
    expect(msg.poll?.options).toEqual([
      { id: 0, text: 'В кино', voterCount: 2, votePercentage: 40, isChosen: true },
      { id: 1, text: 'Домой', voterCount: 3, votePercentage: 60, isChosen: false },
    ])
  })

  test('maps location, contact, invoice, game and call content', () => {
    const ctx = makeMapper()
    const cases: Array<[any, keyof MessageItem, string]> = [
      [
        { '@type': 'messageLocation', location: { latitude: 55.75, longitude: 37.61 } },
        'location',
        'Геопозиция',
      ],
      [
        {
          '@type': 'messageVenue',
          venue: { location: { latitude: 1, longitude: 2 }, title: 'Кафе', address: 'ул. 1' },
        },
        'location',
        'Кафе',
      ],
      [
        {
          '@type': 'messageContact',
          contact: { first_name: 'Иван', last_name: 'Иванов', phone_number: '+7999', user_id: 7 },
        },
        'contact',
        'Иван Иванов',
      ],
      [
        {
          '@type': 'messageInvoice',
          product_info: { title: 'Подписка', description: { text: 'Месяц' } },
          total_amount: 499,
          currency: 'RUB',
        },
        'invoice',
        'Подписка',
      ],
      [
        {
          '@type': 'messageGame',
          game: { title: 'Игра', description: { text: 'Описание' }, short_name: 'game' },
        },
        'game',
        'Игра',
      ],
      [
        { '@type': 'messageCall', is_video: true, duration: 65, discard_reason: { '@type': 'callDiscardReasonHungUp' } },
        'call',
        'Видеозвонок',
      ],
    ]
    for (const [content, field, text] of cases) {
      const msg = ctx.mapper.mapMessage(baseMessage({ content }))
      expect(msg.text).toBe(text)
      expect(msg[field]).toBeDefined()
    }

    const missed = ctx.mapper.mapMessage(
      baseMessage({
        content: { '@type': 'messageCall', is_video: false, duration: 0, discard_reason: { '@type': 'callDiscardReasonMissed' } },
      })
    )
    expect(missed.text).toBe('Пропущенный звонок')
    expect(missed.call).toMatchObject({ isMissed: true, isVideo: false })
  })

  test('applyMessageContent updates special fields and clears stale ones', () => {
    const ctx = makeMapper()
    const msg = { text: 'old', poll: { id: '1' } } as MessageItem
    ctx.mapper.applyMessageContent(msg, {
      '@type': 'messageInvoice',
      product_info: { title: 'Счёт' },
      total_amount: 100,
      currency: 'XTR',
    })
    expect(msg.text).toBe('Счёт')
    expect(msg.invoice).toMatchObject({ amount: 100, currency: 'XTR' })
    expect(msg.poll).toBeUndefined()
  })
})
