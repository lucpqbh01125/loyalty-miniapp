import { i18nState, t } from '@/i18n'
import {
  beginMutationToastSuppression,
  endMutationToastSuppression,
} from '@/stores/toast.store'

export const API_BASE = import.meta.env.VITE_API_BASE_URL || '/api'
const REQUEST_TIMEOUT_MS = 12000

let contextProvider = () => ({
  tenantId: null,
  roleTokens: {},
  locale: null,
})

export function registerApiContextProvider(fn) {
  contextProvider = fn
}

function resolveRequestLocale(ctx) {
  if (ctx?.locale) return ctx.locale
  try {
    if (typeof window !== 'undefined' && window.localStorage) {
      const saved =
        window.localStorage.getItem('primera_locale_v1') ||
        window.localStorage.getItem('primera_locale')
      if (saved === 'en' || saved === 'vi') return saved
    }
  } catch {
    // Ignore storage restriction errors in sandboxed WebViews
  }
  return i18nState?.locale === 'en' ? 'en' : 'vi'
}

export class ApiClientError extends Error {
  constructor(message, status = 500, errorCode = 'API_ERROR', raw = null, requestId = null) {
    super(message)
    this.name = 'ApiClientError'
    this.status = status
    this.errorCode = errorCode
    this.code = errorCode
    this.raw = raw
    this.requestId = requestId
  }
}

export async function apiRequest(
  path,
  {
    method = 'GET',
    body = undefined,
    query = undefined,
    role = null,
    headers = {},
    signal = undefined,
  } = {}
) {
  const ctx = contextProvider()
  let url = `${API_BASE}${path}`

  if (query && typeof query === 'object') {
    const params = new URLSearchParams()
    Object.entries(query).forEach(([k, v]) => {
      if (v !== undefined && v !== null && String(v).trim() !== '') {
        params.append(k, String(v))
      }
    })
    const qs = params.toString()
    if (qs) {
      url += `?${qs}`
    }
  }

  const reqHeaders = {
    Accept: 'application/json',
    'Accept-Language': resolveRequestLocale(ctx),
    ...headers,
  }

  if (body !== undefined) {
    reqHeaders['Content-Type'] = 'application/json'
  }

  if (role && ctx.roleTokens?.[role]) {
    reqHeaders.Authorization = `Bearer ${ctx.roleTokens[role]}`
  }

  if (ctx.tenantId && !reqHeaders['X-Tenant-Id'] && role) {
    reqHeaders['X-Tenant-Id'] = ctx.tenantId
  }

  let response
  const controller = typeof AbortController !== 'undefined' ? new AbortController() : null
  let timedOut = false
  let callerAborted = false

  const onCallerAbort = () => {
    callerAborted = true
    controller?.abort()
  }

  if (signal) {
    if (signal.aborted) {
      throw new ApiClientError(t('api.canceled'), 0, 'ERR_CANCELED')
    }
    signal.addEventListener?.('abort', onCallerAbort, { once: true })
  }

  const timerId = controller
    ? setTimeout(() => {
        timedOut = true
        controller.abort()
      }, REQUEST_TIMEOUT_MS)
    : null

  const isMutation = !['GET', 'HEAD', 'OPTIONS'].includes(String(method || 'GET').toUpperCase())
  if (isMutation) {
    beginMutationToastSuppression()
  }

  try {
    try {
      response = await fetch(url, {
        method,
        headers: reqHeaders,
        body: body !== undefined ? JSON.stringify(body) : undefined,
        signal: controller ? controller.signal : undefined,
      })
    } catch (networkErr) {
      if (callerAborted || signal?.aborted) {
        throw new ApiClientError(t('api.canceled'), 0, 'ERR_CANCELED', networkErr)
      }
      if (timedOut) {
        throw new ApiClientError(t('api.timeout'), 408, 'REQUEST_TIMEOUT', networkErr)
      }
      throw new ApiClientError(
        t('api.networkError', { base: API_BASE }),
        0,
        'NETWORK_ERROR',
        networkErr
      )
    } finally {
      if (timerId !== null) {
        clearTimeout(timerId)
      }
      signal?.removeEventListener?.('abort', onCallerAbort)
    }

    const requestId = response.headers?.get?.('x-request-id') || null

    let json
    try {
      json = await response.json()
    } catch {
      throw new ApiClientError(
        t('api.invalidResponse', { status: response.status }),
        response.status,
        'ERR_INVALID_RESPONSE',
        null,
        requestId
      )
    }

    if (!json || typeof json !== 'object' || Array.isArray(json)) {
      throw new ApiClientError(
        t('api.invalidStructure', { status: response.status }),
        response.status,
        'ERR_INVALID_RESPONSE',
        json,
        requestId
      )
    }

    if (!response.ok || json.success === false) {
      throw new ApiClientError(
        json.message || t('api.requestFailed', { status: response.status }),
        response.status,
        json.error_code || 'HTTP_ERROR',
        json,
        requestId
      )
    }

    return json
  } finally {
    if (isMutation) {
      endMutationToastSuppression()
    }
  }
}
