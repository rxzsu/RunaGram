<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { AnimatePresence, Motion } from 'motion-v'
import QRCode from 'qrcode'
import { useTelegramStore } from '../stores/telegram'
import { TeleggoService } from '../../bindings/teleggo'
import { detectCountryByPhone, detectDefaultCountry, formatPhoneNumber, normalizePhoneNumber, type Country } from '../data/countries'
import CountryFlag from './CountryFlag.vue'

const tg = useTelegramStore()

const selectedCountry = ref<Country>(detectDefaultCountry())
const phoneInput = ref(selectedCountry.value.dial + ' ')
const codeInput = ref('')
const passwordInput = ref('')
const qrDataUrl = ref('')

watch(
  () => tg.qrLink,
  async (link) => {
    if (!link) {
      qrDataUrl.value = ''
      return
    }
    qrDataUrl.value = await QRCode.toDataURL(link, {
      width: 220,
      margin: 1,
      color: { dark: '#0b0b0d', light: '#ffffff' },
    })
  },
  { immediate: true }
)

const onPhoneInput = (e: Event) => {
  const val = (e.target as HTMLInputElement).value
  const detected = detectCountryByPhone(val)
  if (detected && detected.code !== selectedCountry.value.code) {
    selectedCountry.value = detected
  }
  phoneInput.value = formatPhoneNumber(val, selectedCountry.value)
}

const submitFormattedPhone = () => {
  const clean = normalizePhoneNumber(phoneInput.value, selectedCountry.value)
  if (clean.replace(/\D/g, '').length < 8) {
    tg.authError = 'Номер неполный — проверь код страны и количество цифр'
    return
  }
  tg.submitPhone(clean)
}

// Proxy state
const showProxy = ref(false)
const proxyType = ref<'socks5' | 'http' | 'mtproto'>('socks5')
const proxyServer = ref('')
const proxyPort = ref('1080')
const proxyUser = ref('')
const proxyPass = ref('')
const proxySecret = ref('')
const proxyStatus = ref('')

async function restoreProxy() {
  try {
    let settings = await TeleggoService.LoadProxySettings()

    // One-time migration from the old localStorage format.
    if (!settings.server) {
      const saved = localStorage.getItem('teleggo_proxy')
      if (saved) {
        const p = JSON.parse(saved)
        settings = {
          type: p.proxyType || 'socks5',
          server: p.proxyServer || '',
          port: parseInt(p.proxyPort, 10) || 1080,
          username: p.proxyUser || '',
          password: p.proxyPass || '',
          secret: p.proxySecret || '',
        }
        await TeleggoService.SaveProxySettings(settings)
        localStorage.removeItem('teleggo_proxy')
      }
    }

    proxyType.value = (settings.type as 'socks5' | 'http' | 'mtproto') || 'socks5'
    proxyServer.value = settings.server || ''
    proxyPort.value = String(settings.port || 1080)
    proxyUser.value = settings.username || ''
    proxyPass.value = settings.password || ''
    proxySecret.value = settings.secret || ''

    if (proxyServer.value && settings.port > 0) {
      await TeleggoService.AddProxy(
        proxyServer.value,
        settings.port,
        proxyType.value,
        proxyUser.value,
        proxyPass.value,
        proxySecret.value
      )
      proxyStatus.value = 'Прокси подключён'
    }
  } catch {
    // ignore invalid saved proxy
  }
}

onMounted(restoreProxy)

const applyProxy = async () => {
  proxyStatus.value = ''
  const port = parseInt(proxyPort.value, 10)
  if (!proxyServer.value.trim() || isNaN(port) || port <= 0) {
    proxyStatus.value = 'Укажи корректный сервер и порт'
    return
  }
  try {
    await TeleggoService.AddProxy(
      proxyServer.value.trim(),
      port,
      proxyType.value,
      proxyUser.value.trim(),
      proxyPass.value,
      proxySecret.value.trim()
    )
    await TeleggoService.SaveProxySettings({
      type: proxyType.value,
      server: proxyServer.value.trim(),
      port,
      username: proxyUser.value.trim(),
      password: proxyPass.value,
      secret: proxySecret.value.trim(),
    })
    proxyStatus.value = 'Прокси подключён'
    setTimeout(() => {
      showProxy.value = false
    }, 600)
  } catch (e: any) {
    proxyStatus.value = e?.message || 'Ошибка настройки прокси'
  }
}
</script>

<template>
  <div class="ios-glass relative w-full max-w-[420px] rounded-[28px] border border-white/10 bg-[#141417]/90 p-7 shadow-2xl">
    <div class="flex items-center justify-between">
      <div class="flex items-center gap-3.5">
        <div class="flex h-11 w-11 items-center justify-center rounded-2xl bg-[#0a84ff]/15 text-[#0a84ff]">
          <svg class="h-6 w-6" viewBox="0 0 24 24" fill="currentColor">
            <path d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm4.64 6.8c-.15 1.58-.8 5.42-1.13 7.19-.14.75-.42 1-.68 1.03-.58.05-1.02-.38-1.58-.75-.88-.58-1.38-.94-2.23-1.5-.99-.65-.35-1.01.22-1.59.15-.15 2.71-2.48 2.76-2.69a.2.2 0 00-.05-.18c-.06-.05-.14-.03-.21-.02-.09.02-1.49.95-4.22 2.79-.4.27-.76.41-1.08.4-.36-.01-1.04-.2-1.55-.37-.63-.2-1.12-.31-1.08-.66.02-.18.27-.36.74-.55 2.92-1.27 4.86-2.11 5.83-2.51 2.78-1.16 3.35-1.36 3.73-1.36.08 0 .27.02.39.12.1.08.13.19.14.27-.01.06.01.24 0 .38z"/>
          </svg>
        </div>
        <div>
          <h2 class="text-[18px] font-semibold tracking-tight text-white">Вход в Telegram</h2>
          <p class="text-xs text-white/45">TelegGo Desktop</p>
        </div>
      </div>

      <button
        @click="showProxy = !showProxy"
        :class="[
          'rounded-full px-3 py-1.5 text-xs font-medium transition',
          showProxy ? 'bg-[#0a84ff] text-white' : 'bg-white/[0.07] text-white/70 hover:bg-white/12 hover:text-white',
        ]"
      >
        Прокси
      </button>
    </div>

    <div
      v-if="tg.authState === 'wait_phone' || tg.authState === 'wait_qr'"
      class="mt-5 grid grid-cols-2 gap-1 rounded-xl bg-white/[0.05] p-1 text-xs font-medium"
    >
      <button
        type="button"
        @click="tg.showPhoneAuth()"
        :class="[
          'rounded-lg py-1.5 transition',
          tg.authState === 'wait_phone' ? 'bg-white/12 text-white shadow-xs' : 'text-white/50 hover:text-white/80',
        ]"
      >
        По номеру
      </button>
      <button
        type="button"
        @click="tg.requestQrAuth()"
        :class="[
          'rounded-lg py-1.5 transition',
          tg.authState === 'wait_qr' ? 'bg-white/12 text-white shadow-xs' : 'text-white/50 hover:text-white/80',
        ]"
      >
        По QR-коду
      </button>
    </div>

    <p v-if="tg.authError" class="mt-3 rounded-xl bg-rose-500/15 px-3 py-2 text-xs text-rose-300">
      {{ tg.authError }}
    </p>

    <AnimatePresence>
      <Motion
        v-if="showProxy"
        :initial="{ opacity: 0, height: 0 }"
        :animate="{ opacity: 1, height: 'auto' }"
        :exit="{ opacity: 0, height: 0 }"
        class="overflow-hidden"
      >
        <div class="mt-4 space-y-2.5 rounded-2xl border border-white/10 bg-black/25 p-3.5">
          <div class="flex gap-1 rounded-xl bg-white/6 p-1 text-xs">
            <button
              v-for="t in (['socks5', 'http', 'mtproto'] as const)"
              :key="t"
              type="button"
              @click="proxyType = t"
              :class="[
                'flex-1 rounded-lg py-1.5 font-medium uppercase transition',
                proxyType === t ? 'bg-sky-500 text-white' : 'text-white/60 hover:text-white',
              ]"
            >
              {{ t }}
            </button>
          </div>
          <div class="flex gap-2">
            <input
              v-model="proxyServer"
              placeholder="Сервер (IP / домен)"
              class="w-full rounded-xl border border-white/10 bg-white/6 px-3 py-2 text-xs outline-none focus:border-sky-400/60"
            />
            <input
              v-model="proxyPort"
              placeholder="Порт"
              class="w-20 rounded-xl border border-white/10 bg-white/6 px-3 py-2 text-xs outline-none focus:border-sky-400/60"
            />
          </div>
          <div v-if="proxyType !== 'mtproto'" class="flex gap-2">
            <input
              v-model="proxyUser"
              placeholder="Логин (опц.)"
              class="w-1/2 rounded-xl border border-white/10 bg-white/6 px-3 py-2 text-xs outline-none focus:border-sky-400/60"
            />
            <input
              v-model="proxyPass"
              type="password"
              placeholder="Пароль"
              class="w-1/2 rounded-xl border border-white/10 bg-white/6 px-3 py-2 text-xs outline-none focus:border-sky-400/60"
            />
          </div>
          <input
            v-else
            v-model="proxySecret"
            placeholder="Secret"
            class="w-full rounded-xl border border-white/10 bg-white/6 px-3 py-2 text-xs outline-none focus:border-sky-400/60"
          />
          <div class="flex items-center justify-between pt-1">
            <span class="text-[11px] text-sky-300">{{ proxyStatus }}</span>
            <button
              type="button"
              @click="applyProxy"
              class="rounded-xl bg-sky-500 px-3.5 py-1.5 text-xs font-medium text-white transition hover:bg-sky-400"
            >
              Применить
            </button>
          </div>
        </div>
      </Motion>
    </AnimatePresence>

    <Motion
      v-if="tg.authState === 'qr_success'"
      :initial="{ opacity: 0, scale: 0.7 }"
      :animate="{ opacity: 1, scale: 1 }"
      :transition="{ type: 'spring', stiffness: 360, damping: 22 }"
      class="mt-6 flex flex-col items-center py-6"
    >
      <div class="flex h-16 w-16 items-center justify-center rounded-full bg-[#30d158]/20 text-[#30d158]">
        <svg class="h-9 w-9" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5">
          <path d="M5 13l4 4L19 7" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
      </div>
      <p class="mt-3 text-sm font-medium text-white/90">QR-код подтверждён</p>
    </Motion>

    <div v-else-if="tg.authState === 'wait_qr'" class="mt-5 flex flex-col items-center">
      <div class="rounded-3xl bg-white p-3.5 shadow-lg">
        <img v-if="qrDataUrl" :src="qrDataUrl" alt="QR Code" class="h-44 w-44 rounded-xl" />
        <div v-else class="flex h-44 w-44 items-center justify-center text-xs text-black/50">Генерация QR...</div>
      </div>
      <ol class="mt-4 w-full space-y-1.5 text-xs text-white/55">
        <li>1. Откройте Telegram на телефоне</li>
        <li>2. Перейдите в <span class="text-white/85">Настройки → Устройства → Подключить устройство</span></li>
        <li>3. Наведите камеру на этот экран</li>
      </ol>
      <button
        type="button"
        @click="tg.refreshQr()"
        class="mt-4 rounded-xl bg-white/[0.07] px-4 py-2 text-xs font-medium text-white/80 transition hover:bg-white/12 hover:text-white"
      >
        Обновить QR-код
      </button>
    </div>

    <form v-else-if="tg.authState === 'wait_phone'" @submit.prevent="submitFormattedPhone" class="mt-5 space-y-4">
      <div class="flex items-center gap-3 rounded-2xl border border-white/10 bg-white/[0.04] px-4 py-3 transition focus-within:border-[#0a84ff]/70 focus-within:bg-white/[0.07]">
        <div class="flex items-center gap-2 border-r border-white/10 pr-3">
          <CountryFlag :code="selectedCountry.code" />
          <span class="text-xs font-medium text-white/60">{{ selectedCountry.name }}</span>
        </div>
        <input
          :value="phoneInput"
          @input="onPhoneInput"
          type="tel"
          placeholder="+7 999 000-00-00"
          class="w-full bg-transparent text-[15px] tracking-wide text-white outline-none placeholder:text-white/30"
        />
      </div>
      <button
        type="submit"
        class="w-full rounded-2xl bg-[#0a84ff] py-3 text-sm font-medium text-white transition hover:bg-[#0a84ff]/90 active:scale-[0.98]"
      >
        Продолжить
      </button>
    </form>

    <form v-else-if="tg.authState === 'wait_code'" @submit.prevent="tg.submitCode(codeInput)" class="mt-5 space-y-3">
      <input
        v-model="codeInput"
        type="text"
        placeholder="Код из Telegram"
        class="w-full rounded-2xl border border-white/10 bg-white/6 px-4 py-3 text-sm outline-none transition focus:border-sky-400/60 focus:bg-white/10"
      />
      <button
        type="submit"
        class="w-full rounded-2xl bg-[#0a84ff] py-3 text-sm font-medium text-white transition hover:bg-[#0a84ff]/90 active:scale-[0.98]"
      >
        Подтвердить код
      </button>
    </form>

    <form v-else-if="tg.authState === 'wait_password'" @submit.prevent="tg.submitPassword(passwordInput)" class="mt-5 space-y-3">
      <input
        v-model="passwordInput"
        type="password"
        placeholder="Облачный пароль (2FA)"
        class="w-full rounded-2xl border border-white/10 bg-white/6 px-4 py-3 text-sm outline-none transition focus:border-sky-400/60 focus:bg-white/10"
      />
      <button
        type="submit"
        class="w-full rounded-2xl bg-[#0a84ff] py-3 text-sm font-medium text-white transition hover:bg-[#0a84ff]/90 active:scale-[0.98]"
      >
        Войти
      </button>
    </form>

    <div v-else class="mt-5 flex flex-col items-center gap-3 text-sm text-white/60">
      <span>Подключение к TDLib...</span>
      <button
        v-if="tg.authState === 'uninitialized'"
        type="button"
        @click="tg.init()"
        class="rounded-xl bg-white/[0.07] px-4 py-2 text-xs font-medium text-white/80 transition hover:bg-white/12 hover:text-white"
      >
        Повторить подключение
      </button>
    </div>
  </div>
</template>
