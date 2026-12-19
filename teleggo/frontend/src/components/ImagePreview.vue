<script setup vapor lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'

const props = defineProps<{
  url: string | null
  videoUrl?: string | null
  isVideo?: boolean
  loading?: boolean
  error?: boolean
  hasPrev?: boolean
  hasNext?: boolean
  counter?: string
}>()

const emit = defineEmits<{ close: []; prev: []; next: []; retry: [] }>()

const videoRef = ref<HTMLVideoElement | null>(null)
const playerRef = ref<HTMLElement | null>(null)
const seekRef = ref<HTMLElement | null>(null)
const volumeRef = ref<HTMLElement | null>(null)

const playing = ref(false)
const currentTime = ref(0)
const duration = ref(0)
const buffered = ref(0)
const volume = ref(1)
const muted = ref(false)
const rate = ref(1)
const buffering = ref(false)
const controlsVisible = ref(true)
const seeking = ref(false)
const seekPreview = ref(0)
const adjustingVolume = ref(false)
const fullscreen = ref(false)

const RATES = [1, 1.5, 2]
let hideTimer: ReturnType<typeof setTimeout> | undefined

const shownTime = computed(() => (seeking.value ? seekPreview.value : currentTime.value))
const progressRatio = computed(() => {
  const d = duration.value || 0
  if (d <= 0) return 0
  return Math.max(0, Math.min(1, shownTime.value / d))
})
const bufferedRatio = computed(() => {
  const d = duration.value || 0
  if (d <= 0) return 0
  return Math.max(0, Math.min(1, buffered.value / d))
})
const effectiveVolume = computed(() => (muted.value ? 0 : volume.value))

function formatVideoTime(sec: number): string {
  const s = Math.max(0, Math.floor(sec || 0))
  const m = Math.floor(s / 60)
  const r = s % 60
  const h = Math.floor(m / 60)
  if (h > 0) return `${h}:${String(m % 60).padStart(2, '0')}:${String(r).padStart(2, '0')}`
  return `${m}:${String(r).padStart(2, '0')}`
}

function resetVideoState() {
  playing.value = false
  currentTime.value = 0
  duration.value = 0
  buffered.value = 0
  rate.value = 1
  buffering.value = false
  seeking.value = false
  seekPreview.value = 0
  controlsVisible.value = true
  if (hideTimer) clearTimeout(hideTimer)
  hideTimer = undefined
}

async function startPlayback() {
  const el = videoRef.value
  if (!el) return
  try {
    await el.play()
  } catch {
    // Autoplay with sound can be blocked; the center play button stays visible.
    playing.value = false
  }
}

watch(
  () => [props.videoUrl, props.isVideo] as const,
  async ([videoUrl, isVideo]) => {
    resetVideoState()
    if (!videoUrl || !isVideo) return
    await nextTick()
    await startPlayback()
  },
  { immediate: true, flush: 'post' }
)

function togglePlay() {
  const el = videoRef.value
  if (!el) return
  if (el.paused) void el.play().catch(() => {})
  else el.pause()
}

function onLoadedMetadata() {
  const el = videoRef.value
  if (!el) return
  duration.value = Number.isFinite(el.duration) ? el.duration : 0
  el.playbackRate = rate.value
  volume.value = el.volume
  muted.value = el.muted
}

function onTimeUpdate() {
  const el = videoRef.value
  if (!el || seeking.value) return
  currentTime.value = el.currentTime || 0
}

function onProgress() {
  const el = videoRef.value
  if (!el || !el.buffered.length) return
  buffered.value = el.buffered.end(el.buffered.length - 1)
}

function onEnded() {
  playing.value = false
  controlsVisible.value = true
}

function onVolumeChange() {
  const el = videoRef.value
  if (!el) return
  muted.value = el.muted
  volume.value = el.volume
}

function toggleMute() {
  const el = videoRef.value
  if (!el) return
  el.muted = !el.muted
  muted.value = el.muted
  if (!el.muted && el.volume === 0) {
    el.volume = 0.5
    volume.value = 0.5
  }
}

function setVolumeFromValue(v: number) {
  const el = videoRef.value
  const clamped = Math.max(0, Math.min(1, v))
  volume.value = clamped
  if (!el) return
  el.volume = clamped
  el.muted = clamped === 0
  muted.value = el.muted
}

function cycleRate() {
  const idx = RATES.indexOf(rate.value)
  rate.value = RATES[(idx + 1) % RATES.length]
  if (videoRef.value) videoRef.value.playbackRate = rate.value
}

function seekToRatio(ratio: number) {
  const el = videoRef.value
  const d = duration.value || 0
  const clamped = Math.max(0, Math.min(1, ratio))
  if (!el || d <= 0) return
  el.currentTime = clamped * d
  currentTime.value = el.currentTime
}

function ratioFromPointer(e: PointerEvent, el: HTMLElement | null): number {
  if (!el) return 0
  const rect = el.getBoundingClientRect()
  if (rect.width <= 0) return 0
  return Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width))
}

function onSeekDown(e: PointerEvent) {
  const el = seekRef.value
  if (!el) return
  seeking.value = true
  el.setPointerCapture?.(e.pointerId)
  const ratio = ratioFromPointer(e, el)
  seekPreview.value = ratio * (duration.value || 0)
}

function onSeekMove(e: PointerEvent) {
  if (!seeking.value) return
  const ratio = ratioFromPointer(e, seekRef.value)
  seekPreview.value = ratio * (duration.value || 0)
}

function onSeekUp(e: PointerEvent) {
  if (!seeking.value) return
  const ratio = ratioFromPointer(e, seekRef.value)
  seeking.value = false
  seekRef.value?.releasePointerCapture?.(e.pointerId)
  seekToRatio(ratio)
}

function onVolumeDown(e: PointerEvent) {
  const el = volumeRef.value
  if (!el) return
  adjustingVolume.value = true
  el.setPointerCapture?.(e.pointerId)
  setVolumeFromValue(ratioFromPointer(e, el))
}

function onVolumeMove(e: PointerEvent) {
  if (!adjustingVolume.value) return
  setVolumeFromValue(ratioFromPointer(e, volumeRef.value))
}

function onVolumeUp(e: PointerEvent) {
  if (!adjustingVolume.value) return
  adjustingVolume.value = false
  volumeRef.value?.releasePointerCapture?.(e.pointerId)
}

function syncFullscreen() {
  fullscreen.value = !!document.fullscreenElement
}

function toggleFullscreen() {
  const el = playerRef.value
  if (!el) return
  if (document.fullscreenElement) {
    void document.exitFullscreen().catch(() => {})
  } else {
    void el.requestFullscreen?.().catch(() => {})
  }
}

function showControls() {
  controlsVisible.value = true
  if (hideTimer) clearTimeout(hideTimer)
  hideTimer = undefined
  if (playing.value) {
    hideTimer = setTimeout(() => {
      controlsVisible.value = false
    }, 2400)
  }
}

function onPlayerLeave() {
  if (hideTimer) clearTimeout(hideTimer)
  hideTimer = undefined
  if (playing.value) controlsVisible.value = false
}

function onKeydown(e: KeyboardEvent) {
  if (!props.isVideo || !props.videoUrl) return
  const target = e.target as HTMLElement | null
  if (target && ['INPUT', 'TEXTAREA'].includes(target.tagName)) return
  if (e.key === ' ' || e.code === 'Space') {
    e.preventDefault()
    e.stopPropagation()
    togglePlay()
    showControls()
  } else if (e.key === 'ArrowRight') {
    e.preventDefault()
    e.stopPropagation()
    seekToRatio(progressRatio.value + 5 / Math.max(1, duration.value || 1))
    showControls()
  } else if (e.key === 'ArrowLeft') {
    e.preventDefault()
    e.stopPropagation()
    seekToRatio(progressRatio.value - 5 / Math.max(1, duration.value || 1))
    showControls()
  } else if (e.key === 'm' || e.key === 'M' || e.key === 'ь' || e.key === 'Ь') {
    toggleMute()
  } else if (e.key === 'f' || e.key === 'F' || e.key === 'а' || e.key === 'А') {
    toggleFullscreen()
  }
}

onMounted(() => {
  window.addEventListener('keydown', onKeydown, true)
  document.addEventListener('fullscreenchange', syncFullscreen)
})
onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKeydown, true)
  document.removeEventListener('fullscreenchange', syncFullscreen)
  if (hideTimer) clearTimeout(hideTimer)
})
</script>

<template>
  <div
    v-if="url || videoUrl || isVideo || loading || error"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/90 p-6 backdrop-blur-md"
    @click="emit('close')"
  >
    <button
      v-if="hasPrev"
      type="button"
      class="absolute left-5 top-1/2 z-10 flex h-11 w-11 -translate-y-1/2 items-center justify-center rounded-full border border-white/15 bg-white/10 text-white/85 backdrop-blur-md transition hover:bg-white/20"
      title="Предыдущее"
      @click.stop="emit('prev')"
    >
      <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <path d="M15 18l-6-6 6-6" stroke-linecap="round" stroke-linejoin="round" />
      </svg>
    </button>

    <div class="relative flex max-h-full max-w-full items-center justify-center" @click.stop>
      <!-- Custom video player -->
      <div
        v-if="isVideo && videoUrl"
        ref="playerRef"
        class="group/video relative inline-flex overflow-hidden rounded-2xl bg-black shadow-2xl"
        @mouseenter="showControls"
        @mousemove="showControls"
        @mouseleave="onPlayerLeave"
      >
        <video
          ref="videoRef"
          :key="videoUrl"
          :src="videoUrl"
          playsinline
          preload="auto"
          class="block max-h-[92vh] max-w-[94vw] cursor-pointer bg-black"
          @click="togglePlay"
          @dblclick="toggleFullscreen"
          @loadedmetadata="onLoadedMetadata"
          @timeupdate="onTimeUpdate"
          @progress="onProgress"
          @play="playing = true; showControls()"
          @pause="playing = false; controlsVisible = true"
          @waiting="buffering = true"
          @playing="buffering = false"
          @ended="onEnded"
          @volumechange="onVolumeChange"
        />

        <!-- Center play / buffering indicator -->
        <div
          v-if="!playing || buffering"
          class="pointer-events-none absolute inset-0 flex items-center justify-center"
        >
          <span
            v-if="buffering && playing"
            class="h-11 w-11 animate-spin rounded-full border-2 border-white/25 border-t-white"
          />
          <span
            v-else-if="!playing"
            class="flex h-16 w-16 items-center justify-center rounded-full border border-white/15 bg-black/55 text-white shadow-2xl backdrop-blur-md"
          >
            <svg class="ml-1 h-7 w-7" viewBox="0 0 24 24" fill="currentColor">
              <path d="M8 5.2c0-.7.8-1.1 1.4-.7l9.2 6.8c.5.4.5 1 0 1.4l-9.2 6.8c-.6.4-1.4 0-1.4-.7V5.2z" />
            </svg>
          </span>
        </div>

        <!-- Bottom control glass -->
        <div
          :class="[
            'absolute inset-x-0 bottom-0 bg-gradient-to-t from-black/85 via-black/45 to-transparent px-3 pb-3 pt-10 transition-opacity duration-200',
            controlsVisible || !playing ? 'opacity-100' : 'pointer-events-none opacity-0',
          ]"
        >
          <div class="rounded-2xl border border-white/10 bg-black/45 px-3 py-2 shadow-2xl backdrop-blur-xl">
            <!-- Seek bar -->
            <div
              ref="seekRef"
              class="relative -mx-1 flex h-5 cursor-pointer touch-none items-center px-1"
              @pointerdown="onSeekDown"
              @pointermove="onSeekMove"
              @pointerup="onSeekUp"
              @pointercancel="onSeekUp"
            >
              <div class="relative h-1.5 w-full overflow-hidden rounded-full bg-white/20">
                <div
                  class="absolute inset-y-0 left-0 rounded-full bg-white/20"
                  :style="{ width: `${bufferedRatio * 100}%` }"
                />
                <div
                  class="absolute inset-y-0 left-0 rounded-full bg-gradient-to-r from-[#0a84ff] to-[#64d2ff]"
                  :style="{ width: `${progressRatio * 100}%` }"
                />
              </div>
              <span
                class="absolute top-1/2 h-3.5 w-3.5 -translate-x-1/2 -translate-y-1/2 rounded-full bg-white shadow-[0_1px_6px_rgba(0,0,0,0.6)] transition-transform"
                :class="seeking ? 'scale-125' : ''"
                :style="{ left: `calc(4px + ${progressRatio} * (100% - 8px))` }"
              />
            </div>

            <!-- Controls row -->
            <div class="mt-1 flex items-center gap-2 text-white">
              <button
                type="button"
                class="flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-white/10 text-white transition hover:bg-white/20 active:scale-95"
                :title="playing ? 'Пауза (Space)' : 'Воспроизвести (Space)'"
                @click="togglePlay"
              >
                <svg v-if="playing" class="h-4 w-4" viewBox="0 0 24 24" fill="currentColor">
                  <rect x="6" y="5" width="4" height="14" rx="1.2" />
                  <rect x="14" y="5" width="4" height="14" rx="1.2" />
                </svg>
                <svg v-else class="ml-0.5 h-4 w-4" viewBox="0 0 24 24" fill="currentColor">
                  <path d="M8 5.2c0-.7.8-1.1 1.4-.7l9.2 6.8c.5.4.5 1 0 1.4l-9.2 6.8c-.6.4-1.4 0-1.4-.7V5.2z" />
                </svg>
              </button>

              <span class="shrink-0 text-[11.5px] font-medium tabular-nums text-white/85">
                {{ formatVideoTime(shownTime) }}
                <span class="text-white/40">/</span>
                {{ formatVideoTime(duration) }}
              </span>

              <div class="ml-auto flex shrink-0 items-center gap-1.5">
                <button
                  type="button"
                  class="flex h-7 min-w-[38px] items-center justify-center rounded-full bg-white/10 px-2 text-[11px] font-semibold tabular-nums text-white/90 transition hover:bg-white/20 active:scale-95"
                  title="Скорость воспроизведения"
                  @click="cycleRate"
                >
                  {{ rate }}×
                </button>

                <button
                  type="button"
                  class="flex h-7 w-7 items-center justify-center rounded-full text-white/85 transition hover:bg-white/15 hover:text-white active:scale-95"
                  :title="effectiveVolume === 0 ? 'Включить звук (M)' : 'Без звука (M)'"
                  @click="toggleMute"
                >
                  <svg v-if="effectiveVolume === 0" class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M11 5L6 9H2v6h4l5 4V5z" />
                    <path d="M23 9l-6 6M17 9l6 6" />
                  </svg>
                  <svg v-else-if="effectiveVolume < 0.5" class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M11 5L6 9H2v6h4l5 4V5z" />
                    <path d="M15.54 8.46a5 5 0 010 7.07" />
                  </svg>
                  <svg v-else class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M11 5L6 9H2v6h4l5 4V5z" />
                    <path d="M15.54 8.46a5 5 0 010 7.07" />
                    <path d="M19.07 4.93a10 10 0 010 14.14" />
                  </svg>
                </button>

                <!-- Custom volume slider -->
                <div
                  ref="volumeRef"
                  class="flex h-5 w-16 cursor-pointer touch-none items-center"
                  title="Громкость"
                  @pointerdown="onVolumeDown"
                  @pointermove="onVolumeMove"
                  @pointerup="onVolumeUp"
                  @pointercancel="onVolumeUp"
                >
                  <div class="relative h-1 w-full rounded-full bg-white/20">
                    <div
                      class="absolute inset-y-0 left-0 rounded-full bg-gradient-to-r from-[#0a84ff] to-[#64d2ff]"
                      :style="{ width: `${effectiveVolume * 100}%` }"
                    />
                    <span
                      class="absolute top-1/2 h-2.5 w-2.5 -translate-x-1/2 -translate-y-1/2 rounded-full bg-white shadow-[0_1px_4px_rgba(0,0,0,0.6)] transition-transform"
                      :class="adjustingVolume ? 'scale-125' : ''"
                      :style="{ left: `${effectiveVolume * 100}%` }"
                    />
                  </div>
                </div>

                <button
                  type="button"
                  class="flex h-7 w-7 items-center justify-center rounded-full text-white/85 transition hover:bg-white/15 hover:text-white active:scale-95"
                  :title="fullscreen ? 'Выйти из полного экрана (F)' : 'На весь экран (F)'"
                  @click="toggleFullscreen"
                >
                  <svg v-if="fullscreen" class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M9 3H5a2 2 0 00-2 2v4M15 3h4a2 2 0 012 2v4M21 15v4a2 2 0 01-2 2h-4M3 15v4a2 2 0 002 2h4" />
                  </svg>
                  <svg v-else class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M8 3H5a2 2 0 00-2 2v3M16 3h3a2 2 0 012 2v3M21 16v3a2 2 0 01-2 2h-3M3 16v3a2 2 0 002 2h3" />
                  </svg>
                </button>
              </div>
            </div>
          </div>
        </div>
      </div>

      <img
        v-else-if="url"
        :src="url"
        class="max-h-[92vh] max-w-[94vw] rounded-2xl object-contain shadow-2xl"
      />
      <div
        v-else-if="isVideo"
        class="flex h-64 w-[min(360px,90vw)] flex-col items-center justify-center gap-3 rounded-2xl border border-white/10 bg-white/[0.04] text-white/70"
      >
        <span
          v-if="loading && !error"
          class="h-7 w-7 animate-spin rounded-full border-2 border-white/20 border-t-[#64d2ff]"
        />
        <span class="text-xs">{{ error ? 'Не удалось загрузить видео' : 'Загружаем видео…' }}</span>
        <span v-if="!error && loading" class="text-[10.5px] text-white/45">Подождите немного</span>
        <button
          v-if="error"
          type="button"
          class="rounded-full border border-white/15 bg-white/10 px-3 py-1 text-[11px] text-white transition hover:bg-white/20"
          @click.stop="emit('retry')"
        >
          Повторить
        </button>
      </div>
      <div
        v-if="(loading || error) && !videoUrl && !isVideo"
        class="absolute bottom-3 left-1/2 flex -translate-x-1/2 items-center gap-2 whitespace-nowrap rounded-full bg-black/65 px-3 py-1.5 text-[11px] text-white/85 backdrop-blur-md"
      >
        <span
          v-if="loading && !error"
          class="h-3 w-3 animate-spin rounded-full border-2 border-white/20 border-t-white/80"
        />
        <span v-if="error">Не удалось загрузить</span>
        <span v-else>{{ isVideo ? 'Загружаем видео…' : 'Загружаем оригинал…' }}</span>
        <button
          v-if="error"
          type="button"
          class="rounded-full bg-white/15 px-2 py-0.5 text-[10px] font-medium text-white transition hover:bg-white/25"
          @click.stop="emit('retry')"
        >
          Повторить
        </button>
      </div>
    </div>

    <button
      v-if="hasNext"
      type="button"
      class="absolute right-5 top-1/2 z-10 flex h-11 w-11 -translate-y-1/2 items-center justify-center rounded-full border border-white/15 bg-white/10 text-white/85 backdrop-blur-md transition hover:bg-white/20"
      title="Следующее"
      @click.stop="emit('next')"
    >
      <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <path d="M9 18l6-6-6-6" stroke-linecap="round" stroke-linejoin="round" />
      </svg>
    </button>

    <div
      v-if="counter"
      class="absolute top-4 left-1/2 -translate-x-1/2 rounded-full bg-white/10 px-3 py-1 text-xs font-medium text-white/85 backdrop-blur-md"
    >
      {{ counter }}
    </div>
  </div>
</template>
