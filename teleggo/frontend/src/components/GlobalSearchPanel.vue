<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useTelegramStore, type MessageItem } from '../stores/telegram'
import { formatTime } from '../utils/format'
import { renderEmojiText } from '../utils/emoji'
import { isShortcut } from '../utils/shortcuts'

const tg = useTelegramStore()
const input = ref<HTMLInputElement | null>(null)
const resultsRef = ref<HTMLElement | null>(null)
const activeIndex = ref(0)

const canLoadMore = computed(
  () => tg.globalSearchResults.length > 0 && tg.globalSearchResults.length < tg.globalSearchTotal
)

function submit() {
  tg.searchGlobal(tg.globalSearchQuery)
}

function onScroll() {
  const el = resultsRef.value
  if (!el || !canLoadMore.value || tg.globalSearchLoadingMore) return
  if (el.scrollTop + el.clientHeight >= el.scrollHeight - 24) {
    tg.loadMoreGlobalSearch(tg.globalSearchQuery)
  }
}

function move(active: boolean) {
  const list = tg.globalSearchResults
  if (!list.length) return
  activeIndex.value = (activeIndex.value + (active ? 1 : -1) + list.length) % list.length
  const el = resultsRef.value?.querySelectorAll<HTMLElement>('[data-search-result]')[activeIndex.value]
  el?.scrollIntoView({ block: 'nearest' })
}

function onKeydown(e: KeyboardEvent) {
  if (isShortcut(e, 'Escape')) {
    tg.closeGlobalSearch()
    return
  }
  if (e.key === 'ArrowDown') { e.preventDefault(); move(true); return }
  if (e.key === 'ArrowUp') { e.preventDefault(); move(false); return }
  if (e.key === 'Enter' && document.activeElement?.closest('[data-search-result]')) {
    e.preventDefault()
    const target = tg.globalSearchResults[activeIndex.value]
    if (target) open(target)
    return
  }
  if (e.key === 'Enter' && tg.globalSearchQuery.trim()) {
    e.preventDefault()
    submit()
    return
  }
}

function open(m: MessageItem) {
  void tg.gotoGlobalSearchResult(m)
}

watch(
  () => tg.globalSearchOpen,
  async (open) => {
    if (!open) return
    await nextTick()
    input.value?.focus()
  }
)

onMounted(() => window.addEventListener('keydown', onKeydown, true))
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown, true))
</script>

<template>
  <div
    class="absolute inset-0 z-40 flex items-start justify-center bg-black/45 pt-20 backdrop-blur-sm"
    @click.self="tg.closeGlobalSearch"
  >
    <div
      data-glass="panel"
      class="glass-island glass-island-thin flex max-h-[70vh] w-full max-w-[640px] flex-col overflow-hidden rounded-[24px] border border-white/10 bg-[#1c1c22]/95 shadow-2xl"
    >
      <div class="flex items-center gap-2 border-b border-white/[0.07] px-4 py-3">
        <svg class="h-4 w-4 shrink-0 text-white/40" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <circle cx="11" cy="11" r="8" />
          <path d="M21 21l-4.35-4.35" stroke-linecap="round" />
        </svg>
        <input
          ref="input"
          v-model="tg.globalSearchQuery"
          type="text"
          placeholder="Поиск по всем сообщениям"
          class="min-w-0 flex-1 bg-transparent text-[13px] text-white outline-none placeholder:text-white/35"
          @keydown.enter.prevent="submit"
        />
        <button
          type="button"
          class="rounded-full bg-white/[0.07] px-2.5 py-1 text-[11px] text-white/70 transition hover:bg-white/[0.13] hover:text-white"
          @click="tg.closeGlobalSearch"
        >
          Esc
        </button>
      </div>

      <div class="flex items-center justify-between border-b border-white/[0.05] px-4 py-1.5 text-[11px] text-white/50">
        <span>
          {{ tg.globalSearchLoading ? 'Ищем…' : `Найдено: ${tg.globalSearchTotal}` }}
        </span>
        <span v-if="tg.globalSearchResults.length">Показано: {{ tg.globalSearchResults.length }}</span>
      </div>

      <div class="flex items-center justify-between border-b border-white/[0.05] px-4 py-1 text-[10px] text-white/35">
        <span>↑↓ — навигация · Enter — открыть · Esc — закрыть</span>
        <span>Ctrl+K — этот поиск</span>
      </div>

      <div class="flex items-center justify-between border-b border-white/[0.05] px-4 py-1 text-[10px] text-white/35">
        <span>↑↓ — навигация · Enter — открыть · Esc — закрыть</span>
        <span>Ctrl+K — этот поиск</span>
      </div>

      <div ref="resultsRef" class="min-h-[120px] flex-1 overflow-y-auto p-1.5" @scroll="onScroll">
        <div
          v-if="tg.globalSearchLoading && !tg.globalSearchResults.length"
          class="px-3 py-8 text-center text-xs text-white/45"
        >
          Ищем по всем чатам…
        </div>
        <div
          v-else-if="!tg.globalSearchResults.length"
          class="px-3 py-8 text-center text-xs text-white/45"
        >
          {{ tg.globalSearchQuery.trim() ? 'Ничего не найдено' : 'Введи запрос и нажми Enter' }}
        </div>
        <button
          v-for="(m, i) in tg.globalSearchResults"
          :key="`${m.chatId}:${m.id}`"
          data-search-result
          type="button"
          :class="[
            'flex w-full flex-col gap-0.5 rounded-[14px] px-2.5 py-2 text-left transition',
            activeIndex === i ? 'bg-[#0a84ff]/20' : 'hover:bg-white/[0.06]',
          ]"
          @click="open(m)"
        >
          <span class="flex items-center justify-between gap-2 text-[11px] text-white/50">
            <span class="flex min-w-0 items-center gap-1.5">
              <span class="truncate font-medium text-[#64d2ff]">{{ tg.chats[m.chatId]?.title || 'Чат' }}</span>
              <span v-if="m.senderName" class="truncate">· {{ m.senderName }}</span>
            </span>
            <span class="shrink-0 tabular-nums">{{ formatTime(m.date) }}</span>
          </span>
          <span
            class="line-clamp-2 break-words text-[12.5px] text-white/85"
            v-html="renderEmojiText(m.text || (m.photoUrl ? 'Фото' : m.isVideo ? 'Видео' : 'Сообщение'))"
          />
        </button>
        <button
          v-if="canLoadMore"
          type="button"
          class="mt-1 w-full rounded-xl bg-white/[0.05] py-1.5 text-[11px] font-medium text-white/65 transition hover:bg-white/[0.1] hover:text-white"
          @click="tg.loadMoreGlobalSearch(tg.globalSearchQuery)"
        >
          {{ tg.globalSearchLoadingMore ? 'Загружаем…' : 'Показать ещё' }}
        </button>
      </div>
    </div>
  </div>
</template>
