import fs from 'node:fs'
import path from 'node:path'
import { afterEach, describe, expect, it } from 'vitest'
import { i18nState, setLocale, t, te } from '@/i18n'
import {
  formatNotifTime,
  markAllNotificationsRead,
  markNotificationAsRead,
  notificationStore,
  pushNotification,
  resetNotifications,
  resolveNotification,
  unreadNotificationCount,
} from '@/stores/notification.store'

const srcRoot = path.resolve(process.cwd(), 'src')

function readSrc(relPath) {
  return fs.readFileSync(path.join(srcRoot, relPath), 'utf8')
}

describe('Foxgo i18n, Top-Right Toast, 2-in-1 Combobox & Notification Module', () => {
  afterEach(() => {
    setLocale('vi')
    resetNotifications()
  })

  it('switches between vi and en locales with interpolation and safe fallback', () => {
    setLocale('vi')
    expect(i18nState.locale).toBe('vi')
    expect(te('notification.title')).toBe(true)
    expect(t('notification.unreadCount', { count: 4 })).toBe('4 mới')
    expect(
      t('notification.templates.pointsEarnedMsg', { bill: 'BILL-101', points: '+18' })
    ).toContain('BILL-101')

    setLocale('en')
    expect(i18nState.locale).toBe('en')
    expect(t('notification.title')).toBe('Notifications')
    expect(t('notification.unreadCount', { count: 4 })).toBe('4 new')
    expect(t('notification.templates.pointsEarnedMsg', { bill: 'BILL-101', points: '+18' })).toBe(
      'Bill BILL-101 credited +18 pts to the member wallet.'
    )
    expect(t('non.existent.key', {}, 'Safe Fallback')).toBe('Safe Fallback')
  })

  it('pushes notifications, deduplicates by dedupKey, tracks unread count, and re-translates on locale change', () => {
    resetNotifications()
    const initialUnread = unreadNotificationCount.value

    const first = pushNotification({
      type: 'points_earned',
      titleKey: 'notification.templates.pointsEarnedTitle',
      messageKey: 'notification.templates.pointsEarnedMsg',
      params: { bill: 'BILL-CO-103', points: '+18' },
      refCode: 'BILL-CO-103',
      dedupKey: 'bill:BILL-CO-103',
    })
    expect(first).not.toBeNull()
    expect(unreadNotificationCount.value).toBe(initialUnread + 1)

    // Duplicate event within 2.5s window should be ignored
    const duplicate = pushNotification({
      type: 'points_earned',
      titleKey: 'notification.templates.pointsEarnedTitle',
      messageKey: 'notification.templates.pointsEarnedMsg',
      params: { bill: 'BILL-CO-103', points: '+18' },
      dedupKey: 'bill:BILL-CO-103',
    })
    expect(duplicate).toBeNull()
    expect(unreadNotificationCount.value).toBe(initialUnread + 1)

    // Reactive i18n resolution
    setLocale('vi')
    expect(resolveNotification(first).title).toBe('Thanh toán & Cộng điểm thành công')
    setLocale('en')
    expect(resolveNotification(first).title).toBe('Checkout & Points Credited')

    markNotificationAsRead(first.id)
    expect(unreadNotificationCount.value).toBe(initialUnread)

    markAllNotificationsRead()
    expect(unreadNotificationCount.value).toBe(0)
    expect(notificationStore.items.every((i) => i.isRead)).toBe(true)
  })

  it('positions Foxgo Toast at top-right, provides 2-in-1 VSelect combobox, and mounts VLanguage + NotificationBellPanel in AppHeader', () => {
    const toastSfc = readSrc('components/base/BaseToastStack.vue')
    expect(toastSfc).toContain('top: calc(var(--sysbar-height) + 0.8571rem);')
    expect(toastSfc).not.toContain('bottom: 1.2857rem;')

    const vSelect = readSrc('components/ui/VSelect.vue')
    expect(vSelect).toContain('searchable: { type: Boolean, default: true }')
    expect(vSelect).toContain('role="combobox"')
    expect(vSelect).toContain('splitHighlight')
    expect(vSelect).not.toContain('v-html')

    const vInput = readSrc('components/ui/VInput.vue')
    expect(vInput).toContain('v-input__chevron-btn')
    expect(vInput).not.toContain('v-html')

    const header = readSrc('components/layout/AppHeader.vue')
    expect(header).toContain('VLanguage')
    expect(header).toContain('NotificationBellPanel')

    const appVue = readSrc('App.vue')
    expect(appVue).toContain('NotificationCenterModal')
  })

  it('computes relative notification time via referenceTime and reactive nowTick clock', () => {
    const baseMs = Date.UTC(2026, 11, 16, 12, 0, 0)
    const fiveMinsEarlier = new Date(baseMs - 5 * 60 * 1000).toISOString()

    setLocale('vi')
    expect(formatNotifTime(fiveMinsEarlier, baseMs)).toBe('5 phút trước')

    setLocale('en')
    expect(formatNotifTime(fiveMinsEarlier, baseMs)).toBe('5m ago')

    notificationStore.nowTick = baseMs + 2 * 60 * 60 * 1000
    expect(formatNotifTime(fiveMinsEarlier)).toBe('2h ago')
  })
})
