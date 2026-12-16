<script setup vapor lang="ts">
import { nextTick, ref, watch } from 'vue'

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

watch(
  () => [props.videoUrl, props.isVideo] as const,
  async ([videoUrl, isVideo]) => {
    if (!videoUrl || !isVideo) return
    await nextTick()
    const el = videoRef.value
    if (!el) return
    try {
      await el.play()
    } catch {
      // Autoplay can be blocked; the native controls stay available.
    }
  },
  { immediate: true, flush: 'post' }
)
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
      <video
        v-if="isVideo && videoUrl"
        ref="videoRef"
        :key="videoUrl"
        :src="videoUrl"
        controls
        autoplay
        playsinline
        preload="auto"
        class="max-h-[92vh] max-w-[94vw] rounded-2xl bg-black shadow-2xl"
      />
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
