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
      :class="[
        'glass-island glass-menu fixed right-4 top-12 z-[55] flex w-[min(370px,calc(100vw-32px))] flex-col gap-1.5 rounded-[20px] border border-white/12 bg-transparent px-3 py-2 shadow-2xl',
      ]"
    >
      <div class="flex items-center gap-2.5">
        <div class="relative h-9 w-9 shrink-0 overflow-hidden rounded-full ring-1 ring-white/15">
          <img v-if="coverUrl" :src="coverUrl" alt="" class="h-full w-full object-cover" />
          <div
            v-else
            class="flex h-full w-full items-center justify-center bg-gradient-to-br from-[#5e5ce6] to-[#0a84ff] text-white"
          >
            <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M9 18V5l12-2v13" stroke-linecap="round" stroke-linejoin="round" />
              <circle cx="6" cy="18" r="3" />
              <circle cx="18" cy="16" r="3" />
            </svg>
          </div>
          <div
            v-if="player.currentTrack.downloading"
            class="absolute inset-0 flex items-center justify-center bg-black/50"
          >
            <svg class="h-4 w-4 animate-spin text-white" viewBox="0 0 24 24" fill="none">
              <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="2.4" stroke-opacity="0.3" />
              <path d="M21 12a9 9 0 0 0-9-9" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" />
            </svg>
          </div>
        </div>

        <div class="min-w-0 flex-1">
          <div class="truncate text-[12.5px] leading-tight text-white">
            <span class="font-semibold">{{ player.currentTrack.performer }}</span>
            <span class="text-white/65"> – {{ player.currentTrack.title }}</span>
          </div>
          <div class="mt-0.5 flex items-center gap-2 text-[10.5px] tabular-nums text-white/45">
            <span>{{ formatTimeSec(player.currentTime) }} / {{ formatTimeSec(totalDuration) }}</span>
            <span v-if="player.queue.length > 1" class="text-white/30">
              {{ player.currentIndex + 1 }} / {{ player.queue.length }}
            </span>
          </div>
        </div>

        <div class="flex shrink-0 items-center gap-0.5">
          <button
            type="button"
            title="Назад (≥3с — сначала)"
            @click="player.playPrev()"
            class="flex h-7 w-7 items-center justify-center rounded-full text-white/75 transition hover:bg-white/10 hover:text-white active:scale-90"
          >
            <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="currentColor">
              <path d="M6 6h2v12H6zm3.5 6l8.5 6V6z" />
            </svg>
          </button>
          <button
            type="button"
            :title="player.isPlaying ? 'Пауза' : 'Воспроизвести'"
            @click="player.togglePlay()"
            class="flex h-8 w-8 items-center justify-center rounded-full bg-[#0a84ff] text-white shadow transition hover:bg-[#0a84ff]/90 active:scale-90"
          >
            <svg v-if="player.isPlaying" class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="currentColor">
              <rect x="6" y="5" width="4" height="14" rx="1" />
              <rect x="14" y="5" width="4" height="14" rx="1" />
            </svg>
            <svg v-else class="ml-0.5 h-3.5 w-3.5" viewBox="0 0 24 24" fill="currentColor">
              <path d="M8 5l11 7-11 7z" />
            </svg>
          </button>
          <button
            type="button"
            title="Следующий трек"
            @click="player.playNext()"
            class="flex h-7 w-7 items-center justify-center rounded-full text-white/75 transition hover:bg-white/10 hover:text-white active:scale-90"
          >
            <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="currentColor">
              <path d="M16 6h2v12h-2zm-10.5 12l8.5-6-8.5-6z" />
            </svg>
          </button>
          <button
            type="button"
            title="Закрыть плеер"
            @click="player.close()"
            class="ml-0.5 flex h-6 w-6 items-center justify-center rounded-full text-[10px] text-white/45 transition hover:bg-white/10 hover:text-white"
          >
            ✕
          </button>
        </div>
      </div>

      <!-- Clickable progress/seek bar -->
      <div
        class="group/seek relative h-1.5 w-full cursor-pointer rounded-full bg-white/[0.12]"
        @click="onSeek"
      >
        <div
          class="h-full rounded-full bg-gradient-to-r from-[#0a84ff] to-[#64d2ff] transition-[width] duration-150 ease-linear"
          :style="{ width: `${(player.progress * 100).toFixed(2)}%` }"
        />
      </div>
    </div>
  </Transition>
</template>
