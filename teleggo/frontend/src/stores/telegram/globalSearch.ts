import type { Ref, ShallowRef } from 'vue'
import { tdlib } from '../../tdlib/api'
import type { MessageItem } from './types'

interface GlobalSearchDeps {
  results: ShallowRef<MessageItem[]>
  total: Ref<number>
  loading: Ref<boolean>
  loadingMore: Ref<boolean>
  mapMessage: (m: any) => MessageItem
  notifyError: (message: string) => void
}

const PAGE = 20
const EXTRA_PREFIX = 'globalsearch:'

// Global search across all chats. TDLib returns an opaque `next_offset`, so
// pagination is driven by the response instead of page numbers.
export function createGlobalSearchController(deps: GlobalSearchDeps) {
  const { results, total, loading, loadingMore, mapMessage, notifyError } = deps
  let seq = 0
  let activeSeq = 0
  let offset = ''
  let hasMore = false

  function request(query: string, from: string, isMore: boolean) {
    const current = ++seq
    activeSeq = current
    if (isMore) loadingMore.value = true
    else {
      loading.value = true
      results.value = []
      total.value = 0
      offset = ''
      hasMore = false
    }
    void tdlib
      .searchMessages({
        chat_list: { '@type': 'chatListMain' },
        query,
        offset: from,
        limit: PAGE,
        filter: { '@type': 'searchMessagesFilterEmpty' },
        chat_type_filter: { '@type': 'searchMessagesChatTypeFilterAll' },
        min_date: 0,
        max_date: 0,
        '@extra': `${EXTRA_PREFIX}${current}`,
      })
      .catch(() => {
        if (current !== activeSeq) return
        loading.value = false
        loadingMore.value = false
        notifyError('Не удалось выполнить поиск')
      })
  }

  function search(query: string) {
    const q = query.trim()
    if (!q) {
      clear()
      return
    }
    request(q, '', false)
  }

  function loadMore(query: string) {
    if (!query.trim() || loading.value || loadingMore.value || !hasMore) return
    request(query, offset, true)
  }

  function applyResponse(extra: string, u: any) {
    const current = Number(extra.slice(EXTRA_PREFIX.length))
    if (!Number.isFinite(current) || current !== activeSeq) return
    const incoming = Array.isArray(u.messages)
      ? u.messages.map((m: any) => {
          try {
            return mapMessage(m)
          } catch {
            return null
          }
        }).filter((m: MessageItem | null): m is MessageItem => !!m)
      : []
    // Results are newest-first; offsets can overlap, so dedupe by id.
    const seen = new Set(results.value.map((m) => m.id))
    const fresh = incoming.filter((m) => !seen.has(m.id))
    results.value = [...results.value, ...fresh]
    total.value = Number(u.total_count) || 0
    offset = typeof u.next_offset === 'string' ? u.next_offset : ''
    hasMore = !!offset && results.value.length < total.value
    loading.value = false
    loadingMore.value = false
  }

  function applyError(extra: string) {
    const current = Number(extra.slice(EXTRA_PREFIX.length))
    if (current !== activeSeq) return
    loading.value = false
    loadingMore.value = false
    notifyError('Не удалось выполнить поиск')
  }

  function clear() {
    activeSeq = ++seq
    results.value = []
    total.value = 0
    loading.value = false
    loadingMore.value = false
    offset = ''
    hasMore = false
  }

  return {
    search,
    loadMore,
    applyResponse,
    applyError,
    clear,
    get hasMore() {
      return hasMore
    },
  }
}
