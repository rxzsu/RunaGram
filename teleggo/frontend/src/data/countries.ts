export interface Country {
  code: string
  name: string
  dial: string
  flag: string
}

export const COUNTRIES: Country[] = [
  { code: 'RU', name: 'Россия', dial: '+7', flag: '🇷🇺' },
  { code: 'KZ', name: 'Казахстан', dial: '+7', flag: '🇰🇿' },
  { code: 'BY', name: 'Беларусь', dial: '+375', flag: '🇧🇾' },
  { code: 'UA', name: 'Украина', dial: '+380', flag: '🇺🇦' },
  { code: 'UZ', name: 'Узбекистан', dial: '+998', flag: '🇺🇿' },
  { code: 'AM', name: 'Армения', dial: '+374', flag: '🇦🇲' },
  { code: 'GE', name: 'Грузия', dial: '+995', flag: '🇬🇪' },
  { code: 'AZ', name: 'Азербайджан', dial: '+994', flag: '🇦🇿' },
  { code: 'US', name: 'США', dial: '+1', flag: '🇺🇸' },
  { code: 'GB', name: 'Великобритания', dial: '+44', flag: '🇬🇧' },
  { code: 'DE', name: 'Германия', dial: '+49', flag: '🇩🇪' },
  { code: 'FR', name: 'Франция', dial: '+33', flag: '🇫🇷' },
  { code: 'TR', name: 'Турция', dial: '+90', flag: '🇹🇷' },
  { code: 'AE', name: 'ОАЭ', dial: '+971', flag: '🇦🇪' },
  { code: 'PL', name: 'Польша', dial: '+48', flag: '🇵🇱' },
  { code: 'IT', name: 'Италия', dial: '+39', flag: '🇮🇹' },
  { code: 'ES', name: 'Испания', dial: '+34', flag: '🇪🇸' },
  { code: 'NL', name: 'Нидерланды', dial: '+31', flag: '🇳🇱' },
]

export function detectDefaultCountry(): Country {
  const tz = Intl.DateTimeFormat().resolvedOptions().timeZone || ''
  const lang = (navigator.language || '').toUpperCase()
  if (tz.includes('Almaty') || tz.includes('Astana')) return COUNTRIES[1]
  if (tz.includes('Minsk')) return COUNTRIES[2]
  if (tz.includes('Kyiv') || tz.includes('Kiev')) return COUNTRIES[3]
  if (tz.includes('Tashkent')) return COUNTRIES[4]
  if (tz.includes('Moscow') || lang.includes('RU')) return COUNTRIES[0]
  const byLang = COUNTRIES.find((c) => lang.endsWith(`-${c.code}`))
  return byLang ?? COUNTRIES[0]
}

export function detectCountryByPhone(phone: string): Country | null {
  const normalized = phone.replace(/\s+/g, '')
  if (!normalized.startsWith('+')) return null
  // Sort by dial code length descending so +375 matches before +3
  const sorted = [...COUNTRIES].sort((a, b) => b.dial.length - a.dial.length)
  return sorted.find((c) => normalized.startsWith(c.dial)) ?? null
}

// digitsWithDial brings user input to a full international number (digits only).
// Handles the usual "8 999 123-45-67" habit in +7 countries and numbers typed
// without a country code, so TDLib never gets something like +78999123456.
function digitsWithDial(raw: string, country: Country): string {
  let digits = raw.replace(/\D/g, '')
  const dialDigits = country.dial.replace(/\D/g, '')

  if (dialDigits === '7') {
    if (digits.startsWith('78') && digits.length === 12) {
      // "+7" prefix is already in the field and the user typed "8" after it.
      digits = '7' + digits.slice(2)
    } else if (digits.length === 11 && digits.startsWith('8')) {
      // Pasted "8 999 123-45-67".
      digits = '7' + digits.slice(1)
    } else if (digits.length === 10) {
      digits = '7' + digits
    }
  } else if (digits && !digits.startsWith(dialDigits) && digits.length <= 10) {
    digits = dialDigits + digits
  }

  return digits
}

// normalizePhoneNumber returns the value TDLib expects: "+" plus digits only.
export function normalizePhoneNumber(raw: string, country: Country): string {
  return '+' + digitsWithDial(raw, country)
}

export function formatPhoneNumber(raw: string, country: Country): string {
  const digits = digitsWithDial(raw, country)
  const dialDigits = country.dial.replace(/\D/g, '')
  if (!digits) return country.dial + ' '

  const rest = digits.startsWith(dialDigits) ? digits.slice(dialDigits.length) : digits

  if (country.dial === '+7') {
    const p1 = rest.slice(0, 3)
    const p2 = rest.slice(3, 6)
    const p3 = rest.slice(6, 8)
    const p4 = rest.slice(8, 10)
    let out = '+7'
    if (p1) out += ` ${p1}`
    if (p2) out += `-${p2}`
    if (p3) out += `-${p3}`
    if (p4) out += `-${p4}`
    return out + (rest.length === 0 ? ' ' : '')
  }

  if (country.dial === '+1') {
    const p1 = rest.slice(0, 3)
    const p2 = rest.slice(3, 6)
    const p3 = rest.slice(6, 10)
    let out = '+1'
    if (p1) out += ` (${p1}`
    if (p1.length === 3 && p2) out += `) ${p2}`
    else if (p2) out += ` ${p2}`
    if (p3) out += `-${p3}`
    return out + (rest.length === 0 ? ' ' : '')
  }

  // Generic: +CCC XX XXX-XX-XX
  const p1 = rest.slice(0, 2)
  const p2 = rest.slice(2, 5)
  const p3 = rest.slice(5, 7)
  const p4 = rest.slice(7, 9)
  let out = country.dial
  if (p1) out += ` ${p1}`
  if (p2) out += ` ${p2}`
  if (p3) out += `-${p3}`
  if (p4) out += `-${p4}`
  return out + (rest.length === 0 ? ' ' : '')
}
