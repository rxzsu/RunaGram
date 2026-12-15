<script setup vapor lang="ts">
import { computed } from 'vue'

const props = defineProps<{ text: string }>()

const label = computed(() => props.text.replace(/[….]+\s*$/, ''))

const kind = computed(() => {
  if (props.text.startsWith('печатает')) return 'typing'
  if (props.text.includes('записывает')) return 'recording'
  if (props.text.includes('отправляет')) return 'uploading'
  return 'other'
})
</script>

<template>
  <span class="inline-flex min-w-0 items-center gap-1">
    <span
      v-if="kind === 'recording'"
      class="flex h-3 shrink-0 items-end gap-[2px]"
      aria-hidden="true"
    >
      <span
        v-for="i in 3"
        :key="i"
        class="action-bar w-[2px] rounded-full bg-[#ff375f]"
        :style="{ height: `${4 + i * 2}px`, animationDelay: `${(i - 1) * 0.12}s` }"
      />
    </span>

    <span v-else-if="kind !== 'typing'" class="relative flex h-2 w-2 shrink-0" aria-hidden="true">
      <span class="absolute inset-0 animate-ping rounded-full bg-current opacity-60" />
      <span class="h-2 w-2 rounded-full bg-current" />
    </span>

    <span class="min-w-0 truncate">{{ kind === 'typing' ? label : text }}</span>

    <span
      v-if="kind === 'typing'"
      class="inline-flex shrink-0 items-end gap-[2px] pb-[2px]"
      aria-hidden="true"
    >
      <span
        v-for="i in 3"
        :key="i"
        class="typing-dot h-[3px] w-[3px] rounded-full bg-current"
        :style="{ animationDelay: `${(i - 1) * 0.16}s` }"
      />
    </span>
  </span>
</template>
