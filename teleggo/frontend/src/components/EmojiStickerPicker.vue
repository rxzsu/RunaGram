<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useTelegramStore, type SavedAnimationItem, type StickerItem } from '../stores/telegram'
import { useI18n } from '../utils/i18n'
import { renderEmojiText } from '../utils/emoji'
import TgsPlayer from './TgsPlayer.vue'

const props = defineProps<{ open: boolean }>()
const emit = defineEmits<{
  emoji: [value: string]
  sticker: [item: StickerItem]
  animation: [item: SavedAnimationItem]
  close: []
}>()

const tg = useTelegramStore()
const { t } = useI18n()
const rootRef = ref<HTMLElement | null>(null)
const tab = ref<'emoji' | 'stickers' | 'gifs'>('emoji')
const selectedSetId = ref<string>('')
const hoveredStickerId = ref<number | null>(null)
const hoveredGifId = ref<number | null>(null)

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
  hoveredStickerId.value = null
  tg.loadStickerSet(id)
}

function onStickerEnter(st: StickerItem) {
  hoveredStickerId.value = st.fileId
  if (st.isAnimated || st.isVideo) tg.ensurePickerAsset(st.fileId)
}

function onGifEnter(gif: SavedAnimationItem) {
  hoveredGifId.value = gif.fileId
  tg.ensurePickerAsset(gif.fileId)
}

function onOutsidePointerDown(e: PointerEvent) {
  if (!props.open) return
  const target = e.target as HTMLElement | null
  if (!target) return
  if (rootRef.value?.contains(target)) return
  if (target.closest('[data-emoji-trigger]')) return
  emit('close')
}

function onKeydown(e: KeyboardEvent) {
  if (props.open && e.key === 'Escape') {
    e.stopPropagation()
    emit('close')
  }
}

function activateTabData(cur: 'emoji' | 'stickers' | 'gifs') {
  if (cur === 'stickers') {
    tg.loadInstalledStickerSets()
    ensureFirstSet()
  } else if (cur === 'gifs') {
    tg.loadSavedAnimations()
  }
}

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) activateTabData(tab.value)
    else {
      hoveredStickerId.value = null
      hoveredGifId.value = null
    }
  }
)

watch(tab, activateTabData)

watch(
  () => tg.stickerSets.length,
  () => {
    if (tab.value === 'stickers') ensureFirstSet()
  }
)

onMounted(() => {
  window.addEventListener('pointerdown', onOutsidePointerDown, true)
  window.addEventListener('keydown', onKeydown, true)
  if (props.open) activateTabData(tab.value)
})

onBeforeUnmount(() => {
  window.removeEventListener('pointerdown', onOutsidePointerDown, true)
  window.removeEventListener('keydown', onKeydown, true)
})
</script>

<template>
  <div
    v-if="open"
    ref="rootRef"
    data-glass="panel"
    class="glass-island glass-menu pointer-events-auto absolute bottom-[62px] left-0 z-30 flex h-[320px] w-[320px] flex-col overflow-hidden rounded-[22px] border border-white/12 bg-transparent shadow-2xl"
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
        {{ t('Эмодзи', 'Emoji') }}
      </button>
      <button
        type="button"
        @click="tab = 'stickers'"
        :class="[
          'flex-1 rounded-xl py-1.5 text-xs font-medium transition',
          tab === 'stickers' ? 'bg-white/[0.14] text-white' : 'text-white/55 hover:text-white/85',
        ]"
      >
        {{ t('Стикеры', 'Stickers') }}
      </button>
      <button
        type="button"
        @click="tab = 'gifs'"
        :class="[
          'flex-1 rounded-xl py-1.5 text-xs font-medium transition',
          tab === 'gifs' ? 'bg-white/[0.14] text-white' : 'text-white/55 hover:text-white/85',
        ]"
      >
        GIF
      </button>
    </div>

    <div v-if="tab === 'emoji'" class="flex-1 overflow-y-auto p-2">
      <div class="grid grid-cols-8 gap-0.5">
        <button
          v-for="em in quickEmojis"
          :key="em"
          type="button"
          @click="emit('emoji', em)"
          class="flex h-8 w-8 items-center justify-center rounded-lg text-[18px] leading-none transition hover:scale-110 hover:bg-white/[0.1] active:scale-95"
        >
          <span class="pointer-events-none" v-html="renderEmojiText(em)" />
        </button>
      </div>
    </div>

    <template v-else-if="tab === 'stickers'">
      <div class="flex-1 overflow-y-auto p-2">
        <div v-if="tg.stickerSetsLoading && tg.stickerSets.length === 0" class="flex h-full items-center justify-center text-xs text-white/45">
          {{ t('Загрузка стикеров…', 'Loading stickers…') }}
        </div>
        <div v-else-if="tg.stickerSets.length === 0" class="flex h-full items-center justify-center text-xs text-white/45">
          {{ t('Стикерпаков пока нет', 'No sticker packs yet') }}
        </div>
        <div v-else-if="currentStickers.length === 0" class="flex h-full items-center justify-center text-xs text-white/45">
          {{ t('Загрузка набора…', 'Loading pack…') }}
        </div>
        <div v-else class="grid grid-cols-4 gap-1.5">
          <button
            v-for="st in currentStickers"
            :key="st.fileId"
            type="button"
            @mouseenter="onStickerEnter(st)"
            @mouseleave="hoveredStickerId = null"
            @click="emit('sticker', st)"
            class="flex aspect-square items-center justify-center overflow-hidden rounded-xl p-1 transition hover:scale-105 hover:bg-white/[0.08] active:scale-95"
            :title="st.emoji"
          >
            <TgsPlayer
              v-if="hoveredStickerId === st.fileId && st.isAnimated && tg.giftImages[st.fileId]"
              :src="tg.giftImages[st.fileId]"
            />
            <video
              v-else-if="hoveredStickerId === st.fileId && st.isVideo && tg.giftImages[st.fileId]"
              :src="tg.giftImages[st.fileId]"
              autoplay
              loop
              muted
              playsinline
              class="h-full w-full object-contain"
            />
            <img
              v-else-if="st.thumbFileId && tg.giftImages[st.thumbFileId]"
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

    <div v-else class="flex-1 overflow-y-auto p-2">
      <div v-if="tg.savedAnimationsLoading && tg.savedAnimations.length === 0" class="flex h-full items-center justify-center text-xs text-white/45">
        {{ t('Загрузка GIF…', 'Loading GIFs…') }}
      </div>
      <div v-else-if="tg.savedAnimations.length === 0" class="flex h-full items-center justify-center text-xs text-white/45">
        {{ t('Сохранённых GIF пока нет', 'No saved GIFs yet') }}
      </div>
      <div v-else class="grid grid-cols-3 gap-1.5">
        <button
          v-for="gif in tg.savedAnimations"
          :key="gif.fileId"
          type="button"
          @mouseenter="onGifEnter(gif)"
          @mouseleave="hoveredGifId = null"
          @click="emit('animation', gif)"
          class="relative aspect-square overflow-hidden rounded-xl bg-white/[0.06] transition hover:scale-[1.03] active:scale-95"
        >
          <video
            v-if="hoveredGifId === gif.fileId && tg.giftImages[gif.fileId]"
            :src="tg.giftImages[gif.fileId]"
            autoplay
            loop
            muted
            playsinline
            class="h-full w-full object-cover"
          />
          <img
            v-else-if="gif.thumbFileId && tg.giftImages[gif.thumbFileId]"
            :src="tg.giftImages[gif.thumbFileId]"
            alt="GIF"
            loading="lazy"
            decoding="async"
            class="h-full w-full object-cover"
          />
          <span v-else class="flex h-full w-full items-center justify-center text-[11px] font-semibold text-white/50">GIF</span>
          <span class="pointer-events-none absolute bottom-1 left-1 rounded bg-black/55 px-1 py-px text-[8.5px] font-semibold text-white/90">
            GIF
          </span>
        </button>
      </div>
    </div>
  </div>
</template>
