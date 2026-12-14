<script setup lang="ts">
import { computed, ref } from 'vue'
import { Motion, AnimatePresence } from 'motion-v'
import { useTelegramStore, type CatalogGift, type ProfileGift } from '../stores/telegram'
import { getInitials } from '../utils/format'

const tg = useTelegramStore()
const copied = ref('')
let copiedTimer: ReturnType<typeof setTimeout> | undefined

const showGiftPicker = ref(false)
const selectedGiftId = ref<number | null>(null)
const giftText = ref('')
const viewingGift = ref<ProfileGift | null>(null)

const isMe = computed(() => !!tg.me && !!tg.profileUserId && tg.me.id === tg.profileUserId)
const online = computed(
  () => !!tg.profileUserId && tg.userStatuses[tg.profileUserId] === 'в сети'
)
const commonChats = computed(() => tg.profile?.commonChats || 0)
const giftCount = computed(() => tg.profile?.giftCount || 0)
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

function formatGiftDate(value?: number) {
  if (!value) return ''
  return new Date(value * 1000).toLocaleDateString('ru-RU', {
    day: 'numeric',
    month: 'long',
    year: 'numeric',
  })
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
        class="fixed inset-x-0 bottom-0 top-11 z-40 bg-black/45"
        @click="tg.closeUserProfile()"
      />
      <Motion
        v-if="tg.profileUserId && tg.profile"
        key="profile"
        :initial="{ x: 40, opacity: 0 }"
        :animate="{ x: 0, opacity: 1 }"
        :exit="{ x: 40, opacity: 0 }"
        :transition="{ type: 'spring', stiffness: 340, damping: 32 }"
        class="fixed bottom-0 right-0 top-11 z-[45] flex w-[286px] max-w-full flex-col overflow-hidden rounded-l-2xl border-l border-t border-white/10 bg-[#141419] shadow-[-24px_0_60px_rgba(0,0,0,0.5)]"
      >
      <div class="flex items-center justify-between px-4 pb-2 pt-3">
        <div class="flex items-center gap-2 text-[12px] font-medium uppercase tracking-[0.14em] text-white/40">
          <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <circle cx="12" cy="8" r="4" />
            <path d="M4 21c0-4 3.6-6.5 8-6.5s8 2.5 8 6.5" stroke-linecap="round" />
          </svg>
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

      <div class="flex-1 overflow-y-auto px-5 pb-6">
        <div class="relative mx-auto mt-3 h-28 w-28">
          <div
            class="absolute inset-0 rounded-full bg-gradient-to-br from-[#0a84ff]/45 via-[#64d2ff]/20 to-transparent blur-2xl"
          />
          <img
            v-if="tg.profile.avatarUrl"
            :src="tg.profile.avatarUrl"
            :alt="tg.profile.name"
            class="relative h-28 w-28 rounded-full object-cover ring-1 ring-white/15 transition-opacity duration-300"
          />
          <div
            v-else
            class="relative flex h-28 w-28 items-center justify-center rounded-full bg-gradient-to-br from-white/18 to-white/[0.04] text-3xl font-semibold tracking-wide text-white/85 ring-1 ring-white/10"
          >
            {{ getInitials(tg.profile.name) }}
          </div>
          <Transition name="status-dot">
            <span
              v-if="online"
              class="absolute bottom-1.5 right-1.5 h-4 w-4 rounded-full border-[3px] border-[#24242a] bg-[#30d158]"
              title="В сети"
            />
          </Transition>
        </div>

        <div class="mt-4 text-center">
          <div class="flex flex-wrap items-center justify-center gap-1.5">
            <h2 class="max-w-full truncate text-[22px] font-semibold tracking-tight text-white">
              {{ tg.profile.name }}
            </h2>
            <span
              v-if="tg.profile.isPremium"
              class="rounded-full bg-gradient-to-r from-[#f7b733] to-[#fc4a1a] px-1.5 py-0.5 text-[9px] font-bold uppercase tracking-wide text-white"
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
            <span
              v-if="tg.profile.isMutualContact"
              class="rounded-full bg-[#30d158]/15 px-1.5 py-0.5 text-[9px] font-semibold text-[#30d158]"
              title="Вы оба добавили друг друга в контакты"
            >
              Взаимный контакт
            </span>
            <span
              v-else-if="tg.profile.isContact"
              class="rounded-full bg-white/10 px-1.5 py-0.5 text-[9px] font-semibold text-white/60"
            >
              Контакт
            </span>
          </div>
          <Transition name="status-fade" mode="out-in">
            <div
              :key="statusText"
              :class="[
                'mt-1 min-h-[16px] text-[12px] transition-colors duration-500',
                online ? 'text-[#30d158]' : 'text-white/45',
              ]"
            >
              {{ statusText }}
            </div>
          </Transition>
          <button
            v-if="tg.profile.username"
            type="button"
            class="mt-1 inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[12px] text-[#64d2ff] transition hover:bg-white/[0.06]"
            title="Скопировать имя пользователя"
            @click="copyValue(tg.profile.username)"
          >
            @{{ tg.profile.username }}
          </button>
        </div>

        <div v-if="!isMe" class="mt-5">
          <button
            type="button"
            class="flex w-full items-center justify-center gap-2 rounded-2xl bg-[#0a84ff] py-2.5 text-[13px] font-semibold text-white shadow-lg shadow-[#0a84ff]/20 transition hover:bg-[#0a84ff]/90 active:scale-[0.99]"
            @click="tg.profileUserId && tg.openProfileChat(tg.profileUserId)"
          >
            <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M21 12a8 8 0 01-8 8H7l-4 3V12a8 8 0 018-8h2a8 8 0 018 8z" stroke-linejoin="round" />
            </svg>
            {{ chatButtonLabel }}
          </button>
          <button
            type="button"
            class="mt-2 flex w-full items-center justify-center gap-2 rounded-2xl border border-[#f7b733]/25 bg-gradient-to-r from-[#f7b733]/15 to-[#fc4a1a]/15 py-2.5 text-[13px] font-semibold text-[#ffd479] transition hover:from-[#f7b733]/25 hover:to-[#fc4a1a]/25 active:scale-[0.99]"
            @click="openGiftPicker"
          >
            <span class="text-base leading-none">🎁</span>
            Подарить подарок
            <span v-if="tg.starBalance" class="rounded-full bg-white/10 px-1.5 py-0.5 text-[10px] text-white/70">
              ⭐ {{ tg.starBalance }}
            </span>
          </button>
        </div>
        <div v-else class="mt-5 rounded-2xl border border-white/10 bg-white/[0.04] py-2 text-center text-[12px] text-white/45">
          Это вы
        </div>

        <div v-if="tg.profile.phone || tg.profile.birthdate" class="mt-5 overflow-hidden rounded-2xl border border-white/10 bg-white/[0.04]">
          <button
            v-if="tg.profile.phone"
            type="button"
            class="flex w-full items-center gap-3 px-3.5 py-2.5 text-left transition hover:bg-white/[0.06]"
            title="Скопировать номер"
            @click="copyValue(tg.profile.phone)"
          >
            <span class="flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-[#30d158]/15 text-[#30d158]">
              <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M22 16.9v3a2 2 0 01-2.2 2 19.8 19.8 0 01-8.6-3.1 19.5 19.5 0 01-6-6A19.8 19.8 0 012.1 4.2 2 2 0 014.1 2h3a2 2 0 012 1.7c.1.9.4 1.8.7 2.6a2 2 0 01-.5 2.1L8.1 9.6a16 16 0 006.3 6.3l1.2-1.2a2 2 0 012.1-.5c.8.3 1.7.6 2.6.7a2 2 0 011.7 2z" stroke-linecap="round" stroke-linejoin="round" />
              </svg>
            </span>
            <span class="min-w-0 flex-1">
              <span class="block text-[11px] uppercase tracking-wide text-white/40">Телефон</span>
              <span class="block truncate text-[13px] text-white/90">{{ tg.profile.phone }}</span>
            </span>
            <span class="text-[10px] uppercase tracking-wide text-white/30">Копировать</span>
          </button>
          <div
            v-if="tg.profile.birthdate"
            :class="['flex items-center gap-3 px-3.5 py-2.5', tg.profile.phone ? 'border-t border-white/[0.06]' : '']"
          >
            <span class="flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-[#ff375f]/15 text-[#ff375f]">
              <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <rect x="3" y="5" width="18" height="16" rx="3" />
                <path d="M8 3v4M16 3v4M3 10h18" stroke-linecap="round" />
              </svg>
            </span>
            <span class="min-w-0 flex-1">
              <span class="block text-[11px] uppercase tracking-wide text-white/40">Дата рождения</span>
              <span class="block truncate text-[13px] text-white/90">{{ tg.profile.birthdate }}</span>
            </span>
          </div>
        </div>

        <div
          v-if="tg.profile.canBeCalled"
          class="mt-2 flex items-center gap-2.5 rounded-2xl border border-white/10 bg-white/[0.04] px-3.5 py-2.5 text-[12px] text-white/60"
        >
          <svg class="h-4 w-4 shrink-0 text-[#64d2ff]" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M22 16.9v3a2 2 0 01-2.2 2 19.8 19.8 0 01-8.6-3.1 19.5 19.5 0 01-6-6A19.8 19.8 0 012.1 4.2 2 2 0 014.1 2h3a2 2 0 012 1.7c.1.9.4 1.8.7 2.6a2 2 0 01-.5 2.1L8.1 9.6a16 16 0 006.3 6.3l1.2-1.2a2 2 0 012.1-.5c.8.3 1.7.6 2.6.7a2 2 0 011.7 2z" stroke-linecap="round" stroke-linejoin="round" />
          </svg>
          Звонки доступны
        </div>

        <div v-if="commonChats || giftCount" class="mt-3 grid grid-cols-2 gap-2">
          <div
            v-if="commonChats"
            class="rounded-2xl border border-white/10 bg-white/[0.04] px-3 py-2.5"
          >
            <div class="text-[18px] font-semibold leading-none text-white">{{ commonChats }}</div>
            <div class="mt-1 text-[10px] uppercase tracking-wide text-white/40">общих чатов</div>
          </div>
          <div
            v-if="giftCount"
            class="rounded-2xl border border-white/10 bg-white/[0.04] px-3 py-2.5"
          >
            <div class="text-[18px] font-semibold leading-none text-white">{{ giftCount }}</div>
            <div class="mt-1 text-[10px] uppercase tracking-wide text-white/40">подарков</div>
          </div>
        </div>

        <div v-if="tg.profileGifts.length || tg.profileGiftsLoading" class="mt-4">
          <div class="flex items-center justify-between">
            <div class="text-[11px] uppercase tracking-wide text-white/40">
              Подарки
              <span v-if="tg.profileGifts.length" class="ml-1 text-white/25">{{ tg.profileGifts.length }}</span>
            </div>
            <button
              v-if="!isMe"
              type="button"
              class="text-[11px] font-medium text-[#ffd479] transition hover:text-[#ffe3a3]"
              @click="openGiftPicker"
            >
              Подарить
            </button>
          </div>
          <div v-if="tg.profileGiftsLoading" class="mt-2 grid grid-cols-4 gap-2">
            <div v-for="i in 4" :key="i" class="aspect-square animate-pulse rounded-2xl bg-white/[0.06]" />
          </div>
          <div v-else class="mt-2 grid grid-cols-4 gap-2">
            <button
              v-for="gift in tg.profileGifts"
              :key="gift.id"
              type="button"
              class="relative flex aspect-square items-center justify-center overflow-hidden rounded-2xl border border-white/10 transition hover:scale-[1.04]"
              :style="giftStyle(gift)"
              :title="gift.isPremium ? 'Premium-подарок' : 'Подарок'"
              @click="viewingGift = gift"
            >
              <img
                v-if="giftImage(gift.thumbFileId)"
                :src="giftImage(gift.thumbFileId)"
                :alt="gift.emoji"
                class="h-9 w-9 object-contain drop-shadow"
              />
              <span v-else class="text-2xl drop-shadow">{{ gift.emoji }}</span>
              <span
                v-if="gift.number"
                class="absolute bottom-1 right-1 rounded-full bg-black/35 px-1 text-[8px] font-medium text-white/80"
              >
                #{{ gift.number }}
              </span>
            </button>
          </div>
        </div>

        <div class="mt-4 rounded-2xl border border-white/10 bg-white/[0.04] px-3.5 py-3">
          <div class="text-[11px] uppercase tracking-wide text-white/40">О себе</div>
          <p
            v-if="tg.profile.bio"
            class="mt-1 whitespace-pre-wrap break-words text-[13px] leading-relaxed text-white/85"
          >
            {{ tg.profile.bio }}
          </p>
          <div v-else-if="tg.profileLoading" class="mt-2 space-y-1.5">
            <div class="h-2.5 w-4/5 animate-pulse rounded-full bg-white/10" />
            <div class="h-2.5 w-3/5 animate-pulse rounded-full bg-white/10" />
          </div>
          <p v-else class="mt-1 text-[13px] text-white/35">Информация скрыта</p>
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
    </Motion>
    </AnimatePresence>
  </Teleport>

  <Teleport to="body">
    <Transition name="status-fade">
      <div
        v-if="viewingGift"
        class="fixed inset-0 z-[60] flex items-center justify-center bg-black/70 p-6"
        @click.self="viewingGift = null"
      >
        <div class="w-full max-w-[300px] rounded-3xl border border-white/12 bg-[#1a1a20] p-5 text-center shadow-2xl">
          <div
            class="mx-auto flex h-32 w-32 items-center justify-center rounded-full border border-white/10 shadow-inner"
            :style="giftStyle(viewingGift)"
          >
            <img
              v-if="giftImage(viewingGift.thumbFileId)"
              :src="giftImage(viewingGift.thumbFileId)"
              :alt="viewingGift.emoji"
              class="h-24 w-24 object-contain drop-shadow-xl"
            />
            <span v-else class="text-6xl drop-shadow-xl">{{ viewingGift.emoji }}</span>
          </div>
          <div class="mt-4 text-[16px] font-semibold text-white">
            {{ viewingGift.isPremium ? 'Premium-подарок' : 'Подарок' }}
            <span v-if="viewingGift.number" class="text-[12px] font-normal text-white/45">#{{ viewingGift.number }}</span>
          </div>
          <div v-if="viewingGift.date" class="mt-1 text-[12px] text-white/45">
            {{ formatGiftDate(viewingGift.date) }}
          </div>
          <button
            type="button"
            class="mt-5 w-full rounded-2xl bg-white/[0.08] py-2 text-[13px] font-medium text-white/80 transition hover:bg-white/12"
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
        <div class="flex max-h-[82vh] w-full max-w-[380px] flex-col overflow-hidden rounded-3xl border border-white/12 bg-[#1a1a20] shadow-2xl">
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
