import { computed, reactive } from 'vue'
import { t } from '@/i18n'

const MAX_ITEMS = 50
const CHANNEL_NAME = 'primera_foxgo_noti_v1'
const BASE_DOC_TITLE = 'PrimeraLabs Loyalty'

const dedupCache = new Map()
let channel = null
let clockTimer = null
let visibilityHandler = null

function createInitialNotifications() {
  const now = Date.now()
  return [
    {
      id: 'notif-ops-1',
      type: 'inventory_updated',
      category: 'system',
      tone: 'warning',
      titleKey: 'notification.templates.lowStockAlertTitle',
      messageKey: 'notification.templates.lowStockAlertMsg',
      params: {},
      fallbackTitle: '',
      fallbackMessage: '',
      isRead: false,
      createdAt: new Date(now - 30 * 1000).toISOString(),
      area: 'portal',
      section: 'catalog_inventory',
      refCode: '',
    },
    {
      id: 'notif-ops-2',
      type: 'points_earned',
      category: 'transaction',
      tone: 'fox',
      titleKey: 'notification.templates.recentActivityTitle',
      messageKey: 'notification.templates.recentActivityMsg',
      params: {},
      fallbackTitle: '',
      fallbackMessage: '',
      isRead: false,
      createdAt: new Date(now - 5 * 60 * 1000).toISOString(),
      area: 'portal',
      section: 'overview',
      refCode: '',
    },
  ]
}

export const notificationStore = reactive({
  items: createInitialNotifications(),
  bellPulse: 0,
  centerOpen: false,
  detailItem: null,
  nowTick: Date.now(),
})

function startNotificationClock() {
  if (typeof window === 'undefined' || clockTimer) return
  clockTimer = window.setInterval(() => {
    if (typeof document !== 'undefined' && document.hidden) return
    notificationStore.nowTick = Date.now()
  }, 60000)
  if (typeof document !== 'undefined') {
    visibilityHandler = () => {
      if (!document.hidden) {
        notificationStore.nowTick = Date.now()
      }
    }
    document.addEventListener('visibilitychange', visibilityHandler)
  }
}

export function stopNotificationClock() {
  if (clockTimer && typeof window !== 'undefined') {
    window.clearInterval(clockTimer)
    clockTimer = null
  }
  if (visibilityHandler && typeof document !== 'undefined') {
    document.removeEventListener('visibilitychange', visibilityHandler)
    visibilityHandler = null
  }
}

export const unreadNotificationCount = computed(
  () => notificationStore.items.filter((item) => !item.isRead).length
)

function syncTabTitle() {
  if (typeof document === 'undefined') return
  const count = unreadNotificationCount.value
  document.title = count > 0 ? `(${count > 99 ? '99+' : count}) ${BASE_DOC_TITLE}` : BASE_DOC_TITLE
}

function initBroadcastChannel() {
  if (channel || typeof BroadcastChannel === 'undefined') return
  try {
    channel = new BroadcastChannel(CHANNEL_NAME)
    channel.onmessage = (event) => {
      const msg = event?.data
      if (!msg || typeof msg !== 'object') return
      if (msg.kind === 'PUSH' && msg.item) {
        if (!notificationStore.items.some((x) => x.id === msg.item.id)) {
          notificationStore.items.unshift(msg.item)
          if (notificationStore.items.length > MAX_ITEMS) {
            notificationStore.items.length = MAX_ITEMS
          }
          notificationStore.bellPulse += 1
          syncTabTitle()
        }
      } else if (msg.kind === 'MARK_ALL_READ') {
        notificationStore.items.forEach((item) => {
          item.isRead = true
        })
        syncTabTitle()
      } else if (msg.kind === 'MARK_READ' && msg.id) {
        const found = notificationStore.items.find((x) => x.id === msg.id)
        if (found) found.isRead = true
        syncTabTitle()
      }
    }
  } catch {
    channel = null
  }
}

initBroadcastChannel()
startNotificationClock()
syncTabTitle()

function broadcast(payload) {
  if (!channel) return
  try {
    channel.postMessage(payload)
  } catch {
    // ignore cross-tab broadcast errors
  }
}

export function resolveNotification(item) {
  if (!item) return { title: '', message: '' }
  return {
    title: item.titleKey
      ? t(item.titleKey, item.params || {}, item.fallbackTitle || '')
      : item.fallbackTitle || '',
    message: item.messageKey
      ? t(item.messageKey, item.params || {}, item.fallbackMessage || '')
      : item.fallbackMessage || '',
  }
}

export function formatNotifTime(isoDate, referenceTime = notificationStore.nowTick) {
  if (!isoDate) return t('notification.justNow')
  const ts = new Date(isoDate).getTime()
  if (Number.isNaN(ts)) return t('notification.justNow')
  const refMs = Number.isFinite(Number(referenceTime)) ? Number(referenceTime) : Date.now()
  const diffSec = Math.max(0, Math.floor((refMs - ts) / 1000))
  if (diffSec < 60) return t('notification.justNow')
  const mins = Math.floor(diffSec / 60)
  if (mins < 60) return t('notification.minsAgo', { n: mins })
  const hours = Math.floor(mins / 60)
  if (hours < 24) return t('notification.hoursAgo', { n: hours })
  const days = Math.floor(hours / 24)
  return t('notification.daysAgo', { n: days })
}

export function pushNotification({
  type = 'system_announcement',
  category = 'transaction',
  tone = 'fox',
  titleKey = null,
  messageKey = null,
  params = {},
  fallbackTitle = '',
  fallbackMessage = '',
  area = 'portal',
  section = 'overview',
  refCode = '',
  dedupKey = '',
} = {}) {
  const now = Date.now()
  if (dedupKey) {
    const prev = dedupCache.get(dedupKey)
    if (prev && now - prev < 2500) {
      return null
    }
    dedupCache.set(dedupKey, now)
  }

  const entry = {
    id: `noti-${now}-${Math.random().toString(36).slice(2, 6)}`,
    type,
    category,
    tone,
    titleKey,
    messageKey,
    params,
    fallbackTitle,
    fallbackMessage,
    isRead: false,
    createdAt: new Date(now).toISOString(),
    area,
    section,
    refCode,
  }

  notificationStore.items.unshift(entry)
  if (notificationStore.items.length > MAX_ITEMS) {
    notificationStore.items.length = MAX_ITEMS
  }
  notificationStore.bellPulse += 1
  syncTabTitle()
  broadcast({ kind: 'PUSH', item: entry })
  return entry
}

export function markNotificationAsRead(id) {
  const found = notificationStore.items.find((item) => item.id === id)
  if (!found || found.isRead) return
  found.isRead = true
  syncTabTitle()
  broadcast({ kind: 'MARK_READ', id })
}

export function markAllNotificationsRead() {
  notificationStore.items.forEach((item) => {
    item.isRead = true
  })
  syncTabTitle()
  broadcast({ kind: 'MARK_ALL_READ' })
}

export function removeNotification(id) {
  const idx = notificationStore.items.findIndex((item) => item.id === id)
  if (idx !== -1) {
    notificationStore.items.splice(idx, 1)
    syncTabTitle()
  }
}

export function clearReadNotifications() {
  notificationStore.items = notificationStore.items.filter((item) => !item.isRead)
  syncTabTitle()
}

export function openNotificationCenter() {
  notificationStore.centerOpen = true
}

export function closeNotificationCenter() {
  notificationStore.centerOpen = false
}

export function openNotificationDetail(item) {
  if (!item) return
  markNotificationAsRead(item.id)
  notificationStore.detailItem = item
}

export function closeNotificationDetail() {
  notificationStore.detailItem = null
}

export function resetNotifications() {
  dedupCache.clear()
  notificationStore.items = createInitialNotifications()
  notificationStore.detailItem = null
  syncTabTitle()
}
