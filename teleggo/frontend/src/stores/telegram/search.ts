import type { Ref } from 'vue'
import { TeleggoService } from '../../../bindings/teleggo'
import type { MessageItem } from './types'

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

  function searchChatMessages(chatId: number, query: string) {
    const q = query.trim()
    const seq = ++chatSearchSeq
    if (!chatId || !q) {
      chatSearchResults.value = []
      chatSearchTotal.value = 0
      chatSearchLoading.value = false
      return
    }
    chatSearchLoading.value = true
    void TeleggoService.SendRaw(
      JSON.stringify({
        '@type': 'searchChatMessages',
        chat_id: chatId,
        topic_id: activeTopicId.value
          ? { '@type': 'messageTopicForum', forum_topic_id: activeTopicId.value }
          : undefined,
        query: q,
        from_message_id: 0,
        offset: 0,
        limit: 50,
        '@extra': `search:${chatId}:${seq}`,
      })
    )
    setTimeout(() => {
      if (seq === chatSearchSeq) chatSearchLoading.value = false
    }, 5000)
  }

  function clearChatSearch() {
    chatSearchSeq++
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
      chatSearchResults.value = arr
        .filter((m: any) => !!m)
        .map((m: any) => {
          try {
            return mapMessage(m)
          } catch {
            return null
          }
        })
        .filter((m: MessageItem | null): m is MessageItem => m !== null)
      chatSearchTotal.value =
        typeof u.total_count === 'number' ? u.total_count : chatSearchResults.value.length
      chatSearchLoading.value = false
    }
  }

  return {
    searchChatMessages,
    clearChatSearch,
    applySearchResponse,
  }
}
