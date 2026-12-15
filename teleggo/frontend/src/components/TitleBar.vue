<script setup vapor lang="ts">
import { TeleggoService } from '../../bindings/teleggo'
</script>

<template>
  <header class="wails-drag relative z-20 flex h-11 shrink-0 items-center justify-between border-b border-white/6 px-4">
    <div class="flex items-center gap-2">
      <span class="text-[13px] font-medium tracking-tight text-white/80">TelegGo</span>
    </div>

    <div class="wails-no-drag flex items-center gap-1.5">
      <button
        @click="TeleggoService.MinimizeWindow()"
        class="flex h-7 w-7 items-center justify-center rounded-full text-white/60 transition hover:bg-white/10 hover:text-white"
        title="Свернуть"
      >
        <span class="h-[1.5px] w-2.5 bg-current" />
      </button>
      <button
        @click="TeleggoService.ToggleMaximizeWindow()"
        class="flex h-7 w-7 items-center justify-center rounded-full text-white/60 transition hover:bg-white/10 hover:text-white"
        title="Развернуть"
      >
        <span class="h-2.5 w-2.5 rounded-[3px] border-[1.5px] border-current" />
      </button>
      <button
        @click="TeleggoService.CloseWindow()"
        class="flex h-7 w-7 items-center justify-center rounded-full text-white/60 transition hover:bg-rose-500/80 hover:text-white"
        title="Закрыть"
      >
        <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <path d="M18 6L6 18M6 6l12 12" stroke-linecap="round" />
        </svg>
      </button>
    </div>
  </header>
</template>
