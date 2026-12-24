import { reactive } from 'vue'
import {
  MINIAPP_DEDUP_WINDOW_MS,
  MINIAPP_TOAST_DURATION_MS,
  NOTIFICATION_PRIORITY,
  NOTIFICATION_TYPES,
} from '@/constants/notification.constants'
import { t } from '@/i18n'
import { isSseToastSuppressed, markLocalActionToast } from '@/stores/toast.store'

let seq = 1
let activeTimer = null
const recentActionRecords = new Map()
const activeActionOutcomes = new Map()

export const miniAppNotifyStore = reactive({
  current: null,
  queue: [],
})

function defaultPriorityFor(type) {
  if (type === NOTIFICATION_TYPES.ERROR) return NOTIFICATION_PRIORITY.HIGH
  if (type === NOTIFICATION_TYPES.WARNING) return NOTIFICATION_PRIORITY.NORMAL
  if (type === NOTIFICATION_TYPES.POINTS) return NOTIFICATION_PRIORITY.NORMAL
  return NOTIFICATION_PRIORITY.NORMAL
}

function defaultDurationFor(type) {
  if (type === NOTIFICATION_TYPES.ERROR) return MINIAPP_TOAST_DURATION_MS.ERROR
  if (type === NOTIFICATION_TYPES.INFO) return MINIAPP_TOAST_DURATION_MS.SHORT
  return MINIAPP_TOAST_DURATION_MS.DEFAULT
}

function buildSemanticKey({ dedupKey, actionKey, requestKey, type, titleKey, title, messageKey, message }) {
  if (dedupKey) return String(dedupKey)
  if (requestKey) return `req:${requestKey}`
  if (actionKey) return `act:${actionKey}`
  const tKey = titleKey || title || ''
  const mKey = messageKey || message || ''
  return `${type}::${tKey}::${mKey}`
}

function pruneExpiredRecords(now) {
  for (const [key, entry] of recentActionRecords.entries()) {
    if (now - entry.at > MINIAPP_DEDUP_WINDOW_MS) {
      recentActionRecords.delete(key)
    }
  }
  for (const [key, entry] of activeActionOutcomes.entries()) {
    if (now - entry.at > MINIAPP_TOAST_DURATION_MS.ERROR) {
      activeActionOutcomes.delete(key)
    }
  }
}

function clearActiveTimer() {
  if (activeTimer) {
    clearTimeout(activeTimer)
    activeTimer = null
  }
}

function showNextFromQueue() {
  clearActiveTimer()
  if (miniAppNotifyStore.queue.length === 0) {
    miniAppNotifyStore.current = null
    return
  }
  miniAppNotifyStore.queue.sort((a, b) => b.priority - a.priority || a.id - b.id)
  const next = miniAppNotifyStore.queue.shift()
  miniAppNotifyStore.current = next
  activeTimer = setTimeout(() => {
    dismissMiniAppToast(next.id)
  }, next.durationMs)
}

export function resolveMiniAppToast(item) {
  if (!item) return { text: '' }
  const params = item.params || {}
  const title = item.titleKey ? t(item.titleKey, params, item.title) : item.title || ''
  const message = item.messageKey ? t(item.messageKey, params, item.message) : item.message || ''
  if (title && message && title !== message) {
    return { text: `${title} · ${message}` }
  }
  return { text: title || message || '' }
}

export function pushMiniAppToast({
  title = '',
  message = '',
  titleKey = '',
  messageKey = '',
  params = {},
  type = NOTIFICATION_TYPES.INFO,
  pointsDelta = null,
  durationMs = null,
  priority = null,
  actionKey = '',
  dedupKey = '',
  requestKey = '',
  source = 'action',
} = {}) {
  const now = Date.now()
  pruneExpiredRecords(now)

  if (source === 'sse' && isSseToastSuppressed()) {
    return null
  }
  if (source !== 'sse') {
    markLocalActionToast()
  }

  const semanticKey = buildSemanticKey({
    dedupKey,
    actionKey,
    requestKey,
    type,
    titleKey,
    title,
    messageKey,
    message,
  })

  // Prevent contradicting Success vs Error for the same actionKey
  let isOutcomeOverride = false
  if (actionKey) {
    const prevOutcome = activeActionOutcomes.get(actionKey)
    if (prevOutcome && prevOutcome.isError !== (type === NOTIFICATION_TYPES.ERROR)) {
      isOutcomeOverride = true
      if (miniAppNotifyStore.current?.actionKey === actionKey) {
        clearActiveTimer()
        miniAppNotifyStore.current = null
      }
      miniAppNotifyStore.queue = miniAppNotifyStore.queue.filter((q) => q.actionKey !== actionKey)
      recentActionRecords.delete(semanticKey)
    }
    activeActionOutcomes.set(actionKey, {
      isError: type === NOTIFICATION_TYPES.ERROR,
      at: now,
    })
  }

  // Deduplicate by semantic key within dedup window or if already active/queued
  const recent = recentActionRecords.get(semanticKey)
  if (!isOutcomeOverride && recent && now - recent.at < MINIAPP_DEDUP_WINDOW_MS) {
    return null
  }
  if (
    miniAppNotifyStore.current?.semanticKey === semanticKey ||
    miniAppNotifyStore.queue.some((q) => q.semanticKey === semanticKey)
  ) {
    return null
  }

  recentActionRecords.set(semanticKey, { at: now })

  const item = {
    id: seq++,
    title,
    message,
    titleKey,
    messageKey,
    params,
    type,
    pointsDelta,
    durationMs: durationMs ?? defaultDurationFor(type),
    priority: priority ?? defaultPriorityFor(type),
    actionKey,
    dedupKey,
    requestKey,
    semanticKey,
    source,
  }

  const current = miniAppNotifyStore.current
  if (!current) {
    miniAppNotifyStore.current = item
    clearActiveTimer()
    activeTimer = setTimeout(() => {
      dismissMiniAppToast(item.id)
    }, item.durationMs)
    return item.id
  }

  // High priority replaces lower priority immediately; otherwise replace non-error current
  // so Mobile never stacks multiple banners or replays stale toasts
  if (item.priority > current.priority || current.type !== NOTIFICATION_TYPES.ERROR) {
    miniAppNotifyStore.current = item
    clearActiveTimer()
    activeTimer = setTimeout(() => {
      dismissMiniAppToast(item.id)
    }, item.durationMs)
    return item.id
  }

  // Keep queue bounded to 1 waiting high-priority item
  if (miniAppNotifyStore.queue.length < 1) {
    miniAppNotifyStore.queue.push(item)
  }
  return item.id
}

export function dismissMiniAppToast(idOrKey) {
  if (idOrKey === undefined || idOrKey === null) {
    clearActiveTimer()
    miniAppNotifyStore.current = null
    showNextFromQueue()
    return
  }
  if (miniAppNotifyStore.current?.id === idOrKey || miniAppNotifyStore.current?.semanticKey === idOrKey) {
    clearActiveTimer()
    miniAppNotifyStore.current = null
    showNextFromQueue()
    return
  }
  miniAppNotifyStore.queue = miniAppNotifyStore.queue.filter(
    (q) => q.id !== idOrKey && q.semanticKey !== idOrKey
  )
}

export function clearMiniAppToasts() {
  clearActiveTimer()
  miniAppNotifyStore.current = null
  miniAppNotifyStore.queue.splice(0, miniAppNotifyStore.queue.length)
  recentActionRecords.clear()
  activeActionOutcomes.clear()
}

export const notify = {
  success(opts) {
    return pushMiniAppToast({ ...(typeof opts === 'string' ? { title: opts } : opts), type: NOTIFICATION_TYPES.SUCCESS })
  },
  error(opts) {
    return pushMiniAppToast({ ...(typeof opts === 'string' ? { title: opts } : opts), type: NOTIFICATION_TYPES.ERROR })
  },
  warning(opts) {
    return pushMiniAppToast({ ...(typeof opts === 'string' ? { title: opts } : opts), type: NOTIFICATION_TYPES.WARNING })
  },
  info(opts) {
    return pushMiniAppToast({ ...(typeof opts === 'string' ? { title: opts } : opts), type: NOTIFICATION_TYPES.INFO })
  },
  points(opts) {
    return pushMiniAppToast({ ...(typeof opts === 'string' ? { title: opts } : opts), type: NOTIFICATION_TYPES.POINTS })
  },
  dismiss(idOrKey) {
    dismissMiniAppToast(idOrKey)
  },
  clear() {
    clearMiniAppToasts()
  },
}
