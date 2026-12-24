import { reactive } from 'vue'
import { t } from '@/i18n'

let seq = 1
let lastActionToastAt = 0
let lastMutationEndedAt = 0
let activeMutationCount = 0
const recentToastKeys = new Set()

export function beginMutationToastSuppression() {
  activeMutationCount += 1
}

export function endMutationToastSuppression() {
  activeMutationCount = Math.max(0, activeMutationCount - 1)
  lastMutationEndedAt = Date.now()
}

export function isSseToastSuppressed() {
  const now = Date.now()
  return (
    activeMutationCount > 0 ||
    now - lastActionToastAt < 2500 ||
    now - lastMutationEndedAt < 2500
  )
}

export function markLocalActionToast() {
  lastActionToastAt = Date.now()
}

function isDuplicateToast(type, title, message) {
  const key = `${type}::${title}::${message}`
  if (recentToastKeys.has(key)) return true
  recentToastKeys.add(key)
  setTimeout(() => {
    recentToastKeys.delete(key)
  }, 500)
  return false
}

export const toastStore = reactive({
  items: [],
})

export function resolveToast(item) {
  if (!item) return { title: '', message: '' }
  const params = item.params || {}
  return {
    title: item.titleKey ? t(item.titleKey, params, item.title) : item.title || '',
    message: item.messageKey ? t(item.messageKey, params, item.message) : item.message || '',
  }
}

export function pushToast({
  title = '',
  message = '',
  titleKey = '',
  messageKey = '',
  params = {},
  type = 'info',
  pointsDelta = null,
  durationMs = 4200,
  source = 'action',
} = {}) {
  const now = Date.now()
  if (
    source === 'sse' &&
    (activeMutationCount > 0 ||
      now - lastActionToastAt < 2500 ||
      now - lastMutationEndedAt < 2500)
  ) {
    return
  }
  if (source !== 'sse') {
    lastActionToastAt = now
  }
  const dedupTitle = titleKey || title
  const dedupMsg = messageKey || message
  if (isDuplicateToast(type, dedupTitle, dedupMsg)) {
    return
  }
  const id = seq++
  toastStore.items.unshift({
    id,
    title,
    message,
    titleKey,
    messageKey,
    params,
    type,
    pointsDelta,
    durationMs,
  })
  if (toastStore.items.length > 4) {
    toastStore.items.pop()
  }
  setTimeout(() => {
    dismissToast(id)
  }, durationMs)
}

export function dismissToast(id) {
  const idx = toastStore.items.findIndex((item) => item.id === id)
  if (idx !== -1) {
    toastStore.items.splice(idx, 1)
  }
}
