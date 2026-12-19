import lottie, { type AnimationItem } from 'lottie-web/build/player/lottie_light'
import { inflate } from 'pako'
import { acquireLottieSlot } from './lottiePool'

const tgsDataCache = new Map<string, any>()
const mountedTgs = new WeakMap<HTMLElement, AnimationItem>()
const slotReleases = new WeakMap<HTMLElement, () => void>()
const visibleTgs = new WeakMap<HTMLElement, boolean>()
const activeElements = new Set<HTMLElement>()
const pendingMounts = new WeakSet<HTMLElement>()
let sharedObserver: IntersectionObserver | null = null
let visibilityBound = false

function syncEmojiPlayback(el: HTMLElement) {
  const anim = mountedTgs.get(el)
  if (!anim) return
  const isVisible = visibleTgs.get(el) ?? true
  const shouldPlay = isVisible && (typeof document === 'undefined' || !document.hidden)
  if (shouldPlay) anim.play()
  else anim.pause()
}

// Destroys the Lottie instance and returns its slot to the shared pool. The
// inflated animation data stays in tgsDataCache, so remounting when the
// element scrolls back into view is cheap.
function unmountEmoji(el: HTMLElement) {
  const anim = mountedTgs.get(el)
  if (anim) {
    anim.destroy()
    mountedTgs.delete(el)
  }
  const release = slotReleases.get(el)
  if (release) {
    release()
    slotReleases.delete(el)
  }
  activeElements.delete(el)
  sharedObserver?.unobserve(el)
  if (el.dataset.tgsMounted === '1') el.dataset.tgsMounted = ''
  pendingMounts.delete(el)
}

function handleGlobalVisibility() {
  for (const el of activeElements) {
    if (!el.isConnected) {
      unmountEmoji(el)
      continue
    }
    syncEmojiPlayback(el)
  }
}

function getObserver(): IntersectionObserver | null {
  if (typeof IntersectionObserver === 'undefined') return null
  if (!sharedObserver) {
    sharedObserver = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          const el = entry.target as HTMLElement
          visibleTgs.set(el, entry.isIntersecting)
          if (entry.isIntersecting) {
            // Scrolled back into view: remount from cache if we freed the slot.
            if (!mountedTgs.has(el)) mountCached(el)
            else syncEmojiPlayback(el)
          } else if (mountedTgs.has(el)) {
            // Offscreen animations give their slot to what the user sees now.
            unmountEmoji(el)
          }
        }
      },
      { threshold: 0 }
    )
  }
  return sharedObserver
}

function ensureVisibilityListener() {
  if (visibilityBound || typeof document === 'undefined') return
  visibilityBound = true
  document.addEventListener('visibilitychange', handleGlobalVisibility)
}

async function loadTgsData(src: string): Promise<any> {
  const cached = tgsDataCache.get(src)
  if (cached) return cached
  const res = await fetch(src)
  const buf = new Uint8Array(await res.arrayBuffer())
  const data = JSON.parse(new TextDecoder().decode(inflate(buf)))
  tgsDataCache.set(src, data)
  while (tgsDataCache.size > 80) {
    const oldest = tgsDataCache.keys().next().value
    if (oldest === undefined) break
    tgsDataCache.delete(oldest)
  }
  return data
}

async function mountEmoji(el: HTMLElement, src: string): Promise<void> {
  if (mountedTgs.has(el) || pendingMounts.has(el)) return
  pendingMounts.add(el)
  try {
    const data = await loadTgsData(src)
    if (!el.isConnected) return
    // Observe before waiting for a slot so an element that scrolls away while
    // queued is marked invisible and skipped once its turn comes.
    getObserver()?.observe(el)
    el.dataset.tgsMounted = '1'
    // Waiting for a free slot happens in the background so one queued emoji
    // never blocks hydration of the rest of the message.
    void mountWhenSlotFree(el, data)
  } catch {
    // Broken or partial TGS: fall back to the plain emoji character.
    el.dataset.tgsMounted = ''
  } finally {
    pendingMounts.delete(el)
  }
}

async function mountWhenSlotFree(el: HTMLElement, data: any): Promise<void> {
  const release = await acquireLottieSlot()
  if (
    !el.isConnected ||
    mountedTgs.has(el) ||
    el.dataset.tgsMounted !== '1' ||
    visibleTgs.get(el) === false
  ) {
    release()
    return
  }
  try {
    el.textContent = ''
    const shouldPlay = typeof document === 'undefined' || !document.hidden
    const anim = lottie.loadAnimation({
      container: el,
      renderer: 'svg',
      loop: true,
      autoplay: shouldPlay,
      animationData: data,
    })
    mountedTgs.set(el, anim)
    slotReleases.set(el, release)
    visibleTgs.set(el, true)
    activeElements.add(el)
  } catch {
    release()
    el.dataset.tgsMounted = ''
  }
}

function mountCached(el: HTMLElement) {
  const src = el.dataset.tgsSrc
  if (src) void mountEmoji(el, src)
}

// Lottie animations can't live inside v-html, so TGS emoji placeholders
// (produced by resolveEmojiHtml in utils/richtext.ts) are mounted into their
// elements right after Vue patches the DOM.
export async function hydrateTgsEmojis(root: HTMLElement | null | undefined): Promise<void> {
  if (!root) return
  ensureVisibilityListener()
  const nodes = root.querySelectorAll<HTMLElement>('[data-tgs-src]')
  for (const el of Array.from(nodes)) {
    if (el.dataset.tgsMounted === '1') continue
    const src = el.dataset.tgsSrc
    if (!src) continue
    await mountEmoji(el, src)
  }
}

export function destroyTgsEmojis(root: HTMLElement | null | undefined): void {
  if (!root) return
  root.querySelectorAll<HTMLElement>('[data-tgs-src]').forEach((el) => {
    unmountEmoji(el)
  })
}
