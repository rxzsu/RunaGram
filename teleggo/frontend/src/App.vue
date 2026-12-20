<script setup lang="ts">
import { onMounted } from 'vue'
import { useTelegramStore } from './stores/telegram'
import TitleBar from './components/TitleBar.vue'
import AuthView from './components/AuthView.vue'
import ChatSidebar from './components/ChatSidebar.vue'
import ChatView from './components/ChatView.vue'
import GlobalSearchPanel from './components/GlobalSearchPanel.vue'

const tg = useTelegramStore()

onMounted(() => {
  void tg.init()
})
</script>

<template>
  <div class="relative flex h-screen w-screen flex-col overflow-hidden bg-[#0b0b0d] text-[#f5f5f7]">
    <TitleBar />

    <div
      v-if="tg.lastError"
      class="pointer-events-none fixed left-1/2 top-14 z-40 -translate-x-1/2 rounded-full border border-rose-500/30 bg-rose-500/20 px-4 py-1.5 text-xs text-rose-100 backdrop-blur-md"
    >
      {{ tg.lastError }}
    </div>

    <main class="relative z-10 flex flex-1 overflow-hidden">
      <!-- Signed in: render the real UI immediately, no exit animation wait -->
      <template v-if="tg.authState === 'ready'">
        <ChatSidebar />
        <ChatView />
        <GlobalSearchPanel v-if="tg.globalSearchOpen" />
      </template>

      <template v-else-if="tg.authState === 'missing_credentials'">
        <div class="flex flex-1 items-center justify-center p-6">
          <div class="ios-glass w-full max-w-md rounded-3xl border border-white/12 p-7 text-center shadow-2xl">
            <h2 class="text-xl font-semibold tracking-tight">Нужны API-ключи</h2>
            <p class="mt-2 text-sm text-white/65">
              Открой <code class="rounded bg-white/10 px-1.5 py-0.5 text-sky-300">teleggo/tdlib.config.json</code>, вставь свои
              <code class="text-white/90">api_id</code> и <code class="text-white/90">api_hash</code>, и перезапусти приложение.
            </p>
          </div>
        </div>
      </template>

      <!-- Booting: TDLib is already loading in parallel; show the shell at once -->
      <template v-else-if="tg.authState === 'uninitialized'">
        <aside class="sidebar-canvas flex w-[300px] shrink-0 flex-col border-r border-white/[0.05] p-3">
          <div class="mb-2.5 flex items-center gap-2">
            <div class="h-9 flex-1 rounded-full bg-white/[0.05]" />
            <div class="h-9 w-9 rounded-full bg-white/[0.05]" />
          </div>
          <div class="mb-2.5 h-8 rounded-full bg-white/[0.04]" />
          <div class="flex-1 space-y-1">
            <div v-for="i in 8" :key="i" class="flex items-center gap-3 px-2.5 py-2">
              <div class="h-11 w-11 shrink-0 animate-pulse rounded-full bg-white/[0.06]" />
              <div class="flex-1 space-y-2">
                <div class="h-3 w-1/2 animate-pulse rounded-full bg-white/[0.06]" />
                <div class="h-2.5 w-3/4 animate-pulse rounded-full bg-white/[0.04]" />
              </div>
            </div>
          </div>
        </aside>
        <section class="chat-canvas flex flex-1 items-center justify-center">
          <div class="flex items-center gap-2.5 text-xs text-white/35">
            <span class="h-3.5 w-3.5 animate-spin rounded-full border-2 border-white/15 border-t-white/60" />
            Загрузка чатов…
          </div>
        </section>
      </template>

      <AuthView v-else />
    </main>
  </div>
</template>
