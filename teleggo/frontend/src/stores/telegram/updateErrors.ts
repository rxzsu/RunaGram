// TDLib errors are mostly noise: benign codes, stale requests, 404 pagination
// ends and auxiliary rights checks must never surface as toasts. Extracted
// from the main update switch so auth flows stay readable.
export function handleErrorUpdate(u: any, ctx: any): void {
  const extra = typeof u['@extra'] === 'string' ? String(u['@extra']) : ''
  if (extra === 'custom-emoji') {
    console.debug('[TDLib custom emoji error]', u.message)
    return
  }
  if (extra.startsWith('pinned:') && Number(extra.slice(7))) {
    // getChatPinnedMessage returns 404 when nothing is pinned any more.
    ctx.pinnedMessages.value[Number(extra.slice(7))] = null
    return
  }
  if (extra.startsWith('jump:')) {
    ctx.handleJumpError(extra, u)
    return
  }
  if (extra.startsWith('pinned-list:')) {
    ctx.handlePinnedListError(extra, u)
    return
  }
  if (extra.startsWith('globalsearch:')) {
    ctx.applyGlobalSearchError(extra)
    return
  }
  if (extra.startsWith('mention:')) {
    ctx.notifyError('Не удалось открыть профиль по этой ссылке')
    return
  }
  if (extra.startsWith('msgcount:')) {
    console.debug('[TDLib msgcount error]', u.message)
    return
  }
  if (extra.startsWith('history:')) {
    const key = extra.slice(8)
    ctx.setHistoryLoading(key, false)
    ctx.historyRequestLimit.delete(key)
    // Do NOT mark as loaded: a failed request must be retryable.
    const index = ctx.pendingHistory.indexOf(key)
    if (index >= 0) ctx.pendingHistory.splice(index, 1)
    console.debug('[TDLib history error]', key, u.message)
    return
  }
  if (ctx.getChannelCheck() !== null) {
    // Auxiliary rights check must never pop up as a toast.
    console.debug('[TDLib ignored error]', u.message)
    ctx.clearChannelCheck()
    return
  }
  const raw = String(u.message || '').trim()
  const key = raw.split(/[:\s]/)[0].toUpperCase()
  if (u.code === 404) {
    console.debug('[TDLib ignored error]', raw)
    return
  }
  const benign = new Set([
    'MESSAGE_NOT_FOUND', 'MESSAGE_ID_INVALID', 'MESSAGE_NOT_MODIFIED',
    'MESSAGE_CANT_BE_DELETED', 'MESSAGE_DELETE_FORBIDDEN', 'MESSAGE_CANT_BE_EDITED',
    'MESSAGE_EDIT_TIME_EXPIRED', 'MESSAGE_TOO_OLD', 'MESSAGE_NOT_PINNED',
    'CHAT_NOT_FOUND', 'CHAT_NOT_MODIFIED', 'CHAT_EMPTY', 'USER_NOT_FOUND',
    'USER_NOT_PARTICIPANT', 'REQUEST_ABORTED', 'QUERY_ID_INVALID',
    'FILE_REFERENCE_EXPIRED', 'REACTION_INVALID',
  ])
  if (benign.has(key)) {
    console.debug('[TDLib ignored error]', raw)
    return
  }
  console.error('[TDLib error]', u)
  const known: Record<string, string> = {
    PHONE_NUMBER_INVALID: 'Telegram не принял номер. Проверь код страны и цифры — нужно 11 цифр вида +7 999 123-45-67.',
    PHONE_NUMBER_BANNED: 'Этот номер заблокирован в Telegram.',
    PHONE_NUMBER_UNOCCUPIED: 'К этому номеру не привязан аккаунт Telegram.',
    PHONE_CODE_INVALID: 'Неверный код подтверждения.',
    PHONE_CODE_EXPIRED: 'Код истёк — запроси новый.',
    PASSWORD_HASH_INVALID: 'Неверный облачный пароль.',
    EMAIL_ADDRESS_INVALID: 'Такой email не подходит.',
    EMAIL_CODE_INVALID: 'Неверный код из письма.',
    EMAIL_CODE_EXPIRED: 'Код из письма истёк — запроси новый.',
  }
  let text = known[key]
  if (!text) {
    const flood = /^FLOOD_WAIT_(\d+)$/.exec(key)
    if (flood) text = `Слишком много попыток. Подожди ~${Math.ceil(Number(flood[1]) / 60)} мин.`
  }
  const msg = text || `${u.code || ''} ${raw || 'Ошибка TDLib'}`.trim()
  if (ctx.authState.value === 'ready') ctx.notifyError(msg)
  else ctx.authError.value = msg
}
