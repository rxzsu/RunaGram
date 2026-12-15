<script setup vapor lang="ts">
defineProps<{
  url: string | null
  videoUrl?: string | null
  isVideo?: boolean
  loading?: boolean
  hasPrev?: boolean
  hasNext?: boolean
  counter?: string
}>()
const emit = defineEmits<{ close: []; prev: []; next: [] }>()
</script>

<template>
  <div
    v-if="url || videoUrl"
    @click="emit('close')"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/90 p-6 backdrop-blur-md"
  >
    <button
      v-if="hasPrev"
      type="button"
      @click.stop="emit('prev')"
      class="absolute left-5 top-1/2 z-10 flex h-11 w-11 -translate-y-1/2 items-center justify-center rounded-full border border-white/15 bg-white/10 text-white/85 backdrop-blur-md transition hover:bg-white/20"
      title="Назад"
    >
      <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <path d="M15 18l-6-6 6-6" stroke-linecap="round" stroke-linejoin="round" />
      </svg>
    </button>

    <div class="relative flex max-h-full max-w-full items-center justify-center" @click.stop>
      <video
        v-if="isVideo && videoUrl"
        :key="videoUrl"
        :src="videoUrl"
        controls
        autoplay
        playsinline
        class="max-h-[92vh] max-w-[94vw] rounded-2xl bg-black shadow-2xl"
      />
      <img
        v-else-if="url"
        :src="url"
        class="max-h-[92vh] max-w-[94vw] rounded-2xl object-contain shadow-2xl"
      />
      <div
        v-if="loading"
        class="absolute bottom-3 left-1/2 -translate-x-1/2 rounded-full bg-black/60 px-3 py-1 text-[11px] text-white/80 backdrop-blur-md"
      >
        Загружаем оригинал…
      </div>
    </div>

    <button
      v-if="hasNext"
      type="button"
      @click.stop="emit('next')"
      class="absolute right-5 top-1/2 z-10 flex h-11 w-11 -translate-y-1/2 items-center justify-center rounded-full border border-white/15 bg-white/10 text-white/85 backdrop-blur-md transition hover:bg-white/20"
      title="Вперёд"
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
