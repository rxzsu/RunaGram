import type { Ref } from 'vue'
import { TeleggoService } from '../../../bindings/teleggo'
import { tdlib } from '../../tdlib/api'
import { isRegularGift } from '../../utils/telegram'
import { cssColor, giftAnimKind, giftSticker, unwrapGiftObj } from './helpers'
import type {
  CatalogGift,
  ChatItem,
  CollectibleInfo,
  GiftBackground,
  MessageItem,
  ProfileAudio,
  ProfileGift,
  UserProfile,
} from './types'

interface ProfileDeps {
  chats: Ref<Record<number, ChatItem>>
  users: Ref<Record<number, string>>
  messages: Ref<Record<number, MessageItem[]>>
  profiles: Ref<Record<number, UserProfile>>
  userAvatars: Ref<Record<number, string>>
  collectibleInfos: Ref<Record<string, CollectibleInfo>>
  profileUserId: Ref<number | null>
  profileLoading: Ref<boolean>
  profileGifts: Ref<ProfileGift[]>
  profileGiftsLoading: Ref<boolean>
  profileAudios: Ref<ProfileAudio[]>
  profileAudioUrls: Ref<Record<number, string>>
  profileAudiosLoading: Ref<boolean>
  availableGifts: Ref<CatalogGift[]>
  availableGiftsLoading: Ref<boolean>
  giftImages: Ref<Record<number, string>>
  pendingGiftSend: Ref<boolean>
  pendingFullInfo: number[]
  ensureChatAvatar: (chatId: number) => void
  ensureGiftImage: (file: any) => void
  notifyError: (msg: string) => void
  errorMessage: (e: unknown) => string
}

export function createProfileController(deps: ProfileDeps) {
  const {
    chats,
    users,
    messages,
    profiles,
    userAvatars,
    collectibleInfos,
    profileUserId,
    profileLoading,
    profileGifts,
    profileGiftsLoading,
    profileAudios,
    profileAudioUrls,
    profileAudiosLoading,
    availableGifts,
    availableGiftsLoading,
    giftImages,
    pendingGiftSend,
    pendingFullInfo,
    ensureChatAvatar,
    ensureGiftImage,
    notifyError,
    errorMessage,
  } = deps

  const collectibleRequested = new Set<string>()
  const pendingAudioOwners: { userId: number; at: number }[] = []
  const pendingGiftOwners: { userId: number; at: number }[] = []
  const giftSenderUsers = new Set<number>()
  const giftSenderChats = new Set<number>()
  let profileLoadingTimer: ReturnType<typeof setTimeout> | undefined
  let giftsLoadingTimer: ReturnType<typeof setTimeout> | undefined

  function finishProfileLoading() {
    profileLoading.value = false
    if (profileLoadingTimer) {
      clearTimeout(profileLoadingTimer)
      profileLoadingTimer = undefined
    }
  }

  function loadCollectibleUsernames(list: string[]) {
    for (const raw of list) {
      const uname = raw.trim().replace(/^@/, '').toLowerCase()
      if (!uname || collectibleRequested.has(uname)) continue
      collectibleRequested.add(uname)
      void TeleggoService.SendRaw(
        JSON.stringify({
          '@type': 'getCollectibleItemInfo',
          type: { '@type': 'collectibleItemTypeUsername', username: uname },
          '@extra': `collectible:${uname}`,
        })
      )
    }
  }

  function applyCollectibleItemInfo(u: any) {
    const extra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
    if (!extra.startsWith('collectible:')) return
    const uname = extra.slice(12).toLowerCase()
    if (!uname) return
    collectibleInfos.value[uname] = {
      username: uname,
      purchaseDate: u.purchase_date || undefined,
      currency: u.currency || undefined,
      amount: typeof u.amount === 'number' ? u.amount : undefined,
      cryptocurrency: u.cryptocurrency || undefined,
      cryptocurrencyAmount: u.cryptocurrency_amount ? String(u.cryptocurrency_amount) : undefined,
      url: u.url || undefined,
    }
  }

  function openUserProfile(userId?: number) {
    if (!userId) return
    profileUserId.value = userId
    const chat = Object.values(chats.value).find(
      (c) => c.isPrivate && c.privateUserId === userId
    )
    const existing = profiles.value[userId]
    // Show the cached name/avatar immediately while TDLib fetches the rest.
    profiles.value[userId] = {
      ...existing,
      id: userId,
      name: existing?.name || chat?.title || users.value[userId] || 'Пользователь',
      avatarUrl: existing?.avatarUrl || userAvatars.value[userId] || chat?.avatarUrl,
      isBot: existing?.isBot || chat?.isBot,
    }
    if (chat) ensureChatAvatar(chat.id)
    profileLoading.value = true
    if (profileLoadingTimer) clearTimeout(profileLoadingTimer)
    profileLoadingTimer = setTimeout(() => {
      profileLoading.value = false
      profileLoadingTimer = undefined
    }, 8000)
    pendingFullInfo.push(userId)
    void tdlib.getUser({ user_id: userId })
    void tdlib.getUserFullInfo({ user_id: userId })
    loadProfileGifts(userId)
    loadProfileAudios(userId)
  }

  function closeUserProfile() {
    profileUserId.value = null
    profileLoading.value = false
    profileGifts.value = []
    profileGiftsLoading.value = false
    if (profileLoadingTimer) {
      clearTimeout(profileLoadingTimer)
      profileLoadingTimer = undefined
    }
    if (giftsLoadingTimer) {
      clearTimeout(giftsLoadingTimer)
      giftsLoadingTimer = undefined
    }
  }

  function handleProfileAudioFile(file: any) {
    if (!file?.id) return
    if (file.local?.is_downloading_completed && file.local?.path) {
      const url = `/tdmedia/?path=${encodeURIComponent(file.local.path)}`
      profileAudioUrls.value[file.id] = url
      const item = profileAudios.value.find((a) => a.fileId === file.id)
      if (item) {
        item.audioUrl = url
        item.downloading = false
      }
      for (const list of Object.values(messages.value)) {
        for (const msg of list) {
          const track = msg.audioTrack
          if (track && track.fileId === file.id) {
            track.audioUrl = url
            track.downloading = false
          }
        }
      }
      return
    }
    const item = profileAudios.value.find((a) => a.fileId === file.id)
    if (item && file.local?.is_downloading_active) {
      item.downloading = true
    }
    if (file.local?.is_downloading_active) {
      for (const list of Object.values(messages.value)) {
        for (const msg of list) {
          const track = msg.audioTrack
          if (track && track.fileId === file.id) {
            track.downloading = true
          }
        }
      }
    }
  }

  function loadProfileAudios(userId = profileUserId.value) {
    if (!userId) return
    profileAudios.value = []
    profileAudiosLoading.value = true
    pendingAudioOwners.push({ userId, at: Date.now() })
    void TeleggoService.SendRaw(
      JSON.stringify({
        '@type': 'getUserProfileAudios',
        user_id: userId,
        offset: 0,
        limit: 50,
        '@extra': `audios:${userId}`,
      })
    )
    setTimeout(() => {
      if (profileUserId.value === userId) profileAudiosLoading.value = false
    }, 5000)
  }

  function applyProfileAudiosUpdate(u: any) {
    const extra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
    const owner = extra.startsWith('audios:')
      ? Number(extra.slice(7))
      : pendingAudioOwners.shift()?.userId || 0
    if (owner && profileUserId.value !== owner) return
    const arr = Array.isArray(u.audios) ? u.audios : []
    profileAudios.value = arr
      .filter((a: any) => a?.audio?.id)
      .map((a: any): ProfileAudio => {
        const file = a.audio
        const localPath = file?.local?.is_downloading_completed ? file.local.path : ''
        const thumb = a.album_cover_thumbnail?.file
        if (thumb) ensureGiftImage(thumb)
        return {
          fileId: file.id,
          title: a.title || a.file_name || 'Без названия',
          performer: a.performer || 'Неизвестный исполнитель',
          duration: Number(a.duration || 0),
          size: Number(file.size || file.expected_size || 0),
          thumbFileId: thumb?.id,
          audioUrl: localPath ? `/tdmedia/?path=${encodeURIComponent(localPath)}` : undefined,
          downloading: false,
        }
      })
    profileAudiosLoading.value = false
  }

  function downloadProfileAudio(item: ProfileAudio) {
    if (!item?.fileId || item.audioUrl || item.downloading) return
    item.downloading = true
    void tdlib
      .downloadFile({
        file_id: item.fileId,
        priority: 32,
        offset: 0,
        limit: 0,
        synchronous: false,
      })
      .catch(() => {
        item.downloading = false
      })
  }

  function giftBackground(gift: any): GiftBackground | undefined {
    const bg = gift?.backdrop?.colors || gift?.background
    if (!bg) return undefined
    return {
      center: cssColor(bg.center_color),
      edge: cssColor(bg.edge_color),
      text: cssColor(bg.text_color),
    }
  }

  function giftThumb(gift: any): any {
    return giftSticker(gift)?.thumbnail?.file
  }

  function requestGiftSender(g: any) {
    const sender = g?.sender_id
    if (sender?.['@type'] === 'messageSenderUser') {
      const userId = sender.user_id
      if (!userId || users.value[userId] || giftSenderUsers.has(userId)) return
      giftSenderUsers.add(userId)
      void tdlib.getUser({ user_id: userId }).catch(() => giftSenderUsers.delete(userId))
    } else if (sender?.['@type'] === 'messageSenderChat') {
      const chatId = sender.chat_id
      if (!chatId || chats.value[chatId] || giftSenderChats.has(chatId)) return
      giftSenderChats.add(chatId)
      void tdlib.getChat({ chat_id: chatId }).catch(() => giftSenderChats.delete(chatId))
    }
  }

  function mapProfileGift(g: any): ProfileGift {
    const sent = g?.gift || {}
    const isUpgraded =
      sent['@type'] === 'sentGiftUpgraded' || sent['@type'] === 'upgradedGift' || !!sent?.model
    const raw = unwrapGiftObj(sent)
    const sticker = giftSticker(raw)
    const sender = g?.sender_id
    const senderUserId = sender?.['@type'] === 'messageSenderUser' ? sender.user_id : undefined
    const senderChatId = sender?.['@type'] === 'messageSenderChat' ? sender.chat_id : undefined
    // TDLib returns received_gift_id === "" for gifts on other users' profiles
    // (it is only filled for the receiver). Build a stable synthetic key so
    // those gifts are not dropped.
    const giftId = String(raw?.id || sent?.id || '')
    const id =
      String(g?.received_gift_id || '') ||
      `g:${giftId}:${senderUserId ?? senderChatId ?? 0}:${g?.date || 0}`
    const animKind = giftAnimKind(sticker)
    return {
      id,
      emoji: sticker?.emoji || '🎁',
      thumbFileId: sticker?.thumbnail?.file?.id,
      animFileId: sticker?.sticker?.id,
      ...(animKind ? { animKind } : {}),
      isPremium: !!raw?.is_premium,
      isUpgraded,
      title: raw?.title || undefined,
      number: typeof raw?.number === 'number' ? raw.number : undefined,
      modelName: raw?.model?.name || undefined,
      backdropName: raw?.backdrop?.name || undefined,
      symbolName: raw?.symbol?.name || undefined,
      date: g?.date || undefined,
      senderUserId,
      senderChatId,
      text: g?.text?.text || undefined,
      background: giftBackground(raw),
    }
  }

  function mapCatalogGift(a: any): CatalogGift {
    const gift = a?.gift || {}
    return {
      // Keep int64 ids as strings: Number() rounds them and sendGift fails.
      id: String(gift.id ?? ''),
      title: a?.title || 'Подарок',
      emoji: gift.sticker?.emoji || '🎁',
      starCount: Number(gift.star_count || 0),
      thumbFileId: giftThumb(gift)?.id,
      isPremium: !!gift.is_premium,
      isNew: !!gift.is_new,
      isForBirthday: !!gift.is_for_birthday,
      remaining: gift.user_limits?.remaining_count,
      background: giftBackground(gift),
    }
  }

  function applyAvailableGiftsUpdate(u: any) {
    // Collectible / auction / upgradable (NFT-like) gifts are intentionally
    // hidden: only plain regular gifts can be picked and sent.
    const list = (Array.isArray(u.gifts) ? u.gifts : []).filter((a: any) => isRegularGift(a?.gift))
    availableGifts.value = list
      .map(mapCatalogGift)
      .filter((g: CatalogGift) => !!g.id && g.id !== '0')
    availableGiftsLoading.value = false
    for (const gift of list) {
      const file = giftThumb(gift?.gift)
      if (file) ensureGiftImage(file)
    }
  }

  function applyReceivedGiftsUpdate(u: any) {
    const pending = pendingGiftOwners.shift()
    if (!pending) return
    const owner = pending.userId
    // Response for a profile the user already closed/switched away from.
    if (profileUserId.value !== owner) return
    const list = (Array.isArray(u.gifts) ? u.gifts : []).filter((g: any) => !!g?.gift)
    profileGifts.value = list.map(mapProfileGift).filter((g: ProfileGift) => !!g.id)
    profileGiftsLoading.value = false
    if (giftsLoadingTimer) {
      clearTimeout(giftsLoadingTimer)
      giftsLoadingTimer = undefined
    }
    for (const gift of list) {
      requestGiftSender(gift)
      const raw = unwrapGiftObj(gift?.gift)
      const file = giftSticker(raw)?.thumbnail?.file
      if (file) ensureGiftImage(file)
    }
  }

  function loadProfileGifts(userId = profileUserId.value) {
    if (!userId) return
    const now = Date.now()
    // Drop requests that never got a response (e.g. rejected by TDLib) so the
    // FIFO queue stays aligned with actual responses.
    while (pendingGiftOwners.length > 0 && now - pendingGiftOwners[0].at > 10000) {
      pendingGiftOwners.shift()
    }
    pendingGiftOwners.push({ userId, at: now })
    profileGifts.value = []
    profileGiftsLoading.value = true
    if (giftsLoadingTimer) clearTimeout(giftsLoadingTimer)
    giftsLoadingTimer = setTimeout(() => {
      if (profileUserId.value === userId) profileGiftsLoading.value = false
      giftsLoadingTimer = undefined
    }, 8000)
    void tdlib
      .getReceivedGifts({
        business_connection_id: '',
        owner_id: { '@type': 'messageSenderUser', user_id: userId },
        collection_id: 0,
        exclude_unsaved: false,
        exclude_saved: false,
        exclude_unlimited: false,
        exclude_upgradable: false,
        exclude_non_upgradable: false,
        exclude_upgraded: false,
        exclude_without_colors: false,
        exclude_hosted: false,
        sort_by_price: false,
        offset: '',
        limit: 100,
      })
      .catch(() => {
        if (profileUserId.value === userId) profileGiftsLoading.value = false
      })
  }

  function ensureGiftAnimation(fileId?: number) {
    if (!fileId || giftImages.value[fileId]) return
    ensureGiftImage({ id: fileId })
  }

  function loadAvailableGifts(force = false) {
    if (availableGiftsLoading.value) return
    if (availableGifts.value.length > 0 && !force) return
    availableGiftsLoading.value = true
    void tdlib.getAvailableGifts().catch(() => {
      availableGiftsLoading.value = false
    })
    setTimeout(() => {
      availableGiftsLoading.value = false
    }, 8000)
  }

  async function sendProfileGift(giftId: string, text = '') {
    const userId = profileUserId.value
    if (!userId || pendingGiftSend.value || !giftId) return false
    const gift = availableGifts.value.find((g) => g.id === giftId)
    if (!gift) {
      notifyError('Этот подарок недоступен — можно отправлять только обычные подарки.')
      return false
    }
    pendingGiftSend.value = true
    try {
      await tdlib.sendGift({
        gift_id: giftId,
        owner_id: { '@type': 'messageSenderUser', user_id: userId },
        text: { '@type': 'formattedText', text: text.trim(), entities: [] },
        is_private: false,
        pay_for_upgrade: false,
      })
      setTimeout(() => {
        if (profileUserId.value === userId) loadProfileGifts(userId)
      }, 1500)
      return true
    } catch (e) {
      notifyError(errorMessage(e))
      return false
    } finally {
      pendingGiftSend.value = false
    }
  }

  function resetProfileState() {
    collectibleRequested.clear()
    pendingAudioOwners.length = 0
    pendingGiftOwners.length = 0
    giftSenderUsers.clear()
    giftSenderChats.clear()
    if (profileLoadingTimer) {
      clearTimeout(profileLoadingTimer)
      profileLoadingTimer = undefined
    }
    if (giftsLoadingTimer) {
      clearTimeout(giftsLoadingTimer)
      giftsLoadingTimer = undefined
    }
  }

  return {
    giftSenderUsers,
    giftSenderChats,
    finishProfileLoading,
    loadCollectibleUsernames,
    applyCollectibleItemInfo,
    openUserProfile,
    closeUserProfile,
    handleProfileAudioFile,
    loadProfileAudios,
    applyProfileAudiosUpdate,
    downloadProfileAudio,
    giftBackground,
    loadProfileGifts,
    applyReceivedGiftsUpdate,
    ensureGiftAnimation,
    loadAvailableGifts,
    applyAvailableGiftsUpdate,
    sendProfileGift,
    resetProfileState,
  }
}
