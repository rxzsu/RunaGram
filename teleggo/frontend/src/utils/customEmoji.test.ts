import { afterAll, beforeAll, beforeEach, describe, expect, mock, test } from 'bun:test'
import { deflate } from 'pako'

const animations: any[] = []
const fetchCalls: string[] = []
const failingUrls = new Set<string>()
const tgsPayloads = new Map<string, string>()

mock.module('lottie-web/build/player/lottie_light', () => ({
  default: {
    loadAnimation: (options: any) => {
      const anim = {
        options,
        playCalls: 0,
        pauseCalls: 0,
        destroyCalls: 0,
        play() {
          this.playCalls += 1
        },
        pause() {
          this.pauseCalls += 1
        },
        destroy() {
          this.destroyCalls += 1
        },
      }
      animations.push(anim)
      return anim
    },
  },
}))

const originalFetch = (globalThis as any).fetch

beforeAll(() => {
  ;(globalThis as any).fetch = async (url: string) => {
    fetchCalls.push(url)
    if (failingUrls.has(url)) throw new Error('404')
    const json = tgsPayloads.get(url) ?? '{"v":"5.5.0"}'
    const compressed = deflate(json)
    return {
      arrayBuffer: async () =>
        compressed.buffer.slice(compressed.byteOffset, compressed.byteOffset + compressed.byteLength),
    }
  }
})

afterAll(() => {
  ;(globalThis as any).fetch = originalFetch
})

import { destroyTgsEmojis, hydrateTgsEmojis } from './customEmoji'

function makeEl(src: string | undefined) {
  const el: any = {
    dataset: src === undefined ? {} : { tgsSrc: src },
    isConnected: true,
    textContent: '😀',
  }
  return el
}

function makeRoot(elements: any[]) {
  return { querySelectorAll: () => elements } as unknown as HTMLElement
}

beforeEach(() => {
  animations.length = 0
  fetchCalls.length = 0
  failingUrls.clear()
  tgsPayloads.clear()
})

describe('customEmoji TGS hydration', () => {
  test('hydrates a TGS placeholder with lottie and inflates the payload', async () => {
    const src = '/tdmedia/?path=a.tgs'
    tgsPayloads.set(src, '{"v":"5.7.4","layers":[]}')
    const el = makeEl(src)
    await hydrateTgsEmojis(makeRoot([el]))

    expect(fetchCalls).toEqual([src])
    expect(el.textContent).toBe('')
    expect(el.dataset.tgsMounted).toBe('1')
    expect(animations).toHaveLength(1)
    expect(animations[0].options).toMatchObject({
      container: el,
      renderer: 'canvas',
      loop: true,
      autoplay: true,
      animationData: { v: '5.7.4', layers: [] },
    })
  })

  test('ignores null roots, missing sources and already mounted elements', async () => {
    await hydrateTgsEmojis(null)
    await hydrateTgsEmojis(undefined)
    const noSrc = makeEl(undefined)
    const mounted = makeEl('/tdmedia/?path=b.tgs')
    mounted.dataset.tgsMounted = '1'
    await hydrateTgsEmojis(makeRoot([noSrc, mounted]))
    expect(fetchCalls).toEqual([])
    expect(animations).toEqual([])
  })

  test('caches inflated animation data per source across hydrations', async () => {
    const src = '/tdmedia/?path=cached.tgs'
    const first = makeEl(src)
    const second = makeEl(src)
    await hydrateTgsEmojis(makeRoot([first]))
    await hydrateTgsEmojis(makeRoot([second]))

    expect(fetchCalls).toEqual([src])
    expect(animations).toHaveLength(2)
    expect(animations[1].options.animationData).toBe(animations[0].options.animationData)
  })

  test('falls back to the plain glyph when fetching fails and can retry later', async () => {
    const src = '/tdmedia/?path=broken.tgs'
    failingUrls.add(src)
    const el = makeEl(src)
    await hydrateTgsEmojis(makeRoot([el]))

    expect(el.textContent).toBe('😀')
    expect(el.dataset.tgsMounted).toBe('')
    expect(animations).toEqual([])

    failingUrls.delete(src)
    await hydrateTgsEmojis(makeRoot([el]))
    expect(el.dataset.tgsMounted).toBe('1')
    expect(animations).toHaveLength(1)
  })

  test('skips mounting when the element was detached while loading', async () => {
    const src = '/tdmedia/?path=detached.tgs'
    const el = makeEl(src)
    const root = makeRoot([el])
    const pending = hydrateTgsEmojis(root)
    el.isConnected = false
    await pending
    expect(animations).toEqual([])
    expect(el.textContent).toBe('😀')
  })

  test('destroyTgsEmojis destroys mounted animations and tolerates missing roots', () => {
    destroyTgsEmojis(null)
    destroyTgsEmojis(undefined)
    const el = makeEl('/tdmedia/?path=destroy.tgs')
    const root = makeRoot([el])
    return hydrateTgsEmojis(root).then(() => {
      expect(animations).toHaveLength(1)
      destroyTgsEmojis(root)
      expect(animations[0].destroyCalls).toBe(1)
      // Destroying again is a no-op.
      destroyTgsEmojis(root)
      expect(animations[0].destroyCalls).toBe(1)
    })
  })
})
