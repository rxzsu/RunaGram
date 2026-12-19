import { ref, type Ref } from 'vue'
import { TeleggoService } from '../../../bindings/teleggo'
import type { MessageItem } from './types'

const SEARCH_PAGE_SIZE = 20

interface SearchDeps {
  activeChatId: Ref<number | null>
  activeTopicId: Ref<number | null>
  chatSearchResults: Ref<MessageItem[]>
  chatSearchLoading: Ref<boolean>
  chatSearchTotal: Ref<number>
  mapMessage: (m: any) => MessageItem
}

export function createSearchController(deps: SearchDeps) {
  const {
    activeChatId,
    activeTopicId,
    chatSearchResults,
    chatSearchLoading,
    chatSearchTotal,
    mapMessage,
  } = deps

  let chatSearchSeq = 0
  let searchChatId = 0
  let searchQuery = ''
  let searchTopicId: number | null = null
  let searchNextFrom = 0

  const chatSearchLoadingMore = ref(false)
  const chatSearchHasMore = ref(false)

  function requestPage(seq: number, fromMessageId: number, limit: number) {
    void TeleggoService.SendRaw(
      JSON.stringify({
        '@type': 'searchChatMessages',
        chat_id: searchChatId,
        topic_id: searchTopicId
          ? { '@type': 'messageTopicForum', forum_topic_id: searchTopicId }
          : undefined,
        query: searchQuery,
        from_message_id: fromMessageId,
        offset: 0,
        limit,
        '@extra': `search:${searchChatId}:${seq}`,
      })
    )
  }

  function searchChatMessages(chatId: number, query: string) {
    const q = query.trim()
    const seq = ++chatSearchSeq
    searchNextFrom = 0
    chatSearchLoadingMore.value = false
    chatSearchHasMore.value = false
    if (!chatId || !q) {
      searchChatId = 0
      searchQuery = ''
      searchTopicId = null
      chatSearchResults.value = []
      chatSearchTotal.value = 0
      chatSearchLoading.value = false
      return
    }
    searchChatId = chatId
    searchQuery = q
    searchTopicId = activeTopicId.value
    chatSearchResults.value = []
    chatSearchTotal.value = 0
    chatSearchLoading.value = true
    requestPage(seq, 0, SEARCH_PAGE_SIZE)
    setTimeout(() => {
      if (seq === chatSearchSeq) {
        chatSearchLoading.value = false
        chatSearchLoadingMore.value = false
      }
    }, 5000)
  }

  // Loads the next page of results for the active query. Reuses the sequence
  // number of the initial search so responses keep appending to the list.
  function loadMoreChatSearch() {
    if (
      !searchChatId ||
      !searchQuery ||
      chatSearchLoading.value ||
      chatSearchLoadingMore.value ||
      !chatSearchHasMore.value
    ) {
      return
    }
    chatSearchLoadingMore.value = true
    requestPage(chatSearchSeq, searchNextFrom, SEARCH_PAGE_SIZE)
  }

  function clearChatSearch() {
    chatSearchSeq++
    searchChatId = 0
    searchQuery = ''
    searchTopicId = null
    searchNextFrom = 0
    chatSearchHasMore.value = false
    chatSearchLoadingMore.value = false
    chatSearchResults.value = []
    chatSearchTotal.value = 0
    chatSearchLoading.value = false
  }

  function applySearchResponse(extra: string, u: any) {
    const arr = Array.isArray(u.messages) ? u.messages : []
    const [, rawChatId, rawSeq] = extra.split(':')
    const seq = Number(rawSeq)
    const chatId = Number(rawChatId)
    if (chatId === activeChatId.value && seq === chatSearchSeq) {
      const mapped = arr
        .filter((m: any) => !!m)
        .map((m: any) => {
          try {
            return mapMessage(m)
          } catch {
            return null
          }
        })
        .filter((m: MessageItem | null): m is MessageItem => m !== null)
      const existing = chatSearchResults.value
      const seen = new Set(existing.map((m) => m.id))
      const fresh = mapped.filter((m) => !seen.has(m.id))
      const merged = [...existing, ...fresh]
      chatSearchResults.value = merged
      chatSearchTotal.value =
        typeof u.total_count === 'number' ? u.total_count : merged.length
      const nextFrom = Number(u.next_from_message_id) || 0
      searchNextFrom = nextFrom
      chatSearchHasMore.value = nextFrom > 0 && merged.length < chatSearchTotal.value
      chatSearchLoading.value = false
      chatSearchLoadingMore.value = false
    }
  }

  return {
    searchChatMessages,
    loadMoreChatSearch,
    clearChatSearch,
    applySearchResponse,
    chatSearchLoadingMore,
    chatSearchHasMore,
  }
}
