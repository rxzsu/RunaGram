<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useTelegramStore, type StickerItem } from '../stores/telegram'

const props = defineProps<{ open: boolean }>()
const emit = defineEmits<{
  emoji: [value: string]
  sticker: [item: StickerItem]
  close: []
}>()

const tg = useTelegramStore()
const tab = ref<'emoji' | 'stickers'>('emoji')
const selectedSetId = ref<string>('')

const quickEmojis = [
  '😀', '😂', '🥹', '😍', '🥰', '😘', '😎', '🤩',
  '🤔', '😏', '😌', '😴', '🤯', '😱', '😭', '😤',
  '😡', '🥺', '🫡', '🤝', '👍', '👎', '👏', '🙏',
  '🙌', '💪', '❤️', '🧡', '💛', '💚', '💙', '💜',
  '🖤', '🤍', '💔', '❤️‍🔥', '🔥', '✨', '⭐', '🌟',
  '💯', '🎉', '🎊', '🎁', '💎', '👑', '⚡', '💀',
  '🤡', '👻', '🤖', '😈', '🙈', '🙉', '🙊', '👀',
  '🫶', '✌️', '🤞', '👌', '🤌', '☕', '🍕', '🎵',
]

const currentStickers = computed(() => {
  if (!selectedSetId.value) return []
  return tg.stickerSetItems[selectedSetId.value] || []
})

function ensureFirstSet() {
  if (selectedSetId.value || tg.stickerSets.length === 0) return
  const first = tg.stickerSets[0].id
  selectedSetId.value = first
  tg.loadStickerSet(first)
}

function selectSet(id: string) {
  selectedSetId.value = id
  tg.loadStickerSet(id)
}

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen && tab.value === 'stickers') {
      tg.loadInstalledStickerSets()
      ensureFirstSet()
    }
  }
)

watch(tab, (t) => {
  if (t === 'stickers') {
    tg.loadInstalledStickerSets()
    ensureFirstSet()
  }
})

watch(
  () => tg.stickerSets.length,
  () => {
    if (tab.value === 'stickers') ensureFirstSet()
  }
)

onMounted(() => {
  if (props.open && tab.value === 'stickers') {
    tg.loadInstalledStickerSets()
    ensureFirstSet()
  }
})
</script>

<template>
  <div
    v-if="open"
    data-glass="panel"
    class="glass-island glass-menu pointer-events-auto absolute bottom-[62px] left-0 z-30 flex h-[300px] w-[308px] flex-col overflow-hidden rounded-[22px] border border-white/12 bg-transparent shadow-2xl"
    @click.stop
  >
    <div class="flex items-center gap-1 border-b border-white/[0.08] p-1.5">
      <button
        type="button"
        @click="tab = 'emoji'"
        :class="[
          'flex-1 rounded-xl py-1.5 text-xs font-medium transition',
          tab === 'emoji' ? 'bg-white/[0.14] text-white' : 'text-white/55 hover:text-white/85',
        ]"
      >
        Эмодзи
      </button>
      <button
        type="button"
        @click="tab = 'stickers'"
        :class="[
          'flex-1 rounded-xl py-1.5 text-xs font-medium transition',
          tab === 'stickers' ? 'bg-white/[0.14] text-white' : 'text-white/55 hover:text-white/85',
        ]"
      >
        Стикеры
      </button>
    </div>

    <div v-if="tab === 'emoji'" class="flex-1 overflow-y-auto p-2">
      <div class="grid grid-cols-8 gap-0.5">
        <button
          v-for="em in quickEmojis"
          :key="em"
          type="button"
          @click="emit('emoji', em)"
          class="flex h-8 w-8 items-center justify-center rounded-lg text-[18px] leading-none transition hover:scale-115 hover:bg-white/[0.1] active:scale-95"
        >
          {{ em }}
        </button>
      </div>
    </div>

    <template v-else>
      <div class="flex-1 overflow-y-auto p-2">
        <div v-if="tg.stickerSetsLoading && tg.stickerSets.length === 0" class="flex h-full items-center justify-center text-xs text-white/45">
          Загрузка стикеров…
        </div>
        <div v-else-if="tg.stickerSets.length === 0" class="flex h-full items-center justify-center text-xs text-white/45">
          Стикерпаков пока нет
        </div>
        <div v-else-if="currentStickers.length === 0" class="flex h-full items-center justify-center text-xs text-white/45">
          Загрузка набора…
        </div>
        <div v-else class="grid grid-cols-4 gap-1.5">
          <button
            v-for="st in currentStickers"
            :key="st.fileId"
            type="button"
            @click="emit('sticker', st)"
            class="flex aspect-square items-center justify-center rounded-xl p-1 transition hover:scale-105 hover:bg-white/[0.08] active:scale-95"
            :title="st.emoji"
          >
            <img
              v-if="st.thumbFileId && tg.giftImages[st.thumbFileId]"
              :src="tg.giftImages[st.thumbFileId]"
              :alt="st.emoji"
              loading="lazy"
              decoding="async"
              class="h-full w-full object-contain"
            />
            <span v-else class="text-2xl">{{ st.emoji || '🌟' }}</span>
          </button>
        </div>
      </div>

      <div v-if="tg.stickerSets.length > 0" class="flex shrink-0 items-center gap-1 overflow-x-auto border-t border-white/[0.08] px-2 py-1.5">
        <button
          v-for="set in tg.stickerSets"
          :key="set.id"
          type="button"
          :title="set.title"
          @click="selectSet(set.id)"
          :class="[
            'flex h-8 w-8 shrink-0 items-center justify-center overflow-hidden rounded-lg transition',
            selectedSetId === set.id ? 'bg-white/[0.16] ring-1 ring-white/20' : 'opacity-65 hover:bg-white/[0.08] hover:opacity-100',
          ]"
        >
          <img
            v-if="set.thumbFileId && tg.giftImages[set.thumbFileId]"
            :src="tg.giftImages[set.thumbFileId]"
            :alt="set.title"
            class="h-6 w-6 object-contain"
          />
          <span v-else class="text-[11px] font-semibold text-white/70">{{ set.title.slice(0, 1) }}</span>
        </button>
      </div>
    </template>
  </div>
</template>
