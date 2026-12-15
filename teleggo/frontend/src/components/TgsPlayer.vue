<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import lottie, { type AnimationItem } from 'lottie-web'
import { inflate } from 'pako'

const props = defineProps<{
  src: string
  loop?: boolean
}>()

const container = ref<HTMLElement | null>(null)
let anim: AnimationItem | null = null

async function loadAnimation() {
  if (!container.value || !props.src) return
  if (anim) {
    anim.destroy()
    anim = null
  }
  try {
    const res = await fetch(props.src)
    const buf = new Uint8Array(await res.arrayBuffer())
    const jsonStr = new TextDecoder().decode(inflate(buf))
    const animationData = JSON.parse(jsonStr)
    if (!container.value) return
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
  if (anim) {
    anim.destroy()
    anim = null
  }
})
</script>

<template>
  <div ref="container" class="h-full w-full" />
</template>
