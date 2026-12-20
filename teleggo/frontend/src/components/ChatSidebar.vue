<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useVirtualizer } from '@tanstack/vue-virtual'
import { useTelegramStore } from '../stores/telegram'
import { useSettingsStore } from '../stores/settings'
import { useI18n } from '../utils/i18n'
import { getInitials } from '../utils/format'
import ChatListItem from './ChatListItem.vue'
import SettingsModal from './SettingsModal.vue'

const tg = useTelegramStore()
const settings = useSettingsStore()
const { t } = useI18n()

function startResize(e: MouseEvent) {
  e.preventDefault()
  const startX = e.clientX
  const startW = settings.state.sidebarWidth
  const onMove = (ev: MouseEvent) => {
    settings.state.sidebarWidth = Math.max(240, Math.min(440, startW + (ev.clientX - startX)))
  }
  const onUp = () => {
    window.removeEventListener('mousemove', onMove)
    window.removeEventListener('mouseup', onUp)
  }
  window.addEventListener('mousemove', onMove)
  window.addEventListener('mouseup', onUp)
}
const showSettings = ref(false)
const archiveExpanded = ref(false)

const listEmpty = computed(
  () => tg.sortedChats.length === 0 && !(tg.activeTab === 'all' && tg.archivedChats.length > 0 && !tg.searchQuery)
)

const myAvatar = computed(() => (tg.me ? tg.userAvatars[tg.me.id] || tg.profiles[tg.me.id]?.avatarUrl : undefined))

// Virtualize the chat list so only the visible rows (+ overscan) stay in the DOM.
const listRef = ref<HTMLElement | null>(null)
const chatVirtualizer = useVirtualizer(
  computed(() => ({
    count: tg.sortedChats.length,
    getScrollElement: () => listRef.value,
    estimateSize: () => 64,
    overscan: 6,
    getItemKey: (index: number) => tg.sortedChats[index]?.id ?? index,
  }))
)
const virtualChats = computed(() => chatVirtualizer.value.getVirtualItems())

watch([() => tg.activeTab, () => tg.searchQuery], () => {
  if (listRef.value) listRef.value.scrollTop = 0
})
</script>

<template>
  <aside
    :style="{ width: `${settings.state.sidebarWidth}px` }"
    class="sidebar-canvas relative flex shrink-0 flex-col border-r border-white/[0.05] p-3"
  >
    <div
      @mousedown="startResize"
      class="absolute bottom-3 right-0 top-3 z-20 w-1 cursor-col-resize rounded-full transition hover:bg-[#0a84ff]/50"
      title="Изменить ширину"
    />
    <div class="mb-2.5 flex items-center gap-2">
      <div
        data-glass="panel"
        class="glass-island glass-island-thin flex flex-1 items-center gap-2 rounded-full bg-[#1c1c22]/70 px-3.5 py-2.5 text-xs text-white/70"
      >
        <svg class="h-4 w-4 shrink-0 text-white/40" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <circle cx="11" cy="11" r="8" />
          <path d="M21 21l-4.35-4.35" stroke-linecap="round" />
        </svg>
        <input
          v-model="tg.searchQuery"
          data-search-input
          type="text"
          :placeholder="t('Поиск', 'Search')"
          title="Enter — поиск по всем сообщениям"
          class="w-full bg-transparent text-[13px] text-white outline-none placeholder:text-white/35"
          @keydown.enter.prevent="tg.openGlobalSearch(tg.searchQuery)"
        />
      </div>
      <button
        @click="showSettings = !showSettings"
        :class="[
          'flex h-9 w-9 shrink-0 items-center justify-center rounded-full transition active:scale-95',
          showSettings ? 'bg-[#0a84ff] text-white' : 'bg-white/[0.06] text-white/60 hover:bg-white/[0.12] hover:text-white',
        ]"
        :title="t('Настройки', 'Settings')"
      >
        <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">
          <circle cx="12" cy="12" r="3" />
          <path d="M19.4 15a1.65 1.65 0 00.33 1.82l.06.06a2 2 0 010 2.83 2 2 0 01-2.83 0l-.06-.06a1.65 1.65 0 00-1.82-.33 1.65 1.65 0 00-1 1.51V21a2 2 0 01-4 0v-.09A1.65 1.65 0 009 19.4a1.65 1.65 0 00-1.82.33l-.06.06a2 2 0 01-2.83-2.83l.06-.06a1.65 1.65 0 00.33-1.82 1.65 1.65 0 00-1.51-1H3a2 2 0 010-4h.09A1.65 1.65 0 004.6 9a1.65 1.65 0 00-.33-1.82l-.06-.06a2 2 0 012.83-2.83l.06.06a1.65 1.65 0 001.82.33H9a1.65 1.65 0 001-1.51V3a2 2 0 014 0v.09a1.65 1.65 0 001 1.51 1.65 1.65 0 001.82-.33l.06-.06a2 2 0 012.83 2.83l-.06.06a1.65 1.65 0 00-.33 1.82V9a1.65 1.65 0 001.51 1H21a2 2 0 010 4h-.09a1.65 1.65 0 00-1.51 1z" />
        </svg>
      </button>
    </div>

    <div v-if="showSettings" class="mb-2.5 space-y-2.5 rounded-[22px] border border-white/10 bg-[#1c1c22]/85 p-3 shadow-2xl backdrop-blur-2xl">
      <button
        v-if="tg.me"
        type="button"
        class="flex w-full items-center gap-2.5 border-b border-white/[0.07] pb-2.5 text-left transition hover:opacity-80"
        title="Открыть мой профиль"
        @click="showSettings = false; tg.openUserProfile(tg.me.id)"
      >
        <img
          v-if="myAvatar"
          :src="myAvatar"
          :alt="tg.me.name"
          class="h-9 w-9 shrink-0 rounded-full object-cover"
        />
        <div
          v-else
          class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-[#0a84ff]/20 text-xs font-semibold text-[#64d2ff]"
        >
          {{ getInitials(tg.me.name) }}
        </div>
        <div class="min-w-0 flex-1">
          <div class="truncate text-xs font-semibold text-white">{{ tg.me.name }}</div>
          <div class="truncate text-[11px] text-white/45">
            {{ tg.me.username ? `@${tg.me.username}` : tg.me.phone }}
          </div>
        </div>
      </button>
      <button
        @click="showSettings = false; tg.logout()"
        class="w-full rounded-full bg-[#ff453a]/12 py-2 text-xs font-medium text-[#ff5b52] transition hover:bg-[#ff453a]/20"
      >
        Выйти из аккаунта
      </button>
    </div>

    <nav
      data-glass="tabs"
      class="glass-island glass-tabs mb-2.5 grid grid-cols-2 gap-1 rounded-full p-1 text-xs font-medium"
      role="tablist"
    >
      <button
        type="button"
        role="tab"
        :aria-selected="tg.activeTab === 'all'"
        @click="tg.selectFolder(null)"
        :class="[
          'flex items-center justify-center gap-1.5 whitespace-nowrap rounded-full py-1.5 transition',
          tg.activeTab === 'all' ? 'active text-white' : 'text-white/55 hover:text-white/85',
        ]"
      >
        <span>{{ t('Все чаты', 'All Chats') }}</span>
        <span
          v-if="tg.totalUnread > 0"
          class="rounded-full bg-white/[0.14] px-1.5 py-0.5 text-[10px] font-semibold leading-none tabular-nums text-white/85"
        >
          {{ tg.totalUnread }}
        </span>
      </button>
      <button
        type="button"
        role="tab"
        :aria-selected="tg.activeTab === 'private'"
        @click="tg.activeFolderId = null; tg.activeTab = 'private'"
        :class="[
          'flex items-center justify-center whitespace-nowrap rounded-full py-1.5 transition',
          tg.activeTab === 'private' ? 'active text-white' : 'text-white/55 hover:text-white/85',
        ]"
      >
        {{ t('Личные', 'Private') }}
      </button>
    </nav>

    <div
      v-if="tg.chatFolders.length"
      class="mb-2.5 flex gap-1.5 overflow-x-auto pb-0.5 text-[11px]"
    >
      <button
        v-for="folder in [{ id: 0, name: t('Все', 'All') }, ...tg.chatFolders]"
        :key="folder.id"
        type="button"
        @click="tg.selectFolder(folder.id || null)"
        :class="[
          'shrink-0 rounded-full px-2.5 py-1 font-medium transition',
          (folder.id ? tg.activeFolderId === folder.id : tg.activeTab === 'all' && !tg.activeFolderId)
            ? 'bg-[#0a84ff]/25 text-white'
            : 'bg-white/[0.05] text-white/55 hover:bg-white/[0.1] hover:text-white/85',
        ]"
      >
        {{ folder.name }}
      </button>
    </div>

    <template v-if="tg.activeForumChatId">
      <div class="mb-2.5 flex items-center gap-2.5 px-1">
        <button
          @click="tg.activeForumChatId = null"
          class="flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-white/[0.06] text-white/75 transition hover:bg-white/[0.1]"
        >
          ‹
        </button>
        <div class="min-w-0 flex-1">
          <div class="truncate text-[14px] font-semibold text-white">
            {{ tg.sortedChats.find((c) => c.id === tg.activeForumChatId)?.title || 'Форум' }}
          </div>
          <div class="text-[11px] text-white/45">Темы</div>
        </div>
      </div>

      <div class="flex-1 space-y-1 overflow-y-auto px-0.5 pr-1">
        <button
          v-for="topic in tg.topics[tg.activeForumChatId] || []"
          :key="topic.id"
          @click="tg.selectTopic(tg.activeForumChatId!, topic.id)"
          :class="[
            'flex w-full items-center gap-3 rounded-[18px] px-2.5 py-2 text-left transition-colors',
            tg.activeTopicId === topic.id ? 'bg-[#0a84ff]/18 text-white' : 'text-white/85 hover:bg-white/[0.05]',
          ]"
        >
          <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-full bg-white/[0.07] text-xs font-semibold text-white/70">
            #
          </div>
          <div class="min-w-0 flex-1">
            <div class="flex items-center justify-between gap-2">
              <span class="truncate text-[13px] font-medium">{{ topic.name }}</span>
              <span v-if="topic.unreadCount" class="shrink-0 rounded-full bg-white/[0.12] px-2 py-0.5 text-[10px] font-semibold leading-none text-white/70">
                {{ topic.unreadCount }}
              </span>
            </div>
            <p class="mt-0.5 flex min-w-0 items-center gap-1.5 text-xs text-white/45">
              <img v-if="topic.lastMessagePhotoUrl" :src="topic.lastMessagePhotoUrl" alt="" class="h-4 w-4 shrink-0 rounded object-cover" />
              <span class="truncate">{{ topic.lastMessage || (topic.lastMessagePhotoUrl ? '' : 'Нет сообщений') }}</span>
            </p>
          </div>
        </button>
      </div>
    </template>

    <div v-else ref="listRef" class="flex-1 overflow-y-auto px-0.5 pr-1">
      <template v-if="tg.activeTab === 'all' && tg.archivedChats.length > 0 && !tg.searchQuery">
        <button
          type="button"
          class="flex w-full items-center gap-3 rounded-[18px] px-2.5 py-2 text-left transition-colors hover:bg-white/[0.05]"
          :aria-expanded="archiveExpanded"
          :title="archiveExpanded ? 'Свернуть архив' : 'Открыть архив'"
          @click="archiveExpanded = !archiveExpanded"
        >
          <div class="flex h-11 w-11 shrink-0 items-center justify-center rounded-full bg-white/[0.07] text-white/70">
            <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round">
              <path d="M4 8h16v11a2 2 0 01-2 2H6a2 2 0 01-2-2V8z" />
              <path d="M3 4h18v4H3z" />
              <path d="M10 12h4" />
            </svg>
          </div>
          <div class="min-w-0 flex-1">
            <div class="flex items-center justify-between gap-2">
              <span class="flex items-center gap-1.5 text-[14px] font-medium text-white">
                Архив
                <span class="rounded-full bg-white/[0.08] px-1.5 py-0.5 text-[10px] font-semibold leading-none text-white/55">
                  {{ tg.archivedChats.length }}
                </span>
              </span>
              <span class="flex shrink-0 items-center gap-1.5">
                <span
                  v-if="tg.archivedUnread > 0"
                  class="min-w-[20px] rounded-full bg-white/[0.12] px-2 py-0.5 text-center text-[11px] font-semibold leading-[15px] text-white/70"
                >
                  {{ tg.archivedUnread }}
                </span>
                <svg
                  :class="[
                    'h-3.5 w-3.5 text-white/35 transition-transform duration-200',
                    archiveExpanded ? 'rotate-180' : '',
                  ]"
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  stroke-width="2.2"
                >
                  <path d="M6 9l6 6 6-6" stroke-linecap="round" stroke-linejoin="round" />
                </svg>
              </span>
            </div>
            <p class="mt-0.5 truncate text-xs text-white/45">
              {{ archiveExpanded ? 'Нажми, чтобы свернуть' : tg.archivedPreview }}
            </p>
          </div>
        </button>

        <Transition name="status-fade">
          <div
            v-if="archiveExpanded"
            class="mb-1 space-y-1 rounded-[20px] border border-white/[0.06] bg-white/[0.025] p-1.5"
          >
            <ChatListItem v-for="chat in tg.archivedChats" :key="chat.id" :chat="chat" />
            <button
              type="button"
              class="flex w-full items-center justify-center gap-1.5 rounded-xl py-1.5 text-[11px] font-medium text-white/40 transition hover:bg-white/[0.05] hover:text-white/70"
              @click="archiveExpanded = false"
            >
              Свернуть архив
            </button>
          </div>
        </Transition>
      </template>

      <div
        v-if="tg.sortedChats.length > 0"
        class="relative w-full"
        :style="{ height: `${chatVirtualizer.getTotalSize()}px` }"
      >
        <div
          v-for="virtualRow in virtualChats"
          :key="String(virtualRow.key)"
          class="absolute left-0 top-0 w-full pb-1"
          :style="{ transform: `translateY(${virtualRow.start}px)` }"
        >
          <ChatListItem
            v-if="tg.sortedChats[virtualRow.index]"
            :chat="tg.sortedChats[virtualRow.index]"
          />
        </div>
      </div>

      <div v-if="listEmpty" class="flex flex-col items-center justify-center px-6 py-14 text-center">
        <div class="flex h-12 w-12 items-center justify-center rounded-full bg-white/[0.05] text-white/30">
          <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
            <path d="M21 12a8 8 0 01-8 8H7l-4 3V12a8 8 0 018-8h2a8 8 0 018 8z" />
          </svg>
        </div>
        <p class="mt-3 text-[13px] text-white/55">
          {{ tg.searchQuery ? 'Ничего не найдено' : 'Чатов пока нет' }}
        </p>
        <p v-if="tg.searchQuery" class="mt-1 text-[11px] text-white/30">Попробуй изменить запрос</p>
      </div>
    </div>

    <SettingsModal :open="showSettings" @close="showSettings = false" />
  </aside>
</template>
