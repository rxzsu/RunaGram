import { beforeEach, describe, expect, mock, test } from 'bun:test'
import { ref } from 'vue'

const calls: any[] = []
let failing: string | null = null

mock.module('../../../bindings/teleggo', () => ({
  TeleggoService: {
    SendPhoto: async (...args: any[]) => {
      if (failing === 'SendPhoto') throw new Error('photo failed')
      calls.push({ '@type': 'SendPhoto', args })
    },
  },
}))

mock.module('../../tdlib/api', () => ({
  tdlib: new Proxy(
    {},
    {
      get: (_target, prop: string) => async (params: any) => {
        if (failing === prop) throw new Error(`${prop} failed`)
        calls.push({ '@type': prop, ...(params ?? {}) })
        return undefined
      },
    }
  ),
}))

import { createComposerController } from './composer'
import type { MessageItem } from './types'

function makeController(overrides: {
  activeChatId?: number | null
  activeTopicId?: number | null
  replyingTo?: MessageItem | null
  message?: MessageItem
} = {}) {
  const activeChatId = ref<number | null>(
    overrides.activeChatId === undefined ? 10 : overrides.activeChatId
  )
  const activeTopicId = ref<number | null>(overrides.activeTopicId ?? null)
  const replyingTo = ref<MessageItem | null>(overrides.replyingTo ?? null)
  const errors: string[] = []
  const ctrl = createComposerController({
    activeChatId,
    activeTopicId,
    replyingTo,
    findMessage: () => overrides.message,
    notifyError: (msg) => errors.push(msg),
    errorMessage: (e) => (e instanceof Error ? e.message : String(e)),
  })
  return { ctrl, activeChatId, activeTopicId, replyingTo, errors }
}

beforeEach(() => {
  calls.length = 0
  failing = null
})

describe('composer: sendMessage', () => {
  test('ignores missing chat and blank text', async () => {
    const noChat = makeController({ activeChatId: null })
    await noChat.ctrl.sendMessage('hello')
    const blank = makeController()
    await blank.ctrl.sendMessage('   ')
    expect(calls).toEqual([])
  })

  test('sends plain text without topic or reply fields', async () => {
    const { ctrl } = makeController()
    await ctrl.sendMessage('hello')
    expect(calls).toEqual([
      {
        '@type': 'sendMessage',
        chat_id: 10,
        input_message_content: {
          '@type': 'inputMessageText',
          text: { '@type': 'formattedText', text: 'hello' },
        },
      },
    ])
  })

  test('includes forum topic and reply reference and clears replyingTo', async () => {
    const reply = { id: 77 } as MessageItem
    const { ctrl, replyingTo } = makeController({
      activeTopicId: 5,
      replyingTo: reply,
    })
    await ctrl.sendMessage('answer')
    expect(replyingTo.value).toBeNull()
    expect(calls[0]).toMatchObject({
      '@type': 'sendMessage',
      chat_id: 10,
      topic_id: { '@type': 'messageTopicForum', forum_topic_id: 5 },
      reply_to: { '@type': 'inputMessageReplyToMessage', message_id: 77 },
    })
  })

  test('reports TDLib errors', async () => {
    failing = 'sendMessage'
    const { ctrl, errors } = makeController()
    await ctrl.sendMessage('boom')
    expect(errors).toEqual(['sendMessage failed'])
  })
})

describe('composer: editMessage', () => {
  test('sends editMessageText for the active chat', async () => {
    const { ctrl } = makeController()
    await ctrl.editMessage(33, 'fixed')
    expect(calls).toEqual([
      {
        '@type': 'editMessageText',
        chat_id: 10,
        message_id: 33,
        input_message_content: {
          '@type': 'inputMessageText',
          text: { '@type': 'formattedText', text: 'fixed' },
        },
      },
    ])
  })

  test('ignores blank edits and reports failures', async () => {
    const { ctrl, errors } = makeController()
    await ctrl.editMessage(1, '')
    expect(calls).toEqual([])
    failing = 'editMessageText'
    await ctrl.editMessage(1, 'text')
    expect(errors).toEqual(['editMessageText failed'])
  })
})

describe('composer: forwarding and attachments', () => {
  test('forwardMessage sends a single non-copy message', async () => {
    const { ctrl } = makeController()
    await ctrl.forwardMessage(1, 2, 3)
    expect(calls).toEqual([
      {
        '@type': 'forwardMessages',
        chat_id: 3,
        from_chat_id: 1,
        message_ids: [2],
        options: {},
        send_copy: false,
        remove_caption: false,
      },
    ])
  })

  test('sendPhoto delegates to Go with topic id or zero', async () => {
    const plain = makeController()
    await plain.ctrl.sendPhoto(' C:\\tmp\\a.png ', 'cap')
    expect(calls[0]).toEqual({ '@type': 'SendPhoto', args: [10, 'C:\\tmp\\a.png', 'cap', 0] })

    const topic = makeController({ activeTopicId: 9 })
    await topic.ctrl.sendPhoto('C:\\tmp\\b.png')
    expect(calls[1]).toEqual({ '@type': 'SendPhoto', args: [10, 'C:\\tmp\\b.png', '', 9] })
  })

  test('sendPhoto skips blank paths and reports errors', async () => {
    const { ctrl, errors } = makeController()
    await ctrl.sendPhoto('  ')
    expect(calls).toEqual([])
    failing = 'SendPhoto'
    await ctrl.sendPhoto('C:\\tmp\\a.png')
    expect(errors).toEqual(['photo failed'])
  })

  test('sendDocument wraps inputDocument and passes topic', async () => {
    const { ctrl } = makeController({ activeTopicId: 4 })
    await ctrl.sendDocument('C:\\tmp\\doc.pdf', 'read me')
    expect(calls[0]).toMatchObject({
      '@type': 'sendMessage',
      chat_id: 10,
      topic_id: { '@type': 'messageTopicForum', forum_topic_id: 4 },
      input_message_content: {
        '@type': 'inputMessageDocument',
        document: {
          '@type': 'inputDocument',
          document: { '@type': 'inputFileLocal', path: 'C:\\tmp\\doc.pdf' },
        },
        caption: { '@type': 'formattedText', text: 'read me' },
      },
    })
  })

  test('sendVoiceNote wraps inputVoiceNote with duration', async () => {
    const { ctrl } = makeController()
    await ctrl.sendVoiceNote(55, 'C:\\tmp\\voice.ogg', 12)
    expect(calls[0]).toEqual({
      '@type': 'sendMessage',
      chat_id: 55,
      input_message_content: {
        '@type': 'inputMessageVoiceNote',
        voice_note: {
          '@type': 'inputVoiceNote',
          voice_note: { '@type': 'inputFileLocal', path: 'C:\\tmp\\voice.ogg' },
          duration: 12,
          waveform: '',
        },
      },
    })
  })
})

describe('composer: toggleReaction', () => {
  function reactionMessage(reactions?: MessageItem['reactions']): MessageItem {
    return { id: 1, chatId: 10, isOutgoing: false, text: '', date: 0, reactions }
  }

  test('adds a new reaction optimistically', async () => {
    const message = reactionMessage()
    const { ctrl } = makeController({ message })
    await ctrl.toggleReaction(10, 1, '🔥')
    expect(message.reactions).toEqual([{ emoji: '🔥', count: 1, isChosen: true }])
    expect(calls[0]).toEqual({
      '@type': 'addMessageReaction',
      chat_id: 10,
      message_id: 1,
      reaction_type: { '@type': 'reactionTypeEmoji', emoji: '🔥' },
      is_big: false,
    })
  })

  test('increments an existing reaction that was not chosen', async () => {
    const message = reactionMessage([{ emoji: '🔥', count: 2, isChosen: false }])
    const { ctrl } = makeController({ message })
    await ctrl.toggleReaction(10, 1, '🔥')
    expect(message.reactions).toEqual([{ emoji: '🔥', count: 3, isChosen: true }])
    expect(calls[0]['@type']).toBe('addMessageReaction')
  })

  test('removes a chosen reaction and drops zero-count entries', async () => {
    const message = reactionMessage([
      { emoji: '🔥', count: 1, isChosen: true },
      { emoji: '👍', count: 2, isChosen: false },
    ])
    const { ctrl } = makeController({ message })
    await ctrl.toggleReaction(10, 1, '🔥')
    expect(message.reactions).toEqual([{ emoji: '👍', count: 2, isChosen: false }])
    expect(calls[0]).toEqual({
      '@type': 'removeMessageReaction',
      chat_id: 10,
      message_id: 1,
      reaction_type: { '@type': 'reactionTypeEmoji', emoji: '🔥' },
    })
  })

  test('rolls back the optimistic change when TDLib fails', async () => {
    const message = reactionMessage([{ emoji: '👍', count: 2, isChosen: false }])
    const { ctrl, errors } = makeController({ message })
    failing = 'addMessageReaction'
    await ctrl.toggleReaction(10, 1, '🔥')
    expect(message.reactions).toEqual([{ emoji: '👍', count: 2, isChosen: false }])
    expect(errors).toEqual(['addMessageReaction failed'])
  })

  test('still sends the request when the message is not in the loaded list', async () => {
    const { ctrl } = makeController({ message: undefined })
    await ctrl.toggleReaction(10, 1, '🔥')
    expect(calls[0]['@type']).toBe('addMessageReaction')
  })
})
