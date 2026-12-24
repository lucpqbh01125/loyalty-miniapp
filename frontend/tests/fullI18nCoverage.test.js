import fs from 'node:fs'
import path from 'node:path'
import { afterEach, describe, expect, it, vi as vitestVi } from 'vitest'
import viLocale from '@/i18n/locales/vi'
import enLocale from '@/i18n/locales/en'
import { setLocale, t, te } from '@/i18n'
import { formatPointsDelta } from '@/composables/useFormat'
import {
  LEDGER_TYPE_META,
  REDEMPTION_STATUS_META,
  SAAS_PLANS,
  getActorRoleLabel,
  getHomeBlockLabel,
  getPlanLabel,
  getTierLabel,
} from '@/constants'
import { apiRequest, registerApiContextProvider } from '@/api/http.client'

const srcRoot = path.resolve(process.cwd(), 'src')
const VIETNAMESE_DIACRITIC_RE =
  /[àáảãạăằắẳẵặâầấẩẫậèéẻẽẹêềếểễệìíỉĩịòóỏõọôồốổỗộơờớởỡợùúủũụưừứửữựỳýỷỹỵđÀÁẢÃẠĂẰẮẲẴẶÂẦẤẨẪẬÈÉẺẼẸÊỀẾỂỄỆÌÍỈĨỊÒÓỎÕỌÔỒỐỔỖỘƠỜỚỞỠỢÙÚỦŨỤƯỪỨỬỮỰỲÝỶỸỴĐ]/

function walkFiles(dir, exts = ['.vue', '.js']) {
  const results = []
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name)
    if (entry.isDirectory()) {
      results.push(...walkFiles(full, exts))
    } else if (exts.some((ext) => entry.name.endsWith(ext))) {
      results.push(full)
    }
  }
  return results
}

function flattenEntries(obj, prefix = '', out = {}) {
  for (const [k, v] of Object.entries(obj || {})) {
    const fullKey = prefix ? `${prefix}.${k}` : k
    if (v && typeof v === 'object' && !Array.isArray(v)) {
      flattenEntries(v, fullKey, out)
    } else {
      out[fullKey] = v
    }
  }
  return out
}

function extractPlaceholders(str) {
  return [...String(str).matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort()
}

describe('Full Frontend i18n Coverage & Parity', () => {
  afterEach(() => {
    setLocale('vi')
    vitestVi.restoreAllMocks()
  })

  it('maintains exact recursive key parity, non-empty strings, and placeholder parity between vi and en', () => {
    const viFlat = flattenEntries(viLocale)
    const enFlat = flattenEntries(enLocale)
    const viKeys = Object.keys(viFlat).sort()
    const enKeys = Object.keys(enFlat).sort()

    expect(viKeys).toEqual(enKeys)

    const emptyValues = []
    const placeholderMismatches = []

    for (const key of viKeys) {
      const viVal = viFlat[key]
      const enVal = enFlat[key]
      if (typeof viVal !== 'string' || !viVal.trim()) {
        emptyValues.push(`vi:${key}`)
      }
      if (typeof enVal !== 'string' || !enVal.trim()) {
        emptyValues.push(`en:${key}`)
      }
      const viTokens = extractPlaceholders(viVal)
      const enTokens = extractPlaceholders(enVal)
      if (JSON.stringify(viTokens) !== JSON.stringify(enTokens)) {
        placeholderMismatches.push(`${key} (vi=${viTokens.join(',')} vs en=${enTokens.join(',')})`)
      }
    }

    expect(emptyValues).toEqual([])
    expect(placeholderMismatches).toEqual([])
  })

  it('resolves every static t(), $t(), titleKey, and messageKey reference in src/ in both vi and en', () => {
    const files = walkFiles(srcRoot, ['.vue', '.js'])
    const missing = []
    const keyRe =
      /(?:\$?t\(\s*['"]([a-zA-Z0-9_.-]+)['"]|\b(?:titleKey|messageKey)\s*:\s*['"]([a-zA-Z0-9_.-]+)['"])/g

    for (const file of files) {
      const rel = path.relative(srcRoot, file).replace(/\\/g, '/')
      if (rel.startsWith('i18n/')) continue
      const content = fs.readFileSync(file, 'utf8')
      for (const match of content.matchAll(keyRe)) {
        const key = match[1] || match[2]
        if (!key || !key.includes('.')) continue
        if (!te(key, 'vi') || !te(key, 'en')) {
          missing.push(`${rel}: ${key}`)
        }
      }
    }

    expect(missing).toEqual([])
  })

  it('contains zero hardcoded Vietnamese diacritics in src/ outside locales/vi.js and VLanguage.vue', () => {
    const files = walkFiles(srcRoot, ['.vue', '.js', '.css'])
    const offenders = []

    for (const file of files) {
      const rel = path.relative(srcRoot, file).replace(/\\/g, '/')
      if (rel === 'i18n/locales/vi.js' || rel === 'components/ui/VLanguage.vue') continue
      const lines = fs.readFileSync(file, 'utf8').split(/\r?\n/)
      lines.forEach((line, idx) => {
        if (VIETNAMESE_DIACRITIC_RE.test(line)) {
          offenders.push(`${rel}:${idx + 1}: ${line.trim()}`)
        }
      })
    }

    expect(offenders).toEqual([])
  })

  it('reactively updates formatters, constants, home block labels, and API Accept-Language header on locale switch', async () => {
    setLocale('vi')
    expect(formatPointsDelta(25)).toBe('+25 điểm')
    expect(LEDGER_TYPE_META.EARN_BILL.label).toBe('Tích điểm đơn hàng')
    expect(REDEMPTION_STATUS_META.RESERVED.label).toBe('Chưa dùng')
    expect(SAAS_PLANS[0].summary).toContain('chi nhánh')
    expect(getHomeBlockLabel('hero_card', 'Thẻ Thành Viên')).toBe('Thẻ Thành Viên')
    expect(getTierLabel('GOLD')).toBe('Hạng Vàng')
    expect(getPlanLabel('BUSINESS')).toBe('Kinh doanh')
    expect(getActorRoleLabel('STAFF_POS')).toBe('Nhân viên thu ngân')
    expect(t('common.prevPage')).toBe('Trang trước')

    setLocale('en')
    expect(formatPointsDelta(25)).toBe('+25 pts')
    expect(LEDGER_TYPE_META.EARN_BILL.label).toBe('Bill Points Earned')
    expect(REDEMPTION_STATUS_META.RESERVED.label).toBe('Ready to use')
    expect(SAAS_PLANS[0].summary).toContain('stores')
    expect(getHomeBlockLabel('hero_card', 'Thẻ Thành Viên')).toBe('Digital Member Card')
    expect(getTierLabel('GOLD')).toBe('Gold')
    expect(getPlanLabel('BUSINESS')).toBe('Business')
    expect(getActorRoleLabel('STAFF_POS')).toBe('Cashier')
    expect(t('common.prevPage')).toBe('Previous page')

    const fetchMock = vitestVi.fn().mockResolvedValue({
      ok: true,
      status: 200,
      headers: { get: () => 'application/json' },
      json: async () => ({ success: true, data: { ok: true } }),
    })
    vitestVi.stubGlobal('fetch', fetchMock)
    registerApiContextProvider(() => ({
      tenantId: 't-1',
      storeId: 's-1',
      role: 'MERCHANT_ADMIN',
      locale: 'en',
    }))

    await apiRequest('/test-i18n')
    const [, reqInit] = fetchMock.mock.calls[0]
    expect(reqInit.headers['Accept-Language']).toBe('en')
  })
})
