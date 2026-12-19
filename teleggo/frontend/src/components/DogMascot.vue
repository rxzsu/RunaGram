<script setup lang="ts">
// Animated dog mascot used as an alternative to the "@" badge near usernames.
defineProps<{ size?: number }>()
</script>

<template>
  <svg
    viewBox="0 0 120 120"
    class="dog-mascot"
    :style="size ? { width: `${size}px`, height: `${size}px` } : undefined"
    aria-hidden="true"
  >
    <g class="dog-body">
      <path class="dog-tail" d="M32 86 C14 82 10 64 22 56 C26 68 33 73 42 75 Z" fill="#e3a15b" />
      <rect x="42" y="96" width="10" height="15" rx="5" fill="#d9954e" />
      <rect x="68" y="96" width="10" height="15" rx="5" fill="#d9954e" />
      <ellipse cx="60" cy="84" rx="28" ry="20" fill="#e8a961" />
      <ellipse cx="60" cy="92" rx="17" ry="10" fill="#f6d3a4" />
      <rect x="46" y="70" width="28" height="7" rx="3.5" fill="#0a84ff" />
      <circle cx="60" cy="74" r="4" fill="#ffd60a" />
      <path d="M38 44 L44 22 L57 36 Z" fill="#e8a961" />
      <path d="M82 44 L76 22 L63 36 Z" fill="#e8a961" />
      <path d="M42 39 L45 28 L52 35 Z" fill="#f6d3a4" />
      <path d="M78 39 L75 28 L68 35 Z" fill="#f6d3a4" />
      <ellipse cx="60" cy="46" rx="24" ry="21" fill="#edb673" />
      <ellipse cx="60" cy="53" rx="14" ry="11" fill="#f9e0bd" />
      <circle class="dog-eye" cx="50" cy="43" r="3.2" fill="#2a1a0f" />
      <circle class="dog-eye" cx="70" cy="43" r="3.2" fill="#2a1a0f" />
      <ellipse cx="60" cy="51" rx="4.2" ry="3.2" fill="#2a1a0f" />
      <path
        d="M60 54 v4 M60 58 q-5 4 -9 0 M60 58 q5 4 9 0"
        stroke="#2a1a0f"
        stroke-width="1.8"
        fill="none"
        stroke-linecap="round"
      />
    </g>
  </svg>
</template>

<style scoped>
.dog-mascot {
  display: block;
  width: 100%;
  height: 100%;
  overflow: visible;
}
.dog-body {
  animation: dog-bounce 1.5s ease-in-out infinite;
  transform-origin: 60px 110px;
}
.dog-tail {
  animation: dog-wag 0.45s ease-in-out infinite;
  transform-origin: 34px 76px;
}
.dog-eye {
  animation: dog-blink 3.2s infinite;
  transform-origin: center;
}
@keyframes dog-bounce {
  0%, 100% { transform: translateY(0); }
  50% { transform: translateY(-5px); }
}
@keyframes dog-wag {
  0%, 100% { transform: rotate(-10deg); }
  50% { transform: rotate(16deg); }
}
@keyframes dog-blink {
  0%, 92%, 100% { transform: scaleY(1); }
  96% { transform: scaleY(0.1); }
}
</style>
