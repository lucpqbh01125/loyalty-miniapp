import { onBeforeUnmount, watch } from 'vue'
import { REALTIME_EVENTS, ROLES, getPlanLabel } from '@/constants'
import { t } from '@/i18n'
import {
  bootstrapWorkspace,
  bumpSyncTick,
  updateActiveTenantWhitelabelLocally,
  workspaceStore,
} from '@/stores/workspace.store'
import { fetchAppHomeData } from '@/stores/platform.store'
import { pushNotification, resetNotifications } from '@/stores/notification.store'
import { pushToast } from '@/stores/toast.store'
import { notify } from '@/services/miniappNotification.service'
import { isNativeZaloMiniAppMode } from '@/services/zalo.bridge'

function emitRealtimeToast(opts) {
  const isMiniApp =
    isNativeZaloMiniAppMode() || workspaceStore.activeRole === ROLES.CUSTOMER
  if (isMiniApp) {
    const fn = notify[opts.type] || notify.info
    fn({
      title: opts.title,
      message: opts.message,
      pointsDelta: opts.pointsDelta ?? null,
      dedupKey: opts.dedupKey || '',
      actionKey: opts.actionKey || '',
      source: 'sse',
    })
    return
  }
  pushToast({ ...opts, source: 'sse' })
}

export function useRealtimeSync() {
  let eventSource = null

  function disconnect() {
    if (eventSource) {
      eventSource.close()
      eventSource = null
    }
  }

  function handleEvent(eventName, rawEvent) {
    let parsed
    try {
      parsed = JSON.parse(rawEvent.data || '{}')
    } catch {
      return
    }
    const payload = parsed.payload || {}

    if (eventName === 'points.earned') {
      const delta = Number(payload.points_delta || 0)
      const refCode = payload.bill_number || payload.external_order_id || 'LEDGER'
      const label = payload.bill_number
        ? `${payload.bill_number}`
        : payload.external_order_id
          ? `Open API ${payload.external_order_id}`
          : payload.reason || 'Ledger'

      emitRealtimeToast({
        title:
          delta >= 0
            ? t('notification.templates.pointsEarnedTitle')
            : t('notification.templates.pointsAdjustedTitle'),
        message: label,
        type: delta >= 0 ? 'points' : 'warning',
        pointsDelta: delta,
        dedupKey: payload.bill_number ? `bill:${payload.bill_number}` : `pts:${refCode}:${delta}`,
      })

      pushNotification({
        type: delta >= 0 ? 'points_earned' : 'points_adjusted',
        category: 'transaction',
        tone: delta >= 0 ? 'fox' : 'warning',
        titleKey:
          delta >= 0
            ? 'notification.templates.pointsEarnedTitle'
            : 'notification.templates.pointsAdjustedTitle',
        messageKey:
          delta >= 0
            ? 'notification.templates.pointsEarnedMsg'
            : 'notification.templates.pointsAdjustedMsg',
        params: {
          bill: label,
          points: delta >= 0 ? `+${delta}` : String(delta),
          reason: payload.reason || 'Manual',
        },
        area: payload.bill_number ? 'pos' : 'portal',
        section: payload.bill_number ? 'bills' : 'points_rules',
        refCode,
        dedupKey: payload.bill_number ? `bill:${payload.bill_number}` : `pts:${refCode}:${delta}`,
      })

      fetchAppHomeData()
      bumpSyncTick()
    } else if (eventName === 'redemption.reserved') {
      const code = payload.one_time_code || ''
      pushNotification({
        type: 'redemption_reserved',
        category: 'transaction',
        tone: 'warning',
        titleKey: 'notification.templates.redemptionReservedTitle',
        messageKey: 'notification.templates.redemptionReservedMsg',
        params: {
          reward: payload.reward_name || 'Voucher',
          code,
        },
        area: 'pos',
        section: 'redeem',
        refCode: code,
        dedupKey: code ? `rdm-res:${code}` : '',
      })
      bumpSyncTick()
      fetchAppHomeData()
    } else if (eventName === 'redemption.confirmed') {
      const code = payload.one_time_code || ''
      emitRealtimeToast({
        title: t('notification.templates.redemptionConfirmedTitle'),
        message: `${payload.reward_name || 'Reward'} (${code})`,
        type: 'success',
        dedupKey: code ? `rdm:${code}` : '',
      })
      pushNotification({
        type: 'redemption_confirmed',
        category: 'transaction',
        tone: 'success',
        titleKey: 'notification.templates.redemptionConfirmedTitle',
        messageKey: 'notification.templates.redemptionConfirmedMsg',
        params: {
          reward: payload.reward_name || 'Reward',
          code,
        },
        area: 'pos',
        section: 'redeem',
        refCode: code,
        dedupKey: code ? `rdm:${code}` : '',
      })
      fetchAppHomeData()
      bumpSyncTick()
    } else if (eventName === 'redemption.released') {
      const code = payload.one_time_code || ''
      const released = Number(payload.points_released || 0)
      emitRealtimeToast({
        title: t('notification.templates.redemptionReleasedTitle'),
        message: t('notification.templates.redemptionReleasedMsg', { points: released, code }),
        type: 'info',
        dedupKey: code ? `rdm-rel:${code}` : '',
      })
      pushNotification({
        type: 'redemption_released',
        category: 'transaction',
        tone: 'info',
        titleKey: 'notification.templates.redemptionReleasedTitle',
        messageKey: 'notification.templates.redemptionReleasedMsg',
        params: { points: released, code },
        area: 'portal',
        section: 'points_rules',
        refCode: code,
        dedupKey: code ? `rdm-rel:${code}` : '',
      })
      fetchAppHomeData()
      bumpSyncTick()
    } else if (eventName === 'bill.refunded') {
      const bill = payload.bill_number || ''
      const delta = payload.points_delta || 0
      emitRealtimeToast({
        title: t('notification.templates.billRefundedTitle'),
        message: t('notification.templates.billRefundedMsg', { bill, points: delta }),
        type: 'warning',
        dedupKey: bill ? `refund:${bill}` : '',
      })
      pushNotification({
        type: 'bill_refunded',
        category: 'transaction',
        tone: 'warning',
        titleKey: 'notification.templates.billRefundedTitle',
        messageKey: 'notification.templates.billRefundedMsg',
        params: { bill, points: delta },
        area: 'pos',
        section: 'bills',
        refCode: bill,
        dedupKey: bill ? `refund:${bill}` : '',
      })
      fetchAppHomeData()
      bumpSyncTick()
    } else if (eventName === 'whitelabel.updated') {
      updateActiveTenantWhitelabelLocally(payload.whitelabel_config, payload.saas_plan)
      pushNotification({
        type: 'system_announcement',
        category: 'system',
        tone: 'info',
        titleKey: 'notification.templates.whitelabelUpdatedTitle',
        messageKey: 'notification.templates.whitelabelUpdatedMsg',
        params: { plan: getPlanLabel(payload.saas_plan || 'BUSINESS') },
        area: 'portal',
        section: 'whitelabel',
        refCode: payload.saas_plan || 'BRAND',
        dedupKey: `wl:${payload.saas_plan || 'BRAND'}`,
      })
      fetchAppHomeData()
      bumpSyncTick()
    } else if (eventName === 'shift.updated') {
      bumpSyncTick()
    } else if (eventName === 'inventory.updated') {
      bumpSyncTick()
    } else if (eventName === 'platform.updated') {
      bumpSyncTick()
    } else if (eventName === 'workflow.executed') {
      const wfName = payload.workflow_name || payload.workflow_code || 'Workflow'
      const msg = payload.message || ''
      pushNotification({
        type: 'system_announcement',
        category: 'transaction',
        tone: 'fox',
        titleKey: 'notification.templates.workflowExecutedTitle',
        messageKey: 'notification.templates.workflowExecutedMsg',
        params: { name: wfName, message: msg },
        area: 'portal',
        section: 'workflows',
        refCode: payload.workflow_code || 'WF',
      })
      fetchAppHomeData()
      bumpSyncTick()
    } else if (eventName === 'demo.reset') {
      resetNotifications()
      bootstrapWorkspace()
    }
  }

  function connect(tenantId) {
    disconnect()
    if (typeof window !== 'undefined' && window.location.search.includes('nosse=1')) return
    if (!tenantId || typeof EventSource === 'undefined') return
    const apiBase = import.meta.env.VITE_API_BASE_URL || '/api'
    try {
      eventSource = new EventSource(
        `${apiBase}/v1/events/stream?tenant_id=${encodeURIComponent(tenantId)}`
      )
      for (const eventName of REALTIME_EVENTS) {
        eventSource.addEventListener(eventName, (ev) => handleEvent(eventName, ev))
      }
    } catch {
      disconnect()
    }
  }

  watch(
    () => workspaceStore.activeTenantId,
    (tid) => {
      connect(tid)
    },
    { immediate: true }
  )

  onBeforeUnmount(() => {
    disconnect()
  })
}
