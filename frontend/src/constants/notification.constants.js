export const NOTIFICATION_TYPES = Object.freeze({
  SUCCESS: 'success',
  ERROR: 'error',
  WARNING: 'warning',
  INFO: 'info',
  POINTS: 'points',
})

export const NOTIFICATION_PRIORITY = Object.freeze({
  LOW: 1,
  NORMAL: 2,
  HIGH: 3,
  CRITICAL: 4,
})

export const NOTIFICATION_CHANNEL = Object.freeze({
  WEB: 'web',
  MINIAPP: 'miniapp',
})

export const MINIAPP_TOAST_DURATION_MS = Object.freeze({
  DEFAULT: 2600,
  SHORT: 2000,
  ERROR: 3200,
})

export const MINIAPP_DEDUP_WINDOW_MS = 2500
