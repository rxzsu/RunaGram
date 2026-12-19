import { describe, expect, test } from 'bun:test'
import { acquireLottieSlot, activeLottieAnimations, MAX_LOTTIE_ANIMATIONS } from './lottiePool'

// Other test files may leave animations mounted in the shared module instance,
// so the tests fill the pool up to the limit and compare relative counts.
async function fillPool(): Promise<{ releases: Array<() => void>; leftover: number }> {
  const releases: Array<() => void> = []
  while (activeLottieAnimations() < MAX_LOTTIE_ANIMATIONS) {
    releases.push(await acquireLottieSlot())
  }
  return { releases, leftover: activeLottieAnimations() - releases.length }
}

describe('lottiePool', () => {
  test('grants up to the limit and queues the rest until a slot is released', async () => {
    const { releases, leftover } = await fillPool()
    expect(activeLottieAnimations()).toBe(MAX_LOTTIE_ANIMATIONS)

    let queuedGranted = false
    const pending = acquireLottieSlot().then((release) => {
      queuedGranted = true
      return release
    })
    // Let microtasks run: the queue must still be waiting for a free slot.
    await Promise.resolve()
    expect(queuedGranted).toBe(false)

    releases.shift()!()
    const nextRelease = await pending
    expect(queuedGranted).toBe(true)
    expect(activeLottieAnimations()).toBe(MAX_LOTTIE_ANIMATIONS)

    // Releasing twice must not free two slots.
    nextRelease()
    nextRelease()
    expect(activeLottieAnimations()).toBe(MAX_LOTTIE_ANIMATIONS - 1)

    for (const release of releases) release()
    expect(activeLottieAnimations()).toBe(leftover)
  })

  test('serves queued callers in FIFO order', async () => {
    const { releases, leftover } = await fillPool()
    const order: number[] = []
    const first = acquireLottieSlot().then((release) => {
      order.push(1)
      return release
    })
    const second = acquireLottieSlot().then((release) => {
      order.push(2)
      return release
    })
    releases.shift()!()
    const r1 = await first
    releases.shift()!()
    const r2 = await second
    expect(order).toEqual([1, 2])
    r1()
    r2()
    for (const release of releases) release()
    expect(activeLottieAnimations()).toBe(leftover)
  })
})
