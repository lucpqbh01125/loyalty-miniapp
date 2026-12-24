import { apiRequest } from './http.client'
import { ROLES } from '@/constants'
export { orderApi } from './order.api'

export const workspaceApi = {
  bootstrap() {
    return apiRequest('/v1/workspace/bootstrap')
  },
  switchContext(payload) {
    return apiRequest('/v1/demo/switch-context', { method: 'POST', body: payload })
  },
  createTenant(payload) {
    return apiRequest('/v1/tenants', {
      method: 'POST',
      body: payload,
      role: ROLES.PLATFORM_ADMIN,
    })
  },
  resetDemo() {
    return apiRequest('/v1/demo/reset', { method: 'POST' })
  },
}

export const authApi = {
  getZaloStatus() {
    return apiRequest('/v1/auth/zalo/status')
  },
  getZaloLoginUrl(tenantId, redirectUri) {
    return apiRequest('/v1/auth/zalo/login-url', {
      query: { tenant_id: tenantId, redirect_uri: redirectUri },
    })
  },
  exchangeZalo(payload) {
    return apiRequest('/v1/auth/zalo/exchange', { method: 'POST', body: payload })
  },
  sandboxZaloLogin(payload) {
    return apiRequest('/v1/auth/zalo/sandbox-login', { method: 'POST', body: payload })
  },
  setZaloDomainVerifier(code) {
    return apiRequest('/v1/auth/zalo/domain-verifier', { method: 'POST', body: { code } })
  },
  getMe(role = ROLES.CUSTOMER) {
    return apiRequest('/v1/auth/me', { role })
  },
}

export const appApi = {
  getHome() {
    return apiRequest('/v1/app/home', { role: ROLES.CUSTOMER })
  },
  submitConsent(payload) {
    return apiRequest('/v1/app/consent', { method: 'POST', body: payload, role: ROLES.CUSTOMER })
  },
  getQr() {
    return apiRequest('/v1/app/qr', { role: ROLES.CUSTOMER })
  },
  getRewards(filter = 'all') {
    return apiRequest('/v1/app/rewards', { query: { filter }, role: ROLES.CUSTOMER })
  },
  reserveRedemption(rewardId, idempotencyKey = '') {
    const headers = idempotencyKey ? { 'X-Idempotency-Key': idempotencyKey } : {}
    return apiRequest('/v1/app/redemptions/reserve', {
      method: 'POST',
      body: { reward_id: rewardId },
      role: ROLES.CUSTOMER,
      headers,
    })
  },
  getWallet() {
    return apiRequest('/v1/app/wallet', { role: ROLES.CUSTOMER })
  },
  cancelRedemption(redemptionId) {
    return apiRequest(`/v1/app/redemptions/${redemptionId}/cancel`, {
      method: 'POST',
      role: ROLES.CUSTOMER,
    })
  },
  getLedger(category = 'all') {
    return apiRequest('/v1/app/ledger', { query: { category }, role: ROLES.CUSTOMER })
  },
  claimBillPoints(claimCode) {
    return apiRequest('/v1/app/bills/claim', {
      method: 'POST',
      body: { claim_code: claimCode },
      role: ROLES.CUSTOMER,
    })
  },
  getMissions() {
    return apiRequest('/v1/app/missions', { role: ROLES.CUSTOMER })
  },
  checkInDaily() {
    return apiRequest('/v1/app/missions/check-in', {
      method: 'POST',
      role: ROLES.CUSTOMER,
    })
  },
  claimMission(code) {
    return apiRequest(`/v1/app/missions/${encodeURIComponent(code)}/claim`, {
      method: 'POST',
      role: ROLES.CUSTOMER,
    })
  },
  applyReferral(referralCode) {
    return apiRequest('/v1/app/referrals/apply', {
      method: 'POST',
      body: { referral_code: referralCode },
      role: ROLES.CUSTOMER,
    })
  },
}

export const posApi = {
  getCatalog(params) {
    return apiRequest('/v1/pos/catalog', { query: params, role: ROLES.STAFF_POS })
  },
  lookupMember(q) {
    return apiRequest('/v1/pos/members/lookup', { query: { q }, role: ROLES.STAFF_POS })
  },
  createMember(payload) {
    return apiRequest('/v1/pos/members', {
      method: 'POST',
      body: payload,
      role: ROLES.STAFF_POS,
    })
  },
  assistReserveReward(memberId, rewardId) {
    return apiRequest(`/v1/pos/members/${memberId}/reserve-reward`, {
      method: 'POST',
      body: { reward_id: rewardId },
      role: ROLES.STAFF_POS,
    })
  },
  claimBillForMember(claimCode, memberId) {
    return apiRequest('/v1/pos/bills/claim', {
      method: 'POST',
      body: { claim_code: claimCode, member_id: memberId },
      role: ROLES.STAFF_POS,
    })
  },
  previewPoints(payload) {
    return apiRequest('/v1/pos/bills/preview-points', {
      method: 'POST',
      body: payload,
      role: ROLES.STAFF_POS,
    })
  },
  createBill(payload) {
    return apiRequest('/v1/pos/bills', { method: 'POST', body: payload, role: ROLES.STAFF_POS })
  },
  getBills() {
    return apiRequest('/v1/pos/bills', { role: ROLES.STAFF_POS })
  },
  refundBill(billId, reason) {
    return apiRequest(`/v1/pos/bills/${billId}/refund`, {
      method: 'POST',
      body: { reason },
      role: ROLES.STAFF_POS,
    })
  },
  getPendingRedemptions() {
    return apiRequest('/v1/pos/redemptions/pending', { role: ROLES.STAFF_POS })
  },
  confirmRedemption(oneTimeCode) {
    return apiRequest('/v1/pos/redemptions/confirm', {
      method: 'POST',
      body: { one_time_code: oneTimeCode },
      role: ROLES.STAFF_POS,
    })
  },
  getStockInReceipts() {
    return apiRequest('/v1/pos/inventory/stock-in', { role: ROLES.STAFF_POS })
  },
  createStockIn(payload) {
    return apiRequest('/v1/pos/inventory/stock-in', {
      method: 'POST',
      body: payload,
      role: ROLES.STAFF_POS,
    })
  },
  createSku(payload) {
    return apiRequest('/v1/pos/skus', { method: 'POST', body: payload, role: ROLES.STAFF_POS })
  },
  getSuppliers() {
    return apiRequest('/v1/pos/suppliers', { role: ROLES.STAFF_POS })
  },
  createSupplier(payload) {
    return apiRequest('/v1/pos/suppliers', {
      method: 'POST',
      body: payload,
      role: ROLES.STAFF_POS,
    })
  },
  getCurrentShift(storeId) {
    return apiRequest('/v1/pos/shifts/current', {
      query: storeId ? { store_id: storeId } : undefined,
      role: ROLES.STAFF_POS,
    })
  },
  openShift(payload) {
    return apiRequest('/v1/pos/shifts/open', {
      method: 'POST',
      body: payload,
      role: ROLES.STAFF_POS,
    })
  },
  closeShift(id, payload) {
    return apiRequest(`/v1/pos/shifts/${id}/close`, {
      method: 'POST',
      body: payload,
      role: ROLES.STAFF_POS,
    })
  },
  getShifts(storeId) {
    return apiRequest('/v1/pos/shifts', {
      query: storeId ? { store_id: storeId } : undefined,
      role: ROLES.STAFF_POS,
    })
  },
}

export const portalApi = {
  getOverview() {
    return apiRequest('/v1/portal/overview', { role: ROLES.MERCHANT_ADMIN })
  },
  getStores() {
    return apiRequest('/v1/portal/stores', { role: ROLES.MERCHANT_ADMIN })
  },
  createStore(payload) {
    return apiRequest('/v1/portal/stores', {
      method: 'POST',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  updateStore(id, payload) {
    return apiRequest(`/v1/portal/stores/${id}`, {
      method: 'PUT',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  getMembers(params) {
    return apiRequest('/v1/portal/members', { query: params, role: ROLES.MERCHANT_ADMIN })
  },
  createMember(payload) {
    return apiRequest('/v1/portal/members', {
      method: 'POST',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  updateMember(id, payload) {
    return apiRequest(`/v1/portal/members/${id}`, {
      method: 'PUT',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  grantSegmentBonus(payload) {
    return apiRequest('/v1/portal/members/segment-bonus', {
      method: 'POST',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  getSkus(params) {
    return apiRequest('/v1/portal/skus', { query: params, role: ROLES.MERCHANT_ADMIN })
  },
  createSku(payload) {
    return apiRequest('/v1/portal/skus', {
      method: 'POST',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  updateSku(id, payload) {
    return apiRequest(`/v1/portal/skus/${id}`, {
      method: 'PUT',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  toggleSku(id) {
    return apiRequest(`/v1/portal/skus/${id}/toggle`, {
      method: 'PATCH',
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  adjustInventory(payload) {
    return apiRequest('/v1/portal/inventory/adjust', {
      method: 'POST',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  getSuppliers() {
    return apiRequest('/v1/portal/suppliers', { role: ROLES.MERCHANT_ADMIN })
  },
  createSupplier(payload) {
    return apiRequest('/v1/portal/suppliers', {
      method: 'POST',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  updateSupplier(id, payload) {
    return apiRequest(`/v1/portal/suppliers/${id}`, {
      method: 'PUT',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  getStockInReceipts() {
    return apiRequest('/v1/pos/inventory/stock-in', { role: ROLES.MERCHANT_ADMIN })
  },
  createStockIn(payload) {
    return apiRequest('/v1/pos/inventory/stock-in', {
      method: 'POST',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  getMemberDetail(memberId) {
    return apiRequest(`/v1/portal/members/${memberId}`, { role: ROLES.MERCHANT_ADMIN })
  },
  mergeMembers(payload) {
    return apiRequest('/v1/portal/members/merge', {
      method: 'POST',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  getLedger(params) {
    return apiRequest('/v1/portal/ledger', { query: params, role: ROLES.MERCHANT_ADMIN })
  },
  reconcileLedger() {
    return apiRequest('/v1/portal/ledger/reconcile', { role: ROLES.MERCHANT_ADMIN })
  },
  adjustPoints(payload) {
    return apiRequest('/v1/portal/ledger/adjust', {
      method: 'POST',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  getRules() {
    return apiRequest('/v1/portal/rules', { role: ROLES.MERCHANT_ADMIN })
  },
  updateRules(payload) {
    return apiRequest('/v1/portal/rules', {
      method: 'PUT',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  simulateRules(payload) {
    return apiRequest('/v1/portal/rules/simulate', {
      method: 'POST',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  getRewards() {
    return apiRequest('/v1/portal/rewards', { role: ROLES.MERCHANT_ADMIN })
  },
  createReward(payload) {
    return apiRequest('/v1/portal/rewards', {
      method: 'POST',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  updateReward(id, payload) {
    return apiRequest(`/v1/portal/rewards/${id}`, {
      method: 'PUT',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  deleteReward(id) {
    return apiRequest(`/v1/portal/rewards/${id}`, {
      method: 'DELETE',
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  getCampaigns() {
    return apiRequest('/v1/portal/campaigns', { role: ROLES.MERCHANT_ADMIN })
  },
  createCampaign(payload) {
    return apiRequest('/v1/portal/campaigns', {
      method: 'POST',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  updateCampaign(id, payload) {
    return apiRequest(`/v1/portal/campaigns/${id}`, {
      method: 'PUT',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  toggleCampaign(id) {
    return apiRequest(`/v1/portal/campaigns/${id}/toggle`, {
      method: 'PATCH',
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  updateWhitelabel(payload) {
    return apiRequest('/v1/portal/whitelabel', {
      method: 'PUT',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  getAuditLogs(params) {
    return apiRequest('/v1/portal/audit-logs', { query: params, role: ROLES.MERCHANT_ADMIN })
  },
  getPosHub() {
    return apiRequest('/v1/portal/pos-hub', { role: ROLES.MERCHANT_ADMIN })
  },
  getMissions() {
    return apiRequest('/v1/portal/missions', { role: ROLES.MERCHANT_ADMIN })
  },
  createMission(payload) {
    return apiRequest('/v1/portal/missions', {
      method: 'POST',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  updateMission(id, payload) {
    return apiRequest(`/v1/portal/missions/${id}`, {
      method: 'PUT',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  toggleMission(id) {
    return apiRequest(`/v1/portal/missions/${id}/toggle`, {
      method: 'PATCH',
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  getStaff() {
    return apiRequest('/v1/portal/staff', { role: ROLES.MERCHANT_ADMIN })
  },
  createStaff(payload) {
    return apiRequest('/v1/portal/staff', {
      method: 'POST',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  updateStaff(id, payload) {
    return apiRequest(`/v1/portal/staff/${id}`, {
      method: 'PUT',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  toggleStaff(id) {
    return apiRequest(`/v1/portal/staff/${id}/toggle`, {
      method: 'PATCH',
      role: ROLES.MERCHANT_ADMIN,
    })
  },
}

export const openApi = {
  sendTransaction(apiKey, idempotencyKey, payload) {
    return apiRequest('/open/v1/transactions', {
      method: 'POST',
      body: payload,
      headers: {
        'X-Api-Key': apiKey,
        'Idempotency-Key': idempotencyKey,
      },
    })
  },
  getBalance(apiKey, params) {
    return apiRequest('/open/v1/balance', {
      query: params,
      headers: { 'X-Api-Key': apiKey },
    })
  },
}

export const platformApi = {
  getOverview() {
    return apiRequest('/v1/platform/overview', { role: ROLES.PLATFORM_ADMIN })
  },
  getTenants() {
    return apiRequest('/v1/platform/tenants', { role: ROLES.PLATFORM_ADMIN })
  },
  provisionTenant(payload) {
    return apiRequest('/v1/platform/tenants', {
      method: 'POST',
      body: payload,
      role: ROLES.PLATFORM_ADMIN,
    })
  },
  updateTenantGovernance(tenantId, payload) {
    return apiRequest(`/v1/platform/tenants/${tenantId}/governance`, {
      method: 'PUT',
      body: payload,
      role: ROLES.PLATFORM_ADMIN,
    })
  },
  toggleTenantStatus(tenantId, payload) {
    return apiRequest(`/v1/platform/tenants/${tenantId}/status`, {
      method: 'PATCH',
      body: payload,
      role: ROLES.PLATFORM_ADMIN,
    })
  },
  rotateTenantApiKey(tenantId) {
    return apiRequest(`/v1/platform/tenants/${tenantId}/rotate-api-key`, {
      method: 'POST',
      role: ROLES.PLATFORM_ADMIN,
    })
  },
  getPosConnectors(params) {
    return apiRequest('/v1/platform/pos-connectors', {
      query: params,
      role: ROLES.PLATFORM_ADMIN,
    })
  },
  createPosConnector(payload) {
    return apiRequest('/v1/platform/pos-connectors', {
      method: 'POST',
      body: payload,
      role: ROLES.PLATFORM_ADMIN,
    })
  },
  updatePosConnector(connectorId, payload) {
    return apiRequest(`/v1/platform/pos-connectors/${connectorId}`, {
      method: 'PUT',
      body: payload,
      role: ROLES.PLATFORM_ADMIN,
    })
  },
  togglePosConnector(connectorId) {
    return apiRequest(`/v1/platform/pos-connectors/${connectorId}/toggle`, {
      method: 'PATCH',
      role: ROLES.PLATFORM_ADMIN,
    })
  },
  simulatePosOrder(payload) {
    return apiRequest('/v1/platform/pos-connectors/simulate-order', {
      method: 'POST',
      body: payload,
      role: ROLES.PLATFORM_ADMIN,
    })
  },
  getPosWebhooks(params) {
    return apiRequest('/v1/platform/pos-webhooks', {
      query: params,
      role: ROLES.PLATFORM_ADMIN,
    })
  },
  simulateNativeWebhook(connectorId, payload) {
    return apiRequest(`/v1/platform/pos-connectors/${connectorId}/simulate-webhook`, {
      method: 'POST',
      body: payload,
      role: ROLES.PLATFORM_ADMIN,
    })
  },
  getAuditLogs(params) {
    return apiRequest('/v1/platform/audit-logs', {
      query: params,
      role: ROLES.PLATFORM_ADMIN,
    })
  },
  reconcileGlobalLedgers() {
    return apiRequest('/v1/platform/ledger/reconcile', { role: ROLES.PLATFORM_ADMIN })
  },
  getWorkflowsHealth() {
    return apiRequest('/v1/platform/workflows/health', { role: ROLES.PLATFORM_ADMIN })
  },
  killSwitchWorkflow(workflowId, reason = '') {
    return apiRequest(`/v1/platform/workflows/${workflowId}/kill-switch`, {
      method: 'POST',
      body: { reason },
      role: ROLES.PLATFORM_ADMIN,
    })
  },
}

export const workflowApi = {
  getTemplates() {
    return apiRequest('/v1/portal/workflow-templates', { role: ROLES.MERCHANT_ADMIN })
  },
  listWorkflows() {
    return apiRequest('/v1/portal/workflows', { role: ROLES.MERCHANT_ADMIN })
  },
  getWorkflow(id) {
    return apiRequest(`/v1/portal/workflows/${id}`, { role: ROLES.MERCHANT_ADMIN })
  },
  createWorkflow(payload) {
    return apiRequest('/v1/portal/workflows', {
      method: 'POST',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  saveDraft(id, payload) {
    return apiRequest(`/v1/portal/workflows/${id}/draft`, {
      method: 'PUT',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  validateWorkflow(id, definition) {
    return apiRequest(`/v1/portal/workflows/${id}/validate`, {
      method: 'POST',
      body: definition ? { definition } : {},
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  simulateWorkflow(id, payload) {
    return apiRequest(`/v1/portal/workflows/${id}/simulate`, {
      method: 'POST',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  publishWorkflow(id) {
    return apiRequest(`/v1/portal/workflows/${id}/publish`, {
      method: 'POST',
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  toggleStatus(id, status) {
    return apiRequest(`/v1/portal/workflows/${id}/status`, {
      method: 'PATCH',
      body: { status },
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  rollbackVersion(id, version) {
    return apiRequest(`/v1/portal/workflows/${id}/rollback/${version}`, {
      method: 'POST',
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  triggerCohort(id, limit = 20) {
    return apiRequest(`/v1/portal/workflows/${id}/trigger-cohort`, {
      method: 'POST',
      body: { limit },
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  listExecutions(params) {
    return apiRequest('/v1/portal/workflow-executions', {
      query: params,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  getExecution(execId) {
    return apiRequest(`/v1/portal/workflow-executions/${execId}`, {
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  retryExecution(execId) {
    return apiRequest(`/v1/portal/workflow-executions/${execId}/retry`, {
      method: 'POST',
      role: ROLES.MERCHANT_ADMIN,
    })
  },
}
