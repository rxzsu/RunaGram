import { beforeEach, describe, expect, mock, test } from 'bun:test'
import { ref, shallowRef } from 'vue'

const sent: any[] = []

mock.module('../../tdlib/api', () => ({
  tdlib: new Proxy(
    {},
    {
      get: (_target, prop: string) => async (params: any) => {
        sent.push({ '@type': prop, ...(params ?? {}) })
        return undefined
      },
    }
  ),
}))

import { createFoldersController } from './folders'
import { createGlobalSearchController } from './globalSearch'
import type { MessageItem } from './types'

beforeEach(() => {
  sent.length = 0
})

describe('chat folders', () => {
  function makeFolders() {
    const chatFolders = ref<any[]>([])
    const activeFolderId = ref<number | null>(null)
    const activeTab = ref('all')
    const ctrl = createFoldersController({ chatFolders, activeFolderId, activeTab } as any)
    return { ctrl, chatFolders, activeFolderId, activeTab }
  }

  test('parses folder infos and tracks membership from chat lists and updates', () => {
    const ctx = makeFolders()
    ctx.ctrl.applyFolderInfos([
      { id: 3, name: { text: 'Работа' }, icon: { '@type': 'chatFolderIconBriefcase' }, color_id: 2 },
    ])
    expect(ctx.chatFolders.value).toEqual([
      { id: 3, name: 'Работа', icon: 'chatFolderIconBriefcase', colorId: 2 },
    ])

    ctx.ctrl.applyChatLists(10, [
      { '@type': 'chatListMain' },
      { '@type': 'chatListFolder', chat_folder_id: 3 },
    ])
    expect(ctx.ctrl.belongs(10)).toBe(true)
    expect(ctx.ctrl.belongs(11)).toBe(true) // no folder selected -> all chats

    ctx.ctrl.selectFolder(3)
    expect(ctx.activeTab.value).toBe('folder')
    expect(ctx.ctrl.belongs(10)).toBe(true)
    expect(ctx.ctrl.belongs(11)).toBe(false)

    ctx.ctrl.setMembership(11, { '@type': 'chatListFolder', chat_folder_id: 3 }, true)
    expect(ctx.ctrl.belongs(11)).toBe(true)
    ctx.ctrl.setMembership(11, { '@type': 'chatListFolder', chat_folder_id: 3 }, false)
    expect(ctx.ctrl.belongs(11)).toBe(false)

    ctx.ctrl.selectFolder(null)
    expect(ctx.activeTab.value).toBe('all')
    ctx.ctrl.reset()
    expect(ctx.chatFolders.value).toEqual([])
  })
})

describe('global message search', () => {
  function makeSearch() {
    const results = shallowRef<MessageItem[]>([])
    const total = ref(0)
    const loading = ref(false)
    const loadingMore = ref(false)
    const errors: string[] = []
    const ctrl = createGlobalSearchController({
      results,
      total,
      loading,
      loadingMore,
      mapMessage: (m: any) => ({ id: m.id, chatId: m.chat_id, text: m.text, date: 1, isOutgoing: false }) as MessageItem,
      notifyError: (msg) => errors.push(msg),
    })
    return { ctrl, results, total, loading, loadingMore, errors }
  }

  test('requests searchMessages, paginates by next_offset and dedupes results', () => {
    const ctx = makeSearch()
    ctx.ctrl.search('  кофе  ')
    expect(sent[0]).toMatchObject({
      '@type': 'searchMessages',
      query: 'кофе',
      offset: '',
      limit: 20,
      chat_list: { '@type': 'chatListMain' },
      '@extra': 'globalsearch:1',
    })
    expect(ctx.loading.value).toBe(true)

    ctx.ctrl.applyResponse('globalsearch:1', {
      total_count: 3,
      messages: [
        { id: 5, chat_id: 1, text: 'a' },
        { id: 4, chat_id: 2, text: 'b' },
      ],
      next_offset: 'abc',
    })
    expect(ctx.results.value.map((m) => m.id)).toEqual([5, 4])
    expect(ctx.total.value).toBe(3)
    expect(ctx.loading.value).toBe(false)
    expect(ctx.ctrl.hasMore).toBe(true)

    ctx.ctrl.loadMore('кофе')
    expect(sent[1]).toMatchObject({ offset: 'abc', '@extra': 'globalsearch:2' })
    expect(ctx.loadingMore.value).toBe(true)

    ctx.ctrl.applyResponse('globalsearch:2', {
      total_count: 3,
      messages: [
        { id: 4, chat_id: 2, text: 'dup' },
        { id: 3, chat_id: 1, text: 'c' },
      ],
      next_offset: '',
    })
    expect(ctx.results.value.map((m) => m.id)).toEqual([5, 4, 3])
    expect(ctx.ctrl.hasMore).toBe(false)
    expect(ctx.loadingMore.value).toBe(false)
  })

  test('ignores stale responses and reports errors', () => {
    const ctx = makeSearch()
    ctx.ctrl.search('a')
    ctx.ctrl.applyResponse('globalsearch:99', { total_count: 1, messages: [{ id: 1, chat_id: 1 }], next_offset: '' })
    expect(ctx.results.value).toEqual([])

    ctx.ctrl.applyError('globalsearch:1')
    expect(ctx.errors).toEqual(['Не удалось выполнить поиск'])
    expect(ctx.loading.value).toBe(false)

    ctx.ctrl.clear()
    expect(ctx.total.value).toBe(0)
    ctx.ctrl.search(' ')
    expect(sent).toHaveLength(1)
  })
})
