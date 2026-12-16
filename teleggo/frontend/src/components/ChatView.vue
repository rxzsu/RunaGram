<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { useTelegramStore, type MessageItem } from '../stores/telegram'
import { TeleggoService } from '../../bindings/teleggo'
import { formatDateLabel, formatTime, getInitials } from '../utils/format'
import MessageBubble from './MessageBubble.vue'
import ChannelPost from './ChannelPost.vue'
import ImagePreview from './ImagePreview.vue'
import UserProfile from './UserProfile.vue'
import ChatActionLabel from './ChatActionLabel.vue'

const tg = useTelegramStore()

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

const scrollToBottom = (smooth = true) => {
  nextTick(() => {
    const el = messagesRef.value
    if (!el) return
    el.scrollTo({ top: el.scrollHeight, behavior: smooth ? 'smooth' : 'auto' })
    showScrollDown.value = false
    stickToBottom.value = true
  })
}

const onMessagesScroll = () => {
  const el = messagesRef.value
  if (!el) return
  const distFromBottom = el.scrollHeight - el.scrollTop - el.clientHeight
  showScrollDown.value = distFromBottom > 180
  stickToBottom.value = distFromBottom < 80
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
  flashMessageId.value = target.id
  if (flashTimer) clearTimeout(flashTimer)
  flashTimer = setTimeout(() => {
    flashMessageId.value = null
    flashTimer = undefined
  }, 1400)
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

const handleKeydown = (e: KeyboardEvent) => {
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
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') {
    e.preventDefault()
    const search = document.querySelector<HTMLInputElement>('[data-search-input]')
    search?.focus()
    search?.select()
  }
}

onMounted(() => {
  window.addEventListener('paste', handlePaste)
  window.addEventListener('keydown', handleKeydown)
})
onUnmounted(() => {
  window.removeEventListener('paste', handlePaste)
  window.removeEventListener('keydown', handleKeydown)
  if (flashTimer) clearTimeout(flashTimer)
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
  const list = tg.activeMessages
  if (idx === 0) return true
  const prev = new Date(list[idx - 1].date * 1000).toDateString()
  const curr = new Date(list[idx].date * 1000).toDateString()
  return prev !== curr
}

const activeOnline = computed(() => {
  const id = tg.activeChat?.privateUserId
  return !!id && tg.userStatuses[id] === 'в сети'
})

const activeTypingText = computed(
  () => (tg.activeChatId ? tg.typingChats[tg.activeChatId] : '') || ''
)

const activeStatusText = computed(() => {
  const chat = tg.activeChat
  if (!chat) return ''
  if (tg.activeChatId && tg.typingChats[tg.activeChatId]) return tg.typingChats[tg.activeChatId]
  if (chat.isForum) return 'Форум'
  if (chat.isPrivate) {
    if (chat.isBot) return 'бот'
    return (chat.privateUserId && tg.userStatuses[chat.privateUserId]) || ''
  }
  return 'Группа / Канал'
})
</script>

<template>
  <section
    class="relative flex flex-1 flex-col bg-[#09090b]"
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

    <div v-if="!tg.activeChatId" class="flex flex-1 flex-col items-center justify-center gap-3 text-white/35">
      <div class="flex h-14 w-14 items-center justify-center rounded-3xl bg-white/[0.04] text-white/25">
        <svg class="h-7 w-7" viewBox="0 0 24 24" fill="currentColor">
          <path d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm4.64 6.8c-.15 1.58-.8 5.42-1.13 7.19-.14.75-.42 1-.68 1.03-.58.05-1.02-.38-1.58-.75-.88-.58-1.38-.94-2.23-1.5-.99-.65-.35-1.01.22-1.59.15-.15 2.71-2.48 2.76-2.69a.2.2 0 00-.05-.18c-.06-.05-.14-.03-.21-.02-.09.02-1.49.95-4.22 2.79-.4.27-.76.41-1.08.4-.36-.01-1.04-.2-1.55-.37-.63-.2-1.12-.31-1.08-.66.02-.18.27-.36.74-.55 2.92-1.27 4.86-2.11 5.83-2.51 2.78-1.16 3.35-1.36 3.73-1.36.08 0 .27.02.39.12.1.08.13.19.14.27-.01.06.01.24 0 .38z"/>
        </svg>
      </div>
      <div class="rounded-full bg-white/[0.04] px-4 py-1.5 text-xs">Выбери чат, чтобы начать общение</div>
    </div>

    <template v-else>
      <!-- Header row: the profile pill stays centered while the pinned bar owns
           its own grid column, so long pinned texts can never overlap it. -->
      <div class="pointer-events-none absolute inset-x-0 top-0 z-20 grid grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-start gap-2 px-4 pt-3">
        <div aria-hidden="true" />
        <div
          :class="[
            'pointer-events-auto inline-flex min-w-0 items-center gap-2.5 rounded-full border border-white/12 bg-[#141418]/95 py-1.5 pl-2 pr-4 shadow-xl',
            tg.activeChat?.isPrivate ? 'cursor-pointer transition hover:border-white/25 hover:bg-[#1c1c22]/85' : '',
          ]"
          :title="tg.activeChat?.isPrivate ? 'Открыть профиль' : undefined"
          @click="tg.activeChat?.privateUserId && tg.openUserProfile(tg.activeChat.privateUserId)"
        >
          <div class="relative shrink-0">
            <img
              v-if="tg.activeChat?.avatarUrl"
              :src="tg.activeChat.avatarUrl"
              :alt="tg.activeChat.title"
              class="h-8 w-8 rounded-full object-cover ring-1 ring-white/10"
            />
            <div v-else class="flex h-8 w-8 items-center justify-center rounded-full bg-white/10 text-xs font-semibold">
              {{ getInitials(tg.activeChat?.title || '') }}
            </div>
            <Transition name="status-dot">
              <span
                v-if="activeOnline"
                class="absolute -bottom-0.5 -right-0.5 h-2.5 w-2.5 rounded-full border-2 border-[#141418] bg-[#30d158]"
                title="В сети"
              />
            </Transition>
          </div>
          <div class="min-w-0 text-left">
            <div class="max-w-[200px] truncate text-[13px] font-semibold leading-tight text-white">{{ tg.activeChat?.title }}</div>
            <Transition name="status-fade" mode="out-in">
              <div
                :key="activeTypingText || activeStatusText"
                :class="[
                  'flex min-h-[13px] items-center text-[10.5px] leading-tight transition-colors duration-300',
                  activeOnline || activeTypingText ? 'text-[#0a84ff]' : 'text-white/50',
                ]"
              >
                <ChatActionLabel v-if="activeTypingText" :text="activeTypingText" />
                <template v-else>{{ activeStatusText }}</template>
              </div>
            </Transition>
          </div>
        </div>

        <div class="flex min-w-0 justify-end">
          <div
            v-if="pinnedBarMessage"
            class="pointer-events-auto flex min-w-0 max-w-full items-center gap-2 rounded-full border border-white/12 bg-[#141418]/95 py-1.5 pl-2.5 pr-2 shadow-xl"
          >
            <img
              v-if="pinnedBarMessage.photoUrl"
              :src="pinnedBarMessage.photoUrl"
              alt=""
              class="h-6 w-6 shrink-0 rounded-full object-cover"
            />
            <button
              type="button"
              class="min-w-0 flex-1 overflow-hidden text-left"
              title="Перейти к закреплённому · Shift+ЛКМ — все закреплённые"
              @click="onPinnedBarClick"
            >
              <div class="truncate text-[11.5px] font-medium text-white/90">{{ pinnedBarText }}</div>
            </button>
            <button
              type="button"
              class="flex h-5 w-5 shrink-0 items-center justify-center rounded-full text-[10px] text-white/45 transition hover:bg-white/10 hover:text-white"
              title="Открепить"
              @click="tg.togglePin(pinnedBarMessage.chatId, pinnedBarMessage.id, false)"
            >
              ✕
            </button>
          </div>
        </div>
      </div>

      <!-- Active video note bar (only rendered when playing with sound) -->
      <div
        v-if="tg.activeVideoNote"
        class="pointer-events-auto absolute inset-x-3 top-[66px] z-10 overflow-hidden rounded-2xl border border-white/10 bg-[#141418]/95 shadow-xl"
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
        @scroll="onMessagesScroll"
        class="flex flex-1 flex-col gap-1.5 overflow-y-auto px-5 pb-20 pt-20"
      >
        <div class="mt-auto" />
        <div
          v-if="tg.activeHistoryLoading"
          class="my-2 self-center rounded-full bg-white/[0.05] px-3 py-1 text-[11px] text-white/50"
        >
          {{ tg.activeMessages.length ? 'Загружаем предыдущие сообщения…' : 'Загружаем сообщения…' }}
        </div>
        <div
          v-else-if="tg.activeMessages.length === 0"
          class="my-2 self-center rounded-full bg-white/[0.05] px-3 py-1 text-[11px] text-white/45"
        >
          Сообщений пока нет
        </div>
        <template v-for="(entry, idx) in groupedMessages" :key="entry.lead.id">
          <div v-if="shouldShowDate(idx)" class="my-2 self-center rounded-full bg-white/[0.06] px-3 py-1 text-[11px] text-white/60">
            {{ formatDateLabel(entry.lead.date) }}
          </div>
          <ChannelPost
            v-if="tg.activeChat?.isChannel"
            :msg="entry.lead"
            :data-message-id="entry.lead.id"
            :class="[
              'message-row',
              flashMessageId === entry.lead.id ? 'ring-2 ring-[#0a84ff]/60 rounded-2xl' : '',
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
            :msg="entry.lead"
            :album="entry.album.length > 1 ? entry.album : undefined"
            :data-message-id="entry.lead.id"
            :class="[
              'message-row',
              flashMessageId === entry.lead.id ? 'ring-2 ring-[#0a84ff]/60 rounded-2xl' : '',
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
        @click="scrollToBottom(true)"
        class="absolute bottom-20 right-5 z-10 flex h-9 w-9 items-center justify-center rounded-full border border-white/15 bg-[#1c1c20]/95 text-sm text-white/85 shadow-xl transition hover:bg-[#1c1c20]"
        title="Вниз"
      >
        ↓
      </button>

      <div
        v-if="tg.activeChat && !tg.activeChat.canSendMessages"
        class="pointer-events-none absolute bottom-0 left-0 right-0 z-10 flex justify-center px-4 pb-3.5 pt-2"
      >
        <button
          @click="tg.toggleMute(tg.activeChat.id)"
          class="pointer-events-auto rounded-full border border-white/15 bg-[#1c1c20]/90 px-6 py-2.5 text-[13px] font-medium text-white/90 shadow-xl transition hover:bg-[#1c1c20] active:scale-95"
        >
          {{ tg.activeChat.isMuted ? 'Включить звук' : 'Выключить звук' }}
        </button>
      </div>

      <form v-else @submit.prevent="handleSend" class="pointer-events-none absolute bottom-0 left-0 right-0 z-10 px-4 pb-3.5 pt-2">
        <div
          v-if="editingMessage"
          class="pointer-events-auto mb-2 flex items-center justify-between rounded-2xl border-l-2 border-[#30d158] bg-[#1c1c20]/90 px-3.5 py-2 text-xs"
        >
          <span class="font-medium text-[#30d158]">Редактирование сообщения</span>
          <button type="button" @click="cancelEdit" class="text-white/50 hover:text-white">✕</button>
        </div>
        <div
          v-if="tg.replyingTo"
          class="pointer-events-auto mb-2 flex items-center justify-between rounded-2xl border-l-2 border-[#0a84ff] bg-[#1c1c20]/90 px-3.5 py-2 text-xs"
        >
          <div class="min-w-0">
            <div class="font-medium text-[#0a84ff]">Ответ на {{ tg.replyingTo.senderName || 'сообщение' }}</div>
            <div class="truncate text-white/55">{{ tg.replyingTo.text || '[Медиа]' }}</div>
          </div>
          <button type="button" @click="tg.replyingTo = null" class="ml-2 text-white/50 hover:text-white">✕</button>
        </div>

        <div v-if="pendingAttachments.length" class="pointer-events-auto mb-2 flex flex-wrap gap-2">
          <template v-for="attachment in pendingAttachments" :key="attachment.id">
            <div
              v-if="attachment.previewUrl"
              class="group relative h-16 w-16 shrink-0 overflow-hidden rounded-xl border border-white/15 bg-[#1c1c20]/95 shadow-lg"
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
              class="flex items-center gap-2 rounded-xl border border-white/15 bg-[#1c1c20]/95 py-1.5 pl-1.5 pr-2 shadow-lg"
            >
              <div
                class="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg bg-white/10 text-[9px] uppercase text-white/60"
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

        <div class="pointer-events-auto flex items-end gap-2 rounded-3xl border border-white/15 bg-[#1c1c20]/90 px-3 py-1.5 shadow-xl focus-within:border-[#0a84ff]/60">
          <input ref="fileInputRef" type="file" multiple class="hidden" @change="handleFileSelect" />
          <button
            type="button"
            @click="fileInputRef?.click()"
            class="flex h-8 w-8 shrink-0 items-center justify-center rounded-full text-white/60 transition hover:bg-white/10 hover:text-white"
            title="Прикрепить файл"
          >
            <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M21.44 11.05l-9.19 9.19a6 6 0 01-8.49-8.49l9.19-9.19a4 4 0 015.66 5.66l-9.2 9.19a2 2 0 01-2.83-2.83l8.49-8.48" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
          </button>
          <textarea
            ref="messageInputRef"
            v-model="messageInput"
            rows="1"
            placeholder="Сообщение..."
            @keydown.enter.exact.prevent="handleSend"
            class="max-h-32 flex-1 resize-none bg-transparent py-1.5 text-[14px] leading-5 text-white outline-none placeholder:text-white/35"
          />
          <button
            type="submit"
            class="flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-[#0a84ff] text-white transition hover:bg-[#0a84ff]/90 active:scale-90"
            title="Отправить"
          >
            <svg class="h-4 w-4 translate-x-[0.5px]" viewBox="0 0 24 24" fill="currentColor">
              <path d="M2.01 21L23 12 2.01 3 2 10l15 2-15 2z" />
            </svg>
          </button>
        </div>
      </form>
    </template>

    <div
      v-if="pinnedArchiveOpen"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/65 p-4 backdrop-blur-md"
      @click.self="closePinnedArchive"
    >
      <div class="ios-glass flex max-h-[68vh] w-full max-w-md flex-col overflow-hidden rounded-3xl border border-white/12 bg-[#141418]/95 shadow-2xl">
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
      class="fixed inset-0 z-40 flex items-center justify-center bg-black/70 p-6 backdrop-blur-sm"
      @click.self="forwardingMessage = null"
    >
      <div class="ios-glass w-full max-w-sm rounded-2xl border border-white/10 bg-[#141417]/95 p-4 shadow-2xl">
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
      class="pointer-events-none absolute inset-3 z-30 flex items-center justify-center rounded-3xl border-2 border-dashed border-[#0a84ff]/70 bg-[#0a84ff]/15 text-sm font-medium text-white"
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
