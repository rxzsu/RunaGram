import { beforeEach, describe, expect, mock, test } from 'bun:test'
import { ref } from 'vue'

const calls: any[] = []
let failing: string | null = null

mock.module('../../../bindings/teleggo', () => ({
  TeleggoService: {},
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

import { createChatActionsController } from './chatActions'
import type { ChatItem, MessageItem } from './types'

function chat(id: number, extra: Partial<ChatItem> = {}): ChatItem {
  return {
    id,
    title: `Chat ${id}`,
    unreadCount: 0,
    order: '10',
    isPinned: false,
    isPrivate: false,
    isBot: false,
    isArchived: false,
    inMainList: true,
    inArchiveList: false,
    isMarkedAsUnread: false,
    canBeDeletedForAllUsers: false,
    isForum: false,
    isChannel: false,
    canSendMessages: true,
    isMuted: false,
    lastReadOutboxMessageId: 0,
    isDirectoryOnly: false,
    ...extra,
  }
}

function makeController(initial: { chats?: Record<number, ChatItem>; messages?: Record<number, MessageItem[]> } = {}) {
  const chats = ref<Record<number, ChatItem>>(initial.chats ?? {})
  const messages = ref<Record<number, MessageItem[]>>(initial.messages ?? {})
  const pinnedMessages = ref<Record<number, MessageItem | null>>({})
  const allPinnedMessages = ref<Record<number, MessageItem[]>>({})
  const pinnedMessagesLoading = ref<Record<number, boolean>>({})
  const pinnedMessagesError = ref<Record<number, string>>({})
  const activeChatId = ref<number | null>(null)
  const activeForumChatId = ref<number | null>(null)
  const mainMembers = new Set<number>()
  const archiveMembers = new Set<number>()
  const mainPositions = new Map<number, { order: string; isPinned: boolean }>()
  const archivePositions = new Map<number, { order: string; isPinned: boolean }>()
  const chatAvatarFiles = new Map<number, any>()
  const chatNotifSettings = new Map<number, any>()
  const refreshed: number[] = []
  const clearedPinned: number[] = []
  const errors: string[] = []

  const ctrl = createChatActionsController({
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
    refreshChatListState: (id) => refreshed.push(id),
    clearChatPinnedState: (id) => clearedPinned.push(id),
    notifyError: (m) => errors.push(m),
    errorMessage: (e) => (e instanceof Error ? e.message : String(e)),
  })

  return {
    ctrl,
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
    refreshed,
    clearedPinned,
    errors,
  }
}

beforeEach(() => {
  calls.length = 0
  failing = null
})

describe('chatActions: mute', () => {
  test('optimistically mutes and merges stored notification settings', async () => {
    const ctx = makeController({ chats: { 1: chat(1) } })
    ctx.chatNotifSettings.set(1, { '@type': 'chatNotificationSettings', sound_id: '42', mute_for: 0 })

    await ctx.ctrl.toggleMute(1)

    expect(ctx.chats.value[1].isMuted).toBe(true)
    expect(calls[0]).toEqual({
      '@type': 'setChatNotificationSettings',
      chat_id: 1,
      notification_settings: {
        '@type': 'chatNotificationSettings',
        use_default_mute_for: false,
        mute_for: 2147483647,
        use_default_sound: true,
        sound_id: '42',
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
      },
    })

    await ctx.ctrl.toggleMute(1)
    expect(ctx.chats.value[1].isMuted).toBe(false)
    expect(calls[1].notification_settings.mute_for).toBe(0)
  })

  test('rolls back the mute toggle on failure', async () => {
    const ctx = makeController({ chats: { 1: chat(1) } })
    failing = 'setChatNotificationSettings'
    await ctx.ctrl.toggleMute(1)
    expect(ctx.chats.value[1].isMuted).toBe(false)
    expect(ctx.errors).toEqual(['setChatNotificationSettings failed'])
  })

  test('does nothing for unknown chats', async () => {
    const ctx = makeController()
    await ctx.ctrl.toggleMute(404)
    expect(calls).toEqual([])
  })
})

describe('chatActions: pin and unread', () => {
  test('toggleChatPin uses the main list and updates positions', async () => {
    const ctx = makeController({ chats: { 1: chat(1) } })
    await ctx.ctrl.toggleChatPin(1)
    expect(ctx.chats.value[1].isPinned).toBe(true)
    expect(ctx.mainPositions.get(1)).toEqual({ order: '10', isPinned: true })
    expect(calls[0]).toEqual({
      '@type': 'toggleChatIsPinned',
      chat_list: { '@type': 'chatListMain' },
      chat_id: 1,
      is_pinned: true,
    })
  })

  test('toggleChatPin uses the archive list for archived chats', async () => {
    const ctx = makeController({
      chats: { 2: chat(2, { isArchived: true, inMainList: false, inArchiveList: true }) },
    })
    ctx.archivePositions.set(2, { order: '5', isPinned: false })
    await ctx.ctrl.toggleChatPin(2)
    expect(calls[0].chat_list).toEqual({ '@type': 'chatListArchive' })
    expect(ctx.archivePositions.get(2)).toEqual({ order: '5', isPinned: true })
  })

  test('toggleChatPin rolls back position and pin state on failure', async () => {
    const ctx = makeController({ chats: { 1: chat(1) } })
    failing = 'toggleChatIsPinned'
    await ctx.ctrl.toggleChatPin(1)
    expect(ctx.chats.value[1].isPinned).toBe(false)
    expect(ctx.mainPositions.has(1)).toBe(false)
    expect(ctx.errors).toEqual(['toggleChatIsPinned failed'])
  })

  test('toggleChatUnread toggles and rolls back', async () => {
    const ctx = makeController({ chats: { 1: chat(1) } })
    await ctx.ctrl.toggleChatUnread(1)
    expect(ctx.chats.value[1].isMarkedAsUnread).toBe(true)
    expect(calls[0]).toEqual({
      '@type': 'toggleChatIsMarkedAsUnread',
      chat_id: 1,
      is_marked_as_unread: true,
    })

    failing = 'toggleChatIsMarkedAsUnread'
    await ctx.ctrl.toggleChatUnread(1)
    expect(ctx.chats.value[1].isMarkedAsUnread).toBe(true)
    expect(ctx.errors.length).toBe(1)
  })
})

describe('chatActions: deletion', () => {
  test('removeChatLocally wipes all per-chat state and resets active ids', () => {
    const ctx = makeController({ chats: { 1: chat(1) }, messages: { 1: [] } })
    ctx.mainMembers.add(1)
    ctx.archiveMembers.add(1)
    ctx.mainPositions.set(1, { order: '1', isPinned: false })
    ctx.archivePositions.set(1, { order: '2', isPinned: false })
    ctx.chatAvatarFiles.set(1, { id: 1 })
    ctx.chatNotifSettings.set(1, {})
    ctx.pinnedMessages.value[1] = null
    ctx.allPinnedMessages.value[1] = []
    ctx.pinnedMessagesLoading.value[1] = true
    ctx.pinnedMessagesError.value[1] = 'err'
    ctx.activeChatId.value = 1
    ctx.activeForumChatId.value = 1

    ctx.ctrl.removeChatLocally(1)

    expect(ctx.chats.value[1]).toBeUndefined()
    expect(ctx.messages.value[1]).toBeUndefined()
    expect(ctx.mainMembers.has(1)).toBe(false)
    expect(ctx.archiveMembers.has(1)).toBe(false)
    expect(ctx.mainPositions.has(1)).toBe(false)
    expect(ctx.archivePositions.has(1)).toBe(false)
    expect(ctx.chatAvatarFiles.has(1)).toBe(false)
    expect(ctx.chatNotifSettings.has(1)).toBe(false)
    expect('1' in ctx.pinnedMessages.value).toBe(false)
    expect('1' in ctx.allPinnedMessages.value).toBe(false)
    expect('1' in ctx.pinnedMessagesLoading.value).toBe(false)
    expect('1' in ctx.pinnedMessagesError.value).toBe(false)
    expect(ctx.clearedPinned).toEqual([1])
    expect(ctx.activeChatId.value).toBeNull()
    expect(ctx.activeForumChatId.value).toBeNull()
  })

  test('deleteChat removes locally and picks deleteChat or deleteChatHistory', async () => {
    const ctx = makeController({
      chats: {
        1: chat(1, { canBeDeletedForAllUsers: true }),
        2: chat(2, { canBeDeletedForAllUsers: false }),
      },
    })
    await ctx.ctrl.deleteChat(1)
    expect(ctx.chats.value[1]).toBeUndefined()
    expect(calls[0]).toEqual({ '@type': 'deleteChat', chat_id: 1 })

    await ctx.ctrl.deleteChat(2)
    expect(ctx.chats.value[2]).toBeUndefined()
    expect(calls[1]).toEqual({
      '@type': 'deleteChatHistory',
      chat_id: 2,
      remove_from_chat_list: true,
      revoke: false,
    })
  })

  test('deleteChat reports errors after local removal', async () => {
    const ctx = makeController({ chats: { 1: chat(1) } })
    failing = 'deleteChatHistory'
    await ctx.ctrl.deleteChat(1)
    expect(ctx.chats.value[1]).toBeUndefined()
    expect(ctx.errors).toEqual(['deleteChatHistory failed'])
  })

  test('deleteMessage filters messages and pinned lists', async () => {
    const msg = (id: number) => ({ id, chatId: 1, isOutgoing: false, text: '', date: id }) as MessageItem
    const ctx = makeController({ messages: { 1: [msg(1), msg(2), msg(3)] } })
    ctx.pinnedMessages.value[1] = msg(2)
    ctx.allPinnedMessages.value[1] = [msg(1), msg(2)]

    await ctx.ctrl.deleteMessage(1, 2)

    expect(ctx.messages.value[1].map((m) => m.id)).toEqual([1, 3])
    expect(ctx.pinnedMessages.value[1]).toBeNull()
    expect(ctx.allPinnedMessages.value[1].map((m) => m.id)).toEqual([1])
    expect(calls[0]).toEqual({ '@type': 'deleteMessages', chat_id: 1, message_ids: [2], revoke: true })
  })

  test('deleteMessage keeps state intact when TDLib fails', async () => {
    const msg = { id: 1, chatId: 1, isOutgoing: false, text: '', date: 1 } as MessageItem
    const ctx = makeController({ messages: { 1: [msg] } })
    failing = 'deleteMessages'
    await ctx.ctrl.deleteMessage(1, 1)
    expect(ctx.messages.value[1]).toHaveLength(1)
    expect(ctx.errors).toEqual(['deleteMessages failed'])
  })
})

describe('chatActions: archive', () => {
  test('toggleArchive moves membership to archive and back', async () => {
    const ctx = makeController({ chats: { 1: chat(1) } })
    ctx.mainMembers.add(1)
    ctx.mainPositions.set(1, { order: '10', isPinned: false })

    await ctx.ctrl.toggleArchive(1)
    expect(ctx.archiveMembers.has(1)).toBe(true)
    expect(ctx.mainMembers.has(1)).toBe(false)
    expect(ctx.mainPositions.has(1)).toBe(false)
    expect(ctx.archivePositions.get(1)).toEqual({ order: '10', isPinned: false })
    expect(ctx.refreshed).toEqual([1])
    expect(calls[0]).toEqual({
      '@type': 'addChatToList',
      chat_id: 1,
      chat_list: { '@type': 'chatListArchive' },
    })
  })

  test('toggleArchive rolls back membership and positions on failure', async () => {
    const ctx = makeController({ chats: { 1: chat(1) } })
    ctx.mainMembers.add(1)
    ctx.mainPositions.set(1, { order: '10', isPinned: true })
    failing = 'addChatToList'

    await ctx.ctrl.toggleArchive(1)

    expect(ctx.mainMembers.has(1)).toBe(true)
    expect(ctx.archiveMembers.has(1)).toBe(false)
    expect(ctx.mainPositions.get(1)).toEqual({ order: '10', isPinned: true })
    expect(ctx.archivePositions.has(1)).toBe(false)
    expect(ctx.refreshed).toEqual([1, 1])
    expect(ctx.errors).toEqual(['addChatToList failed'])
  })
})
