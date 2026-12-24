import { apiRequest } from './http.client'
import { ROLES } from '@/constants'

export const orderApi = {
  // Customer Miniapp
  getAppConfig() {
    return apiRequest('/v1/app/config', { role: ROLES.CUSTOMER })
  },
  getNearestStores(lat, lng) {
    const query = {}
    if (lat != null && lng != null) {
      query.lat = lat
      query.lng = lng
    }
    return apiRequest('/v1/app/stores/nearest', { query, role: ROLES.CUSTOMER })
  },
  getAppCatalog(params = {}) {
    return apiRequest('/v1/app/catalog', { query: params, role: ROLES.CUSTOMER })
  },
  createAppOrder(payload) {
    return apiRequest('/v1/app/orders', {
      method: 'POST',
      body: payload,
      role: ROLES.CUSTOMER,
    })
  },
  listAppOrders() {
    return apiRequest('/v1/app/orders', { role: ROLES.CUSTOMER })
  },
  cancelAppOrder(orderId, reason = '') {
    return apiRequest(`/v1/app/orders/${orderId}/cancel`, {
      method: 'POST',
      body: { reason },
      role: ROLES.CUSTOMER,
    })
  },

  // Admin Portal
  getPortalAppConfig() {
    return apiRequest('/v1/portal/app-config', { role: ROLES.MERCHANT_ADMIN })
  },
  updatePortalAppConfig(payload) {
    return apiRequest('/v1/portal/app-config', {
      method: 'PUT',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  updateStoreLocation(storeId, payload) {
    return apiRequest(`/v1/portal/stores/${storeId}/location`, {
      method: 'PUT',
      body: payload,
      role: ROLES.MERCHANT_ADMIN,
    })
  },
  listPortalStoreLocations() {
    return apiRequest('/v1/portal/stores/locations', { role: ROLES.MERCHANT_ADMIN })
  },
  listPortalOrders() {
    return apiRequest('/v1/portal/orders', { role: ROLES.MERCHANT_ADMIN })
  },
  updatePortalOrderStatus(orderId, status, cancelReason = null) {
    return apiRequest(`/v1/portal/orders/${orderId}/status`, {
      method: 'PATCH',
      body: { status, cancel_reason: cancelReason },
      role: ROLES.MERCHANT_ADMIN,
    })
  },

  // Mini-POS
  listPosOrders() {
    return apiRequest('/v1/pos/orders', { role: ROLES.STAFF_POS })
  },
  updatePosOrderStatus(orderId, status, cancelReason = null) {
    return apiRequest(`/v1/pos/orders/${orderId}/status`, {
      method: 'PATCH',
      body: { status, cancel_reason: cancelReason },
      role: ROLES.STAFF_POS,
    })
  },
}
