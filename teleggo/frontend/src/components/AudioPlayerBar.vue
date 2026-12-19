<script setup lang="ts">
import { computed, ref } from 'vue'
import { usePlayerStore } from '../stores/player'
import { useTelegramStore } from '../stores/telegram'
import { useI18n } from '../utils/i18n'

const player = usePlayerStore()
const tg = useTelegramStore()
const { t } = useI18n()
const seeking = ref(false)

function formatTimeSec(sec: number): string {
  const s = Math.max(0, Math.floor(sec || 0))
  const m = Math.floor(s / 60)
  const r = s % 60
  return `${m}:${String(r).padStart(2, '0')}`
}

const coverUrl = computed(() => {
  const id = player.currentTrack?.thumbFileId
  return id ? tg.giftImages[id] : undefined
})

const totalDuration = computed(() => player.duration || player.currentTrack?.duration || 0)

function seekFromPointer(e: PointerEvent) {
  const el = e.currentTarget as HTMLElement | null
  if (!el) return
  const rect = el.getBoundingClientRect()
  if (rect.width <= 0) return
  player.seek((e.clientX - rect.left) / rect.width)
}

function onSeekDown(e: PointerEvent) {
  const el = e.currentTarget as HTMLElement | null
  if (!el) return
  seeking.value = true
  el.setPointerCapture?.(e.pointerId)
  seekFromPointer(e)
}

function onSeekMove(e: PointerEvent) {
  if (!seeking.value) return
  seekFromPointer(e)
}

function onSeekUp(e: PointerEvent) {
  if (!seeking.value) return
  seeking.value = false
  const el = e.currentTarget as HTMLElement | null
  el?.releasePointerCapture?.(e.pointerId)
}

const adjustingVolume = ref(false)

function volumeFromPointer(e: PointerEvent) {
  const el = e.currentTarget as HTMLElement | null
  if (!el) return
  const rect = el.getBoundingClientRect()
  if (rect.width <= 0) return
  player.setVolume(Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width)))
}

function onVolumeDown(e: PointerEvent) {
  const el = e.currentTarget as HTMLElement | null
  if (!el) return
  adjustingVolume.value = true
  el.setPointerCapture?.(e.pointerId)
  volumeFromPointer(e)
}

function onVolumeMove(e: PointerEvent) {
  if (!adjustingVolume.value) return
  volumeFromPointer(e)
}

function onVolumeUp(e: PointerEvent) {
  if (!adjustingVolume.value) return
  adjustingVolume.value = false
  const el = e.currentTarget as HTMLElement | null
  el?.releasePointerCapture?.(e.pointerId)
}
</script>

<template>
  <Transition name="status-fade">
    <div
      v-if="player.currentTrack"
      data-glass="panel"
      class="glass-island glass-island-thin relative overflow-hidden rounded-[18px] bg-transparent"
    >
      <div class="flex h-10 items-center gap-2 px-2.5">
        <div class="flex shrink-0 items-center gap-0.5">
          <button
            type="button"
            :title="t('Назад (≥3с — сначала)', 'Previous (≥3s restarts)')"
            @click="player.playPrev()"
            class="flex h-6 w-6 items-center justify-center rounded-full text-white/70 transition hover:bg-white/10 hover:text-white active:scale-90"
          >
            <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="currentColor">
              <path d="M6 6h2v12H6zm3.5 6l8.5 6V6z" />
            </svg>
          </button>
          <button
            type="button"
            :title="player.isPlaying ? t('Пауза', 'Pause') : t('Воспроизвести', 'Play')"
            @click="player.togglePlay()"
            class="flex h-7 w-7 items-center justify-center rounded-full bg-[#0a84ff] text-white transition hover:bg-[#0a84ff]/90 active:scale-90"
          >
            <svg v-if="player.currentTrack.downloading" class="h-3.5 w-3.5 animate-spin" viewBox="0 0 24 24" fill="none">
              <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="2.4" stroke-opacity="0.3" />
              <path d="M21 12a9 9 0 0 0-9-9" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" />
            </svg>
            <svg v-else-if="player.isPlaying" class="h-3 w-3" viewBox="0 0 24 24" fill="currentColor">
              <rect x="6" y="5" width="4" height="14" rx="1" />
              <rect x="14" y="5" width="4" height="14" rx="1" />
            </svg>
            <svg v-else class="ml-0.5 h-3 w-3" viewBox="0 0 24 24" fill="currentColor">
              <path d="M8 5l11 7-11 7z" />
            </svg>
          </button>
          <button
            type="button"
            :title="t('Следующий трек', 'Next track')"
            @click="player.playNext()"
            class="flex h-6 w-6 items-center justify-center rounded-full text-white/70 transition hover:bg-white/10 hover:text-white active:scale-90"
          >
            <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="currentColor">
              <path d="M16 6h2v12h-2zm-10.5 12l8.5-6-8.5-6z" />
            </svg>
          </button>
        </div>

        <div class="relative h-6 w-6 shrink-0 overflow-hidden rounded-full ring-1 ring-white/15">
          <img v-if="coverUrl" :src="coverUrl" alt="" class="h-full w-full object-cover" />
          <div v-else class="flex h-full w-full items-center justify-center bg-gradient-to-br from-[#5e5ce6] to-[#0a84ff] text-[10px] text-white">
            ♪
          </div>
        </div>

        <div class="min-w-0 flex-1 truncate text-[12px]">
          <span class="font-semibold text-white">{{ player.currentTrack.performer }}</span>
          <span class="text-white/60"> – {{ player.currentTrack.title }}</span>
        </div>

        <div class="hidden shrink-0 items-center gap-1.5 text-[10.5px] tabular-nums text-white/45 sm:flex">
          <span>{{ formatTimeSec(player.currentTime) }} / {{ formatTimeSec(totalDuration) }}</span>
        </div>

        <div class="flex shrink-0 items-center gap-0.5">
          <button
            type="button"
            :title="t('Перемешать', 'Shuffle')"
            @click="player.toggleShuffle()"
            :class="[
              'flex h-6 w-6 items-center justify-center rounded-full transition',
              player.shuffle ? 'bg-[#0a84ff]/25 text-[#64d2ff]' : 'text-white/45 hover:bg-white/10 hover:text-white',
            ]"
          >
            <svg class="h-3 w-3" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
              <path d="M16 3h5v5M4 20L21 3M21 16v5h-5M15 15l6 6M4 4l5 5" />
            </svg>
          </button>
          <button
            type="button"
            :title="player.repeatMode === 'one' ? t('Повтор трека', 'Repeat one') : player.repeatMode === 'all' ? t('Повтор списка', 'Repeat all') : t('Без повтора', 'No repeat')"
            @click="player.cycleRepeat()"
            :class="[
              'relative flex h-6 w-6 items-center justify-center rounded-full transition',
              player.repeatMode !== 'off' ? 'bg-[#0a84ff]/25 text-[#64d2ff]' : 'text-white/45 hover:bg-white/10 hover:text-white',
            ]"
          >
            <svg class="h-3 w-3" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
              <path d="M17 1l4 4-4 4" />
              <path d="M3 11V9a4 4 0 014-4h14" />
              <path d="M7 23l-4-4 4-4" />
              <path d="M21 13v2a4 4 0 01-4 4H3" />
            </svg>
            <span v-if="player.repeatMode === 'one'" class="absolute -bottom-0.5 right-0 text-[7px] font-bold leading-none text-[#64d2ff]">1</span>
          </button>
          <button
            type="button"
            :title="player.muted ? t('Включить звук', 'Unmute') : t('Без звука', 'Mute')"
            @click="player.toggleMute()"
            class="flex h-6 w-6 items-center justify-center rounded-full text-white/55 transition hover:bg-white/10 hover:text-white"
          >
            <svg v-if="player.muted || player.volume === 0" class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M11 5L6 9H2v6h4l5 4V5z" />
              <path d="M23 9l-6 6M17 9l6 6" stroke-linecap="round" />
            </svg>
            <svg v-else class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M11 5L6 9H2v6h4l5 4V5z" />
              <path d="M15.54 8.46a5 5 0 010 7.07" stroke-linecap="round" />
            </svg>
          </button>
          <div
            class="hidden h-5 w-14 cursor-pointer touch-none items-center md:flex"
            :title="t('Громкость', 'Volume')"
            @pointerdown="onVolumeDown"
            @pointermove="onVolumeMove"
            @pointerup="onVolumeUp"
            @pointercancel="onVolumeUp"
          >
            <div class="relative h-1 w-full rounded-full bg-white/15">
              <div
                class="absolute inset-y-0 left-0 rounded-full bg-gradient-to-r from-[#0a84ff] to-[#64d2ff]"
                :style="{ width: `${(player.muted ? 0 : player.volume) * 100}%` }"
              />
              <span
                class="absolute top-1/2 h-2.5 w-2.5 -translate-x-1/2 -translate-y-1/2 rounded-full bg-white shadow-[0_1px_4px_rgba(0,0,0,0.5)] transition-transform"
                :class="adjustingVolume ? 'scale-125' : ''"
                :style="{ left: `${(player.muted ? 0 : player.volume) * 100}%` }"
              />
            </div>
          </div>
        </div>

        <button
          type="button"
          :title="t('Закрыть плеер', 'Close player')"
          @click="player.close()"
          class="flex h-6 w-6 shrink-0 items-center justify-center rounded-full text-[10px] text-white/45 transition hover:bg-white/10 hover:text-white"
        >
          ✕
        </button>
      </div>

      <!-- Full-width draggable seek bar along the bottom edge -->
      <div
        class="h-[4px] w-full cursor-pointer touch-none bg-white/[0.1] transition-[height] hover:h-[6px]"
        @pointerdown="onSeekDown"
        @pointermove="onSeekMove"
        @pointerup="onSeekUp"
        @pointercancel="onSeekUp"
      >
        <div
          class="pointer-events-none h-full bg-gradient-to-r from-[#0a84ff] to-[#64d2ff]"
          :style="{ width: `${(player.progress * 100).toFixed(2)}%` }"
        />
      </div>
    </div>
  </Transition>
</template>
