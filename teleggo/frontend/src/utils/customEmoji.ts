import lottie, { type AnimationItem } from 'lottie-web/build/player/lottie_light'
import { inflate } from 'pako'

const tgsDataCache = new Map<string, any>()
const mountedTgs = new WeakMap<HTMLElement, AnimationItem>()
const visibleTgs = new WeakMap<HTMLElement, boolean>()
const activeElements = new Set<HTMLElement>()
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

function handleGlobalVisibility() {
  for (const el of activeElements) {
    if (!el.isConnected) {
      const anim = mountedTgs.get(el)
      if (anim) {
        anim.destroy()
        mountedTgs.delete(el)
      }
      sharedObserver?.unobserve(el)
      activeElements.delete(el)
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
          syncEmojiPlayback(el)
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

// Lottie animations can't live inside v-html, so TGS emoji placeholders
// (produced by resolveEmojiHtml in utils/richtext.ts) are mounted into their
// elements right after Vue patches the DOM.
export async function hydrateTgsEmojis(root: HTMLElement | null | undefined): Promise<void> {
  if (!root) return
  ensureVisibilityListener()
  const observer = getObserver()
  const nodes = root.querySelectorAll<HTMLElement>('[data-tgs-src]')
  for (const el of Array.from(nodes)) {
    if (el.dataset.tgsMounted === '1') continue
    const src = el.dataset.tgsSrc
    if (!src) continue
    el.dataset.tgsMounted = '1'
    try {
      let data = tgsDataCache.get(src)
      if (!data) {
        const res = await fetch(src)
        const buf = new Uint8Array(await res.arrayBuffer())
        data = JSON.parse(new TextDecoder().decode(inflate(buf)))
        tgsDataCache.set(src, data)
        while (tgsDataCache.size > 80) {
          const oldest = tgsDataCache.keys().next().value
          if (oldest === undefined) break
          tgsDataCache.delete(oldest)
        }
      }
      if (!el.isConnected || mountedTgs.has(el)) continue
      el.textContent = ''
      const shouldPlay = typeof document === 'undefined' || !document.hidden
      const anim = lottie.loadAnimation({
        container: el,
        renderer: 'canvas',
        loop: true,
        autoplay: shouldPlay,
        animationData: data,
      })
      mountedTgs.set(el, anim)
      visibleTgs.set(el, true)
      activeElements.add(el)
      observer?.observe(el)
    } catch {
      // Broken or partial TGS: fall back to the plain emoji character.
      el.dataset.tgsMounted = ''
    }
  }
}

export function destroyTgsEmojis(root: HTMLElement | null | undefined): void {
  if (!root) return
  root.querySelectorAll<HTMLElement>('[data-tgs-src]').forEach((el) => {
    const anim = mountedTgs.get(el)
    if (anim) {
      anim.destroy()
      mountedTgs.delete(el)
    }
    visibleTgs.delete(el)
    activeElements.delete(el)
    sharedObserver?.unobserve(el)
  })
}
