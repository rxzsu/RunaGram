<script setup lang="ts">
import { computed } from 'vue'
import { useAppearanceStore, type MessageStyle } from '../stores/appearance'

defineProps<{ open: boolean }>()
const emit = defineEmits<{ close: [] }>()

const appearance = useAppearanceStore()
const s = appearance.settings

const backgrounds = [
  { id: '', name: 'Фон темы', value: '' },
  {
    id: 'aurora',
    name: 'Аврора',
    value: 'radial-gradient(900px 520px at 15% -10%, rgba(74,222,128,0.18), transparent 60%), radial-gradient(800px 500px at 90% 100%, rgba(34,211,238,0.16), transparent 60%), #06131b',
  },
  {
    id: 'ocean',
    name: 'Океан',
    value: 'linear-gradient(165deg, #04141f 0%, #0a2b42 55%, #04141f 100%)',
  },
  {
    id: 'sunset',
    name: 'Закат',
    value: 'linear-gradient(150deg, #1b0e12 0%, #542236 60%, #1b0e12 100%)',
  },
  {
    id: 'sakura',
    name: 'Сакура',
    value: 'radial-gradient(900px 500px at 100% 0%, rgba(255,143,171,0.2), transparent 60%), #180f14',
  },
  {
    id: 'violet',
    name: 'Сияние',
    value: 'radial-gradient(900px 500px at 50% 0%, rgba(167,139,250,0.2), transparent 60%), #100e1d',
  },
  { id: 'plain', name: 'Однотонный', value: 'var(--app-bg)' },
]

const messageStyles: { id: MessageStyle; name: string }[] = [
  { id: 'bubbles', name: 'Пузыри' },
  { id: 'compact', name: 'Компактно' },
  { id: 'flat', name: 'Плоско' },
]

const effects = [
  { key: 'snow', name: 'Падающий снег' },
  { key: 'hats', name: 'Колпаки на аватарках' },
  { key: 'lights', name: 'Мерцающие огоньки' },
  { key: 'festiveBackground', name: 'Праздничный фон' },
] as const

const currentBackground = computed({
  get: () => s.background,
  set: (value: string) => { s.background = value },
})

function setTheme(id: string) {
  appearance.selectTheme(id)
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-[45] flex items-stretch justify-end bg-black/55 backdrop-blur-sm"
      @click.self="emit('close')"
    >
      <aside class="flex h-full w-full max-w-[380px] flex-col border-l border-[var(--border)] bg-[var(--panel-bg)] shadow-2xl">
        <header class="flex items-center justify-between border-b border-[var(--border)] px-4 py-3">
          <div>
            <h2 class="text-[15px] font-semibold text-[var(--text)]">Оформление</h2>
            <p class="text-[11px] text-[var(--text-muted)]">Применяется сразу и сохраняется</p>
          </div>
          <button
            type="button"
            class="flex h-8 w-8 items-center justify-center rounded-xl text-[var(--text-muted)] transition hover:bg-[var(--overlay-2)] hover:text-[var(--text)]"
            title="Закрыть"
            @click="emit('close')"
          >
            ✕
          </button>
        </header>

        <div class="flex-1 space-y-5 overflow-y-auto px-4 py-4">
          <section>
            <h3 class="mb-2 text-[11px] font-semibold uppercase tracking-wide text-[var(--text-muted)]">Тема</h3>
            <div class="grid grid-cols-4 gap-1.5">
              <button
                v-for="theme in appearance.themes"
                :key="theme.id"
                type="button"
                :title="theme.name"
                @click="setTheme(theme.id)"
                :class="[
                  'flex flex-col items-center gap-1 rounded-xl border px-1 py-2 text-[10px] transition',
                  s.theme === theme.id
                    ? 'border-[var(--accent)] bg-[var(--overlay-2)] text-[var(--text)]'
                    : 'border-[var(--border)] text-[var(--text-muted)] hover:bg-[var(--overlay-1)]',
                ]"
              >
                <span
                  class="h-5 w-5 rounded-full border border-[var(--border)]"
                  :style="{ background: `linear-gradient(135deg, ${theme.accent} 50%, ${theme.surface} 50%)` }"
                />
                <span class="w-full truncate text-center">{{ theme.name }}</span>
              </button>
            </div>
          </section>

          <section class="space-y-2.5">
            <h3 class="text-[11px] font-semibold uppercase tracking-wide text-[var(--text-muted)]">Цвета и фон</h3>
            <label class="flex items-center justify-between gap-3 text-[12px] text-[var(--text-soft)]">
              Основной акцент
              <span class="flex items-center gap-2">
                <span class="text-[10px] text-[var(--text-muted)]">{{ s.accent || 'из темы' }}</span>
                <input v-model="s.accent" type="color" class="h-7 w-9 cursor-pointer rounded-lg border border-[var(--border)] bg-transparent" />
              </span>
            </label>
            <label class="flex items-center justify-between gap-3 text-[12px] text-[var(--text-soft)]">
              Второй акцент
              <span class="flex items-center gap-2">
                <span class="text-[10px] text-[var(--text-muted)]">{{ s.accent2 || 'из темы' }}</span>
                <input v-model="s.accent2" type="color" class="h-7 w-9 cursor-pointer rounded-lg border border-[var(--border)] bg-transparent" />
              </span>
            </label>
            <label class="block text-[12px] text-[var(--text-soft)]">
              Фон приложения
              <select
                v-model="currentBackground"
                class="mt-1.5 w-full rounded-xl border border-[var(--border)] bg-[var(--surface)] px-2.5 py-2 text-[12px] text-[var(--text)] outline-none"
              >
                <option v-for="bg in backgrounds" :key="bg.id" :value="bg.value">{{ bg.name }}</option>
              </select>
            </label>
          </section>

          <section class="space-y-3">
            <h3 class="text-[11px] font-semibold uppercase tracking-wide text-[var(--text-muted)]">Форма и эффекты</h3>
            <label class="block text-[12px] text-[var(--text-soft)]">
              Скругления <span class="float-right text-[var(--text-muted)]">{{ s.radius }}px</span>
              <input v-model.number="s.radius" type="range" min="0" max="28" class="mt-1.5 w-full accent-[var(--accent)]" />
            </label>
            <label class="block text-[12px] text-[var(--text-soft)]">
              Стекло <span class="float-right text-[var(--text-muted)]">{{ s.glass }}px</span>
              <input v-model.number="s.glass" type="range" min="0" max="40" class="mt-1.5 w-full accent-[var(--accent)]" />
            </label>
            <label class="block text-[12px] text-[var(--text-soft)]">
              Прозрачность <span class="float-right text-[var(--text-muted)]">{{ s.transparency }}%</span>
              <input v-model.number="s.transparency" type="range" min="0" max="80" class="mt-1.5 w-full accent-[var(--accent)]" />
            </label>
            <label class="block text-[12px] text-[var(--text-soft)]">
              Тени <span class="float-right text-[var(--text-muted)]">{{ s.shadow }}%</span>
              <input v-model.number="s.shadow" type="range" min="0" max="100" class="mt-1.5 w-full accent-[var(--accent)]" />
            </label>
            <label class="flex items-center justify-between text-[12px] text-[var(--text-soft)]">
              Свечение кнопок
              <input v-model="s.glow" type="checkbox" class="h-4 w-4 accent-[var(--accent)]" />
            </label>
          </section>

          <section class="space-y-3">
            <h3 class="text-[11px] font-semibold uppercase tracking-wide text-[var(--text-muted)]">Текст и сообщения</h3>
            <label class="block text-[12px] text-[var(--text-soft)]">
              Размер текста <span class="float-right text-[var(--text-muted)]">×{{ s.textScale.toFixed(2) }}</span>
              <input v-model.number="s.textScale" type="range" min="0.85" max="1.3" step="0.05" class="mt-1.5 w-full accent-[var(--accent)]" />
            </label>
            <div>
              <div class="mb-1.5 text-[12px] text-[var(--text-soft)]">Стиль сообщений</div>
              <div class="grid grid-cols-3 gap-1 rounded-xl bg-[var(--overlay-1)] p-1">
                <button
                  v-for="style in messageStyles"
                  :key="style.id"
                  type="button"
                  @click="s.messageStyle = style.id"
                  :class="[
                    'rounded-lg py-1.5 text-[11px] transition',
                    s.messageStyle === style.id
                      ? 'bg-[var(--accent)] text-white'
                      : 'text-[var(--text-muted)] hover:text-[var(--text)]',
                  ]"
                >
                  {{ style.name }}
                </button>
              </div>
            </div>
            <label class="block text-[12px] text-[var(--text-soft)]">
              Анимации <span class="float-right text-[var(--text-muted)]">{{ s.animation }}%</span>
              <input v-model.number="s.animation" type="range" min="0" max="200" step="10" class="mt-1.5 w-full accent-[var(--accent)]" />
            </label>
          </section>

          <section class="space-y-2.5">
            <h3 class="text-[11px] font-semibold uppercase tracking-wide text-[var(--text-muted)]">Новогоднее настроение</h3>
            <label class="flex items-center justify-between rounded-xl bg-[var(--overlay-1)] px-3 py-2 text-[12px] font-medium text-[var(--text)]">
              Все эффекты
              <input v-model="s.effectsEnabled" type="checkbox" class="h-4 w-4 accent-[var(--accent)]" />
            </label>
            <label
              v-for="effect in effects"
              :key="effect.key"
              :class="[
                'flex items-center justify-between px-3 py-1.5 text-[12px] transition',
                s.effectsEnabled ? 'text-[var(--text-soft)]' : 'text-[var(--text-faint)]',
              ]"
            >
              {{ effect.name }}
              <input
                v-model="s[effect.key]"
                :disabled="!s.effectsEnabled"
                type="checkbox"
                class="h-4 w-4 accent-[var(--accent)] disabled:opacity-40"
              />
            </label>
          </section>
        </div>

        <footer class="flex items-center gap-2 border-t border-[var(--border)] px-4 py-3">
          <button
            type="button"
            @click="appearance.reset()"
            class="flex-1 rounded-xl border border-[var(--border)] py-2 text-[12px] text-[var(--text-muted)] transition hover:text-[var(--text)]"
          >
            Сбросить всё
          </button>
          <button
            type="button"
            @click="emit('close')"
            class="flex-1 rounded-xl bg-[var(--accent)] py-2 text-[12px] font-medium text-white transition"
          >
            Готово
          </button>
        </footer>
      </aside>
    </div>
  </Teleport>
</template>
