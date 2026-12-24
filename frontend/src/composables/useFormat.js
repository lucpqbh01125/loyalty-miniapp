import { i18nState, t } from '@/i18n'

function resolveIntlLocale() {
  return i18nState.locale === 'en' ? 'en-US' : 'vi-VN'
}

export function isValidNumeric(value) {
  if (
    value === null ||
    value === undefined ||
    typeof value === 'boolean' ||
    typeof value === 'object'
  ) {
    return false
  }
  if (typeof value === 'string' && value.trim() === '') {
    return false
  }
  const num = Number(value)
  return Number.isFinite(num)
}

export function formatNumber(value) {
  if (!isValidNumeric(value)) return '—'
  const num = Number(value)
  const normalized = Object.is(num, -0) ? 0 : num
  return new Intl.NumberFormat(resolveIntlLocale(), { maximumFractionDigits: 2 }).format(normalized)
}

export function formatCurrency(value, currencyCode = 'VND') {
  if (!isValidNumeric(value)) return '—'
  const num = Number(value)
  const normalized = Object.is(num, -0) ? 0 : num
  const code =
    String(currencyCode || 'VND')
      .trim()
      .toUpperCase() || 'VND'

  if (code === 'VND') {
    const formatted = new Intl.NumberFormat(resolveIntlLocale(), {
      maximumFractionDigits: 0,
    }).format(normalized)
    return `${formatted} VND`
  }

  try {
    return new Intl.NumberFormat('en-US', {
      style: 'currency',
      currency: code,
    }).format(normalized)
  } catch {
    return `${formatNumber(normalized)} ${code}`
  }
}

export function formatPointsDelta(delta) {
  if (!isValidNumeric(delta)) return '—'
  const num = Number(delta)
  const unit = t('common.pointsUnit')
  if (num > 0) return `+${formatNumber(num)} ${unit}`
  if (num < 0) return `${formatNumber(num)} ${unit}`
  return `0 ${unit}`
}

export function formatDateTime(isoString) {
  if (!isoString) return '—'
  const date = new Date(isoString)
  if (Number.isNaN(date.getTime())) return '—'
  return new Intl.DateTimeFormat(resolveIntlLocale(), {
    timeZone: 'Asia/Ho_Chi_Minh',
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  }).format(date)
}

export function formatCountdown(expiresAtIso, nowMs = Date.now()) {
  if (!expiresAtIso) return '—'
  const target = new Date(expiresAtIso).getTime()
  if (Number.isNaN(target)) return '—'
  const diffSec = Math.max(0, Math.floor((target - nowMs) / 1000))
  if (diffSec < 3600) {
    const mins = String(Math.floor(diffSec / 60)).padStart(2, '0')
    const secs = String(diffSec % 60).padStart(2, '0')
    return `${mins}:${secs}`
  }
  if (diffSec < 86400) {
    const hrs = String(Math.floor(diffSec / 3600)).padStart(2, '0')
    const mins = String(Math.floor((diffSec % 3600) / 60)).padStart(2, '0')
    const secs = String(diffSec % 60).padStart(2, '0')
    return `${hrs}:${mins}:${secs}`
  }
  const days = Math.floor(diffSec / 86400)
  const hours = Math.floor((diffSec % 86400) / 3600)
  return t('common.countdownDaysHours', { days, hours })
}

export function generateIdempotencyKey(prefix = 'idem') {
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
    return `${prefix}-${crypto.randomUUID().slice(0, 12)}`
  }
  const rand = Math.random().toString(36).slice(2, 10)
  return `${prefix}-${Date.now().toString(36)}-${rand}`
}
