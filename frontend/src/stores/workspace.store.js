import { computed, reactive } from 'vue'
import { ROLES } from '@/constants'
import { i18nState, t } from '@/i18n'
import { registerApiContextProvider } from '@/api/http.client'
import { workspaceApi } from '@/api'
import { pushToast } from './toast.store'
import { clearEnterpriseRequests } from './enterpriseRequest.store'
import {
  markAllNotificationsRead as markAllNotisRead,
  pushNotification,
  unreadNotificationCount as notifUnreadCount,
} from './notification.store'

const ZALO_SESSION_KEY = 'primera_zalo_customer_session_v1'
const THEME_STORAGE_KEY = 'primera_ws_theme_v1'

export function applyWorkspaceTheme() {
  if (typeof document !== 'undefined') {
    document.documentElement.classList.remove('dark')
  }
  try {
    localStorage.setItem(THEME_STORAGE_KEY, 'light')
  } catch {
    // ignore storage errors
  }
}

applyWorkspaceTheme()

export const workspaceStore = reactive({
  initialized: false,
  loading: false,
  bootError: '',
  demoMode: true,
  theme: 'light',
  zaloAppId: '3943211615741207291',
  zaloRedirectUri: '',
  tenants: [],
  activeTenantId: null,
  platformAnchorTenantId: null,
  activeStoreId: null,
  activeMemberId: null,
  isGuestMode: false,
  zaloProfile: null,
  activeRole: ROLES.CUSTOMER,
  isSplitView: false,
  showZaloModal: false,
  posSubTab: 'checkout',
  portalSection: 'overview',
  platformSection: 'overview',
  visitedTabs: {
    portal: ['overview'],
    pos: ['checkout'],
    platform: ['overview'],
  },
  notifications: [],
  sidebarCollapsed: false,
  mobileSidebarOpen: false,
  roleTokens: {
    [ROLES.CUSTOMER]: null,
    [ROLES.STAFF_POS]: null,
    [ROLES.MERCHANT_ADMIN]: null,
    [ROLES.PLATFORM_ADMIN]: null,
  },
  posIncomingMemberQuery: '',
  posIncomingRedemptionCode: '',
  appIncomingClaimCode: '',
  syncTick: 0,
})

registerApiContextProvider(() => ({
  tenantId: workspaceStore.activeTenantId,
  roleTokens: workspaceStore.roleTokens,
  locale: i18nState.locale,
}))

export const activeTenant = computed(() => {
  return workspaceStore.tenants.find((t) => t.id === workspaceStore.activeTenantId) || null
})

export const activeStores = computed(() => {
  const t = activeTenant.value
  return Array.isArray(t?.stores) ? t.stores : []
})

export const activeSampleMembers = computed(() => {
  const t = activeTenant.value
  return Array.isArray(t?.sample_members) ? t.sample_members : []
})

export function bumpSyncTick() {
  workspaceStore.syncTick += 1
}

export function toggleSidebarCollapse() {
  workspaceStore.sidebarCollapsed = !workspaceStore.sidebarCollapsed
}

export function closeMobileSidebar() {
  workspaceStore.mobileSidebarOpen = false
}

export function toggleWorkspaceTheme() {
  workspaceStore.theme = 'light'
  applyWorkspaceTheme()
}

export const unreadNotificationCount = notifUnreadCount

export function markAllNotificationsRead() {
  markAllNotisRead()
}

export function pushWorkspaceNotification({
  title,
  message = '',
  tone = 'fox',
  area = 'portal',
  section = 'overview',
}) {
  pushNotification({
    fallbackTitle: title,
    fallbackMessage: message,
    tone,
    area,
    section,
    category: 'system',
  })
}

export function ensureVisitedTab(area, key) {
  if (!area || !key) return
  if (!Array.isArray(workspaceStore.visitedTabs[area])) {
    workspaceStore.visitedTabs[area] = []
  }
  if (!workspaceStore.visitedTabs[area].includes(key)) {
    workspaceStore.visitedTabs[area].push(key)
  }
}

export function closeVisitedTab(area, key, defaultKey) {
  const list = workspaceStore.visitedTabs[area]
  if (!Array.isArray(list) || key === defaultKey) return defaultKey
  const idx = list.indexOf(key)
  if (idx === -1) return null
  list.splice(idx, 1)
  if (list.length === 0 && defaultKey) {
    list.push(defaultKey)
  }
  return list[Math.max(0, idx - 1)] || defaultKey
}

export function closeOtherVisitedTabs(area, activeKey, defaultKey) {
  const kept = []
  if (defaultKey) kept.push(defaultKey)
  if (activeKey && activeKey !== defaultKey) kept.push(activeKey)
  workspaceStore.visitedTabs[area] = kept
}

export function closeAllVisitedTabs(area, defaultKey) {
  workspaceStore.visitedTabs[area] = defaultKey ? [defaultKey] : []
}

function readStoredZaloSession() {
  try {
    const raw = localStorage.getItem(ZALO_SESSION_KEY) || sessionStorage.getItem(ZALO_SESSION_KEY)
    return raw ? JSON.parse(raw) : null
  } catch {
    return null
  }
}

export function saveZaloCustomerSession({ token, tenantId, member, zaloProfile }) {
  const payload = JSON.stringify({ token, tenantId, member, zaloProfile })
  try {
    localStorage.setItem(ZALO_SESSION_KEY, payload)
    sessionStorage.setItem(ZALO_SESSION_KEY, payload)
  } catch {
    // ignore storage errors
  }
  workspaceStore.activeTenantId = tenantId
  workspaceStore.activeMemberId = member?.id || null
  workspaceStore.isGuestMode = false
  workspaceStore.zaloProfile = zaloProfile || null
  workspaceStore.roleTokens[ROLES.CUSTOMER] = token
  bumpSyncTick()
}

export function clearZaloCustomerSession() {
  try {
    localStorage.removeItem(ZALO_SESSION_KEY)
    sessionStorage.removeItem(ZALO_SESSION_KEY)
  } catch {
    // ignore
  }
  workspaceStore.zaloProfile = null
}

export async function acquireRoleTokensForTenant(
  tenantId,
  { storeId = null, memberId = null, guestMode = false, preserveZaloCustomer = false } = {}
) {
  const tenant = workspaceStore.tenants.find((t) => t.id === tenantId)
  const resolvedStoreId = storeId || tenant?.stores?.[0]?.id || null
  const resolvedMemberId = guestMode ? null : memberId || tenant?.sample_members?.[0]?.id || null

  const storedZalo = preserveZaloCustomer ? readStoredZaloSession() : null
  const memberStillExists = Boolean(
    storedZalo?.member?.id &&
      Array.isArray(tenant?.sample_members) &&
      tenant.sample_members.some((m) => m.id === storedZalo.member.id)
  )
  const useZaloToken = Boolean(
    storedZalo && storedZalo.tenantId === tenantId && storedZalo.token && memberStillExists
  )
  if (storedZalo && !useZaloToken) {
    clearZaloCustomerSession()
  }

  const tasks = [
    useZaloToken
      ? Promise.resolve({
          data: {
            token: storedZalo.token,
            member: storedZalo.member,
            is_guest: false,
          },
        })
      : workspaceApi.switchContext({
          tenant_id: tenantId,
          role: ROLES.CUSTOMER,
          member_id: resolvedMemberId,
          guest_mode: guestMode,
        }),
    workspaceApi.switchContext({
      tenant_id: tenantId,
      role: ROLES.STAFF_POS,
      store_id: resolvedStoreId,
    }),
    workspaceApi.switchContext({
      tenant_id: tenantId,
      role: ROLES.MERCHANT_ADMIN,
    }),
    workspaceApi.switchContext({
      tenant_id: tenantId,
      role: ROLES.PLATFORM_ADMIN,
    }),
  ]

  const [custRes, posRes, admRes, platRes] = await Promise.all(tasks)

  workspaceStore.activeTenantId = tenantId
  workspaceStore.activeStoreId = posRes.data?.store_id || resolvedStoreId
  workspaceStore.isGuestMode = Boolean(custRes.data?.is_guest)
  workspaceStore.activeMemberId = custRes.data?.member?.id || null
  workspaceStore.zaloProfile = useZaloToken ? storedZalo.zaloProfile || null : null

  workspaceStore.roleTokens[ROLES.CUSTOMER] = custRes.data?.token || null
  workspaceStore.roleTokens[ROLES.STAFF_POS] = posRes.data?.token || null
  workspaceStore.roleTokens[ROLES.MERCHANT_ADMIN] = admRes.data?.token || null
  workspaceStore.roleTokens[ROLES.PLATFORM_ADMIN] = platRes.data?.token || null

  bumpSyncTick()
}

export async function bootstrapWorkspace({ preferredTenantId = null } = {}) {
  workspaceStore.loading = true
  workspaceStore.bootError = ''
  try {
    const res = await workspaceApi.bootstrap()
    const data = res.data || {}
    workspaceStore.demoMode = Boolean(data.demo_mode)
    workspaceStore.zaloAppId = data.zalo_app_id || '3943211615741207291'
    workspaceStore.zaloRedirectUri = data.zalo_redirect_uri || ''
    workspaceStore.tenants = Array.isArray(data.tenants) ? data.tenants : []
    workspaceStore.platformAnchorTenantId =
      data.platform_anchor_tenant_id ||
      workspaceStore.tenants[0]?.id ||
      '00000000-0000-0000-0000-000000000000'

    const storedZalo = readStoredZaloSession()
    const targetTenantId =
      preferredTenantId ||
      (storedZalo && workspaceStore.tenants.some((t) => t.id === storedZalo.tenantId)
        ? storedZalo.tenantId
        : null) ||
      (workspaceStore.activeTenantId &&
      workspaceStore.tenants.some((t) => t.id === workspaceStore.activeTenantId)
        ? workspaceStore.activeTenantId
        : workspaceStore.tenants[0]?.id || null)

    if (targetTenantId) {
      await acquireRoleTokensForTenant(targetTenantId, {
        preserveZaloCustomer: true,
      })
    } else {
      const platRes = await workspaceApi.switchContext({
        tenant_id: workspaceStore.platformAnchorTenantId,
        role: ROLES.PLATFORM_ADMIN,
      })
      workspaceStore.activeTenantId = null
      workspaceStore.activeStoreId = null
      workspaceStore.activeMemberId = null
      workspaceStore.roleTokens[ROLES.CUSTOMER] = null
      workspaceStore.roleTokens[ROLES.STAFF_POS] = null
      workspaceStore.roleTokens[ROLES.MERCHANT_ADMIN] = null
      workspaceStore.roleTokens[ROLES.PLATFORM_ADMIN] = platRes.data?.token || null
      bumpSyncTick()
    }
    workspaceStore.initialized = true
  } catch (err) {
    workspaceStore.bootError = err.message || t('workspace.store.bootLoadFailed')
    pushToast({
      title: t('workspace.store.backendConnectError'),
      message: workspaceStore.bootError,
      type: 'error',
    })
  } finally {
    workspaceStore.loading = false
  }
}

export async function selectTenant(tenantId) {
  if (!tenantId || tenantId === workspaceStore.activeTenantId) return
  workspaceStore.loading = true
  try {
    await acquireRoleTokensForTenant(tenantId, {
      guestMode: false,
      preserveZaloCustomer: true,
    })
  } finally {
    workspaceStore.loading = false
  }
}

export async function inspectTenantWorkspace(tenantId, section = 'overview') {
  if (!tenantId) return false
  const exists = workspaceStore.tenants.some((t) => t.id === tenantId)
  if (!exists) return false
  if (workspaceStore.activeTenantId !== tenantId) {
    await selectTenant(tenantId)
  }
  workspaceStore.isSplitView = false
  workspaceStore.portalSection = section
  workspaceStore.activeRole = ROLES.MERCHANT_ADMIN
  return true
}

export async function selectCustomerPersona({ memberId = null, guestMode = false } = {}) {
  if (!workspaceStore.activeTenantId) return
  clearZaloCustomerSession()
  const res = await workspaceApi.switchContext({
    tenant_id: workspaceStore.activeTenantId,
    role: ROLES.CUSTOMER,
    member_id: guestMode ? null : memberId,
    guest_mode: guestMode,
  })
  workspaceStore.roleTokens[ROLES.CUSTOMER] = res.data?.token || null
  workspaceStore.isGuestMode = Boolean(res.data?.is_guest)
  workspaceStore.activeMemberId = res.data?.member?.id || null
  bumpSyncTick()
}

export async function refreshTenantSampleMembers({ autoSelectIfGuest = false } = {}) {
  try {
    const res = await workspaceApi.bootstrap()
    const data = res.data || {}
    workspaceStore.tenants = Array.isArray(data.tenants) ? data.tenants : []
    if (autoSelectIfGuest && (workspaceStore.isGuestMode || !workspaceStore.activeMemberId)) {
      const current = workspaceStore.tenants.find((t) => t.id === workspaceStore.activeTenantId)
      const firstMember = current?.sample_members?.[0]
      if (firstMember?.id) {
        await selectCustomerPersona({ memberId: firstMember.id, guestMode: false })
      }
    }
  } catch {
    // Ignore transient refresh failures
  }
}

export async function selectStore(storeId) {
  if (!workspaceStore.activeTenantId || !storeId) return
  const res = await workspaceApi.switchContext({
    tenant_id: workspaceStore.activeTenantId,
    role: ROLES.STAFF_POS,
    store_id: storeId,
  })
  workspaceStore.activeStoreId = res.data?.store_id || storeId
  workspaceStore.roleTokens[ROLES.STAFF_POS] = res.data?.token || null
  bumpSyncTick()
}

export function updateActiveTenantWhitelabelLocally(whitelabelConfig, saasPlan = null) {
  const tenant = workspaceStore.tenants.find((t) => t.id === workspaceStore.activeTenantId)
  if (!tenant) return
  if (whitelabelConfig) {
    tenant.whitelabel_config = whitelabelConfig
    if (whitelabelConfig.brand_name) {
      tenant.name = whitelabelConfig.brand_name
    }
  }
  if (saasPlan) {
    tenant.saas_plan = saasPlan
  }
}

export function bridgeMemberQrToPos(qrPayload) {
  workspaceStore.posIncomingMemberQuery = qrPayload
  workspaceStore.posSubTab = 'checkout'
  if (!workspaceStore.isSplitView) {
    workspaceStore.isSplitView = true
  }
  pushToast({
    titleKey: 'workspace.store.qrSentPosTitle',
    messageKey: 'workspace.store.qrSentPosMsg',
    type: 'success',
  })
}

export function bridgeRedemptionCodeToPos(oneTimeCode) {
  workspaceStore.posIncomingRedemptionCode = oneTimeCode
  workspaceStore.posSubTab = 'redeem'
  if (!workspaceStore.isSplitView) {
    workspaceStore.isSplitView = true
  }
  pushToast({
    titleKey: 'workspace.store.redeemSentPosTitle',
    messageKey: 'workspace.store.redeemSentPosMsg',
    params: { code: oneTimeCode },
    type: 'info',
  })
}

export function bridgeClaimCodeToApp(claimCode) {
  if (!claimCode) return
  workspaceStore.appIncomingClaimCode = claimCode
  if (!workspaceStore.isSplitView) {
    workspaceStore.isSplitView = true
  }
  pushToast({
    titleKey: 'workspace.store.claimSentAppTitle',
    messageKey: 'workspace.store.claimSentAppMsg',
    params: { code: claimCode },
    type: 'info',
  })
}

export async function resetAllDemoData() {
  workspaceStore.loading = true
  try {
    clearZaloCustomerSession()
    clearEnterpriseRequests()
    await workspaceApi.resetDemo()
    await bootstrapWorkspace()
    pushToast({
      titleKey: 'workspace.store.resetSuccessTitle',
      messageKey: 'workspace.store.resetSuccessMsg',
      type: 'success',
    })
  } catch (err) {
    pushToast({
      title: t('workspace.store.resetFailedTitle'),
      message: err.message,
      type: 'error',
    })
  } finally {
    workspaceStore.loading = false
  }
}
