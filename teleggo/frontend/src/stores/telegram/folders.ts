import type { Ref } from 'vue'

export interface ChatFolderInfo {
  id: number
  name: string
  icon?: string
  colorId?: number
}

interface FoldersDeps {
  chatFolders: Ref<ChatFolderInfo[]>
  activeFolderId: Ref<number | null>
  activeTab: Ref<string>
}

// TDLib reports folder membership through chat lists (chatListFolder) and
// sends the folder infos in updateChatFolders. This controller keeps the
// membership index out of the main store and exposes a cheap filter predicate.
export function createFoldersController(deps: FoldersDeps) {
  const { chatFolders, activeFolderId, activeTab } = deps
  const members = new Map<number, Set<number>>()

  function folderIdOf(list: any): number | null {
    if (list?.['@type'] !== 'chatListFolder') return null
    const id = Number(list.chat_folder_id)
    return id > 0 ? id : null
  }

  function applyFolderInfos(infos: any[] | undefined) {
    if (!Array.isArray(infos)) return
    chatFolders.value = infos
      .map((f) => ({
        id: Number(f.id) || 0,
        name: f.name?.text || 'Папка',
        icon: f.icon?.['@type'],
        colorId: typeof f.color_id === 'number' ? f.color_id : undefined,
      }))
      .filter((f) => f.id > 0)
  }

  function applyChatLists(chatId: number, lists: any[] | undefined) {
    if (!Array.isArray(lists)) return
    for (const list of lists) {
      const id = folderIdOf(list)
      if (id === null) continue
      let set = members.get(id)
      if (!set) {
        set = new Set()
        members.set(id, set)
      }
      set.add(chatId)
    }
  }

  function setMembership(chatId: number, list: any, added: boolean) {
    const id = folderIdOf(list)
    if (id === null) return
    const set = members.get(id)
    if (added) {
      if (set) set.add(chatId)
      else members.set(id, new Set([chatId]))
    } else {
      set?.delete(chatId)
    }
  }

  function belongs(chatId: number): boolean {
    const id = activeFolderId.value
    if (!id) return true
    return !!members.get(id)?.has(chatId)
  }

  function selectFolder(id: number | null) {
    activeFolderId.value = id
    activeTab.value = id ? 'folder' : 'all'
  }

  function reset() {
    members.clear()
    chatFolders.value = []
    activeFolderId.value = null
  }

  return { applyFolderInfos, applyChatLists, setMembership, belongs, selectFolder, reset }
}
