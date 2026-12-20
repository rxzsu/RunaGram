import { computed, nextTick, ref, watch, type Ref } from 'vue'
import { useTelegramStore, type MessageItem } from '../../stores/telegram'

interface SearchDeps {
  chatMenuOpen: Ref<boolean>
  flashMessage: (id: number, duration?: number) => void
  jumpToMessage: (
    chatId: number,
    target: MessageItem | null | undefined,
    errorText?: string
  ) => void | Promise<void>
}

const SEARCH_PAGE_SIZE = 5

// In-chat search: 5 results per page, server-side TDLib pagination and local
// in-memory matches merged together. Extracted from ChatView.vue.
export function useChatSearch(deps: SearchDeps) {
  const { chatMenuOpen, flashMessage, jumpToMessage } = deps
  const tg = useTelegramStore()
  const chatSearchOpen = ref(false)
  const chatSearchQuery = ref('')
  const chatSearchIdx = ref(0)
  const chatSearchInputRef = ref<HTMLInputElement | null>(null)
  const searchListRef = ref<HTMLElement | null>(null)
  const searchVisibleCount = ref(SEARCH_PAGE_SIZE)
  let chatSearchTimer: ReturnType<typeof setTimeout> | undefined

  const chatSearchMatches = computed(() => {
    const q = chatSearchQuery.value.trim().toLowerCase()
    if (!q) return []
    const seen = new Set<number>()
    const merged: MessageItem[] = []
    for (const m of tg.chatSearchResults) {
      if (!seen.has(m.id)) {
        seen.add(m.id)
        merged.push(m)
      }
    }
    for (let i = tg.activeMessages.length - 1; i >= 0; i--) {
      const m = tg.activeMessages[i]
      if (!seen.has(m.id) && (m.text || '').toLowerCase().includes(q)) {
        seen.add(m.id)
        merged.push(m)
      }
    }
    return merged
  })

  const visibleSearchResults = computed(() =>
    chatSearchMatches.value.slice(0, searchVisibleCount.value)
  )

  const activeMessageCount = computed<number | null>(() => {
    if (!tg.activeChatId) return null
    const key = tg.activeTopicId ? `${tg.activeChatId}:${tg.activeTopicId}` : String(tg.activeChatId)
    const count = tg.chatMessageCounts[key]
    return typeof count === 'number' ? count : null
  })

  function loadMoreSearchResults() {
    if (searchVisibleCount.value < chatSearchMatches.value.length) {
      searchVisibleCount.value += SEARCH_PAGE_SIZE
      return
    }
    if (tg.chatSearchHasMore && !tg.chatSearchLoadingMore) {
      searchVisibleCount.value += SEARCH_PAGE_SIZE
      tg.loadMoreChatSearch()
    }
  }

  function onSearchResultsScroll(e: Event) {
    const el = e.target as HTMLElement | null
    if (!el) return
    if (el.scrollTop + el.clientHeight >= el.scrollHeight - 24) loadMoreSearchResults()
  }

  function scrollToSearchMatch(index: number) {
    const chatId = tg.activeChatId
    const target = chatSearchMatches.value[index]
    if (!chatId || !target) return
    void jumpToMessage(chatId, target, 'Сообщение не удалось загрузить')
  }

  function selectSearchResult(index: number) {
    chatSearchIdx.value = index
    scrollToSearchMatch(index)
  }

  function openChatSearch() {
    chatSearchOpen.value = true
    chatMenuOpen.value = false
    searchVisibleCount.value = SEARCH_PAGE_SIZE
    void nextTick(() => {
      chatSearchInputRef.value?.focus()
      chatSearchInputRef.value?.select()
      if (chatSearchQuery.value.trim() && chatSearchMatches.value.length) {
        chatSearchIdx.value = 0
        scrollToSearchMatch(0)
      }
    })
  }

  function closeChatSearch() {
    chatSearchOpen.value = false
    chatSearchQuery.value = ''
    chatSearchIdx.value = 0
    searchVisibleCount.value = SEARCH_PAGE_SIZE
    if (chatSearchTimer) clearTimeout(chatSearchTimer)
    tg.clearChatSearch()
  }

  function stepChatSearch(delta: number) {
    const list = chatSearchMatches.value
    if (list.length === 0) return
    chatSearchIdx.value = (chatSearchIdx.value + delta + list.length) % list.length
    scrollToSearchMatch(chatSearchIdx.value)
  }

  watch(chatSearchQuery, (val) => {
    chatSearchIdx.value = 0
    searchVisibleCount.value = SEARCH_PAGE_SIZE
    if (chatSearchTimer) clearTimeout(chatSearchTimer)
    const q = val.trim()
    if (!chatSearchOpen.value || !q || !tg.activeChatId) {
      tg.clearChatSearch()
      return
    }
    const chatId = tg.activeChatId
    chatSearchTimer = setTimeout(() => {
      tg.searchChatMessages(chatId, q)
    }, 250)
  })

  watch(() => tg.activeChatId, () => {
    if (chatSearchOpen.value) closeChatSearch()
  })

  return {
    chatSearchOpen,
    chatSearchQuery,
    chatSearchIdx,
    searchVisibleCount,
    chatSearchInputRef,
    searchListRef,
    chatSearchMatches,
    visibleSearchResults,
    activeMessageCount,
    loadMoreSearchResults,
    onSearchResultsScroll,
    selectSearchResult,
    openChatSearch,
    closeChatSearch,
    stepChatSearch,
  }
}
