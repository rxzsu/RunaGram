<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import lottie, { type AnimationItem } from 'lottie-web/build/player/lottie_light'
import { inflate } from 'pako'
import { acquireLottieSlot } from '../utils/lottiePool'

const MAX_CACHE = 32
const tgsCache = new Map<string, string>()

const props = defineProps<{
  src: string
  loop?: boolean
  fallbackSrc?: string
  emoji?: string
}>()

const container = ref<HTMLElement | null>(null)
const failed = ref(false)
let anim: AnimationItem | null = null
let releaseSlot: (() => void) | null = null
let loadSeq = 0
let isVisible = true
let observer: IntersectionObserver | null = null

function destroyAnimation() {
  if (anim) {
    anim.destroy()
    anim = null
  }
  if (releaseSlot) {
    releaseSlot()
    releaseSlot = null
  }
}

function syncPlayback() {
  if (!anim) return
  const shouldPlay = isVisible && (typeof document === 'undefined' || !document.hidden)
  if (shouldPlay) anim.play()
  else anim.pause()
}

function handleVisibilityChange() {
  syncPlayback()
}

async function getAnimationJson(src: string): Promise<string> {
  const cached = tgsCache.get(src)
  if (cached) {
    // Refresh LRU order
    tgsCache.delete(src)
    tgsCache.set(src, cached)
    return cached
  }
  const res = await fetch(src)
  const buf = new Uint8Array(await res.arrayBuffer())
  const jsonStr = new TextDecoder().decode(inflate(buf))
  if (tgsCache.size >= MAX_CACHE) {
    const oldest = tgsCache.keys().next().value
    if (oldest) tgsCache.delete(oldest)
  }
  tgsCache.set(src, jsonStr)
  return jsonStr
}

async function loadAnimation() {
  const seq = ++loadSeq
  failed.value = false
  if (!container.value || !props.src) return
  destroyAnimation()
  try {
    const jsonStr = await getAnimationJson(props.src)
    if (seq !== loadSeq || !container.value) return
    const animationData = JSON.parse(jsonStr)
    // Share the global Lottie budget with inline animated emoji.
    const release = await acquireLottieSlot()
    if (seq !== loadSeq || !container.value) {
      release()
      return
    }
    releaseSlot = release
    const shouldPlay = isVisible && (typeof document === 'undefined' || !document.hidden)
    anim = lottie.loadAnimation({
      container: container.value,
      renderer: 'svg',
      loop: props.loop ?? true,
      autoplay: shouldPlay,
      animationData,
    })
  } catch {
    // Invalid/incomplete TGS or a WebM file passed by mistake: show the
    // static fallback instead of leaving an empty box.
    if (seq === loadSeq) failed.value = true
  }
}

onMounted(() => {
  if (typeof IntersectionObserver !== 'undefined' && container.value) {
    observer = new IntersectionObserver(
      (entries) => {
        const entry = entries[0]
        if (!entry) return
        isVisible = entry.isIntersecting
        syncPlayback()
      },
      { threshold: 0 }
    )
    observer.observe(container.value)
  }
  if (typeof document !== 'undefined') {
    document.addEventListener('visibilitychange', handleVisibilityChange)
  }
  void loadAnimation()
})
watch(() => props.src, loadAnimation)
onBeforeUnmount(() => {
  loadSeq++
  if (observer) {
    observer.disconnect()
    observer = null
  }
  if (typeof document !== 'undefined') {
    document.removeEventListener('visibilitychange', handleVisibilityChange)
  }
  destroyAnimation()
})
</script>

<template>
  <div class="relative h-full w-full">
    <div ref="container" class="h-full w-full" />
    <div v-if="failed" class="absolute inset-0 flex items-center justify-center">
      <img
        v-if="fallbackSrc"
        :src="fallbackSrc"
        alt=""
        class="h-full w-full object-contain drop-shadow"
      />
      <span v-else-if="emoji" class="text-3xl">{{ emoji }}</span>
    </div>
  </div>
</template>
