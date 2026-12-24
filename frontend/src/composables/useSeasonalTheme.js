import { computed, ref } from 'vue'

const STORAGE_KEY = 'primera_seasonal_christmas_2026'

function readSavedPreference() {
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY)
    if (raw === 'off') return false
    if (raw === 'on') return true
  } catch {
    // Ignore storage errors in restricted environments
  }
  return null
}

function prefersReducedMotion() {
  try {
    return window.matchMedia?.('(prefers-reduced-motion: reduce)')?.matches === true
  } catch {
    return false
  }
}

const savedPref = typeof window !== 'undefined' ? readSavedPreference() : null
const christmasEnabled = ref(savedPref !== null ? savedPref : true)

export function toggleChristmasTheme() {
  christmasEnabled.value = !christmasEnabled.value
  try {
    window.localStorage.setItem(STORAGE_KEY, christmasEnabled.value ? 'on' : 'off')
  } catch {
    // Ignore storage errors
  }
}

export function useSeasonalTheme() {
  const now = new Date()
  const year = now.getFullYear()
  const month = now.getMonth() + 1
  const day = now.getDate()

  const christmasPhase = computed(() => {
    if (month === 12 && day === 24) return 'eve'
    if (month === 12 && day === 25) return 'christmas'
    if (month === 12 && day > 25 && day <= 28) return 'holiday'
    return 'countdown'
  })

  const daysToEve = computed(() => {
    const target = new Date(year, 11, 24)
    const today = new Date(year, now.getMonth(), day)
    return Math.max(0, Math.round((target - today) / 86400000))
  })

  const daysToChristmas = computed(() => {
    const target = new Date(year, 11, 25)
    const today = new Date(year, now.getMonth(), day)
    return Math.max(0, Math.round((target - today) / 86400000))
  })

  const isChristmasSeason = computed(() => christmasEnabled.value)
  const isSnowActive = computed(() => christmasEnabled.value && !prefersReducedMotion())

  return {
    isChristmasSeason,
    isSnowActive,
    christmasPhase,
    daysToEve,
    daysToChristmas,
    toggleChristmasTheme,
  }
}
