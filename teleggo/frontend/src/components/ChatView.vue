<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { useTelegramStore, type MessageItem } from '../stores/telegram'
import { usePlayerStore } from '../stores/player'
import { useI18n } from '../utils/i18n'
import AudioPlayerBar from './AudioPlayerBar.vue'
import EmojiStickerPicker from './EmojiStickerPicker.vue'
import { TeleggoService } from '../../bindings/teleggo'
import { formatDateLabel, formatTime, getInitials } from '../utils/format'
import { renderEmojiText } from '../utils/emoji'
import MessageBubble from './MessageBubble.vue'
import ChannelPost from './ChannelPost.vue'
import ImagePreview from './ImagePreview.vue'
import UserProfile from './UserProfile.vue'
import ChatActionLabel from './ChatActionLabel.vue'

const tg = useTelegramStore()
const player = usePlayerStore()
const { t } = useI18n()
const emojiPickerOpen = ref(false)

function onPickEmoji(em: string) {
  messageInput.value += em
  messageInputRef.value?.focus()
}

async function onPickSticker(item: any) {
  const chatId = tg.activeChatId
  if (!chatId) return
  emojiPickerOpen.value = false
  try {
    await tg.sendSticker(chatId, item)
  } catch (e) {
    tg.notifyError(e instanceof Error ? e.message : String(e))
  }
}

async function onPickAnimation(item: any) {
  const chatId = tg.activeChatId
  if (!chatId) return
  emojiPickerOpen.value = false
  try {
    await tg.sendAnimation(chatId, item)
  } catch (e) {
    tg.notifyError(e instanceof Error ? e.message : String(e))
  }
}

interface PendingAttachment {
  id: number
  path: string
  name: string
  kind: 'photo' | 'document'
  previewUrl?: string
}

const messageInput = ref('')
const previewImageUrl = ref<string | null>(null)
const previewMsg = ref<MessageItem | null>(null)
const messagesRef = ref<HTMLElement | null>(null)
const fileInputRef = ref<HTMLInputElement | null>(null)
const messageInputRef = ref<HTMLInputElement | null>(null)
const showScrollDown = ref(false)
const stickToBottom = ref(true)
const isDragging = ref(false)
// Anchors the viewport while older messages are prepended. Without this the
// browser keeps the numeric scrollTop, so the visible messages jump upward.
let scrollAnchor: { height: number; top: number } | null = null
let scrollAnchorTimer: ReturnType<typeof setTimeout> | undefined
const flashMessageId = ref<number | null>(null)
let flashTimer: ReturnType<typeof setTimeout> | undefined
const pinnedArchiveOpen = ref(false)
const editingMessage = ref<MessageItem | null>(null)
const forwardingMessage = ref<MessageItem | null>(null)
const forwardTarget = ref<number | null>(null)
const pendingAttachments = ref<PendingAttachment[]>([])
let attachmentSeq = 0

function clearScrollAnchor() {
  if (scrollAnchorTimer) clearTimeout(scrollAnchorTimer)
  scrollAnchorTimer = undefined
  scrollAnchor = null
}

let bottomScrollToken = 0
let bottomScrollRaf: number | undefined

function cancelBottomScroll() {
  bottomScrollToken++
  if (bottomScrollRaf !== undefined) {
    cancelAnimationFrame(bottomScrollRaf)
    bottomScrollRaf = undefined
  }
}

const scrollToBottom = (smooth = true) => {
  const token = ++bottomScrollToken
  if (bottomScrollRaf !== undefined) {
    cancelAnimationFrame(bottomScrollRaf)
    bottomScrollRaf = undefined
  }
  showScrollDown.value = false
  stickToBottom.value = true
  nextTick(() => {
    if (token !== bottomScrollToken) return
    const el = messagesRef.value
    if (!el) return
    const dist = el.scrollHeight - el.scrollTop - el.clientHeight
    if (smooth && dist > el.clientHeight * 4) {
      el.scrollTop = Math.max(0, el.scrollHeight - el.clientHeight * 2.5)
    }
    el.scrollTo({ top: el.scrollHeight, behavior: smooth ? 'smooth' : 'auto' })
    let frames = 0
    const check = () => {
      if (token !== bottomScrollToken) return
      const cur = messagesRef.value
      if (!cur) return
      frames++
      const remaining = cur.scrollHeight - cur.scrollTop - cur.clientHeight
      if (remaining <= 2 || frames >= 60) {
        if (remaining > 2) cur.scrollTop = cur.scrollHeight
        bottomScrollRaf = undefined
        return
      }
      bottomScrollRaf = requestAnimationFrame(check)
    }
    bottomScrollRaf = requestAnimationFrame(check)
  })
}

const onMessagesScroll = () => {
  const el = messagesRef.value
  if (!el) return
  const distFromBottom = el.scrollHeight - el.scrollTop - el.clientHeight
  if (bottomScrollRaf === undefined) {
    showScrollDown.value = distFromBottom > 180
    stickToBottom.value = distFromBottom < 80
  }
  if (el.scrollTop < 200 && tg.activeChatId) {
    if (!scrollAnchor && !tg.activeHistoryLoading) {
      scrollAnchor = { height: el.scrollHeight, top: el.scrollTop }
      scrollAnchorTimer = setTimeout(clearScrollAnchor, 5000)
    }
    tg.loadMoreHistory(tg.activeChatId)
  }
}

watch(
  () => tg.activeMessages.length,
  async () => {
    if (!scrollAnchor) return
    const anchor = scrollAnchor
    await nextTick()
    const el = messagesRef.value
    if (!el) return
    const addedHeight = el.scrollHeight - anchor.height
    if (addedHeight <= 0) return
    el.scrollTop = anchor.top + addedHeight
    clearScrollAnchor()
    onMessagesScroll()
  },
  { flush: 'post' }
)

watch(() => tg.activeChatId, clearScrollAnchor)

// Short chats may not fill the viewport, so no scroll event ever fires.
// Keep pulling older pages until the list is scrollable or history ends.
const fillViewport = () => {
  nextTick(() => {
    const el = messagesRef.value
    const chatId = tg.activeChatId
    if (!el || !chatId || !stickToBottom.value) return
    if (el.scrollHeight <= el.clientHeight + 120) {
      tg.loadMoreHistory(chatId)
    }
  })
}

function onPreview(url: string, msg: MessageItem) {
  previewMsg.value = msg
  previewImageUrl.value = msg.photoFullUrl || url
  if (msg.isVideo) tg.openVideoNote(msg)
  else tg.openPhotoPreview(msg)
}

const albumItems = computed(() => {
  const cur = previewMsg.value
  if (!cur) return []
  if (!cur.mediaAlbumId || cur.mediaAlbumId === '0') return [cur]
  return tg.activeMessages.filter((m) => m.mediaAlbumId === cur.mediaAlbumId)
})

const albumIndex = computed(() => {
  const cur = previewMsg.value
  if (!cur) return -1
  return albumItems.value.findIndex((m) => m.id === cur.id)
})

const hasPrevPreview = computed(() => albumIndex.value > 0)
const hasNextPreview = computed(() => albumIndex.value >= 0 && albumIndex.value < albumItems.value.length - 1)
const previewCounter = computed(() =>
  albumItems.value.length > 1 && albumIndex.value >= 0
    ? `${albumIndex.value + 1} / ${albumItems.value.length}`
    : ''
)

const previewLoading = computed(() => {
  const msg = previewMsg.value
  if (!msg) return false
  if (msg.isVideo) return !!msg.videoLoading && !msg.videoUrl
  return !!msg.photoFullFile && !msg.photoFullUrl
})

const previewError = computed(() => {
  const msg = previewMsg.value
  if (!msg) return false
  if (msg.isVideo) {
    return !!msg.videoError || (!msg.videoUrl && !msg.videoLoading && !msg.videoFile?.id)
  }
  return false
})

function stepPreview(delta: number) {
  const next = albumItems.value[albumIndex.value + delta]
  if (!next) return
  onPreview(next.photoUrl || '', next)
}

function retryPreview() {
  const msg = previewMsg.value
  if (!msg) return
  if (msg.isVideo) {
    if (msg.videoError) msg.videoError = false
    tg.openVideoNote(msg)
  } else {
    tg.openPhotoPreview(msg)
  }
}

function closePreview() {
  previewImageUrl.value = null
  previewMsg.value = null
}

// Preview opens with the thumbnail already in memory; swap in the original
// silently when TDLib finishes downloading it.
watch(
  () => previewMsg.value?.photoFullUrl,
  (fullUrl) => {
    if (fullUrl) previewImageUrl.value = fullUrl
  },
)

let jumpToken = 0

// Jumps to a message: instant when it is already in memory, otherwise a single
// TDLib request fetches a window of messages around the target (no paging
// through the whole history and no polling).
async function jumpToMessage(
  chatId: number,
  target: MessageItem | null | undefined,
  errorText = 'Сообщение не удалось загрузить'
) {
  if (!chatId || !target) return
  const token = ++jumpToken
  const findEl = () =>
    messagesRef.value?.querySelector<HTMLElement>(`[data-message-id="${target.id}"]`) ?? null
  let el = findEl()
  if (!el) {
    await tg.loadHistoryAround(chatId, target.id)
    await nextTick()
    // A newer click or a chat switch supersedes this jump.
    if (token !== jumpToken || tg.activeChatId !== chatId) return
    el = findEl()
  }
  if (!el) {
    tg.notifyError(errorText)
    return
  }
  el.scrollIntoView({ behavior: 'smooth', block: 'center' })
  flashMessage(target.id, 1400)
}

const jumpToPinned = () => {
  const chatId = tg.activeChatId
  if (!chatId) return
  void jumpToMessage(chatId, tg.pinnedMessages[chatId], 'Закреплённое сообщение не удалось загрузить')
}

const pinnedArchiveItems = computed(() => {
  const chatId = tg.activeChatId
  return chatId ? (tg.allPinnedMessages[chatId] ?? []) : []
})

const pinnedArchiveLoading = computed(() => {
  const chatId = tg.activeChatId
  return chatId ? !!tg.pinnedMessagesLoading[chatId] : false
})

const pinnedArchiveError = computed(() => {
  const chatId = tg.activeChatId
  return chatId ? (tg.pinnedMessagesError[chatId] ?? '') : ''
})

function openPinnedArchive() {
  const chatId = tg.activeChatId
  if (!chatId) return
  pinnedArchiveOpen.value = true
  tg.loadPinnedMessages(chatId)
}

function closePinnedArchive() {
  pinnedArchiveOpen.value = false
}

function onPinnedBarClick(e: MouseEvent) {
  if (e.shiftKey) {
    e.preventDefault()
    openPinnedArchive()
    return
  }
  void jumpToPinned()
}

function openPinnedItem(item: MessageItem) {
  const chatId = tg.activeChatId
  pinnedArchiveOpen.value = false
  if (chatId) void jumpToMessage(chatId, item, 'Закреплённое сообщение не удалось загрузить')
}

function messagePreviewText(msg: MessageItem): string {
  if (msg.text) return msg.text
  if (msg.isSticker) return msg.giftInfo?.emoji || 'Стикер'
  if (msg.isVideoNote) return 'Видеосообщение'
  if (msg.isVideo) return 'Видео'
  if (msg.isAnimation) return 'GIF'
  if (msg.isVoiceNote) return 'Голосовое сообщение'
  if (msg.documentName) return msg.documentName
  if (msg.photoUrl) return 'Фото'
  if (msg.giftInfo) return 'Подарок'
  return 'Сообщение'
}

const pinnedBarMessage = computed(() => {
  const chatId = tg.activeChatId
  return chatId ? tg.pinnedMessages[chatId] ?? null : null
})

const pinnedBarText = computed(() => {
  const msg = pinnedBarMessage.value
  return msg ? messagePreviewText(msg) : ''
})

const chatMenuOpen = ref(false)
const chatSearchOpen = ref(false)

function closeChatMenuOnOutsideClick(e: MouseEvent) {
  if (!chatMenuOpen.value) return
  const target = e.target as HTMLElement | null
  if (target?.closest?.('[data-chat-menu]')) return
  chatMenuOpen.value = false
}

const SEARCH_PAGE_SIZE = 5
const chatSearchQuery = ref('')
const chatSearchIdx = ref(0)
const chatSearchInputRef = ref<HTMLInputElement | null>(null)
const searchListRef = ref<HTMLElement | null>(null)
const searchVisibleCount = ref(SEARCH_PAGE_SIZE)
let chatSearchTimer: ReturnType<typeof setTimeout> | undefined

const chatSearchMatches = computed(() => {
  const q = chatSearchQuery.value.trim().toLowerCase()
  if (!q) return []
  const seen = new Set<number>()
  const merged: MessageItem[] = []
  // Server-side TDLib results cover the entire chat history (newest first).
  for (const m of tg.chatSearchResults) {
    if (!seen.has(m.id)) {
      seen.add(m.id)
      merged.push(m)
    }
  }
  // Also include local in-memory matches immediately before TDLib responds.
  for (let i = tg.activeMessages.length - 1; i >= 0; i--) {
    const m = tg.activeMessages[i]
    if (!seen.has(m.id) && (m.text || '').toLowerCase().includes(q)) {
      seen.add(m.id)
      merged.push(m)
    }
  }
  return merged
})

const visibleSearchResults = computed(() =>
  chatSearchMatches.value.slice(0, searchVisibleCount.value)
)

const activeMessageCount = computed<number | null>(() => {
  if (!tg.activeChatId) return null
  const key = tg.activeTopicId ? `${tg.activeChatId}:${tg.activeTopicId}` : String(tg.activeChatId)
  const count = tg.chatMessageCounts[key]
  return typeof count === 'number' ? count : null
})

function loadMoreSearchResults() {
  if (searchVisibleCount.value < chatSearchMatches.value.length) {
    searchVisibleCount.value += SEARCH_PAGE_SIZE
    return
  }
  if (tg.chatSearchHasMore && !tg.chatSearchLoadingMore) {
    searchVisibleCount.value += SEARCH_PAGE_SIZE
    tg.loadMoreChatSearch()
  }
}

function onSearchResultsScroll(e: Event) {
  const el = e.target as HTMLElement | null
  if (!el) return
  if (el.scrollTop + el.clientHeight >= el.scrollHeight - 24) loadMoreSearchResults()
}

function selectSearchResult(index: number) {
  chatSearchIdx.value = index
  scrollToSearchMatch(index)
}

function flashMessage(id: number, duration = 1200) {
  flashMessageId.value = id
  if (flashTimer) clearTimeout(flashTimer)
  flashTimer = setTimeout(() => {
    flashMessageId.value = null
    flashTimer = undefined
  }, duration)
}

function scrollToSearchMatch(index: number) {
  const chatId = tg.activeChatId
  const target = chatSearchMatches.value[index]
  if (!chatId || !target) return
  void jumpToMessage(chatId, target, 'Сообщение не удалось загрузить')
}

function openChatSearch() {
  chatSearchOpen.value = true
  chatMenuOpen.value = false
  searchVisibleCount.value = SEARCH_PAGE_SIZE
  void nextTick(() => {
    chatSearchInputRef.value?.focus()
    chatSearchInputRef.value?.select()
    if (chatSearchQuery.value.trim() && chatSearchMatches.value.length) {
      chatSearchIdx.value = 0
      scrollToSearchMatch(0)
    }
  })
}

function closeChatSearch() {
  chatSearchOpen.value = false
  chatSearchQuery.value = ''
  chatSearchIdx.value = 0
  searchVisibleCount.value = SEARCH_PAGE_SIZE
  if (chatSearchTimer) clearTimeout(chatSearchTimer)
  tg.clearChatSearch()
}

function stepChatSearch(delta: number) {
  const list = chatSearchMatches.value
  if (list.length === 0) return
  chatSearchIdx.value = (chatSearchIdx.value + delta + list.length) % list.length
  scrollToSearchMatch(chatSearchIdx.value)
}

watch(chatSearchQuery, (val) => {
  chatSearchIdx.value = 0
  searchVisibleCount.value = SEARCH_PAGE_SIZE
  if (chatSearchTimer) clearTimeout(chatSearchTimer)
  const q = val.trim()
  if (!chatSearchOpen.value || !q || !tg.activeChatId) {
    tg.clearChatSearch()
    return
  }
  const chatId = tg.activeChatId
  chatSearchTimer = setTimeout(() => {
    tg.searchChatMessages(chatId, q)
  }, 250)
})

watch(() => tg.activeChatId, () => {
  if (chatSearchOpen.value) closeChatSearch()
})

const isRecordingVoice = ref(false)
const recordingSeconds = ref(0)
const WAVE_BARS = 28
const recordingWave = ref<number[]>(Array.from({ length: WAVE_BARS }, () => 18))
let mediaRecorder: MediaRecorder | null = null
let recordingStream: MediaStream | null = null
let recordingChunks: BlobPart[] = []
let recordingTimer: ReturnType<typeof setInterval> | undefined
let waveAudioCtx: AudioContext | null = null
let waveAnalyser: AnalyserNode | null = null
let waveRaf: number | undefined
let waveLastTick = 0

function formatRecTime(sec: number): string {
  const m = Math.floor(sec / 60)
  const s = sec % 60
  return `${m}:${String(s).padStart(2, '0')}`
}

function startWaveform(stream: MediaStream) {
  stopWaveform()
  recordingWave.value = Array.from({ length: WAVE_BARS }, () => 18)
  try {
    const AudioCtx = window.AudioContext || (window as any).webkitAudioContext
    if (!AudioCtx) return
    waveAudioCtx = new AudioCtx()
    const source = waveAudioCtx.createMediaStreamSource(stream)
    waveAnalyser = waveAudioCtx.createAnalyser()
    waveAnalyser.fftSize = 64
    source.connect(waveAnalyser)
    const data = new Uint8Array(waveAnalyser.frequencyBinCount)
    const tick = (now: number) => {
      if (!waveAnalyser || !isRecordingVoice.value) return
      if (now - waveLastTick >= 85) {
        waveLastTick = now
        waveAnalyser.getByteFrequencyData(data)
        let sum = 0
        for (let i = 0; i < data.length; i++) sum += data[i]
        const avg = data.length ? sum / data.length : 0
        const level = Math.max(16, Math.min(100, Math.round(16 + (avg / 140) * 84)))
        recordingWave.value = [...recordingWave.value.slice(1), level]
      }
      waveRaf = requestAnimationFrame(tick)
    }
    waveRaf = requestAnimationFrame(tick)
  } catch {
    // ignore Web Audio errors
  }
}

function stopWaveform() {
  if (waveRaf !== undefined) cancelAnimationFrame(waveRaf)
  waveRaf = undefined
  waveAnalyser = null
  if (waveAudioCtx) {
    try {
      void waveAudioCtx.close()
    } catch {
      // already closed
    }
    waveAudioCtx = null
  }
}

// Chromium-based WebViews cannot record OGG/Opus; pick whatever the engine
// supports and fall back to a regular file when it is not a voice-note format.
const VOICE_MIME_CANDIDATES = ['audio/ogg;codecs=opus', 'audio/ogg', 'audio/webm;codecs=opus', 'audio/webm', 'audio/mp4']

function pickRecordingMime(): string {
  if (typeof MediaRecorder === 'undefined' || typeof MediaRecorder.isTypeSupported !== 'function') return ''
  return VOICE_MIME_CANDIDATES.find((type) => MediaRecorder.isTypeSupported(type)) ?? ''
}

function stopRecordingTracks() {
  stopWaveform()
  recordingStream?.getTracks().forEach((t) => t.stop())
  recordingStream = null
}

function cancelVoiceRecording() {
  if (recordingTimer) clearInterval(recordingTimer)
  recordingTimer = undefined
  if (mediaRecorder && mediaRecorder.state !== 'inactive') {
    recordingChunks = []
    mediaRecorder.onstop = null
    try {
      mediaRecorder.stop()
    } catch {
      // already stopped
    }
  }
  mediaRecorder = null
  stopRecordingTracks()
  isRecordingVoice.value = false
  recordingSeconds.value = 0
}

async function toggleVoiceRecording() {
  if (isRecordingVoice.value && mediaRecorder) {
    mediaRecorder.stop()
    return
  }
  if (!navigator.mediaDevices?.getUserMedia) {
    tg.notifyError('Микрофон недоступен')
    return
  }
  try {
    const stream = await navigator.mediaDevices.getUserMedia({ audio: true })
    const mime = pickRecordingMime()
    recordingChunks = []
    recordingStream = stream
    const recorder = mime ? new MediaRecorder(stream, { mimeType: mime }) : new MediaRecorder(stream)
    mediaRecorder = recorder
    const actualMime = recorder.mimeType || mime || 'audio/webm'
    recorder.ondataavailable = (ev) => {
      if (ev.data.size > 0) recordingChunks.push(ev.data)
    }
    recorder.onstop = async () => {
      const chatId = tg.activeChatId
      stopRecordingTracks()
      if (recordingTimer) clearInterval(recordingTimer)
      recordingTimer = undefined
      const dur = recordingSeconds.value
      const chunks = recordingChunks
      recordingChunks = []
      mediaRecorder = null
      isRecordingVoice.value = false
      recordingSeconds.value = 0
      if (!chatId) return
      const blob = new Blob(chunks, { type: actualMime })
      if (blob.size < 100) return
      const isOgg = actualMime.includes('ogg')
      const ext = isOgg ? 'ogg' : actualMime.includes('mp4') ? 'm4a' : 'webm'
      try {
        const buf = new Uint8Array(await blob.arrayBuffer())
        let bin = ''
        for (let i = 0; i < buf.length; i++) bin += String.fromCharCode(buf[i])
        const b64 = btoa(bin)
        const path = await TeleggoService.SaveTempFileBase64(`voice_${Date.now()}.${ext}`, b64)
        if (!path) return
        if (isOgg || path.toLowerCase().endsWith('.ogg')) {
          await tg.sendVoiceNote(chatId, path, Math.max(1, dur))
        } else {
          await tg.sendDocument(path, '')
        }
      } catch (e) {
        tg.notifyError(e instanceof Error ? e.message : String(e))
      }
    }
    recorder.start()
    isRecordingVoice.value = true
    recordingSeconds.value = 0
    startWaveform(stream)
    recordingTimer = setInterval(() => { recordingSeconds.value++ }, 1000)
  } catch {
    stopRecordingTracks()
    tg.notifyError('Нет доступа к микрофону')
  }
}

const onReply = (chatId: number, messageId: number) => {
  const msg = tg.activeMessages.find((m) => m.id === messageId && m.chatId === chatId)
  if (msg) tg.replyingTo = msg
}

const onReact = (msg: { chatId: number; id: number }, emoji: string) => {
  tg.toggleReaction(msg.chatId, msg.id, emoji)
}

const onEdit = (msg: MessageItem) => {
  editingMessage.value = msg
  pendingAttachments.value = []
  messageInput.value = msg.text
  focusInput()
}

const cancelEdit = () => {
  editingMessage.value = null
  messageInput.value = ''
}

const onForward = (msg: MessageItem) => {
  forwardingMessage.value = msg
  forwardTarget.value = null
}

const confirmForward = async () => {
  const msg = forwardingMessage.value
  if (!msg || !forwardTarget.value) return
  await tg.forwardMessage(msg.chatId, msg.id, forwardTarget.value)
  forwardingMessage.value = null
}

watch(
  () => tg.activeChatId,
  () => {
    // Drafts belong to a single chat and must not leak into another one.
    pendingAttachments.value = []
    editingMessage.value = null
    forwardingMessage.value = null
    pinnedArchiveOpen.value = false
    chatMenuOpen.value = false
    closeChatSearch()
    cancelVoiceRecording()
    messageInput.value = ''
    stickToBottom.value = true
    showScrollDown.value = false
    scrollToBottom(false)
    // History and image thumbnails arrive after the first paint.
    setTimeout(() => scrollToBottom(false), 150)
  }
)

watch(
  () => tg.activeMessages.length,
  () => {
    if (stickToBottom.value) scrollToBottom(false)
    fillViewport()
  }
)

const imageExtensions = /\.(png|jpe?g|gif|webp|bmp|heic|avif)$/i

const isImageFile = (file: File) =>
  file.type.startsWith('image/') || imageExtensions.test(file.name)

const isImagePath = (path: string) => imageExtensions.test(path)

const focusInput = () => nextTick(() => messageInputRef.value?.focus())

const removeAttachment = (id: number) => {
  pendingAttachments.value = pendingAttachments.value.filter((a) => a.id !== id)
  focusInput()
}

const stagePath = async (path: string, name: string, kind: 'photo' | 'document') => {
  if (pendingAttachments.value.some((a) => a.path === path)) return
  const attachment: PendingAttachment = { id: ++attachmentSeq, path, name, kind }
  if (kind === 'photo') {
    try {
      attachment.previewUrl = await TeleggoService.ReadLocalFileDataURL(path)
    } catch {
      // Keep the draft even if the thumbnail cannot be generated.
    }
  }
  pendingAttachments.value.push(attachment)
  focusInput()
}

const stageFile = async (file: File) => {
  try {
    const base64 = await new Promise<string | null>((resolve) => {
      const reader = new FileReader()
      reader.onload = () => {
        const res = reader.result as string
        resolve(res.split(',')[1] ?? null)
      }
      reader.onerror = () => resolve(null)
      reader.readAsDataURL(file)
    })
    if (!base64) return
    const kind = isImageFile(file) ? 'photo' : 'document'
    const name = file.name || (kind === 'photo' ? 'screenshot.png' : 'file.bin')
    const path = await TeleggoService.SaveTempFileBase64(name, base64)
    await stagePath(path, name, kind)
  } catch (e) {
    tg.notifyError(e instanceof Error ? e.message : String(e))
  }
}

const stageClipboardPaths = async (paths: string[]) => {
  for (const path of paths) {
    const name = path.split(/[\\/]/).pop() || 'file'
    await stagePath(path, name, isImagePath(path) ? 'photo' : 'document')
  }
}

const handleSend = async () => {
  const text = messageInput.value
  const attachments = [...pendingAttachments.value]
  if (!text.trim() && attachments.length === 0) return

  messageInput.value = ''
  pendingAttachments.value = []
  try {
    if (editingMessage.value) {
      const messageId = editingMessage.value.id
      editingMessage.value = null
      await tg.editMessage(messageId, text)
    } else if (attachments.length === 0) {
      await tg.sendMessage(text)
    } else {
      // The caption belongs to the first attachment, as in other messengers.
      for (let i = 0; i < attachments.length; i++) {
        const attachment = attachments[i]
        const caption = i === 0 ? text : ''
        if (attachment.kind === 'photo') {
          await tg.sendPhoto(attachment.path, caption)
        } else {
          await tg.sendDocument(attachment.path, caption)
        }
      }
    }
    scrollToBottom()
  } catch (e) {
    tg.notifyError(e instanceof Error ? e.message : String(e))
  }
}

const handlePaste = async (e: ClipboardEvent) => {
  if (!tg.activeChatId) return

  // Some WebView2 versions expose copied files as DOM File objects.
  const files = Array.from(e.clipboardData?.files ?? []).filter((f) => f.size > 0)
  if (files.length > 0) {
    e.preventDefault()
    for (const file of files) {
      await stageFile(file)
    }
    return
  }

  const imageFiles: File[] = []
  const items = e.clipboardData?.items
  if (items) {
    for (const item of Array.from(items)) {
      if (item.kind !== 'file' || !item.type.startsWith('image/')) continue
      const file = item.getAsFile()
      if (file && file.size > 0) imageFiles.push(file)
    }
  }
  if (imageFiles.length > 0) {
    e.preventDefault()
    for (const file of imageFiles) {
      await stageFile(file)
    }
    return
  }

  // Let the browser handle ordinary text pasting into the focused input.
  if ((e.clipboardData?.getData('text/plain') ?? '').trim()) return

  // WebView2 does not expose Explorer file drops / screenshots to the DOM.
  // preventDefault must happen synchronously, before awaiting the backend.
  e.preventDefault()
  try {
    const paths = await TeleggoService.ReadClipboardFiles()
    if (paths?.length) await stageClipboardPaths(paths)
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e)
    if (!msg.includes('clipboard has no files')) {
      tg.notifyError('Не удалось прочитать буфер обмена')
    }
  }
}

const isUiModalOpen = () =>
  pinnedArchiveOpen.value ||
  !!forwardingMessage.value ||
  !!tg.profileUserId ||
  !!document.querySelector('[data-ui-modal]')

const handleKeydown = (e: KeyboardEvent) => {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') {
    if (!tg.activeChatId) {
      e.preventDefault()
      const search = document.querySelector<HTMLInputElement>('[data-search-input]')
      search?.focus()
      search?.select()
      return
    }
    if (isUiModalOpen()) return
    e.preventDefault()
    openChatSearch()
    return
  }
  if (e.key === 'Escape' && chatSearchOpen.value) {
    e.preventDefault()
    closeChatSearch()
    return
  }
  if (e.key === 'Escape' && chatMenuOpen.value) {
    chatMenuOpen.value = false
    return
  }
  if (e.key === 'Escape' && pinnedArchiveOpen.value) {
    pinnedArchiveOpen.value = false
    return
  }
  const previewIsOpen = !!previewImageUrl.value || !!previewMsg.value
  if (previewIsOpen) {
    if (e.key === 'ArrowLeft') { e.preventDefault(); stepPreview(-1); return }
    if (e.key === 'ArrowRight') { e.preventDefault(); stepPreview(1); return }
  }
  if (e.key === 'Escape') {
    if (previewIsOpen) closePreview()
    else if (tg.profileUserId) tg.closeUserProfile()
    else if (forwardingMessage.value) forwardingMessage.value = null
    else if (editingMessage.value) cancelEdit()
    else if (pendingAttachments.value.length) pendingAttachments.value = []
    else if (tg.replyingTo) tg.replyingTo = null
    return
  }
  if ((e.ctrlKey || e.metaKey) && e.key === 'Enter' && tg.activeChatId) {
    e.preventDefault()
    void handleSend()
    return
  }
}

onMounted(() => {
  window.addEventListener('paste', handlePaste)
  window.addEventListener('keydown', handleKeydown)
  window.addEventListener('click', closeChatMenuOnOutsideClick)
})
onUnmounted(() => {
  window.removeEventListener('paste', handlePaste)
  window.removeEventListener('keydown', handleKeydown)
  window.removeEventListener('click', closeChatMenuOnOutsideClick)
  if (flashTimer) clearTimeout(flashTimer)
  cancelVoiceRecording()
})

const handleFileSelect = async (e: Event) => {
  const input = e.target as HTMLInputElement
  const files = Array.from(input.files ?? [])
  for (const file of files) {
    await stageFile(file)
  }
  input.value = ''
}

const onDragOver = (e: DragEvent) => {
  if (!Array.from(e.dataTransfer?.types ?? []).includes('Files')) return
  e.preventDefault()
  if (e.dataTransfer) e.dataTransfer.dropEffect = 'copy'
  isDragging.value = true
}

const onDragLeave = (e: DragEvent) => {
  if (e.currentTarget && e.relatedTarget && (e.currentTarget as HTMLElement).contains(e.relatedTarget as Node)) return
  isDragging.value = false
}

const onDrop = async (e: DragEvent) => {
  isDragging.value = false
  const files = Array.from(e.dataTransfer?.files ?? [])
  for (const file of files) {
    await stageFile(file)
  }
}

const groupedMessages = computed(() => {
  const list = tg.activeMessages
  const out: { lead: MessageItem; album: MessageItem[] }[] = []
  for (const m of list) {
    const prev = out[out.length - 1]
    if (m.mediaAlbumId && prev && prev.lead.mediaAlbumId === m.mediaAlbumId) {
      prev.album.push(m)
    } else {
      out.push({ lead: m, album: [m] })
    }
  }
  return out
})

const shouldShowDate = (idx: number) => {
  const list = groupedMessages.value
  if (idx === 0) return true
  const prev = new Date(list[idx - 1].lead.date * 1000).toDateString()
  const curr = new Date(list[idx].lead.date * 1000).toDateString()
  return prev !== curr
}

const isSelfChat = computed(
  () => !!tg.activeChat?.privateUserId && tg.activeChat.privateUserId === tg.me?.id
)
const canOpenActiveProfile = computed(
  () => !!tg.activeChat?.privateUserId && !isSelfChat.value
)

const activeOnline = computed(() => {
  if (isSelfChat.value) return false
  const id = tg.activeChat?.privateUserId
  return !!id && tg.userStatuses[id] === 'в сети'
})

const activeTypingText = computed(
  () => (tg.activeChatId ? tg.typingChats[tg.activeChatId] : '') || ''
)

function pluralRu(n: number, one: string, few: string, many: string): string {
  const abs = Math.abs(n) % 100
  const mod = abs % 10
  if (abs >= 11 && abs <= 19) return many
  if (mod === 1) return one
  if (mod >= 2 && mod <= 4) return few
  return many
}

const activeStatusText = computed(() => {
  const chat = tg.activeChat
  if (!chat) return ''
  if (tg.activeChatId && tg.typingChats[tg.activeChatId]) return tg.typingChats[tg.activeChatId]
  if (chat.isForum) return 'Форум'
  if (isSelfChat.value) return t('Сохранённые сообщения', 'Saved messages')
  if (chat.isPrivate) {
    if (chat.isBot) return 'бот'
    return (chat.privateUserId && tg.userStatuses[chat.privateUserId]) || ''
  }
  if (chat.isChannel) {
    const count = chat.memberCount || 0
    if (count > 0) {
      return `${count.toLocaleString('ru-RU')} ${pluralRu(count, 'подписчик', 'подписчика', 'подписчиков')}`
    }
    return 'Канал'
  }
  if (chat.memberCount && chat.memberCount > 0) {
    const count = chat.memberCount
    return `${count.toLocaleString('ru-RU')} ${pluralRu(count, 'участник', 'участника', 'участников')}`
  }
  return 'Группа'
})
</script>

<template>
  <section
    class="chat-canvas relative flex flex-1 flex-col overflow-hidden bg-[#0b0b0f]"
    @dragover="onDragOver"
    @dragleave="onDragLeave"
    @drop.prevent="onDrop"
  >
    <div
      v-if="tg.authError"
      class="absolute left-1/2 top-20 z-30 -translate-x-1/2 rounded-full border border-rose-500/30 bg-rose-500/25 px-4 py-1.5 text-xs text-rose-200"
    >
      {{ tg.authError }}
    </div>

    <div v-if="!tg.activeChatId" class="relative flex flex-1 flex-col items-center justify-center gap-3">
      <div v-if="player.currentTrack" class="absolute inset-x-3 top-3 z-20">
        <AudioPlayerBar />
      </div>
      <div
        data-glass="panel"
        class="glass-island flex flex-col items-center gap-3 rounded-[32px] bg-[#1c1c22]/60 px-8 py-7 text-white/40"
      >
        <div class="flex h-14 w-14 items-center justify-center rounded-[20px] bg-white/[0.06] text-white/30">
          <svg class="h-7 w-7" viewBox="0 0 24 24" fill="currentColor">
            <path d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm4.64 6.8c-.15 1.58-.8 5.42-1.13 7.19-.14.75-.42 1-.68 1.03-.58.05-1.02-.38-1.58-.75-.88-.58-1.38-.94-2.23-1.5-.99-.65-.35-1.01.22-1.59.15-.15 2.71-2.48 2.76-2.69a.2.2 0 00-.05-.18c-.06-.05-.14-.03-.21-.02-.09.02-1.49.95-4.22 2.79-.4.27-.76.41-1.08.4-.36-.01-1.04-.2-1.55-.37-.63-.2-1.12-.31-1.08-.66.02-.18.27-.36.74-.55 2.92-1.27 4.86-2.11 5.83-2.51 2.78-1.16 3.35-1.36 3.73-1.36.08 0 .27.02.39.12.1.08.13.19.14.27-.01.06.01.24 0 .38z"/>
          </svg>
        </div>
        <div class="text-xs">{{ t('Выбери чат, чтобы начать общение', 'Select a chat to start messaging') }}</div>
      </div>
    </div>

    <template v-else>
      <!-- Floating Liquid Glass header island -->
      <header
        data-glass="panel"
        class="glass-island absolute inset-x-3 top-3 z-30 flex h-14 items-center justify-between gap-3 rounded-[28px] bg-transparent px-3"
      >
        <div
          :class="[
            'flex min-w-0 items-center gap-3 rounded-full py-1 pl-0.5 pr-3 transition',
            canOpenActiveProfile ? 'cursor-pointer hover:opacity-85' : '',
          ]"
          :title="canOpenActiveProfile ? 'Открыть профиль' : undefined"
          @click="canOpenActiveProfile && tg.openUserProfile(tg.activeChat!.privateUserId!)"
        >
          <div class="relative shrink-0">
            <img
              v-if="tg.activeChat?.avatarUrl"
              :src="tg.activeChat.avatarUrl"
              :alt="tg.activeChat.title"
              class="h-10 w-10 rounded-full object-cover ring-1 ring-white/15"
            />
            <div v-else class="flex h-10 w-10 items-center justify-center rounded-full bg-white/10 text-xs font-semibold">
              {{ getInitials(tg.activeChat?.title || '') }}
            </div>
            <Transition name="status-dot">
              <span
                v-if="activeOnline"
                class="absolute -bottom-0.5 -right-0.5 h-3 w-3 rounded-full border-2 border-[#1c1c22] bg-[#30d158]"
                title="В сети"
              />
            </Transition>
          </div>
          <div class="min-w-0 text-left">
            <div class="max-w-[240px] truncate text-[14.5px] font-semibold leading-tight tracking-[-0.01em] text-white">{{ tg.activeChat?.title }}</div>
            <Transition name="status-fade" mode="out-in">
              <div
                :key="activeTypingText || activeStatusText"
                :class="[
                  'flex min-h-[14px] items-center text-[11.5px] leading-tight transition-colors duration-300',
                  activeOnline || activeTypingText ? 'text-[#0a84ff]' : 'text-white/50',
                ]"
              >
                <ChatActionLabel v-if="activeTypingText" :text="activeTypingText" />
                <template v-else>{{ activeStatusText }}</template>
              </div>
            </Transition>
          </div>
        </div>

        <div class="flex shrink-0 items-center gap-1.5">
          <button
            type="button"
            @click="openChatSearch"
            class="flex h-9 w-9 items-center justify-center rounded-full bg-white/[0.06] text-white/75 transition hover:bg-white/[0.12] hover:text-white active:scale-95"
            title="Поиск по чату (Ctrl+F)"
          >
            <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <circle cx="11" cy="11" r="7" />
              <path d="M21 21l-4.35-4.35" stroke-linecap="round" />
            </svg>
          </button>

          <div class="relative" data-chat-menu>
            <button
              type="button"
              @click.stop="chatMenuOpen = !chatMenuOpen"
              :class="[
                'flex h-9 w-9 items-center justify-center rounded-full transition active:scale-95',
                chatMenuOpen ? 'bg-white/[0.14] text-white' : 'bg-white/[0.06] text-white/75 hover:bg-white/[0.12] hover:text-white',
              ]"
              title="Меню чата"
            >
              <svg class="h-4 w-4" viewBox="0 0 24 24" fill="currentColor">
                <circle cx="12" cy="5" r="1.8" />
                <circle cx="12" cy="12" r="1.8" />
                <circle cx="12" cy="19" r="1.8" />
              </svg>
            </button>
            <Transition name="status-fade">
              <div
                v-if="chatMenuOpen"
                data-glass="panel"
                @click.stop
                class="glass-island glass-menu absolute right-0 top-11 z-30 w-56 overflow-hidden rounded-[22px] border border-white/10 bg-transparent p-1.5 text-[13px] shadow-2xl"
              >
                <button
                  type="button"
                  @click="chatMenuOpen = false; tg.toggleMute(tg.activeChatId!)"
                  class="flex w-full items-center gap-2.5 rounded-[16px] px-3 py-2 text-left text-white/90 transition hover:bg-white/[0.08]"
                >
                  <span>{{ tg.activeChat?.isMuted ? 'Включить уведомления' : 'Выключить уведомления' }}</span>
                </button>
                <button
                  v-if="canOpenActiveProfile"
                  type="button"
                  @click="chatMenuOpen = false; tg.openUserProfile(tg.activeChat!.privateUserId!)"
                  class="flex w-full items-center gap-2.5 rounded-[16px] px-3 py-2 text-left text-white/90 transition hover:bg-white/[0.08]"
                >
                  <span>Показать профиль</span>
                </button>
                <div class="my-1 h-px bg-white/[0.07]" />
                <button
                  type="button"
                  @click="chatMenuOpen = false; tg.deleteChat(tg.activeChatId!)"
                  class="flex w-full items-center gap-2.5 rounded-[16px] px-3 py-2 text-left text-[#ff5b52] transition hover:bg-[#ff453a]/15"
                >
                  <span>Удалить чат</span>
                </button>
              </div>
            </Transition>
          </div>
        </div>
      </header>

      <!-- Stacked player bar directly under the header -->
      <div
        v-if="player.currentTrack"
        class="pointer-events-auto absolute inset-x-3 top-[74px] z-20"
      >
        <AudioPlayerBar />
      </div>

      <!-- Pinned message: slim full-width Liquid Glass bar under the header / player -->
      <div
        v-if="pinnedBarMessage && !chatSearchOpen"
        data-glass="panel"
        :class="[
          'glass-island glass-island-thin absolute inset-x-3 z-20 flex items-center gap-2.5 rounded-[18px] bg-transparent px-3 py-1.5',
          player.currentTrack ? 'top-[124px]' : 'top-[74px]',
        ]"
      >
        <span class="h-7 w-[3px] shrink-0 rounded-full bg-[#0a84ff]" />
        <img
          v-if="pinnedBarMessage.photoUrl"
          :src="pinnedBarMessage.photoUrl"
          alt=""
          class="h-8 w-8 shrink-0 rounded-[8px] object-cover ring-1 ring-white/10"
        />
        <button
          type="button"
          class="min-w-0 flex-1 overflow-hidden text-left"
          title="Перейти к закреплённому · Shift+ЛКМ — все закреплённые"
          @click="onPinnedBarClick"
        >
          <div class="text-[11px] font-semibold leading-tight text-[#0a84ff]">Закреплённое сообщение</div>
          <div class="mt-0.5 truncate text-[12.5px] leading-tight text-white/85">{{ pinnedBarText }}</div>
        </button>
        <div class="flex shrink-0 items-center gap-0.5">
          <button
            type="button"
            class="flex h-7 w-7 items-center justify-center rounded-full text-white/45 transition hover:bg-white/10 hover:text-white"
            title="Все закреплённые"
            @click="openPinnedArchive"
          >
            <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="currentColor">
              <path d="M16 12V4h1V2H7v2h1v8l-2 2v2h5.2v6h1.6v-6H18v-2l-2-2z" />
            </svg>
          </button>
          <button
            type="button"
            class="flex h-7 w-7 items-center justify-center rounded-full text-[11px] text-white/45 transition hover:bg-white/10 hover:text-white"
            title="Открепить"
            @click="tg.togglePin(pinnedBarMessage.chatId, pinnedBarMessage.id, false)"
          >
            ✕
          </button>
        </div>
      </div>

      <!-- In-chat search island (Ctrl+F) -->
      <div
        v-if="chatSearchOpen"
        data-glass="panel"
        :class="[
          'glass-island glass-island-thin absolute inset-x-3 z-30 flex items-center gap-2 rounded-full bg-[#1c1c22]/75 px-3.5 py-2',
          player.currentTrack ? 'top-[124px]' : 'top-[74px]',
        ]"
      >
        <svg class="h-4 w-4 shrink-0 text-white/45" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <circle cx="11" cy="11" r="7" />
          <path d="M21 21l-4.35-4.35" stroke-linecap="round" />
        </svg>
        <input
          ref="chatSearchInputRef"
          v-model="chatSearchQuery"
          type="text"
          :placeholder="t('Поиск по сообщениям…', 'Search messages…')"
          @keydown.enter.exact.prevent="stepChatSearch(1)"
          @keydown.shift.enter.exact.prevent="stepChatSearch(-1)"
          class="min-w-0 flex-1 bg-transparent text-[13px] text-white outline-none placeholder:text-white/40"
        />
        <span
          v-if="tg.chatSearchLoading"
          class="h-3.5 w-3.5 shrink-0 animate-spin rounded-full border-2 border-white/20 border-t-[#64d2ff]"
        />
        <span v-else-if="chatSearchQuery.trim()" class="shrink-0 text-[11.5px] tabular-nums text-white/55">
          {{ chatSearchMatches.length ? `${chatSearchIdx + 1} / ${tg.chatSearchTotal || chatSearchMatches.length}` : '0' }}
        </span>
        <button
          v-if="chatSearchMatches.length > 0"
          type="button"
          @click="stepChatSearch(-1)"
          class="flex h-7 w-7 items-center justify-center rounded-full bg-white/[0.06] text-white/65 transition hover:bg-white/[0.12] hover:text-white"
          title="Предыдущее (Shift+Enter)"
        >
          <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4">
            <path d="M18 15l-6-6-6 6" stroke-linecap="round" stroke-linejoin="round" />
          </svg>
        </button>
        <button
          v-if="chatSearchMatches.length > 0"
          type="button"
          @click="stepChatSearch(1)"
          class="flex h-7 w-7 items-center justify-center rounded-full bg-white/[0.06] text-white/65 transition hover:bg-white/[0.12] hover:text-white"
          title="Следующее (Enter)"
        >
          <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4">
            <path d="M6 9l6 6 6-6" stroke-linecap="round" stroke-linejoin="round" />
          </svg>
        </button>
        <button
          type="button"
          @click="closeChatSearch"
          class="flex h-7 w-7 items-center justify-center rounded-full bg-white/[0.06] text-[11px] text-white/55 transition hover:bg-white/[0.12] hover:text-white"
          title="Закрыть (Esc)"
        >
          ✕
        </button>
      </div>

      <!-- In-chat search results: 5 per page, infinite scroll -->
      <div
        v-if="chatSearchOpen && chatSearchQuery.trim()"
        data-glass="panel"
        :class="[
          'glass-island glass-island-thin absolute inset-x-3 z-30 overflow-hidden rounded-[22px] bg-[#1c1c22]/88',
          player.currentTrack ? 'top-[168px]' : 'top-[118px]',
        ]"
      >
        <div class="flex items-center justify-between gap-2 border-b border-white/[0.06] px-3.5 py-2 text-[11px] text-white/55">
          <span>
            {{ t('Найдено', 'Found') }}:
            <span class="font-semibold tabular-nums text-white/85">{{ tg.chatSearchTotal }}</span>
          </span>
          <span v-if="activeMessageCount !== null">
            {{ t('Всего сообщений', 'Total messages') }}:
            <span class="font-semibold tabular-nums text-white/85">{{ activeMessageCount }}</span>
          </span>
        </div>
        <div v-if="tg.chatSearchLoading && chatSearchMatches.length === 0" class="px-3.5 py-5 text-center text-xs text-white/45">
          {{ t('Ищем…', 'Searching…') }}
        </div>
        <div v-else-if="chatSearchMatches.length === 0" class="px-3.5 py-5 text-center text-xs text-white/45">
          {{ t('Ничего не найдено', 'Nothing found') }}
        </div>
        <div v-else ref="searchListRef" @scroll="onSearchResultsScroll" class="max-h-[240px] overflow-y-auto p-1.5">
          <button
            v-for="(m, idx) in visibleSearchResults"
            :key="m.id"
            type="button"
            @click="selectSearchResult(idx)"
            :class="[
              'flex w-full flex-col gap-0.5 rounded-[14px] px-2.5 py-2 text-left transition',
              chatSearchIdx === idx ? 'bg-[#0a84ff]/20' : 'hover:bg-white/[0.06]',
            ]"
          >
            <span class="flex items-center justify-between gap-2 text-[11px] text-white/50">
              <span class="flex min-w-0 items-center gap-1">
                <span
                  v-if="m.senderUserId"
                  class="truncate font-medium text-[#64d2ff] hover:underline"
                  @click.stop="tg.openUserProfile(m.senderUserId!)"
                >{{ m.senderName || 'Пользователь' }}</span>
                <span v-else class="truncate font-medium text-white/70">{{ m.senderName || 'Сообщение' }}</span>
              </span>
              <span class="shrink-0 tabular-nums">{{ formatTime(m.date) }}</span>
            </span>
            <span
              class="line-clamp-2 break-words text-[12.5px] text-white/85"
              v-html="renderEmojiText(m.text || (m.photoUrl ? 'Фото' : m.isVideo ? 'Видео' : 'Сообщение'))"
            />
          </button>
          <button
            v-if="searchVisibleCount < chatSearchMatches.length || tg.chatSearchHasMore"
            type="button"
            @click="loadMoreSearchResults"
            class="mt-1 w-full rounded-xl bg-white/[0.05] py-1.5 text-[11px] font-medium text-white/65 transition hover:bg-white/[0.1] hover:text-white"
          >
            {{ tg.chatSearchLoadingMore ? t('Загружаем…', 'Loading…') : t('Показать ещё', 'Show more') }}
          </button>
        </div>
      </div>

      <!-- Active video note bar (only rendered when playing with sound) -->
      <div
        v-if="tg.activeVideoNote"
        data-glass="panel"
        :class="[
          'glass-island glass-island-thin pointer-events-auto absolute inset-x-3 z-10 overflow-hidden rounded-[22px] border border-white/10 bg-[#1c1c22]/75 shadow-xl',
          player.currentTrack && pinnedBarMessage && !chatSearchOpen
            ? 'top-[174px]'
            : player.currentTrack || (pinnedBarMessage && !chatSearchOpen)
              ? 'top-[124px]'
              : 'top-[74px]',
        ]"
      >
        <div class="flex items-center justify-between px-3.5 py-2 text-xs">
          <div class="flex items-center gap-2">
            <span class="h-2 w-2 animate-pulse rounded-full bg-[#0a84ff]" />
            <span class="font-medium text-white">{{ tg.activeVideoNote.senderName }}</span>
            <span class="text-white/45">{{ Math.floor(tg.activeVideoNote.currentTime) }}с / {{ Math.floor(tg.activeVideoNote.duration) }}с</span>
          </div>
          <button
            type="button"
            @click="tg.activeVideoNote = null"
            class="flex h-5 w-5 items-center justify-center rounded-full text-[11px] text-white/50 transition hover:bg-white/10 hover:text-white"
          >
            ✕
          </button>
        </div>
        <div class="h-[2.5px] w-full bg-white/10">
          <div
            class="h-full bg-[#0a84ff] transition-[width] duration-300 ease-linear"
            :style="{ width: `${Math.round(tg.activeVideoNote.progress * 100)}%` }"
          />
        </div>
      </div>

      <div
        ref="messagesRef"
        @scroll.passive="onMessagesScroll"
        @wheel.passive="cancelBottomScroll"
        @pointerdown.passive="cancelBottomScroll"
        :class="[
          'mx-auto flex w-full max-w-[760px] flex-1 flex-col gap-1.5 overflow-y-auto px-4 pb-20',
          player.currentTrack && pinnedBarMessage && !chatSearchOpen
            ? 'pt-[186px]'
            : pinnedBarMessage && !chatSearchOpen
              ? 'pt-[134px]'
              : player.currentTrack
                ? 'pt-[132px]'
                : 'pt-[88px]',
        ]"
      >
        <div class="mt-auto" />
        <div
          v-if="tg.activeHistoryLoading"
          class="my-2 self-center rounded-full bg-white/[0.05] px-3.5 py-1 text-[11px] text-white/50 backdrop-blur-md"
        >
          {{ tg.activeMessages.length ? 'Загружаем предыдущие сообщения…' : 'Загружаем сообщения…' }}
        </div>
        <div
          v-else-if="tg.activeMessages.length === 0"
          class="my-2 self-center rounded-full bg-white/[0.05] px-3.5 py-1 text-[11px] text-white/45 backdrop-blur-md"
        >
          Сообщений пока нет
        </div>
        <template v-for="(entry, idx) in groupedMessages" :key="entry.lead.id">
          <div
            v-if="shouldShowDate(idx)"
            class="my-2.5 self-center rounded-full border border-white/[0.06] bg-[#1c1c22]/85 px-3 py-1 text-[11px] font-medium text-white/65"
          >
            {{ formatDateLabel(entry.lead.date) }}
          </div>
          <ChannelPost
            v-if="tg.activeChat?.isChannel"
            v-memo="[entry.lead, tg.isMessageRead(entry.lead.id), flashMessageId === entry.lead.id]"
            :msg="entry.lead"
            :data-message-id="entry.lead.id"
            :class="[
              'message-row [content-visibility:auto] [contain-intrinsic-size:auto_72px]',
              flashMessageId === entry.lead.id ? 'ring-2 ring-[#0a84ff]/70 rounded-[22px]' : '',
            ]"
            :is-read="tg.isMessageRead(entry.lead.id)"
            @preview="onPreview"
            @reply="onReply(entry.lead.chatId, entry.lead.id)"
            @remove="tg.deleteMessage(entry.lead.chatId, entry.lead.id)"
            @react="onReact(entry.lead, $event)"
            @edit="onEdit(entry.lead)"
            @forward="onForward(entry.lead)"
            @pin="tg.togglePin(entry.lead.chatId, entry.lead.id, !entry.lead.isPinned)"
            @video-note="tg.openVideoNote"
          />
          <MessageBubble
            v-else
            v-memo="[
              entry.lead,
              entry.album.length,
              tg.isMessageRead(entry.lead.id),
              flashMessageId === entry.lead.id,
            ]"
            :msg="entry.lead"
            :album="entry.album.length > 1 ? entry.album : undefined"
            :data-message-id="entry.lead.id"
            :class="[
              'message-row [content-visibility:auto] [contain-intrinsic-size:auto_56px]',
              flashMessageId === entry.lead.id ? 'ring-2 ring-[#0a84ff]/70 rounded-[22px]' : '',
            ]"
            :show-sender="!entry.lead.isOutgoing && !tg.activeChat?.isPrivate"
            :is-read="tg.isMessageRead(entry.lead.id)"
            @preview="onPreview"
            @reply="onReply(entry.lead.chatId, entry.lead.id)"
            @remove="tg.deleteMessage(entry.lead.chatId, entry.lead.id)"
            @react="onReact(entry.lead, $event)"
            @edit="onEdit(entry.lead)"
            @forward="onForward(entry.lead)"
            @pin="tg.togglePin(entry.lead.chatId, entry.lead.id, !entry.lead.isPinned)"
            @profile="tg.openUserProfile($event)"
            @video-note="tg.openVideoNote"
          />
        </template>
      </div>

      <button
        v-if="showScrollDown"
        data-glass="panel"
        @click="scrollToBottom(true)"
        class="glass-island glass-island-thin absolute bottom-24 right-5 z-10 flex h-10 w-10 items-center justify-center rounded-full bg-[#1c1c22]/70 text-white/85 transition hover:scale-105 active:scale-95"
        title="Вниз"
      >
        <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4">
          <path d="M6 9l6 6 6-6" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
      </button>

      <div
        v-if="tg.activeChat && !tg.activeChat.canSendMessages"
        class="pointer-events-none absolute bottom-0 left-0 right-0 z-10 flex justify-center px-4 pb-3.5 pt-2"
      >
        <button
          data-glass="panel"
          @click="tg.toggleMute(tg.activeChat.id)"
          class="glass-island glass-island-thin pointer-events-auto rounded-full bg-[#1c1c22]/75 px-6 py-2.5 text-[13px] font-medium text-white/90 transition active:scale-95"
        >
          {{ tg.activeChat.isMuted ? 'Включить звук' : 'Выключить звук' }}
        </button>
      </div>

      <form v-else @submit.prevent="handleSend" class="pointer-events-none absolute bottom-0 left-0 right-0 z-10 px-3 pb-3 pt-2">
        <div class="mx-auto w-full max-w-[740px]">
        <div
          v-if="editingMessage"
          data-glass="panel"
          class="glass-island glass-island-thin pointer-events-auto mb-2 flex items-center justify-between rounded-[20px] bg-[#1c1c22]/75 px-4 py-2 text-xs"
        >
          <span class="font-medium text-[#30d158]">Редактирование сообщения</span>
          <button type="button" @click="cancelEdit" class="flex h-6 w-6 items-center justify-center rounded-full bg-white/[0.06] text-white/55 hover:text-white">✕</button>
        </div>
        <div
          v-if="tg.replyingTo"
          data-glass="panel"
          class="glass-island glass-island-thin pointer-events-auto mb-2 flex items-center justify-between rounded-[20px] bg-[#1c1c22]/75 px-4 py-2 text-xs"
        >
          <div class="min-w-0">
            <div class="font-medium text-[#0a84ff]">
              Ответ на
              <span
                v-if="tg.replyingTo.senderUserId"
                class="cursor-pointer hover:underline"
                title="Открыть профиль"
                @click.stop="tg.openUserProfile(tg.replyingTo.senderUserId!)"
              >{{ tg.replyingTo.senderName || 'сообщение' }}</span>
              <template v-else>{{ tg.replyingTo.senderName || 'сообщение' }}</template>
            </div>
            <div class="truncate text-white/55" v-html="renderEmojiText(tg.replyingTo.text || '[Медиа]')" />
          </div>
          <button type="button" @click="tg.replyingTo = null" class="ml-2 flex h-6 w-6 shrink-0 items-center justify-center rounded-full bg-white/[0.06] text-white/55 hover:text-white">✕</button>
        </div>

        <div v-if="pendingAttachments.length" class="pointer-events-auto mb-2 flex flex-wrap gap-2">
          <template v-for="attachment in pendingAttachments" :key="attachment.id">
            <div
              v-if="attachment.previewUrl"
              class="group relative h-16 w-16 shrink-0 overflow-hidden rounded-[18px] border border-white/12 bg-[#1c1c22]/85 shadow-lg"
            >
              <img
                :src="attachment.previewUrl"
                :alt="attachment.name"
                @click="previewImageUrl = attachment.previewUrl; previewMsg = null"
                class="h-full w-full cursor-pointer object-cover transition group-hover:opacity-90"
              />
              <button
                type="button"
                @click.stop="removeAttachment(attachment.id)"
                class="absolute right-1 top-1 flex h-5 w-5 items-center justify-center rounded-full bg-black/80 text-[10px] text-white/85 transition hover:bg-black"
                title="Убрать из черновика"
              >
                ✕
              </button>
            </div>
            <div
              v-else
              class="flex items-center gap-2 rounded-[18px] border border-white/12 bg-[#1c1c22]/85 py-1.5 pl-1.5 pr-2.5 shadow-lg"
            >
              <div
                class="flex h-10 w-10 shrink-0 items-center justify-center rounded-[12px] bg-white/10 text-[9px] uppercase text-white/60"
              >
                файл
              </div>
              <span class="max-w-[110px] truncate text-[11px] text-white/70">{{ attachment.name }}</span>
              <button
                type="button"
                @click="removeAttachment(attachment.id)"
                class="text-white/50 transition hover:text-white"
                title="Убрать из черновика"
              >
                ✕
              </button>
            </div>
          </template>
        </div>

        <div
          data-glass="panel"
          class="glass-island pointer-events-auto relative flex items-end gap-1.5 rounded-[26px] bg-transparent px-2.5 py-2"
        >
          <EmojiStickerPicker
            :open="emojiPickerOpen"
            @emoji="onPickEmoji"
            @sticker="onPickSticker"
            @animation="onPickAnimation"
            @close="emojiPickerOpen = false"
          />
          <input ref="fileInputRef" type="file" multiple class="hidden" @change="handleFileSelect" />
          <template v-if="isRecordingVoice">
            <button
              type="button"
              @click="cancelVoiceRecording"
              class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-[#ff453a]/15 text-[#ff5b52] transition hover:bg-[#ff453a]/25 active:scale-95"
              title="Отменить запись"
            >
              <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <path d="M3 6h18" />
                <path d="M8 6V4h8v2" />
                <path d="M19 6l-1 14H6L5 6" />
              </svg>
            </button>
            <div class="flex h-9 flex-1 items-center gap-2.5 overflow-hidden px-1">
              <span class="flex shrink-0 items-center gap-1.5 text-[13px] font-semibold tabular-nums text-white">
                <span class="h-2.5 w-2.5 animate-pulse rounded-full bg-[#ff453a]" />
                {{ formatRecTime(recordingSeconds) }}
              </span>
              <div class="flex h-7 flex-1 items-center justify-end gap-[2.5px] overflow-hidden">
                <span
                  v-for="(bar, i) in recordingWave"
                  :key="i"
                  class="w-[3px] shrink-0 rounded-full bg-gradient-to-t from-[#0a84ff] to-[#64d2ff] transition-[height] duration-75"
                  :style="{ height: `${Math.max(4, Math.round((bar / 100) * 24))}px` }"
                />
              </div>
            </div>
            <button
              type="button"
              @click="toggleVoiceRecording"
              class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-[#0a84ff] text-white transition hover:bg-[#0a84ff]/90 active:scale-90"
              title="Остановить и отправить"
            >
              <svg class="h-4 w-4 translate-x-[0.5px]" viewBox="0 0 24 24" fill="currentColor">
                <path d="M2.01 21L23 12 2.01 3 2 10l15 2-15 2z" />
              </svg>
            </button>
          </template>
          <template v-else>
            <button
              type="button"
              @click="fileInputRef?.click()"
              class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-white/[0.06] text-white/60 transition hover:bg-white/[0.12] hover:text-white active:scale-95"
              title="Прикрепить файл"
            >
              <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M21.44 11.05l-9.19 9.19a6 6 0 01-8.49-8.49l9.19-9.19a4 4 0 015.66 5.66l-9.2 9.19a2 2 0 01-2.83-2.83l8.49-8.48" stroke-linecap="round" stroke-linejoin="round" />
              </svg>
            </button>
            <button
              type="button"
              data-emoji-trigger
              @click="emojiPickerOpen = !emojiPickerOpen"
              :class="[
                'flex h-9 w-9 shrink-0 items-center justify-center rounded-full transition active:scale-95',
                emojiPickerOpen
                  ? 'bg-[#0a84ff]/25 text-[#64d2ff]'
                  : 'bg-white/[0.06] text-white/60 hover:bg-white/[0.12] hover:text-white',
              ]"
              title="Эмодзи и стикеры"
            >
              <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <circle cx="12" cy="12" r="9" />
                <path d="M8 14s1.5 2 4 2 4-2 4-2" />
                <line x1="9" y1="9" x2="9.01" y2="9" />
                <line x1="15" y1="9" x2="15.01" y2="9" />
              </svg>
            </button>
            <textarea
              ref="messageInputRef"
              v-model="messageInput"
              rows="1"
              :placeholder="tg.activeChat?.isChannel ? t('Публикация...', 'Broadcast...') : t('Сообщение...', 'Message...')"
              @keydown.enter.exact.prevent="handleSend"
              class="max-h-32 flex-1 resize-none bg-transparent px-1 py-2 text-[14.5px] leading-5 text-white outline-none placeholder:text-white/35"
            />
            <button
              type="button"
              @click="toggleVoiceRecording"
              class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-white/[0.06] text-white/60 transition hover:bg-white/[0.12] hover:text-white active:scale-90"
              title="Записать голосовое"
            >
              <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <rect x="9" y="2" width="6" height="12" rx="3" />
                <path d="M5 10v2a7 7 0 0 0 14 0v-2" />
                <path d="M12 19v3" />
              </svg>
            </button>
            <button
              type="submit"
              class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-[#0a84ff] text-white transition hover:bg-[#0a84ff]/90 active:scale-90"
              title="Отправить"
            >
              <svg class="h-4 w-4 translate-x-[0.5px]" viewBox="0 0 24 24" fill="currentColor">
                <path d="M2.01 21L23 12 2.01 3 2 10l15 2-15 2z" />
              </svg>
            </button>
          </template>
        </div>
        </div>
      </form>
    </template>

    <div
      v-if="pinnedArchiveOpen"
      data-ui-modal
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-xl"
      @click.self="closePinnedArchive"
    >
      <div
        data-glass="panel"
        class="glass-island flex max-h-[68vh] w-full max-w-md flex-col overflow-hidden rounded-[28px] border border-white/10 bg-[#1c1c22]/80 shadow-2xl"
      >
        <div class="flex items-center gap-2 border-b border-white/[0.08] px-4 py-3">
          <div class="min-w-0 flex-1">
            <div class="text-[13px] font-semibold text-white">Закреплённые сообщения</div>
            <div class="text-[10.5px] text-white/45">
              {{ pinnedArchiveItems.length ? `Закреплено: ${pinnedArchiveItems.length}` : (tg.activeChat?.title || '') }}
            </div>
          </div>
          <button
            type="button"
            class="flex h-7 w-7 shrink-0 items-center justify-center rounded-full text-[12px] text-white/50 transition hover:bg-white/10 hover:text-white"
            title="Обновить"
            @click="tg.loadPinnedMessages(tg.activeChatId || 0)"
          >
            ↻
          </button>
          <button
            type="button"
            class="flex h-7 w-7 shrink-0 items-center justify-center rounded-full text-[12px] text-white/50 transition hover:bg-white/10 hover:text-white"
            title="Закрыть"
            @click="closePinnedArchive"
          >
            ✕
          </button>
        </div>

        <div class="min-h-0 flex-1 overflow-y-auto p-2">
          <div
            v-if="pinnedArchiveLoading"
            class="flex items-center justify-center gap-2 px-3 py-6 text-[12px] text-white/55"
          >
            <span class="h-4 w-4 animate-spin rounded-full border-2 border-white/20 border-t-[#64d2ff]" />
            Загружаем закреплённые…
          </div>
          <div
            v-else-if="pinnedArchiveError"
            class="flex flex-col items-center gap-2 px-3 py-5 text-center text-[12px] text-white/55"
          >
            <span>{{ pinnedArchiveError }}</span>
            <button
              type="button"
              class="rounded-full border border-white/15 bg-white/10 px-3 py-1 text-[11px] text-white transition hover:bg-white/20"
              @click="tg.loadPinnedMessages(tg.activeChatId || 0)"
            >
              Повторить
            </button>
          </div>
          <div
            v-else-if="pinnedArchiveItems.length === 0"
            class="px-3 py-6 text-center text-[12px] text-white/45"
          >
            Закреплённых сообщений нет
          </div>
          <div v-else class="space-y-0.5">
            <div
              v-for="item in pinnedArchiveItems"
              :key="item.id"
              class="group flex items-start gap-2 rounded-2xl px-2 py-1.5 transition hover:bg-white/[0.06]"
            >
              <button
                type="button"
                class="flex min-w-0 flex-1 items-start gap-2.5 text-left"
                @click="openPinnedItem(item)"
              >
                <img
                  v-if="item.photoUrl"
                  :src="item.photoUrl"
                  alt=""
                  class="h-10 w-10 shrink-0 rounded-xl object-cover"
                />
                <span
                  v-else
                  class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-white/[0.06] text-[15px] text-white/70"
                >
                  {{ item.isSticker ? (item.text.slice(0, 2) || '🌟') : (item.isVoiceNote ? '◉' : item.isVideo || item.isAnimation ? '▶' : item.documentName ? '📄' : '💬') }}
                </span>
                <span class="min-w-0 flex-1">
                  <span class="flex items-center gap-2">
                    <span class="truncate text-[11.5px] font-semibold text-[#64d2ff]">
                      {{ item.senderName || 'Сообщение' }}
                    </span>
                    <span class="ml-auto shrink-0 text-[10px] tabular-nums text-white/35">{{ formatTime(item.date) }}</span>
                  </span>
                  <span class="mt-0.5 line-clamp-2 break-words text-[12px] leading-snug text-white/80">
                    {{ messagePreviewText(item) }}
                  </span>
                </span>
              </button>
              <button
                type="button"
                class="mt-0.5 flex h-6 w-6 shrink-0 items-center justify-center rounded-full text-[10px] text-white/30 opacity-100 transition hover:bg-white/10 hover:text-white sm:opacity-0 sm:group-hover:opacity-100"
                title="Открепить"
                @click.stop="tg.togglePin(item.chatId, item.id, false)"
              >
                ✕
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>

    <div
      v-if="forwardingMessage"
      data-ui-modal
      class="fixed inset-0 z-40 flex items-center justify-center bg-black/60 p-6 backdrop-blur-xl"
      @click.self="forwardingMessage = null"
    >
      <div
        data-glass="panel"
        class="glass-island w-full max-w-sm rounded-[28px] border border-white/10 bg-[#1c1c22]/80 p-4 shadow-2xl"
      >
        <div class="mb-3 flex items-center justify-between">
          <h3 class="text-sm font-semibold text-white">Переслать сообщение</h3>
          <button type="button" @click="forwardingMessage = null" class="text-white/50 hover:text-white">✕</button>
        </div>
        <div class="max-h-72 space-y-1 overflow-y-auto pr-1">
          <button
            v-for="chat in tg.allChats"
            :key="chat.id"
            type="button"
            @click="forwardTarget = chat.id"
            :class="[
              'flex w-full items-center gap-2.5 rounded-xl px-3 py-2 text-left text-[13px] transition',
              forwardTarget === chat.id ? 'bg-[#0a84ff]/25 text-white' : 'text-white/80 hover:bg-white/[0.06]',
            ]"
          >
            <img
              v-if="chat.avatarUrl"
              :src="chat.avatarUrl"
              :alt="chat.title"
              class="h-7 w-7 shrink-0 rounded-full object-cover"
            />
            <span
              v-else
              class="flex h-7 w-7 shrink-0 items-center justify-center rounded-full bg-white/10 text-[9px] font-semibold text-white/80"
            >
              {{ getInitials(chat.title) }}
            </span>
            <span class="min-w-0 flex-1 truncate">{{ chat.title }}</span>
            <span v-if="forwardTarget === chat.id" class="text-[11px] text-[#64d2ff]">выбрано</span>
          </button>
        </div>
        <button
          type="button"
          :disabled="!forwardTarget"
          @click="confirmForward"
          class="mt-3 w-full rounded-xl bg-[#0a84ff] py-2 text-xs font-medium text-white transition hover:bg-[#0a84ff]/90 disabled:opacity-40"
        >
          Переслать
        </button>
      </div>
    </div>

    <div
      v-if="isDragging"
      class="pointer-events-none absolute inset-4 z-30 flex items-center justify-center rounded-[32px] border-2 border-dashed border-[#0a84ff]/70 bg-[#0a84ff]/12 text-sm font-medium text-white backdrop-blur-md"
    >
      Отпусти файлы — добавлю в черновик
    </div>

    <ImagePreview
      :url="previewImageUrl"
      :video-url="previewMsg?.videoUrl"
      :is-video="!!previewMsg?.isVideo"
      :loading="previewLoading"
      :error="previewError"
      :has-prev="hasPrevPreview"
      :has-next="hasNextPreview"
      :counter="previewCounter"
      @prev="stepPreview(-1)"
      @next="stepPreview(1)"
      @retry="retryPreview"
      @close="closePreview"
    />
    <UserProfile />
  </section>
</template>
