import { describe, expect, test } from 'bun:test'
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
} from './telegram'

test('voiceNoteMessageContent wraps local file in inputVoiceNote', () => {
  const payload = voiceNoteMessageContent('/tmp/voice.ogg', 7)
  expect(payload['@type']).toBe('inputMessageVoiceNote')
  const voice = payload.voice_note as Record<string, any>
  expect(voice['@type']).toBe('inputVoiceNote')
  expect(voice.voice_note).toEqual({ '@type': 'inputFileLocal', path: '/tmp/voice.ogg' })
  expect(voice.duration).toBe(7)
  expect(voice.waveform).toBe('')
})

test('documentMessageContent wraps local file in inputDocument', () => {
  const payload = documentMessageContent('/tmp/file.pdf', 'notes')
  expect(payload['@type']).toBe('inputMessageDocument')
  const document = payload.document as Record<string, any>
  expect(document['@type']).toBe('inputDocument')
  expect(document.document).toEqual({ '@type': 'inputFileLocal', path: '/tmp/file.pdf' })
  expect((payload as any).caption).toEqual({ '@type': 'formattedText', text: 'notes' })
  expect((documentMessageContent('/tmp/file.pdf', '') as any).caption).toBeUndefined()
})

describe('extractText', () => {
  test('returns plain message text', () => {
    expect(extractText({ '@type': 'messageText', text: { text: 'privet' } })).toBe('privet')
  })

  test('labels non-text content and handles empty input', () => {
    expect(extractText({ '@type': 'messagePhoto' })).toBe('[Photo]')
    expect(extractText(undefined)).toBe('')
  })
})

describe('parseReactions', () => {
  test('keeps emoji reactions with defaults', () => {
    expect(
      parseReactions([
        { type: { '@type': 'reactionTypeEmoji', emoji: '👍' } },
        { type: { '@type': 'reactionTypeCustomEmoji', custom_emoji_id: 1 }, total_count: 5 },
      ])
    ).toEqual([{ emoji: '👍', count: 1, isChosen: false }])
  })

  test('returns undefined when there are no reactions', () => {
    expect(parseReactions(undefined)).toBeUndefined()
    expect(parseReactions([])).toBeUndefined()
  })
})

describe('toTopicId', () => {
  test('reads forum and thread topics', () => {
    expect(toTopicId({ '@type': 'messageTopicForum', forum_topic_id: 7 })).toBe(7)
    expect(toTopicId({ '@type': 'messageTopicThread', message_thread_id: 9 })).toBe(9)
    expect(toTopicId(undefined)).toBeUndefined()
  })
})

describe('pickPhotoSize', () => {
  const photo = {
    sizes: [
      { width: 100, height: 100, photo: { id: 1 } },
      { width: 800, height: 600, photo: { id: 2 } },
      { width: 1600, height: 1200, photo: { id: 3 } },
    ],
  }

  test('picks the largest size within the limit', () => {
    expect(pickPhotoSize(photo, 800).id).toBe(2)
  })

  test('handles empty photos', () => {
    expect(pickPhotoSize(undefined, 800)).toBeUndefined()
  })

  test('sorts unsorted sizes and can return the original', () => {
    const shuffled = {
      sizes: [
        { width: 1600, height: 1200, photo: { id: 3 } },
        { width: 100, height: 100, photo: { id: 1 } },
        { width: 800, height: 600, photo: { id: 2 } },
      ],
    }
    expect(pickPhotoSize(shuffled, 800).id).toBe(2)
    expect(pickPhotoSize(shuffled, Number.POSITIVE_INFINITY).id).toBe(3)
  })
})

test('lastMessageInfo uses a thumbnail instead of the [Photo] label', () => {
  const photo = lastMessageInfo({
    '@type': 'messagePhoto',
    caption: { text: 'подпись' },
    photo: { minithumbnail: { data: 'AAA=' } },
  })
  expect(photo.text).toBe('подпись')
  expect(photo.photoUrl).toBe('data:image/jpeg;base64,AAA=')

  const video = lastMessageInfo({
    '@type': 'messageVideo',
    caption: { text: 'ролик' },
    video: { minithumbnail: { data: 'BBB=' } },
  })
  expect(video.text).toBe('ролик')
  expect(video.photoUrl).toBe('data:image/jpeg;base64,BBB=')

  const note = lastMessageInfo({
    '@type': 'messageVideoNote',
    video_note: { minithumbnail: { data: 'CCC=' } },
  })
  expect(note.text).toBe('')
  expect(note.photoUrl).toBe('data:image/jpeg;base64,CCC=')

  expect(lastMessageInfo({ '@type': 'messagePhoto', photo: {} }).text).toBe('')
  expect(lastMessageInfo({ '@type': 'messageText', text: { text: 'привет' } })).toEqual({ text: 'привет' })
})

test('minithumbnailUrl builds a jpeg data URL', () => {
  expect(minithumbnailUrl({ minithumbnail: { data: 'AAA=' } })).toBe('data:image/jpeg;base64,AAA=')
  expect(minithumbnailUrl({})).toBeUndefined()
})

test('formatUserStatus maps common statuses', () => {
  expect(formatUserStatus({ '@type': 'userStatusOnline' })).toBe('в сети')
  expect(formatUserStatus({ '@type': 'userStatusRecently' })).toBe('был(а) недавно')
  expect(formatUserStatus(null)).toBe('')
})

test('historyKey separates chats and topics', () => {
  expect(historyKey(42, null)).toBe('42')
  expect(historyKey(42, 7)).toBe('42:7')
})

describe('formatChatAction', () => {
  test('formats typing and recording actions', () => {
    expect(formatChatAction({ '@type': 'chatActionTyping' })).toBe('печатает…')
    expect(formatChatAction({ '@type': 'chatActionRecordingVoiceNote' })).toBe('записывает голосовое…')
    expect(formatChatAction({ '@type': 'chatActionRecordingVideoNote' })).toBe(
      'записывает видеосообщение…'
    )
  })

  test('returns an empty string for unknown or missing actions', () => {
    expect(formatChatAction(undefined)).toBe('')
    expect(formatChatAction({ '@type': 'chatActionCancel' })).toBe('')
  })
})

describe('gifts', () => {
  const regularGift = {
    '@type': 'gift',
    id: '5992502615223568003',
    star_count: 25,
    sticker: { emoji: '🎁', thumbnail: { file: { id: 10 } } },
  }

  test('isRegularGift accepts only plain regular gifts', () => {
    expect(isRegularGift(regularGift)).toBe(true)
    expect(isRegularGift({ ...regularGift, auction_info: { start_star_count: 1 } })).toBe(false)
    expect(isRegularGift({ ...regularGift, upgrade_star_count: 50 })).toBe(false)
    expect(isRegularGift({ ...regularGift, upgrade_variant_count: 3 })).toBe(false)
    expect(
      isRegularGift({
        ...regularGift,
        overall_limits: { '@type': 'giftPurchaseLimits', total_count: 10000, remaining_count: 0 },
      })
    ).toBe(false)
    expect(isRegularGift(undefined)).toBe(false)
  })

  test('isUpgradedGiftMessage flags NFT / upgraded variants', () => {
    expect(isUpgradedGiftMessage({ '@type': 'messageUpgradedGift' })).toBe(true)
    expect(isUpgradedGiftMessage({ '@type': 'messageRefundedUpgradedGift' })).toBe(true)
    expect(isUpgradedGiftMessage({ '@type': 'messageGift', was_upgraded: true })).toBe(true)
    expect(isUpgradedGiftMessage({ '@type': 'messageGift', is_from_auction: true })).toBe(true)
    expect(isUpgradedGiftMessage({ '@type': 'messageGift', unique_gift_number: 5 })).toBe(true)
    expect(isUpgradedGiftMessage({ '@type': 'messageGift' })).toBe(false)
  })

  test('messageGiftCard unwraps both messageGift shapes', () => {
    expect(messageGiftCard({ '@type': 'messageGift', gift: regularGift })).toBe(regularGift)
    expect(
      messageGiftCard({
        '@type': 'messageGift',
        gift: { '@type': 'sentGiftRegular', gift: regularGift },
      })
    ).toBe(regularGift)
    expect(
      messageGiftCard({ '@type': 'messageGift', gift: regularGift, was_upgraded: true })
    ).toBe(regularGift)
    expect(
      messageGiftCard({ '@type': 'messageUpgradedGift', gift: { title: 'Plush Pepe', number: 42 } })
    ).toEqual({ title: 'Plush Pepe', number: 42 })
    expect(messageGiftCard({ '@type': 'messageText' })).toBeUndefined()
  })

  test('extractText labels regular and upgraded gifts', () => {
    expect(extractText({ '@type': 'messageGift', gift: regularGift })).toBe('🎁 Подарок')
    expect(extractText({ '@type': 'messageUpgradedGift' })).toBe('🎁 Коллекционный подарок')
    expect(extractText({ '@type': 'messageUpgradedGift', gift: { title: 'Plush Pepe', number: 42 } })).toBe('🎁 Plush Pepe #42')
  })
})

describe('telegram utils: extra coverage', () => {
  test('formatUserStatus handles last week, last month and offline timestamps', () => {
    const timeFmt = new Intl.DateTimeFormat('ru-RU', { hour: '2-digit', minute: '2-digit' })
    const dateFmt = new Intl.DateTimeFormat('ru-RU', { day: 'numeric', month: 'long' })
    const now = new Date()
    const todayNoon = new Date(now.getFullYear(), now.getMonth(), now.getDate(), 12).getTime() / 1000
    const yesterdayNoon = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1, 12).getTime() / 1000
    const old = new Date(2020, 0, 5, 10, 30).getTime() / 1000

    expect(formatUserStatus({ '@type': 'userStatusLastWeek' })).toBe('был(а) на этой неделе')
    expect(formatUserStatus({ '@type': 'userStatusLastMonth' })).toBe('был(а) в этом месяце')
    expect(formatUserStatus({ '@type': 'userStatusOffline' })).toBe('был(а) недавно')
    expect(formatUserStatus({ '@type': 'userStatusOffline', was_online: todayNoon })).toBe(
      `был(а) в ${timeFmt.format(new Date(todayNoon * 1000))}`
    )
    expect(formatUserStatus({ '@type': 'userStatusOffline', was_online: yesterdayNoon })).toBe(
      `был(а) вчера в ${timeFmt.format(new Date(yesterdayNoon * 1000))}`
    )
    expect(formatUserStatus({ '@type': 'userStatusOffline', was_online: old })).toBe(
      `был(а) ${dateFmt.format(new Date(old * 1000))} в ${timeFmt.format(new Date(old * 1000))}`
    )
    expect(formatUserStatus({ '@type': 'userStatusEmpty' })).toBe('')
  })

  test('lastMessageInfo previews stickers and GIFs without raw labels', () => {
    expect(lastMessageInfo({ '@type': 'messageSticker', sticker: { emoji: '😺' } })).toEqual({
      text: '😺',
    })
    expect(lastMessageInfo({ '@type': 'messageSticker', sticker: {} })).toEqual({ text: 'Стикер' })
    expect(
      lastMessageInfo({ '@type': 'messageAnimation', caption: { text: 'gif cap' }, animation: {} })
    ).toEqual({ text: 'gif cap' })
    expect(lastMessageInfo({ '@type': 'messageAnimation', animation: {} })).toEqual({ text: 'GIF' })
  })

  test('lastMessageInfo previews stickers and GIFs without raw labels', () => {
    expect(lastMessageInfo({ '@type': 'messageSticker', sticker: { emoji: '😺' } })).toEqual({
      text: '😺',
    })
    expect(lastMessageInfo({ '@type': 'messageSticker', sticker: {} })).toEqual({ text: 'Стикер' })
    expect(
      lastMessageInfo({ '@type': 'messageAnimation', caption: { text: 'gif cap' }, animation: {} })
    ).toEqual({ text: 'gif cap' })
    expect(lastMessageInfo({ '@type': 'messageAnimation', animation: {} })).toEqual({ text: 'GIF' })
  })

  test('lastMessageInfo flattens rich messages', () => {
    const info = lastMessageInfo({
      '@type': 'messageRichMessage',
      message: {
        blocks: [
          { '@type': 'pageBlockParagraph', text: { '@type': 'richTextPlain', text: 'rich ' } },
          { '@type': 'pageBlockParagraph', text: { '@type': 'richTextPlain', text: 'text' } },
        ],
      },
    })
    expect(info).toEqual({ text: 'rich text' })
  })

  test('extractText covers documents, voice captions and refunded gifts', () => {
    expect(
      extractText({ '@type': 'messageDocument', document: { file_name: 'a.pdf' }, caption: { text: 'cap' } })
    ).toBe('a.pdf, cap')
    expect(extractText({ '@type': 'messageDocument', document: { file_name: 'a.pdf' } })).toBe('a.pdf')
    expect(extractText({ '@type': 'messageDocument', caption: { text: 'cap' } })).toBe('cap')
    expect(extractText({ '@type': 'messageDocument' })).toBe('Документ')
    expect(extractText({ '@type': 'messageVoiceNote', caption: { text: 'voice' } })).toBe('voice')
    expect(extractText({ '@type': 'messageRefundedUpgradedGift' })).toBe('🎁 Подарок')
    expect(extractText({ '@type': 'messageVideo' })).toBe('[Video]')
  })

  test('pickPhotoSizeEntry picks the smallest when every size exceeds the limit', () => {
    const photo = {
      sizes: [
        { width: 2000, height: 1000, photo: { id: 2 } },
        { width: 1200, height: 900, photo: { id: 1 } },
        { width: 3000, height: 3000 }, // no photo id -> skipped
      ],
    }
    expect(pickPhotoSizeEntry(photo, 800).photo.id).toBe(1)
    expect(pickPhotoSizeEntry({ sizes: [{ width: 1, height: 1 }] }, 800)).toBeUndefined()
  })

  test('formatChatAction covers upload, choosing and game actions', () => {
    expect(formatChatAction({ '@type': 'chatActionUploadingPhoto' })).toBe('отправляет фото…')
    expect(formatChatAction({ '@type': 'chatActionUploadingDocument' })).toBe('отправляет файл…')
    expect(formatChatAction({ '@type': 'chatActionUploadingVideo' })).toBe('отправляет видео…')
    expect(formatChatAction({ '@type': 'chatActionChoosingSticker' })).toBe('выбирает стикер…')
    expect(formatChatAction({ '@type': 'chatActionChoosingLocation' })).toBe('выбирает геопозицию…')
    expect(formatChatAction({ '@type': 'chatActionChoosingContact' })).toBe('выбирает контакт…')
    expect(formatChatAction({ '@type': 'chatActionStartPlayingGame' })).toBe('играет…')
    expect(formatChatAction({ '@type': 'chatActionWatchingAnimations' })).toBe('смотрит анимацию…')
  })

  test('messageGiftCard rejects unknown shapes and handles sentGiftUpgraded', () => {
    const inner = { id: 1 }
    expect(messageGiftCard({ '@type': 'messageGift' })).toBeUndefined()
    expect(messageGiftCard({ '@type': 'messageGift', gift: { '@type': 'sentGiftUnknown' } })).toBeUndefined()
    expect(
      messageGiftCard({ '@type': 'messageGift', gift: { '@type': 'sentGiftUpgraded', gift: inner } })
    ).toBe(inner)
    expect(messageGiftCard({ '@type': 'messageRefundedUpgradedGift', gift: inner })).toBe(inner)
    expect(messageGiftCard(null)).toBeUndefined()
  })

  test('toTopicId ignores unknown topic types', () => {
    expect(toTopicId({ '@type': 'messageTopicSavedMessages' })).toBeUndefined()
    expect(toTopicId({ '@type': 'messageTopicForum', forum_topic_id: 0 })).toBeUndefined()
  })
})

describe('extractText: special content previews', () => {
  test('uses readable labels instead of raw type names', () => {
    expect(extractText({ '@type': 'messagePoll', poll: { question: { text: 'Вопрос?' } } })).toBe('Вопрос?')
    expect(extractText({ '@type': 'messageLocation', location: {} })).toBe('📍 Геопозиция')
    expect(extractText({ '@type': 'messageVenue', venue: { title: 'Музей' } })).toBe('Музей')
    expect(extractText({ '@type': 'messageContact', contact: { first_name: 'A', last_name: 'B' } })).toBe('A B')
    expect(extractText({ '@type': 'messageInvoice', product_info: { title: 'Товар' } })).toBe('Товар')
    expect(extractText({ '@type': 'messageGame', game: { title: 'Гонки' } })).toBe('Гонки')
    expect(extractText({ '@type': 'messageCall', is_video: true, duration: 12, discard_reason: { '@type': 'callDiscardReasonHungUp' } })).toBe('Видеозвонок')
    expect(extractText({ '@type': 'messageCall', discard_reason: { '@type': 'callDiscardReasonMissed' } })).toBe('Пропущенный звонок')
  })
})
