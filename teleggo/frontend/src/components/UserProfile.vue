<script setup lang="ts">
import { computed, ref } from 'vue'
import { Motion, AnimatePresence } from 'motion-v'
import { useTelegramStore, type CatalogGift, type ProfileGift } from '../stores/telegram'
import { getInitials } from '../utils/format'

const tg = useTelegramStore()
const copied = ref('')
let copiedTimer: ReturnType<typeof setTimeout> | undefined

const showGiftPicker = ref(false)
const selectedGiftId = ref<string | null>(null)
const giftText = ref('')
const viewingGift = ref<ProfileGift | null>(null)

const isMe = computed(() => !!tg.me && !!tg.profileUserId && tg.me.id === tg.profileUserId)
const online = computed(
  () => !!tg.profileUserId && tg.userStatuses[tg.profileUserId] === 'в сети'
)
const commonChats = computed(() => tg.profile?.commonChats || 0)
const giftCount = computed(() => tg.profile?.giftCount || 0)
const giftsTotal = computed(() => Math.max(giftCount.value, tg.profileGifts.length))
const showGifts = computed(
  () => isMe.value || giftsTotal.value > 0 || tg.profileGiftsLoading
)
const giftCountLabel = computed(() => {
  if (tg.profileGiftsLoading && !giftsTotal.value) return 'Загружаем…'
  if (!giftsTotal.value) return isMe.value ? 'Пока нет подарков' : 'Подарков нет'
  return `${giftsTotal.value} ${pluralGift(giftsTotal.value)}`
})
const chatButtonLabel = computed(() =>
  tg.profileHasChat ? 'Перейти в чат' : 'Написать сообщение'
)
const statusText = computed(() => {
  if (!tg.profileUserId) return ''
  const status = tg.userStatuses[tg.profileUserId]
  if (status) return status
  if (tg.profile?.isBot) return 'бот'
  if (tg.profileLoading) return 'загрузка профиля…'
  return 'был(а) недавно'
})

function giftStyle(gift: { background?: { center: string; edge: string; text: string } }) {
  if (!gift.background) return undefined
  return {
    background: `radial-gradient(circle at 30% 22%, ${gift.background.center} 0%, ${gift.background.edge} 100%)`,
    color: gift.background.text,
  }
}

function giftImage(fileId?: number) {
  return fileId ? tg.giftImages[fileId] : undefined
}

function openGiftPicker() {
  selectedGiftId.value = null
  giftText.value = ''
  showGiftPicker.value = true
  tg.loadAvailableGifts()
}

async function submitGift() {
  if (!selectedGiftId.value || tg.pendingGiftSend) return
  const ok = await tg.sendProfileGift(selectedGiftId.value, giftText.value)
  if (ok) {
    showGiftPicker.value = false
    selectedGiftId.value = null
    giftText.value = ''
  }
}

function chooseGift(gift: CatalogGift) {
  selectedGiftId.value = gift.id
}

function pluralGift(n: number) {
  const mod10 = n % 10
  const mod100 = n % 100
  if (mod10 === 1 && mod100 !== 11) return 'подарок'
  if (mod10 >= 2 && mod10 <= 4 && (mod100 < 12 || mod100 > 14)) return 'подарка'
  return 'подарков'
}

function formatGiftDate(value?: number) {
  if (!value) return ''
  const date = new Date(value * 1000)
  return `${date.toLocaleDateString('ru-RU', {
    day: 'numeric',
    month: 'long',
    year: 'numeric',
  })}, ${date.toLocaleTimeString('ru-RU', { hour: '2-digit', minute: '2-digit' })}`
}

function giftSenderName(gift: ProfileGift) {
  if (gift.senderUserId) return tg.users[gift.senderUserId] || 'Пользователь'
  if (gift.senderChatId) return tg.chats[gift.senderChatId]?.title || 'Канал'
  return 'Анонимный подарок'
}

function giftSenderInitials(gift: ProfileGift) {
  if (gift.senderUserId) return getInitials(giftSenderName(gift))
  if (gift.senderChatId) return getInitials(giftSenderName(gift))
  return '?'
}

function giftSenderAvatar(gift: ProfileGift) {
  if (gift.senderUserId) return tg.userAvatars[gift.senderUserId] || tg.profiles[gift.senderUserId]?.avatarUrl
  if (gift.senderChatId) return tg.chats[gift.senderChatId]?.avatarUrl
  return undefined
}

function canOpenGiftSender(gift: ProfileGift) {
  return !!gift.senderUserId
}

function openGiftSender(gift: ProfileGift) {
  if (!gift.senderUserId) return
  const userId = gift.senderUserId
  viewingGift.value = null
  tg.openUserProfile(userId)
}

function giftTooltip(gift: ProfileGift) {
  return [giftSenderName(gift), formatGiftDate(gift.date)].filter(Boolean).join(' · ')
}

async function copyValue(value: string | undefined) {
  if (!value) return
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(value)
    } else {
      const area = document.createElement('textarea')
      area.value = value
      area.style.position = 'fixed'
      area.style.opacity = '0'
      document.body.appendChild(area)
      area.select()
      const ok = document.execCommand('copy')
      area.remove()
      if (!ok) throw new Error('copy failed')
    }
    copied.value = 'Скопировано'
    if (copiedTimer) clearTimeout(copiedTimer)
    copiedTimer = setTimeout(() => {
      copied.value = ''
    }, 1600)
  } catch {
    tg.notifyError('Не удалось скопировать')
  }
}
</script>

<template>
  <Teleport to="body">
    <AnimatePresence>
      <Motion
        v-if="tg.profileUserId && tg.profile"
        key="profile-backdrop"
        :initial="{ opacity: 0 }"
        :animate="{ opacity: 1 }"
        :exit="{ opacity: 0 }"
        :transition="{ duration: 0.18 }"
        class="fixed inset-x-0 bottom-0 top-11 z-40 bg-black/50 backdrop-blur-[2px]"
        @click="tg.closeUserProfile()"
      />
      <Motion
        v-if="tg.profileUserId && tg.profile"
        key="profile"
        :initial="{ x: 44, opacity: 0 }"
        :animate="{ x: 0, opacity: 1 }"
        :exit="{ x: 44, opacity: 0 }"
        :transition="{ type: 'spring', stiffness: 340, damping: 32 }"
        class="fixed bottom-0 right-0 top-11 z-[45] flex w-[320px] max-w-full flex-col overflow-hidden rounded-l-[22px] border-l border-t border-white/[0.08] bg-[#111114] shadow-[-30px_0_80px_rgba(0,0,0,0.6)]"
      >
        <!-- Panel header -->
        <div class="flex shrink-0 items-center justify-between border-b border-white/[0.06] px-4 py-2.5">
          <div class="flex items-center gap-2 text-[11px] font-semibold uppercase tracking-[0.18em] text-white/45">
            <span class="flex h-6 w-6 items-center justify-center rounded-full bg-white/[0.06] text-white/55">
              <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <circle cx="12" cy="8" r="4" />
                <path d="M4 21c0-4 3.6-6.5 8-6.5s8 2.5 8 6.5" stroke-linecap="round" />
              </svg>
            </span>
            Профиль
          </div>
          <div class="flex items-center gap-2">
            <transition
              enter-active-class="transition duration-200"
              enter-from-class="opacity-0 translate-y-1"
              leave-active-class="transition duration-150"
              leave-to-class="opacity-0"
            >
              <span
                v-if="copied"
                class="rounded-full bg-[#30d158]/15 px-2 py-0.5 text-[10px] font-medium text-[#30d158]"
              >
                Скопировано
              </span>
            </transition>
            <button
              type="button"
              class="flex h-8 w-8 items-center justify-center rounded-full bg-white/[0.06] text-white/60 transition hover:bg-white/12 hover:text-white"
              title="Закрыть профиль"
              @click="tg.closeUserProfile()"
            >
              <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M18 6L6 18M6 6l12 12" stroke-linecap="round" />
              </svg>
            </button>
          </div>
        </div>

        <div class="flex-1 overflow-y-auto overflow-x-hidden">
          <!-- Hero -->
          <div class="relative px-5 pb-4 pt-5">
            <div class="pointer-events-none absolute inset-x-0 top-0 h-48 bg-gradient-to-b from-[#0a84ff]/25 via-[#5e5ce6]/10 to-transparent" />
            <img
              v-if="tg.profile.avatarUrl"
              :src="tg.profile.avatarUrl"
              alt=""
              class="pointer-events-none absolute -left-8 -top-8 h-56 w-[calc(100%+4rem)] scale-110 object-cover opacity-25 blur-2xl"
            />

            <div class="relative flex flex-col items-center">
              <div class="relative">
                <div class="absolute -inset-3 rounded-full bg-gradient-to-br from-[#0a84ff]/45 via-[#bf5af2]/25 to-[#64d2ff]/30 blur-2xl" />
                <div class="relative rounded-full bg-gradient-to-br from-[#64d2ff] via-[#0a84ff] to-[#bf5af2] p-[2px] shadow-[0_14px_34px_rgba(10,132,255,0.3)]">
                  <img
                    v-if="tg.profile.avatarUrl"
                    :src="tg.profile.avatarUrl"
                    :alt="tg.profile.name"
                    class="h-24 w-24 rounded-full object-cover ring-[3px] ring-[#101014]"
                  />
                  <div
                    v-else
                    class="flex h-24 w-24 items-center justify-center rounded-full bg-[#1b1b21] text-3xl font-semibold tracking-wide text-white/85 ring-[3px] ring-[#101014]"
                  >
                    {{ getInitials(tg.profile.name) }}
                  </div>
                </div>
                <span class="santa-hat" aria-hidden="true" />
                <Transition name="status-dot">
                  <span
                    v-if="online"
                    class="absolute bottom-1 right-1 h-5 w-5 rounded-full border-[3px] border-[#101014] bg-[#30d158] shadow-[0_0_12px_rgba(48,209,88,0.8)]"
                    title="В сети"
                  />
                </Transition>
              </div>

              <div class="mt-4 flex max-w-full flex-wrap items-center justify-center gap-1.5">
                <h2 class="max-w-full truncate text-[21px] font-semibold tracking-tight text-white">
                  {{ tg.profile.name }}
                </h2>
                <span
                  v-if="tg.profile.isPremium"
                  class="rounded-full bg-gradient-to-r from-[#f7b733] to-[#fc4a1a] px-1.5 py-0.5 text-[9px] font-bold uppercase tracking-wide text-white shadow-[0_2px_10px_rgba(252,74,26,0.35)]"
                  title="Telegram Premium"
                >
                  Premium
                </span>
                <span
                  v-if="tg.profile.isBot"
                  class="rounded-full bg-[#0a84ff]/20 px-1.5 py-0.5 text-[9px] font-bold uppercase tracking-wide text-[#64d2ff]"
                >
                  Bot
                </span>
              </div>

              <div class="mt-1 flex flex-wrap items-center justify-center gap-1.5">
                <span
                  v-if="tg.profile.isMutualContact"
                  class="rounded-full border border-[#30d158]/20 bg-[#30d158]/10 px-2 py-0.5 text-[9px] font-semibold text-[#30d158]"
                  title="Вы оба добавили друг друга в контакты"
                >
                  Взаимный контакт
                </span>
                <span
                  v-else-if="tg.profile.isContact"
                  class="rounded-full bg-white/[0.08] px-2 py-0.5 text-[9px] font-semibold text-white/60"
                >
                  Контакт
                </span>
                <span
                  v-if="tg.profile.isSupport"
                  class="rounded-full bg-[#64d2ff]/15 px-2 py-0.5 text-[9px] font-semibold text-[#64d2ff]"
                >
                  Поддержка
                </span>
              </div>

              <Transition name="status-fade" mode="out-in">
                <div
                  :key="statusText"
                  :class="[
                    'mt-2 flex min-h-[16px] items-center justify-center gap-1.5 text-[12px] transition-colors duration-500',
                    online ? 'text-[#30d158]' : 'text-white/45',
                  ]"
                >
                  <span
                    :class="[
                      'h-1.5 w-1.5 rounded-full',
                      online ? 'bg-[#30d158] shadow-[0_0_8px_rgba(48,209,88,0.8)]' : 'bg-white/30',
                    ]"
                  />
                  {{ statusText }}
                </div>
              </Transition>

              <button
                v-if="tg.profile.username"
                type="button"
                class="mt-2 inline-flex max-w-full items-center gap-1.5 rounded-full border border-[#64d2ff]/20 bg-[#64d2ff]/10 px-2.5 py-1 text-[12px] text-[#64d2ff] transition hover:border-[#64d2ff]/35 hover:bg-[#64d2ff]/15"
                title="Скопировать имя пользователя"
                @click="copyValue(tg.profile.username)"
              >
                <span class="truncate">@{{ tg.profile.username }}</span>
                <svg class="h-3 w-3 shrink-0 opacity-70" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <rect x="9" y="9" width="11" height="11" rx="2" />
                  <path d="M5 15V5a2 2 0 012-2h10" stroke-linecap="round" />
                </svg>
              </button>
            </div>
          </div>

          <div class="px-4 pb-6">
            <!-- Actions -->
            <div v-if="!isMe" class="space-y-2">
              <button
                type="button"
                class="group relative flex w-full items-center justify-center gap-2 overflow-hidden rounded-2xl bg-gradient-to-r from-[#0a84ff] to-[#5e5ce6] py-2.5 text-[13px] font-semibold text-white shadow-[0_10px_26px_rgba(10,132,255,0.28)] transition active:scale-[0.99]"
                @click="tg.profileUserId && tg.openProfileChat(tg.profileUserId)"
              >
                <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <path d="M21 12a8 8 0 01-8 8H7l-4 3V12a8 8 0 018-8h2a8 8 0 018 8z" stroke-linejoin="round" />
                </svg>
                {{ chatButtonLabel }}
                <span class="absolute inset-0 bg-white/0 transition group-hover:bg-white/10" />
              </button>

              <button
                type="button"
                class="flex w-full items-center gap-2.5 rounded-2xl border border-white/[0.07] bg-white/[0.035] py-2.5 pl-3 pr-2.5 text-left transition hover:border-[#f7b733]/25 hover:bg-white/[0.06] active:scale-[0.99]"
                @click="openGiftPicker"
              >
                <span class="flex h-8 w-8 shrink-0 items-center justify-center rounded-xl bg-gradient-to-br from-[#f7b733] to-[#fc4a1a] text-[15px] shadow-[0_4px_12px_rgba(252,74,26,0.3)]">
                  🎁
                </span>
                <span class="min-w-0 flex-1">
                  <span class="block text-[12.5px] font-semibold text-white/90">Подарить подарок</span>
                  <span class="block text-[10px] text-white/40">Telegram Stars</span>
                </span>
                <span class="shrink-0 rounded-full bg-white/[0.07] px-2 py-0.5 text-[10px] font-medium text-[#ffd479]">
                  ⭐ {{ tg.starBalance }}
                </span>
              </button>
            </div>
            <div v-else class="flex items-center gap-2 rounded-2xl border border-[#30d158]/20 bg-[#30d158]/10 px-3 py-2.5 text-[12px] text-[#30d158]">
              <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
                <path d="M5 13l4 4L19 7" stroke-linecap="round" stroke-linejoin="round" />
              </svg>
              Это вы
            </div>

            <!-- Contact info -->
            <div
              v-if="tg.profile.phone || tg.profile.birthdate"
              class="mt-4 overflow-hidden rounded-2xl border border-white/[0.07] bg-white/[0.035]"
            >
              <button
                v-if="tg.profile.phone"
                type="button"
                class="flex w-full items-center gap-3 px-3.5 py-2.5 text-left transition hover:bg-white/[0.05]"
                title="Скопировать номер"
                @click="copyValue(tg.profile.phone)"
              >
                <span class="flex h-8 w-8 shrink-0 items-center justify-center rounded-xl bg-[#30d158]/15 text-[#30d158]">
                  <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <path d="M22 16.9v3a2 2 0 01-2.2 2 19.8 19.8 0 01-8.6-3.1 19.5 19.5 0 01-6-6A19.8 19.8 0 012.1 4.2 2 2 0 014.1 2h3a2 2 0 012 1.7c.1.9.4 1.8.7 2.6a2 2 0 01-.5 2.1L8.1 9.6a16 16 0 006.3 6.3l1.2-1.2a2 2 0 012.1-.5c.8.3 1.7.6 2.6.7a2 2 0 011.7 2z" stroke-linecap="round" stroke-linejoin="round" />
                  </svg>
                </span>
                <span class="min-w-0 flex-1">
                  <span class="block text-[10px] uppercase tracking-wide text-white/40">Телефон</span>
                  <span class="block truncate text-[13px] text-white/90">{{ tg.profile.phone }}</span>
                </span>
                <svg class="h-3.5 w-3.5 shrink-0 text-white/25" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <rect x="9" y="9" width="11" height="11" rx="2" />
                  <path d="M5 15V5a2 2 0 012-2h10" stroke-linecap="round" />
                </svg>
              </button>
              <div
                v-if="tg.profile.birthdate"
                :class="['flex items-center gap-3 px-3.5 py-2.5', tg.profile.phone ? 'border-t border-white/[0.06]' : '']"
              >
                <span class="flex h-8 w-8 shrink-0 items-center justify-center rounded-xl bg-[#ff375f]/15 text-[#ff375f]">
                  <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <rect x="3" y="5" width="18" height="16" rx="3" />
                    <path d="M8 3v4M16 3v4M3 10h18" stroke-linecap="round" />
                  </svg>
                </span>
                <span class="min-w-0 flex-1">
                  <span class="block text-[10px] uppercase tracking-wide text-white/40">Дата рождения</span>
                  <span class="block truncate text-[13px] text-white/90">{{ tg.profile.birthdate }}</span>
                </span>
              </div>
            </div>

            <div
              v-if="tg.profile.canBeCalled"
              class="mt-2 flex items-center gap-2 rounded-xl border border-[#64d2ff]/15 bg-[#64d2ff]/[0.06] px-3 py-2 text-[11px] text-[#64d2ff]/85"
            >
              <svg class="h-3.5 w-3.5 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M22 16.9v3a2 2 0 01-2.2 2 19.8 19.8 0 01-8.6-3.1 19.5 19.5 0 01-6-6A19.8 19.8 0 012.1 4.2 2 2 0 014.1 2h3a2 2 0 012 1.7c.1.9.4 1.8.7 2.6a2 2 0 01-.5 2.1L8.1 9.6a16 16 0 006.3 6.3l1.2-1.2a2 2 0 012.1-.5c.8.3 1.7.6 2.6.7a2 2 0 011.7 2z" stroke-linecap="round" stroke-linejoin="round" />
              </svg>
              Звонки доступны
            </div>

            <!-- Stats -->
            <div v-if="commonChats" class="mt-3">
              <div class="rounded-2xl border border-white/[0.08] bg-white/[0.035] px-3 py-2.5">
                <div class="flex items-center gap-1.5 text-[10px] uppercase tracking-wide text-white/40">
                  <svg class="h-3 w-3" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <circle cx="9" cy="8" r="3.2" />
                    <path d="M2.5 20c0-3.3 2.9-5.5 6.5-5.5s6.5 2.2 6.5 5.5" stroke-linecap="round" />
                    <path d="M16 5.5a3 3 0 010 5.8M18.5 14.9c2.2.6 3.5 2.2 3.5 4.6" stroke-linecap="round" />
                  </svg>
                  Общие чаты
                </div>
                <div class="mt-1 text-[18px] font-semibold leading-none text-white">{{ commonChats }}</div>
              </div>
            </div>

            <!-- Gifts: count, history and details in a single card -->
            <div
              v-if="showGifts"
              class="mt-4 overflow-hidden rounded-2xl border border-white/[0.07] bg-gradient-to-b from-[#f7b733]/[0.07] to-white/[0.02]"
            >
              <div class="flex items-center justify-between gap-2 px-3.5 pb-2.5 pt-3">
                <div class="flex min-w-0 items-center gap-2.5">
                  <span class="flex h-8 w-8 shrink-0 items-center justify-center rounded-xl bg-gradient-to-br from-[#f7b733] to-[#fc4a1a] text-[15px] shadow-[0_4px_12px_rgba(252,74,26,0.25)]">
                    🎁
                  </span>
                  <div class="min-w-0">
                    <div class="text-[12px] font-semibold text-white">Подарки</div>
                    <div class="truncate text-[10.5px] text-[#ffd479]/80">{{ giftCountLabel }}</div>
                  </div>
                </div>
              </div>

              <div class="px-3.5 pb-3.5">
                <div v-if="tg.profileGiftsLoading" class="grid grid-cols-4 gap-2">
                  <div v-for="i in 4" :key="i" class="aspect-square animate-pulse rounded-2xl bg-white/[0.06]" />
                </div>
                <div
                  v-else-if="tg.profileGifts.length === 0"
                  class="rounded-xl border border-dashed border-white/10 bg-black/10 px-3 py-3 text-center text-[11px] leading-relaxed text-white/40"
                >
                  {{ isMe ? 'Пока нет подарков. Когда их подарят, здесь появится история: кто, когда и с каким пожеланием.' : 'Подарков пока нет.' }}
                </div>
                <div v-else class="grid grid-cols-4 gap-2">
                  <button
                    v-for="gift in tg.profileGifts"
                    :key="gift.id"
                    type="button"
                    class="group relative flex aspect-square items-center justify-center overflow-hidden rounded-2xl border border-white/10 ring-1 ring-inset ring-white/[0.04] transition duration-200 hover:scale-[1.05] hover:border-white/20"
                    :style="giftStyle(gift)"
                    :title="giftTooltip(gift)"
                    @click="viewingGift = gift"
                  >
                    <span class="pointer-events-none absolute -top-6 left-1/2 h-12 w-12 -translate-x-1/2 rounded-full bg-white/25 blur-xl opacity-0 transition group-hover:opacity-100" />
                    <img
                      v-if="giftImage(gift.thumbFileId)"
                      :src="giftImage(gift.thumbFileId)"
                      :alt="gift.emoji"
                      class="relative h-9 w-9 object-contain drop-shadow"
                    />
                    <span v-else class="relative text-2xl drop-shadow">{{ gift.emoji }}</span>
                  </button>
                </div>
                <p
                  v-if="tg.profileGifts.length > 0"
                  class="mt-2.5 text-[10px] leading-relaxed text-white/35"
                >
                  Нажми на подарок, чтобы увидеть, кто и когда его подарил.
                </p>
              </div>
            </div>

            <!-- Bio -->
            <div class="mt-4 rounded-2xl border border-white/[0.07] bg-white/[0.035] px-3.5 py-3">
              <div class="flex items-center gap-1.5 text-[11px] uppercase tracking-wide text-white/40">
                <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <path d="M7 7h4v4H7zM13 7h4v4h-4zM7 13c0 2 1.5 4 4 4M13 13c0 2 1.5 4 4 4" stroke-linecap="round" stroke-linejoin="round" />
                </svg>
                О себе
              </div>
              <p
                v-if="tg.profile.bio"
                class="text-selectable mt-1.5 whitespace-pre-wrap break-words text-[13px] leading-relaxed text-white/85"
              >
                {{ tg.profile.bio }}
              </p>
              <div v-else-if="tg.profileLoading" class="mt-2 space-y-1.5">
                <div class="h-2.5 w-4/5 animate-pulse rounded-full bg-white/10" />
                <div class="h-2.5 w-3/5 animate-pulse rounded-full bg-white/10" />
              </div>
              <p v-else class="mt-1.5 text-[13px] text-white/35">Информация скрыта</p>
            </div>

            <p v-if="tg.profile.isSupport" class="mt-4 text-center text-[11px] text-white/35">
              Официальная поддержка Telegram
            </p>

            <button
              type="button"
              class="mt-4 w-full text-center text-[10px] tracking-wide text-white/25 transition hover:text-white/55"
              title="Скопировать ID"
              @click="copyValue(String(tg.profile.id))"
            >
              ID {{ tg.profile.id }} · нажми, чтобы скопировать
            </button>
          </div>
        </div>
      </Motion>
    </AnimatePresence>
  </Teleport>

  <Teleport to="body">
    <Transition name="status-fade">
      <div
        v-if="viewingGift"
        class="fixed inset-0 z-[60] flex items-center justify-center bg-black/70 p-6 backdrop-blur-sm"
        @click.self="viewingGift = null"
      >
        <div class="w-full max-w-[320px] rounded-3xl border border-white/10 bg-[#17171c] p-5 text-center shadow-2xl">
          <div
            class="mx-auto flex h-28 w-28 items-center justify-center rounded-full border border-white/10 shadow-inner"
            :style="giftStyle(viewingGift)"
          >
            <img
              v-if="giftImage(viewingGift.thumbFileId)"
              :src="giftImage(viewingGift.thumbFileId)"
              :alt="viewingGift.emoji"
              class="h-20 w-20 object-contain drop-shadow-xl"
            />
            <span v-else class="text-5xl drop-shadow-xl">{{ viewingGift.emoji }}</span>
          </div>
          <div class="mt-4 text-[16px] font-semibold text-white">Подарок</div>
          <div class="mt-1 text-[11px] text-white/40">
            {{ viewingGift.text ? 'С пожеланием' : 'Кто и когда подарил' }}
          </div>

          <div class="mt-4 overflow-hidden rounded-2xl border border-white/[0.08] bg-white/[0.035] text-left">
            <div class="p-3">
              <div class="text-[10px] uppercase tracking-wide text-white/40">Кто подарил</div>
              <button
                v-if="canOpenGiftSender(viewingGift)"
                type="button"
                class="mt-2 flex w-full items-center gap-2.5 rounded-xl text-left transition hover:bg-white/[0.04]"
                title="Открыть профиль отправителя"
                @click="openGiftSender(viewingGift)"
              >
                <img
                  v-if="giftSenderAvatar(viewingGift)"
                  :src="giftSenderAvatar(viewingGift)"
                  :alt="giftSenderName(viewingGift)"
                  class="h-9 w-9 shrink-0 rounded-full object-cover"
                />
                <span
                  v-else
                  class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-gradient-to-br from-[#64d2ff]/30 to-[#0a84ff]/25 text-[11px] font-semibold text-[#bfe8ff]"
                >
                  {{ giftSenderInitials(viewingGift) }}
                </span>
                <span class="min-w-0 flex-1">
                  <span class="block truncate text-[13px] font-medium text-white">{{ giftSenderName(viewingGift) }}</span>
                  <span class="block text-[10px] text-[#64d2ff]/80">Открыть профиль</span>
                </span>
                <svg class="h-3.5 w-3.5 shrink-0 text-white/30" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <path d="M9 6l6 6-6 6" stroke-linecap="round" stroke-linejoin="round" />
                </svg>
              </button>
              <div v-else class="mt-2 flex items-center gap-2.5">
                <img
                  v-if="giftSenderAvatar(viewingGift)"
                  :src="giftSenderAvatar(viewingGift)"
                  :alt="giftSenderName(viewingGift)"
                  class="h-9 w-9 shrink-0 rounded-full object-cover"
                />
                <span v-else class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-white/[0.06] text-[11px] font-semibold text-white/50">
                  {{ giftSenderInitials(viewingGift) }}
                </span>
                <span class="min-w-0 flex-1">
                  <span class="block truncate text-[13px] font-medium text-white/85">{{ giftSenderName(viewingGift) }}</span>
                  <span class="block text-[10px] text-white/35">
                    {{ viewingGift.senderChatId ? 'Подарок от канала' : 'Отправитель скрыт' }}
                  </span>
                </span>
              </div>
            </div>

            <div class="border-t border-white/[0.06] px-3 py-2.5">
              <div class="text-[10px] uppercase tracking-wide text-white/40">Когда</div>
              <div class="mt-0.5 text-[12.5px] text-white/85">
                {{ formatGiftDate(viewingGift.date) || 'Дата неизвестна' }}
              </div>
            </div>

            <div v-if="viewingGift.text" class="border-t border-white/[0.06] px-3 py-2.5">
              <div class="text-[10px] uppercase tracking-wide text-white/40">Пожелание</div>
              <p class="text-selectable mt-1 whitespace-pre-wrap break-words text-[12.5px] leading-relaxed text-white/80">
                {{ viewingGift.text }}
              </p>
            </div>
          </div>

          <button
            type="button"
            class="mt-4 w-full rounded-2xl bg-white/[0.08] py-2 text-[13px] font-medium text-white/80 transition hover:bg-white/12"
            @click="viewingGift = null"
          >
            Закрыть
          </button>
        </div>
      </div>
    </Transition>
  </Teleport>

  <Teleport to="body">
    <Transition name="status-fade">
      <div
        v-if="showGiftPicker"
        class="fixed inset-0 z-[60] flex items-end justify-center bg-black/65 p-4 sm:items-center"
        @click.self="showGiftPicker = false"
      >
        <div class="flex max-h-[82vh] w-full max-w-[380px] flex-col overflow-hidden rounded-3xl border border-white/10 bg-[#17171c] shadow-2xl">
          <div class="flex items-center justify-between border-b border-white/8 px-4 py-3">
            <div>
              <div class="text-[15px] font-semibold text-white">Подарить подарок</div>
              <div class="mt-0.5 flex items-center gap-1 text-[11px] text-white/45">
                <span class="text-[#ffd479]">⭐</span>
                <span>{{ tg.starBalance }} звёзд</span>
              </div>
            </div>
            <button
              type="button"
              class="flex h-8 w-8 items-center justify-center rounded-full bg-white/[0.06] text-white/60 transition hover:bg-white/12 hover:text-white"
              @click="showGiftPicker = false"
            >
              <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M18 6L6 18M6 6l12 12" stroke-linecap="round" />
              </svg>
            </button>
          </div>

          <div class="min-h-[120px] flex-1 overflow-y-auto px-4 py-3">
            <div v-if="tg.availableGiftsLoading" class="grid grid-cols-3 gap-2">
              <div v-for="i in 6" :key="i" class="h-24 animate-pulse rounded-2xl bg-white/[0.06]" />
            </div>
            <div v-else-if="tg.availableGifts.length === 0" class="py-10 text-center text-[12px] text-white/40">
              Не удалось загрузить подарки
            </div>
            <div v-else class="grid grid-cols-3 gap-2">
              <button
                v-for="gift in tg.availableGifts"
                :key="gift.id"
                type="button"
                :class="[
                  'relative flex flex-col items-center gap-1 rounded-2xl border p-2 transition',
                  selectedGiftId === gift.id
                    ? 'border-[#ffd479] bg-[#ffd479]/10'
                    : 'border-white/8 bg-white/[0.03] hover:bg-white/[0.07]',
                ]"
                @click="chooseGift(gift)"
              >
                <span
                  class="flex h-14 w-14 items-center justify-center rounded-full"
                  :style="giftStyle(gift)"
                >
                  <img
                    v-if="giftImage(gift.thumbFileId)"
                    :src="giftImage(gift.thumbFileId)"
                    :alt="gift.emoji"
                    class="h-11 w-11 object-contain drop-shadow"
                  />
                  <span v-else class="text-2xl">{{ gift.emoji }}</span>
                </span>
                <span class="line-clamp-1 w-full text-center text-[10px] text-white/70">{{ gift.title }}</span>
                <span class="text-[11px] font-semibold text-[#ffd479]">⭐ {{ gift.starCount }}</span>
              </button>
            </div>
          </div>

          <div class="border-t border-white/8 px-4 py-3">
            <input
              v-model="giftText"
              maxlength="128"
              placeholder="Добавить пожелание…"
              class="w-full rounded-xl border border-white/10 bg-white/[0.04] px-3 py-2 text-[12px] text-white placeholder:text-white/30 focus:border-[#0a84ff]/60 focus:outline-none"
            />
            <button
              type="button"
              :disabled="!selectedGiftId || tg.pendingGiftSend"
              class="mt-2.5 flex w-full items-center justify-center gap-2 rounded-2xl bg-gradient-to-r from-[#f7b733] to-[#fc4a1a] py-2.5 text-[13px] font-semibold text-white shadow-lg shadow-[#fc4a1a]/20 transition enabled:hover:brightness-110 disabled:cursor-not-allowed disabled:opacity-40"
              @click="submitGift"
            >
              <span v-if="tg.pendingGiftSend" class="h-4 w-4 animate-spin rounded-full border-2 border-white/30 border-t-white" />
              {{ tg.pendingGiftSend ? 'Отправляем…' : 'Отправить подарок' }}
            </button>
            <p class="mt-2 text-center text-[10px] leading-relaxed text-white/30">
              Отправить подарок можно за звёзды Telegram. Если их не хватает, пополни баланс в Telegram.
            </p>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
