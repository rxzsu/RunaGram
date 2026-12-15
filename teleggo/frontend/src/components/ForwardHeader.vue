<script setup vapor lang="ts">
import { computed } from 'vue'
import { useTelegramStore, type ForwardInfo } from '../stores/telegram'
import { getInitials } from '../utils/format'

const props = defineProps<{
  forward: ForwardInfo
  tone?: 'incoming' | 'outgoing' | 'feed'
}>()

const tg = useTelegramStore()

const fromUser = computed(
  () => props.forward.kind === 'user' || props.forward.kind === 'hidden'
)
const label = computed(() => (fromUser.value ? 'Переслано от' : 'Переслано из'))
const title = computed(() => {
  const forward = props.forward
  if (forward.userId) return tg.users[forward.userId] || forward.title
  if (forward.chatId) return tg.chats[forward.chatId]?.title || forward.title
  return forward.title
})
const avatarUrl = computed(() => {
  const forward = props.forward
  if (forward.userId) return tg.userAvatars[forward.userId] || tg.profiles[forward.userId]?.avatarUrl
  if (forward.chatId) return tg.chats[forward.chatId]?.avatarUrl
  return undefined
})
const toneClass = computed(() => {
  if (props.tone === 'outgoing') return 'text-white/85'
  if (props.tone === 'feed') return 'text-white/55'
  return 'text-[#64d2ff]'
})
const placeholderClass = computed(() =>
  props.tone === 'outgoing'
    ? 'bg-white/20 text-white/90'
    : 'bg-white/10 text-white/70'
)

function openSource() {
  if (props.forward.userId) {
    tg.openUserProfile(props.forward.userId)
    return
  }
  const chatId = props.forward.chatId
  if (chatId && tg.chats[chatId] && !tg.chats[chatId].isDirectoryOnly) {
    void tg.selectChat(chatId)
  }
}
</script>

<template>
  <button
    type="button"
    class="flex max-w-full items-center gap-1.5 py-0.5 text-left transition hover:opacity-75"
    :title="`Открыть: ${title}`"
    @click.stop="openSource"
  >
    <img
      v-if="avatarUrl"
      :src="avatarUrl"
      :alt="title"
      class="h-[18px] w-[18px] shrink-0 rounded-full object-cover ring-1 ring-white/10"
    />
    <span
      v-else
      :class="[
        'flex h-[18px] w-[18px] shrink-0 items-center justify-center rounded-full text-[7px] font-semibold',
        placeholderClass,
      ]"
    >
      {{ getInitials(title) }}
    </span>
    <span :class="['min-w-0 truncate text-[11px] font-medium', toneClass]">
      {{ label }} <span class="text-white/75">{{ title }}</span>
    </span>
  </button>
</template>
