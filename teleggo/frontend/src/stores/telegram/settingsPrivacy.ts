import type { Ref } from 'vue'
import { TeleggoService } from '../../../bindings/teleggo'
import { tdlib } from '../../tdlib/api'
import { PRIVACY_SETTING_KEYS, parsePrivacyMode } from './helpers'

interface SettingsPrivacyDeps {
  activeSessions: Ref<any[]>
  privacyRules: Ref<Record<string, 'all' | 'contacts' | 'nobody'>>
  privacyLoading: Ref<boolean>
  privacySaving: Ref<Record<string, boolean>>
  storageSizeBytes: Ref<number | null>
  notifyError: (msg: string) => void
}

export function createSettingsPrivacyController(deps: SettingsPrivacyDeps) {
  const {
    activeSessions,
    privacyRules,
    privacyLoading,
    privacySaving,
    storageSizeBytes,
    notifyError,
  } = deps

  function loadPrivacySettings() {
    privacyLoading.value = true
    for (const key of PRIVACY_SETTING_KEYS) {
      void TeleggoService.SendRaw(
        JSON.stringify({
          '@type': 'getUserPrivacySettingRules',
          setting: { '@type': key },
          '@extra': `privacy:${key}`,
        })
      )
    }
    // Safety fallback in case a TDLib build omits a response
    setTimeout(() => {
      privacyLoading.value = false
    }, 1500)
  }

  async function setPrivacySetting(key: string, mode: 'all' | 'contacts' | 'nobody') {
    const prev = privacyRules.value[key]
    privacyRules.value[key] = mode
    privacySaving.value[key] = true
    const ruleType =
      mode === 'all'
        ? 'userPrivacySettingRuleAllowAll'
        : mode === 'contacts'
          ? 'userPrivacySettingRuleAllowContacts'
          : 'userPrivacySettingRuleRestrictAll'
    try {
      await tdlib.setUserPrivacySettingRules({
        setting: { '@type': key },
        rules: { '@type': 'userPrivacySettingRules', rules: [{ '@type': ruleType }] },
      })
    } catch {
      if (prev) privacyRules.value[key] = prev
      notifyError('Не удалось сохранить настройку приватности')
    } finally {
      privacySaving.value[key] = false
    }
  }

  function applyPrivacyRulesResponse(u: any) {
    const extra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
    if (extra.startsWith('privacy:')) {
      const key = extra.slice(8)
      privacyRules.value[key] = parsePrivacyMode(u.rules)
      privacyLoading.value = false
    }
  }

  function applyPrivacyRulesUpdate(u: any) {
    const settingType = u.setting?.['@type']
    if (typeof settingType === 'string' && u.rules) {
      privacyRules.value[settingType] = parsePrivacyMode(u.rules)
    }
  }

  function loadActiveSessions() {
    void tdlib.getActiveSessions()
  }

  async function terminateSession(sessionId: string) {
    await tdlib.terminateSession({ session_id: sessionId })
    activeSessions.value = activeSessions.value.filter((s) => String(s.id) !== String(sessionId))
  }

  async function terminateAllOtherSessions() {
    await tdlib.terminateAllOtherSessions()
    activeSessions.value = activeSessions.value.filter((s) => s.is_current)
  }

  function applySessionsUpdate(u: any) {
    activeSessions.value = Array.isArray(u.sessions) ? u.sessions : []
  }

  function loadStorageStats() {
    void tdlib.getStorageStatistics({ chat_limit: 20 })
  }

  async function clearStorage() {
    await tdlib.optimizeStorage({
      size: 0,
      ttl: 0,
      count: 0,
      immunity_delay: 0,
      file_types: [],
      chat_ids: [],
      exclude_chat_ids: [],
      return_deleted_file_statistics: false,
      chat_limit: 20,
    })
    loadStorageStats()
  }

  function applyStorageStatsUpdate(u: any) {
    storageSizeBytes.value = typeof u.size === 'number' ? u.size : 0
  }

  return {
    loadPrivacySettings,
    setPrivacySetting,
    applyPrivacyRulesResponse,
    applyPrivacyRulesUpdate,
    loadActiveSessions,
    terminateSession,
    terminateAllOtherSessions,
    applySessionsUpdate,
    loadStorageStats,
    clearStorage,
    applyStorageStatsUpdate,
  }
}
