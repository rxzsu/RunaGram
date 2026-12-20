import { formatChatAction, lastMessageInfo } from '../../utils/telegram'
import { chatListKind } from './directory'

// Chat metadata, list membership, typing and ordering updates. These are the
// highest-frequency TDLib events; keeping them out of the main store switch
// makes the message handling path readable.
export function handleChatUpdate(u: any, ctx: any): boolean {
  const t = u['@type']
  switch (t) {
    case 'updateChatReadOutbox': {
      const chat = ctx.chats.value[u.chat_id]
      if (chat) chat.lastReadOutboxMessageId = u.last_read_outbox_message_id || 0
      return true
    }
    case 'updateChatNotificationSettings': {
      const chat = ctx.chats.value[u.chat_id]
      if (chat && u.notification_settings) {
        chat.isMuted = (u.notification_settings.mute_for || 0) > 0
        ctx.chatNotifSettings.set(u.chat_id, u.notification_settings)
      }
      return true
    }
    case 'updateChatIsMarkedAsUnread': {
      const chat = ctx.chats.value[u.chat_id]
      if (chat) chat.isMarkedAsUnread = !!u.is_marked_as_unread
      return true
    }
    case 'updateChatAction': {
      const chatId = u.chat_id
      const text = u.action?.['@type'] === 'chatActionCancel' ? '' : formatChatAction(u.action)
      const timer = ctx.typingTimers.get(chatId)
      if (timer) {
        clearTimeout(timer)
        ctx.typingTimers.delete(chatId)
      }
      if (!text) {
        delete ctx.typingChats.value[chatId]
        return true
      }
      ctx.typingChats.value[chatId] = text
      ctx.typingTimers.set(
        chatId,
        setTimeout(() => {
          delete ctx.typingChats.value[chatId]
          ctx.typingTimers.delete(chatId)
        }, 6000)
      )
      return true
    }
    case 'chatMember': {
      const chatId = ctx.getChannelCheck()
      if (chatId === null) return true
      ctx.clearChannelCheck()
      const status = u.status?.['@type']
      const canPost =
        status === 'chatMemberStatusCreator' ||
        (status === 'chatMemberStatusAdministrator' && !!u.status?.rights?.can_post_messages)
      const chat = ctx.chats.value[chatId]
      if (chat) chat.canSendMessages = canPost
      return true
    }
    case 'updateNewChat': {
      if (!u.chat) return true
      ctx.applyChat(u.chat)
      return true
    }
    case 'updateChatPosition': {
      if (!u.chat_id || !u.position) return true
      // Positions carry ordering only. Membership is owned by added/removed.
      if (ctx.applyChatPositions(u.chat_id, [u.position])) ctx.refreshChatListState(u.chat_id)
      return true
    }
    case 'updateChatAddedToList': {
      if (!u.chat_id) return true
      const kind = chatListKind(u.chat_list)
      if (kind === 'main') {
        ctx.mainMembers.add(u.chat_id)
        ctx.archiveMembers.delete(u.chat_id)
        ctx.archivePositions.delete(u.chat_id)
      } else if (kind === 'archive') {
        ctx.archiveMembers.add(u.chat_id)
        ctx.mainMembers.delete(u.chat_id)
        ctx.mainPositions.delete(u.chat_id)
      } else {
        ctx.setMembership(u.chat_id, u.chat_list, true)
        return true
      }
      ctx.refreshChatListState(u.chat_id)
      return true
    }
    case 'updateChatRemovedFromList': {
      if (!u.chat_id) return true
      const kind = chatListKind(u.chat_list)
      if (kind === 'main') {
        ctx.mainMembers.delete(u.chat_id)
        ctx.mainPositions.delete(u.chat_id)
      } else if (kind === 'archive') {
        ctx.archiveMembers.delete(u.chat_id)
        ctx.archivePositions.delete(u.chat_id)
      } else {
        ctx.setMembership(u.chat_id, u.chat_list, false)
        return true
      }
      ctx.refreshChatListState(u.chat_id)
      return true
    }
    case 'updateChatTitle': {
      const chat = ctx.chats.value[u.chat_id]
      if (chat && typeof u.title === 'string') chat.title = u.title || 'Без названия'
      return true
    }
    case 'updateChatReadInbox': {
      const chat = ctx.chats.value[u.chat_id]
      if (chat) chat.unreadCount = u.unread_count || 0
      return true
    }
    case 'updateChatPhoto': {
      const chat = ctx.chats.value[u.chat_id]
      if (chat && u.photo?.small) {
        chat.photoFileId = u.photo.small.id
        chat.avatarUrl = undefined
        ctx.chatAvatarFiles.set(u.chat_id, u.photo.small)
        ctx.ensureChatAvatar(u.chat_id)
      }
      return true
    }
    case 'updateChatLastMessage': {
      const chat = ctx.chats.value[u.chat_id]
      if (chat) {
        const preview = lastMessageInfo(u.last_message?.content)
        chat.lastMessage = preview.text
        chat.lastMessageDate = u.last_message?.date || chat.lastMessageDate
        chat.lastMessageId = u.last_message?.id || chat.lastMessageId
        chat.lastMessageOutgoing =
          typeof u.last_message?.is_outgoing === 'boolean'
            ? u.last_message.is_outgoing
            : chat.lastMessageOutgoing
        chat.lastMessagePhotoUrl = preview.photoUrl
      }
      // Positions here are ordering only; list membership is unchanged.
      if (ctx.applyChatPositions(u.chat_id, u.positions)) ctx.refreshChatListState(u.chat_id)
      return true
    }
    case 'supergroup':
    case 'updateSupergroup': {
      const sg = u.supergroup || u
      const sgId = sg?.id
      const count = typeof sg?.member_count === 'number' ? sg.member_count : 0
      if (sgId && count > 0) {
        for (const c of Object.values(ctx.chats.value) as any[]) {
          if (c.supergroupId === sgId) c.memberCount = count
        }
      }
      return true
    }
    case 'supergroupFullInfo': {
      const extra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
      if (extra.startsWith('sgfull:')) {
        const chatId = Number(extra.slice(7))
        const count = typeof u.member_count === 'number' ? u.member_count : 0
        if (chatId && count > 0 && ctx.chats.value[chatId]) {
          ctx.chats.value[chatId].memberCount = count
        }
      }
      return true
    }
    default:
      return false
  }
}
