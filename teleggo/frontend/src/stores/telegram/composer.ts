import type { Ref } from 'vue'
import { TeleggoService } from '../../../bindings/teleggo'
import { tdlib } from '../../tdlib/api'
import { documentMessageContent, voiceNoteMessageContent } from '../../utils/telegram'
import type { MessageItem, ReactionItem } from './types'

interface ComposerDeps {
  activeChatId: Ref<number | null>
  activeTopicId: Ref<number | null>
  replyingTo: Ref<MessageItem | null>
  findMessage: (chatId: number, messageId: number) => MessageItem | undefined
  notifyError: (msg: string) => void
  errorMessage: (e: unknown) => string
}

export function createComposerController(deps: ComposerDeps) {
  const { activeChatId, activeTopicId, replyingTo, findMessage, notifyError, errorMessage } = deps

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
      await TeleggoService.SendPhoto(
        activeChatId.value,
        filePath.trim(),
        caption,
        activeTopicId.value ?? 0
      )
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

  async function toggleReaction(chatId: number, messageId: number, emoji: string) {
    const msg = findMessage(chatId, messageId)
    const snapshot = msg?.reactions
      ? (JSON.parse(JSON.stringify(msg.reactions)) as ReactionItem[])
      : undefined
    const existing = msg?.reactions?.find((r) => r.emoji === emoji)
    const chosen = existing?.isChosen
    if (msg) {
      // Messages are shallow-reactive: always assign a new array instead of
      // mutating reaction objects in place.
      const list = msg.reactions ?? []
      if (chosen && existing) {
        msg.reactions = list
          .map((r) => (r.emoji === emoji ? { ...r, count: Math.max(0, r.count - 1), isChosen: false } : r))
          .filter((r) => r.count > 0)
      } else if (existing) {
        msg.reactions = list.map((r) =>
          r.emoji === emoji ? { ...r, count: r.count + 1, isChosen: true } : r
        )
      } else {
        msg.reactions = [...list, { emoji, count: 1, isChosen: true }]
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

  return {
    sendMessage,
    editMessage,
    forwardMessage,
    sendPhoto,
    sendDocument,
    sendVoiceNote,
    toggleReaction,
  }
}
