<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Motion, AnimatePresence } from 'motion-v'
import { useTelegramStore, type CatalogGift, type CollectibleInfo, type ProfileAudio, type ProfileGift } from '../stores/telegram'
import { getInitials } from '../utils/format'
import TgsPlayer from './TgsPlayer.vue'

const tg = useTelegramStore()
const copied = ref('')
let copiedTimer: ReturnType<typeof setTimeout> | undefined

const showGiftPicker = ref(false)
const selectedGiftId = ref<string | null>(null)
const giftText = ref('')
const viewingGift = ref<ProfileGift | null>(null)
const hoveredGiftId = ref<string | null>(null)
const giftRenderLimit = ref(24)
const profileTab = ref<'gifts' | 'media' | 'links' | 'voice' | 'gifs'>('gifts')
const showPlaylist = ref(false)
const playingFileId = ref<number | null>(null)
const pendingPlayFileId = ref<number | null>(null)
let audioEl: HTMLAudioElement | null = null

const primaryAudio = computed(() => tg.profileAudios[0] || null)

function formatAudioDuration(sec: number): string {
  const s = Math.max(0, Math.floor(sec || 0))
  const m = Math.floor(s / 60)
  const r = s % 60
  return `${String(m).padStart(2, '0')}:${String(r).padStart(2, '0')}`
}

function formatAudioSize(bytes: number): string {
  if (!bytes) return ''
  if (bytes >= 1048576) return `${(bytes / 1048576).toFixed(1).replace('.', ',')} МБ`
  return `${Math.max(1, Math.round(bytes / 1024))} КБ`
}

function stopAudio() {
  if (audioEl) {
    audioEl.pause()
    audioEl.src = ''
  }
  playingFileId.value = null
  pendingPlayFileId.value = null
}

function startAudioPlayback(item: ProfileAudio) {
  if (!item.audioUrl) return
  if (!audioEl) {
    audioEl = new Audio()
    audioEl.addEventListener('ended', () => {
      playingFileId.value = null
    })
  }
  audioEl.src = item.audioUrl
  void audioEl.play().catch(() => {
    playingFileId.value = null
  })
  playingFileId.value = item.fileId
  pendingPlayFileId.value = null
}

function togglePlayAudio(item: ProfileAudio) {
  if (playingFileId.value === item.fileId) {
    stopAudio()
    return
  }
  if (item.audioUrl) {
    startAudioPlayback(item)
    return
  }
  pendingPlayFileId.value = item.fileId
  tg.downloadProfileAudio(item)
}

watch(
  () => tg.profileAudios.map((a) => `${a.fileId}:${a.audioUrl || ''}`).join('|'),
  () => {
    const waitId = pendingPlayFileId.value
    if (!waitId) return
    const ready = tg.profileAudios.find((a) => a.fileId === waitId && a.audioUrl)
    if (ready) startAudioPlayback(ready)
  }
)

const visibleGifts = computed(() => tg.profileGifts.slice(0, giftRenderLimit.value))
const hasMoreGifts = computed(() => tg.profileGifts.length > giftRenderLimit.value)

function onGiftHover(gift: ProfileGift) {
  hoveredGiftId.value = gift.id
  if (gift.animFileId) tg.ensureGiftAnimation(gift.animFileId)
}

function openGiftViewer(gift: ProfileGift) {
  viewingGift.value = gift
  if (gift.animFileId) tg.ensureGiftAnimation(gift.animFileId)
}

watch(
  () => tg.profileUserId,
  () => {
    giftRenderLimit.value = 24
    hoveredGiftId.value = null
    showPlaylist.value = false
    stopAudio()
  }
)

const profileTabs = [
  { id: 'gifts', label: 'Подарки' },
  { id: 'media', label: 'Медиа' },
  { id: 'links', label: 'Ссылки' },
  { id: 'voice', label: 'Голосовые' },
  { id: 'gifs', label: 'GIF' },
] as const

const isMe = computed(() => !!tg.me && !!tg.profileUserId && tg.me.id === tg.profileUserId)
const online = computed(() => !!tg.profileUserId && tg.userStatuses[tg.profileUserId] === 'в сети')
const statusText = computed(() => {
  if (!tg.profileUserId) return ''
  const status = tg.userStatuses[tg.profileUserId]
  if (status) return status
  if (tg.profile?.isBot) return 'бот'
  if (tg.profileLoading) return 'загрузка…'
  return 'был(а) недавно'
})

function collectiblePriceLabel(info?: CollectibleInfo): string {
  if (!info) return ''
  const parts: string[] = []
  if (info.cryptocurrency && info.cryptocurrencyAmount) {
    const raw = Number(info.cryptocurrencyAmount)
    if (Number.isFinite(raw) && raw > 0) {
      const value = info.cryptocurrency.toUpperCase() === 'TON' ? raw / 1e9 : raw
      const formatted = value >= 100 ? Math.round(value).toLocaleString('ru-RU') : value.toFixed(value % 1 === 0 ? 0 : 2)
      parts.push(`${formatted} ${info.cryptocurrency.toUpperCase()}`)
    }
  }
  if (info.currency && typeof info.amount === 'number' && info.amount > 0) {
    const fiat = info.amount / 100
    const symbol = info.currency.toUpperCase() === 'USD' ? '$' : `${info.currency} `
    parts.push(`${symbol}${fiat >= 100 ? Math.round(fiat).toLocaleString('ru-RU') : fiat.toFixed(2)}`)
  }
  return parts.join(' · ')
}

function formatCollectibleDate(ts?: number): string {
  if (!ts) return ''
  return new Date(ts * 1000).toLocaleDateString('ru-RU', { day: 'numeric', month: 'short', year: 'numeric' })
}

const sharedMedia = computed(() =>
  tg.activeMessages.filter((m) => (m.photoUrl || m.isVideo) && !m.isAnimation && !m.isVideoNote)
)
const sharedLinks = computed(() =>
  tg.activeMessages.filter((m) => /https?:\/\//i.test(m.text || ''))
)
const sharedVoice = computed(() =>
  tg.activeMessages.filter((m) => m.isVoiceNote)
)
const sharedGifs = computed(() =>
  tg.activeMessages.filter((m) => m.isAnimation && m.videoUrl)
)

function copyValue(label: string, value: string) {
  if (!value) return
  void navigator.clipboard?.writeText(value)
  copied.value = label
  if (copiedTimer) clearTimeout(copiedTimer)
  copiedTimer = setTimeout(() => { copied.value = '' }, 1600)
}

function giftImage(fileId?: number): string | undefined {
  return fileId ? tg.giftImages[fileId] : undefined
}

function openPicker() {
  showGiftPicker.value = true
  selectedGiftId.value = tg.availableGifts[0]?.id ?? null
  giftText.value = ''
  if (tg.availableGifts.length === 0) void tg.loadAvailableGifts()
}

async function confirmSendGift() {
  if (!selectedGiftId.value) return
  const ok = await tg.sendProfileGift(selectedGiftId.value, giftText.value.trim())
  if (ok) showGiftPicker.value = false
}

const selectedCatalogGift = computed<CatalogGift | undefined>(() =>
  tg.availableGifts.find((g) => g.id === selectedGiftId.value)
)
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
        :transition="{ duration: 0.16 }"
        class="fixed inset-x-0 bottom-0 top-11 z-40 bg-black/45 backdrop-blur-md"
        @click="tg.closeUserProfile()"
      />
      <Motion
        v-if="tg.profileUserId && tg.profile"
        key="profile"
        :initial="{ x: 24, opacity: 0 }"
        :animate="{ x: 0, opacity: 1 }"
        :exit="{ x: 24, opacity: 0 }"
        :transition="{ type: 'spring', stiffness: 380, damping: 34 }"
        class="fixed bottom-3 right-3 top-14 z-[45] flex w-[360px] max-w-[calc(100vw-24px)] flex-col overflow-hidden rounded-[28px] border border-white/15 bg-[#141418]/92 shadow-2xl backdrop-blur-xl will-change-transform"
      >
        <!-- Top bar -->
        <div class="flex shrink-0 items-center justify-between px-5 pb-2 pt-4">
          <div class="flex items-center gap-2">
            <button
              v-if="showPlaylist"
              type="button"
              @click="showPlaylist = false"
              class="flex h-7 w-7 items-center justify-center rounded-full bg-white/[0.08] text-white/75 transition hover:bg-white/15 hover:text-white"
              title="Назад"
            >
              <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
                <path d="M15 18l-6-6 6-6" stroke-linecap="round" stroke-linejoin="round" />
              </svg>
            </button>
            <span class="text-[13px] font-medium text-white/85">{{ showPlaylist ? 'Плейлист' : 'Профиль' }}</span>
          </div>
          <div class="flex items-center gap-2">
            <span v-if="copied" class="rounded-full bg-[#30d158]/20 px-2.5 py-0.5 text-[10px] font-medium text-[#30d158]">
              Скопировано
            </span>
            <button
              type="button"
              @click="tg.closeUserProfile()"
              class="flex h-7 w-7 items-center justify-center rounded-full bg-white/[0.08] text-xs text-white/60 transition hover:bg-white/15 hover:text-white"
              title="Закрыть"
            >
              ✕
            </button>
          </div>
        </div>

        <!-- Playlist view -->
        <div v-if="showPlaylist" class="flex-1 overflow-y-auto px-3 pb-5 pt-1">
          <div v-if="tg.profileAudios.length === 0" class="py-10 text-center text-xs text-white/45">
            Аудиозаписей пока нет
          </div>
          <div v-else class="space-y-1">
            <button
              v-for="track in tg.profileAudios"
              :key="track.fileId"
              type="button"
              @click="togglePlayAudio(track)"
              class="flex w-full items-center gap-3 rounded-2xl px-2.5 py-2 text-left transition hover:bg-white/[0.06]"
            >
              <div class="relative h-10 w-10 shrink-0">
                <img
                  v-if="giftImage(track.thumbFileId)"
                  :src="giftImage(track.thumbFileId)"
                  alt=""
                  class="h-10 w-10 rounded-full object-cover"
                />
                <div
                  v-else
                  class="flex h-10 w-10 items-center justify-center rounded-full bg-gradient-to-br from-[#5e5ce6] to-[#0a84ff] text-white/90"
                />
                <span class="absolute inset-0 flex items-center justify-center rounded-full bg-black/35 text-white transition hover:bg-black/45">
                  <svg v-if="track.downloading" class="h-4 w-4 animate-spin" viewBox="0 0 24 24" fill="none">
                    <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="2.4" stroke-opacity="0.3" />
                    <path d="M21 12a9 9 0 0 0-9-9" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" />
                  </svg>
                  <svg v-else-if="playingFileId === track.fileId" class="h-4 w-4" viewBox="0 0 24 24" fill="currentColor">
                    <rect x="6" y="5" width="4" height="14" rx="1" />
                    <rect x="14" y="5" width="4" height="14" rx="1" />
                  </svg>
                  <svg v-else class="ml-0.5 h-4 w-4" viewBox="0 0 24 24" fill="currentColor">
                    <path d="M8 5l11 7-11 7z" />
                  </svg>
                </span>
                <span
                  v-if="!track.audioUrl && !track.downloading"
                  class="absolute -bottom-0.5 -right-0.5 flex h-4 w-4 items-center justify-center rounded-full bg-[#3390ec] text-white ring-2 ring-[#141418]"
                >
                  <svg class="h-2.5 w-2.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M12 4v12M7 11l5 5 5-5" />
                  </svg>
                </span>
              </div>
              <div class="min-w-0 flex-1">
                <div class="truncate text-[13px] text-white">
                  <span class="font-semibold">{{ track.performer }}</span>
                  <span class="text-white/60"> – {{ track.title }}</span>
                </div>
                <div class="mt-0.5 tabular-nums text-[11px] text-white/45">
                  {{ formatAudioDuration(track.duration) }}<template v-if="track.size">, {{ formatAudioSize(track.size) }}</template>
                </div>
              </div>
            </button>
          </div>
        </div>

        <!-- Scrollable body -->
        <div v-else class="flex-1 space-y-4 overflow-y-auto px-4 pb-5">
          <!-- Avatar & Name -->
          <div class="flex flex-col items-center pt-2 text-center">
            <div class="relative">
              <img
                v-if="tg.profile.avatarUrl"
                :src="tg.profile.avatarUrl"
                :alt="tg.profile.name"
                class="h-20 w-20 rounded-full object-cover ring-1 ring-white/15"
              />
              <div
                v-else
                class="flex h-20 w-20 items-center justify-center rounded-full bg-white/[0.08] text-xl font-semibold text-white/85 ring-1 ring-white/15"
              >
                {{ getInitials(tg.profile.name) }}
              </div>
              <span
                v-if="online"
                class="absolute bottom-0.5 right-0.5 h-4 w-4 rounded-full border-2 border-[#16161a] bg-[#30d158]"
              />
            </div>
            <h2 class="mt-3 text-lg font-semibold tracking-tight text-white">{{ tg.profile.name }}</h2>
            <p :class="['mt-0.5 text-xs', online ? 'text-[#30d158]' : 'text-white/45']">
              {{ statusText }}
            </p>
          </div>

          <!-- iOS Action Pills -->
          <div v-if="!isMe" class="grid grid-cols-2 gap-2">
            <button
              type="button"
              @click="tg.openProfileChat(tg.profileUserId!)"
              class="flex flex-col items-center justify-center gap-1 rounded-2xl bg-[#0a84ff] py-2.5 text-xs font-medium text-white transition hover:bg-[#0a84ff]/90 active:scale-[0.98]"
            >
              <span>Написать</span>
            </button>
            <button
              type="button"
              @click="openPicker"
              class="flex flex-col items-center justify-center gap-1 rounded-2xl bg-white/[0.08] py-2.5 text-xs font-medium text-white/90 transition hover:bg-white/[0.12] active:scale-[0.98]"
            >
              <span>Подарить</span>
            </button>
          </div>

          <!-- Profile music bar pill -->
          <button
            v-if="primaryAudio"
            type="button"
            @click="showPlaylist = true"
            class="flex w-full items-center justify-between gap-2 rounded-full border border-white/[0.06] bg-white/[0.06] px-3 py-1.5 text-left transition hover:bg-white/[0.1]"
          >
            <span class="flex min-w-0 items-center gap-1.5 truncate text-[12px]">
              <svg class="h-3.5 w-3.5 shrink-0 text-white/60" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <path d="M9 18V5l12-2v13" />
                <circle cx="6" cy="18" r="3" />
                <circle cx="18" cy="16" r="3" />
              </svg>
              <span class="truncate">
                <span class="font-semibold text-white">{{ primaryAudio.performer }}</span>
                <span class="text-white/65"> – {{ primaryAudio.title }}</span>
              </span>
            </span>
            <svg class="h-3.5 w-3.5 shrink-0 text-white/45" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
              <path d="M9 6l6 6-6 6" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
          </button>

          <!-- iOS Grouped Info -->
          <div class="divide-y divide-white/[0.06] rounded-2xl bg-white/[0.05]">
            <button
              v-if="tg.profile.phone"
              type="button"
              @click="copyValue('phone', tg.profile.phone!)"
              class="flex w-full flex-col px-4 py-2.5 text-left transition hover:bg-white/[0.04]"
            >
              <span class="text-[11px] text-white/45">Телефон</span>
              <span class="text-[13px] text-white">{{ tg.profile.phone.startsWith('+') ? tg.profile.phone : `+${tg.profile.phone}` }}</span>
            </button>
            <button
              v-if="tg.profile.username"
              type="button"
              @click="copyValue('username', `@${tg.profile.username}`)"
              class="flex w-full flex-col px-4 py-2.5 text-left transition hover:bg-white/[0.04]"
            >
              <span class="text-[11px] text-white/45">Имя пользователя</span>
              <span class="text-[13px] text-[#64d2ff]">@{{ tg.profile.username }}</span>
            </button>
            <div v-if="tg.profile.collectibleUsernames?.length" class="px-4 py-2.5">
              <span class="mb-1.5 flex items-center gap-1 text-[11px] text-white/45">
                <span class="inline-block h-1.5 w-1.5 rounded-full bg-[#0a84ff]" />
                Коллекционные юзернеймы
              </span>
              <div class="space-y-1.5">
                <button
                  v-for="uname in tg.profile.collectibleUsernames"
                  :key="uname"
                  type="button"
                  :title="tg.collectibleInfos[uname.toLowerCase()]?.purchaseDate ? `Куплен: ${formatCollectibleDate(tg.collectibleInfos[uname.toLowerCase()]?.purchaseDate)}` : 'Нажми, чтобы скопировать'"
                  @click="copyValue(`nft:${uname}`, `@${uname}`)"
                  class="flex w-full items-center justify-between gap-2 rounded-xl border border-[#0a84ff]/20 bg-[#0a84ff]/[0.08] px-2.5 py-1.5 text-left transition hover:border-[#0a84ff]/40 hover:bg-[#0a84ff]/[0.14]"
                >
                  <div class="flex min-w-0 items-center gap-1.5">
                    <span class="flex h-4 w-4 shrink-0 items-center justify-center rounded-md bg-gradient-to-br from-[#0a84ff] to-[#64d2ff] text-[9px] font-bold text-white">◆</span>
                    <span class="truncate text-[12.5px] font-medium text-[#7dd3fc]">@{{ uname }}</span>
                  </div>
                  <span
                    v-if="collectiblePriceLabel(tg.collectibleInfos[uname.toLowerCase()])"
                    class="shrink-0 rounded-md bg-black/35 px-1.5 py-0.5 text-[10px] font-semibold tabular-nums text-white/90"
                  >
                    {{ collectiblePriceLabel(tg.collectibleInfos[uname.toLowerCase()]) }}
                  </span>
                  <span v-else class="shrink-0 text-[9.5px] font-medium uppercase tracking-wide text-[#64d2ff]/70">NFT</span>
                </button>
              </div>
            </div>
            <div v-if="tg.profile.bio" class="px-4 py-2.5">
              <span class="block text-[11px] text-white/45">О себе</span>
              <span class="mt-0.5 block whitespace-pre-wrap text-[13px] leading-snug text-white/85">{{ tg.profile.bio }}</span>
            </div>
            <div v-if="tg.profile.commonChats" class="flex items-center justify-between px-4 py-2.5 text-[13px]">
              <span class="text-white/55">Общие чаты</span>
              <span class="font-medium text-white">{{ tg.profile.commonChats }}</span>
            </div>
          </div>

          <!-- Segmented Control -->
          <div>
            <div class="mb-3 grid grid-cols-5 gap-1 rounded-xl bg-white/[0.06] p-1">
              <button
                v-for="tab in profileTabs"
                :key="tab.id"
                type="button"
                @click="profileTab = tab.id"
                :class="[
                  'rounded-lg py-1.5 text-[11px] font-medium transition',
                  profileTab === tab.id ? 'bg-white/15 text-white' : 'text-white/50 hover:text-white/80',
                ]"
              >
                {{ tab.label }}
              </button>
            </div>

            <template v-if="profileTab === 'gifts'">
              <div v-if="tg.profileGifts.length === 0" class="py-6 text-center text-xs text-white/40">
                Подарков пока нет
              </div>
              <template v-else>
                <div class="grid grid-cols-4 gap-1.5">
                  <button
                    v-for="gift in visibleGifts"
                    :key="gift.id"
                    type="button"
                    @click="openGiftViewer(gift)"
                    @mouseenter="onGiftHover(gift)"
                    @mouseleave="hoveredGiftId = null"
                    :style="gift.background ? { background: `radial-gradient(circle at 32% 20%, ${gift.background.center} 0%, ${gift.background.edge} 100%)` } : undefined"
                    class="group/gift relative flex aspect-square items-center justify-center overflow-hidden rounded-[14px] border border-white/[0.12] bg-white/[0.06] shadow-[0_2px_10px_rgba(0,0,0,0.22)] transition-transform duration-150 hover:scale-[1.04] hover:border-white/25 active:scale-[0.98]"
                  >
                    <span
                      v-if="gift.background"
                      class="pointer-events-none absolute inset-0 bg-gradient-to-b from-white/15 via-transparent to-black/20"
                    />
                    <span
                      v-if="gift.isUpgraded && gift.number"
                      class="absolute right-1 top-1 z-10 rounded-full bg-black/55 px-1.5 py-[2px] text-[8.5px] font-semibold leading-none tabular-nums text-white/95 ring-1 ring-white/15"
                    >
                      #{{ gift.number }}
                    </span>
                    <span
                      v-else-if="gift.senderUserId"
                      class="absolute left-1 top-1 z-10 flex h-4.5 w-4.5 items-center justify-center overflow-hidden rounded-full bg-white/15 text-[8px] font-semibold text-white ring-1 ring-black/30"
                    >
                      <img v-if="tg.userAvatars[gift.senderUserId]" :src="tg.userAvatars[gift.senderUserId]" alt="" loading="lazy" decoding="async" class="h-full w-full object-cover" />
                      <span v-else>{{ getInitials(tg.users[gift.senderUserId] || '?') }}</span>
                    </span>
                    <span class="relative z-[1] h-12 w-12 transition-transform duration-150 group-hover/gift:scale-105">
                      <TgsPlayer v-if="hoveredGiftId === gift.id && giftImage(gift.animFileId)" :src="giftImage(gift.animFileId)!" />
                      <img v-else-if="giftImage(gift.thumbFileId)" :src="giftImage(gift.thumbFileId)" :alt="gift.emoji" loading="lazy" decoding="async" class="h-full w-full object-contain drop-shadow-[0_2px_6px_rgba(0,0,0,0.35)]" />
                      <span v-else class="text-2xl">{{ gift.emoji }}</span>
                    </span>
                  </button>
                </div>
                <button
                  v-if="hasMoreGifts"
                  type="button"
                  @click="giftRenderLimit += 24"
                  class="mt-2.5 w-full rounded-xl bg-white/[0.06] py-2 text-xs font-medium text-white/75 transition hover:bg-white/[0.1] hover:text-white"
                >
                  Показать ещё ({{ tg.profileGifts.length - giftRenderLimit }})
                </button>
              </template>
            </template>

            <template v-else-if="profileTab === 'media'">
              <div v-if="sharedMedia.length === 0" class="py-6 text-center text-xs text-white/40">Медиа не найдены</div>
              <div v-else class="grid grid-cols-3 gap-1.5">
                <div v-for="m in sharedMedia" :key="m.id" class="aspect-square overflow-hidden rounded-xl bg-white/[0.05]">
                  <img v-if="m.photoUrl" :src="m.photoUrl" alt="" class="h-full w-full object-cover" />
                </div>
              </div>
            </template>

            <template v-else-if="profileTab === 'links'">
              <div v-if="sharedLinks.length === 0" class="py-6 text-center text-xs text-white/40">Ссылки не найдены</div>
              <div v-else class="space-y-1.5">
                <div v-for="m in sharedLinks" :key="m.id" class="truncate rounded-xl bg-white/[0.05] px-3 py-2 text-xs text-[#64d2ff]">
                  {{ m.text }}
                </div>
              </div>
            </template>

            <template v-else-if="profileTab === 'voice'">
              <div v-if="sharedVoice.length === 0" class="py-6 text-center text-xs text-white/40">Голосовых сообщений нет</div>
              <div v-else class="space-y-1.5">
                <div v-for="m in sharedVoice" :key="m.id" class="flex items-center justify-between rounded-xl bg-white/[0.05] px-3 py-2 text-xs text-white/80">
                  <span>Голосовое</span>
                  <span class="text-white/45">{{ m.voiceDuration || 0 }}с</span>
                </div>
              </div>
            </template>

            <template v-else-if="profileTab === 'gifs'">
              <div v-if="sharedGifs.length === 0" class="py-6 text-center text-xs text-white/40">GIF не найдены</div>
              <div v-else class="grid grid-cols-3 gap-1.5">
                <video v-for="m in sharedGifs" :key="m.id" :src="m.videoUrl" autoplay loop muted playsinline class="aspect-square w-full rounded-xl object-cover" />
              </div>
            </template>
          </div>
        </div>
      </Motion>

      <!-- Gift picker modal -->
      <div
        v-if="showGiftPicker"
        @click="showGiftPicker = false"
        class="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm"
      >
        <div @click.stop class="w-full max-w-[340px] rounded-3xl border border-white/15 bg-[#16161a]/90 p-4 shadow-2xl backdrop-blur-2xl">
          <div class="mb-3 flex items-center justify-between">
            <span class="text-sm font-semibold text-white">Отправить подарок</span>
            <button type="button" @click="showGiftPicker = false" class="text-xs text-white/50 hover:text-white">✕</button>
          </div>
          <div class="grid max-h-56 grid-cols-4 gap-2 overflow-y-auto [scrollbar-width:none] [&::-webkit-scrollbar]:hidden">
            <button
              v-for="g in tg.availableGifts"
              :key="g.id"
              type="button"
              @click="selectedGiftId = g.id"
              :class="[
                'flex flex-col items-center justify-center rounded-2xl p-2 transition',
                selectedGiftId === g.id ? 'bg-[#0a84ff]/25 ring-1 ring-[#0a84ff]' : 'bg-white/[0.05] hover:bg-white/[0.09]',
              ]"
            >
              <img v-if="giftImage(g.thumbFileId)" :src="giftImage(g.thumbFileId)" :alt="g.emoji" class="h-9 w-9 object-contain" />
              <span v-else class="text-2xl">{{ g.emoji }}</span>
              <span class="mt-1 text-[10px] text-white/70">★ {{ g.starCount }}</span>
            </button>
          </div>
          <input
            v-model="giftText"
            type="text"
            placeholder="Подпись (необязательно)..."
            class="mt-3 w-full rounded-xl border border-white/10 bg-white/[0.05] px-3 py-2 text-xs text-white outline-none focus:border-[#0a84ff]"
          />
          <button
            type="button"
            :disabled="!selectedCatalogGift"
            @click="confirmSendGift"
            class="mt-3 w-full rounded-2xl bg-[#0a84ff] py-2.5 text-xs font-semibold text-white transition hover:bg-[#0a84ff]/90 disabled:opacity-40"
          >
            Отправить за ★ {{ selectedCatalogGift?.starCount || 0 }}
          </button>
        </div>
      </div>

      <!-- Gift viewer modal -->
      <div
        v-if="viewingGift"
        @click="viewingGift = null"
        class="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm"
      >
        <div @click.stop class="w-full max-w-[320px] overflow-hidden rounded-3xl border border-white/15 bg-[#16161a]/95 p-5 shadow-2xl backdrop-blur-2xl">
          <div
            :style="viewingGift.background ? { background: `radial-gradient(circle at 30% 22%, ${viewingGift.background.center} 0%, ${viewingGift.background.edge} 100%)` } : undefined"
            class="mx-auto flex h-24 w-24 items-center justify-center rounded-3xl border border-white/10 bg-white/[0.06] p-2 shadow-lg"
          >
            <TgsPlayer v-if="giftImage(viewingGift.animFileId)" :src="giftImage(viewingGift.animFileId)!" />
            <img v-else-if="giftImage(viewingGift.thumbFileId)" :src="giftImage(viewingGift.thumbFileId)" :alt="viewingGift.emoji" class="h-16 w-16 object-contain drop-shadow" />
            <span v-else class="text-5xl">{{ viewingGift.emoji }}</span>
          </div>
          <div class="mt-3 text-center">
            <div class="text-sm font-semibold text-white">
              {{ viewingGift.title || 'Подарок' }}
              <span v-if="viewingGift.number" class="ml-1 text-[#64d2ff] tabular-nums">#{{ viewingGift.number }}</span>
            </div>
            <div v-if="viewingGift.isUpgraded" class="mt-1 inline-block rounded-full bg-[#0a84ff]/20 px-2.5 py-0.5 text-[10px] font-medium text-[#64d2ff]">
              Коллекционный подарок
            </div>
          </div>

          <div class="mt-4 divide-y divide-white/[0.07] rounded-2xl border border-white/[0.07] bg-white/[0.03] text-xs">
            <div v-if="viewingGift.modelName" class="flex items-center justify-between px-3.5 py-2.5">
              <span class="text-white/45">Модель</span>
              <span class="font-medium text-white/90">{{ viewingGift.modelName }}</span>
            </div>
            <div v-if="viewingGift.backdropName" class="flex items-center justify-between px-3.5 py-2.5">
              <span class="text-white/45">Фон</span>
              <span class="font-medium text-white/90">{{ viewingGift.backdropName }}</span>
            </div>
            <div v-if="viewingGift.symbolName" class="flex items-center justify-between px-3.5 py-2.5">
              <span class="text-white/45">Узор</span>
              <span class="font-medium text-white/90">{{ viewingGift.symbolName }}</span>
            </div>
            <div class="flex items-center justify-between px-3.5 py-2.5">
              <span class="text-white/45">От</span>
              <span class="flex items-center gap-1.5 font-medium text-[#64d2ff]">
                <img
                  v-if="viewingGift.senderUserId && tg.userAvatars[viewingGift.senderUserId]"
                  :src="tg.userAvatars[viewingGift.senderUserId]"
                  alt=""
                  class="h-4 w-4 rounded-full object-cover"
                />
                {{ viewingGift.senderUserId ? (tg.users[viewingGift.senderUserId] || 'Пользователь') : 'Анонимно' }}
              </span>
            </div>
            <div v-if="viewingGift.date" class="flex items-center justify-between px-3.5 py-2.5">
              <span class="text-white/45">Дата</span>
              <span class="text-white/85">{{ new Date(viewingGift.date * 1000).toLocaleString('ru-RU', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' }) }}</span>
            </div>
            <div v-if="viewingGift.text" class="px-3.5 py-2.5 text-white/85">
              {{ viewingGift.text }}
            </div>
          </div>

          <button
            type="button"
            @click="viewingGift = null"
            class="mt-4 w-full rounded-2xl bg-[#0a84ff] py-2.5 text-xs font-semibold text-white transition hover:bg-[#0a84ff]/90"
          >
            OK
          </button>
        </div>
      </div>
    </AnimatePresence>
  </Teleport>
</template>
