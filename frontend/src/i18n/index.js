import { computed, reactive } from 'vue'
import vi from './locales/vi'
import en from './locales/en'

const LOCALE_STORAGE_KEY = 'primera_locale_v1'
const MESSAGES = { vi, en }

function readStoredLocale() {
  try {
    const val = localStorage.getItem(LOCALE_STORAGE_KEY)
    return val === 'en' ? 'en' : 'vi'
  } catch {
    return 'vi'
  }
}

export const i18nState = reactive({
  locale: readStoredLocale(),
})

function syncHtmlLang(lang) {
  if (typeof document !== 'undefined' && document.documentElement) {
    document.documentElement.lang = lang
  }
}

syncHtmlLang(i18nState.locale)

function resolvePath(obj, path) {
  if (!obj || !path) return undefined
  return String(path)
    .split('.')
    .reduce((acc, part) => (acc && typeof acc === 'object' ? acc[part] : undefined), obj)
}

function interpolate(template, params) {
  if (!params || typeof template !== 'string') return template
  return template.replace(/\{(\w+)\}/g, (_, token) =>
    params[token] !== undefined && params[token] !== null ? String(params[token]) : `{${token}}`
  )
}

export function setLocale(nextLocale) {
  const normalized = nextLocale === 'en' ? 'en' : 'vi'
  i18nState.locale = normalized
  syncHtmlLang(normalized)
  try {
    localStorage.setItem(LOCALE_STORAGE_KEY, normalized)
  } catch {
    // ignore storage errors
  }
}

export function te(key, targetLocale = i18nState.locale) {
  const dict = MESSAGES[targetLocale] || MESSAGES.vi
  return typeof resolvePath(dict, key) === 'string'
}

export function t(key, params = {}, fallback = '') {
  const activeDict = MESSAGES[i18nState.locale] || MESSAGES.vi
  const raw = resolvePath(activeDict, key) ?? resolvePath(MESSAGES.vi, key)
  if (typeof raw === 'string') {
    return interpolate(raw, params)
  }
  return fallback ? interpolate(fallback, params) : String(key || '')
}

export function useI18n() {
  const locale = computed({
    get: () => i18nState.locale,
    set: (val) => setLocale(val),
  })
  return { locale, t, te, setLocale }
}

export const I18nPlugin = {
  install(app) {
    app.config.globalProperties.$t = t
    app.provide('i18n', { locale: i18nState, t, te, setLocale })
  },
}
