<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useTelegramStore, type MessageItem } from '../stores/telegram'
import { usePlayerStore } from '../stores/player'
import { TeleggoService } from '../../bindings/teleggo'
import { formatTime } from '../utils/format'
import { escapeHtml, hydrateLatex, katexVersion, resolveEmojiHtml } from '../utils/richtext'
import { renderEmojiHtml, renderEmojiText } from '../utils/emoji'
import { destroyTgsEmojis, hydrateTgsEmojis } from '../utils/customEmoji'
import ForwardHeader from './ForwardHeader.vue'
import MessageActions from './MessageActions.vue'
import SpecialMessageCard from './SpecialMessageCard.vue'

const tg = useTelegramStore()
const player = usePlayerStore()
const actionsRef = ref<{ openAt: (x: number, y: number) => void } | null>(null)

function onContextMenu(e: MouseEvent) {
  actionsRef.value?.openAt(e.clientX, e.clientY)
}

function onDoubleClick(e: MouseEvent) {
  const target = e.target as HTMLElement | null
  if (target?.closest('button, a, input, textarea, video')) return
  emit('reply')
}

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
const voiceSeeking = ref(false)

const voiceBars = computed(() => {
  if (props.msg.voiceWaveform?.length) return props.msg.voiceWaveform
  const seed = Math.abs(props.msg.id || 1)
  return Array.from({ length: 36 }, (_, i) => {
    const v = ((seed * (i + 3) * 2654435761) >>> 0) % 100
    return 16 + (v % 84)
  })
})

function toggleVoice() {
  const el = voiceAudioRef.value
  if (!el) return
  el.playbackRate = player.voicePlaybackRate
  if (el.paused) {
    void el.play().catch(() => {
      voicePlaying.value = false
    })
    voicePlaying.value = true
  } else {
    el.pause()
    voicePlaying.value = false
  }
}

watch(
  () => player.voicePlaybackRate,
  (rate) => {
    if (voiceAudioRef.value) voiceAudioRef.value.playbackRate = rate
  }
)

function playChatAudioTrack() {
  const track = props.msg.audioTrack
  if (!track) return
  const queue = tg.activeMessages.filter((m) => m.audioTrack).map((m) => m.audioTrack!)
  const idx = queue.findIndex((t) => t.fileId === track.fileId)
  if (idx >= 0) {
    player.playQueue(queue, idx)
  } else {
    player.playQueue([track], 0)
  }
}

function formatAudioMsgDuration(sec: number): string {
  const s = Math.max(0, Math.floor(sec || 0))
  const m = Math.floor(s / 60)
  const r = s % 60
  return `${m}:${String(r).padStart(2, '0')}`
}

function formatAudioMsgSize(bytes: number): string {
  if (!bytes) return ''
  if (bytes >= 1048576) return `${(bytes / 1048576).toFixed(1)} МБ`
  return `${Math.max(1, Math.round(bytes / 1024))} КБ`
}

function onVoiceTimeUpdate() {
  const el = voiceAudioRef.value
  if (!el) return
  voiceCurrentTime.value = el.currentTime
  const dur = el.duration || props.msg.voiceDuration || 1
  voiceProgress.value = Math.min(1, el.currentTime / dur)
}

function seekVoiceAt(clientX: number, target: HTMLElement) {
  const el = voiceAudioRef.value
  if (!el) return
  const rect = target.getBoundingClientRect()
  if (rect.width <= 0) return
  const ratio = Math.max(0, Math.min(1, (clientX - rect.left) / rect.width))
  const dur = el.duration || props.msg.voiceDuration || 0
  if (dur > 0) {
    const next = ratio * dur
    el.currentTime = next
    voiceCurrentTime.value = next
    voiceProgress.value = ratio
  }
}

function onVoicePointerDown(e: PointerEvent) {
  const target = e.currentTarget as HTMLElement | null
  if (!target) return
  target.setPointerCapture?.(e.pointerId)
  voiceSeeking.value = true
  seekVoiceAt(e.clientX, target)
}

function onVoicePointerMove(e: PointerEvent) {
  if (!voiceSeeking.value) return
  const target = e.currentTarget as HTMLElement | null
  if (target) seekVoiceAt(e.clientX, target)
}

function onVoicePointerUp(e: PointerEvent) {
  const target = e.currentTarget as HTMLElement | null
  if (target?.hasPointerCapture?.(e.pointerId)) target.releasePointerCapture(e.pointerId)
  voiceSeeking.value = false
}

function onVoiceEnded() {
  voicePlaying.value = false
  voiceProgress.value = 0
  voiceCurrentTime.value = 0
}

function onVoiceLoaded() {
  const el = voiceAudioRef.value
  if (!el) return
  const dur = el.duration || props.msg.voiceDuration || 1
  voiceProgress.value = Math.min(1, el.currentTime / dur)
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

const docLoading = ref(false)
watch(() => props.msg.documentUrl, (url) => {
  if (url) docLoading.value = false
})

const displayDocName = computed(() => {
  const raw = props.msg.documentName || 'Файл'
  return raw.replace(/^upload_\d{10,}_/, '') || raw
})

function onDownloadDocument() {
  docLoading.value = true
  tg.downloadDocument(props.msg)
}

async function saveDocumentAs(msg: MessageItem) {
  const path = msg.documentFile?.local?.path
  const cleanName = (msg.documentName || 'file').replace(/^upload_\d{10,}_/, '') || 'file'
  if (path && typeof (TeleggoService as any)?.SaveFileAs === 'function') {
    await (TeleggoService as any).SaveFileAs(path, cleanName)
    return
  }
  if (msg.documentUrl) {
    const a = document.createElement('a')
    a.href = msg.documentUrl
    a.download = cleanName
    a.click()
  }
}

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

function scrollToReply() {
  if (!props.msg.replyToMessageId) return
  const el = document.querySelector<HTMLElement>(`[data-message-id="${props.msg.replyToMessageId}"]`)
  el?.scrollIntoView({ behavior: 'smooth', block: 'center' })
}

const hasSpecialContent = computed(
  () => !!(props.msg.poll || props.msg.location || props.msg.contact || props.msg.invoice || props.msg.game || props.msg.call)
)

const bodyHtml = computed(() =>
  renderEmojiHtml(
    resolveEmojiHtml(props.msg.html ?? escapeHtml(props.msg.text), tg.customEmojiAssets)
  )
)

// A local data: thumbnail is still a blurred placeholder, so keep it inside
// the normal message plate until the real file URL replaces it.
const isBlurredPhoto = computed(() => !!props.msg.photoUrl?.startsWith('data:'))

// Animations with a playable URL are rendered by their own <video> branch;
// the photo/thumbnail branch must not render the minithumbnail a second time.
const showPhotoBlock = computed(() => {
  const m = props.msg
  if (m.isAnimation && m.videoUrl) return false
  return !!(m.photoUrl || m.photoFile || m.isVideoNote || m.isVideo)
})

// Stickers, big animated emoji, GIFs, loaded photos and video notes float
// freely: no bubble background, no border, no message padding.
const isBareVisual = computed(
  () =>
    !!props.msg.isSticker ||
    !!props.msg.isAnimatedEmoji ||
    !!props.msg.isAnimation ||
    (!!props.msg.photoUrl && !isBlurredPhoto.value) ||
    !!props.msg.isVideoNote
)

// Media spoilers stay covered until tapped, then reveal for this message only.
const spoilerRevealed = ref(false)
watch(() => props.msg.id, () => { spoilerRevealed.value = false })
const isSpoilerHidden = computed(() => !!props.msg.hasSpoiler && !spoilerRevealed.value)
const photoExtraClass = computed(() => {
  const base = isBlurredPhoto.value ? 'min-h-[120px] min-w-[160px]' : ''
  if (isSpoilerHidden.value) return `${base} blur-2xl scale-110`
  return isBlurredPhoto.value ? `${base} blur-sm` : ''
})

function onPhotoClick() {
  if (isSpoilerHidden.value) {
    spoilerRevealed.value = true
    return
  }
  emit('preview', props.msg.photoUrl!, props.msg)
}

// TGS animations are canvas based and can't live inside v-html, so they are
// mounted right after each HTML patch (and again when an emoji file finishes).
async function hydrateEmojis() {
  await nextTick()
  void hydrateTgsEmojis(noteRoot.value)
  hydrateLatex(noteRoot.value)
}
watch(bodyHtml, hydrateEmojis)
watch(katexVersion, hydrateEmojis)
onMounted(hydrateEmojis)
onBeforeUnmount(() => destroyTgsEmojis(noteRoot.value))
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

async function requestNote() {
  emit('video-note', props.msg)
  await nextTick()
  noteRoot.value?.scrollIntoView({ behavior: 'smooth', block: 'center' })
}

async function toggleNote() {
  if (!props.msg.videoUrl) {
    await requestNote()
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

// A round video without caption, forward or gift: render it without the
// gradient ring around the circle.
const onlyNote = computed(
  () =>
    !!props.msg.isVideoNote &&
    !props.msg.text &&
    !props.msg.forward &&
    !props.msg.giftInfo
)

async function onNoteClick() {
  noteExpanded.value = !noteExpanded.value
  const el = noteVideoRef.value
  if (el) {
    el.muted = !noteExpanded.value
    el.volume = noteExpanded.value ? 1 : 0
    if (noteExpanded.value) {
      el.currentTime = 0
      void el.play().catch(() => {})
    }
  }
  if (noteExpanded.value) {
    // Keep the enlarged circle clear of the header and pinned bar.
    await nextTick()
    noteRoot.value?.scrollIntoView({ behavior: 'smooth', block: 'center' })
  } else if (tg.activeVideoNote?.msgId === props.msg.id) {
    tg.activeVideoNote = null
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
    @contextmenu.prevent="onContextMenu"
    @dblclick="onDoubleClick"
    :class="[
      'msg-bubble overflow-visible',
      props.feed ? 'feed' : '',
      isBareVisual ? 'msg-bare' : '',
      props.feed
        ? 'group relative w-full min-w-0 border-b border-white/[0.06] pb-3 text-[14px] leading-snug'
        : props.msg.isSticker
          ? 'group relative w-36 min-w-0 max-w-[68%] rounded-[24px] text-[14px] leading-snug'
          : 'group relative w-fit min-w-0 max-w-[70%] rounded-[22px] text-[14px] leading-snug',
      props.feed
        ? 'bg-transparent p-0'
        : isBareVisual
          ? 'rounded-[22px] bg-transparent p-0'
          : props.msg.isOutgoing
            ? 'ml-auto rounded-br-[8px] bg-[#0a84ff] px-3.5 py-2 text-white shadow-[0_2px_10px_rgba(0,0,0,0.22)]'
            : 'mr-auto rounded-bl-[8px] border border-white/[0.06] bg-[#26262b] px-3.5 py-2 text-white/95 shadow-[0_2px_10px_rgba(0,0,0,0.22)]',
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
      class="mt-1 flex items-center gap-2.5 rounded-[18px] border border-white/10 bg-black/20 px-2.5 py-2"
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
        <span class="block truncate text-[12px] font-semibold text-white/95">
          {{ props.msg.giftInfo.title || 'Подарок' }}
          <span v-if="props.msg.giftInfo.number" class="ml-0.5 tabular-nums text-[#64d2ff]">#{{ props.msg.giftInfo.number }}</span>
        </span>
        <span class="block truncate text-[10px] text-white/55">
          {{ props.msg.giftInfo.isUpgraded ? (props.msg.giftInfo.modelName || 'Коллекционный подарок') : 'Telegram Stars' }}
        </span>
      </span>
    </div>

    <button
      v-if="props.msg.replyToMessageId"
      type="button"
      @click="scrollToReply"
      :class="[
        'mb-1.5 flex w-full min-w-0 items-center gap-2 overflow-hidden rounded-[14px] border-l-[2.5px] px-2.5 py-1.5 text-left transition focus:outline-none',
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
          <span
            v-if="replyTarget?.senderUserId"
            class="cursor-pointer hover:underline"
            title="Открыть профиль"
            @click.stop="emit('profile', replyTarget.senderUserId!)"
          >{{ replyTarget.senderName || 'Ответ на сообщение' }}</span>
          <template v-else>{{ replyTarget?.senderName || 'Ответ на сообщение' }}</template>
        </span>
        <span
          class="block truncate text-[11.5px] text-white/75"
          v-html="renderEmojiText(replyTarget?.text || (replyTarget?.photoUrl ? 'Фото' : replyTarget?.isVideo ? 'Видео' : 'Сообщение'))"
        />
      </span>
    </button>

    <div v-if="props.msg.isSticker" class="flex items-center justify-center py-0.5">
      <video
        v-if="props.msg.stickerUrl && props.msg.stickerIsVideo"
        :src="props.msg.stickerUrl"
        autoplay
        loop
        muted
        playsinline
        class="h-36 w-36 max-w-full object-contain drop-shadow-[0_5px_16px_rgba(0,0,0,0.32)]"
      />
      <img
        v-else-if="props.msg.stickerUrl"
        :src="props.msg.stickerUrl"
        alt=""
        class="h-36 w-36 max-w-full object-contain drop-shadow-[0_5px_16px_rgba(0,0,0,0.32)]"
      />
      <span v-else class="text-5xl drop-shadow-[0_5px_16px_rgba(0,0,0,0.32)]">{{ props.msg.text || '🌟' }}</span>
    </div>

    <div
      v-else-if="props.msg.audioTrack"
      class="flex w-[256px] max-w-full items-center gap-3 py-0.5"
    >
      <button
        type="button"
        @click.stop="playChatAudioTrack"
        class="relative flex h-11 w-11 shrink-0 items-center justify-center overflow-hidden rounded-full ring-1 ring-white/15 transition hover:scale-[1.04] active:scale-95"
        :title="player.currentTrack?.fileId === props.msg.audioTrack.fileId && player.isPlaying ? 'Пауза' : 'Слушать'"
      >
        <img
          v-if="props.msg.audioTrack.thumbFileId && tg.giftImages[props.msg.audioTrack.thumbFileId]"
          :src="tg.giftImages[props.msg.audioTrack.thumbFileId]"
          alt=""
          class="h-full w-full object-cover"
        />
        <div
          v-else
          class="flex h-full w-full items-center justify-center bg-gradient-to-br from-[#5e5ce6] to-[#0a84ff]"
        />
        <span class="absolute inset-0 flex items-center justify-center bg-black/30 text-white">
          <svg v-if="props.msg.audioTrack.downloading" class="h-4 w-4 animate-spin" viewBox="0 0 24 24" fill="none">
            <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="2.4" stroke-opacity="0.3" />
            <path d="M21 12a9 9 0 0 0-9-9" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" />
          </svg>
          <svg v-else-if="player.currentTrack?.fileId === props.msg.audioTrack.fileId && player.isPlaying" class="h-4 w-4" viewBox="0 0 24 24" fill="currentColor">
            <rect x="6.5" y="5" width="4" height="14" rx="1.2" />
            <rect x="13.5" y="5" width="4" height="14" rx="1.2" />
          </svg>
          <svg v-else class="ml-0.5 h-4 w-4" viewBox="0 0 24 24" fill="currentColor">
            <path d="M8 5l11 7-11 7z" />
          </svg>
        </span>
      </button>
      <div class="min-w-0 flex-1">
        <div class="truncate text-[13px] font-semibold leading-tight text-white">
          {{ props.msg.audioTrack.title }}
        </div>
        <div class="truncate text-[11.5px] leading-tight text-white/70">
          {{ props.msg.audioTrack.performer }}
        </div>
        <div class="mt-0.5 tabular-nums text-[10px] text-white/50">
          {{ formatAudioMsgDuration(props.msg.audioTrack.duration) }}<template v-if="props.msg.audioTrack.size"> · {{ formatAudioMsgSize(props.msg.audioTrack.size) }}</template>
        </div>
      </div>
    </div>

    <div
      v-else-if="props.msg.isVoiceNote"
      :class="[
        'flex w-[236px] max-w-full items-center gap-3 py-0.5',
        props.msg.isOutgoing ? '' : 'text-white',
      ]"
    >
      <template v-if="props.msg.voiceUrl">
        <audio
          ref="voiceAudioRef"
          :src="props.msg.voiceUrl"
          preload="metadata"
          @loadedmetadata="onVoiceLoaded"
          @timeupdate="onVoiceTimeUpdate"
          @play="voicePlaying = true"
          @pause="voicePlaying = false"
          @ended="onVoiceEnded"
          class="hidden"
        />
        <button
          type="button"
          @click="toggleVoice"
          :class="[
            'group/play flex h-11 w-11 shrink-0 items-center justify-center rounded-full shadow-[0_3px_10px_rgba(0,0,0,0.16)] ring-1 ring-white/15 transition duration-200 hover:scale-[1.04] active:scale-95',
            props.msg.isOutgoing
              ? 'bg-white/20 text-white hover:bg-white/28'
              : 'bg-gradient-to-br from-[#5ac8fa] to-[#0a84ff] text-white hover:brightness-110',
          ]"
          :title="voicePlaying ? 'Пауза' : 'Слушать'"
        >
          <svg v-if="voicePlaying" class="h-[18px] w-[18px]" viewBox="0 0 24 24" fill="currentColor">
            <rect x="6.5" y="5" width="4" height="14" rx="1.4" />
            <rect x="13.5" y="5" width="4" height="14" rx="1.4" />
          </svg>
          <svg v-else class="ml-0.5 h-[18px] w-[18px]" viewBox="0 0 24 24" fill="currentColor">
            <path d="M7.5 5.2c0-.9 1-1.4 1.7-.9l9.1 6.8c.6.4.6 1.4 0 1.8l-9.1 6.8c-.7.5-1.7 0-1.7-.9V5.2z" />
          </svg>
        </button>
        <div class="min-w-0 flex-1">
          <div
            @pointerdown="onVoicePointerDown"
            @pointermove="onVoicePointerMove"
            @pointerup="onVoicePointerUp"
            @pointercancel="onVoicePointerUp"
            role="slider"
            aria-label="Позиция воспроизведения"
            :aria-valuemin="0"
            :aria-valuemax="100"
            :aria-valuenow="Math.round(voiceProgress * 100)"
            class="flex h-7 cursor-pointer touch-none select-none items-center gap-[2px]"
            title="Перемотать"
          >
            <span
              v-for="(h, idx) in voiceBars"
              :key="idx"
              :style="{ height: `${Math.max(16, h)}%` }"
              :class="[
                'w-[2.5px] shrink-0 rounded-full transition-[background-color,transform] duration-150',
                (idx + 0.5) / voiceBars.length <= voiceProgress
                  ? (props.msg.isOutgoing ? 'bg-white' : 'bg-[#64d2ff]')
                  : (props.msg.isOutgoing ? 'bg-white/40' : 'bg-white/25'),
              ]"
            />
          </div>
          <div
            :class="[
              'mt-0.5 flex items-center justify-between gap-2 text-[10.5px] font-medium leading-none tabular-nums',
              props.msg.isOutgoing ? 'text-white/80' : 'text-white/50',
            ]"
          >
            <div class="flex items-center gap-1">
              <span>{{ formatVoiceTime(voicePlaying ? voiceCurrentTime : (props.msg.voiceDuration || 0)) }}</span>
              <span v-if="voiceSeeking" :class="props.msg.isOutgoing ? 'text-white/50' : 'text-white/35'">
                · перемотка
              </span>
            </div>
            <button
              type="button"
              @click.stop="player.cycleVoicePlaybackRate()"
              :class="[
                'rounded-full px-1.5 py-[2px] text-[9.5px] font-semibold transition active:scale-95',
                props.msg.isOutgoing
                  ? 'bg-white/20 text-white hover:bg-white/30'
                  : 'bg-white/10 text-white/75 hover:bg-white/20 hover:text-white',
              ]"
              title="Скорость воспроизведения"
            >
              {{ player.voicePlaybackRate }}×
            </button>
          </div>
        </div>
      </template>
      <template v-else>
        <button
          type="button"
          class="flex h-11 w-11 shrink-0 items-center justify-center rounded-full bg-white/[0.12] text-white/70"
          title="Загрузить голосовое"
          @click="tg.loadMessageAttachment(props.msg)"
        >
          <span class="h-4 w-4 animate-spin rounded-full border-2 border-white/25 border-t-white/80" />
        </button>
        <div class="min-w-0 flex-1">
          <div class="flex h-7 items-center gap-[2px] opacity-60">
            <span
              v-for="(h, idx) in voiceBars"
              :key="idx"
              :style="{ height: `${Math.max(16, h)}%` }"
              class="w-[2.5px] shrink-0 animate-pulse rounded-full bg-white/30"
            />
          </div>
          <div class="mt-0.5 text-[10.5px] font-medium leading-none text-white/55">Загрузка…</div>
        </div>
      </template>
    </div>

    <div v-else-if="props.msg.isAnimation && props.msg.videoUrl" class="relative min-w-0 max-w-full overflow-hidden rounded-[18px]">
      <video
        :src="props.msg.videoUrl"
        autoplay
        loop
        muted
        playsinline
        class="block max-h-[320px] w-auto max-w-full rounded-[18px] object-contain"
      />
    </div>

    <div v-if="props.album && props.album.length > 1" class="grid max-w-[300px] grid-cols-2 gap-1 overflow-hidden rounded-[18px]">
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
      <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-[14px] bg-[#0a84ff]/20 text-[#64d2ff]">
        <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">
          <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" stroke-linejoin="round" />
          <path d="M14 2v6h6" stroke-linejoin="round" />
        </svg>
      </div>
      <div class="min-w-0 flex-1">
        <div class="truncate text-[13px] font-medium text-white">{{ displayDocName }}</div>
        <div class="flex items-center gap-1.5 text-[11px] text-white/60">
          <span>{{ docLoading ? 'Загрузка…' : (props.msg.documentSize ? (props.msg.documentSize > 1048576 ? `${(props.msg.documentSize / 1048576).toFixed(1)} МБ` : `${Math.max(1, Math.round(props.msg.documentSize / 1024))} КБ`) : 'Файл') }}</span>
        </div>
      </div>
      <button
        v-if="props.msg.documentUrl"
        type="button"
        @click="saveDocumentAs(props.msg)"
        class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-white/18 text-white shadow transition hover:bg-white/28 active:scale-95"
        title="Сохранить как..."
      >
        <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M12 3v12" />
          <path d="M7 10l5 5 5-5" />
          <path d="M5 21h14" />
        </svg>
      </button>
      <button
        v-else-if="docLoading"
        type="button"
        disabled
        class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-white/15 text-white"
        title="Загрузка…"
      >
        <svg class="h-5 w-5 animate-spin" viewBox="0 0 24 24" fill="none">
          <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="2.4" stroke-opacity="0.25" />
          <path d="M21 12a9 9 0 0 0-9-9" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" />
        </svg>
      </button>
      <button
        v-else
        type="button"
        @click="onDownloadDocument"
        class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-white/15 text-white/90 transition hover:bg-white/25 active:scale-95"
        title="Скачать"
      >
        <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M12 4v12" />
          <path d="M7 11l5 5 5-5" />
        </svg>
      </button>
    </div>

    <div v-else-if="showPhotoBlock" class="relative min-w-0 max-w-full">
      <div v-if="props.msg.isVideoNote" class="flex flex-col items-center">
        <div
          :class="[
            'relative rounded-full transition-all duration-300',
            onlyNote
              ? 'shadow-[0_10px_32px_rgba(0,0,0,0.45)]'
              : 'bg-gradient-to-br from-[#64d2ff]/50 via-[#0a84ff]/35 to-[#bf5af2]/50 p-[2px] shadow-[0_10px_32px_rgba(0,0,0,0.45)] hover:from-[#64d2ff]/70 hover:to-[#bf5af2]/70',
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
              @click="onNoteClick"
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
              @click="requestNote"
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
        <div
          v-if="!props.msg.photoUrl && props.msg.isVideo"
          @click="emit('preview', '', props.msg)"
          class="flex h-40 w-64 max-w-full cursor-pointer items-center justify-center rounded-[20px] border border-white/[0.06] bg-black/35 transition hover:bg-black/50"
        >
          <span class="flex h-11 w-11 items-center justify-center rounded-full bg-black/55">
            <svg class="ml-0.5 h-4 w-4 text-white" viewBox="0 0 24 24" fill="currentColor">
              <path d="M8 5l11 7-11 7z" />
            </svg>
          </span>
        </div>
        <div v-else ref="photoBoxRef" class="relative inline-block overflow-hidden rounded-[20px]">
          <img
            :src="props.msg.photoUrl"
            @click="onPhotoClick"
            :style="photoStyle"
            :class="[
              'block h-auto w-auto max-w-full cursor-pointer rounded-[20px] object-contain transition hover:opacity-95',
              props.feed ? 'max-h-[560px] rounded-[18px]' : 'max-h-[460px]',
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
            <div class="flex h-10 w-10 items-center justify-center rounded-full bg-black/55">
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

    <SpecialMessageCard v-if="hasSpecialContent" :msg="props.msg" />

    <div
      v-if="props.msg.text || (props.msg.isVoiceNote && !props.feed)"
      :class="[
        'flex min-w-0 max-w-full items-end gap-2',
        props.msg.photoUrl || props.msg.isAnimation ? 'px-1 pb-0.5 pt-1.5 text-white' : '',
        props.msg.isSticker ? 'px-0.5 pt-1' : '',
        props.msg.isVoiceNote ? 'mt-0.5 justify-end' : '',
        props.feed ? 'text-white/95' : '',
      ]"
    >
      <span
        v-if="props.msg.text && !(props.msg.isVoiceNote && props.msg.text === '[VoiceNote]')"
        class="message-text rich-text min-w-0 flex-1 whitespace-pre-wrap break-words"
        v-html="bodyHtml"
        @click="onRichTextClick"
      />
      <span
        v-if="!props.feed && !props.msg.isAnimatedEmoji && !props.msg.isSticker"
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
          r.isChosen ? 'bg-[#0a84ff]/45 text-white' : 'bg-black/30 text-white/80 hover:bg-black/45',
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

    <MessageActions
      ref="actionsRef"
      :msg="props.msg"
      :outgoing="props.msg.isOutgoing"
      @reply="emit('reply')"
      @forward="emit('forward')"
      @pin="emit('pin')"
      @edit="emit('edit')"
      @remove="emit('remove')"
      @react="emit('react', $event)"
    />
  </div>
</template>
