import fs from 'node:fs'
import path from 'node:path'
import { effectScope, ref } from 'vue'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { useCountUp } from '@/composables/useCountUp'
import { useDelayedLoading } from '@/composables/useDelayedLoading'
import { appApi } from '@/api'
import { registerApiContextProvider } from '@/api/http.client'
import { fetchAppHomeData, platformStore } from '@/stores/platform.store'
import { workspaceStore } from '@/stores/workspace.store'

const srcRoot = path.resolve(process.cwd(), 'src')

describe('Mini App Motion, Delayed Skeleton, CountUp & Redemption Guards', () => {
  const originalFetch = globalThis.fetch
  const originalRaf = globalThis.requestAnimationFrame
  const originalCancelRaf = globalThis.cancelAnimationFrame
  const originalWindow = globalThis.window

  beforeEach(() => {
    vi.useFakeTimers()
  })

  afterEach(() => {
    vi.useRealTimers()
    globalThis.fetch = originalFetch
    globalThis.requestAnimationFrame = originalRaf
    globalThis.cancelAnimationFrame = originalCancelRaf
    globalThis.window = originalWindow
    platformStore.appHome = null
    platformStore.appHomeLoading = false
    platformStore.appHomeError = ''
    workspaceStore.activeTenantId = null
    vi.restoreAllMocks()
  })

  it('useDelayedLoading prevents skeleton flash for 80ms responses and shows skeleton at 200ms', async () => {
    const loading = ref(true)
    let showSkeleton
    const scope = effectScope()
    scope.run(() => {
      showSkeleton = useDelayedLoading(loading)
    })

    // 80ms fast response: skeleton never appears
    vi.advanceTimersByTime(80)
    expect(showSkeleton.value).toBe(false)
    loading.value = false
    await Promise.resolve()
    vi.advanceTimersByTime(300)
    expect(showSkeleton.value).toBe(false)

    // 800ms slow response: skeleton appears at 200ms and clears when done
    loading.value = true
    await Promise.resolve()
    vi.advanceTimersByTime(199)
    expect(showSkeleton.value).toBe(false)
    vi.advanceTimersByTime(1)
    expect(showSkeleton.value).toBe(true)

    loading.value = false
    await Promise.resolve()
    expect(showSkeleton.value).toBe(false)
    scope.stop()
  })

  it('useCountUp handles zero balance and consecutive updates ending at latest balance', async () => {
    const rafCallbacks = new Map()
    let nextId = 1
    let nowMs = 1000
    vi.spyOn(performance, 'now').mockImplementation(() => nowMs)
    globalThis.requestAnimationFrame = vi.fn((cb) => {
      const id = nextId++
      rafCallbacks.set(id, cb)
      return id
    })
    globalThis.cancelAnimationFrame = vi.fn((id) => {
      rafCallbacks.delete(id)
    })
    globalThis.window = {
      matchMedia: () => ({ matches: false }),
    }

    const points = ref(0)
    let shown
    const scope = effectScope()
    scope.run(() => {
      shown = useCountUp(() => points.value, 450)
    })

    // Initial 0 renders immediately
    expect(shown.value).toBe(0)

    // First update to 1250
    points.value = 1250
    await Promise.resolve()
    expect(rafCallbacks.size).toBe(1)

    // Advance halfway (225ms)
    nowMs = 1225
    const firstCb = [...rafCallbacks.values()][0]
    rafCallbacks.clear()
    firstCb(nowMs)
    expect(shown.value).toBeGreaterThan(0)
    expect(shown.value).toBeLessThan(1250)

    // Consecutive update to 1050 mid-flight cancels prior animation and ends at 1050
    points.value = 1050
    await Promise.resolve()
    expect(globalThis.cancelAnimationFrame).toHaveBeenCalled()

    nowMs = 1675
    const secondCb = [...rafCallbacks.values()][0]
    rafCallbacks.clear()
    secondCb(nowMs)
    expect(shown.value).toBe(1050)
    scope.stop()
  })

  it('useCountUp jumps immediately when prefers-reduced-motion is enabled', async () => {
    globalThis.window = {
      matchMedia: () => ({ matches: true }),
    }
    const points = ref(1250)
    let shown
    const scope = effectScope()
    scope.run(() => {
      shown = useCountUp(() => points.value, 450)
    })

    points.value = 1050
    await Promise.resolve()
    expect(shown.value).toBe(1050)
    scope.stop()
  })

  it('fetchAppHomeData discards late response from previous tenant on rapid switch', async () => {
    let resolveFirst
    let callCount = 0
    registerApiContextProvider(() => ({
      tenantId: workspaceStore.activeTenantId,
      roleTokens: { CUSTOMER: 'jwt-cust' },
      locale: 'vi',
    }))

    globalThis.fetch = vi.fn(() => {
      callCount += 1
      if (callCount === 1) {
        return new Promise((resolve) => {
          resolveFirst = resolve
        })
      }
      return Promise.resolve({
        ok: true,
        status: 200,
        headers: new Headers(),
        json: async () => ({
          success: true,
          data: { tenant: { id: 'tenant-b' }, member: { id: 'mbr-b', available_points: 500 } },
        }),
      })
    })

    workspaceStore.activeTenantId = 'tenant-a'
    const reqA = fetchAppHomeData()

    workspaceStore.activeTenantId = 'tenant-b'
    const reqB = fetchAppHomeData()
    await reqB

    resolveFirst({
      ok: true,
      status: 200,
      headers: new Headers(),
      json: async () => ({
        success: true,
        data: { tenant: { id: 'tenant-a' }, member: { id: 'mbr-a', available_points: 9999 } },
      }),
    })
    await reqA

    expect(platformStore.appHome?.tenant?.id).toBe('tenant-b')
    expect(platformStore.appHome?.member?.available_points).toBe(500)
  })

  it('appApi.reserveRedemption forwards X-Idempotency-Key for duplicate-submit protection', async () => {
    registerApiContextProvider(() => ({
      tenantId: 'tenant-1',
      roleTokens: { CUSTOMER: 'jwt-cust' },
      locale: 'vi',
    }))

    globalThis.fetch = vi.fn().mockResolvedValue({
      ok: true,
      status: 200,
      headers: new Headers(),
      json: async () => ({ success: true, data: { id: 'rdm-1', one_time_code: 'VCH-01' } }),
    })

    await appApi.reserveRedemption('rw-1', 'rdm-key-123')
    const [, init] = globalThis.fetch.mock.calls[0]
    expect(init.headers['X-Idempotency-Key']).toBe('rdm-key-123')
  })

  it('implements pressable, scaleX tier bar, TransitionGroup rewards, and reduced-motion guards', () => {
    const componentsCss = fs.readFileSync(path.join(srcRoot, 'styles/components.css'), 'utf8')
    expect(componentsCss).toContain('.pressable')
    expect(componentsCss).toContain('scale(0.97)')

    const memberCard = fs.readFileSync(
      path.join(srcRoot, 'components/shared/DigitalMemberCard.vue'),
      'utf8'
    )
    expect(memberCard).toContain('scaleX(')
    expect(memberCard).toContain('tier-spark-burst')
    expect(memberCard).toContain('role="status"')

    const rewardsTab = fs.readFileSync(
      path.join(srcRoot, 'views/customer-app/RewardsTab.vue'),
      'utf8'
    )
    expect(rewardsTab).toContain('TransitionGroup')
    expect(rewardsTab).toContain('redeem-check-draw')
    expect(rewardsTab).toContain('reconcileRedemption')

    const walletTab = fs.readFileSync(
      path.join(srcRoot, 'views/customer-app/WalletTab.vue'),
      'utf8'
    )
    expect(walletTab).toContain('wallet-seg-indicator')

    const qrSheet = fs.readFileSync(
      path.join(srcRoot, 'views/customer-app/MemberQrSheet.vue'),
      'utf8'
    )
    expect(qrSheet).toContain('qr-fade')
  })
})
