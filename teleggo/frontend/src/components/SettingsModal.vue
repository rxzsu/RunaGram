<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue'
import { TeleggoService } from '../../bindings/teleggo'
import { useTelegramStore } from '../stores/telegram'
import { useSettingsStore } from '../stores/settings'
import { formatDateLabel, formatTime, getInitials } from '../utils/format'
import DogMascot from './DogMascot.vue'

const props = defineProps<{ open: boolean }>()
const emit = defineEmits<{ close: [] }>()

const tg = useTelegramStore()
const settings = useSettingsStore()
const activeSection = ref('account')
const devices = ref<MediaDeviceInfo[]>([])
const cacheCleared = ref(false)
const copiedField = ref<string | null>(null)
const expandedPrivacyKey = ref<string | null>(null)
const confirmTerminateAll = ref(false)

const proxyForm = reactive({
  type: 'socks5' as 'socks5' | 'http' | 'mtproto',
  server: '',
  port: 1080,
  username: '',
  password: '',
  secret: '',
})
const proxyLoading = ref(false)
const proxySaving = ref(false)
const proxyStatus = ref<{ ok: boolean; text: string } | null>(null)

const isEn = computed(() => settings.state.language === 'en')
const t = (ru: string, en: string) => (isEn.value ? en : ru)

interface SectionItem {
  id: string
  label: string
  badgeBg: string
}

const sections = computed<SectionItem[]>(() => [
  { id: 'account', label: t('Аккаунт', 'Account'), badgeBg: '#0a84ff' },
  { id: 'chats', label: t('Чаты', 'Chats'), badgeBg: '#30d158' },
  { id: 'notifications', label: t('Уведомления', 'Notifications'), badgeBg: '#ff453a' },
  { id: 'privacy', label: t('Приватность', 'Privacy'), badgeBg: '#6e6e78' },
  { id: 'devices', label: t('Устройства', 'Devices'), badgeBg: '#ff9f0a' },
  { id: 'proxy', label: t('Прокси', 'Proxy'), badgeBg: '#00c7be' },
  { id: 'battery', label: t('Анимации', 'Animations'), badgeBg: '#bf5af2' },
  { id: 'audio', label: t('Звук и камера', 'Audio & Camera'), badgeBg: '#5ac8fa' },
  { id: 'advanced', label: t('Данные и память', 'Data & Storage'), badgeBg: '#007aff' },
  { id: 'features', label: t('Фичи', 'Features'), badgeBg: '#ffd60a' },
  { id: 'language', label: t('Язык', 'Language'), badgeBg: '#ff375f' },
])

type PrivacyMode = 'all' | 'contacts' | 'nobody'

interface PrivacyItem {
  key: string
  label: string
  hint: string
}

const privacyGroups = computed<{ title: string; items: PrivacyItem[] }[]>(() => [
  {
    title: t('Кто видит мои данные', 'Who can see my info'),
    items: [
      { key: 'userPrivacySettingShowPhoneNumber', label: t('Номер телефона', 'Phone number'), hint: t('Кто может видеть ваш номер', 'Who can see your number') },
      { key: 'userPrivacySettingShowStatus', label: t('Последняя активность', 'Last seen & online'), hint: t('Кто видит, когда вы были в сети', 'Who can see your online status') },
      { key: 'userPrivacySettingShowProfilePhoto', label: t('Фотографии профиля', 'Profile photos'), hint: t('Кто видит ваши аватары', 'Who can see your avatars') },
      { key: 'userPrivacySettingShowBio', label: t('О себе', 'Bio'), hint: t('Кто видит описание профиля (Bio)', 'Who can see your bio') },
      { key: 'userPrivacySettingShowBirthdate', label: t('День рождения', 'Date of birth'), hint: t('Кто видит дату рождения', 'Who can see your birthdate') },
      { key: 'userPrivacySettingShowLinkInForwardedMessages', label: t('Пересылка сообщений', 'Forwarded messages'), hint: t('Ссылка на аккаунт при пересылке', 'Link to account when forwarding') },
    ],
  },
  {
    title: t('Кто может со мной связываться', 'Who can contact me'),
    items: [
      { key: 'userPrivacySettingAllowCalls', label: t('Звонки', 'Calls'), hint: t('Кто может вам звонить', 'Who can call you') },
      { key: 'userPrivacySettingAllowPeerToPeerCalls', label: t('Звонки (P2P)', 'Peer-to-peer calls'), hint: t('Прямое соединение с собеседником', 'Direct connection during calls') },
      { key: 'userPrivacySettingAllowChatInvites', label: t('Группы и каналы', 'Groups & Channels'), hint: t('Кто может добавлять вас в чаты', 'Who can invite you to chats') },
      { key: 'userPrivacySettingAllowPrivateVoiceAndVideoNoteMessages', label: t('Голосовые и кружки', 'Voice & video notes'), hint: t('Кто может отправлять голосовые', 'Who can send voice messages') },
    ],
  },
])

const privacyOptions = computed<{ value: PrivacyMode; label: string; desc: string }[]>(() => [
  { value: 'all', label: t('Все', 'Everybody'), desc: t('Доступно всем пользователям Telegram', 'Visible to everybody') },
  { value: 'contacts', label: t('Контакты', 'My contacts'), desc: t('Только людям из списка контактов', 'Only people in your contacts') },
  { value: 'nobody', label: t('Никто', 'Nobody'), desc: t('Полностью скрыто ото всех', 'Hidden from everybody') },
])

function privacyLabel(key: string): string {
  const mode = tg.privacyRules[key]
  if (!mode) return tg.privacyLoading ? '…' : '—'
  if (mode === 'all') return t('Все', 'Everybody')
  if (mode === 'contacts') return t('Контакты', 'Contacts')
  return t('Никто', 'Nobody')
}

async function selectPrivacyMode(key: string, mode: PrivacyMode) {
  await tg.setPrivacySetting(key, mode)
  expandedPrivacyKey.value = null
}

async function copyText(field: string, value: string) {
  try {
    await navigator.clipboard.writeText(value)
    copiedField.value = field
    setTimeout(() => {
      if (copiedField.value === field) copiedField.value = null
    }, 1500)
  } catch {
    // ignore clipboard errors
  }
}

async function loadProxy() {
  proxyLoading.value = true
  proxyStatus.value = null
  try {
    const cfg = await TeleggoService.LoadProxySettings()
    if (cfg) {
      const pType = cfg.type === 'http' || cfg.type === 'mtproto' ? cfg.type : 'socks5'
      proxyForm.type = pType
      proxyForm.server = cfg.server || ''
      proxyForm.port = cfg.port || (pType === 'http' ? 8080 : pType === 'mtproto' ? 443 : 1080)
      proxyForm.username = cfg.username || ''
      proxyForm.password = cfg.password || ''
      proxyForm.secret = cfg.secret || ''
    }
  } catch {
    // ignore if no saved proxy
  } finally {
    proxyLoading.value = false
  }
}

async function saveAndApplyProxy() {
  const server = proxyForm.server.trim()
  const port = Number(proxyForm.port) || 0
  if (!server || port <= 0) {
    proxyStatus.value = { ok: false, text: t('Укажи сервер и порт', 'Enter server and port') }
    return
  }
  proxySaving.value = true
  proxyStatus.value = null
  try {
    await TeleggoService.SaveProxySettings({
      type: proxyForm.type,
      server,
      port,
      username: proxyForm.username.trim(),
      password: proxyForm.password,
      secret: proxyForm.secret.trim(),
    })
    await TeleggoService.AddProxy(
      server,
      port,
      proxyForm.type,
      proxyForm.username.trim(),
      proxyForm.password,
      proxyForm.secret.trim()
    )
    proxyStatus.value = { ok: true, text: t('Сохранено и применено ✓', 'Saved and applied ✓') }
  } catch {
    proxyStatus.value = { ok: false, text: t('Не удалось применить прокси', 'Failed to apply proxy') }
  } finally {
    proxySaving.value = false
  }
}

async function confirmTerminateOthers() {
  await tg.terminateAllOtherSessions()
  confirmTerminateAll.value = false
}

watch(
  () => activeSection.value,
  async (sec) => {
    confirmTerminateAll.value = false
    if (sec === 'devices') tg.loadActiveSessions()
    if (sec === 'proxy') void loadProxy()
    if (sec === 'privacy') {
      tg.loadPrivacySettings()
      tg.loadActiveSessions()
      expandedPrivacyKey.value = null
    }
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
    if (v) {
      activeSection.value = 'account'
      expandedPrivacyKey.value = null
      confirmTerminateAll.value = false
      tg.loadActiveSessions()
    }
  }
)

type DeviceOs = 'windows' | 'macos' | 'ios' | 'android' | 'linux' | 'web' | 'other'

interface DeviceMeta {
  os: DeviceOs
  bg: string
  label: string
}

function getSessionDevice(s: any): DeviceMeta {
  const hay = `${s.platform || ''} ${s.device_model || ''} ${s.application_name || ''} ${s.system_version || ''}`.toLowerCase()
  if (/iphone|ipad|\bios\b/.test(hay)) {
    return { os: 'ios', bg: '#32d74b', label: 'iOS' }
  }
  if (/android|pixel|samsung|xiaomi|redmi|poco|oneplus|huawei|honor|realme|oppo|vivo/.test(hay)) {
    return { os: 'android', bg: '#34c759', label: 'Android' }
  }
  if (/windows|\bwin\d*\b|microsoft/.test(hay)) {
    return { os: 'windows', bg: '#00a4ef', label: 'Windows' }
  }
  if (/macos|mac os|darwin|macbook|imac|\bmac\b|os x/.test(hay)) {
    return { os: 'macos', bg: '#5e5ce6', label: 'macOS' }
  }
  if (/linux|ubuntu|fedora|debian|arch|manjaro|nixos|opensuse|mint/.test(hay)) {
    return { os: 'linux', bg: '#f5a623', label: 'Linux' }
  }
  if (/\bweb\b|chrome|firefox|safari|edge|opera|browser/.test(hay)) {
    return { os: 'web', bg: '#5ac8fa', label: 'Web' }
  }
  return { os: 'other', bg: '#8e8e93', label: t('Устройство', 'Device') }
}

function formatSessionActivity(s: any): string {
  if (s.is_current) return t('в сети', 'online')
  const ts = s.last_active_date
  if (!ts) return t('недавно', 'recently')
  const dateLabel = formatDateLabel(ts)
  const timeLabel = formatTime(ts)
  if (!dateLabel) return timeLabel || t('недавно', 'recently')
  return timeLabel ? `${dateLabel.toLowerCase()}, ${timeLabel}` : dateLabel.toLowerCase()
}

const currentSession = computed(() => tg.activeSessions.find((s: any) => s.is_current) || null)
const otherSessions = computed(() => tg.activeSessions.filter((s: any) => !s.is_current))

const groupedMediaDevices = computed(() => {
  const mics = devices.value.filter((d) => d.kind === 'audioinput')
  const speakers = devices.value.filter((d) => d.kind === 'audiooutput')
  const cams = devices.value.filter((d) => d.kind === 'videoinput')
  return [
    { id: 'mic', title: t('Микрофон', 'Microphone'), items: mics },
    { id: 'speaker', title: t('Динамики', 'Speakers'), items: speakers },
    { id: 'cam', title: t('Камера', 'Camera'), items: cams },
  ].filter((g) => g.items.length > 0)
})

const storagePercent = computed(() => {
  if (!tg.storageSizeBytes) return 2
  const gb = tg.storageSizeBytes / (1024 * 1024 * 1024)
  return Math.min(100, Math.max(4, Math.round((gb / 2) * 100)))
})

async function clearCache() {
  await tg.clearStorage()
  cacheCleared.value = true
  setTimeout(() => { cacheCleared.value = false }, 2000)
}

async function toggleNotifications() {
  const next = !settings.state.notificationsEnabled
  if (next && typeof Notification !== 'undefined' && Notification.permission === 'default') {
    try {
      await Notification.requestPermission()
    } catch {
      // WebView may reject the request; the toggle still saves the preference.
    }
  }
  settings.state.notificationsEnabled = next
}

function formatBytes(bytes: number | null): string {
  if (bytes === null) return t('Подсчёт…', 'Calculating…')
  if (bytes < 1024 * 1024) return `${Math.max(1, Math.round(bytes / 1024))} ${t('КБ', 'KB')}`
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} ${t('МБ', 'MB')}`
  return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} ${t('ГБ', 'GB')}`
}
</script>

<template>
  <div
    v-if="open"
    @click="emit('close')"
    data-ui-modal
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/65 p-4 backdrop-blur-md"
  >
    <div
      @click.stop
      data-glass="panel"
      class="glass-island glass-menu flex h-[580px] w-full max-w-[720px] overflow-hidden rounded-[28px] border border-white/12 bg-transparent shadow-2xl"
    >
      <!-- Left navigation (Telegram iOS / macOS style) -->
      <div class="flex w-[232px] shrink-0 flex-col border-r border-white/[0.08] bg-white/[0.02] p-3">
        <div
          v-if="tg.me"
          @click="tg.openUserProfile(tg.me.id); emit('close')"
          class="mb-3 flex cursor-pointer items-center gap-2.5 rounded-2xl border border-white/[0.05] bg-white/[0.045] p-2.5 transition hover:border-white/[0.1] hover:bg-white/[0.08]"
        >
          <div class="relative shrink-0">
            <img
              v-if="tg.userAvatars[tg.me.id]"
              :src="tg.userAvatars[tg.me.id]"
              :alt="tg.me.name"
              class="h-11 w-11 rounded-full object-cover ring-1 ring-white/15"
            />
            <div
              v-else
              class="flex h-11 w-11 items-center justify-center rounded-full bg-gradient-to-br from-[#0a84ff] to-[#5e5ce6] text-xs font-semibold text-white"
            >
              {{ getInitials(tg.me.name) }}
            </div>
            <span class="absolute bottom-0 right-0 h-3 w-3 rounded-full border-2 border-[#141418] bg-[#30d158]" />
          </div>
          <div class="min-w-0 flex-1">
            <div class="truncate text-[13.5px] font-semibold leading-tight text-white">{{ tg.me.name }}</div>
            <div class="mt-0.5 truncate text-[11px] text-white/45">
              {{ tg.me.username ? `@${tg.me.username}` : (tg.me.phone?.startsWith('+') ? tg.me.phone : `+${tg.me.phone}`) }}
            </div>
          </div>
        </div>

        <nav class="flex-1 space-y-0.5 overflow-y-auto pr-0.5">
          <button
            v-for="item in sections"
            :key="item.id"
            type="button"
            @click="activeSection = item.id"
            :class="[
              'flex w-full items-center gap-2.5 rounded-xl px-2.5 py-1.5 text-left text-[13px] transition',
              activeSection === item.id
                ? 'bg-[#0a84ff]/20 font-medium text-white shadow-[inset_0_0_0_1px_rgba(10,132,255,0.28)]'
                : 'text-white/75 hover:bg-white/[0.06] hover:text-white',
            ]"
          >
            <span
              class="flex h-6 w-6 shrink-0 items-center justify-center rounded-[7px] text-white shadow-sm"
              :style="{ backgroundColor: item.badgeBg }"
            >
              <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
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
                <template v-else-if="item.id === 'devices'">
                  <rect x="2" y="4" width="14" height="10" rx="2" />
                  <path d="M6 18h6" />
                  <rect x="17" y="9" width="5" height="9" rx="1.2" />
                </template>
                <template v-else-if="item.id === 'proxy'">
                  <path d="M12 2l8 4v6c0 5-3.5 9-8 10-4.5-1-8-5-8-10V6l8-4z" />
                </template>
                <template v-else-if="item.id === 'privacy'">
                  <rect x="5" y="11" width="14" height="10" rx="2" />
                  <path d="M8 11V7a4 4 0 0 1 8 0v4" />
                </template>
                <template v-else-if="item.id === 'battery'">
                  <path d="M13 2L4 14h6l-1 8 9-12h-6l1-8z" />
                </template>
                <template v-else-if="item.id === 'audio'">
                  <polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5" />
                  <path d="M15.54 8.46a5 5 0 0 1 0 7.07" />
                </template>
                <template v-else-if="item.id === 'advanced'">
                  <ellipse cx="12" cy="5" rx="8" ry="3" />
                  <path d="M4 5v6c0 1.66 3.58 3 8 3s8-1.34 8-3V5" />
                  <path d="M4 11v6c0 1.66 3.58 3 8 3s8-1.34 8-3v-6" />
                </template>
                <template v-else-if="item.id === 'features'">
                  <path d="M12 3l1.8 4.7L18.5 9l-4.7 1.8L12 15.5l-1.8-4.7L5.5 9l4.7-1.3L12 3z" />
                  <circle cx="18.5" cy="17.5" r="2" />
                </template>
                <template v-else-if="item.id === 'language'">
                  <circle cx="12" cy="12" r="9" />
                  <path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18" />
                </template>
              </svg>
            </span>
            <span class="min-w-0 flex-1 truncate">{{ item.label }}</span>
            <span
              v-if="item.id === 'devices' && tg.activeSessions.length > 0"
              class="rounded-full bg-white/[0.1] px-1.5 py-0.5 text-[10px] font-medium tabular-nums text-white/75"
            >
              {{ tg.activeSessions.length }}
            </span>
          </button>
        </nav>

        <div class="mt-2 px-2 text-center text-[10px] text-white/25">
          TelegGo v0.4.0
        </div>
      </div>

      <!-- Right content -->
      <div class="flex flex-1 flex-col overflow-hidden">
        <div class="flex items-center justify-between border-b border-white/[0.08] px-5 py-3.5">
          <div class="flex items-center gap-2.5">
            <span
              class="flex h-6 w-6 items-center justify-center rounded-[7px] text-white"
              :style="{ backgroundColor: sections.find((s) => s.id === activeSection)?.badgeBg }"
            >
              <span class="h-1.5 w-1.5 rounded-full bg-white/90" />
            </span>
            <h2 class="text-[15px] font-semibold tracking-[-0.01em] text-white">
              {{ sections.find((s) => s.id === activeSection)?.label }}
            </h2>
          </div>
          <button
            type="button"
            @click="emit('close')"
            class="flex h-7 w-7 items-center justify-center rounded-full bg-white/[0.06] text-[11px] text-white/55 transition hover:bg-white/[0.14] hover:text-white"
            :title="t('Закрыть (Esc)', 'Close (Esc)')"
          >
            ✕
          </button>
        </div>

        <div class="flex-1 space-y-4 overflow-y-auto p-5 text-[13px] text-white/85">
          <!-- ACCOUNT -->
          <template v-if="activeSection === 'account'">
            <div v-if="tg.me" class="relative overflow-hidden rounded-2xl border border-white/[0.07] bg-gradient-to-br from-[#0a84ff]/14 via-white/[0.03] to-[#5e5ce6]/12 px-4 py-6 text-center">
              <img
                v-if="tg.userAvatars[tg.me.id]"
                :src="tg.userAvatars[tg.me.id]"
                :alt="tg.me.name"
                class="mx-auto h-18 w-18 rounded-full object-cover shadow-lg ring-2 ring-white/20"
              />
              <div
                v-else
                class="mx-auto flex h-18 w-18 items-center justify-center rounded-full bg-gradient-to-br from-[#0a84ff] to-[#5e5ce6] text-xl font-semibold text-white shadow-lg"
              >
                {{ getInitials(tg.me.name) }}
              </div>
              <div class="mt-3 text-[16px] font-semibold tracking-[-0.01em] text-white">{{ tg.me.name }}</div>
              <div class="mt-0.5 text-xs text-white/50">
                {{ tg.me.username ? `@${tg.me.username}` : t('Без username', 'No username') }}
              </div>
            </div>

            <div v-if="tg.me" class="space-y-1.5">
              <div class="px-2 text-[11px] font-medium uppercase tracking-wider text-white/40">{{ t('Профиль', 'Profile') }}</div>
              <div class="divide-y divide-white/[0.06] rounded-2xl border border-white/[0.06] bg-white/[0.03]">
                <div class="flex items-center justify-between px-4 py-2.5">
                  <span class="text-white/50">{{ t('Имя', 'Name') }}</span>
                  <span class="font-medium text-white">{{ tg.me.name }}</span>
                </div>
                <button
                  v-if="tg.me.username"
                  type="button"
                  @click="copyText('username', `@${tg.me.username}`)"
                  class="flex w-full items-center justify-between px-4 py-2.5 text-left transition hover:bg-white/[0.04]"
                >
                  <span class="text-white/50">Username</span>
                  <span class="text-[#64d2ff]">
                    {{ copiedField === 'username' ? t('Скопировано ✓', 'Copied ✓') : `@${tg.me.username}` }}
                  </span>
                </button>
                <button
                  v-if="tg.me.phone"
                  type="button"
                  @click="copyText('phone', tg.me.phone.startsWith('+') ? tg.me.phone : `+${tg.me.phone}`)"
                  class="flex w-full items-center justify-between px-4 py-2.5 text-left transition hover:bg-white/[0.04]"
                >
                  <span class="text-white/50">{{ t('Телефон', 'Phone') }}</span>
                  <span class="tabular-nums text-white/90">
                    {{ copiedField === 'phone' ? t('Скопировано ✓', 'Copied ✓') : (tg.me.phone.startsWith('+') ? tg.me.phone : `+${tg.me.phone}`) }}
                  </span>
                </button>
              </div>
            </div>

            <div class="flex gap-2.5">
              <button
                v-if="tg.me"
                type="button"
                @click="tg.openUserProfile(tg.me.id); emit('close')"
                class="flex-1 rounded-2xl border border-white/[0.06] bg-white/[0.07] py-2.5 text-xs font-medium text-white transition hover:bg-white/[0.12]"
              >
                {{ t('Открыть профиль', 'Open profile') }}
              </button>
              <button
                type="button"
                @click="emit('close'); tg.logout()"
                class="flex-1 rounded-2xl bg-[#ff453a]/15 py-2.5 text-xs font-medium text-[#ff5b52] transition hover:bg-[#ff453a]/25"
              >
                {{ t('Выйти из аккаунта', 'Log out') }}
              </button>
            </div>
          </template>

          <!-- CHATS -->
          <template v-else-if="activeSection === 'chats'">
            <div class="space-y-1.5">
              <div class="px-2 text-[11px] font-medium uppercase tracking-wider text-white/40">{{ t('Предпросмотр', 'Preview') }}</div>
              <div class="rounded-2xl border border-white/[0.06] bg-[#0b0b0f]/80 p-3.5">
                <div class="flex flex-col gap-1.5">
                  <div
                    class="max-w-[78%] self-start rounded-[18px] rounded-bl-[6px] bg-[#1e1e24] px-3 py-1.5 text-white/90"
                    :style="{ fontSize: `${settings.state.messageFontSize}px` }"
                  >
                    {{ t('Как тебе новый блюр в чате?', 'How do you like the new blur?') }}
                    <span class="ml-2 inline-block text-[10px] text-white/35">20:24</span>
                  </div>
                  <div
                    class="max-w-[78%] self-end rounded-[18px] rounded-br-[6px] bg-[#0a84ff] px-3 py-1.5 text-white"
                    :style="{ fontSize: `${settings.state.messageFontSize}px` }"
                  >
                    {{ t('Выглядит как настоящий iOS', 'Looks like real iOS') }}
                    <span class="ml-2 inline-block text-[10px] text-white/70">20:25 ✓✓</span>
                  </div>
                </div>
              </div>
            </div>

            <div class="rounded-2xl border border-white/[0.06] bg-white/[0.03] p-4">
              <div class="mb-2.5 flex items-center justify-between">
                <span>{{ t('Размер шрифта сообщений', 'Message text size') }}</span>
                <span class="font-semibold tabular-nums text-[#0a84ff]">{{ settings.state.messageFontSize }}px</span>
              </div>
              <div data-glass="slider">
                <input
                  type="range"
                  min="12"
                  max="18"
                  step="1"
                  v-model.number="settings.state.messageFontSize"
                  class="w-full accent-[#0a84ff]"
                />
              </div>
              <div class="mt-2.5 flex gap-1.5">
                <button
                  v-for="preset in [
                    { label: t('Мелкий', 'Small'), size: 12 },
                    { label: t('Обычный', 'Default'), size: 14 },
                    { label: t('Крупный', 'Large'), size: 17 },
                  ]"
                  :key="preset.size"
                  type="button"
                  @click="settings.state.messageFontSize = preset.size"
                  :class="[
                    'flex-1 rounded-xl py-1.5 text-[11px] font-medium transition',
                    settings.state.messageFontSize === preset.size
                      ? 'bg-[#0a84ff]/20 text-[#64d2ff]'
                      : 'bg-white/[0.04] text-white/55 hover:bg-white/[0.08] hover:text-white',
                  ]"
                >
                  {{ preset.label }}
                </button>
              </div>
            </div>

            <div class="divide-y divide-white/[0.06] rounded-2xl border border-white/[0.06] bg-white/[0.03]">
              <button
                type="button"
                @click="settings.state.sendOnEnter = !settings.state.sendOnEnter"
                class="flex w-full items-center justify-between px-4 py-3 text-left"
              >
                <span>{{ t('Отправка по Enter', 'Send on Enter') }}</span>
                <span :class="['flex h-5 w-9 items-center rounded-full p-0.5 transition', settings.state.sendOnEnter ? 'bg-[#0a84ff]' : 'bg-white/15']">
                  <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.sendOnEnter ? 'translate-x-4' : 'translate-x-0']" />
                </span>
              </button>
              <button
                type="button"
                @click="settings.state.autoplayGifs = !settings.state.autoplayGifs"
                class="flex w-full items-center justify-between px-4 py-3 text-left"
              >
                <span>{{ t('Автовоспроизведение GIF', 'Autoplay GIFs') }}</span>
                <span :class="['flex h-5 w-9 items-center rounded-full p-0.5 transition', settings.state.autoplayGifs ? 'bg-[#0a84ff]' : 'bg-white/15']">
                  <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.autoplayGifs ? 'translate-x-4' : 'translate-x-0']" />
                </span>
              </button>
              <button
                type="button"
                @click="settings.state.autoplayVideoNotes = !settings.state.autoplayVideoNotes"
                class="flex w-full items-center justify-between px-4 py-3 text-left"
              >
                <span>{{ t('Автоплей видео-кружков', 'Autoplay video notes') }}</span>
                <span :class="['flex h-5 w-9 items-center rounded-full p-0.5 transition', settings.state.autoplayVideoNotes ? 'bg-[#0a84ff]' : 'bg-white/15']">
                  <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.autoplayVideoNotes ? 'translate-x-4' : 'translate-x-0']" />
                </span>
              </button>
            </div>
          </template>

          <!-- NOTIFICATIONS -->
          <template v-else-if="activeSection === 'notifications'">
            <div class="divide-y divide-white/[0.06] rounded-2xl border border-white/[0.06] bg-white/[0.03]">
              <button
                type="button"
                @click="toggleNotifications"
                class="flex w-full items-center justify-between px-4 py-3 text-left"
              >
                <div>
                  <div>{{ t('Уведомления в чатах', 'Chat notifications') }}</div>
                  <div class="text-[11px] text-white/40">{{ t('Системные пуши для новых сообщений', 'System notifications for new messages') }}</div>
                </div>
                <span :class="['flex h-5 w-9 shrink-0 items-center rounded-full p-0.5 transition', settings.state.notificationsEnabled ? 'bg-[#0a84ff]' : 'bg-white/15']">
                  <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.notificationsEnabled ? 'translate-x-4' : 'translate-x-0']" />
                </span>
              </button>
              <button
                type="button"
                @click="settings.state.soundEnabled = !settings.state.soundEnabled"
                class="flex w-full items-center justify-between px-4 py-3 text-left"
              >
                <span>{{ t('Звук сообщений', 'Message sound') }}</span>
                <span :class="['flex h-5 w-9 items-center rounded-full p-0.5 transition', settings.state.soundEnabled ? 'bg-[#0a84ff]' : 'bg-white/15']">
                  <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.soundEnabled ? 'translate-x-4' : 'translate-x-0']" />
                </span>
              </button>
              <button
                type="button"
                @click="settings.state.badgeEnabled = !settings.state.badgeEnabled"
                class="flex w-full items-center justify-between px-4 py-3 text-left"
              >
                <span>{{ t('Счётчик непрочитанных', 'Unread badge counter') }}</span>
                <span :class="['flex h-5 w-9 items-center rounded-full p-0.5 transition', settings.state.badgeEnabled ? 'bg-[#0a84ff]' : 'bg-white/15']">
                  <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.badgeEnabled ? 'translate-x-4' : 'translate-x-0']" />
                </span>
              </button>
              <button
                type="button"
                @click="settings.state.hidePreview = !settings.state.hidePreview"
                class="flex w-full items-center justify-between px-4 py-3 text-left"
              >
                <div>
                  <div>{{ t('Скрывать текст сообщения', 'Hide message preview') }}</div>
                  <div class="text-[11px] text-white/40">{{ t('Показывать «Новое сообщение» вместо текста', 'Show "New message" instead of text') }}</div>
                </div>
                <span :class="['flex h-5 w-9 shrink-0 items-center rounded-full p-0.5 transition', settings.state.hidePreview ? 'bg-[#0a84ff]' : 'bg-white/15']">
                  <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.hidePreview ? 'translate-x-4' : 'translate-x-0']" />
                </span>
              </button>
            </div>
          </template>

          <!-- PRIVACY -->
          <template v-else-if="activeSection === 'privacy'">
            <div v-for="group in privacyGroups" :key="group.title" class="space-y-1.5">
              <div class="px-2 text-[11px] font-medium uppercase tracking-wider text-white/40">
                {{ group.title }}
              </div>
              <div class="divide-y divide-white/[0.06] overflow-hidden rounded-2xl border border-white/[0.06] bg-white/[0.03]">
                <div v-for="item in group.items" :key="item.key">
                  <button
                    type="button"
                    @click="expandedPrivacyKey = expandedPrivacyKey === item.key ? null : item.key"
                    class="flex w-full items-center justify-between gap-3 px-4 py-2.5 text-left transition hover:bg-white/[0.04]"
                  >
                    <div class="min-w-0">
                      <div class="text-[13px] text-white/90">{{ item.label }}</div>
                      <div class="truncate text-[11px] text-white/40">{{ item.hint }}</div>
                    </div>
                    <div class="flex shrink-0 items-center gap-1.5">
                      <span
                        v-if="tg.privacySaving[item.key]"
                        class="h-3 w-3 animate-spin rounded-full border-2 border-white/20 border-t-[#0a84ff]"
                      />
                      <span
                        :class="[
                          'text-[12px] font-medium',
                          tg.privacyRules[item.key] === 'nobody'
                            ? 'text-[#ff9f0a]'
                            : tg.privacyRules[item.key] === 'contacts'
                              ? 'text-[#64d2ff]'
                              : 'text-white/55',
                        ]"
                      >
                        {{ privacyLabel(item.key) }}
                      </span>
                      <svg
                        :class="[
                          'h-3.5 w-3.5 text-white/30 transition-transform',
                          expandedPrivacyKey === item.key ? 'rotate-90' : '',
                        ]"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="2.2"
                      >
                        <path d="M9 6l6 6-6 6" stroke-linecap="round" stroke-linejoin="round" />
                      </svg>
                    </div>
                  </button>

                  <div
                    v-if="expandedPrivacyKey === item.key"
                    class="border-t border-white/[0.05] bg-black/25 px-3 py-2"
                  >
                    <div class="grid grid-cols-3 gap-1.5">
                      <button
                        v-for="opt in privacyOptions"
                        :key="opt.value"
                        type="button"
                        :title="opt.desc"
                        @click="selectPrivacyMode(item.key, opt.value)"
                        :class="[
                          'flex items-center justify-center gap-1.5 rounded-xl px-2.5 py-2 text-[11.5px] font-medium transition',
                          tg.privacyRules[item.key] === opt.value
                            ? 'bg-[#0a84ff] text-white shadow-sm'
                            : 'bg-white/[0.05] text-white/70 hover:bg-white/[0.1] hover:text-white',
                        ]"
                      >
                        <span>{{ opt.label }}</span>
                        <span v-if="tg.privacyRules[item.key] === opt.value" class="text-[10px]">✓</span>
                      </button>
                    </div>
                  </div>
                </div>
              </div>
            </div>

            <div class="space-y-1.5">
              <div class="px-2 text-[11px] font-medium uppercase tracking-wider text-white/40">{{ t('Безопасность', 'Security') }}</div>
              <button
                type="button"
                @click="activeSection = 'devices'"
                class="flex w-full items-center justify-between rounded-2xl border border-white/[0.06] bg-white/[0.03] px-4 py-3 text-left transition hover:bg-white/[0.06]"
              >
                <div class="flex items-center gap-2.5">
                  <span class="flex h-6 w-6 items-center justify-center rounded-[7px] bg-[#ff9f0a] text-white">
                    <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                      <rect x="2" y="4" width="14" height="10" rx="2" />
                      <rect x="17" y="9" width="5" height="9" rx="1.2" />
                    </svg>
                  </span>
                  <span>{{ t('Активные сеансы', 'Active sessions') }}</span>
                </div>
                <span class="text-xs text-white/45">{{ tg.activeSessions.length || '…' }} ›</span>
              </button>
            </div>
          </template>

          <!-- DEVICES (ACTIVE SESSIONS) -->
          <template v-else-if="activeSection === 'devices'">
            <div v-if="tg.activeSessions.length === 0" class="flex items-center justify-center gap-2 rounded-2xl border border-white/[0.06] bg-white/[0.03] px-4 py-6 text-xs text-white/45">
              <span class="h-4 w-4 animate-spin rounded-full border-2 border-white/15 border-t-[#0a84ff]" />
              {{ t('Загрузка сеансов…', 'Loading sessions…') }}
            </div>

            <template v-else>
              <div v-if="currentSession" class="space-y-1.5">
                <div class="px-2 text-[11px] font-medium uppercase tracking-wider text-white/40">{{ t('Это устройство', 'This device') }}</div>
                <div class="overflow-hidden rounded-2xl border border-white/[0.06] bg-white/[0.03]">
                  <div class="flex items-center gap-3 px-4 py-3">
                    <span
                      class="flex h-10 w-10 shrink-0 items-center justify-center rounded-[12px] text-white shadow-sm"
                      :style="{ backgroundColor: getSessionDevice(currentSession).bg }"
                    >
                      <svg v-if="getSessionDevice(currentSession).os === 'windows'" class="h-5 w-5" viewBox="0 0 24 24" fill="currentColor">
                        <path d="M3 5.5l7.4-1v7.1H3V5.5zm8.4-1.2L21 3v8.6h-9.6V4.3zM3 12.6h7.4v7.1L3 18.7v-6.1zm8.4 0H21V21l-9.6-1.3v-7.1z" />
                      </svg>
                      <svg v-else-if="getSessionDevice(currentSession).os === 'macos' || getSessionDevice(currentSession).os === 'ios'" class="h-5 w-5" viewBox="0 0 24 24" fill="currentColor">
                        <path d="M16.36 12.7c0-2.1 1.7-3.1 1.78-3.15-.97-1.42-2.48-1.62-3.01-1.64-1.27-.13-2.5.76-3.15.76-.66 0-1.67-.74-2.75-.72-1.4.02-2.7.82-3.42 2.08-1.47 2.55-.38 6.32 1.04 8.38.7 1.01 1.53 2.14 2.62 2.1 1.06-.04 1.46-.68 2.74-.68 1.27 0 1.64.68 2.75.66 1.14-.02 1.86-1.02 2.55-2.04.81-1.18 1.14-2.32 1.16-2.38-.03-.01-2.29-.88-2.31-3.37zM14.3 6.5c.58-.71.97-1.69.86-2.67-.84.03-1.85.56-2.45 1.26-.53.61-1 1.61-.87 2.56.93.07 1.88-.47 2.46-1.15z" />
                      </svg>
                      <svg v-else-if="getSessionDevice(currentSession).os === 'android'" class="h-5 w-5" viewBox="0 0 24 24" fill="currentColor">
                        <path d="M17.6 9.48l1.43-2.49a.5.5 0 00-.86-.5l-1.46 2.54A7.93 7.93 0 0012 7.5c-1.7 0-3.28.54-4.71 1.53L5.83 6.49a.5.5 0 00-.86.5L6.4 9.48A6.98 6.98 0 004 15v1h16v-1a6.98 6.98 0 00-2.4-5.52zM9 13.2a.9.9 0 110-1.8.9.9 0 010 1.8zm6 0a.9.9 0 110-1.8.9.9 0 010 1.8z" />
                      </svg>
                      <svg v-else-if="getSessionDevice(currentSession).os === 'linux'" class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                        <rect x="3" y="4" width="18" height="16" rx="3" />
                        <path d="M7 9l3 3-3 3M13 15h4" />
                      </svg>
                      <svg v-else-if="getSessionDevice(currentSession).os === 'web'" class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                        <circle cx="12" cy="12" r="9" />
                        <path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18" />
                      </svg>
                      <svg v-else class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                        <rect x="3" y="4" width="18" height="12" rx="2" />
                        <path d="M8 20h8M12 16v4" />
                      </svg>
                    </span>
                    <div class="min-w-0 flex-1">
                      <div class="flex items-center gap-1.5">
                        <span class="truncate text-[13px] font-semibold text-white">
                          {{ currentSession.device_model || currentSession.application_name || t('Это устройство', 'This device') }}
                        </span>
                        <span class="shrink-0 rounded-full bg-[#30d158]/20 px-1.5 py-0.5 text-[10px] font-medium text-[#30d158]">
                          {{ t('в сети', 'online') }}
                        </span>
                      </div>
                      <div class="mt-0.5 truncate text-[11.5px] text-white/65">
                        {{ currentSession.application_name || 'TelegGo' }}<template v-if="currentSession.platform"> · {{ currentSession.platform }}</template>
                      </div>
                      <div class="truncate text-[11px] text-white/40">
                        {{ currentSession.country || t('Неизвестно', 'Unknown') }}<template v-if="currentSession.ip"> · {{ currentSession.ip }}</template>
                      </div>
                    </div>
                  </div>
                  <template v-if="otherSessions.length > 0">
                    <div
                      v-if="confirmTerminateAll"
                      class="flex items-center justify-between gap-2 border-t border-white/[0.06] bg-[#ff453a]/10 px-4 py-2.5 text-[12px]"
                    >
                      <span class="text-[#ff8a80]">{{ t(`Завершить все (${otherSessions.length})?`, `Terminate all (${otherSessions.length})?`) }}</span>
                      <div class="flex gap-1.5">
                        <button
                          type="button"
                          @click="confirmTerminateAll = false"
                          class="rounded-lg bg-white/[0.08] px-2.5 py-1 text-[11px] text-white/80 transition hover:bg-white/[0.14]"
                        >
                          {{ t('Отмена', 'Cancel') }}
                        </button>
                        <button
                          type="button"
                          @click="confirmTerminateOthers"
                          class="rounded-lg bg-[#ff453a] px-2.5 py-1 text-[11px] font-medium text-white transition hover:bg-[#ff5b52]"
                        >
                          {{ t('Завершить', 'Terminate') }}
                        </button>
                      </div>
                    </div>
                    <button
                      v-else
                      type="button"
                      @click="confirmTerminateAll = true"
                      class="flex w-full items-center gap-2.5 border-t border-white/[0.06] px-4 py-2.5 text-left text-[12.5px] font-medium text-[#ff5b52] transition hover:bg-[#ff453a]/10"
                    >
                      <svg class="h-4 w-4 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                        <circle cx="12" cy="12" r="9" />
                        <path d="M4.9 4.9l14.2 14.2" />
                      </svg>
                      <span>{{ t(`Завершить все другие сеансы (${otherSessions.length})`, `Terminate all other sessions (${otherSessions.length})`) }}</span>
                    </button>
                  </template>
                </div>
              </div>

              <div v-if="otherSessions.length > 0" class="space-y-1.5">
                <div class="px-2 text-[11px] font-medium uppercase tracking-wider text-white/40">
                  {{ t(`Активные сеансы (${otherSessions.length})`, `Active sessions (${otherSessions.length})`) }}
                </div>
                <div class="divide-y divide-white/[0.06] rounded-2xl border border-white/[0.06] bg-white/[0.03]">
                  <div
                    v-for="s in otherSessions"
                    :key="s.id"
                    class="flex items-center gap-3 px-4 py-2.5 transition hover:bg-white/[0.025]"
                  >
                    <span
                      class="flex h-9 w-9 shrink-0 items-center justify-center rounded-[11px] text-white shadow-sm"
                      :style="{ backgroundColor: getSessionDevice(s).bg }"
                    >
                      <svg v-if="getSessionDevice(s).os === 'windows'" class="h-[18px] w-[18px]" viewBox="0 0 24 24" fill="currentColor">
                        <path d="M3 5.5l7.4-1v7.1H3V5.5zm8.4-1.2L21 3v8.6h-9.6V4.3zM3 12.6h7.4v7.1L3 18.7v-6.1zm8.4 0H21V21l-9.6-1.3v-7.1z" />
                      </svg>
                      <svg v-else-if="getSessionDevice(s).os === 'macos' || getSessionDevice(s).os === 'ios'" class="h-[18px] w-[18px]" viewBox="0 0 24 24" fill="currentColor">
                        <path d="M16.36 12.7c0-2.1 1.7-3.1 1.78-3.15-.97-1.42-2.48-1.62-3.01-1.64-1.27-.13-2.5.76-3.15.76-.66 0-1.67-.74-2.75-.72-1.4.02-2.7.82-3.42 2.08-1.47 2.55-.38 6.32 1.04 8.38.7 1.01 1.53 2.14 2.62 2.1 1.06-.04 1.46-.68 2.74-.68 1.27 0 1.64.68 2.75.66 1.14-.02 1.86-1.02 2.55-2.04.81-1.18 1.14-2.32 1.16-2.38-.03-.01-2.29-.88-2.31-3.37zM14.3 6.5c.58-.71.97-1.69.86-2.67-.84.03-1.85.56-2.45 1.26-.53.61-1 1.61-.87 2.56.93.07 1.88-.47 2.46-1.15z" />
                      </svg>
                      <svg v-else-if="getSessionDevice(s).os === 'android'" class="h-[18px] w-[18px]" viewBox="0 0 24 24" fill="currentColor">
                        <path d="M17.6 9.48l1.43-2.49a.5.5 0 00-.86-.5l-1.46 2.54A7.93 7.93 0 0012 7.5c-1.7 0-3.28.54-4.71 1.53L5.83 6.49a.5.5 0 00-.86.5L6.4 9.48A6.98 6.98 0 004 15v1h16v-1a6.98 6.98 0 00-2.4-5.52zM9 13.2a.9.9 0 110-1.8.9.9 0 010 1.8zm6 0a.9.9 0 110-1.8.9.9 0 010 1.8z" />
                      </svg>
                      <svg v-else-if="getSessionDevice(s).os === 'linux'" class="h-[18px] w-[18px]" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                        <rect x="3" y="4" width="18" height="16" rx="3" />
                        <path d="M7 9l3 3-3 3M13 15h4" />
                      </svg>
                      <svg v-else-if="getSessionDevice(s).os === 'web'" class="h-[18px] w-[18px]" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                        <circle cx="12" cy="12" r="9" />
                        <path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18" />
                      </svg>
                      <svg v-else class="h-[18px] w-[18px]" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                        <rect x="3" y="4" width="18" height="12" rx="2" />
                        <path d="M8 20h8M12 16v4" />
                      </svg>
                    </span>
                    <div class="min-w-0 flex-1">
                      <div class="flex items-center justify-between gap-2">
                        <span class="truncate text-[12.5px] font-medium text-white">
                          {{ s.device_model || s.application_name || getSessionDevice(s).label }}
                        </span>
                        <span class="shrink-0 text-[10.5px] text-white/35">
                          {{ formatSessionActivity(s) }}
                        </span>
                      </div>
                      <div class="truncate text-[11px] text-white/55">
                        {{ s.application_name || 'Telegram' }}<template v-if="s.platform"> · {{ s.platform }}</template>
                      </div>
                      <div class="truncate text-[10.5px] text-white/35">
                        {{ s.country || t('Неизвестно', 'Unknown') }}<template v-if="s.ip"> · {{ s.ip }}</template>
                      </div>
                    </div>
                    <button
                      type="button"
                      @click="tg.terminateSession(String(s.id))"
                      class="shrink-0 rounded-xl bg-[#ff453a]/15 px-2.5 py-1.5 text-[11px] font-medium text-[#ff5b52] transition hover:bg-[#ff453a]/25"
                    >
                      {{ t('Завершить', 'Terminate') }}
                    </button>
                  </div>
                </div>
              </div>
              <div v-else class="rounded-2xl border border-white/[0.06] bg-white/[0.03] px-4 py-3 text-center text-xs text-white/40">
                {{ t('Других активных сеансов нет', 'No other active sessions') }}
              </div>
            </template>
          </template>

          <!-- PROXY -->
          <template v-else-if="activeSection === 'proxy'">
            <div v-if="proxyLoading" class="flex items-center justify-center gap-2 rounded-2xl border border-white/[0.06] bg-white/[0.03] px-4 py-6 text-xs text-white/45">
              <span class="h-4 w-4 animate-spin rounded-full border-2 border-white/15 border-t-[#0a84ff]" />
              {{ t('Загрузка прокси…', 'Loading proxy…') }}
            </div>
            <template v-else>
              <div class="space-y-1.5">
                <div class="px-2 text-[11px] font-medium uppercase tracking-wider text-white/40">{{ t('Тип прокси', 'Proxy type') }}</div>
                <div class="grid grid-cols-3 gap-1.5 rounded-2xl border border-white/[0.06] bg-white/[0.03] p-1.5">
                  <button
                    v-for="pt in (['socks5', 'http', 'mtproto'] as const)"
                    :key="pt"
                    type="button"
                    @click="proxyForm.type = pt"
                    :class="[
                      'rounded-xl py-2 text-xs font-medium uppercase transition',
                      proxyForm.type === pt
                        ? 'bg-[#0a84ff] text-white shadow-sm'
                        : 'text-white/60 hover:bg-white/[0.06] hover:text-white',
                    ]"
                  >
                    {{ pt }}
                  </button>
                </div>
              </div>

              <div class="space-y-1.5">
                <div class="px-2 text-[11px] font-medium uppercase tracking-wider text-white/40">{{ t('Подключение', 'Connection') }}</div>
                <div class="divide-y divide-white/[0.06] overflow-hidden rounded-2xl border border-white/[0.06] bg-white/[0.03]">
                  <div class="flex items-center gap-3 px-4 py-2.5">
                    <span class="w-24 shrink-0 text-white/50">{{ t('Сервер', 'Server') }}</span>
                    <input
                      v-model="proxyForm.server"
                      type="text"
                      placeholder="127.0.0.1"
                      class="min-w-0 flex-1 bg-transparent text-right text-white outline-none placeholder:text-white/25"
                    />
                  </div>
                  <div class="flex items-center gap-3 px-4 py-2.5">
                    <span class="w-24 shrink-0 text-white/50">{{ t('Порт', 'Port') }}</span>
                    <input
                      v-model.number="proxyForm.port"
                      type="number"
                      min="1"
                      max="65535"
                      placeholder="1080"
                      class="min-w-0 flex-1 bg-transparent text-right tabular-nums text-white outline-none placeholder:text-white/25"
                    />
                  </div>
                </div>
              </div>

              <div v-if="proxyForm.type !== 'mtproto'" class="space-y-1.5">
                <div class="px-2 text-[11px] font-medium uppercase tracking-wider text-white/40">{{ t('Авторизация (необязательно)', 'Credentials (optional)') }}</div>
                <div class="divide-y divide-white/[0.06] overflow-hidden rounded-2xl border border-white/[0.06] bg-white/[0.03]">
                  <div class="flex items-center gap-3 px-4 py-2.5">
                    <span class="w-24 shrink-0 text-white/50">{{ t('Логин', 'Username') }}</span>
                    <input
                      v-model="proxyForm.username"
                      type="text"
                      autocomplete="off"
                      :placeholder="t('Не указано', 'Optional')"
                      class="min-w-0 flex-1 bg-transparent text-right text-white outline-none placeholder:text-white/25"
                    />
                  </div>
                  <div class="flex items-center gap-3 px-4 py-2.5">
                    <span class="w-24 shrink-0 text-white/50">{{ t('Пароль', 'Password') }}</span>
                    <input
                      v-model="proxyForm.password"
                      type="password"
                      autocomplete="off"
                      :placeholder="t('Не указано', 'Optional')"
                      class="min-w-0 flex-1 bg-transparent text-right text-white outline-none placeholder:text-white/25"
                    />
                  </div>
                </div>
              </div>

              <div v-else class="space-y-1.5">
                <div class="px-2 text-[11px] font-medium uppercase tracking-wider text-white/40">MTProto Secret</div>
                <div class="rounded-2xl border border-white/[0.06] bg-white/[0.03] px-4 py-2.5">
                  <input
                    v-model="proxyForm.secret"
                    type="text"
                    autocomplete="off"
                    placeholder="ee..."
                    class="w-full bg-transparent text-xs text-white outline-none placeholder:text-white/25"
                  />
                </div>
              </div>

              <div class="flex items-center justify-between gap-3">
                <span
                  v-if="proxyStatus"
                  :class="['text-xs', proxyStatus.ok ? 'text-[#30d158]' : 'text-[#ff5b52]']"
                >
                  {{ proxyStatus.text }}
                </span>
                <span v-else class="text-[11px] text-white/35">
                  {{ t('Хранится локально в %APPDATA%\\TelegGo', 'Stored locally in %APPDATA%\\TelegGo') }}
                </span>
                <button
                  type="button"
                  :disabled="proxySaving"
                  @click="saveAndApplyProxy"
                  class="shrink-0 rounded-2xl bg-[#0a84ff] px-5 py-2.5 text-xs font-medium text-white transition hover:bg-[#0a84ff]/90 disabled:opacity-50"
                >
                  {{ proxySaving ? t('Применяем…', 'Applying…') : t('Сохранить и включить', 'Save & Enable') }}
                </button>
              </div>
            </template>
          </template>

          <!-- ANIMATIONS -->
          <template v-else-if="activeSection === 'battery'">
            <div class="divide-y divide-white/[0.06] rounded-2xl border border-white/[0.06] bg-white/[0.03]">
              <button
                type="button"
                @click="settings.state.animationsEnabled = !settings.state.animationsEnabled"
                class="flex w-full items-center justify-between px-4 py-3 text-left"
              >
                <span>{{ t('Анимации интерфейса', 'Interface animations') }}</span>
                <span :class="['flex h-5 w-9 items-center rounded-full p-0.5 transition', settings.state.animationsEnabled ? 'bg-[#0a84ff]' : 'bg-white/15']">
                  <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.animationsEnabled ? 'translate-x-4' : 'translate-x-0']" />
                </span>
              </button>
              <button
                type="button"
                @click="settings.state.blurEnabled = !settings.state.blurEnabled"
                class="flex w-full items-center justify-between px-4 py-3 text-left"
              >
                <div>
                  <div>{{ t('Liquid Glass и размытие', 'Liquid Glass & blur') }}</div>
                  <div class="text-[11px] text-white/40">{{ t('Преломление и прозрачность панелей', 'Refraction and panel translucency') }}</div>
                </div>
                <span :class="['flex h-5 w-9 shrink-0 items-center rounded-full p-0.5 transition', settings.state.blurEnabled ? 'bg-[#0a84ff]' : 'bg-white/15']">
                  <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.blurEnabled ? 'translate-x-4' : 'translate-x-0']" />
                </span>
              </button>
              <button
                type="button"
                @click="settings.state.autoplayVideoNotes = !settings.state.autoplayVideoNotes"
                class="flex w-full items-center justify-between px-4 py-3 text-left"
              >
                <span>{{ t('Автоплей видео-кружков', 'Autoplay video notes') }}</span>
                <span :class="['flex h-5 w-9 items-center rounded-full p-0.5 transition', settings.state.autoplayVideoNotes ? 'bg-[#0a84ff]' : 'bg-white/15']">
                  <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.autoplayVideoNotes ? 'translate-x-4' : 'translate-x-0']" />
                </span>
              </button>
            </div>
          </template>

          <!-- FEATURES -->
          <template v-else-if="activeSection === 'features'">
            <div class="space-y-3">
              <div class="rounded-2xl border border-white/[0.06] bg-white/[0.03] p-4">
                <div class="flex items-center gap-3">
                  <div class="flex h-12 w-12 shrink-0 items-center justify-center overflow-hidden rounded-full bg-[#3fa6f5]/20 p-1">
                    <DogMascot />
                  </div>
                  <div class="min-w-0 flex-1">
                    <div class="text-[13px] font-medium text-white">{{ t('Собака вместо @', 'Dog instead of @') }}</div>
                    <div class="mt-0.5 text-[11px] leading-snug text-white/45">
                      {{ t('Анимированный пёс рядом с юзернеймом и в карточке коллекционного имени', 'Animated dog next to usernames and in the collectible name card') }}
                    </div>
                  </div>
                  <button
                    type="button"
                    role="switch"
                    :aria-checked="settings.state.dogUsername"
                    @click="settings.state.dogUsername = !settings.state.dogUsername; settings.state.dogUsernameTouched = true"
                    :class="['flex h-5 w-9 shrink-0 items-center rounded-full p-0.5 transition', settings.state.dogUsername ? 'bg-[#0a84ff]' : 'bg-white/15']"
                  >
                    <span :class="['h-4 w-4 rounded-full bg-white transition', settings.state.dogUsername ? 'translate-x-4' : 'translate-x-0']" />
                  </button>
                </div>
              </div>
              <div class="rounded-2xl border border-white/[0.06] bg-white/[0.03] px-4 py-3 text-[11px] leading-relaxed text-white/40">
                {{ t('Фича меняет только оформление: в профиле и в карточке коллекционного юзернейма символ @ заменяется на анимированную собаку.', 'This feature only changes the look: in the profile and the collectible username card the @ symbol is replaced with the animated dog.') }}
              </div>
            </div>
          </template>

          <!-- AUDIO & CAMERA -->
          <template v-else-if="activeSection === 'audio'">
            <div v-if="groupedMediaDevices.length === 0" class="rounded-2xl border border-white/[0.06] bg-white/[0.03] px-4 py-4 text-xs text-white/50">
              {{ t('Устройства не обнаружены', 'No devices detected') }}
            </div>
            <div v-for="group in groupedMediaDevices" :key="group.id" class="space-y-1.5">
              <div class="px-2 text-[11px] font-medium uppercase tracking-wider text-white/40">{{ group.title }}</div>
              <div class="divide-y divide-white/[0.06] rounded-2xl border border-white/[0.06] bg-white/[0.03]">
                <div
                  v-for="d in group.items"
                  :key="d.deviceId + d.kind"
                  class="flex items-center gap-2.5 px-4 py-2.5 text-xs text-white/80"
                >
                  <span class="h-2 w-2 shrink-0 rounded-full bg-[#30d158]/80" />
                  <span class="truncate">{{ d.label || group.title }}</span>
                </div>
              </div>
            </div>
          </template>

          <!-- DATA & STORAGE -->
          <template v-else-if="activeSection === 'advanced'">
            <div class="space-y-1.5">
              <div class="px-2 text-[11px] font-medium uppercase tracking-wider text-white/40">{{ t('Хранилище', 'Storage') }}</div>
              <div class="rounded-2xl border border-white/[0.06] bg-white/[0.03] p-4">
                <div class="flex items-center justify-between">
                  <span class="text-white/65">{{ t('Занято кэшем', 'Cache size') }}</span>
                  <div class="flex items-center gap-2">
                    <span class="font-semibold tabular-nums text-white">{{ formatBytes(tg.storageSizeBytes) }}</span>
                    <button
                      type="button"
                      @click="tg.loadStorageStats()"
                      class="flex h-6 w-6 items-center justify-center rounded-full text-xs text-white/45 transition hover:bg-white/10 hover:text-white"
                      :title="t('Обновить', 'Refresh')"
                    >
                      ↻
                    </button>
                  </div>
                </div>
                <div class="mt-3 h-2 w-full overflow-hidden rounded-full bg-white/[0.07]">
                  <div
                    class="h-full rounded-full bg-gradient-to-r from-[#0a84ff] to-[#64d2ff] transition-[width] duration-300"
                    :style="{ width: `${storagePercent}%` }"
                  />
                </div>
              </div>
            </div>
            <div class="space-y-2.5">
              <button
                type="button"
                @click="clearCache"
                class="w-full rounded-2xl border border-white/[0.06] bg-white/[0.05] py-3 text-xs font-medium text-white transition hover:bg-white/[0.09]"
              >
                {{ cacheCleared ? t('Кэш очищен ✓', 'Cache cleared ✓') : t('Очистить кэш', 'Clear cache') }}
              </button>
              <button
                type="button"
                @click="settings.reset()"
                class="w-full rounded-2xl bg-[#ff453a]/12 py-3 text-xs font-medium text-[#ff5b52] transition hover:bg-[#ff453a]/22"
              >
                {{ t('Сбросить настройки по умолчанию', 'Reset settings to defaults') }}
              </button>
            </div>
          </template>

          <!-- LANGUAGE -->
          <template v-else-if="activeSection === 'language'">
            <div class="divide-y divide-white/[0.06] rounded-2xl border border-white/[0.06] bg-white/[0.03]">
              <button
                type="button"
                @click="settings.state.language = 'ru'"
                class="flex w-full items-center justify-between px-4 py-3 text-left transition hover:bg-white/[0.04]"
              >
                <div>
                  <div class="font-medium text-white">Русский</div>
                  <div class="text-[11px] text-white/40">Russian</div>
                </div>
                <span v-if="settings.state.language === 'ru'" class="text-sm font-semibold text-[#0a84ff]">✓</span>
              </button>
              <button
                type="button"
                @click="settings.state.language = 'en'"
                class="flex w-full items-center justify-between px-4 py-3 text-left transition hover:bg-white/[0.04]"
              >
                <div>
                  <div class="font-medium text-white">English</div>
                  <div class="text-[11px] text-white/40">English</div>
                </div>
                <span v-if="settings.state.language === 'en'" class="text-sm font-semibold text-[#0a84ff]">✓</span>
              </button>
            </div>
          </template>
        </div>
      </div>
    </div>
  </div>
</template>
