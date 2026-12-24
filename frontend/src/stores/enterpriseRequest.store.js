import { computed, reactive } from 'vue'
import { getPlanLabel } from '@/constants'
import { DEFAULT_WHITELABEL_THEME } from '@/styles/themeTokens'
import { pushNotification } from './notification.store'

const STORAGE_KEY = 'primera_enterprise_requests_v1'
const CHANNEL_NAME = 'primera_enterprise_req_ch_v1'
const MAX_REQUESTS = 20

let channel = null

export function normalizeEnterpriseCode(raw) {
  return String(raw || '')
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/\u0111/g, 'd')
    .replace(/\u0110/g, 'D')
    .toUpperCase()
    .replace(/[^A-Z0-9]+/g, '_')
    .replace(/^_+|_+$/g, '')
    .slice(0, 24)
}

function readStoredRequests() {
  if (typeof window === 'undefined' || !window.localStorage) return []
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY)
    const parsed = raw ? JSON.parse(raw) : []
    return Array.isArray(parsed) ? parsed : []
  } catch {
    return []
  }
}

function persistRequests(items) {
  if (typeof window === 'undefined' || !window.localStorage) return
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(items))
  } catch {
    // ignore storage quota errors
  }
}

export const enterpriseRequestStore = reactive({
  items: readStoredRequests(),
  prefillDraft: null,
  autoOpenProvision: false,
})

function initChannel() {
  if (channel || typeof BroadcastChannel === 'undefined') return
  try {
    channel = new BroadcastChannel(CHANNEL_NAME)
    channel.onmessage = (event) => {
      const msg = event?.data
      if (msg?.kind === 'SYNC' && Array.isArray(msg.items)) {
        enterpriseRequestStore.items = msg.items
      }
    }
  } catch {
    channel = null
  }
}

initChannel()

function broadcastSync() {
  if (!channel) return
  try {
    channel.postMessage({
      kind: 'SYNC',
      items: JSON.parse(JSON.stringify(enterpriseRequestStore.items)),
    })
  } catch {
    // ignore cross-tab broadcast errors
  }
}

export const pendingEnterpriseRequests = computed(() =>
  enterpriseRequestStore.items.filter((item) => item.status === 'PENDING')
)

export const latestPendingEnterpriseRequest = computed(
  () => pendingEnterpriseRequests.value[0] || null
)

export function submitEnterpriseRequest({
  code = '',
  name = '',
  saas_plan = 'BUSINESS',
  primary_color = DEFAULT_WHITELABEL_THEME.primary_color,
  tagline = '',
  contact_email = '',
  contract_note = '',
} = {}) {
  const cleanName = String(name || '').trim()
  const cleanCode = normalizeEnterpriseCode(code || cleanName)
  if (!cleanName || !cleanCode) return null

  const nowIso = new Date().toISOString()
  const entry = {
    id: `req-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
    code: cleanCode,
    name: cleanName,
    saas_plan: saas_plan || 'BUSINESS',
    primary_color: primary_color || DEFAULT_WHITELABEL_THEME.primary_color,
    tagline: String(tagline || '').trim(),
    contact_email: String(contact_email || '').trim(),
    contract_note: String(contract_note || '').trim(),
    status: 'PENDING',
    created_at: nowIso,
    provisioned_tenant_id: null,
  }

  const existingIdx = enterpriseRequestStore.items.findIndex(
    (item) => item.status === 'PENDING' && item.code === cleanCode
  )
  if (existingIdx !== -1) {
    enterpriseRequestStore.items.splice(existingIdx, 1)
  }

  enterpriseRequestStore.items.unshift(entry)
  if (enterpriseRequestStore.items.length > MAX_REQUESTS) {
    enterpriseRequestStore.items.length = MAX_REQUESTS
  }

  persistRequests(enterpriseRequestStore.items)
  broadcastSync()

  pushNotification({
    type: 'enterprise_request',
    category: 'system',
    tone: 'fox',
    titleKey: 'notification.templates.enterpriseReqSubmittedTitle',
    messageKey: 'notification.templates.enterpriseReqSubmittedMsg',
    params: {
      name: entry.name,
      code: entry.code,
      plan: getPlanLabel(entry.saas_plan),
    },
    area: 'platform',
    section: 'tenants',
    refCode: entry.code,
    dedupKey: `ent-req:${entry.code}:${entry.id}`,
  })

  return entry
}

export function queuePlatformProvisionFromRequest(req = null) {
  enterpriseRequestStore.prefillDraft = req ? { ...req } : null
  enterpriseRequestStore.autoOpenProvision = true
}

export function consumePlatformProvisionQueue() {
  const snapshot = {
    prefillDraft: enterpriseRequestStore.prefillDraft
      ? { ...enterpriseRequestStore.prefillDraft }
      : null,
    autoOpenProvision: Boolean(enterpriseRequestStore.autoOpenProvision),
  }
  enterpriseRequestStore.prefillDraft = null
  enterpriseRequestStore.autoOpenProvision = false
  return snapshot
}

export function markEnterpriseRequestApproved(requestIdOrCode, provisionedTenantId = null) {
  if (!requestIdOrCode) return null
  const normalizedCode = normalizeEnterpriseCode(requestIdOrCode)
  let approvedItem = null

  for (const item of enterpriseRequestStore.items) {
    if (
      item.status === 'PENDING' &&
      (item.id === requestIdOrCode || item.code === normalizedCode)
    ) {
      item.status = 'APPROVED'
      item.provisioned_tenant_id = provisionedTenantId || null
      item.approved_at = new Date().toISOString()
      if (!approvedItem) approvedItem = item
    }
  }

  if (approvedItem) {
    persistRequests(enterpriseRequestStore.items)
    broadcastSync()
    pushNotification({
      type: 'enterprise_approved',
      category: 'system',
      tone: 'success',
      titleKey: 'notification.templates.enterpriseReqApprovedTitle',
      messageKey: 'notification.templates.enterpriseReqApprovedMsg',
      params: {
        name: approvedItem.name,
        code: approvedItem.code,
      },
      area: 'portal',
      section: 'whitelabel',
      refCode: approvedItem.code,
      dedupKey: `ent-approved:${approvedItem.code}`,
    })
  }

  return approvedItem
}

export function rejectEnterpriseRequest(requestId) {
  if (!requestId) return
  const found = enterpriseRequestStore.items.find((item) => item.id === requestId)
  if (!found) return
  found.status = 'REJECTED'
  persistRequests(enterpriseRequestStore.items)
  broadcastSync()
}

export function clearEnterpriseRequests() {
  enterpriseRequestStore.items = []
  enterpriseRequestStore.prefillDraft = null
  enterpriseRequestStore.autoOpenProvision = false
  if (typeof window !== 'undefined' && window.localStorage) {
    try {
      window.localStorage.removeItem(STORAGE_KEY)
    } catch {
      // ignore storage errors
    }
  }
  broadcastSync()
}
