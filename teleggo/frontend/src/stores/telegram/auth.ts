import type { Ref } from 'vue'
import { tdlib } from '../../tdlib/api'
import type { AuthState } from './types'

interface AuthDeps {
  authState: Ref<AuthState>
  authError: Ref<string>
  clearAuthTransition: () => void
}

// Small auth actions used by AuthView. Kept out of the main store so the
// giant update handler doesn't share a file with login form wiring.
export function createAuthController(deps: AuthDeps) {
  const { authState, authError, clearAuthTransition } = deps

  function showPhoneAuth() {
    clearAuthTransition()
    authError.value = ''
    authState.value = 'wait_phone'
  }

  async function requestQrAuth() {
    if (authState.value === 'wait_qr') return
    authError.value = ''
    authState.value = 'wait_qr'
    await tdlib.requestQrCodeAuthentication({ other_user_ids: [] })
  }

  async function refreshQr() {
    authError.value = ''
    await tdlib.requestQrCodeAuthentication({ other_user_ids: [] })
  }

  async function submitPhone(phone: string) {
    authError.value = ''
    await tdlib.setAuthenticationPhoneNumber({ phone_number: phone })
  }

  async function submitCode(code: string) {
    authError.value = ''
    await tdlib.checkAuthenticationCode({ code })
  }

  async function submitPassword(password: string) {
    authError.value = ''
    await tdlib.checkAuthenticationPassword({ password })
  }

  return { showPhoneAuth, requestQrAuth, refreshQr, submitPhone, submitCode, submitPassword }
}
