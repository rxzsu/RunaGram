import type { Ref } from 'vue'
import { TeleggoService } from '../../../bindings/teleggo'
import { tdlib } from '../../tdlib/api'
const MEDIA_CACHE_LIMIT = 250

// Owns the LRU cache of decoded data URLs and the file -> message/chat refs.
// Keeping it out of the main store cuts down the update-handler noise.
export function createMediaController(
  chats: Ref<Record<number, any>>,
  messages: Ref<Record<number, any[]>>,
  profiles: Ref<Record<number, any>>,
  giftImages: Ref<Record<number, string>>
) {
  const fileToChatIds = new Map<number, Set<number>>()
  const fileToUserIds = new Map<number, Set<number>>()
  const fileToMessages = new Map<number, Map<string, { chatId: number; msgId: number }>>()
  const fileToVideoMessages = new Map<number, Map<string, { chatId: number; msgId: number }>>()
  const videoPollTimers = new Map<string, ReturnType<typeof setTimeout>>()
  const pendingGiftFiles = new Set<number>()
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

  function localMediaUrl(path: string): string {
    return `/tdmedia/?path=${encodeURIComponent(path)}`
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
    if (file.local?.is_downloading_completed && file.local.path) {
      const url = localMediaUrl(file.local.path)
      cacheMedia(file.id, url)
      const msg = messages.value[chatId]?.find((m) => m.id === msgId)
      if (msg) msg.photoUrl = url
    } else if (!alreadyTracked) {
      tdlib.downloadFile({ file_id: file.id, priority: 16, offset: 0, limit: 0, synchronous: false })
    }
  }

  function ensureAvatar(chatId: number, file: any) {
    if (!file?.id) return
    const cached = getCachedMedia(file.id)
    if (cached) {
      if (chats.value[chatId]) chats.value[chatId].avatarUrl = cached
      return
    }
    let ids = fileToChatIds.get(file.id)
    if (!ids) {
      ids = new Set()
      fileToChatIds.set(file.id, ids)
    }
    const alreadyTracked = ids.size > 0
    ids.add(chatId)
    if (file.local?.is_downloading_completed && file.local.path) {
      TeleggoService.ReadLocalFileDataURL(file.local.path).then((url) => {
        if (!url) return
        cacheMedia(file.id, url)
        if (chats.value[chatId]) chats.value[chatId].avatarUrl = url
      })
    } else if (!alreadyTracked) {
      tdlib.downloadFile({ file_id: file.id, priority: 32, offset: 0, limit: 0, synchronous: false })
    }
  }

  function loadVideoNote(chatId: number, msgId: number, file: any) {
    if (!file?.id) return
    const key = `${chatId}:${msgId}`
    const current = messages.value[chatId]?.find((m) => m.id === msgId)
    if (current?.videoUrl) return

    let refs = fileToVideoMessages.get(file.id)
    if (!refs) {
      refs = new Map()
      fileToVideoMessages.set(file.id, refs)
    }
    refs.set(key, { chatId, msgId })

    const setState = (patch: Record<string, any>) => {
      const msg = messages.value[chatId]?.find((m) => m.id === msgId)
      if (msg) Object.assign(msg, patch)
    }

    const readCompleted = (path: string) => {
      setState({
        videoUrl: `/tdmedia/?path=${encodeURIComponent(path)}`,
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

    if (file.local?.is_downloading_completed && file.local.path) {
      readCompleted(file.local.path)
      return
    }

    setState({ videoLoading: true, videoError: false, videoProgress: 0 })
    tdlib.downloadFile({ file_id: file.id, priority: 1, offset: 0, limit: 0, synchronous: false })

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
      if (profiles.value[userId]) profiles.value[userId].avatarUrl = cached
      return
    }
    let ids = fileToUserIds.get(file.id)
    if (!ids) {
      ids = new Set()
      fileToUserIds.set(file.id, ids)
    }
    const alreadyTracked = ids.size > 0
    ids.add(userId)
    if (file.local?.is_downloading_completed && file.local.path) {
      TeleggoService.ReadLocalFileDataURL(file.local.path).then((url) => {
        if (!url) return
        cacheMedia(file.id, url)
        if (profiles.value[userId]) profiles.value[userId].avatarUrl = url
      })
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
    pendingGiftFiles.add(file.id)
    if (file.local?.is_downloading_completed && file.local.path) {
      TeleggoService.ReadLocalFileDataURL(file.local.path).then((url) => {
        if (!url) return
        cacheMedia(file.id, url)
        giftImages.value[file.id] = url
        pendingGiftFiles.delete(file.id)
      })
    } else {
      tdlib.downloadFile({ file_id: file.id, priority: 8, offset: 0, limit: 0, synchronous: false })
    }
  }

  function handleFileUpdate(file: any) {
    if (!file?.id) return
    const videoRefs = fileToVideoMessages.get(file.id)
    const completed = !!file.local?.is_downloading_completed && !!file.local.path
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
    if (!completed) return
    if (pendingGiftFiles.has(file.id)) {
      TeleggoService.ReadLocalFileDataURL(file.local.path).then((url) => {
        if (!url) return
        cacheMedia(file.id, url)
        giftImages.value[file.id] = url
        pendingGiftFiles.delete(file.id)
      })
    }
    const ids = fileToChatIds.get(file.id)
    const userIds = fileToUserIds.get(file.id)
    const msgRefs = fileToMessages.get(file.id)
    if ((ids && ids.size > 0) || (userIds && userIds.size > 0) || (msgRefs && msgRefs.size > 0)) {
      if (msgRefs && msgRefs.size > 0) {
        const url = localMediaUrl(file.local.path)
        cacheMedia(file.id, url)
        msgRefs.forEach(({ chatId, msgId }) => {
          const msg = messages.value[chatId]?.find((m) => m.id === msgId)
          if (msg) msg.photoUrl = url
        })
      }
      if ((ids && ids.size > 0) || (userIds && userIds.size > 0)) {
        TeleggoService.ReadLocalFileDataURL(file.local.path).then((url) => {
          if (!url) return
          cacheMedia(file.id, url)
          ids?.forEach((chatId) => {
            if (chats.value[chatId]) chats.value[chatId].avatarUrl = url
          })
          userIds?.forEach((userId) => {
            if (profiles.value[userId]) profiles.value[userId].avatarUrl = url
          })
        })
      }
    }
  }

  function clear() {
    fileToChatIds.clear()
    fileToUserIds.clear()
    fileToMessages.clear()
    fileToVideoMessages.clear()
    for (const timer of videoPollTimers.values()) clearTimeout(timer)
    videoPollTimers.clear()
    pendingGiftFiles.clear()
    mediaCache.clear()
  }

  return { cacheMedia, getCachedMedia, ensureMessagePhoto, ensureAvatar, ensureUserAvatar, loadVideoNote, ensureGiftImage, handleFileUpdate, clear }
}
