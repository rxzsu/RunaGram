<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useTelegramStore, type MessageItem } from '../stores/telegram'
import { TeleggoService } from '../../bindings/teleggo'
import { formatTime } from '../utils/format'
import { escapeHtml } from '../utils/richtext'
import ForwardHeader from './ForwardHeader.vue'

const tg = useTelegramStore()

const props = defineProps<{
  msg: MessageItem
  album?: MessageItem[]
  showSender: boolean
  isRead: boolean
  feed?: boolean
}>()

const emit = defineEmits<{
  preview: [url: string, msg: MessageItem]
  reply: []
  remove: []
  react: [emoji: string]
  pin: []
  edit: []
  forward: []
  profile: [userId: number]
  'video-note': [msg: MessageItem]
}>()

const replyTarget = computed(() =>
  props.msg.replyToMessageId
    ? tg.activeMessages.find((m) => m.id === props.msg.replyToMessageId) ?? tg.replyPreviews[`${props.msg.chatId}:${props.msg.id}`]
    : undefined
)

const voiceAudioRef = ref<HTMLAudioElement | null>(null)
const voicePlaying = ref(false)
const voiceProgress = ref(0)
const voiceCurrentTime = ref(0)

const voiceBars = computed(() => {
  if (props.msg.voiceWaveform?.length) return props.msg.voiceWaveform
  const seed = Math.abs(props.msg.id || 1)
  return Array.from({ length: 28 }, (_, i) => {
    const v = ((seed * (i + 3) * 2654435761) >>> 0) % 100
    return 24 + (v % 76)
  })
})

function toggleVoice() {
  const el = voiceAudioRef.value
  if (!el) return
  if (el.paused) {
    void el.play()
    voicePlaying.value = true
  } else {
    el.pause()
    voicePlaying.value = false
  }
}

function onVoiceTimeUpdate() {
  const el = voiceAudioRef.value
  if (!el) return
  voiceCurrentTime.value = el.currentTime
  const dur = el.duration || props.msg.voiceDuration || 1
  voiceProgress.value = Math.min(1, el.currentTime / dur)
}

function seekVoice(e: MouseEvent) {
  const el = voiceAudioRef.value
  const target = e.currentTarget as HTMLElement | null
  if (!el || !target) return
  const rect = target.getBoundingClientRect()
  const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width))
  const dur = el.duration || props.msg.voiceDuration || 0
  if (dur > 0) {
    el.currentTime = ratio * dur
    voiceProgress.value = ratio
  }
}

function formatVoiceTime(sec: number): string {
  const s = Math.max(0, Math.floor(sec))
  const m = Math.floor(s / 60)
  const r = s % 60
  return `${m}:${r.toString().padStart(2, '0')}`
}

const photoBoxRef = ref<HTMLElement | null>(null)
let photoObserver: IntersectionObserver | null = null

function hasPendingMedia(): boolean {
  const msg = props.msg
  if (msg.photoFile?.id && (!msg.photoUrl || msg.photoUrl.startsWith('data:'))) return true
  if (props.album?.some((item) => item.photoFile?.id && (!item.photoUrl || item.photoUrl.startsWith('data:')))) return true
  if (msg.isAnimation && msg.videoFile?.id && !msg.videoUrl) return true
  if (msg.isSticker && msg.stickerFile?.id && !msg.stickerUrl) return true
  if (msg.isVoiceNote && msg.voiceFile?.id && !msg.voiceUrl) return true
  return false
}

// Photos, GIFs, stickers and voice notes start downloading only when the
// message scrolls into view; everything else in the history stays untouched.
function requestVisibleMedia() {
  const msg = props.msg
  if (msg.photoFile?.id) tg.loadMessagePhoto(msg)
  if (props.album) {
    for (const item of props.album) {
      if (item.photoFile?.id) tg.loadMessagePhoto(item)
    }
  }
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

async function saveDocumentAs(msg: MessageItem) {
  const path = msg.documentFile?.local?.path
  if (path && typeof (TeleggoService as any)?.SaveFileAs === 'function') {
    await (TeleggoService as any).SaveFileAs(path, msg.documentName || 'file')
    return
  }
  if (msg.documentUrl) {
    const a = document.createElement('a')
    a.href = msg.documentUrl
    a.download = msg.documentName || 'file'
    a.click()
  }
}

function scrollToReply() {
  if (!props.msg.replyToMessageId) return
  const el = document.querySelector<HTMLElement>(`[data-message-id="${props.msg.replyToMessageId}"]`)
  el?.scrollIntoView({ behavior: 'smooth', block: 'center' })
}

const bodyHtml = computed(() => props.msg.html ?? escapeHtml(props.msg.text))
// Reserve the real photo ratio while the file downloads, so a late thumbnail
// never squashes or crops the message.
const photoStyle = computed(() =>
  props.msg.photoWidth && props.msg.photoHeight
    ? { aspectRatio: `${props.msg.photoWidth} / ${props.msg.photoHeight}` }
    : undefined
)
const giftImage = computed(() => {
  const fileId = props.msg.giftInfo?.thumbFileId
  return fileId ? tg.giftImages[fileId] : undefined
})
const giftStyle = computed(() => {
  const bg = props.msg.giftInfo?.background
  if (!bg) return undefined
  return {
    background: `radial-gradient(circle at 30% 22%, ${bg.center} 0%, ${bg.edge} 100%)`,
    color: bg.text,
  }
})

const noteExpanded = ref(false)
const noteVideoRef = ref<HTMLVideoElement | null>(null)

watch(noteVideoRef, (el) => {
  if (!el) return
  el.muted = !noteExpanded.value
  el.volume = noteExpanded.value ? 1 : 0
  if (el.paused) void el.play().catch(() => {})
}, { immediate: true })

watch(() => tg.activeVideoNote, (v) => {
  if (!v || v.msgId !== props.msg.id) {
    noteExpanded.value = false
    if (noteVideoRef.value) {
      noteVideoRef.value.muted = true
      noteVideoRef.value.volume = 0
    }
  }
})
const noteRoot = ref<HTMLElement | null>(null)
const notePlaying = ref(false)
const noteMuted = ref(false)
let noteObserver: IntersectionObserver | null = null

function formatDuration(seconds?: number) {
  if (!seconds) return ''
  const m = Math.floor(seconds / 60)
  const s = Math.floor(seconds % 60)
  return `${m}:${String(s).padStart(2, '0')}`
}

async function playNote() {
  const el = noteVideoRef.value
  if (!el) return
  try {
    el.muted = false
    await el.play()
    noteMuted.value = false
  } catch {
    // Autoplay with sound can be blocked; start muted instead of doing nothing.
    el.muted = true
    noteMuted.value = true
    await el.play().catch(() => {})
  }
}

async function toggleNote() {
  if (!props.msg.videoUrl) {
    emit('video-note', props.msg)
    return
  }
  const el = noteVideoRef.value
  if (!el) return
  if (el.paused) {
    await el.play().catch(() => {})
  } else {
    el.pause()
  }
}

function toggleNoteSound() {
  const el = noteVideoRef.value
  if (!el) return
  el.muted = !el.muted
  noteMuted.value = el.muted
}

watch(
  () => props.msg.videoUrl,
  async (url) => {
    if (!url) return
    await nextTick()
    void playNote()
  }
)

// Round video messages should behave like videos, not like static pictures.
// Start downloading as soon as the circle scrolls into view (and show the
// cached video immediately when it is already on disk).
onMounted(() => {
  if (!props.msg.isVideoNote) return
  if (props.msg.videoUrl) {
    void nextTick(playNote)
    return
  }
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
  noteVideoRef.value?.pause()
})
</script>

<template>
  <div
    ref="noteRoot"
    :class="[
      'msg-bubble tg-msg-in',
      props.feed ? 'feed' : '',
      props.feed
        ? 'group relative w-full min-w-0 border-b border-white/[0.06] pb-3 text-[14px] leading-snug'
        : 'group relative w-fit min-w-0 max-w-[68%] rounded-2xl text-[14px] leading-snug',
      props.feed
        ? 'bg-transparent p-0'
        : props.msg.photoUrl || props.msg.isVideoNote
          ? 'p-0 bg-transparent'
          : props.msg.isOutgoing
            ? 'ml-auto rounded-br-[6px] bg-gradient-to-br from-[#2b9bff] to-[#0a6ff0] px-3.5 py-2 text-white shadow-[0_2px_14px_rgba(10,132,255,0.22)]'
            : 'mr-auto rounded-bl-[6px] border border-white/[0.05] bg-[#1c1c1e] px-3.5 py-2 text-white/95',
      props.feed ? '' : props.msg.isOutgoing ? 'ml-auto' : 'mr-auto',
    ]"
  >
    <div
      v-if="!props.feed && props.showSender && props.msg.senderName"
      class="mb-0.5 text-[12px] font-medium text-[#64d2ff]"
    >
      <button
        v-if="props.msg.senderUserId"
        type="button"
        class="cursor-pointer text-left transition hover:text-[#9ae6ff] hover:underline"
        title="Открыть профиль"
        @click.stop="emit('profile', props.msg.senderUserId!)"
      >
        {{ props.msg.senderName }}
      </button>
      <span v-else>{{ props.msg.senderName }}</span>
    </div>

    <div
      v-if="props.msg.forward"
      :class="props.msg.photoUrl ? 'px-2 pt-2' : ''"
    >
      <ForwardHeader
        :forward="props.msg.forward"
        :tone="props.feed ? 'feed' : props.msg.isOutgoing ? 'outgoing' : 'incoming'"
      />
    </div>

    <div
      v-if="props.msg.giftInfo"
      class="mt-1 flex items-center gap-2.5 rounded-2xl border border-white/10 bg-black/20 px-2.5 py-2"
    >
      <span
        class="flex h-12 w-12 shrink-0 items-center justify-center rounded-full border border-white/10"
        :style="giftStyle"
      >
        <img
          v-if="giftImage"
          :src="giftImage"
          :alt="props.msg.giftInfo.emoji"
          class="h-10 w-10 object-contain drop-shadow"
        />
        <span v-else class="text-2xl">{{ props.msg.giftInfo.emoji }}</span>
      </span>
      <span class="min-w-0">
        <span class="block text-[12px] font-semibold text-white/90">Подарок</span>
        <span class="block text-[10px] text-white/45">Telegram Stars</span>
      </span>
    </div>

    <button
      v-if="props.msg.replyToMessageId"
      type="button"
      @click="scrollToReply"
      :class="[
        'mb-1.5 flex w-full items-center gap-2 rounded-xl border-l-[2.5px] px-2.5 py-1.5 text-left transition focus:outline-none',
        props.msg.isOutgoing
          ? 'border-white/80 bg-black/15 hover:bg-black/25'
          : 'border-[#64d2ff] bg-white/[0.06] hover:bg-white/[0.1]',
      ]"
    >
      <img
        v-if="replyTarget?.photoUrl"
        :src="replyTarget.photoUrl"
        alt=""
        class="h-7 w-7 shrink-0 rounded-md object-cover"
      />
      <span class="min-w-0 flex-1">
        <span :class="['block truncate text-[11px] font-semibold', props.msg.isOutgoing ? 'text-white' : 'text-[#64d2ff]']">
          {{ replyTarget?.senderName || 'Ответ на сообщение' }}
        </span>
        <span class="block truncate text-[11.5px] text-white/75">
          {{ replyTarget?.text || (replyTarget?.photoUrl ? 'Фото' : replyTarget?.isVideo ? 'Видео' : 'Сообщение') }}
        </span>
      </span>
    </button>

    <div v-if="props.msg.isSticker" class="py-1">
      <video
        v-if="props.msg.stickerUrl && props.msg.stickerIsVideo"
        :src="props.msg.stickerUrl"
        autoplay
        loop
        muted
        playsinline
        class="h-36 w-36 object-contain"
      />
      <img
        v-else-if="props.msg.stickerUrl"
        :src="props.msg.stickerUrl"
        alt=""
        class="h-36 w-36 object-contain"
      />
      <span v-else class="text-5xl">{{ props.msg.text || '🌟' }}</span>
    </div>

    <div v-else-if="props.msg.isVoiceNote" class="flex min-w-[210px] items-center gap-2.5 py-0.5">
      <template v-if="props.msg.voiceUrl">
        <audio
          ref="voiceAudioRef"
          :src="props.msg.voiceUrl"
          preload="metadata"
          @timeupdate="onVoiceTimeUpdate"
          @ended="voicePlaying = false; voiceProgress = 0; voiceCurrentTime = 0"
          class="hidden"
        />
        <button
          type="button"
          @click="toggleVoice"
          :class="[
            'flex h-9 w-9 shrink-0 items-center justify-center rounded-full transition active:scale-95',
            props.msg.isOutgoing ? 'bg-white/25 text-white hover:bg-white/35' : 'bg-[#0a84ff] text-white hover:bg-[#0a84ff]/90',
          ]"
        >
          <svg v-if="voicePlaying" class="h-4 w-4" viewBox="0 0 24 24" fill="currentColor">
            <rect x="6" y="5" width="4" height="14" rx="1" />
            <rect x="14" y="5" width="4" height="14" rx="1" />
          </svg>
          <svg v-else class="ml-0.5 h-4 w-4" viewBox="0 0 24 24" fill="currentColor">
            <path d="M8 5l11 7-11 7z" />
          </svg>
        </button>
        <div class="min-w-0 flex-1">
          <div
            @click="seekVoice"
            class="flex h-6 cursor-pointer items-center gap-[2px]"
            title="Перемотать"
          >
            <span
              v-for="(h, idx) in voiceBars"
              :key="idx"
              :style="{ height: `${h}%` }"
              :class="[
                'w-[2.5px] rounded-full transition-colors',
                idx / voiceBars.length <= voiceProgress
                  ? (props.msg.isOutgoing ? 'bg-white' : 'bg-[#0a84ff]')
                  : (props.msg.isOutgoing ? 'bg-white/35' : 'bg-white/25'),
              ]"
            />
          </div>
          <div class="mt-0.5 text-[10px] text-white/60">
            {{ formatVoiceTime(voicePlaying ? voiceCurrentTime : (props.msg.voiceDuration || 0)) }}
          </div>
        </div>
      </template>
      <span v-else class="text-xs text-white/60">Загрузка голосового…</span>
    </div>

    <div v-else-if="props.msg.isAnimation && props.msg.videoUrl" class="relative min-w-0 max-w-full overflow-hidden rounded-xl">
      <video
        :src="props.msg.videoUrl"
        autoplay
        loop
        muted
        playsinline
        class="block max-h-[320px] w-auto max-w-full rounded-xl object-contain"
      />
    </div>

    <div v-if="props.album && props.album.length > 1" class="grid max-w-[300px] grid-cols-2 gap-1 overflow-hidden rounded-2xl">
      <div
        v-for="(item, i) in props.album"
        :key="item.id"
        @click="emit('preview', item.photoUrl || '', item)"
        :class="[
          'relative cursor-pointer overflow-hidden bg-black/20',
          props.album.length === 3 && i === 0 ? 'col-span-2 aspect-[16/10]' : 'aspect-square',
        ]"
      >
        <img
          v-if="item.photoUrl"
          :src="item.photoUrl"
          alt=""
          :class="['h-full w-full object-cover transition hover:opacity-95', item.photoUrl.startsWith('data:') ? 'blur-sm scale-105' : '']"
        />
        <div v-if="item.isVideo" class="pointer-events-none absolute inset-0 flex items-center justify-center">
          <div class="flex h-9 w-9 items-center justify-center rounded-full bg-black/55">
            <svg class="ml-0.5 h-4 w-4 text-white" viewBox="0 0 24 24" fill="currentColor">
              <path d="M8 5l11 7-11 7z" />
            </svg>
          </div>
        </div>
      </div>
    </div>

    <div
      v-else-if="props.msg.documentFile"
      class="flex min-w-[210px] max-w-[300px] items-center gap-3 py-1"
    >
      <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-[#0a84ff]/20 text-[#64d2ff]">
        <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">
          <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" stroke-linejoin="round" />
          <path d="M14 2v6h6" stroke-linejoin="round" />
        </svg>
      </div>
      <div class="min-w-0 flex-1">
        <div class="truncate text-[13px] font-medium text-white">{{ props.msg.documentName || 'Файл' }}</div>
        <div class="text-[11px] text-white/50">
          {{ props.msg.documentSize ? (props.msg.documentSize > 1048576 ? `${(props.msg.documentSize / 1048576).toFixed(1)} МБ` : `${Math.max(1, Math.round(props.msg.documentSize / 1024))} КБ`) : 'Файл' }}
        </div>
      </div>
      <button
        v-if="props.msg.documentUrl"
        type="button"
        @click="saveDocumentAs(props.msg)"
        class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-[#0a84ff] text-white shadow transition hover:bg-[#0a84ff]/90 active:scale-95"
        title="Сохранить как..."
      >
        <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M12 3v12" />
          <path d="M7 10l5 5 5-5" />
          <path d="M5 21h14" />
        </svg>
      </button>
      <button
        v-else
        type="button"
        @click="tg.downloadDocument(props.msg)"
        class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-white/10 text-white/85 transition hover:bg-white/20 active:scale-95"
        title="Скачать"
      >
        <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M12 4v12" />
          <path d="M7 11l5 5 5-5" />
        </svg>
      </button>
    </div>

    <div v-else-if="props.msg.photoUrl || props.msg.photoFile || props.msg.isVideoNote" class="relative min-w-0 max-w-full">
      <div v-if="props.msg.isVideoNote" class="flex flex-col items-center">
        <div
          :class="[
            'relative rounded-full bg-gradient-to-br from-[#64d2ff]/50 via-[#0a84ff]/35 to-[#bf5af2]/50 p-[2px] shadow-[0_10px_32px_rgba(0,0,0,0.45)] transition-all duration-300 hover:from-[#64d2ff]/70 hover:to-[#bf5af2]/70',
            noteExpanded ? 'h-60 w-60' : 'h-44 w-44',
          ]"
        >
          <div class="relative h-full w-full overflow-hidden rounded-full bg-black">
            <video
              v-if="props.msg.videoUrl"
              ref="noteVideoRef"
              :src="props.msg.videoUrl"
              class="h-full w-full cursor-pointer rounded-full object-cover"
              preload="auto"
              :muted="!noteExpanded"
              loop
              playsinline
              @click="noteExpanded = !noteExpanded; if (noteVideoRef) { noteVideoRef.muted = !noteExpanded; noteVideoRef.volume = noteExpanded ? 1 : 0; if (noteExpanded) { noteVideoRef.currentTime = 0; void noteVideoRef.play() } else if (tg.activeVideoNote?.msgId === props.msg.id) { tg.activeVideoNote = null } }"
              @timeupdate="if (noteExpanded && noteVideoRef) { const d = noteVideoRef.duration || props.msg.videoNoteDuration || 1; tg.activeVideoNote = { msgId: props.msg.id, senderName: props.msg.senderName || 'Видеосообщение', currentTime: noteVideoRef.currentTime, duration: d, progress: Math.min(1, noteVideoRef.currentTime / d) } }"
              @play="notePlaying = true"
              @pause="notePlaying = false"
            />
            <img
              v-else-if="props.msg.photoUrl"
              :src="props.msg.photoUrl"
              alt="Видеосообщение"
              class="h-full w-full rounded-full object-cover opacity-90"
            />
            <div v-else class="flex h-full w-full items-center justify-center text-2xl text-white/25">●</div>

            <button
              v-if="!props.msg.videoUrl"
              type="button"
              class="absolute inset-0 flex items-center justify-center bg-black/25 transition hover:bg-black/10"
              title="Загрузить видеосообщение"
              @click="emit('video-note', props.msg)"
            >
              <span v-if="props.msg.videoLoading" class="flex flex-col items-center gap-1.5">
                <span class="h-9 w-9 animate-spin rounded-full border-2 border-white/25 border-t-white" />
                <span class="text-[10px] font-medium text-white/80">{{ props.msg.videoProgress || 0 }}%</span>
              </span>
              <span
                v-else-if="props.msg.videoError"
                class="flex flex-col items-center gap-1 text-white/85"
              >
                <svg class="h-7 w-7" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <path d="M20 11a8 8 0 10-2.3 5.7" stroke-linecap="round" />
                  <path d="M20 4v7h-7" stroke-linecap="round" stroke-linejoin="round" />
                </svg>
                <span class="text-[10px] font-medium">Ещё раз</span>
              </span>
              <span
                v-else
                class="flex h-12 w-12 items-center justify-center rounded-full bg-black/55 transition hover:scale-105"
              >
                <svg class="ml-0.5 h-5 w-5 text-white" viewBox="0 0 24 24" fill="currentColor">
                  <path d="M8 5l11 7-11 7z" />
                </svg>
              </span>
            </button>

            <button
              v-if="props.msg.videoUrl"
              type="button"
              class="absolute right-2 top-2 z-10 flex h-6 w-6 items-center justify-center rounded-full bg-black/45 text-white/85 transition hover:bg-black/65"
              :title="noteMuted ? 'Включить звук' : 'Выключить звук'"
              @click.stop="toggleNoteSound"
            >
              <svg v-if="noteMuted" class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M11 5L6 9H3v6h3l5 4V5z" stroke-linejoin="round" />
                <path d="M22 9l-6 6M16 9l6 6" stroke-linecap="round" />
              </svg>
              <svg v-else class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M11 5L6 9H3v6h3l5 4V5z" stroke-linejoin="round" />
                <path d="M15.5 8.5a5 5 0 010 7M18 6a8 8 0 010 12" stroke-linecap="round" />
              </svg>
            </button>

            <div
              v-if="props.msg.videoUrl && !notePlaying"
              class="pointer-events-none absolute inset-0 flex items-center justify-center bg-black/25"
            >
              <span class="flex h-12 w-12 items-center justify-center rounded-full bg-black/55">
                <svg class="ml-0.5 h-5 w-5 text-white" viewBox="0 0 24 24" fill="currentColor">
                  <path d="M8 5l11 7-11 7z" />
                </svg>
              </span>
            </div>
          </div>
        </div>
        <div class="mt-1.5 flex items-center gap-1.5 text-[10px] text-white/55">
          <span v-if="props.msg.videoNoteDuration">{{ formatDuration(props.msg.videoNoteDuration) }}</span>
          <span class="text-white/30">·</span>
          <span>{{ formatTime(props.msg.date) }}</span>
          <span v-if="props.msg.isOutgoing" class="inline-flex items-center">
            <svg v-if="props.isRead" class="h-3.5 w-3.5 text-[#64d2ff]" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
              <path d="M2 13l4 4L15 7" stroke-linecap="round" stroke-linejoin="round" />
              <path d="M9 13l4 4L22 7" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
            <svg v-else class="h-3.5 w-3.5 text-white/60" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
              <path d="M5 13l4 4L19 7" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
          </span>
        </div>
      </div>

      <template v-else>
        <div ref="photoBoxRef" class="relative inline-block overflow-hidden rounded-2xl">
          <img
            :src="props.msg.photoUrl"
            @click="emit('preview', props.msg.photoUrl!, props.msg)"
            :style="photoStyle"
            :class="[
              'block h-auto w-auto max-w-full cursor-pointer rounded-2xl object-contain transition hover:opacity-95',
              props.feed ? 'max-h-[560px] rounded-xl' : 'max-h-[460px]',
              props.msg.photoUrl?.startsWith('data:') ? 'min-h-[120px] min-w-[160px] scale-105 blur-sm' : '',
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
            <div class="flex h-10 w-10 items-center justify-center rounded-full bg-black/55">
              <svg class="ml-0.5 h-4 w-4 text-white" viewBox="0 0 24 24" fill="currentColor">
                <path d="M8 5l11 7-11 7z" />
              </svg>
            </div>
          </div>
        </div>
        <span
          v-if="!props.msg.text"
          class="absolute bottom-2 right-2 flex items-center gap-1 rounded-full bg-black/50 px-2 py-0.5 text-[10px] text-white"
        >
          {{ formatTime(props.msg.date) }}
          <span v-if="props.msg.isOutgoing" class="inline-flex items-center">
            <svg v-if="props.isRead" class="h-3.5 w-3.5 text-white" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
              <path d="M2 13l4 4L15 7" stroke-linecap="round" stroke-linejoin="round" />
              <path d="M9 13l4 4L22 7" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
            <svg v-else class="h-3.5 w-3.5 text-white/80" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
              <path d="M5 13l4 4L19 7" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
          </span>
        </span>
      </template>
    </div>

    <div
      v-if="props.msg.text"
      :class="[
        'flex min-w-0 max-w-full items-end gap-2',
        props.msg.photoUrl ? 'px-1 pb-0.5 pt-1.5 text-white' : '',
        props.feed ? 'text-white/95' : '',
      ]"
    >
      <span class="message-text rich-text min-w-0 whitespace-pre-wrap break-words" v-html="bodyHtml" />
      <span
        v-if="!props.feed"
        :class="[
          'flex shrink-0 translate-y-[1px] items-center gap-1 text-[10px] leading-none',
          props.msg.isOutgoing ? 'text-white/75' : 'text-white/40',
        ]"
      >
        {{ formatTime(props.msg.date) }}
        <span v-if="props.msg.isOutgoing" class="inline-flex items-center">
          <svg v-if="props.isRead" class="h-3.5 w-3.5 text-white" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
            <path d="M2 13l4 4L15 7" stroke-linecap="round" stroke-linejoin="round" />
            <path d="M9 13l4 4L22 7" stroke-linecap="round" stroke-linejoin="round" />
          </svg>
          <svg v-else class="h-3.5 w-3.5 text-white/80" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
            <path d="M5 13l4 4L19 7" stroke-linecap="round" stroke-linejoin="round" />
          </svg>
        </span>
      </span>
    </div>

    <div
      v-if="props.msg.reactions?.length"
      :class="['mt-1.5 flex flex-wrap gap-1', props.msg.photoUrl ? 'px-1 pb-1' : '']"
    >
      <button
        v-for="r in props.msg.reactions"
        :key="r.emoji"
        @click="emit('react', r.emoji)"
        :class="[
          'flex items-center gap-1 rounded-full px-2 py-0.5 text-[11px] transition',
          r.isChosen ? 'bg-white/25 text-white' : 'bg-black/25 text-white/80 hover:bg-black/40',
        ]"
      >
        <span>{{ r.emoji }}</span>
        <span>{{ r.count }}</span>
      </button>
    </div>

    <div v-if="props.feed" class="mt-1.5 flex items-center gap-2 text-[11px] text-white/45">
      <span v-if="props.msg.senderName" class="font-medium text-white/65">{{ props.msg.senderName }}</span>
      <span>{{ formatTime(props.msg.date) }}</span>
      <span
        v-if="props.msg.commentCount"
        class="ml-auto flex items-center gap-1 rounded-full bg-white/[0.06] px-2 py-0.5 text-white/60"
        title="Комментарии"
      >
        <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <path d="M21 12a8 8 0 01-8 8H7l-4 3V12a8 8 0 018-8h2a8 8 0 018 8z" stroke-linejoin="round" />
        </svg>
        {{ props.msg.commentCount }}
      </span>
    </div>

    <div
      :class="[
        'pointer-events-none absolute -top-5 flex items-center gap-1 rounded-full border border-white/10 bg-[#1c1c20]/95 px-2 py-1 opacity-0 shadow-lg transition group-hover:pointer-events-auto group-hover:opacity-100',
        props.msg.isOutgoing ? 'right-0' : 'left-0',
      ]"
    >
      <button
        v-for="em in ['👍', '❤️', '🔥', '😂']"
        :key="em"
        @click="emit('react', em)"
        class="rounded-full px-1 text-xs transition hover:scale-125"
      >
        {{ em }}
      </button>
      <span class="mx-0.5 h-3 w-[1px] bg-white/15" />
      <button @click="emit('reply')" class="px-1 text-[11px] text-white/75 hover:text-white" title="Ответить">↩</button>
      <button @click="emit('forward')" class="px-1 text-[11px] text-white/75 hover:text-white" title="Переслать">↗</button>
      <button
        @click="emit('pin')"
        class="flex items-center px-1 text-white/75 hover:text-white"
        :title="props.msg.isPinned ? 'Открепить' : 'Закрепить'"
      >
        <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <path d="M12 17v5" stroke-linecap="round" />
          <path d="M9 3h6l-1 6 3 3v2H7v-2l3-3-1-6z" stroke-linejoin="round" />
        </svg>
      </button>
      <button v-if="props.msg.isOutgoing" @click="emit('edit')" class="px-1 text-[11px] text-white/75 hover:text-white" title="Изменить">✎</button>
      <button @click="emit('remove')" class="px-1 text-[11px] text-[#ff453a]/85 hover:text-[#ff453a]" title="Удалить">✕</button>
    </div>
  </div>
</template>
