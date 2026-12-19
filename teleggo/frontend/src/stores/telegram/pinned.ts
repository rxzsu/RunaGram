import type { Ref } from 'vue'
import { tdlib } from '../../tdlib/api'
import type { MessageItem } from './types'

const JUMP_CONTEXT = 20
const JUMP_TIMEOUT = 6000

interface PinnedDeps {
  messages: Ref<Record<number, MessageItem[]>>
  pinnedMessages: Ref<Record<number, MessageItem | null>>
  allPinnedMessages: Ref<Record<number, MessageItem[]>>
  pinnedMessagesLoading: Ref<Record<number, boolean>>
  pinnedMessagesError: Ref<Record<number, string>>
  mapMessage: (m: any) => MessageItem
  // Invalidates readers of the shallow `messages` record after structural edits.
  touchMessages?: () => void
  notifyError: (msg: string) => void
  errorMessage: (e: unknown) => string
}

export function createPinnedController(deps: PinnedDeps) {
  const {
    messages,
    pinnedMessages,
    allPinnedMessages,
    pinnedMessagesLoading,
    pinnedMessagesError,
    mapMessage,
    touchMessages,
    notifyError,
    errorMessage,
  } = deps

  let pinnedSeq = 0
  const pinnedRequestSeq = new Map<number, number>()
  const pinnedPageState = new Map<
    number,
    { seq: number; items: MessageItem[]; total: number; pages: number }
  >()
  // Jump-to-message state: one in-flight context request per chat.
  let jumpSeq = 0
  const jumpRequestSeq = new Map<number, number>()
  const jumpWaiters = new Map<
    number,
    { seq: number; resolve: (ok: boolean) => void; timer: ReturnType<typeof setTimeout> }
  >()

  function settleJump(chatId: number, ok: boolean) {
    const waiter = jumpWaiters.get(chatId)
    if (!waiter) return
    clearTimeout(waiter.timer)
    jumpWaiters.delete(chatId)
    waiter.resolve(ok)
  }

  function mergeJumpMessages(chatId: number, mapped: MessageItem[]) {
    if (mapped.length === 0) return
    const existing = messages.value[chatId] ?? []
    const seen = new Set(existing.map((m) => m.id))
    const fresh = mapped.filter((m) => !seen.has(m.id))
    if (fresh.length === 0) return
    // Message ids grow with time inside a chat, so a sorted merge keeps the
    // whole list in chronological order even when the window lands far back.
    const merged = [...existing, ...fresh].sort((a, b) => a.id - b.id)
    messages.value[chatId] = merged
    touchMessages?.()
    const foundPinned = merged.find((m) => m.isPinned)
    if (foundPinned) pinnedMessages.value[chatId] = foundPinned
  }

  // Loads a window of messages around `messageId` in a single TDLib request
  // instead of paging through the whole history from the top. Resolves true as
  // soon as the response (or an error) arrives, so the UI never polls.
  function loadHistoryAround(chatId: number, messageId: number): Promise<boolean> {
    if (!chatId || !messageId) return Promise.resolve(false)
    const existing = messages.value[chatId]
    if (existing?.some((m) => m.id === messageId)) return Promise.resolve(true)
    // A new click supersedes an unfinished jump in the same chat.
    const previous = jumpWaiters.get(chatId)
    if (previous) {
      clearTimeout(previous.timer)
      jumpWaiters.delete(chatId)
      previous.resolve(false)
    }
    const seq = ++jumpSeq
    jumpRequestSeq.set(chatId, seq)
    return new Promise<boolean>((resolve) => {
      const timer = setTimeout(() => {
        if (jumpWaiters.get(chatId)?.seq === seq) {
          console.debug('[TDLib jump timeout]', chatId, messageId)
          settleJump(chatId, false)
        }
      }, JUMP_TIMEOUT)
      jumpWaiters.set(chatId, { seq, resolve, timer })
      void tdlib.getChatHistory({
        chat_id: chatId,
        from_message_id: messageId,
        // Negative offset also returns the newer messages around the target,
        // giving the user context on both sides of the pinned message.
        offset: -JUMP_CONTEXT,
        limit: JUMP_CONTEXT * 2,
        only_local: false,
        '@extra': `jump:${chatId}:${seq}`,
      } as any)
    })
  }

  function handleJumpError(extra: string, u: any) {
    const [, rawChatId, rawSeq] = extra.split(':')
    const chatId = Number(rawChatId)
    const seq = Number(rawSeq)
    if (chatId && jumpRequestSeq.get(chatId) === seq) {
      settleJump(chatId, false)
    }
    console.debug('[TDLib jump error]', chatId, u.message)
  }

  function handleJumpMessages(extra: string, arr: any[] | undefined) {
    const [, rawChatId, rawSeq] = extra.split(':')
    const jumpChatId = Number(rawChatId)
    const jumpSeqValue = Number(rawSeq)
    if (jumpChatId && jumpRequestSeq.get(jumpChatId) === jumpSeqValue) {
      const mappedJump = (arr ?? [])
        .filter((m: any) => !!m)
        .map((m: any) => {
          try {
            return mapMessage(m)
          } catch (e) {
            console.error('[mapMessage]', e, m)
            return null
          }
        })
        .filter((m: MessageItem | null): m is MessageItem => m !== null)
      mergeJumpMessages(jumpChatId, mappedJump)
      settleJump(jumpChatId, true)
    }
  }

  function requestPinnedPage(chatId: number, seq: number, fromMessageId = 0, offset = 0) {
    void tdlib.searchChatMessages({
      chat_id: chatId,
      topic_id: null,
      query: '',
      sender_id: null,
      from_message_id: fromMessageId,
      offset,
      limit: 100,
      filter: { '@type': 'searchMessagesFilterPinned' },
      '@extra': `pinned-list:${chatId}:${seq}`,
    } as any)
  }

  function loadPinnedMessages(chatId: number) {
    if (!chatId || pinnedMessagesLoading.value[chatId]) return
    const seq = ++pinnedSeq
    pinnedRequestSeq.set(chatId, seq)
    pinnedPageState.delete(chatId)
    pinnedMessagesLoading.value[chatId] = true
    pinnedMessagesError.value[chatId] = ''
    // Keep the previous list visible while refreshing so the archive window
    // doesn't flash empty on every reopen.
    if (!allPinnedMessages.value[chatId]?.length) allPinnedMessages.value[chatId] = []
    requestPinnedPage(chatId, seq, 0, 0)
  }

  function handlePinnedListError(extra: string, u: any) {
    const [, rawChatId, rawSeq] = extra.split(':')
    const chatId = Number(rawChatId)
    const seq = Number(rawSeq)
    if (chatId && pinnedRequestSeq.get(chatId) === seq) {
      const state = pinnedPageState.get(chatId)
      pinnedPageState.delete(chatId)
      allPinnedMessages.value[chatId] = state?.items.length
        ? state.items
        : pinnedMessages.value[chatId]
          ? [pinnedMessages.value[chatId]!]
          : []
      pinnedMessagesLoading.value[chatId] = false
      pinnedMessagesError.value[chatId] = 'Не удалось загрузить закреплённые сообщения'
      console.debug('[TDLib pinned list error]', chatId, u.message)
    }
  }

  function handlePinnedListResponse(extra: string, u: any) {
    const arr = Array.isArray(u.messages) ? u.messages : []
    let chatId = 0
    let seq = 0
    if (extra.startsWith('pinned-list:')) {
      const [, rawChatId, rawSeq] = extra.split(':')
      chatId = Number(rawChatId)
      seq = Number(rawSeq)
    } else if (arr[0]?.chat_id && pinnedMessagesLoading.value[arr[0].chat_id]) {
      chatId = arr[0].chat_id
      seq = pinnedRequestSeq.get(chatId) || 0
    }
    if (!chatId || pinnedRequestSeq.get(chatId) !== seq) return
    const state = pinnedPageState.get(chatId) ?? {
      seq,
      items: [],
      total: Math.max(0, Number(u.total_count) || 0),
      pages: 0,
    }
    if (state.seq !== seq) return
    state.pages += 1
    state.total = Math.max(state.total, Number(u.total_count) || arr.length)
    const mapped = arr
      .filter((m: any) => !!m)
      .map((m: any) => {
        try {
          return mapMessage(m)
        } catch (e) {
          console.error('[mapMessage]', e, m)
          return null
        }
      })
      .filter((m: MessageItem | null): m is MessageItem => m !== null)
    const seen = new Set(state.items.map((item) => item.id))
    for (const item of mapped) {
      if (!seen.has(item.id)) {
        seen.add(item.id)
        state.items.push(item)
      }
    }
    pinnedPageState.set(chatId, state)
    const nextFrom = Number(u.next_from_message_id) || 0
    const canLoadMore =
      state.pages < 10 && arr.length > 0 && nextFrom > 0 && state.items.length < state.total
    if (canLoadMore) {
      requestPinnedPage(chatId, seq, nextFrom, 0)
      return
    }
    pinnedPageState.delete(chatId)
    allPinnedMessages.value[chatId] = state.items
    pinnedMessagesLoading.value[chatId] = false
    pinnedMessagesError.value[chatId] = ''
  }

  // Re-reads the newest pinned message after pin/unpin so the bar either shows
  // the next pinned message or disappears when the last one was unpinned.
  function refreshChatPinned(chatId: number) {
    if (!chatId) return
    void tdlib.getChatPinnedMessage({ chat_id: chatId, '@extra': `pinned:${chatId}` } as any)
  }

  async function togglePin(chatId: number, messageId: number, shouldPin: boolean) {
    try {
      if (shouldPin) {
        await tdlib.pinChatMessage({
          chat_id: chatId,
          message_id: messageId,
          disable_notification: true,
          only_for_self: false,
        })
      } else {
        await tdlib.unpinChatMessage({ chat_id: chatId, message_id: messageId })
      }
    } catch (e) {
      notifyError(errorMessage(e))
    }
  }

  function clearChatPinnedState(chatId: number) {
    pinnedRequestSeq.delete(chatId)
    pinnedPageState.delete(chatId)
  }

  function resetPinnedAndJumpState() {
    pinnedRequestSeq.clear()
    pinnedPageState.clear()
    for (const waiter of jumpWaiters.values()) {
      clearTimeout(waiter.timer)
      waiter.resolve(false)
    }
    jumpWaiters.clear()
    jumpRequestSeq.clear()
  }

  return {
    loadHistoryAround,
    handleJumpError,
    handleJumpMessages,
    loadPinnedMessages,
    handlePinnedListError,
    handlePinnedListResponse,
    refreshChatPinned,
    togglePin,
    clearChatPinnedState,
    resetPinnedAndJumpState,
  }
}
