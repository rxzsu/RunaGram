export interface ShortcutOptions {
  ctrl?: boolean
  shift?: boolean
  alt?: boolean
}

// Cross-platform key matcher: Wails runs on Windows/macOS/Linux, so Ctrl and
// Cmd are interchangeable. Matching is explicit about modifiers to avoid
// stealing plain keystrokes from inputs.
export function isShortcut(
  e: Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'metaKey' | 'shiftKey' | 'altKey'>,
  key: string,
  options: ShortcutOptions = {}
): boolean {
  if (e.key.toLowerCase() !== key.toLowerCase()) return false
  if (options.ctrl === undefined) {
    if (e.ctrlKey || e.metaKey) return false
  } else if (options.ctrl !== (e.ctrlKey || e.metaKey)) return false
  if ((options.shift ?? false) !== e.shiftKey) return false
  if ((options.alt ?? false) !== e.altKey) return false
  return true
}
