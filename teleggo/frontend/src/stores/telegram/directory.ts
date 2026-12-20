import type { Ref } from 'vue'
import { formatUserStatus, lastMessageInfo } from '../../utils/telegram'
import type { ChatItem, UserProfile } from './types'

interface DirectoryDeps {
  chats: Ref<Record<number, ChatItem>>
  users: Ref<Record<number, string>>
  userStatuses: Ref<Record<number, string>>
  botUserIds: Ref<Set<number>>
  profiles: Ref<Record<number, UserProfile>>
  userAvatars: Ref<Record<number, string>>
  profileUserId: Ref<number | null>
  me: Ref<{ id: number; name: string; username?: string; phone?: string } | null>
  mainMembers: Set<number>
  archiveMembers: Set<number>
  applyChatLists?: (chatId: number, lists: any[] | undefined) => void
  mainPositions: Map<number, { order: string; isPinned: boolean }>
  archivePositions: Map<number, { order: string; isPinned: boolean }>
  chatAvatarFiles: Map<number, any>
  chatNotifSettings: Map<number, any>
  forwardUserIds: Set<number>
  giftSenderUsers: Set<number>
  ensureAvatar: (chatId: number, file: any) => void
  ensureUserAvatar: (userId: number, file: any) => void
  loadCollectibleUsernames: (list: string[]) => void
  finishProfileLoading: () => void
}

function formatBirthdate(birthdate: any): string | undefined {
  if (!birthdate?.day || !birthdate?.month) return undefined
  const month = new Date(2024, birthdate.month - 1, 1).toLocaleDateString('ru-RU', { month: 'long' })
  return birthdate.year
    ? `${birthdate.day} ${month} ${birthdate.year}`
    : `${birthdate.day} ${month}`
}

export function userDisplayName(usr: any): string {
  return (
    [usr.first_name, usr.last_name].filter(Boolean).join(' ') ||
    usr.usernames?.active_usernames?.[0] ||
    usr.username ||
    (usr.id ? `User ${usr.id}` : 'Пользователь')
  )
}

export function chatListKind(list: any): 'main' | 'archive' | null {
  const type = list?.['@type']
  if (type === 'chatListMain') return 'main'
  if (type === 'chatListArchive') return 'archive'
  return null
}

export function createDirectoryController(deps: DirectoryDeps) {
  const {
    chats,
    users,
    userStatuses,
    botUserIds,
    profiles,
    userAvatars,
    profileUserId,
    me,
    mainMembers,
    archiveMembers,
    applyChatLists,
    mainPositions,
    archivePositions,
    chatAvatarFiles,
    chatNotifSettings,
    forwardUserIds,
    giftSenderUsers,
    ensureAvatar,
    ensureUserAvatar,
    loadCollectibleUsernames,
    finishProfileLoading,
  } = deps

  // Positions describe ordering inside a list only. TDLib can send a non-zero
  // position for a list the chat does not actually belong to (e.g. stale Main
  // position of an archived chat), so membership is never derived from here.
  function applyChatPositions(chatId: number, positions: any[] | undefined): boolean {
    if (!Array.isArray(positions)) return false
    if (positions.length === 0) {
      const had = mainPositions.has(chatId) || archivePositions.has(chatId)
      mainPositions.delete(chatId)
      archivePositions.delete(chatId)
      return had
    }
    let touched = false
    for (const position of positions) {
      const kind = chatListKind(position?.list)
      if (!kind) continue
      touched = true
      const order = String(position.order ?? '0')
      const target = kind === 'main' ? mainPositions : archivePositions
      if (order === '0') {
        target.delete(chatId)
      } else {
        target.set(chatId, { order, isPinned: !!position.is_pinned })
      }
    }
    return touched
  }

  function refreshChatListState(chatId: number) {
    const chat = chats.value[chatId]
    if (!chat) return
    const inArchive = archiveMembers.has(chatId)
    const inMain = mainMembers.has(chatId) && !inArchive
    // Only touch fields that actually change: every assignment on a reactive
    // chat invalidates the sorted chat list, and updateChatLastMessage calls
    // this for each incoming message.
    if (chat.inArchiveList !== inArchive) chat.inArchiveList = inArchive
    if (chat.inMainList !== inMain) chat.inMainList = inMain
    if (chat.isArchived !== inArchive) chat.isArchived = inArchive
    const position = inArchive
      ? archivePositions.get(chatId)
      : inMain
        ? mainPositions.get(chatId)
        : undefined
    const order = position ? position.order : chat.order
    const isPinned = position ? position.isPinned : false
    if (chat.order !== order) chat.order = order
    if (chat.isPinned !== isPinned) chat.isPinned = isPinned
  }

  function applyChat(c: any, directoryOnly = false) {
    const id = c.id
    const previous = chats.value[id]
    // Membership comes only from chat_lists (authoritative) and from
    // updateChatAddedToList / updateChatRemovedFromList. updateNewChat in
    // TDLib 1.8.72 always carries empty chat_lists/positions, so an empty
    // snapshot must not wipe membership that was already reported.
    if (Array.isArray(c.chat_lists) && c.chat_lists.length > 0) {
      applyChatLists?.(id, c.chat_lists)
      mainMembers.delete(id)
      archiveMembers.delete(id)
      for (const list of c.chat_lists) {
        const kind = chatListKind(list)
        if (kind === 'main') mainMembers.add(id)
        else if (kind === 'archive') archiveMembers.add(id)
      }
    }
    applyChatPositions(id, c.positions)
    const inArchive = archiveMembers.has(id)
    const inMain = mainMembers.has(id) && !inArchive
    const pos = inArchive ? archivePositions.get(id) : inMain ? mainPositions.get(id) : undefined
    const small = c.photo?.small
    const isPrivate = c.type?.['@type'] === 'chatTypePrivate'
    const isChannel = c.type?.['@type'] === 'chatTypeSupergroup' && !!c.type.is_channel
    const supergroupId =
      c.type?.['@type'] === 'chatTypeSupergroup' ? c.type.supergroup_id : previous?.supergroupId
    const privateUserId = isPrivate ? c.type?.user_id : undefined
    chats.value[id] = {
      ...(previous ?? {}),
      id,
      title: c.title || 'Без названия',
      unreadCount: c.unread_count || 0,
      order: pos?.order || previous?.order || '0',
      isPinned: pos ? pos.isPinned : false,
      isPrivate,
      isBot: privateUserId ? botUserIds.value.has(privateUserId) : false,
      privateUserId,
      isArchived: inArchive,
      inMainList: inMain,
      inArchiveList: inArchive,
      isMarkedAsUnread: !!c.is_marked_as_unread,
      canBeDeletedForAllUsers: !!c.can_be_deleted_for_all_users,
      isForum: !!c.view_as_topics,
      isChannel,
      supergroupId,
      canSendMessages: c.permissions?.can_send_basic_messages !== false,
      isMuted: (c.notification_settings?.mute_for || 0) > 0,
      lastReadOutboxMessageId: c.last_read_outbox_message_id || 0,
      photoFileId: small?.id,
      isDirectoryOnly: directoryOnly || !!chats.value[id]?.isDirectoryOnly,
      ...lastMessageInfo(c.last_message?.content),
      lastMessageDate: c.last_message?.date || undefined,
      lastMessageId: c.last_message?.id || undefined,
      lastMessageOutgoing:
        typeof c.last_message?.is_outgoing === 'boolean' ? c.last_message.is_outgoing : undefined,
    }
    if (small) {
      // Remember the photo file, but decode it lazily when the row scrolls
      // into view. Decoding ~150 avatars during startup blocked the chat list.
      chatAvatarFiles.set(id, small)
    }
    if (c.notification_settings) chatNotifSettings.set(id, c.notification_settings)
  }

  function ensureChatAvatar(chatId: number) {
    const chat = chats.value[chatId]
    if (!chat || chat.avatarUrl) return
    const file = chatAvatarFiles.get(chatId)
    if (file) ensureAvatar(chatId, file)
  }

  function applyUser(usr: any) {
    if (!usr?.id) return
    const name = userDisplayName(usr)
    if (users.value[usr.id] !== name) users.value[usr.id] = name
    if (usr.type?.['@type'] === 'userTypeBot' && !botUserIds.value.has(usr.id)) {
      botUserIds.value.add(usr.id)
      // Chats may have arrived before the user type was known.
      for (const chat of Object.values(chats.value)) {
        if (chat.privateUserId === usr.id) chat.isBot = true
      }
    }
    const status = formatUserStatus(usr.status)
    if (userStatuses.value[usr.id] !== status) userStatuses.value[usr.id] = status

    const small = usr.profile_photo?.small ?? usr.photo?.small
    const existing = profiles.value[usr.id]
    // Startup sends ~160 users at once. Writing a full profile object for every
    // one of them caused a storm of reactive updates; only keep profiles that
    // are actually displayed or already cached.
    const profileWanted =
      !!existing || profileUserId.value === usr.id || giftSenderUsers.has(usr.id)
    if (profileWanted) {
      const activeUsernames: string[] = Array.isArray(usr.usernames?.active_usernames)
        ? usr.usernames.active_usernames.filter((u: any) => typeof u === 'string' && u.length > 0)
        : []
      const editableUsername =
        typeof usr.usernames?.editable_username === 'string'
          ? usr.usernames.editable_username.toLowerCase()
          : ''
      const collectibleUsernames = activeUsernames.filter(
        (u) => u.toLowerCase() !== editableUsername
      )
      profiles.value[usr.id] = {
        ...existing,
        id: usr.id,
        name,
        firstName: usr.first_name || '',
        lastName: usr.last_name || '',
        username: activeUsernames[0] || usr.username || undefined,
        activeUsernames: activeUsernames.length ? activeUsernames : existing?.activeUsernames,
        collectibleUsernames: collectibleUsernames.length
          ? collectibleUsernames
          : existing?.collectibleUsernames,
        phone: usr.phone_number ? `+${usr.phone_number}` : existing?.phone,
        isBot: usr.type?.['@type'] === 'userTypeBot',
        isPremium: !!usr.is_premium,
        isSupport: !!usr.is_support,
        isContact: !!usr.is_contact,
        isMutualContact: !!usr.is_mutual_contact,
        photoFileId: small?.id ?? existing?.photoFileId,
      }
      if (profileUserId.value === usr.id && collectibleUsernames.length > 0) {
        loadCollectibleUsernames(collectibleUsernames)
      }
    }
    // Avatars are also shown without a profile: forwards, gift senders and the
    // account owner in the sidebar.
    const avatarWanted =
      profileWanted ||
      forwardUserIds.has(usr.id) ||
      giftSenderUsers.has(usr.id) ||
      me.value?.id === usr.id
    if (avatarWanted && small && !userAvatars.value[usr.id] && !existing?.avatarUrl) {
      ensureUserAvatar(usr.id, small)
    }

    if (profileUserId.value === usr.id) finishProfileLoading()
  }

  function applyUserFullInfo(userId: number, full: any) {
    if (!userId || !full) return
    const existing = profiles.value[userId]
    // Full info is emitted for many users; keep it only for opened profiles.
    if (!existing && profileUserId.value !== userId) return
    profiles.value[userId] = {
      ...existing,
      id: userId,
      name: existing?.name || users.value[userId] || 'Пользователь',
      bio: full.bio?.text || existing?.bio || '',
      birthdate: formatBirthdate(full.birthdate) || existing?.birthdate,
      commonChats: full.group_in_common_count ?? existing?.commonChats,
      giftCount: full.gift_count ?? existing?.giftCount,
      canBeCalled: full.can_be_called ?? existing?.canBeCalled,
    }
    const photo = full.personal_photo?.small ?? full.photo?.small ?? full.public_photo?.small
    if (photo?.id) {
      profiles.value[userId].photoFileId = photo.id
      ensureUserAvatar(userId, photo)
    }
    if (profileUserId.value === userId) finishProfileLoading()
  }

  return {
    applyChatPositions,
    refreshChatListState,
    applyChat,
    ensureChatAvatar,
    applyUser,
    applyUserFullInfo,
  }
}
