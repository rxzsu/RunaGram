import type { Ref } from 'vue'
import { tdlib } from '../../tdlib/api'
import type { SavedAnimationItem, StickerItem, StickerSetSummary } from './types'

interface StickersDeps {
  stickerSets: Ref<StickerSetSummary[]>
  stickerSetItems: Ref<Record<string, StickerItem[]>>
  stickerSetsLoading: Ref<boolean>
  savedAnimations: Ref<SavedAnimationItem[]>
  savedAnimationsLoading: Ref<boolean>
  giftImages: Ref<Record<number, string>>
  activeTopicId: Ref<number | null>
  ensureGiftImage: (file: any) => void
}

export function createStickersController(deps: StickersDeps) {
  const {
    stickerSets,
    stickerSetItems,
    stickerSetsLoading,
    savedAnimations,
    savedAnimationsLoading,
    giftImages,
    activeTopicId,
    ensureGiftImage,
  } = deps

  function loadSavedAnimations() {
    if (savedAnimations.value.length > 0 || savedAnimationsLoading.value) return
    savedAnimationsLoading.value = true
    void tdlib.getSavedAnimations()
    setTimeout(() => {
      savedAnimationsLoading.value = false
    }, 5000)
  }

  function ensurePickerAsset(fileId?: number) {
    if (!fileId || giftImages.value[fileId]) return
    ensureGiftImage({ id: fileId })
  }

  async function sendAnimation(chatId: number, item: SavedAnimationItem) {
    const topicId = activeTopicId.value
    await tdlib.sendMessage({
      chat_id: chatId,
      ...(topicId
        ? { topic_id: { '@type': 'messageTopicForum', forum_topic_id: topicId } }
        : {}),
      input_message_content: {
        '@type': 'inputMessageAnimation',
        animation: {
          '@type': 'inputAnimation',
          animation: { '@type': 'inputFileId', id: item.fileId },
          thumbnail: null,
          added_sticker_file_ids: [],
          duration: item.duration,
          width: item.width,
          height: item.height,
        },
        caption: null,
        show_caption_above_media: false,
        has_spoiler: false,
      },
    } as any)
  }

  function loadInstalledStickerSets() {
    if (stickerSets.value.length > 0 || stickerSetsLoading.value) return
    stickerSetsLoading.value = true
    void tdlib.getInstalledStickerSets({ sticker_type: { '@type': 'stickerTypeRegular' } })
    setTimeout(() => {
      stickerSetsLoading.value = false
    }, 5000)
  }

  function loadStickerSet(setId: string) {
    if (!setId || stickerSetItems.value[setId]) return
    void tdlib.getStickerSet({ set_id: setId })
  }

  async function sendSticker(chatId: number, item: StickerItem) {
    const topicId = activeTopicId.value
    await tdlib.sendMessage({
      chat_id: chatId,
      ...(topicId
        ? { topic_id: { '@type': 'messageTopicForum', forum_topic_id: topicId } }
        : {}),
      input_message_content: {
        '@type': 'inputMessageSticker',
        sticker: {
          '@type': 'inputSticker',
          sticker: { '@type': 'inputFileId', id: item.fileId },
          thumbnail: null,
          width: item.width,
          height: item.height,
        },
        emoji: item.emoji,
      },
    } as any)
  }

  function applyAnimationsUpdate(u: any) {
    const arr = Array.isArray(u.animations) ? u.animations : []
    savedAnimations.value = arr
      .filter((a: any) => a?.animation?.id)
      .map((a: any): SavedAnimationItem => {
        const thumb = a.thumbnail?.file
        if (thumb) ensureGiftImage(thumb)
        return {
          fileId: a.animation.id,
          thumbFileId: thumb?.id,
          width: a.width || 320,
          height: a.height || 320,
          duration: a.duration || 0,
        }
      })
    savedAnimationsLoading.value = false
  }

  function applyStickerSetsUpdate(u: any) {
    const sets = Array.isArray(u.sets) ? u.sets : []
    stickerSets.value = sets
      .map((s: any) => {
        const thumb = s.thumbnail?.file
        if (thumb) ensureGiftImage(thumb)
        return {
          id: String(s.id ?? ''),
          title: s.title || s.name || 'Стикеры',
          thumbFileId: thumb?.id,
        }
      })
      .filter((s: StickerSetSummary) => !!s.id)
    stickerSetsLoading.value = false
  }

  function applyStickerSetUpdate(u: any) {
    const id = String(u.id ?? '')
    if (!id) return
    const arr = Array.isArray(u.stickers) ? u.stickers : []
    stickerSetItems.value[id] = arr
      .filter((st: any) => st?.sticker?.id)
      .map((st: any): StickerItem => {
        const thumb = st.thumbnail?.file
        if (thumb) ensureGiftImage(thumb)
        const fmt = st.format?.['@type']
        return {
          fileId: st.sticker.id,
          thumbFileId: thumb?.id ?? st.sticker.id,
          width: st.width || 512,
          height: st.height || 512,
          emoji: st.emoji || '',
          isAnimated: fmt === 'stickerFormatTgs',
          isVideo: fmt === 'stickerFormatWebm',
        }
      })
  }

  return {
    loadSavedAnimations,
    ensurePickerAsset,
    sendAnimation,
    loadInstalledStickerSets,
    loadStickerSet,
    sendSticker,
    applyAnimationsUpdate,
    applyStickerSetsUpdate,
    applyStickerSetUpdate,
  }
}
