<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useTelegramStore, type ChatItem } from '../stores/telegram'
import { formatTime, getInitials } from '../utils/format'
import { renderEmojiText } from '../utils/emoji'
import ChatActionLabel from './ChatActionLabel.vue'

const props = defineProps<{ chat: ChatItem }>()
const tg = useTelegramStore()

const rootEl = ref<HTMLElement | null>(null)
let visibilityObserver: IntersectionObserver | null = null

const menu = ref<{ x: number; y: number } | null>(null)
const menuEl = ref<HTMLElement | null>(null)
const deleteArmed = ref(false)

const isSelfChat = computed(
  () => !!props.chat.privateUserId && props.chat.privateUserId === tg.me?.id
)
const canOpenProfile = computed(() => !!props.chat.privateUserId && !isSelfChat.value)

const isOnline = () =>
  !isSelfChat.value &&
  !!props.chat.privateUserId &&
  tg.userStatuses[props.chat.privateUserId] === 'в сети'

onMounted(() => {
  if (props.chat.avatarUrl) return
  // Decode avatars only for rows that are actually on screen. Doing it for
  // every chat during startup flooded the IPC bridge with base64 reads.
  if (typeof IntersectionObserver === 'undefined') {
    tg.ensureChatAvatar(props.chat.id)
    return
  }
  visibilityObserver = new IntersectionObserver(
    (entries) => {
      if (entries.some((e) => e.isIntersecting)) {
        tg.ensureChatAvatar(props.chat.id)
        visibilityObserver?.disconnect()
        visibilityObserver = null
      }
    },
    { rootMargin: '400px' }
  )
  if (rootEl.value) visibilityObserver.observe(rootEl.value)
})

onBeforeUnmount(() => {
  visibilityObserver?.disconnect()
  visibilityObserver = null
  removeMenuListeners()
})

function openMenu(e: MouseEvent) {
  const width = 220
  const height = 292
  const x = Math.max(8, Math.min(e.clientX, window.innerWidth - width - 8))
  const y = Math.max(8, Math.min(e.clientY, window.innerHeight - height - 8))
  deleteArmed.value = false
  menu.value = { x, y }
  window.addEventListener('mousedown', onOutsideClick, true)
  window.addEventListener('keydown', onMenuKey)
  window.addEventListener('blur', closeMenu)
  window.addEventListener('scroll', closeMenu, true)
  window.addEventListener('resize', closeMenu)
}

function removeMenuListeners() {
  window.removeEventListener('mousedown', onOutsideClick, true)
  window.removeEventListener('keydown', onMenuKey)
  window.removeEventListener('blur', closeMenu)
  window.removeEventListener('scroll', closeMenu, true)
  window.removeEventListener('resize', closeMenu)
}

function closeMenu() {
  menu.value = null
  deleteArmed.value = false
  removeMenuListeners()
}

function onOutsideClick(e: MouseEvent) {
  if (menuEl.value && e.target instanceof Node && menuEl.value.contains(e.target)) return
  closeMenu()
}

function onMenuKey(e: KeyboardEvent) {
  if (e.key === 'Escape') closeMenu()
}

function runAction(kind: 'pin' | 'mute' | 'unread' | 'archive') {
  const id = props.chat.id
  closeMenu()
  if (kind === 'pin') void tg.toggleChatPin(id)
  else if (kind === 'mute') void tg.toggleMute(id)
  else if (kind === 'unread') void tg.toggleChatUnread(id)
  else void tg.toggleArchive(id)
}

function onDeleteClick() {
  if (!deleteArmed.value) {
    deleteArmed.value = true
    return
  }
  const id = props.chat.id
  closeMenu()
  void tg.deleteChat(id)
}

function formatChatListDate(ts?: number): string {
  if (!ts) return ''
  const d = new Date(ts * 1000)
  const now = new Date()
  if (
    d.getFullYear() === now.getFullYear() &&
    d.getMonth() === now.getMonth() &&
    d.getDate() === now.getDate()
  ) {
    return formatTime(ts)
  }
  const dd = String(d.getDate()).padStart(2, '0')
  const mm = String(d.getMonth() + 1).padStart(2, '0')
  return `${dd}.${mm}.${d.getFullYear()}`
}

const lastMessageIsRead = computed(() => {
  if (!props.chat.lastMessageOutgoing || !props.chat.lastMessageId) return false
  return props.chat.lastReadOutboxMessageId >= props.chat.lastMessageId
})

const menuItemClass =
  'flex w-full items-center gap-2.5 rounded-[15px] px-2.5 py-2 text-left text-white/85 transition hover:bg-white/[0.07] hover:text-white'
</script>

<template>
  <div
    ref="rootEl"
    :class="[
      'chat-row group flex w-full items-center gap-3 rounded-[20px] px-2.5 py-2.5 transition-colors',
      tg.activeChatId === chat.id
        ? 'bg-[#0a84ff]/18 text-white'
        : 'text-white/85 hover:bg-white/[0.05]',
    ]"
    @contextmenu.prevent.stop="openMenu"
  >
    <button
      type="button"
      :class="[
        'relative h-12 w-12 shrink-0 rounded-full transition',
        canOpenProfile ? 'hover:ring-2 hover:ring-[#0a84ff]/60' : '',
      ]"
      :title="canOpenProfile ? 'Открыть профиль' : chat.title"
      @click.stop="canOpenProfile ? tg.openUserProfile(chat.privateUserId!) : tg.selectChat(chat.id)"
    >
      <img
        v-if="chat.avatarUrl"
        :src="chat.avatarUrl"
        :alt="chat.title"
        class="h-12 w-12 rounded-full object-cover transition-opacity duration-300"
      />
      <span
        v-else
        class="flex h-12 w-12 items-center justify-center rounded-full bg-gradient-to-br from-white/[0.16] to-white/[0.06] text-[13px] font-semibold text-white/85"
      >
        {{ getInitials(chat.title) }}
      </span>
      <Transition name="status-dot">
        <span
          v-if="isOnline()"
          class="absolute -bottom-0.5 -right-0.5 h-3.5 w-3.5 rounded-full border-2 border-[#0e0e12] bg-[#30d158]"
          title="В сети"
        />
      </Transition>
    </button>

    <button type="button" class="min-w-0 flex-1 text-left" @click="tg.selectChat(chat.id)">
      <span class="flex items-center justify-between gap-2">
        <span class="flex min-w-0 items-center gap-1.5">
          <span class="chat-title-text truncate text-[14.5px] font-semibold tracking-[-0.01em]">{{ chat.title }}</span>
          <svg
            v-if="chat.isMuted"
            class="h-3.5 w-3.5 shrink-0 text-white/30"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <title>Уведомления отключены</title>
            <path d="M13.73 21a2 2 0 01-3.46 0" />
            <path d="M18.63 13A17.9 17.9 0 0118 8" />
            <path d="M6.26 6.26A5.86 5.86 0 006 8c0 7-3 9-3 9h14" />
            <path d="M18 8a6 6 0 00-9.33-5" />
            <path d="M1 1l22 22" />
          </svg>
        </span>
        <span v-if="chat.lastMessageDate" class="flex shrink-0 items-center gap-1 tabular-nums text-[11px] text-white/40">
          <svg
            v-if="chat.lastMessageOutgoing && lastMessageIsRead"
            class="h-3.5 w-3.5 text-[#5eb5f7]"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2.2"
          >
            <path d="M2 13l4 4L15 7" stroke-linecap="round" stroke-linejoin="round" />
            <path d="M9 13l4 4L22 7" stroke-linecap="round" stroke-linejoin="round" />
          </svg>
          <svg
            v-else-if="chat.lastMessageOutgoing"
            class="h-3.5 w-3.5 text-[#5eb5f7]"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2.2"
          >
            <path d="M5 13l4 4L19 7" stroke-linecap="round" stroke-linejoin="round" />
          </svg>
          <span>{{ formatChatListDate(chat.lastMessageDate) }}</span>
        </span>
      </span>
      <span class="mt-0.5 flex min-w-0 items-center justify-between gap-2 text-xs text-white/45">
        <span class="flex min-w-0 flex-1 items-center gap-1.5">
          <img
            v-if="chat.lastMessagePhotoUrl && !tg.typingChats[chat.id]"
            :src="chat.lastMessagePhotoUrl"
            alt=""
            class="h-4 w-4 shrink-0 rounded object-cover"
          />
          <Transition name="status-fade" mode="out-in">
            <span
              v-if="tg.typingChats[chat.id]"
              :key="`typing-${chat.id}`"
              class="flex min-w-0 items-center text-[#0a84ff]"
            >
              <ChatActionLabel :text="tg.typingChats[chat.id] || ''" />
            </span>
            <span
              v-else
              key="preview"
              class="chat-preview-text truncate"
              v-html="renderEmojiText(chat.lastMessage || (chat.lastMessagePhotoUrl ? '' : 'Нет сообщений'))"
            />
          </Transition>
        </span>
        <span class="flex shrink-0 items-center gap-1.5">
          <svg v-if="chat.isPinned" class="h-3.5 w-3.5 text-white/35" viewBox="0 0 24 24" fill="currentColor">
            <path d="M16 12V4h1V2H7v2h1v8l-2 2v2h5.2v6h1.6v-6H18v-2l-2-2z" />
          </svg>
          <span
            v-if="chat.unreadCount"
            :class="[
              'min-w-[20px] rounded-full px-2 py-0.5 text-center text-[11px] font-semibold leading-[15px]',
              chat.isMuted || chat.isArchived
                ? 'bg-white/[0.12] text-white/65'
                : 'bg-[#0a84ff] text-white',
            ]"
          >
            {{ chat.unreadCount }}
          </span>
          <span
            v-else-if="chat.isMarkedAsUnread"
            :class="[
              'h-2 w-2 rounded-full',
              chat.isMuted || chat.isArchived ? 'bg-white/35' : 'bg-[#0a84ff]',
            ]"
            title="Отмечен как непрочитанный"
          />
        </span>
      </span>
    </button>
  </div>

  <Teleport to="body">
    <div
      v-if="menu"
      ref="menuEl"
      data-glass="panel"
      class="glass-island glass-menu fixed z-[100] w-[232px] overflow-hidden rounded-[22px] border border-white/10 bg-transparent p-1.5 text-[13px] text-white shadow-2xl shadow-black/60"
      :style="{ left: `${menu.x}px`, top: `${menu.y}px` }"
      @contextmenu.prevent
    >
      <button type="button" :class="menuItemClass" @click="runAction('pin')">
        <svg class="h-4 w-4 shrink-0 text-white/45" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M12 17v5" />
          <path d="M9 10.76a2 2 0 01-1.11 1.79l-1.78.9A2 2 0 005 15.24V16a1 1 0 001 1h12a1 1 0 001-1v-.76a2 2 0 00-1.11-1.79l-1.78-.9A2 2 0 0115 10.76V7a1 1 0 011-1 2 2 0 000-4H8a2 2 0 000 4 1 1 0 011 1z" />
        </svg>
        <span>{{ chat.isPinned ? 'Открепить' : 'Закрепить' }}</span>
      </button>

      <button type="button" :class="menuItemClass" @click="runAction('mute')">
        <svg v-if="chat.isMuted" class="h-4 w-4 shrink-0 text-white/45" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M18 8a6 6 0 00-9.33-5" />
          <path d="M6.26 6.26A5.86 5.86 0 006 8c0 7-3 9-3 9h14" />
          <path d="M18.63 13A17.9 17.9 0 0118 8" />
          <path d="M13.73 21a2 2 0 01-3.46 0" />
          <path d="M1 1l22 22" />
        </svg>
        <svg v-else class="h-4 w-4 shrink-0 text-white/45" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M18 8a6 6 0 00-12 0c0 7-3 9-3 9h18s-3-2-3-9" />
          <path d="M13.73 21a2 2 0 01-3.46 0" />
        </svg>
        <span>{{ chat.isMuted ? 'Включить звук' : 'Заглушить' }}</span>
      </button>

      <button type="button" :class="menuItemClass" @click="runAction('unread')">
        <svg class="h-4 w-4 shrink-0 text-white/45" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <circle cx="12" cy="12" r="8" />
          <circle cx="12" cy="12" r="2.5" fill="currentColor" stroke="none" />
        </svg>
        <span>{{ chat.isMarkedAsUnread ? 'Снять отметку' : 'Отметить непрочитанным' }}</span>
      </button>

      <div class="my-1 h-px bg-white/[0.07]" />

      <button type="button" :class="menuItemClass" @click="runAction('archive')">
        <svg v-if="chat.inArchiveList" class="h-4 w-4 shrink-0 text-white/45" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M12 15V9" />
          <path d="M9.5 11.5L12 9l2.5 2.5" />
          <path d="M4 8h16v11a2 2 0 01-2 2H6a2 2 0 01-2-2V8z" />
          <path d="M3 4h18v4H3z" />
        </svg>
        <svg v-else class="h-4 w-4 shrink-0 text-white/45" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M4 8h16v11a2 2 0 01-2 2H6a2 2 0 01-2-2V8z" />
          <path d="M3 4h18v4H3z" />
          <path d="M10 12h4" />
        </svg>
        <span>{{ chat.inArchiveList ? 'Вернуть из архива' : 'В архив' }}</span>
      </button>

      <div class="my-1 h-px bg-white/[0.07]" />

      <button
        type="button"
        :class="[
          'flex w-full items-center gap-2.5 rounded-[15px] px-2.5 py-2 text-left transition',
          deleteArmed
            ? 'bg-[#ff453a]/20 text-[#ff6b61]'
            : 'text-[#ff453a] hover:bg-[#ff453a]/10',
        ]"
        @click="onDeleteClick"
      >
        <svg class="h-4 w-4 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M3 6h18" />
          <path d="M8 6V4a1 1 0 011-1h6a1 1 0 011 1v2" />
          <path d="M19 6l-1 14a2 2 0 01-2 2H8a2 2 0 01-2-2L5 6" />
          <path d="M10 11v6M14 11v6" />
        </svg>
        <span>{{ deleteArmed ? 'Нажми ещё раз для удаления' : 'Удалить чат' }}</span>
      </button>
    </div>
  </Teleport>
</template>
