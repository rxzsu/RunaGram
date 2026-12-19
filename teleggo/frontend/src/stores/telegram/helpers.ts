import type { GiftAnimKind } from './types'

// Pure helper functions extracted from the main Telegram store.

export const PRIVACY_SETTING_KEYS = [
  'userPrivacySettingShowPhoneNumber',
  'userPrivacySettingShowStatus',
  'userPrivacySettingShowProfilePhoto',
  'userPrivacySettingShowBio',
  'userPrivacySettingShowBirthdate',
  'userPrivacySettingShowLinkInForwardedMessages',
  'userPrivacySettingAllowCalls',
  'userPrivacySettingAllowPeerToPeerCalls',
  'userPrivacySettingAllowChatInvites',
  'userPrivacySettingAllowPrivateVoiceAndVideoNoteMessages',
]

export function parsePrivacyMode(rulesObj: any): 'all' | 'contacts' | 'nobody' {
  const rules = Array.isArray(rulesObj?.rules) ? rulesObj.rules : []
  for (const r of rules) {
    if (r?.['@type'] === 'userPrivacySettingRuleAllowAll') return 'all'
    if (r?.['@type'] === 'userPrivacySettingRuleAllowContacts') return 'contacts'
    if (r?.['@type'] === 'userPrivacySettingRuleRestrictAll') return 'nobody'
  }
  return 'nobody'
}

export function cssColor(value: number | undefined): string {
  const n = Number(value || 0) & 0xffffff
  return `#${n.toString(16).padStart(6, '0')}`
}

export function unwrapGiftObj(sent: any): any {
  if (!sent) return {}
  if (sent['@type'] === 'sentGiftRegular' || sent['@type'] === 'sentGiftUpgraded') return sent.gift || {}
  return sent
}

export function giftSticker(gift: any): any {
  return gift?.model?.sticker || gift?.sticker
}

// Resolves how the animation file of a gift sticker should be rendered. TGS
// needs Lottie, WebM plays as a muted looping video and everything else is a
// static image; returns undefined when the sticker has no animation file.
export function giftAnimKind(sticker: any): GiftAnimKind | undefined {
  if (!sticker?.sticker?.id) return undefined
  const format = sticker?.format?.['@type']
  if (format === 'stickerFormatTgs') return 'tgs'
  if (format === 'stickerFormatWebm') return 'video'
  return 'image'
}
