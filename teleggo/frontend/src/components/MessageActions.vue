<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import type { MessageItem } from '../stores/telegram'
import { useI18n } from '../utils/i18n'

const { t } = useI18n()

const props = withDefaults(
  defineProps<{
    msg: MessageItem
    outgoing?: boolean
  }>(),
  { outgoing: false }
)

const emit = defineEmits<{
  reply: []
  forward: []
  pin: []
  edit: []
  remove: []
  react: [emoji: string]
}>()

const quickReactions = ['👍', '❤️', '🔥', '😂']
const moreReactions = ['😁', '🤩', '😱', '😢', '🤔', '👏', '🎉', '🙏', '💯', '😍', '👎', '🤝']
const moreReactionsOpen = ref(false)
const open = ref(false)
const triggerRef = ref<HTMLElement | null>(null)
const menuRef = ref<HTMLElement | null>(null)
const menuPos = ref({ top: 0, left: 0 })

function openAt(x: number, y: number) {
  const width = 196
  const height = 286
  const left = Math.max(8, Math.min(window.innerWidth - width - 8, x))
  let top = y
  if (top + height > window.innerHeight - 8) {
    top = Math.max(8, window.innerHeight - height - 8)
  }
  moreReactionsOpen.value = false
  menuPos.value = { top, left }
  open.value = true
}

function toggleMenu(e: MouseEvent) {
  e.stopPropagation()
  if (open.value) {
    open.value = false
    moreReactionsOpen.value = false
    return
  }
  const trigger = triggerRef.value
  if (!trigger) return
  const rect = trigger.getBoundingClientRect()
  const width = 196
  const height = 286
  // Outgoing messages keep the trigger on the left; incoming ones on the right.
  // Anchor the menu to that same side and clamp it inside the window.
  let left = props.outgoing ? rect.left : rect.right - width
  left = Math.max(8, Math.min(window.innerWidth - width - 8, left))
  let top = rect.bottom + 6
  if (top + height > window.innerHeight - 8) {
    top = Math.max(8, rect.top - height - 6)
  }
  moreReactionsOpen.value = false
  menuPos.value = { top, left }
  open.value = true
}

defineExpose({ openAt })

function closeMenu() {
  open.value = false
  moreReactionsOpen.value = false
}

async function copyText() {
  const text = props.msg.text
  closeMenu()
  if (!text) return
  try {
    await navigator.clipboard.writeText(text)
  } catch {
    // ignore clipboard errors
  }
}

function runAction(action: 'reply' | 'forward' | 'pin' | 'edit' | 'remove' | 'react', emoji?: string) {
  open.value = false
  moreReactionsOpen.value = false
  switch (action) {
    case 'react':
      if (emoji) emit('react', emoji)
      break
    case 'reply':
      emit('reply')
      break
    case 'forward':
      emit('forward')
      break
    case 'pin':
      emit('pin')
      break
    case 'edit':
      emit('edit')
      break
    case 'remove':
      emit('remove')
      break
  }
}

function onPointerDown(e: PointerEvent) {
  if (!open.value) return
  const target = e.target as Node | null
  if (target && (menuRef.value?.contains(target) || triggerRef.value?.contains(target))) return
  open.value = false
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === 'Escape') open.value = false
}

onMounted(() => {
  window.addEventListener('pointerdown', onPointerDown, true)
  window.addEventListener('keydown', onKeydown)
  window.addEventListener('scroll', closeMenu, true)
  window.addEventListener('resize', closeMenu)
})

onBeforeUnmount(() => {
  window.removeEventListener('pointerdown', onPointerDown, true)
  window.removeEventListener('keydown', onKeydown)
  window.removeEventListener('scroll', closeMenu, true)
  window.removeEventListener('resize', closeMenu)
})
</script>

<template>
  <button
    ref="triggerRef"
    type="button"
    :class="[
      'absolute top-1.5 z-50 flex h-7 w-7 items-center justify-center rounded-full border border-white/10 bg-[#141418]/95 text-white/55 shadow-md backdrop-blur-md transition duration-150 ease-out hover:border-white/25 hover:bg-[#2b2b31] hover:text-white focus-visible:opacity-100',
      props.outgoing ? '-left-8' : '-right-8',
      open
        ? 'pointer-events-auto scale-100 opacity-100'
        : 'pointer-events-none scale-90 opacity-0 group-hover:pointer-events-auto group-hover:scale-100 group-hover:opacity-100',
    ]"
    title="Действия"
    aria-label="Действия с сообщением"
    @click.stop="toggleMenu"
  >
    <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="currentColor">
      <circle cx="5" cy="12" r="1.6" />
      <circle cx="12" cy="12" r="1.6" />
      <circle cx="19" cy="12" r="1.6" />
    </svg>
  </button>

  <Teleport to="body">
    <div
      v-if="open"
      ref="menuRef"
      :style="{ top: `${menuPos.top}px`, left: `${menuPos.left}px` }"
      data-glass="panel"
      class="glass-island glass-menu fixed z-[90] w-[196px] overflow-hidden rounded-2xl border border-white/10 bg-transparent p-1.5 text-white shadow-2xl"
      @click.stop
    >
      <div class="flex items-center justify-between gap-0.5 px-0.5 pb-1">
        <button
          v-for="em in quickReactions"
          :key="em"
          type="button"
          class="flex h-8 w-8 items-center justify-center rounded-xl text-[16px] leading-none transition hover:scale-110 hover:bg-white/10"
          @click="runAction('react', em)"
        >
          {{ em }}
        </button>
        <button
          type="button"
          class="flex h-7 w-7 items-center justify-center rounded-full bg-white/[0.08] text-xs text-white/70 transition hover:bg-white/[0.15] hover:text-white"
          title="Ещё реакции"
          @click="moreReactionsOpen = !moreReactionsOpen"
        >
          <svg
            :class="['h-3.5 w-3.5 transition-transform', moreReactionsOpen ? 'rotate-180' : '']"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2.2"
          >
            <path d="M6 9l6 6 6-6" stroke-linecap="round" stroke-linejoin="round" />
          </svg>
        </button>
      </div>
      <div v-if="moreReactionsOpen" class="mb-1 grid grid-cols-4 gap-0.5 rounded-xl bg-black/25 p-1">
        <button
          v-for="em in moreReactions"
          :key="em"
          type="button"
          class="flex h-8 w-full items-center justify-center rounded-lg text-[16px] leading-none transition hover:scale-110 hover:bg-white/10"
          @click="runAction('react', em)"
        >
          {{ em }}
        </button>
      </div>
      <div class="my-1 h-px bg-white/[0.08]" />

      <button
        type="button"
        class="flex w-full items-center gap-2.5 rounded-xl px-2.5 py-1.5 text-left text-[12px] text-white/85 transition hover:bg-white/[0.08] hover:text-white"
        @click="runAction('reply')"
      >
        <svg class="h-3.5 w-3.5 shrink-0 text-white/55" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M9 14l-4-4 4-4" />
          <path d="M5 10h9a5 5 0 015 5v2" />
        </svg>
        {{ t('Ответить', 'Reply') }}
      </button>
      <button
        v-if="props.msg.text"
        type="button"
        class="flex w-full items-center gap-2.5 rounded-xl px-2.5 py-1.5 text-left text-[12px] text-white/85 transition hover:bg-white/[0.08] hover:text-white"
        @click="copyText"
      >
        <svg class="h-3.5 w-3.5 shrink-0 text-white/55" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <rect x="9" y="9" width="13" height="13" rx="2" />
          <path d="M5 15H4a2 2 0 01-2-2V4a2 2 0 012-2h9a2 2 0 012 2v1" />
        </svg>
        {{ t('Копировать текст', 'Copy text') }}
      </button>
      <button
        type="button"
        class="flex w-full items-center gap-2.5 rounded-xl px-2.5 py-1.5 text-left text-[12px] text-white/85 transition hover:bg-white/[0.08] hover:text-white"
        @click="runAction('forward')"
      >
        <svg class="h-3.5 w-3.5 shrink-0 text-white/55" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M15 14l4-4-4-4" />
          <path d="M19 10h-9a5 5 0 00-5 5v2" />
        </svg>
        {{ t('Переслать', 'Forward') }}
      </button>
      <button
        type="button"
        class="flex w-full items-center gap-2.5 rounded-xl px-2.5 py-1.5 text-left text-[12px] text-white/85 transition hover:bg-white/[0.08] hover:text-white"
        @click="runAction('pin')"
      >
        <svg class="h-3.5 w-3.5 shrink-0 text-white/55" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M12 17v5" />
          <path d="M9 3h6l-1 6 3 3v2H7v-2l3-3-1-6z" />
        </svg>
        {{ props.msg.isPinned ? t('Открепить', 'Unpin') : t('Закрепить', 'Pin') }}
      </button>
      <button
        v-if="props.msg.isOutgoing"
        type="button"
        class="flex w-full items-center gap-2.5 rounded-xl px-2.5 py-1.5 text-left text-[12px] text-white/85 transition hover:bg-white/[0.08] hover:text-white"
        @click="runAction('edit')"
      >
        <svg class="h-3.5 w-3.5 shrink-0 text-white/55" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M12 20h9" />
          <path d="M16.5 3.5a2.1 2.1 0 013 3L8 18l-4 1 1-4L16.5 3.5z" />
        </svg>
        {{ t('Изменить', 'Edit') }}
      </button>
      <button
        type="button"
        class="flex w-full items-center gap-2.5 rounded-xl px-2.5 py-1.5 text-left text-[12px] text-[#ff6961] transition hover:bg-[#ff453a]/10"
        @click="runAction('remove')"
      >
        <svg class="h-3.5 w-3.5 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M3 6h18" />
          <path d="M8 6V4h8v2" />
          <path d="M19 6l-1 14H6L5 6" />
          <path d="M10 11v5M14 11v5" />
        </svg>
        {{ t('Удалить', 'Delete') }}
      </button>
    </div>
  </Teleport>
</template>
