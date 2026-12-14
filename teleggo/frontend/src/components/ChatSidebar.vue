<script setup lang="ts">
import { ref } from 'vue'
import { useTelegramStore } from '../stores/telegram'
import { getInitials } from '../utils/format'

const tg = useTelegramStore()
const showSettings = ref(false)

const isChatOnline = (chat: { privateUserId?: number }) =>
  !!chat.privateUserId && tg.userStatuses[chat.privateUserId] === 'в сети'
</script>

<template>
  <aside class="flex w-[340px] shrink-0 flex-col border-r border-white/6 bg-[#111114] p-3">
    <div class="mb-2.5 flex items-center gap-2">
      <div class="flex flex-1 items-center gap-2 rounded-full bg-white/[0.06] px-3.5 py-2 text-xs text-white/70 focus-within:bg-white/[0.09]">
        <svg class="h-3.5 w-3.5 shrink-0 text-white/40" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <circle cx="11" cy="11" r="8" />
          <path d="M21 21l-4.35-4.35" stroke-linecap="round" />
        </svg>
        <input
          v-model="tg.searchQuery"
          data-search-input
          type="text"
          placeholder="Поиск"
          class="w-full bg-transparent text-[13px] text-white outline-none placeholder:text-white/35"
        />
      </div>
      <button
        @click="showSettings = !showSettings"
        :class="[
          'flex h-8 w-8 shrink-0 items-center justify-center rounded-full transition',
          showSettings ? 'bg-[#0a84ff] text-white' : 'bg-white/[0.06] text-white/65 hover:bg-white/12 hover:text-white',
        ]"
        title="Настройки"
      >
        <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">
          <circle cx="12" cy="12" r="3" />
          <path d="M19.4 15a1.65 1.65 0 00.33 1.82l.06.06a2 2 0 010 2.83 2 2 0 01-2.83 0l-.06-.06a1.65 1.65 0 00-1.82-.33 1.65 1.65 0 00-1 1.51V21a2 2 0 01-4 0v-.09A1.65 1.65 0 009 19.4a1.65 1.65 0 00-1.82.33l-.06.06a2 2 0 01-2.83-2.83l.06-.06a1.65 1.65 0 00.33-1.82 1.65 1.65 0 00-1.51-1H3a2 2 0 010-4h.09A1.65 1.65 0 004.6 9a1.65 1.65 0 00-.33-1.82l-.06-.06a2 2 0 012.83-2.83l.06.06a1.65 1.65 0 001.82.33H9a1.65 1.65 0 001-1.51V3a2 2 0 014 0v.09a1.65 1.65 0 001 1.51 1.65 1.65 0 001.82-.33l.06-.06a2 2 0 012.83 2.83l-.06.06a1.65 1.65 0 00-.33 1.82V9a1.65 1.65 0 001.51 1H21a2 2 0 010 4h-.09a1.65 1.65 0 00-1.51 1z" />
        </svg>
      </button>
    </div>

    <div v-if="showSettings" class="ios-glass mb-2.5 space-y-2.5 rounded-2xl border border-white/10 p-3 shadow-xl">
      <button
        v-if="tg.me"
        type="button"
        class="flex w-full items-center gap-2.5 border-b border-white/8 pb-2.5 text-left transition hover:opacity-80"
        title="Открыть мой профиль"
        @click="showSettings = false; tg.openUserProfile(tg.me.id)"
      >
        <div class="flex h-9 w-9 items-center justify-center rounded-full bg-[#0a84ff]/20 text-xs font-semibold text-[#0a84ff]">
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
        class="w-full rounded-xl bg-[#ff453a]/15 py-2 text-xs font-medium text-[#ff453a] transition hover:bg-[#ff453a]/25"
      >
        Выйти из аккаунта
      </button>
    </div>

    <div v-if="tg.activeTab === 'archive'" class="mb-2.5 flex items-center gap-2 px-1">
      <button
        @click="tg.activeTab = 'all'"
        class="flex items-center gap-1.5 rounded-full bg-white/[0.07] px-3 py-1.5 text-xs font-medium text-white/85 transition hover:bg-white/12"
      >
        ← Все чаты
      </button>
      <span class="text-xs font-semibold text-white/60">Архив</span>
    </div>
    <div v-else class="mb-2.5 grid grid-cols-2 gap-1 rounded-full bg-white/[0.05] p-1 text-xs font-medium">
      <button
        @click="tg.activeTab = 'all'"
        :class="[
          'flex items-center justify-center gap-1.5 rounded-full py-1.5 transition',
          tg.activeTab === 'all' ? 'bg-white/12 text-white' : 'text-white/55 hover:text-white/85',
        ]"
      >
        <span>Все чаты</span>
        <span v-if="tg.totalUnread > 0" class="rounded-full bg-white/15 px-1.5 py-0.2 text-[10px] font-semibold">
          {{ tg.totalUnread }}
        </span>
      </button>
      <button
        @click="tg.activeTab = 'private'"
        :class="[
          'rounded-full py-1.5 transition',
          tg.activeTab === 'private' ? 'bg-white/12 text-white' : 'text-white/55 hover:text-white/85',
        ]"
      >
        Личные
      </button>
    </div>

    <template v-if="tg.activeForumChatId">
      <div class="mb-2.5 flex items-center gap-2.5 px-1">
        <button
          @click="tg.activeForumChatId = null"
          class="flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-white/[0.07] text-white/80 transition hover:bg-white/12"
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

      <div class="flex-1 space-y-1 overflow-y-auto pr-1">
        <button
          v-for="topic in tg.topics[tg.activeForumChatId] || []"
          :key="topic.id"
          @click="tg.selectTopic(tg.activeForumChatId!, topic.id)"
          :class="[
            'flex w-full items-center gap-3 rounded-2xl px-2.5 py-2 text-left transition',
            tg.activeTopicId === topic.id ? 'bg-[#0a84ff]/20 text-white' : 'hover:bg-white/[0.05] text-white/85',
          ]"
        >
          <div class="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl bg-white/[0.07] text-xs font-semibold text-white/70">
            #
          </div>
          <div class="min-w-0 flex-1">
            <div class="flex items-center justify-between gap-2">
              <span class="truncate text-[13px] font-medium">{{ topic.name }}</span>
              <span v-if="topic.unreadCount" class="shrink-0 rounded-full bg-[#0a84ff] px-2 py-0.5 text-[10px] font-semibold text-white">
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

    <div v-else class="flex-1 space-y-1 overflow-y-auto pr-1">
      <button
        v-if="tg.activeTab === 'all' && tg.archivedChats.length > 0 && !tg.searchQuery"
        @click="tg.activeTab = 'archive'"
        class="flex w-full items-center gap-3 rounded-2xl px-2.5 py-2 text-left transition hover:bg-white/[0.05]"
      >
        <div class="flex h-11 w-11 shrink-0 items-center justify-center rounded-full bg-[#0a84ff] text-white">
          <svg class="h-5 w-5" viewBox="0 0 24 24" fill="currentColor">
            <path d="M12 17.5L6.5 12H10v-2h4v2h3.5L12 17.5zM5.12 5l.81-1h12l.94 1H5.12zM20.54 5.23l-.81-.97A2 2 0 0018.47 4H5.53a2 2 0 00-1.26.26l-.81.97A2 2 0 003 6.5V19a2 2 0 002 2h14a2 2 0 002-2V6.5a2 2 0 00-.46-1.27z"/>
          </svg>
        </div>
        <div class="min-w-0 flex-1">
          <div class="flex items-center justify-between gap-2">
            <span class="text-[14px] font-medium text-white">Архив</span>
            <span v-if="tg.archivedUnread > 0" class="shrink-0 rounded-full bg-white/15 px-2 py-0.5 text-[11px] font-semibold text-white/80">
              {{ tg.archivedUnread }}
            </span>
          </div>
          <p class="mt-0.5 truncate text-xs text-white/45">{{ tg.archivedPreview }}</p>
        </div>
      </button>

      <div
        v-for="chat in tg.sortedChats"
        :key="chat.id"
        :class="[
          'group flex w-full items-center gap-3 rounded-2xl px-2.5 py-2 transition',
          tg.activeChatId === chat.id ? 'bg-[#0a84ff]/20 text-white' : 'hover:bg-white/[0.05] text-white/85',
        ]"
      >
        <button
          type="button"
          :class="[
            'relative h-11 w-11 shrink-0 rounded-full transition',
            chat.isPrivate ? 'hover:ring-2 hover:ring-[#0a84ff]/60' : '',
          ]"
          :title="chat.isPrivate ? 'Открыть профиль' : chat.title"
          @click.stop="chat.privateUserId ? tg.openUserProfile(chat.privateUserId) : tg.selectChat(chat.id)"
        >
          <img
            v-if="chat.avatarUrl"
            :src="chat.avatarUrl"
            :alt="chat.title"
            class="h-11 w-11 rounded-full object-cover transition-opacity duration-300"
          />
          <span
            v-else
            class="flex h-11 w-11 items-center justify-center rounded-full bg-gradient-to-br from-white/15 to-white/5 text-xs font-semibold text-white/90"
          >
            {{ getInitials(chat.title) }}
          </span>
          <Transition name="status-dot">
            <span
              v-if="isChatOnline(chat)"
              class="absolute -bottom-0.5 -right-0.5 h-3 w-3 rounded-full border-2 border-[#111114] bg-[#30d158]"
              title="В сети"
            />
          </Transition>
        </button>
        <button
          type="button"
          class="min-w-0 flex-1 text-left"
          @click="tg.selectChat(chat.id)"
        >
          <span class="flex items-center justify-between gap-2">
            <span class="truncate text-[14px] font-medium">{{ chat.title }}</span>
            <span class="flex shrink-0 items-center gap-1.5">
              <svg v-if="chat.isPinned" class="h-3.5 w-3.5 text-white/35" viewBox="0 0 24 24" fill="currentColor">
                <path d="M16 12V4h1V2H7v2h1v8l-2 2v2h5.2v6h1.6v-6H18v-2l-2-2z" />
              </svg>
              <span v-if="chat.unreadCount" class="rounded-full bg-[#0a84ff] px-2 py-0.5 text-[11px] font-semibold text-white">
                {{ chat.unreadCount }}
              </span>
            </span>
          </span>
          <span class="mt-0.5 flex min-w-0 items-center gap-1.5 text-xs text-white/45">
            <img
              v-if="chat.lastMessagePhotoUrl && !tg.typingChats[chat.id]"
              :src="chat.lastMessagePhotoUrl"
              alt=""
              class="h-4 w-4 shrink-0 rounded object-cover"
            />
            <span
              :class="['truncate transition-colors duration-300', tg.typingChats[chat.id] ? 'text-[#0a84ff]' : '']"
            >
              {{ tg.typingChats[chat.id] || chat.lastMessage || (chat.lastMessagePhotoUrl ? '' : 'Нет сообщений') }}
            </span>
          </span>
        </button>
      </div>
    </div>
  </aside>
</template>
