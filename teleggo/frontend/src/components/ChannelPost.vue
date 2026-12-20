<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useTelegramStore, type MessageItem } from '../stores/telegram'
import { formatCount, formatFeedDateShort } from '../utils/format'
import { escapeHtml, hydrateLatex, katexVersion, resolveEmojiHtml } from '../utils/richtext'
import { renderEmojiHtml } from '../utils/emoji'
import { destroyTgsEmojis, hydrateTgsEmojis } from '../utils/customEmoji'
import ForwardHeader from './ForwardHeader.vue'
import MessageActions from './MessageActions.vue'
import SpecialMessageCard from './SpecialMessageCard.vue'

const props = defineProps<{
  msg: MessageItem
  isRead: boolean
}>()

const noteExpanded = ref(false)
const actionsRef = ref<{ openAt: (x: number, y: number) => void } | null>(null)

function onAddReaction(e: MouseEvent) {
  const el = e.currentTarget as HTMLElement | null
  if (!el) return
  const r = el.getBoundingClientRect()
  actionsRef.value?.openAt(r.left, r.bottom + 6)
}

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
function onRichTextClick(e: MouseEvent) {
  const target = e.target as HTMLElement | null
  const link = target?.closest?.('a') as HTMLAnchorElement | null
  if (!link) return
  const href = link.getAttribute('href') || ''
  if (href && tg.openTelegramLink(href)) {
    e.preventDefault()
    e.stopPropagation()
  }
}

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

function formatCommentLabel(count: number): string {
  const abs = Math.abs(count) % 100
  const mod = abs % 10
  if (abs >= 11 && abs <= 19) return `${count} комментариев`
  if (mod === 1) return `${count} комментарий`
  if (mod >= 2 && mod <= 4) return `${count} комментария`
  return `${count} комментариев`
}

const channelTitle = computed(() => tg.chats[props.msg.chatId]?.title || '')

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
const hasSpecialContent = computed(
  () => !!(props.msg.poll || props.msg.location || props.msg.contact || props.msg.invoice || props.msg.game || props.msg.call)
)

const bodyHtml = computed(() =>
  renderEmojiHtml(
    resolveEmojiHtml(props.msg.html ?? escapeHtml(props.msg.text), tg.customEmojiAssets)
  )
)
const noteRoot = ref<HTMLElement | null>(null)
async function hydrateEmojis() {
  await nextTick()
  void hydrateTgsEmojis(noteRoot.value)
  hydrateLatex(noteRoot.value)
}
watch(bodyHtml, hydrateEmojis)
watch(katexVersion, hydrateEmojis)
onMounted(hydrateEmojis)
onBeforeUnmount(() => destroyTgsEmojis(noteRoot.value))
const photoStyle = computed(() =>
  props.msg.photoWidth && props.msg.photoHeight
    ? { aspectRatio: `${props.msg.photoWidth} / ${props.msg.photoHeight}` }
    : undefined
)
const noteVideoRef = ref<HTMLVideoElement | null>(null)
let noteObserver: IntersectionObserver | null = null

// A channel post that consists of a round video only: no caption, forward or
// gift. Such posts are rendered without the card frame around them.
const onlyNote = computed(
  () =>
    !!props.msg.isVideoNote &&
    !props.msg.text &&
    !props.msg.forward &&
    !props.msg.giftInfo
)

async function onNoteClick() {
  const el = noteVideoRef.value
  if (!el) {
    emit('video-note', props.msg)
    await nextTick()
    noteRoot.value?.scrollIntoView({ behavior: 'smooth', block: 'center' })
    return
  }
  noteExpanded.value = !noteExpanded.value
  el.muted = !noteExpanded.value
  el.volume = noteExpanded.value ? 1 : 0
  if (noteExpanded.value) {
    el.currentTime = 0
    void el.play().catch(() => {})
    // The expanded circle is taller than the collapsed one: center it in the
    // viewport so it never ends up hidden under the pinned bar or header.
    await nextTick()
    noteRoot.value?.scrollIntoView({ behavior: 'smooth', block: 'center' })
  } else if (tg.activeVideoNote?.msgId === props.msg.id) {
    tg.activeVideoNote = null
  }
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
    class="msg-bubble group relative flex w-full min-w-0 max-w-[440px] items-end gap-1.5 self-start"
  >
    <div
      :class="[
        'min-w-0 flex-1 overflow-hidden rounded-[16px]',
        onlyNote
          ? 'bg-transparent'
          : 'border border-white/[0.06] bg-[#18222d]/85 shadow-[0_2px_12px_rgba(0,0,0,0.24)]',
      ]"
    >
      <div v-if="channelTitle" class="px-3 pt-2 text-[12px] font-semibold leading-tight text-[#64d2ff]">
        {{ channelTitle }}
      </div>
      <div v-if="props.msg.forward" class="px-3 pt-1">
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
      <div v-if="props.msg.photoUrl || props.msg.isVideoNote || props.msg.isAnimation" class="relative">
        <template v-if="props.msg.isAnimation">
          <div v-if="props.msg.videoUrl" class="overflow-hidden rounded-[18px]">
            <video
              :src="props.msg.videoUrl"
              autoplay
              loop
              muted
              playsinline
              class="block max-h-[360px] w-auto max-w-full rounded-[18px] object-contain"
            />
          </div>
          <img
            v-else-if="props.msg.photoUrl"
            :src="props.msg.photoUrl"
            alt="GIF"
            class="block max-h-[360px] w-auto max-w-full rounded-[18px] object-contain blur-sm"
          />
        </template>
        <template v-else-if="props.msg.isVideoNote">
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
                @click="onNoteClick"
                @timeupdate="if (noteExpanded && noteVideoRef) { const d = noteVideoRef.duration || props.msg.videoNoteDuration || 1; tg.activeVideoNote = { msgId: props.msg.id, senderName: tg.activeChat?.title || 'Канал', currentTime: noteVideoRef.currentTime, duration: d, progress: Math.min(1, noteVideoRef.currentTime / d) } }"
              />
              <img
                v-else-if="props.msg.photoUrl"
                :src="props.msg.photoUrl"
                alt="Видеосообщение"
                class="h-full w-full cursor-pointer rounded-full object-cover opacity-90"
                @click="onNoteClick"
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

      <div v-if="props.msg.text" class="min-w-0 px-3 pt-1">
        <SpecialMessageCard v-if="hasSpecialContent" :msg="props.msg" />
        <span v-if="props.msg.text" class="message-text rich-text block min-w-0 whitespace-pre-wrap break-words text-[13.5px] leading-[1.35] text-white/95" v-html="bodyHtml" @click="onRichTextClick" />
      </div>

      <div class="flex flex-wrap items-center gap-x-2 gap-y-1 px-3 pb-1.5 pt-1.5 text-[11px] text-white/45">
        <div class="flex flex-wrap items-center gap-1">
          <button
            v-for="r in props.msg.reactions"
            :key="r.emoji"
            type="button"
            @click.stop="emit('react', r.emoji)"
            :class="[
              'flex h-[22px] items-center gap-1 rounded-full px-2 text-[11px] font-medium transition active:scale-95',
              r.isChosen
                ? 'bg-gradient-to-r from-[#0a84ff]/45 to-[#5e5ce6]/40 text-white shadow-[0_0_10px_rgba(10,132,255,0.28)] ring-1 ring-[#64d2ff]/50'
                : 'bg-white/[0.08] text-white/85 ring-1 ring-white/[0.07] hover:scale-105 hover:bg-white/[0.14]',
            ]"
          >
            <span class="text-[12.5px] leading-none">{{ r.emoji }}</span>
            <span class="tabular-nums leading-none">{{ r.count }}</span>
          </button>
          <button
            type="button"
            title="Добавить реакцию"
            class="flex h-[22px] w-[22px] items-center justify-center rounded-full bg-white/[0.06] text-[13px] leading-none text-white/55 ring-1 ring-white/[0.06] transition hover:scale-105 hover:bg-white/[0.14] hover:text-white active:scale-95"
            @click.stop="onAddReaction"
          >
            +
          </button>
          <!-- Circle-only posts show comments right next to the reactions. -->
          <button
            v-if="onlyNote && props.msg.commentCount !== undefined && props.msg.commentCount > 0"
            type="button"
            :title="formatCommentLabel(props.msg.commentCount)"
            class="flex h-[22px] items-center gap-1 rounded-full bg-white/[0.08] px-2 text-[11px] font-medium text-[#64d2ff] ring-1 ring-white/[0.07] transition hover:bg-white/[0.14] active:scale-95"
            @click.stop="emit('comments')"
          >
            <svg class="h-3.5 w-3.5 opacity-90" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9">
              <path d="M21 12a8 8 0 01-8 8H7l-4 3V12a8 8 0 018-8h2a8 8 0 018 8z" stroke-linejoin="round" />
            </svg>
            <span class="tabular-nums">{{ props.msg.commentCount }}</span>
            <svg class="h-3 w-3 text-white/40" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M9 6l6 6-6 6" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
          </button>
        </div>

        <div class="ml-auto flex shrink-0 items-center gap-1.5 tabular-nums text-[10px] text-white/45">
          <span v-if="props.msg.viewCount" class="flex items-center gap-0.5">
            <svg class="h-3 w-3 opacity-80" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M2 12s3.5-6 10-6 10 6 10 6-3.5 6-10 6S2 12 2 12z" />
              <circle cx="12" cy="12" r="2.5" />
            </svg>
            {{ formatCount(props.msg.viewCount) }}
          </span>
          <span v-if="props.msg.authorSignature" class="max-w-[100px] truncate text-white/50">
            {{ props.msg.authorSignature }},
          </span>
          <span>{{ formatFeedDateShort(props.msg.date) }}</span>
        </div>
      </div>

      <button
        v-if="!onlyNote && props.msg.commentCount !== undefined && props.msg.commentCount > 0"
        type="button"
        class="flex w-full items-center justify-between border-t border-white/[0.07] px-3 py-1.5 text-[11.5px] font-medium text-[#64d2ff] transition hover:bg-white/[0.04]"
        @click="emit('comments')"
      >
        <span class="flex items-center gap-1.5">
          <svg class="h-3.5 w-3.5 opacity-90" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9">
            <path d="M21 12a8 8 0 01-8 8H7l-4 3V12a8 8 0 018-8h2a8 8 0 018 8z" stroke-linejoin="round" />
          </svg>
          {{ formatCommentLabel(props.msg.commentCount) }}
        </span>
        <svg class="h-3.5 w-3.5 text-white/35" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <path d="M9 6l6 6-6 6" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
      </button>
    </div>

    <button
      type="button"
      title="Переслать"
      class="mb-0.5 flex h-7 w-7 shrink-0 items-center justify-center rounded-full bg-white/[0.09] text-white/75 transition hover:scale-105 hover:bg-white/[0.16] hover:text-white active:scale-95"
      @click.stop="emit('forward')"
    >
      <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="currentColor">
        <path d="M14 9V5l7 7-7 7v-4.1c-5 0-8.5 1.6-11 5.1 1-5 4-10 11-11z" />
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
