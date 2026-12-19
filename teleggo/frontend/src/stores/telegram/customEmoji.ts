import type { Ref } from 'vue'
import { tdlib } from '../../tdlib/api'
import {
  collectCustomEmojiIds,
  type CustomEmojiAsset,
  type CustomEmojiKind,
} from '../../utils/richtext'

const CUSTOM_EMOJI_BATCH = 100
const CUSTOM_EMOJI_PRIORITY = 24

interface CustomEmojiDeps {
  customEmojiAssets: Ref<Record<string, CustomEmojiAsset>>
  getCachedMedia: (fileId: number) => string | undefined
  cacheMedia: (fileId: number, url: string) => void
  localMediaUrl: (path: string) => string
  requestFileDownload: (fileId: number, priority: number) => void
}

export function createCustomEmojiController(deps: CustomEmojiDeps) {
  const { customEmojiAssets, getCachedMedia, cacheMedia, localMediaUrl, requestFileDownload } = deps

  const requestedCustomEmojis = new Set<string>()
  const pendingCustomEmojiIds: string[] = []
  let customEmojiFlushTimer: ReturnType<typeof setTimeout> | undefined
  // Sticker file id -> emoji id + rendering kind, so updateFile completions can
  // be routed straight to the inline emoji asset map.
  const customEmojiFiles = new Map<number, { id: string; kind: CustomEmojiKind }>()

  function customEmojiKind(format: string | undefined): CustomEmojiKind {
    if (format === 'stickerFormatTgs') return 'tgs'
    if (format === 'stickerFormatWebm') return 'video'
    return 'image'
  }

  function customEmojiIdOf(sticker: any): string {
    const full = sticker?.full_type
    if (full?.['@type'] === 'stickerFullTypeCustomEmoji' && full.custom_emoji_id != null) {
      return String(full.custom_emoji_id)
    }
    return sticker?.id != null ? String(sticker.id) : ''
  }

  function applyCustomEmojiFile(id: string, kind: CustomEmojiKind, file: any) {
    if (!id || !file?.id) return
    const cached = getCachedMedia(file.id)
    if (cached) {
      if (customEmojiAssets.value[id]?.url !== cached) {
        customEmojiAssets.value[id] = { url: cached, kind }
      }
      return
    }
    customEmojiFiles.set(file.id, { id, kind })
    if (file.local?.is_downloading_completed && file.local.path) {
      const url = localMediaUrl(file.local.path)
      cacheMedia(file.id, url)
      customEmojiAssets.value[id] = { url, kind }
      return
    }
    requestFileDownload(file.id, CUSTOM_EMOJI_PRIORITY)
  }

  // Registers a sticker object that is already known (e.g. messageAnimatedEmoji)
  // without asking TDLib for it again.
  function registerCustomEmojiSticker(sticker: any) {
    const id = customEmojiIdOf(sticker)
    if (!id) return
    requestedCustomEmojis.add(id)
    const kind = customEmojiKind(sticker?.format?.['@type'])
    const file = sticker?.sticker
    if (file?.id) applyCustomEmojiFile(id, kind, file)
  }

  function flushCustomEmojiRequests() {
    customEmojiFlushTimer = undefined
    if (pendingCustomEmojiIds.length === 0) return
    const batch = pendingCustomEmojiIds.splice(0, CUSTOM_EMOJI_BATCH)
    if (pendingCustomEmojiIds.length > 0) {
      customEmojiFlushTimer = setTimeout(flushCustomEmojiRequests, 0)
    }
    void tdlib.getCustomEmojiStickers({
      custom_emoji_ids: batch,
      '@extra': 'custom-emoji',
    } as any)
  }

  // Scans message HTML for inline custom emoji placeholders and resolves their
  // sticker files once per emoji id.
  function registerCustomEmojis(html: string | undefined) {
    const ids = collectCustomEmojiIds(html)
    if (ids.length === 0) return
    let queued = false
    for (const id of ids) {
      if (!id || requestedCustomEmojis.has(id)) continue
      requestedCustomEmojis.add(id)
      pendingCustomEmojiIds.push(id)
      queued = true
    }
    if (queued && customEmojiFlushTimer === undefined) {
      customEmojiFlushTimer = setTimeout(flushCustomEmojiRequests, 0)
    }
  }

  function handleCustomEmojiFile(file: any) {
    if (!file?.id) return
    const ref = customEmojiFiles.get(file.id)
    if (!ref) return
    if (!file.local?.is_downloading_completed || !file.local.path) return
    const url = localMediaUrl(file.local.path)
    cacheMedia(file.id, url)
    if (customEmojiAssets.value[ref.id]?.url !== url) {
      customEmojiAssets.value[ref.id] = { url, kind: ref.kind }
    }
  }

  function applyCustomEmojiStickers(stickers: any[]) {
    for (const sticker of stickers || []) {
      if (!sticker) continue
      const id = customEmojiIdOf(sticker)
      if (!id) continue
      const kind = customEmojiKind(sticker.format?.['@type'])
      const file = sticker.sticker?.id ? sticker.sticker : sticker.thumbnail?.file
      if (file?.id) applyCustomEmojiFile(id, kind, file)
    }
  }

  function resetCustomEmojiState() {
    requestedCustomEmojis.clear()
    pendingCustomEmojiIds.length = 0
    customEmojiFiles.clear()
    if (customEmojiFlushTimer !== undefined) {
      clearTimeout(customEmojiFlushTimer)
      customEmojiFlushTimer = undefined
    }
  }

  return {
    customEmojiIdOf,
    registerCustomEmojiSticker,
    registerCustomEmojis,
    handleCustomEmojiFile,
    applyCustomEmojiStickers,
    resetCustomEmojiState,
  }
}
