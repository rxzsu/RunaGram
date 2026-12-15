<script setup lang="ts">
defineProps<{ url: string | null; loading?: boolean }>()
const emit = defineEmits<{ close: [] }>()
</script>

<template>
  <div
    v-if="url"
    @click="emit('close')"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/90 p-6 backdrop-blur-md"
  >
    <div class="relative flex max-h-full max-w-full items-center justify-center">
      <img :src="url" class="max-h-[92vh] max-w-[94vw] rounded-2xl object-contain shadow-2xl" />
      <div
        v-if="loading"
        class="absolute bottom-3 left-1/2 -translate-x-1/2 rounded-full bg-black/60 px-3 py-1 text-[11px] text-white/80 backdrop-blur-md"
      >
        Загружаем оригинал…
      </div>
    </div>
  </div>
</template>
