import { computed } from 'vue'
import { useSettingsStore } from '../stores/settings'

export function useI18n() {
  const settings = useSettingsStore()
  const isEn = computed(() => settings.state.language === 'en')
  const t = (ru: string, en: string) => (isEn.value ? en : ru)
  return { isEn, t }
}
