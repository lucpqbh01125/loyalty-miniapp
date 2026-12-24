import { describe, expect, it } from 'vitest'
import {
  formatCountdown,
  formatCurrency,
  formatNumber,
  formatPointsDelta,
  generateIdempotencyKey,
} from '@/composables/useFormat'

describe('useFormat utilities', () => {
  it('formats VND currency with VND suffix and handles zero & invalid values', () => {
    expect(formatCurrency(110000)).toBe('110.000 VND')
    expect(formatCurrency(0)).toBe('0 VND')
    expect(formatCurrency('0')).toBe('0 VND')
    expect(formatCurrency(-0)).toBe('0 VND')
    expect(formatCurrency(null)).toBe('—')
    expect(formatCurrency(undefined)).toBe('—')
    expect(formatCurrency('')).toBe('—')
    expect(formatCurrency('   ')).toBe('—')
    expect(formatCurrency(Number.NaN)).toBe('—')
    expect(formatCurrency(true)).toBe('—')
    expect(formatCurrency({})).toBe('—')
  })

  it('formats numbers and point deltas clearly', () => {
    expect(formatNumber(1250)).toBe('1.250')
    expect(formatNumber(0)).toBe('0')
    expect(formatNumber(null)).toBe('—')
    expect(formatPointsDelta(33)).toBe('+33 điểm')
    expect(formatPointsDelta(-500)).toBe('-500 điểm')
    expect(formatPointsDelta(0)).toBe('0 điểm')
  })

  it('formats countdown cleanly and generates unique idempotency keys', () => {
    const now = Date.UTC(2026, 11, 16, 12, 0, 0)
    const target = new Date(now + 125 * 1000).toISOString()
    expect(formatCountdown(target, now)).toBe('02:05')
    const key1 = generateIdempotencyKey('pos')
    const key2 = generateIdempotencyKey('pos')
    expect(key1.startsWith('pos-')).toBe(true)
    expect(key1).not.toBe(key2)
  })
})
