import fs from 'node:fs'
import path from 'node:path'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { apiRequest, registerApiContextProvider } from '@/api/http.client'
import {
  clearMiniAppToasts,
  miniAppNotifyStore,
  notify,
  resolveMiniAppToast,
} from '@/services/miniappNotification.service'

const srcRoot = path.resolve(process.cwd(), 'src')

describe('Mini App Notification System & Deduplication', () => {
  const originalFetch = globalThis.fetch

  beforeEach(() => {
    vi.useFakeTimers()
    vi.setSystemTime(new Date('2026-12-23T08:00:00.000Z'))
    clearMiniAppToasts()
    registerApiContextProvider(() => ({
      tenantId: 'tenant-1',
      roleTokens: { CUSTOMER: 'jwt-customer-token' },
      locale: 'vi',
    }))
  })

  afterEach(() => {
    vi.useRealTimers()
    globalThis.fetch = originalFetch
    clearMiniAppToasts()
    vi.restoreAllMocks()
  })

  it('shows only one compact toast at a time and auto-dismisses', () => {
    notify.success({ title: 'Đã lưu', actionKey: 'save:1' })
    expect(miniAppNotifyStore.current).not.toBeNull()
    expect(resolveMiniAppToast(miniAppNotifyStore.current).text).toBe('Đã lưu')

    // Second different action replaces current so Mobile never stacks multiple banners
    notify.info({ title: 'Đã sao chép mã', actionKey: 'copy:1' })
    expect(resolveMiniAppToast(miniAppNotifyStore.current).text).toBe('Đã sao chép mã')
    expect(miniAppNotifyStore.queue).toHaveLength(0)

    vi.advanceTimersByTime(2100)
    expect(miniAppNotifyStore.current).toBeNull()
  })

  it('deduplicates by actionKey or dedupKey even when text differs', () => {
    const id1 = notify.success({
      title: 'Cập nhật thành công',
      actionKey: 'profile:update',
    })
    const id2 = notify.success({
      title: 'Thông tin cá nhân đã được cập nhật',
      actionKey: 'profile:update',
    })

    expect(id1).not.toBeNull()
    expect(id2).toBeNull()
    expect(resolveMiniAppToast(miniAppNotifyStore.current).text).toBe('Cập nhật thành công')
    expect(miniAppNotifyStore.queue).toHaveLength(0)
  })

  it('prevents contradicting Success and Error for the same actionKey', () => {
    notify.success({ title: 'Đặt hàng thành công', actionKey: 'order:create' })
    expect(miniAppNotifyStore.current.type).toBe('success')

    notify.error({ title: 'Không thể đặt hàng', actionKey: 'order:create' })
    expect(miniAppNotifyStore.current.type).toBe('error')
    expect(miniAppNotifyStore.queue).toHaveLength(0)
  })

  it('suppresses SSE toast during and shortly after a Mini App mutation', async () => {
    let resolveFetch
    globalThis.fetch = vi.fn(
      () =>
        new Promise((resolve) => {
          resolveFetch = resolve
        })
    )

    const pending = apiRequest('/v1/app/bills/claim', {
      method: 'POST',
      body: { claim_code: 'CLM-123' },
      role: 'CUSTOMER',
    })

    // SSE arrives before HTTP response finishes
    const sseId = notify.points({
      title: 'Nhận điểm thành công',
      pointsDelta: 25,
      dedupKey: 'bill:BILL-123',
      source: 'sse',
    })
    expect(sseId).toBeNull()
    expect(miniAppNotifyStore.current).toBeNull()

    resolveFetch({
      ok: true,
      status: 200,
      headers: new Headers(),
      json: async () => ({ success: true, data: { bill_number: 'BILL-123', points_earned: 25 } }),
    })
    await pending

    notify.points({
      title: 'Bạn đã nhận được 25 điểm',
      pointsDelta: 25,
      actionKey: 'bill:claim:BILL-123',
    })
    expect(miniAppNotifyStore.current).not.toBeNull()
    expect(resolveMiniAppToast(miniAppNotifyStore.current).text).toBe('Bạn đã nhận được 25 điểm')
  })

  it('keeps customer-app isolated from Desktop Web BaseToastStack and pushToast', () => {
    const customerDir = path.join(srcRoot, 'views/customer-app')
    const files = fs.readdirSync(customerDir).filter((f) => f.endsWith('.vue'))
    for (const file of files) {
      const content = fs.readFileSync(path.join(customerDir, file), 'utf8')
      expect(content, `${file} must not import pushToast`).not.toContain('pushToast')
      expect(content, `${file} must not import BaseToastStack`).not.toContain('BaseToastStack')
    }

    const shell = fs.readFileSync(path.join(customerDir, 'CustomerAppShell.vue'), 'utf8')
    expect(shell).toContain('MiniAppToast')
    expect(shell).not.toContain('toastStore.items')

    const appVue = fs.readFileSync(path.join(srcRoot, 'App.vue'), 'utf8')
    expect(appVue).toContain('showWebToastStack')
    expect(appVue).toContain('clearMiniAppToasts')
  })
})
