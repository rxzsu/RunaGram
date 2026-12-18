<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useTelegramStore, type MessageItem } from '../stores/telegram'
import { formatCount, formatFeedDate } from '../utils/format'
import { escapeHtml, resolveEmojiHtml } from '../utils/richtext'
import { destroyTgsEmojis, hydrateTgsEmojis } from '../utils/customEmoji'
import ForwardHeader from './ForwardHeader.vue'
import MessageActions from './MessageActions.vue'

const props = defineProps<{
  msg: MessageItem
  isRead: boolean
}>()

const noteExpanded = ref(false)
const actionsRef = ref<{ openAt: (x: number, y: number) => void } | null>(null)

function onContextMenu(e: MouseEvent) {
  actionsRef.value?.openAt(e.clientX, e.clientY)
}

function onDoubleClick(e: MouseEvent) {
  const target = e.target as HTMLElement | null
  if (target?.closest('button, a, input, textarea, video')) return
  emit('reply')
}
const spoilerRevealed = ref(false)
watch(() => props.msg.id, () => { spoilerRevealed.value = false })
const isSpoilerHidden = computed(() => !!props.msg.hasSpoiler && !spoilerRevealed.value)
const photoExtraClass = computed(() => {
  const blurred = !!props.msg.photoUrl?.startsWith('data:')
  const base = blurred ? 'min-h-[120px] min-w-[160px]' : ''
  if (isSpoilerHidden.value) return `${base} blur-2xl scale-110`
  return blurred ? `${base} blur-sm` : ''
})
function onPhotoClick() {
  if (isSpoilerHidden.value) {
    spoilerRevealed.value = true
    return
  }
  emit('preview', props.msg.photoUrl!, props.msg)
}

watch(() => tg.activeVideoNote, (v) => {
  if (!v || v.msgId !== props.msg.id) {
    noteExpanded.value = false
    if (noteVideoRef.value) {
      noteVideoRef.value.muted = true
      noteVideoRef.value.volume = 0
    }
  }
})

const photoBoxRef = ref<HTMLElement | null>(null)
let photoObserver: IntersectionObserver | null = null

function hasPendingMedia(): boolean {
  const msg = props.msg
  if (msg.photoFile?.id && (!msg.photoUrl || msg.photoUrl.startsWith('data:'))) return true
  if (msg.isAnimation && msg.videoFile?.id && !msg.videoUrl) return true
  if (msg.isSticker && msg.stickerFile?.id && !msg.stickerUrl) return true
  if (msg.isVoiceNote && msg.voiceFile?.id && !msg.voiceUrl) return true
  return false
}

// Photos, GIFs, stickers and voice notes start downloading only when the post
// scrolls into view; everything else in the history stays untouched.
function requestVisibleMedia() {
  const msg = props.msg
  if (msg.photoFile?.id) tg.loadMessagePhoto(msg)
  if (msg.isAnimation && msg.videoFile?.id && !msg.videoUrl) tg.loadMessageAnimation(msg)
  if (msg.isSticker || msg.isVoiceNote) tg.loadMessageAttachment(msg)
}

onMounted(() => {
  if (!hasPendingMedia()) return
  if (typeof IntersectionObserver === 'undefined') {
    requestVisibleMedia()
    return
  }
  photoObserver = new IntersectionObserver(
    (entries) => {
      if (!entries.some((e) => e.isIntersecting)) return
      requestVisibleMedia()
      photoObserver?.disconnect()
      photoObserver = null
    },
    { rootMargin: '200px' }
  )
  if (noteRoot.value) photoObserver.observe(noteRoot.value)
})

onBeforeUnmount(() => {
  photoObserver?.disconnect()
  photoObserver = null
})

const emit = defineEmits<{
  preview: [url: string, msg: MessageItem]
  reply: []
  remove: []
  react: [emoji: string]
  pin: []
  edit: []
  forward: []
  comments: []
  'video-note': [msg: MessageItem]
}>()

const tg = useTelegramStore()
const bodyHtml = computed(() =>
  resolveEmojiHtml(props.msg.html ?? escapeHtml(props.msg.text), tg.customEmojiAssets)
)
const noteRoot = ref<HTMLElement | null>(null)
async function hydrateEmojis() {
  await nextTick()
  void hydrateTgsEmojis(noteRoot.value)
}
watch(bodyHtml, hydrateEmojis)
onMounted(hydrateEmojis)
onBeforeUnmount(() => destroyTgsEmojis(noteRoot.value))
const photoStyle = computed(() =>
  props.msg.photoWidth && props.msg.photoHeight
    ? { aspectRatio: `${props.msg.photoWidth} / ${props.msg.photoHeight}` }
    : undefined
)
const noteVideoRef = ref<HTMLVideoElement | null>(null)
let noteObserver: IntersectionObserver | null = null

function toggleNoteVideo() {
  const el = noteVideoRef.value
  if (!el) return
  if (el.paused) void el.play().catch(() => {})
  else el.pause()
}

onMounted(() => {
  if (!props.msg.isVideoNote) return
  if (props.msg.videoUrl) return
  if (typeof IntersectionObserver === 'undefined') {
    emit('video-note', props.msg)
    return
  }
  noteObserver = new IntersectionObserver(
    (entries) => {
      if (!entries.some((e) => e.isIntersecting)) return
      noteObserver?.disconnect()
      noteObserver = null
      if (!props.msg.videoUrl && !props.msg.videoLoading) emit('video-note', props.msg)
    },
    { rootMargin: '160px' }
  )
  if (noteRoot.value) noteObserver.observe(noteRoot.value)
})

onBeforeUnmount(() => {
  noteObserver?.disconnect()
  noteObserver = null
})
</script>

<template>
  <div
    ref="noteRoot"
    @contextmenu.prevent="onContextMenu"
    @dblclick="onDoubleClick"
    class="msg-bubble group relative w-full min-w-0 max-w-[560px] self-start"
  >
    <div class="overflow-hidden rounded-[22px] border border-white/[0.06] bg-[#1c1c22]/90 shadow-[0_2px_14px_rgba(0,0,0,0.22)]">
      <div v-if="props.msg.forward" class="px-3 pt-2">
        <ForwardHeader :forward="props.msg.forward" tone="feed" />
      </div>
      <div v-if="props.msg.giftInfo" class="px-3 pt-2">
        <div class="flex items-center gap-2.5 rounded-2xl border border-white/10 bg-black/25 px-2.5 py-2">
          <span
            class="flex h-12 w-12 shrink-0 items-center justify-center rounded-full border border-white/10"
            :style="
              props.msg.giftInfo.background
                ? {
                    background: `radial-gradient(circle at 30% 22%, ${props.msg.giftInfo.background.center} 0%, ${props.msg.giftInfo.background.edge} 100%)`,
                    color: props.msg.giftInfo.background.text,
                  }
                : undefined
            "
          >
            <img
              v-if="props.msg.giftInfo.thumbFileId && tg.giftImages[props.msg.giftInfo.thumbFileId]"
              :src="tg.giftImages[props.msg.giftInfo.thumbFileId]"
              :alt="props.msg.giftInfo.emoji"
              class="h-10 w-10 object-contain drop-shadow"
            />
            <span v-else class="text-2xl">{{ props.msg.giftInfo.emoji }}</span>
          </span>
          <span class="min-w-0">
            <span class="block truncate text-[12px] font-semibold text-white/95">
              {{ props.msg.giftInfo.title || 'Подарок' }}
              <span v-if="props.msg.giftInfo.number" class="ml-0.5 tabular-nums text-[#64d2ff]">#{{ props.msg.giftInfo.number }}</span>
            </span>
            <span class="block truncate text-[10px] text-white/55">
              {{ props.msg.giftInfo.isUpgraded ? (props.msg.giftInfo.modelName || 'Коллекционный подарок') : 'Telegram Stars' }}
            </span>
          </span>
        </div>
      </div>
      <div v-if="props.msg.photoUrl || props.msg.isVideoNote" class="relative">
        <template v-if="props.msg.isVideoNote">
          <div class="flex justify-center py-3">
            <div
              :class="[
                'relative overflow-hidden rounded-full bg-black transition-all duration-300',
                noteExpanded ? 'h-60 w-60' : 'h-44 w-44',
              ]"
            >
              <video
                v-if="props.msg.videoUrl"
                ref="noteVideoRef"
                :src="props.msg.videoUrl"
                class="h-full w-full cursor-pointer rounded-full object-cover"
                preload="auto"
                loop
                :muted="!noteExpanded"
                playsinline
                @click="noteExpanded = !noteExpanded; if (noteVideoRef) { noteVideoRef.muted = !noteExpanded; noteVideoRef.volume = noteExpanded ? 1 : 0; if (noteExpanded) { noteVideoRef.currentTime = 0; void noteVideoRef.play() } else if (tg.activeVideoNote?.msgId === props.msg.id) { tg.activeVideoNote = null } }"
                @timeupdate="if (noteExpanded && noteVideoRef) { const d = noteVideoRef.duration || props.msg.videoNoteDuration || 1; tg.activeVideoNote = { msgId: props.msg.id, senderName: tg.activeChat?.title || 'Канал', currentTime: noteVideoRef.currentTime, duration: d, progress: Math.min(1, noteVideoRef.currentTime / d) } }"
              />
              <img
                v-else-if="props.msg.photoUrl"
                :src="props.msg.photoUrl"
                alt="Видеосообщение"
                class="h-full w-full cursor-pointer rounded-full object-cover opacity-90"
                @click="emit('video-note', props.msg)"
              />
              <div class="pointer-events-none absolute inset-0 flex items-center justify-center">
                <span
                  v-if="props.msg.videoLoading"
                  class="h-8 w-8 animate-spin rounded-full border-2 border-white/25 border-t-white"
                />
                <span
                  v-else-if="!props.msg.videoUrl"
                  class="flex h-10 w-10 items-center justify-center rounded-full bg-black/55"
                >
                  <svg class="ml-0.5 h-4 w-4 text-white" viewBox="0 0 24 24" fill="currentColor">
                    <path d="M8 5l11 7-11 7z" />
                  </svg>
                </span>
              </div>
            </div>
          </div>
        </template>
        <template v-else>
          <div ref="photoBoxRef" class="relative inline-block overflow-hidden rounded-[18px]">
            <img
              :src="props.msg.photoUrl"
              @click="onPhotoClick"
              :style="photoStyle"
              :class="[
                'block h-auto max-h-[520px] w-auto max-w-full cursor-pointer rounded-[18px] object-contain transition hover:opacity-95',
                photoExtraClass,
              ]"
            />
            <div v-if="props.msg.photoUrl?.startsWith('data:')" class="pointer-events-none absolute inset-0 flex items-center justify-center">
              <div class="flex h-8 w-8 items-center justify-center rounded-full bg-black/55">
                <svg class="h-4 w-4 animate-spin text-white/90" viewBox="0 0 24 24" fill="none">
                  <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="2.5" stroke-opacity="0.25" />
                  <path d="M21 12a9 9 0 0 0-9-9" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" />
                </svg>
              </div>
            </div>
            <div v-else-if="props.msg.isVideo" class="pointer-events-none absolute inset-0 flex items-center justify-center">
              <div class="flex h-11 w-11 items-center justify-center rounded-full bg-black/55">
                <svg class="ml-0.5 h-4 w-4 text-white" viewBox="0 0 24 24" fill="currentColor">
                  <path d="M8 5l11 7-11 7z" />
                </svg>
              </div>
            </div>
            <button
              v-if="isSpoilerHidden"
              type="button"
              class="media-spoiler absolute inset-0 z-20"
              title="Нажмите, чтобы показать"
              @click.stop="spoilerRevealed = true"
            >
              <i v-for="n in 16" :key="n" />
            </button>
          </div>
        </template>
      </div>

      <div v-if="props.msg.text" class="min-w-0 px-3 pt-2">
        <span class="message-text rich-text block min-w-0 whitespace-pre-wrap break-words text-[14px] leading-snug text-white/95" v-html="bodyHtml" />
      </div>

      <div class="flex items-center gap-3 px-3 py-1.5 text-[11px] text-white/40">
        <span>{{ formatFeedDate(props.msg.date) }}</span>
        <span v-if="props.msg.viewCount" class="flex items-center gap-1">
          <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M2 12s3.5-6 10-6 10 6 10 6-3.5 6-10 6S2 12 2 12z" />
            <circle cx="12" cy="12" r="2.5" />
          </svg>
          {{ formatCount(props.msg.viewCount) }}
        </span>
        <div v-if="props.msg.reactions?.length" class="ml-auto flex flex-wrap gap-1">
          <button
            v-for="r in props.msg.reactions"
            :key="r.emoji"
            @click="emit('react', r.emoji)"
            :class="[
              'flex items-center gap-1 rounded-full px-1.5 py-0.5 text-[11px] transition',
              r.isChosen ? 'bg-[#0a84ff]/25 text-white' : 'bg-white/[0.06] text-white/70 hover:bg-white/10',
            ]"
          >
            <span>{{ r.emoji }}</span>
            <span>{{ r.count }}</span>
          </button>
        </div>
      </div>
    </div>

    <button
      v-if="props.msg.commentCount"
      type="button"
      class="mt-1.5 flex w-full items-center justify-between rounded-[18px] border border-white/[0.06] bg-[#1c1c22]/80 px-3.5 py-2.5 text-[12px] text-white/65 backdrop-blur-md transition hover:bg-[#232329]"
      @click="emit('comments')"
    >
      <span class="flex items-center gap-2">
        <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <path d="M21 12a8 8 0 01-8 8H7l-4 3V12a8 8 0 018-8h2a8 8 0 018 8z" stroke-linejoin="round" />
        </svg>
        Прокомментировать
      </span>
      <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <path d="M9 6l6 6-6 6" stroke-linecap="round" stroke-linejoin="round" />
      </svg>
    </button>

    <MessageActions
      ref="actionsRef"
      :msg="props.msg"
      :outgoing="true"
      @reply="emit('reply')"
      @forward="emit('forward')"
      @pin="emit('pin')"
      @edit="emit('edit')"
      @remove="emit('remove')"
      @react="emit('react', $event)"
    />
  </div>
</template>
