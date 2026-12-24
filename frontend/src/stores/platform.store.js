import { reactive } from 'vue'
import { appApi } from '@/api'
import { t } from '@/i18n'
import { workspaceStore } from './workspace.store'

export const platformStore = reactive({
  appHome: null,
  appHomeLoading: false,
  appHomeError: '',
  reservedCount: 0,
})

export function setReservedCount(count) {
  platformStore.reservedCount = Math.max(0, Number(count) || 0)
}

export async function refreshReservedCount() {
  if (!workspaceStore.activeTenantId) {
    setReservedCount(0)
    return
  }
  try {
    const res = await appApi.getWallet()
    const items = Array.isArray(res.data) ? res.data : []
    setReservedCount(items.filter((item) => item.status === 'RESERVED').length)
  } catch {
    // Keep last known badge count on transient errors
  }
}

let homeRequestSeq = 0
let lastTenantId = null

export async function fetchAppHomeData() {
  const targetTenantId = workspaceStore.activeTenantId
  if (!targetTenantId) {
    homeRequestSeq += 1
    lastTenantId = null
    platformStore.appHome = null
    platformStore.appHomeError = ''
    platformStore.appHomeLoading = false
    setReservedCount(0)
    return
  }
  if (lastTenantId !== targetTenantId) {
    platformStore.appHome = null
    platformStore.appHomeError = ''
    setReservedCount(0)
    lastTenantId = targetTenantId
  }
  const seq = ++homeRequestSeq
  platformStore.appHomeLoading = true
  platformStore.appHomeError = ''
  try {
    const res = await appApi.getHome()
    if (seq !== homeRequestSeq || workspaceStore.activeTenantId !== targetTenantId) {
      return
    }
    platformStore.appHome = res.data || null
    if (res.data?.is_guest || !res.data?.member) {
      setReservedCount(0)
    }
  } catch (err) {
    if (seq !== homeRequestSeq || workspaceStore.activeTenantId !== targetTenantId) {
      return
    }
    platformStore.appHomeError = err.message || t('app.shell.loadHomeFailed')
  } finally {
    if (seq === homeRequestSeq) {
      platformStore.appHomeLoading = false
    }
  }
}
