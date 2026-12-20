// Authorization state machine: maps TDLib states to the auth screens and
// handles the QR -> code/password -> ready transition delay.
export function handleAuthUpdate(u: any, ctx: any): void {
  const st = u.authorization_state?.['@type']
  ctx.authError.value = ''
  ctx.clearAuthTransition()
  if (st === 'authorizationStateWaitTdlibParameters') {
    // Go answers this automatically so the database opens in parallel with
    // webview startup; nothing to do here.
  } else if (st === 'authorizationStateWaitPhoneNumber') {
    ctx.authState.value = 'wait_phone'
  } else if (st === 'authorizationStateWaitOtherDeviceConfirmation') {
    ctx.authState.value = 'wait_qr'
    ctx.qrLink.value = u.authorization_state?.link || ''
  } else if (st === 'authorizationStateWaitCode') {
    ctx.authState.value = 'wait_code'
  } else if (st === 'authorizationStateWaitPassword') {
    if (ctx.authState.value === 'wait_qr') {
      ctx.authState.value = 'qr_success'
      ctx.setAuthTransitionTimer(() => { ctx.authState.value = 'wait_password' })
    } else {
      ctx.authState.value = 'wait_password'
    }
  } else if (st === 'authorizationStateReady') {
    if (ctx.authState.value === 'wait_qr') {
      ctx.authState.value = 'qr_success'
      ctx.setAuthTransitionTimer(() => {
        ctx.authState.value = 'ready'
        ctx.loadInitialChats()
        ctx.preloadTopChats()
      })
    } else {
      ctx.authState.value = 'ready'
      ctx.setOption(false)
      ctx.loadInitialChats()
      ctx.preloadTopChats()
    }
  } else if (st === 'authorizationStateClosing' || st === 'authorizationStateClosed') {
    ctx.clearAuthTransition()
    ctx.authState.value = 'wait_phone'
  }
}
