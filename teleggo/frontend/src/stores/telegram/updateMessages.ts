import { tdlib } from '../../tdlib/api'
import { useSettingsStore } from '../settings'
import { formatTextHtml, renderRichBlocks, richMessagePlainText } from '../../utils/richtext'
import { lastMessageInfo, parseReactions, toTopicId } from '../../utils/telegram'
import { historyKey } from '../../utils/telegram'

// Message CRUD, content edits, reactions, pins, forum topics and history/search
// responses. Extracted from the main store switch; all state comes from ctx.
export function handleMessageUpdate(u: any, ctx: any): boolean {
  const t = u['@type']
  switch (t) {
    case 'updateMessageIsPinned': {
      const msg = ctx.findMessage(u.chat_id, u.message_id)
      if (msg) msg.isPinned = !!u.is_pinned
      if (u.is_pinned && msg) {
        ctx.pinnedMessages.value[u.chat_id] = msg
      } else if (ctx.pinnedMessages.value[u.chat_id]?.id === u.message_id) {
        ctx.pinnedMessages.value[u.chat_id] = null
        ctx.refreshChatPinned(u.chat_id)
      }
      const cachedList = ctx.allPinnedMessages.value[u.chat_id]
      if (cachedList) {
        if (u.is_pinned) {
          const pinnedItem = msg ?? cachedList.find((item: any) => item.id === u.message_id)
          if (pinnedItem && !cachedList.some((item: any) => item.id === pinnedItem.id)) {
            ctx.allPinnedMessages.value[u.chat_id] = [pinnedItem, ...cachedList]
          }
        } else {
          ctx.allPinnedMessages.value[u.chat_id] = cachedList.filter((item: any) => item.id !== u.message_id)
        }
      }
      return true
    }
    case 'updateMessageContent': {
      const msg = ctx.findMessage(u.chat_id, u.message_id)
      if (msg) ctx.applyMessageContent(msg, u.new_content)
      return true
    }
    case 'updateMessageText': {
      const msg = ctx.findMessage(u.chat_id, u.message_id)
      if (msg) {
        msg.text = u.new_text?.text || ''
        msg.html = formatTextHtml(msg.text, u.new_text?.entities)
        ctx.registerCustomEmojis(msg.html)
      }
      return true
    }
    case 'updateMessageInteractionInfo': {
      const msg = ctx.findMessage(u.chat_id, u.message_id)
      if (msg) msg.reactions = parseReactions(u.interaction_info?.reactions?.reactions)
      return true
    }
    case 'updateDeleteMessages': {
      const list = ctx.messages.value[u.chat_id]
      if (list && Array.isArray(u.message_ids)) {
        const del = new Set<number>(u.message_ids)
        ctx.setChatMessages(u.chat_id, list.filter((m: any) => !del.has(m.id)))
        if (del.has(ctx.pinnedMessages.value[u.chat_id]?.id ?? -1)) {
          ctx.pinnedMessages.value[u.chat_id] = null
        }
        const pinnedList = ctx.allPinnedMessages.value[u.chat_id]
        if (pinnedList?.some((item: any) => del.has(item.id))) {
          ctx.allPinnedMessages.value[u.chat_id] = pinnedList.filter((item: any) => !del.has(item.id))
        }
      }
      return true
    }
    case 'forumTopics': {
      const fId = ctx.activeForumChatId.value
      if (!fId || !Array.isArray(u.topics)) return true
      ctx.topics.value[fId] = u.topics.map((topic: any) => ({
        id: topic.info?.forum_topic_id || 0,
        name: topic.info?.name || 'General',
        unreadCount: topic.unread_count || 0,
        isPinned: !!topic.is_pinned,
        ...lastMessageInfo(topic.last_message?.content),
        order: String(topic.order ?? 0),
        lastReadOutboxMessageId: topic.last_read_outbox_message_id || 0,
      }))
      return true
    }
    case 'updateForumTopic': {
      const list = ctx.topics.value[u.chat_id]
      const topic = list?.find((item: any) => item.id === u.forum_topic_id)
      if (topic) {
        topic.isPinned = !!u.is_pinned
        topic.lastReadOutboxMessageId = u.last_read_outbox_message_id || 0
      }
      return true
    }
    case 'updateNewMessage': {
      const m = u.message
      if (!m) return true
      let item: any
      try {
        item = ctx.mapMessage(m)
      } catch (e) {
        console.error('[mapMessage]', e, m)
        return true
      }
      const list = ctx.messages.value[m.chat_id] ?? []
      if (!list.some((x: any) => x.id === m.id)) {
        ctx.setChatMessages(m.chat_id, [...list, item])
      }
      if (item.isPinned) {
        ctx.pinnedMessages.value[m.chat_id] = item
        const cachedPinned = ctx.allPinnedMessages.value[m.chat_id]
        if (cachedPinned && !cachedPinned.some((x: any) => x.id === item.id)) {
          ctx.allPinnedMessages.value[m.chat_id] = [item, ...cachedPinned]
        }
      }
      if (!m.is_outgoing && ctx.isMessageInActiveView(item)) {
        void tdlib.viewMessages({ chat_id: m.chat_id, message_ids: [m.id], force_read: true })
      } else if (
        !m.is_outgoing &&
        ctx.authState.value === 'ready' &&
        m.chat_id !== ctx.activeChatId.value &&
        (m.date || 0) >= ctx.sessionStartSec &&
        typeof Notification !== 'undefined' &&
        Notification.permission === 'granted'
      ) {
        try {
          const settings = useSettingsStore()
          const enabled = !!settings.state.notificationsEnabled
          const hidePreview = !!settings.state.hidePreview
          const chat = ctx.chats.value[m.chat_id]
          if (enabled && chat && !chat.isMuted) {
            const body = hidePreview
              ? 'Новое сообщение'
              : item.text ||
                (item.isVoiceNote ? 'Голосовое сообщение' : item.isSticker ? 'Стикер' : item.isAnimation ? 'GIF' : item.isVideo ? 'Видео' : item.photoUrl ? 'Фото' : item.audioTrack ? `${item.audioTrack.performer} – ${item.audioTrack.title}` : 'Новое сообщение')
            const notification = new Notification(chat.title, { body, tag: `teleggo-${m.chat_id}` })
            notification.onclick = () => {
              window.focus()
              void ctx.selectChat(m.chat_id)
              notification.close()
            }
          }
        } catch {
          // ignore notification errors
        }
      }
      return true
    }
    case 'richMessage': {
      const target = ctx.getFullRichTarget()
      if (!target) return true
      const msg = ctx.findMessage(target.chatId, target.messageId)
      if (msg) {
        msg.text = richMessagePlainText(u)
        msg.html = renderRichBlocks(u.blocks)
        ctx.registerCustomEmojis(msg.html)
      }
      ctx.clearFullRichTarget()
      return true
    }
    case 'foundMessages': {
      const extra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
      if (extra.startsWith('globalsearch:')) ctx.applyGlobalSearchResponse(extra, u)
      return true
    }
    case 'messageCount': {
      const extra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
      if (extra.startsWith('msgcount:')) {
        const key = extra.slice(9)
        if (key) ctx.chatMessageCounts.value[key] = Number(u.message_count) || 0
      }
      return true
    }
    case 'message': {
      const extra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
      if (extra.startsWith('pinned:') && u.chat_id) {
        try {
          ctx.pinnedMessages.value[u.chat_id] = ctx.mapMessage(u)
        } catch {
          ctx.pinnedMessages.value[u.chat_id] = null
        }
      } else if (extra.startsWith('reply:')) {
        const key = extra.slice(6)
        try {
          ctx.replyPreviews.value[key] = ctx.mapMessage(u)
        } catch {
          // ignore unmappable reply
        }
      }
      return true
    }
    case 'foundChatMessages': {
      const extra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
      if (extra.startsWith('search:')) ctx.applySearchResponse(extra, u)
      else ctx.handlePinnedListResponse(extra, u)
      return true
    }
    case 'messages': {
      const arr = u.messages as any[] | undefined
      const extra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
      if (extra.startsWith('jump:')) {
        ctx.handleJumpMessages(extra, arr)
        return true
      }
      if (!arr || arr.length === 0) {
        const key = extra.startsWith('history:') ? extra.slice(8) : ctx.pendingHistory.shift()
        if (key) {
          ctx.historyLoaded.add(key)
          ctx.historyExhausted.add(key)
          ctx.setHistoryLoading(key, false)
          ctx.historyRequestLimit.delete(key)
          const index = ctx.pendingHistory.indexOf(key)
          if (index >= 0) ctx.pendingHistory.splice(index, 1)
        }
        return true
      }
      const chatId = arr[0].chat_id
      const rawTopicId = arr[0].topic_id ? toTopicId(arr[0].topic_id) ?? null : null
      const key = extra.startsWith('history:') ? extra.slice(8) : historyKey(chatId, rawTopicId)
      ctx.historyRequestLimit.delete(key)
      ctx.historyLoaded.add(key)
      ctx.setHistoryLoading(key, false)
      const pendingIndex = ctx.pendingHistory.indexOf(key)
      if (pendingIndex >= 0) ctx.pendingHistory.splice(pendingIndex, 1)

      const mapped = arr
        .filter((m: any) => !!m)
        .map((m: any) => {
          try {
            return ctx.mapMessage(m)
          } catch (e) {
            console.error('[mapMessage]', e, m)
            return null
          }
        })
        .filter((m: any) => m !== null)
      if (mapped.length === 0) return true

      const existing = ctx.messages.value[chatId] ?? []
      const seen = new Set(existing.map((x: any) => x.id))
      const incoming = mapped.filter((m: any) => !seen.has(m.id)).reverse()
      const next = [...incoming, ...existing]
      ctx.setChatMessages(chatId, next)
      const foundPinned = next.find((m: any) => m.isPinned)
      if (foundPinned) ctx.pinnedMessages.value[chatId] = foundPinned

      const visible = mapped.filter((m: any) => ctx.isMessageInActiveView(m))
      if (visible.length > 0) {
        void tdlib.viewMessages({
          chat_id: chatId,
          message_ids: visible.map((m: any) => m.id),
          force_read: true,
        })
      }
      return true
    }
    default:
      return false
  }
}
