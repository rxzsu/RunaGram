import type { Ref } from 'vue'
import { TeleggoService } from '../../../bindings/teleggo'

export interface PendingAttachment {
  id: number
  path: string
  name: string
  kind: 'photo' | 'document'
  previewUrl?: string
}

interface AttachmentDeps {
  pendingAttachments: Ref<PendingAttachment[]>
  focusInput: () => void
  notifyError: (message: string) => void
}

const imageExtensions = /\.(png|jpe?g|gif|webp|bmp|heic|avif)$/i

const isImageFile = (file: File) =>
  file.type.startsWith('image/') || imageExtensions.test(file.name)

const isImagePath = (path: string) => imageExtensions.test(path)

// Staging area for files picked from disk, pasted or dropped into the chat.
// Kept separate from ChatView's send/render logic.
export function useAttachments(deps: AttachmentDeps) {
  const { pendingAttachments, focusInput, notifyError } = deps
  let attachmentSeq = 0

  function removeAttachment(id: number) {
    pendingAttachments.value = pendingAttachments.value.filter((a) => a.id !== id)
    focusInput()
  }

  async function stagePath(path: string, name: string, kind: 'photo' | 'document') {
    if (!path || pendingAttachments.value.some((a) => a.path === path)) return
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

  async function stageFile(file: File) {
    try {
      const base64 = await new Promise<string | null>((resolve) => {
        const reader = new FileReader()
        reader.onload = () => resolve((reader.result as string).split(',')[1] ?? null)
        reader.onerror = () => resolve(null)
        reader.readAsDataURL(file)
      })
      if (!base64) return
      const kind = isImageFile(file) ? 'photo' : 'document'
      const name = file.name || (kind === 'photo' ? 'screenshot.png' : 'file.bin')
      const path = await TeleggoService.SaveTempFileBase64(name, base64)
      await stagePath(path, name, kind)
    } catch (e) {
      notifyError(e instanceof Error ? e.message : String(e))
    }
  }

  async function stageClipboardPaths(paths: string[]) {
    for (const path of paths) {
      const name = path.split(/[\\/]/).pop() || 'file'
      await stagePath(path, name, isImagePath(path) ? 'photo' : 'document')
    }
  }

  return { removeAttachment, stagePath, stageFile, stageClipboardPaths }
}
