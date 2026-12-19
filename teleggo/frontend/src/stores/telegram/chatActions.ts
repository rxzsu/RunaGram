import type { Ref } from 'vue'
import { tdlib } from '../../tdlib/api'
import type { ChatItem, MessageItem } from './types'

interface ChatActionsDeps {
  chats: Ref<Record<number, ChatItem>>
  messages: Ref<Record<number, MessageItem[]>>
  pinnedMessages: Ref<Record<number, MessageItem | null>>
  allPinnedMessages: Ref<Record<number, MessageItem[]>>
  pinnedMessagesLoading: Ref<Record<number, boolean>>
  pinnedMessagesError: Ref<Record<number, string>>
  activeChatId: Ref<number | null>
  activeForumChatId: Ref<number | null>
  mainMembers: Set<number>
  archiveMembers: Set<number>
  mainPositions: Map<number, { order: string; isPinned: boolean }>
  archivePositions: Map<number, { order: string; isPinned: boolean }>
  chatAvatarFiles: Map<number, any>
  chatNotifSettings: Map<number, any>
  refreshChatListState: (chatId: number) => void
  clearChatPinnedState: (chatId: number) => void
  // Invalidates readers of the shallow `messages` record after structural edits.
  touchMessages?: () => void
  notifyError: (msg: string) => void
  errorMessage: (e: unknown) => string
}

export function createChatActionsController(deps: ChatActionsDeps) {
  const {
    chats,
    messages,
    pinnedMessages,
    allPinnedMessages,
    pinnedMessagesLoading,
    pinnedMessagesError,
    activeChatId,
    activeForumChatId,
    mainMembers,
    archiveMembers,
    mainPositions,
    archivePositions,
    chatAvatarFiles,
    chatNotifSettings,
    refreshChatListState,
    clearChatPinnedState,
    touchMessages,
    notifyError,
    errorMessage,
  } = deps

  async function toggleMute(chatId: number) {
    const chat = chats.value[chatId]
    if (!chat) return
    const nextMuted = !chat.isMuted
    chat.isMuted = nextMuted
    const stored = chatNotifSettings.get(chatId)
    const defaults = {
      '@type': 'chatNotificationSettings',
      use_default_mute_for: false,
      mute_for: nextMuted ? 2147483647 : 0,
      use_default_sound: true,
      sound_id: '0',
      use_default_show_preview: true,
      show_preview: true,
      use_default_mute_stories: true,
      mute_stories: false,
      use_default_story_sound: true,
      story_sound_id: '0',
      use_default_show_story_poster: true,
      show_story_poster: true,
      use_default_disable_pinned_message_notifications: true,
      disable_pinned_message_notifications: false,
      use_default_disable_mention_notifications: true,
      disable_mention_notifications: false,
    }
    // TDLib expects the complete settings object, so merge the last known
    // server-side values and only override the mute fields.
    const settings = {
      ...defaults,
      ...(stored || {}),
      '@type': 'chatNotificationSettings',
      use_default_mute_for: false,
      mute_for: nextMuted ? 2147483647 : 0,
    }
    try {
      await tdlib.setChatNotificationSettings({
        chat_id: chatId,
        notification_settings: settings,
      })
    } catch (e) {
      chat.isMuted = !nextMuted
      notifyError(errorMessage(e))
    }
  }

  async function toggleChatPin(chatId: number) {
    const chat = chats.value[chatId]
    if (!chat) return
    const nextPinned = !chat.isPinned
    const archive = chat.inArchiveList
    const positions = archive ? archivePositions : mainPositions
    const previousPos = positions.get(chatId)
    chat.isPinned = nextPinned
    positions.set(chatId, { order: previousPos?.order || chat.order || '0', isPinned: nextPinned })
    try {
      await tdlib.toggleChatIsPinned({
        chat_list: { '@type': archive ? 'chatListArchive' : 'chatListMain' },
        chat_id: chatId,
        is_pinned: nextPinned,
      })
    } catch (e) {
      chat.isPinned = !nextPinned
      if (previousPos) positions.set(chatId, previousPos)
      else positions.delete(chatId)
      notifyError(errorMessage(e))
    }
  }

  async function toggleChatUnread(chatId: number) {
    const chat = chats.value[chatId]
    if (!chat) return
    const next = !chat.isMarkedAsUnread
    chat.isMarkedAsUnread = next
    try {
      await tdlib.toggleChatIsMarkedAsUnread({
        chat_id: chatId,
        is_marked_as_unread: next,
      })
    } catch (e) {
      chat.isMarkedAsUnread = !next
      notifyError(errorMessage(e))
    }
  }

  function removeChatLocally(chatId: number) {
    mainMembers.delete(chatId)
    archiveMembers.delete(chatId)
    mainPositions.delete(chatId)
    archivePositions.delete(chatId)
    chatAvatarFiles.delete(chatId)
    chatNotifSettings.delete(chatId)
    delete chats.value[chatId]
    delete messages.value[chatId]
    touchMessages?.()
    delete pinnedMessages.value[chatId]
    delete allPinnedMessages.value[chatId]
    delete pinnedMessagesLoading.value[chatId]
    delete pinnedMessagesError.value[chatId]
    clearChatPinnedState(chatId)
    if (activeChatId.value === chatId) activeChatId.value = null
    if (activeForumChatId.value === chatId) activeForumChatId.value = null
  }

  async function deleteChat(chatId: number) {
    const chat = chats.value[chatId]
    if (!chat) return
    // Remove locally right away so the row disappears without waiting for
    // TDLib's list updates; the request below makes it permanent.
    removeChatLocally(chatId)
    try {
      if (chat.canBeDeletedForAllUsers) {
        await tdlib.deleteChat({ chat_id: chatId })
      } else {
        await tdlib.deleteChatHistory({
          chat_id: chatId,
          remove_from_chat_list: true,
          revoke: false,
        })
      }
    } catch (e) {
      notifyError(errorMessage(e))
    }
  }

  function applyArchiveState(chatId: number, archived: boolean) {
    const chat = chats.value[chatId]
    if (!chat) return
    if (archived) {
      mainMembers.delete(chatId)
      mainPositions.delete(chatId)
      archiveMembers.add(chatId)
      if (!archivePositions.has(chatId)) {
        archivePositions.set(chatId, { order: chat.order || '0', isPinned: false })
      }
    } else {
      archiveMembers.delete(chatId)
      archivePositions.delete(chatId)
      mainMembers.add(chatId)
      if (!mainPositions.has(chatId)) {
        mainPositions.set(chatId, { order: chat.order || '0', isPinned: false })
      }
    }
    refreshChatListState(chatId)
  }

  async function toggleArchive(chatId: number) {
    const chat = chats.value[chatId]
    if (!chat) return
    const previous = {
      inArchive: archiveMembers.has(chatId),
      inMain: mainMembers.has(chatId),
      archivePos: archivePositions.get(chatId),
      mainPos: mainPositions.get(chatId),
      order: chat.order,
    }
    const targetArchive = !chat.inArchiveList
    applyArchiveState(chatId, targetArchive)
    try {
      await tdlib.addChatToList({
        chat_id: chatId,
        chat_list: { '@type': targetArchive ? 'chatListArchive' : 'chatListMain' },
      })
    } catch (e) {
      mainMembers.delete(chatId)
      archiveMembers.delete(chatId)
      if (previous.inMain) mainMembers.add(chatId)
      if (previous.inArchive) archiveMembers.add(chatId)
      if (previous.mainPos) mainPositions.set(chatId, previous.mainPos)
      else mainPositions.delete(chatId)
      if (previous.archivePos) archivePositions.set(chatId, previous.archivePos)
      else archivePositions.delete(chatId)
      refreshChatListState(chatId)
      chat.order = previous.order
      notifyError(errorMessage(e))
    }
  }

  async function deleteMessage(chatId: number, messageId: number) {
    try {
      await tdlib.deleteMessages({ chat_id: chatId, message_ids: [messageId], revoke: true })
      // Remove immediately instead of waiting for updateDeleteMessages; this
      // avoids deleted messages lingering in the list if the update is late.
      const list = messages.value[chatId]
      if (list) {
        messages.value[chatId] = list.filter((m) => m.id !== messageId)
        touchMessages?.()
      }
      if (pinnedMessages.value[chatId]?.id === messageId) {
        pinnedMessages.value[chatId] = null
      }
      const pinnedList = allPinnedMessages.value[chatId]
      if (pinnedList?.some((item) => item.id === messageId)) {
        allPinnedMessages.value[chatId] = pinnedList.filter((item) => item.id !== messageId)
      }
    } catch (e) {
      notifyError(errorMessage(e))
    }
  }

  return {
    toggleMute,
    toggleChatPin,
    toggleChatUnread,
    removeChatLocally,
    deleteChat,
    toggleArchive,
    deleteMessage,
  }
}
