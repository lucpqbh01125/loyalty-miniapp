import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { apiRequest, registerApiContextProvider } from '@/api/http.client'
import { pushToast, toastStore } from '@/stores/toast.store'

describe('Toast deduplication between local actions and SSE', () => {
  const originalFetch = globalThis.fetch

  beforeEach(() => {
    vi.useFakeTimers()
    vi.setSystemTime(new Date('2026-12-22T10:00:00.000Z'))
    toastStore.items.splice(0, toastStore.items.length)
    registerApiContextProvider(() => ({
      tenantId: 'tenant-1',
      roleTokens: { MERCHANT_ADMIN: 'jwt-admin-token' },
      locale: 'vi',
    }))
  })

  afterEach(() => {
    vi.useRealTimers()
    globalThis.fetch = originalFetch
    toastStore.items.splice(0, toastStore.items.length)
    vi.restoreAllMocks()
  })

  it('suppresses SSE toast when SSE arrives while a mutation request is in flight', async () => {
    let resolveFetch
    globalThis.fetch = vi.fn(
      () =>
        new Promise((resolve) => {
          resolveFetch = resolve
        })
    )

    const pending = apiRequest('/v1/pos/checkout', {
      method: 'POST',
      body: { items: [] },
      role: 'POS_CASHIER',
    })

    // Backend emits SSE before HTTP response finishes
    pushToast({
      title: 'Tích điểm thành công',
      message: 'BILL-001',
      type: 'points',
      pointsDelta: 15,
      source: 'sse',
    })
    expect(toastStore.items).toHaveLength(0)

    resolveFetch({
      ok: true,
      status: 200,
      headers: new Headers(),
      json: async () => ({ success: true, data: { bill_number: 'BILL-001', points_earned: 15 } }),
    })
    await pending

    // View shows its own action toast after await resolves
    pushToast({
      title: 'Tích điểm thành công · BILL-001',
      message: 'Đã thanh toán hóa đơn BILL-001',
      type: 'points',
      pointsDelta: 15,
    })

    expect(toastStore.items).toHaveLength(1)
    expect(toastStore.items[0].title).toBe('Tích điểm thành công · BILL-001')
  })

  it('suppresses delayed SSE toast shortly after a mutation completes', async () => {
    globalThis.fetch = vi.fn().mockResolvedValue({
      ok: true,
      status: 200,
      headers: new Headers(),
      json: async () => ({ success: true, data: {} }),
    })

    await apiRequest('/v1/portal/points/adjust', {
      method: 'POST',
      body: { points_delta: 20 },
      role: 'MERCHANT_ADMIN',
    })

    pushToast({
      title: 'Điều chỉnh điểm',
      message: 'Đã cộng +20 điểm',
      type: 'points',
      pointsDelta: 20,
    })

    vi.advanceTimersByTime(500)

    pushToast({
      title: 'Điều chỉnh điểm',
      message: 'Manual adjust',
      type: 'points',
      pointsDelta: 20,
      source: 'sse',
    })

    expect(toastStore.items).toHaveLength(1)
    expect(toastStore.items[0].message).toBe('Đã cộng +20 điểm')
  })

  it('allows SSE toast when no local mutation is active or recent', () => {
    vi.advanceTimersByTime(3000)

    pushToast({
      title: 'Tích điểm thành công',
      message: 'Open API EXT-999',
      type: 'points',
      pointsDelta: 30,
      source: 'sse',
    })

    expect(toastStore.items).toHaveLength(1)
    expect(toastStore.items[0].message).toBe('Open API EXT-999')
  })
})
