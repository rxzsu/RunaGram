<script setup lang="ts">
import { ref, watch } from 'vue'
import { useTelegramStore } from '../stores/telegram'
import { useSettingsStore } from '../stores/settings'
import { getInitials } from '../utils/format'

const props = defineProps<{ open: boolean }>()
const emit = defineEmits<{ close: [] }>()

const tg = useTelegramStore()
const settings = useSettingsStore()
const activeSection = ref('account')
const devices = ref<MediaDeviceInfo[]>([])
const cacheCleared = ref(false)

const sections = [
  { id: 'account', label: 'Аккаунт' },
  { id: 'chats', label: 'Чаты' },
  { id: 'notifications', label: 'Уведомления' },
  { id: 'privacy', label: 'Приватность' },
  { id: 'battery', label: 'Анимации' },
  { id: 'audio', label: 'Звук и камера' },
  { id: 'advanced', label: 'Данные' },
  { id: 'language', label: 'Язык' },
]

watch(
  () => activeSection.value,
  async (sec) => {
    if (sec === 'privacy') tg.loadActiveSessions()
    if (sec === 'advanced') tg.loadStorageStats()
    if (sec === 'audio' && navigator.mediaDevices?.enumerateDevices) {
      try {
        devices.value = await navigator.mediaDevices.enumerateDevices()
      } catch {
        devices.value = []
      }
    }
  }
)

watch(
  () => props.open,
  (v) => {
    if (v) activeSection.value = 'account'
  }
)

async function clearCache() {
  await tg.clearStorage()
  cacheCleared.value = true
  setTimeout(() => { cacheCleared.value = false }, 2000)
}

function formatBytes(bytes: number | null): string {
  if (bytes === null) return 'Подсчёт…'
  if (bytes < 1024 * 1024) return `${Math.max(1, Math.round(bytes / 1024))} КБ`
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} МБ`
  return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} ГБ`
}
</script>

<template>
  <div
    v-if="open"
    @click="emit('close')"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/65 p-4 backdrop-blur-md"
  >
    <div
      @click.stop
      class="flex h-[470px] w-full max-w-[640px] overflow-hidden rounded-3xl border border-white/12 bg-[#141418]/90 shadow-2xl backdrop-blur-2xl"
    >
      <!-- Left navigation -->
      <div class="flex w-[215px] shrink-0 flex-col border-r border-white/[0.07] bg-white/[0.02] p-3">
        <div
          v-if="tg.me"
          @click="tg.openUserProfile(tg.me.id); emit('close')"
          class="mb-3 flex cursor-pointer items-center gap-2.5 rounded-2xl bg-white/[0.04] p-2.5 transition hover:bg-white/[0.08]"
        >
          <div class="relative shrink-0">
            <img
              v-if="tg.userAvatars[tg.me.id]"
              :src="tg.userAvatars[tg.me.id]"
              :alt="tg.me.name"
              class="h-10 w-10 rounded-full object-cover ring-1 ring-white/15"
            />
            <div
              v-else
              class="flex h-10 w-10 items-center justify-center rounded-full bg-gradient-to-br from-[#0a84ff]/30 to-[#5e5ce6]/30 text-xs font-semibold text-[#64d2ff]"
            >
              {{ getInitials(tg.me.name) }}
            </div>
            <span class="absolute bottom-0 right-0 h-2.5 w-2.5 rounded-full border-2 border-[#141418] bg-[#30d158]" />
          </div>
          <div class="min-w-0 flex-1">
            <div class="truncate text-[13px] font-semibold text-white">{{ tg.me.name }}</div>
            <div class="truncate text-[11px] text-white/45">
              {{ tg.me.username ? `@${tg.me.username}` : (tg.me.phone?.startsWith('+') ? tg.me.phone : `+${tg.me.phone}`) }}
            </div>
          </div>
        </div>

        <nav class="flex-1 space-y-0.5 overflow-y-auto">
          <button
            v-for="item in sections"
            :key="item.id"
            type="button"
            @click="activeSection = item.id"
            :class="[
              'flex w-full items-center gap-2.5 rounded-xl px-3 py-2 text-left text-[13px] transition',
              activeSection === item.id
                ? 'bg-[#0a84ff]/15 font-medium text-[#64d2ff]'
                : 'text-white/70 hover:bg-white/[0.05] hover:text-white',
            ]"
          >
            <svg class="h-4 w-4 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
              <template v-if="item.id === 'account'">
                <circle cx="12" cy="8" r="4" />
                <path d="M4 20c0-4 3.6-7 8-7s8 3 8 7" />
              </template>
              <template v-else-if="item.id === 'chats'">
                <path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z" />
              </template>
              <template v-else-if="item.id === 'notifications'">
                <path d="M18 8a6 6 0 0 0-12 0c0 7-3 9-3 9h18s-3-2-3-9" />
                <path d="M13.73 21a2 2 0 0 1-3.46 0" />
              </template>
              <template v-else-if="item.id === 'privacy'">
                <rect x="4" y="11" width="16" height="10" rx="2" />
                <path d="M8 11V7a4 4 0 0 1 8 0v4" />
              </template>
              <template v-else-if="item.id === 'battery'">
                <rect x="2" y="7" width="16" height="10" rx="2" />
                <path d="M22 11v2" />
                <path d="M10 10l-2 2h3l-2 2" />
              </template>
              <template v-else-if="item.id === 'audio'">
                <polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5" />
                <path d="M15.54 8.46a5 5 0 0 1 0 7.07" />
              </template>
              <template v-else-if="item.id === 'advanced'">
                <path d="M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3M1 14h6M9 8h6M17 16h6" />
              </template>
              <template v-else-if="item.id === 'language'">
                <circle cx="12" cy="12" r="9" />
                <path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18" />
              </template>
            </svg>
            <span class="truncate">{{ item.label }}</span>
          </button>
        </nav>
      </div>

      <!-- Right content -->
      <div class="flex flex-1 flex-col overflow-hidden">
        <div class="flex items-center justify-between border-b border-white/[0.07] px-5 py-3.5">
          <h2 class="text-sm font-semibold text-white">
            {{ sections.find((s) => s.id === activeSection)?.label }}
          </h2>
          <button
            type="button"
            @click="emit('close')"
            class="flex h-7 w-7 items-center justify-center rounded-full text-white/45 transition hover:bg-white/10 hover:text-white"
          >
            ✕
          </button>
        </div>

        <div class="flex-1 space-y-4 overflow-y-auto p-5 text-[13px] text-white/85">
          <template v-if="activeSection === 'account'">
            <div v-if="tg.me" class="divide-y divide-white/[0.06] rounded-2xl border border-white/[0.06] bg-white/[0.03]">
              <div class="flex items-center justify-between px-4 py-3">
                <span class="text-white/50">Имя</span>
                <span class="font-medium text-white">{{ tg.me.name }}</span>
              </div>
              <div v-if="tg.me.username" class="flex items-center justify-between px-4 py-3">
                <span class="text-white/50">Username</span>
                <span class="text-[#64d2ff]">@{{ tg.me.username }}</span>
              </div>
              <div v-if="tg.me.phone" class="flex items-center justify-between px-4 py-3">
                <span class="text-white/50">Телефон</span>
                <span>{{ tg.me.phone.startsWith('+') ? tg.me.phone : `+${tg.me.phone}` }}</span>
              </div>
            </div>
            <div class="flex gap-2.5">
              <button
                v-if="tg.me"
                type="button"
                @click="tg.openUserProfile(tg.me.id); emit('close')"
                class="flex-1 rounded-2xl bg-white/[0.06] py-2.5 text-xs font-medium text-white transition hover:bg-white/[0.1]"
              >
                Открыть профиль
              </button>
              <button
                type="button"
                @click="emit('close'); tg.logout()"
                class="flex-1 rounded-2xl bg-[#ff453a]/15 py-2.5 text-xs font-medium text-[#ff5b52] transition hover:bg-[#ff453a]/25"
              >
                Выйти
              </button>
            </div>
          </template>

          <template v-else-if="activeSection === 'chats'">
            <div class="rounded-2xl border border-white/[0.06] bg-white/[0.03] p-4">
              <div class="mb-2.5 flex items-center justify-between">
                <span>Размер шрифта</span>
                <span class="font-semibold text-[#0a84ff]">{{ settings.state.messageFontSize }}px</span>
              </div>
              <input
                type="range"
                min="12"
                max="18"
                step="1"
                v-model.number="settings.state.messageFontSize"
                class="w-full accent-[#0a84ff]"
              />
            </div>
            <div class="divide-y divide-white/[0.06] rounded-2xl border border-white/[0.06] bg-white/[0.03]">
              <button
                type="button"
                @click="settings.state.sendOnEnter = !settings.state.sendOnEnter"
                class="flex w-full items-center justify-between px-4 py-3 text-left"
              >
                <span>Отправка по Enter</span>
                <span :class="['flex h-5 w-9 items-center rounded-full p-0.5 transition', settings.state.sendOnEnter ? 'bg-[#0a84ff]' : 'bg-white/15']">
                  <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.sendOnEnter ? 'translate-x-4' : 'translate-x-0']" />
                </span>
              </button>
              <button
                type="button"
                @click="settings.state.autoplayGifs = !settings.state.autoplayGifs"
                class="flex w-full items-center justify-between px-4 py-3 text-left"
              >
                <span>Автовоспроизведение GIF</span>
                <span :class="['flex h-5 w-9 items-center rounded-full p-0.5 transition', settings.state.autoplayGifs ? 'bg-[#0a84ff]' : 'bg-white/15']">
                  <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.autoplayGifs ? 'translate-x-4' : 'translate-x-0']" />
                </span>
              </button>
            </div>
          </template>

          <template v-else-if="activeSection === 'notifications'">
            <div class="divide-y divide-white/[0.06] rounded-2xl border border-white/[0.06] bg-white/[0.03]">
              <button
                type="button"
                @click="settings.state.notificationsEnabled = !settings.state.notificationsEnabled"
                class="flex w-full items-center justify-between px-4 py-3 text-left"
              >
                <span>Уведомления в чатах</span>
                <span :class="['flex h-5 w-9 items-center rounded-full p-0.5 transition', settings.state.notificationsEnabled ? 'bg-[#0a84ff]' : 'bg-white/15']">
                  <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.notificationsEnabled ? 'translate-x-4' : 'translate-x-0']" />
                </span>
              </button>
              <button
                type="button"
                @click="settings.state.soundEnabled = !settings.state.soundEnabled"
                class="flex w-full items-center justify-between px-4 py-3 text-left"
              >
                <span>Звук сообщений</span>
                <span :class="['flex h-5 w-9 items-center rounded-full p-0.5 transition', settings.state.soundEnabled ? 'bg-[#0a84ff]' : 'bg-white/15']">
                  <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.soundEnabled ? 'translate-x-4' : 'translate-x-0']" />
                </span>
              </button>
              <button
                type="button"
                @click="settings.state.badgeEnabled = !settings.state.badgeEnabled"
                class="flex w-full items-center justify-between px-4 py-3 text-left"
              >
                <span>Счётчик непрочитанных</span>
                <span :class="['flex h-5 w-9 items-center rounded-full p-0.5 transition', settings.state.badgeEnabled ? 'bg-[#0a84ff]' : 'bg-white/15']">
                  <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.badgeEnabled ? 'translate-x-4' : 'translate-x-0']" />
                </span>
              </button>
            </div>
          </template>

          <template v-else-if="activeSection === 'privacy'">
            <div class="divide-y divide-white/[0.06] rounded-2xl border border-white/[0.06] bg-white/[0.03]">
              <button
                type="button"
                @click="settings.state.hidePreview = !settings.state.hidePreview"
                class="flex w-full items-center justify-between px-4 py-3 text-left"
              >
                <span>Скрывать текст в уведомлениях</span>
                <span :class="['flex h-5 w-9 items-center rounded-full p-0.5 transition', settings.state.hidePreview ? 'bg-[#0a84ff]' : 'bg-white/15']">
                  <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.hidePreview ? 'translate-x-4' : 'translate-x-0']" />
                </span>
              </button>
            </div>

            <div class="space-y-2">
              <div class="flex items-center justify-between px-1">
                <span class="text-xs font-medium text-white/60">Активные сессии ({{ tg.activeSessions.length }})</span>
                <button
                  v-if="tg.activeSessions.length > 1"
                  type="button"
                  @click="tg.terminateAllOtherSessions()"
                  class="text-[11px] font-medium text-[#ff5b52] hover:underline"
                >
                  Завершить все другие
                </button>
              </div>
              <div class="divide-y divide-white/[0.06] rounded-2xl border border-white/[0.06] bg-white/[0.03]">
                <div v-if="tg.activeSessions.length === 0" class="px-4 py-3 text-xs text-white/45">
                  Загрузка сессий…
                </div>
                <div
                  v-for="s in tg.activeSessions"
                  :key="s.id"
                  class="flex items-center justify-between gap-2 px-4 py-2.5"
                >
                  <div class="min-w-0">
                    <div class="truncate text-xs font-medium text-white">
                      {{ s.device_model || s.application_name || 'Устройство' }}
                      <span v-if="s.is_current" class="ml-1 text-[10px] text-[#30d158]">(текущая)</span>
                    </div>
                    <div class="truncate text-[11px] text-white/45">
                      {{ s.platform }} · {{ s.country || s.ip }}
                    </div>
                  </div>
                  <button
                    v-if="!s.is_current"
                    type="button"
                    @click="tg.terminateSession(String(s.id))"
                    class="shrink-0 rounded-xl bg-[#ff453a]/15 px-2.5 py-1 text-[11px] font-medium text-[#ff5b52] transition hover:bg-[#ff453a]/25"
                  >
                    Кик
                  </button>
                </div>
              </div>
            </div>
          </template>

          <template v-else-if="activeSection === 'battery'">
            <div class="divide-y divide-white/[0.06] rounded-2xl border border-white/[0.06] bg-white/[0.03]">
              <button
                type="button"
                @click="settings.state.animationsEnabled = !settings.state.animationsEnabled"
                class="flex w-full items-center justify-between px-4 py-3 text-left"
              >
                <span>Анимации интерфейса</span>
                <span :class="['flex h-5 w-9 items-center rounded-full p-0.5 transition', settings.state.animationsEnabled ? 'bg-[#0a84ff]' : 'bg-white/15']">
                  <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.animationsEnabled ? 'translate-x-4' : 'translate-x-0']" />
                </span>
              </button>
              <button
                type="button"
                @click="settings.state.blurEnabled = !settings.state.blurEnabled"
                class="flex w-full items-center justify-between px-4 py-3 text-left"
              >
                <span>Размытие (Blur)</span>
                <span :class="['flex h-5 w-9 items-center rounded-full p-0.5 transition', settings.state.blurEnabled ? 'bg-[#0a84ff]' : 'bg-white/15']">
                  <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.blurEnabled ? 'translate-x-4' : 'translate-x-0']" />
                </span>
              </button>
              <button
                type="button"
                @click="settings.state.autoplayVideoNotes = !settings.state.autoplayVideoNotes"
                class="flex w-full items-center justify-between px-4 py-3 text-left"
              >
                <span>Автоплей видео-кружков</span>
                <span :class="['flex h-5 w-9 items-center rounded-full p-0.5 transition', settings.state.autoplayVideoNotes ? 'bg-[#0a84ff]' : 'bg-white/15']">
                  <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.autoplayVideoNotes ? 'translate-x-4' : 'translate-x-0']" />
                </span>
              </button>
            </div>
          </template>

          <template v-else-if="activeSection === 'audio'">
            <div class="divide-y divide-white/[0.06] rounded-2xl border border-white/[0.06] bg-white/[0.03]">
              <div v-if="devices.length === 0" class="px-4 py-3 text-xs text-white/50">
                Устройства не обнаружены
              </div>
              <div v-for="d in devices" :key="d.deviceId + d.kind" class="truncate px-4 py-2.5 text-xs text-white/75">
                {{ d.label || d.kind }}
              </div>
            </div>
          </template>

          <template v-else-if="activeSection === 'advanced'">
            <div class="flex items-center justify-between rounded-2xl border border-white/[0.06] bg-white/[0.03] px-4 py-3">
              <span class="text-white/60">Занято кэшем TDLib</span>
              <span class="font-semibold text-white">{{ formatBytes(tg.storageSizeBytes) }}</span>
            </div>
            <div class="space-y-2.5">
              <button
                type="button"
                @click="clearCache"
                class="w-full rounded-2xl border border-white/[0.06] bg-white/[0.04] py-3 text-xs font-medium text-white transition hover:bg-white/[0.08]"
              >
                {{ cacheCleared ? 'Кэш очищен ✓' : 'Очистить кэш TDLib' }}
              </button>
              <button
                type="button"
                @click="settings.reset()"
                class="w-full rounded-2xl bg-[#ff453a]/12 py-3 text-xs font-medium text-[#ff5b52] transition hover:bg-[#ff453a]/20"
              >
                Сбросить настройки по умолчанию
              </button>
            </div>
          </template>

          <template v-else-if="activeSection === 'language'">
            <div class="divide-y divide-white/[0.06] rounded-2xl border border-white/[0.06] bg-white/[0.03]">
              <button
                type="button"
                @click="settings.state.language = 'ru'"
                class="flex w-full items-center justify-between px-4 py-3 text-left transition hover:bg-white/[0.04]"
              >
                <span>Русский</span>
                <span v-if="settings.state.language === 'ru'" class="text-[#0a84ff]">✓</span>
              </button>
              <button
                type="button"
                @click="settings.state.language = 'en'"
                class="flex w-full items-center justify-between px-4 py-3 text-left transition hover:bg-white/[0.04]"
              >
                <span>English</span>
                <span v-if="settings.state.language === 'en'" class="text-[#0a84ff]">✓</span>
              </button>
            </div>
          </template>
        </div>
      </div>
    </div>
  </div>
</template>
