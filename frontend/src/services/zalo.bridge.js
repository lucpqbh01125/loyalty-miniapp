import { authApi } from '@/api'
import { t } from '@/i18n'

export function detectZaloMiniAppRuntime() {
  if (typeof window === 'undefined') return false
  const hasInterface = Boolean(window.ZaloJavaScriptInterface || window.zmp)
  const ua = typeof navigator !== 'undefined' ? navigator.userAgent || '' : ''
  const isZaloUa = /Zalo|ZaloTheme|ZaloMiniApp/i.test(ua)
  return hasInterface || isZaloUa
}

export function isNativeZaloMiniAppMode() {
  if (detectZaloMiniAppRuntime()) return true
  if (import.meta.env?.VITE_ZALO_MINIAPP_BUILD === 'true') return true
  if (typeof window !== 'undefined' && window.location?.search?.includes('native=1')) {
    return true
  }
  return false
}

export function isLocalHttpOrigin() {
  if (typeof window === 'undefined' || !window.location) return false
  return (
    window.location.protocol === 'http:' &&
    /^(localhost|127\.0\.0\.1)$/i.test(window.location.hostname || '')
  )
}

export function getActiveCallbackUrl() {
  if (typeof window === 'undefined' || !window.location?.origin) {
    return 'http://localhost:5173/auth/zalo/callback'
  }
  return `${window.location.origin}/auth/zalo/callback`
}

export async function loginWithZaloWebOAuth(tenantId) {
  const redirectUri = getActiveCallbackUrl()
  const res = await authApi.getZaloLoginUrl(tenantId, redirectUri)
  const url = res.data?.authorization_url
  if (!url) {
    throw new Error(t('workspace.zaloBridge.missingOAuthUrl'))
  }
  window.location.href = url
  return res.data
}

export async function loginWithZaloAccessToken(accessToken, tenantId) {
  const cleaned = String(accessToken || '').trim()
  if (!cleaned) {
    throw new Error(t('workspace.zaloBridge.invalidAccessToken'))
  }
  const res = await authApi.exchangeZalo({
    zalo_access_token: cleaned,
    tenant_id: tenantId,
  })
  return res.data
}

export async function loginWithZaloSandbox({ tenantId, zaloName, forceNewConsent = false } = {}) {
  const res = await authApi.sandboxZaloLogin({
    tenant_id: tenantId,
    zalo_name: zaloName,
    force_new_consent: forceNewConsent,
  })
  return res.data
}

export async function loginWithZaloMiniAppSdk(tenantId, options = {}) {
  const { allowHttpRedirect = false } = options

  if (!detectZaloMiniAppRuntime()) {
    if (isLocalHttpOrigin() && !allowHttpRedirect) {
      return {
        mode: 'open_hub_required',
        reason: t('workspace.zaloBridge.httpsRequired'),
      }
    }
    return {
      mode: 'web_oauth_redirect',
      data: await loginWithZaloWebOAuth(tenantId),
    }
  }

  const zmp = await import('zmp-sdk/apis')
  if (typeof zmp.authorize === 'function') {
    try {
      await zmp.authorize({
        scopes: ['scope.userInfo', 'scope.userPhonenumber'],
      })
    } catch {
      try {
        await zmp.authorize({
          scopes: ['scope.userInfo'],
        })
      } catch {
        // Proceed to getAccessToken; user may already be authorized or declined optional scopes
      }
    }
  }
  const accessToken = await zmp.getAccessToken({})
  if (!accessToken) {
    throw new Error(t('workspace.zaloBridge.missingSdkToken'))
  }
  let phoneToken = null
  if (typeof zmp.getPhoneNumber === 'function') {
    try {
      const phoneRes = await zmp.getPhoneNumber({})
      phoneToken = phoneRes?.token || null
    } catch {
      // Phone permission is optional; user can still log in and enter phone manually
    }
  }
  const data = await loginWithZaloAccessToken(accessToken, tenantId)
  return {
    mode: 'zmp_sdk',
    phoneToken,
    data,
  }
}
