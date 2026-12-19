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

import { createPinnedController } from './pinned'
import type { MessageItem } from './types'

function makeController() {
  const messages = ref<Record<number, MessageItem[]>>({})
  const pinnedMessages = ref<Record<number, MessageItem | null>>({})
  const allPinnedMessages = ref<Record<number, MessageItem[]>>({})
  const pinnedMessagesLoading = ref<Record<number, boolean>>({})
  const pinnedMessagesError = ref<Record<number, string>>({})
  const errors: string[] = []
  const ctrl = createPinnedController({
    messages,
    pinnedMessages,
    allPinnedMessages,
    pinnedMessagesLoading,
    pinnedMessagesError,
    mapMessage: (m) =>
      ({
        id: m.id,
        chatId: m.chat_id,
        isOutgoing: false,
        text: m.text ?? '',
        date: 0,
        isPinned: !!m.is_pinned,
      }) as MessageItem,
    notifyError: (m) => errors.push(m),
    errorMessage: (e) => (e instanceof Error ? e.message : String(e)),
  })
  return {
    ctrl,
    messages,
    pinnedMessages,
    allPinnedMessages,
    pinnedMessagesLoading,
    pinnedMessagesError,
    errors,
  }
}

const tick = () => new Promise((resolve) => setTimeout(resolve, 0))

beforeEach(() => {
  calls.length = 0
  failing = null
})

describe('pinned: jump to message', () => {
  test('rejects invalid ids and resolves immediately when the message is loaded', async () => {
    const ctx = makeController()
    expect(await ctx.ctrl.loadHistoryAround(0, 10)).toBe(false)
    expect(await ctx.ctrl.loadHistoryAround(5, 0)).toBe(false)

    ctx.messages.value[5] = [{ id: 10, chatId: 5, isOutgoing: false, text: '', date: 0 }]
    expect(await ctx.ctrl.loadHistoryAround(5, 10)).toBe(true)
    expect(calls).toEqual([])
  })

  test('loads a context window and merges messages in id order without duplicates', async () => {
    const ctx = makeController()
    ctx.messages.value[5] = [
      { id: 30, chatId: 5, isOutgoing: false, text: 'old', date: 0 },
      { id: 10, chatId: 5, isOutgoing: false, text: 'first', date: 0 },
    ]
    const promise = ctx.ctrl.loadHistoryAround(5, 20)
    expect(calls[0]).toEqual({
      '@type': 'getChatHistory',
      chat_id: 5,
      from_message_id: 20,
      offset: -20,
      limit: 40,
      only_local: false,
      '@extra': 'jump:5:1',
    })

    ctx.ctrl.handleJumpMessages('jump:5:1', [
      { id: 30, chat_id: 5, text: 'dup' },
      { id: 20, chat_id: 5, text: 'target', is_pinned: true },
      { id: 25, chat_id: 5, text: 'newer' },
      null,
    ])
    expect(await promise).toBe(true)
    expect(ctx.messages.value[5].map((m) => m.id)).toEqual([10, 20, 25, 30])
    expect(ctx.messages.value[5][1].text).toBe('target')
    expect(ctx.pinnedMessages.value[5]?.id).toBe(20)
  })

  test('ignores stale jump responses and resolves false on matching error', async () => {
    const ctx = makeController()
    const promise = ctx.ctrl.loadHistoryAround(7, 99)
    ctx.ctrl.handleJumpMessages('jump:7:999', [{ id: 1, chat_id: 7 }])
    ctx.ctrl.handleJumpError('jump:7:999', { message: 'stale' })
    let settled = false
    void promise.then(() => {
      settled = true
    })
    await tick()
    expect(settled).toBe(false)

    ctx.ctrl.handleJumpError('jump:7:1', { message: 'nope' })
    expect(await promise).toBe(false)
    expect(ctx.messages.value[7]).toBeUndefined()
  })

  test('a new jump supersedes an unfinished jump in the same chat', async () => {
    const ctx = makeController()
    const first = ctx.ctrl.loadHistoryAround(8, 10)
    const second = ctx.ctrl.loadHistoryAround(8, 20)
    expect(await first).toBe(false)

    ctx.ctrl.handleJumpMessages('jump:8:1', [{ id: 10, chat_id: 8 }])
    ctx.ctrl.handleJumpMessages('jump:8:2', [{ id: 20, chat_id: 8 }])
    expect(await second).toBe(true)
    expect(ctx.messages.value[8].map((m) => m.id)).toEqual([20])
  })

  test('resetPinnedAndJumpState resolves pending jumps as false', async () => {
    const ctx = makeController()
    const promise = ctx.ctrl.loadHistoryAround(9, 10)
    ctx.ctrl.resetPinnedAndJumpState()
    expect(await promise).toBe(false)
  })
})

describe('pinned: archive pagination', () => {
  test('loads pages, skips duplicates and stops when total is reached', () => {
    const ctx = makeController()
    ctx.ctrl.loadPinnedMessages(1)
    expect(ctx.pinnedMessagesLoading.value[1]).toBe(true)
    expect(calls[0]).toMatchObject({
      '@type': 'searchChatMessages',
      chat_id: 1,
      filter: { '@type': 'searchMessagesFilterPinned' },
      '@extra': 'pinned-list:1:1',
    })

    ctx.ctrl.handlePinnedListResponse('pinned-list:1:1', {
      messages: [
        { id: 3, chat_id: 1 },
        { id: 2, chat_id: 1 },
      ],
      total_count: 3,
      next_from_message_id: 2,
    })
    expect(calls).toHaveLength(2)
    expect(calls[1]).toMatchObject({
      '@type': 'searchChatMessages',
      from_message_id: 2,
      '@extra': 'pinned-list:1:1',
    })
    expect(ctx.pinnedMessagesLoading.value[1]).toBe(true)

    ctx.ctrl.handlePinnedListResponse('pinned-list:1:1', {
      messages: [
        { id: 2, chat_id: 1 },
        { id: 1, chat_id: 1 },
      ],
      total_count: 3,
      next_from_message_id: 0,
    })
    expect(ctx.pinnedMessagesLoading.value[1]).toBe(false)
    expect(ctx.allPinnedMessages.value[1].map((m) => m.id)).toEqual([3, 2, 1])
    expect(ctx.pinnedMessagesError.value[1]).toBe('')
  })

  test('ignores responses for stale sequences', () => {
    const ctx = makeController()
    ctx.ctrl.loadPinnedMessages(1)
    ctx.ctrl.handlePinnedListResponse('pinned-list:1:999', {
      messages: [{ id: 1, chat_id: 1 }],
      total_count: 1,
    })
    expect(ctx.allPinnedMessages.value[1]).toEqual([])
    expect(ctx.pinnedMessagesLoading.value[1]).toBe(true)
  })

  test('keeps the previous list on error and allows retry', () => {
    const ctx = makeController()
    ctx.pinnedMessages.value[1] = { id: 5, chatId: 1, isOutgoing: false, text: '', date: 0 }
    ctx.ctrl.loadPinnedMessages(1)
    ctx.ctrl.handlePinnedListError('pinned-list:1:1', { message: 'fail' })
    expect(ctx.pinnedMessagesLoading.value[1]).toBe(false)
    expect(ctx.pinnedMessagesError.value[1]).toBe('Не удалось загрузить закреплённые сообщения')
    expect(ctx.allPinnedMessages.value[1].map((m) => m.id)).toEqual([5])

    // retry is allowed now that loading was released
    ctx.ctrl.loadPinnedMessages(1)
    expect(calls.filter((c) => c['@type'] === 'searchChatMessages')).toHaveLength(2)
  })

  test('does not start a second request while one is in flight', () => {
    const ctx = makeController()
    ctx.ctrl.loadPinnedMessages(1)
    ctx.ctrl.loadPinnedMessages(1)
    expect(calls.filter((c) => c['@type'] === 'searchChatMessages')).toHaveLength(1)
  })
})

describe('pinned: pin/unpin', () => {
  test('togglePin sends pinChatMessage and unpinChatMessage', async () => {
    const ctx = makeController()
    await ctx.ctrl.togglePin(1, 2, true)
    expect(calls[0]).toEqual({
      '@type': 'pinChatMessage',
      chat_id: 1,
      message_id: 2,
      disable_notification: true,
      only_for_self: false,
    })
    await ctx.ctrl.togglePin(1, 2, false)
    expect(calls[1]).toEqual({ '@type': 'unpinChatMessage', chat_id: 1, message_id: 2 })
  })

  test('togglePin reports failures', async () => {
    const ctx = makeController()
    failing = 'pinChatMessage'
    await ctx.ctrl.togglePin(1, 2, true)
    expect(ctx.errors).toEqual(['pinChatMessage failed'])
  })

  test('refreshChatPinned asks TDLib for the newest pinned message', () => {
    const ctx = makeController()
    ctx.ctrl.refreshChatPinned(1)
    expect(calls[0]).toEqual({ '@type': 'getChatPinnedMessage', chat_id: 1, '@extra': 'pinned:1' })
    ctx.ctrl.refreshChatPinned(0)
    expect(calls).toHaveLength(1)
  })
})
