<script setup lang="ts">
import { computed } from 'vue'
import { usePlayerStore } from '../stores/player'
import { useTelegramStore } from '../stores/telegram'

const player = usePlayerStore()
const tg = useTelegramStore()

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

function onSeek(e: MouseEvent) {
  const el = e.currentTarget as HTMLElement | null
  if (!el) return
  const rect = el.getBoundingClientRect()
  if (rect.width <= 0) return
  player.seek((e.clientX - rect.left) / rect.width)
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
            title="Назад (≥3с — сначала)"
            @click="player.playPrev()"
            class="flex h-6 w-6 items-center justify-center rounded-full text-white/70 transition hover:bg-white/10 hover:text-white active:scale-90"
          >
            <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="currentColor">
              <path d="M6 6h2v12H6zm3.5 6l8.5 6V6z" />
            </svg>
          </button>
          <button
            type="button"
            :title="player.isPlaying ? 'Пауза' : 'Воспроизвести'"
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
            title="Следующий трек"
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

        <button
          type="button"
          title="Закрыть плеер"
          @click="player.close()"
          class="flex h-6 w-6 shrink-0 items-center justify-center rounded-full text-[10px] text-white/45 transition hover:bg-white/10 hover:text-white"
        >
          ✕
        </button>
      </div>

      <!-- Full-width clickable seek bar along the bottom edge -->
      <div
        class="h-[3px] w-full cursor-pointer bg-white/[0.1] transition-[height] hover:h-[5px]"
        @click="onSeek"
      >
        <div
          class="h-full bg-gradient-to-r from-[#0a84ff] to-[#64d2ff] transition-[width] duration-150 ease-linear"
          :style="{ width: `${(player.progress * 100).toFixed(2)}%` }"
        />
      </div>
    </div>
  </Transition>
</template>
