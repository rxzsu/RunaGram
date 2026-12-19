// Shared budget for Lottie animations (inline TGS emoji, gift stickers, ...).
// Each lottie-web instance keeps an SVG tree and a rAF-driven renderer alive,
// so a long post full of animated emoji could otherwise spawn dozens of them
// and burn CPU on every frame. Callers acquire a slot before mounting and
// release it when the animation is destroyed or scrolled out of view.

export const MAX_LOTTIE_ANIMATIONS = 24

let active = 0
const waiters: Array<() => void> = []

// Resolves with an idempotent release function once a slot is available.
export function acquireLottieSlot(): Promise<() => void> {
  return new Promise((resolve) => {
    const grant = () => {
      active += 1
      let released = false
      resolve(() => {
        if (released) return
        released = true
        active -= 1
        const next = waiters.shift()
        if (next) next()
      })
    }
    if (active < MAX_LOTTIE_ANIMATIONS) grant()
    else waiters.push(grant)
  })
}

export function activeLottieAnimations(): number {
  return active
}
