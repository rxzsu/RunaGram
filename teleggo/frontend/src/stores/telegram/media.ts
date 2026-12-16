import type { Ref } from 'vue'
import { tdlib } from '../../tdlib/api'
import { TeleggoService } from '../../../bindings/teleggo'

// Local files downloaded by TDLib are served straight from disk by the Go
// asset handler (/tdmedia/?path=...). Handing the webview a URL is instant and
// costs nothing, whereas base64 data URLs required a Wails IPC round-trip plus
// a full image decode + encode in Go for every single avatar.
const MEDIA_CACHE_LIMIT = 600

// Owns the LRU cache of media URLs and the file -> message/chat refs.
// Keeping it out of the main store cuts down the update-handler noise.
export function createMediaController(
  chats: Ref<Record<number, any>>,
  messages: Ref<Record<number, any[]>>,
  profiles: Ref<Record<number, any>>,
  giftImages: Ref<Record<number, string>>,
  userAvatars: Ref<Record<number, string>>
) {
  const fileToChatIds = new Map<number, Set<number>>()
  const fileToUserIds = new Map<number, Set<number>>()
  const fileToMessages = new Map<number, Map<string, { chatId: number; msgId: number }>>()
  const fileToVideoMessages = new Map<number, Map<string, { chatId: number; msgId: number }>>()
  const fileToFullPhotos = new Map<number, Map<string, { chatId: number; msgId: number }>>()
  const fileToField = new Map<number, Map<string, { chatId: number; msgId: number; field: 'voiceUrl' | 'stickerUrl' | 'documentUrl' }>>()
  const videoPollTimers = new Map<string, ReturnType<typeof setTimeout>>()
  const pendingGiftFiles = new Set<number>()
  const pendingFullPhotos = new Set<number>()
  const mediaCache = new Map<number, string>()

  function cacheMedia(fileId: number, url: string) {
    if (mediaCache.has(fileId)) mediaCache.delete(fileId)
    mediaCache.set(fileId, url)
    while (mediaCache.size > MEDIA_CACHE_LIMIT) {
      const oldest = mediaCache.keys().next().value
      if (oldest === undefined) break
      mediaCache.delete(oldest)
    }
  }

  function getCachedMedia(fileId: number): string | undefined {
    const url = mediaCache.get(fileId)
    if (url) {
      mediaCache.delete(fileId)
      mediaCache.set(fileId, url)
    }
    return url
  }

  let mediaBaseUrl = ''
  if (typeof (TeleggoService as any)?.MediaBaseURL === 'function') {
    void (TeleggoService as any)
      .MediaBaseURL()
      .then((url: string) => {
        if (url) mediaBaseUrl = url
      })
      .catch(() => {})
  }

  function localMediaUrl(path: string): string {
    return `${mediaBaseUrl}/tdmedia/?path=${encodeURIComponent(path)}`
  }

  function isCompleted(file: any): boolean {
    return !!file?.local?.is_downloading_completed && !!file.local.path
  }

  function setUserAvatar(userId: number, url: string) {
    if (userAvatars.value[userId] !== url) userAvatars.value[userId] = url
    const profile = profiles.value[userId]
    if (profile && profile.avatarUrl !== url) profile.avatarUrl = url
  }

  function setChatAvatar(chatId: number, url: string) {
    const chat = chats.value[chatId]
    if (!chat) return
    if (chat.avatarUrl !== url) chat.avatarUrl = url
    // Private chats use the same picture as the user's profile.
    const userId = chat.privateUserId
    if (userId) {
      const profile = profiles.value[userId]
      if (profile && !profile.avatarUrl) profile.avatarUrl = url
    }
  }

  function ensureMessagePhoto(chatId: number, msgId: number, file: any) {
    if (!file?.id) return
    const cached = getCachedMedia(file.id)
    if (cached) {
      const msg = messages.value[chatId]?.find((m) => m.id === msgId)
      if (msg) msg.photoUrl = cached
      return
    }
    let refs = fileToMessages.get(file.id)
    if (!refs) {
      refs = new Map()
      fileToMessages.set(file.id, refs)
    }
    const refKey = `${chatId}:${msgId}`
    const alreadyTracked = refs.has(refKey)
    refs.set(refKey, { chatId, msgId })
    if (isCompleted(file)) {
      const url = localMediaUrl(file.local.path)
      cacheMedia(file.id, url)
      const msg = messages.value[chatId]?.find((m) => m.id === msgId)
      if (msg) msg.photoUrl = url
    } else if (!alreadyTracked) {
      tdlib.downloadFile({ file_id: file.id, priority: 32, offset: 0, limit: 0, synchronous: false })
    }
  }

  // The full-size file is only requested when the user opens the preview.
  // Normal messages keep using the smaller TDLib thumbnail size.
  function ensureFullPhoto(chatId: number, msgId: number, file: any) {
    if (!file?.id) return
    const setUrl = (url: string) => {
      const msg = messages.value[chatId]?.find((m) => m.id === msgId)
      if (msg) msg.photoFullUrl = url
    }
    const cached = getCachedMedia(file.id)
    if (cached) {
      setUrl(cached)
      return
    }
    if (isCompleted(file)) {
      const url = localMediaUrl(file.local.path)
      cacheMedia(file.id, url)
      setUrl(url)
      return
    }
    if (pendingFullPhotos.has(file.id)) {
      let refs = fileToFullPhotos.get(file.id)
      if (!refs) {
        refs = new Map()
        fileToFullPhotos.set(file.id, refs)
      }
      refs.set(`${chatId}:${msgId}`, { chatId, msgId })
      return
    }
    pendingFullPhotos.add(file.id)
    const refs = new Map<string, { chatId: number; msgId: number }>()
    refs.set(`${chatId}:${msgId}`, { chatId, msgId })
    fileToFullPhotos.set(file.id, refs)
    tdlib.downloadFile({ file_id: file.id, priority: 24, offset: 0, limit: 0, synchronous: false })
  }

  function ensureAvatar(chatId: number, file: any) {
    if (!file?.id) return
    const cached = getCachedMedia(file.id)
    if (cached) {
      setChatAvatar(chatId, cached)
      return
    }
    let ids = fileToChatIds.get(file.id)
    if (!ids) {
      ids = new Set()
      fileToChatIds.set(file.id, ids)
    }
    const alreadyTracked = ids.size > 0
    ids.add(chatId)
    if (isCompleted(file)) {
      const url = localMediaUrl(file.local.path)
      cacheMedia(file.id, url)
      setChatAvatar(chatId, url)
    } else if (!alreadyTracked) {
      tdlib.downloadFile({ file_id: file.id, priority: 32, offset: 0, limit: 0, synchronous: false })
    }
  }

  function loadVideoNote(chatId: number, msgId: number, file: any) {
    if (!file?.id) return
    const key = `${chatId}:${msgId}`
    const current = messages.value[chatId]?.find((m) => m.id === msgId)
    if (current?.videoUrl) return

    const setState = (patch: Record<string, any>) => {
      const msg = messages.value[chatId]?.find((m) => m.id === msgId)
      if (msg) Object.assign(msg, patch)
    }

    const readCompleted = (path: string) => {
      const url = localMediaUrl(path)
      cacheMedia(file.id, url)
      setState({
        videoUrl: url,
        videoLoading: false,
        videoError: false,
        videoProgress: 100,
      })
      const timer = videoPollTimers.get(key)
      if (timer) {
        clearTimeout(timer)
        videoPollTimers.delete(key)
      }
    }

    const cached = getCachedMedia(file.id)
    if (cached) {
      setState({ videoUrl: cached, videoLoading: false, videoError: false, videoProgress: 100 })
      return
    }

    let refs = fileToVideoMessages.get(file.id)
    if (!refs) {
      refs = new Map()
      fileToVideoMessages.set(file.id, refs)
    }
    refs.set(key, { chatId, msgId })

    if (isCompleted(file)) {
      readCompleted(file.local.path)
      return
    }

    setState({ videoLoading: true, videoError: false, videoProgress: 0 })
    // Round videos are what the user is actively waiting for, so download
    // them with the highest priority instead of queueing behind thumbnails.
    tdlib.downloadFile({ file_id: file.id, priority: 32, offset: 0, limit: 0, synchronous: false })

    // updateFile events are the primary path, but a file that was already
    // downloaded before this message was mapped may not produce one. Poll the
    // file state as a fallback so the circle never gets stuck on "loading".
    let attempts = 0
    const poll = () => {
      videoPollTimers.delete(key)
      const msg = messages.value[chatId]?.find((m) => m.id === msgId)
      if (!msg || msg.videoUrl) return
      attempts += 1
      if (attempts > 100) {
        setState({ videoLoading: false, videoError: true })
        return
      }
      void tdlib.getFile({ file_id: file.id })
      videoPollTimers.set(key, setTimeout(poll, 400))
    }
    if (!videoPollTimers.has(key)) {
      videoPollTimers.set(key, setTimeout(poll, 400))
    }
  }

  function ensureUserAvatar(userId: number, file: any) {
    if (!file?.id) return
    const cached = getCachedMedia(file.id)
    if (cached) {
      setUserAvatar(userId, cached)
      return
    }
    let ids = fileToUserIds.get(file.id)
    if (!ids) {
      ids = new Set()
      fileToUserIds.set(file.id, ids)
    }
    const alreadyTracked = ids.size > 0
    ids.add(userId)
    if (isCompleted(file)) {
      const url = localMediaUrl(file.local.path)
      cacheMedia(file.id, url)
      setUserAvatar(userId, url)
    } else if (!alreadyTracked) {
      tdlib.downloadFile({ file_id: file.id, priority: 32, offset: 0, limit: 0, synchronous: false })
    }
  }

  function ensureGiftImage(file: any) {
    if (!file?.id) return
    const cached = getCachedMedia(file.id)
    if (cached) {
      giftImages.value[file.id] = cached
      return
    }
    if (pendingGiftFiles.has(file.id)) return
    if (isCompleted(file)) {
      const url = localMediaUrl(file.local.path)
      cacheMedia(file.id, url)
      giftImages.value[file.id] = url
      return
    }
    pendingGiftFiles.add(file.id)
    tdlib.downloadFile({ file_id: file.id, priority: 8, offset: 0, limit: 0, synchronous: false })
  }

  function handleFileUpdate(file: any) {
    if (!file?.id) return
    const completed = isCompleted(file)
    const videoRefs = fileToVideoMessages.get(file.id)
    if (videoRefs && videoRefs.size > 0) {
      const total = file.size || 0
      const done = file.local?.downloaded_size || 0
      const percent = total > 0 ? Math.min(100, Math.round((done / total) * 100)) : 0
      if (!completed) {
        videoRefs.forEach(({ chatId, msgId }) => {
          const msg = messages.value[chatId]?.find((m) => m.id === msgId)
          if (msg && !msg.videoUrl) {
            msg.videoLoading = true
            msg.videoProgress = percent
          }
        })
      } else {
        const videoUrl = localMediaUrl(file.local.path)
        cacheMedia(file.id, videoUrl)
        videoRefs.forEach(({ chatId, msgId }) => {
          const msg = messages.value[chatId]?.find((m) => m.id === msgId)
          if (msg) {
            msg.videoUrl = videoUrl
            msg.videoLoading = false
            msg.videoError = false
            msg.videoProgress = 100
          }
        })
      }
    }
    const fullPhotoRefs = fileToFullPhotos.get(file.id)
    if (completed && fullPhotoRefs && fullPhotoRefs.size > 0) {
      const url = localMediaUrl(file.local.path)
      cacheMedia(file.id, url)
      fullPhotoRefs.forEach(({ chatId, msgId }) => {
        const msg = messages.value[chatId]?.find((m) => m.id === msgId)
        if (msg) msg.photoFullUrl = url
      })
      fullPhotoRefs.clear()
      fileToFullPhotos.delete(file.id)
      pendingFullPhotos.delete(file.id)
    }
    if (!completed) return
    const url = localMediaUrl(file.local.path)
    if (pendingGiftFiles.has(file.id)) {
      cacheMedia(file.id, url)
      giftImages.value[file.id] = url
      pendingGiftFiles.delete(file.id)
    }
    const ids = fileToChatIds.get(file.id)
    const userIds = fileToUserIds.get(file.id)
    const msgRefs = fileToMessages.get(file.id)
    if (msgRefs && msgRefs.size > 0) {
      cacheMedia(file.id, url)
      msgRefs.forEach(({ chatId, msgId }) => {
        const msg = messages.value[chatId]?.find((m) => m.id === msgId)
        if (msg) msg.photoUrl = url
      })
    }
    if (ids && ids.size > 0) {
      cacheMedia(file.id, url)
      ids.forEach((chatId) => setChatAvatar(chatId, url))
    }
    if (userIds && userIds.size > 0) {
      cacheMedia(file.id, url)
      userIds.forEach((userId) => setUserAvatar(userId, url))
    }
    const fieldRefs = fileToField.get(file.id)
    if (fieldRefs && fieldRefs.size > 0) {
      cacheMedia(file.id, url)
      fieldRefs.forEach(({ chatId, msgId, field }) => {
        const msg = messages.value[chatId]?.find((m) => m.id === msgId)
        if (msg) msg[field] = url
      })
    }
  }

  function ensureFileField(chatId: number, msgId: number, file: any, field: 'voiceUrl' | 'stickerUrl' | 'documentUrl') {
    if (!file?.id) return
    const cached = getCachedMedia(file.id)
    if (cached) {
      const msg = messages.value[chatId]?.find((m) => m.id === msgId)
      if (msg) msg[field] = cached
      return
    }
    let refs = fileToField.get(file.id)
    if (!refs) {
      refs = new Map()
      fileToField.set(file.id, refs)
    }
    const refKey = `${chatId}:${msgId}`
    const alreadyTracked = refs.has(refKey)
    refs.set(refKey, { chatId, msgId, field })
    if (isCompleted(file)) {
      const url = localMediaUrl(file.local.path)
      cacheMedia(file.id, url)
      const msg = messages.value[chatId]?.find((m) => m.id === msgId)
      if (msg) msg[field] = url
    } else if (!alreadyTracked) {
      tdlib.downloadFile({ file_id: file.id, priority: 24, offset: 0, limit: 0, synchronous: false })
    }
  }

  function clear() {
    fileToChatIds.clear()
    fileToUserIds.clear()
    fileToMessages.clear()
    fileToVideoMessages.clear()
    fileToFullPhotos.clear()
    fileToField.clear()
    for (const timer of videoPollTimers.values()) clearTimeout(timer)
    videoPollTimers.clear()
    pendingGiftFiles.clear()
    pendingFullPhotos.clear()
    mediaCache.clear()
  }

  return {
    cacheMedia,
    getCachedMedia,
    ensureMessagePhoto,
    ensureFullPhoto,
    ensureAvatar,
    ensureUserAvatar,
    loadVideoNote,
    ensureGiftImage,
    ensureFileField,
    localMediaUrl,
    handleFileUpdate,
    clear,
  }
}
