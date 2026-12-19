<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import lottie, { type AnimationItem } from 'lottie-web/build/player/lottie_light'
import { inflate } from 'pako'

const MAX_CACHE = 32
const tgsCache = new Map<string, string>()

const props = defineProps<{
  src: string
  loop?: boolean
}>()

const container = ref<HTMLElement | null>(null)
let anim: AnimationItem | null = null
let loadSeq = 0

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
  if (!container.value || !props.src) return
  if (anim) {
    anim.destroy()
    anim = null
  }
  try {
    const jsonStr = await getAnimationJson(props.src)
    if (seq !== loadSeq || !container.value) return
    const animationData = JSON.parse(jsonStr)
    anim = lottie.loadAnimation({
      container: container.value,
      renderer: 'canvas',
      loop: props.loop ?? true,
      autoplay: true,
      animationData,
    })
  } catch {
    // ignore invalid/incomplete TGS
  }
}

onMounted(loadAnimation)
watch(() => props.src, loadAnimation)
onBeforeUnmount(() => {
  loadSeq++
  if (anim) {
    anim.destroy()
    anim = null
  }
})
</script>

<template>
  <div ref="container" class="h-full w-full" />
</template>
