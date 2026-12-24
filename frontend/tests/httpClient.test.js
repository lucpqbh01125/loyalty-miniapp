import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ApiClientError, apiRequest, registerApiContextProvider } from '@/api/http.client'

describe('HTTP API client base contract', () => {
  const originalFetch = globalThis.fetch

  beforeEach(() => {
    registerApiContextProvider(() => ({
      tenantId: 'tenant-1',
      roleTokens: { MERCHANT_ADMIN: 'jwt-admin-token' },
      locale: 'en',
    }))
  })

  afterEach(() => {
    globalThis.fetch = originalFetch
    vi.restoreAllMocks()
  })

  it('sends Accept-Language, Authorization, and X-Tenant-Id headers', async () => {
    const fetchMock = vi.fn().mockResolvedValue({
      ok: true,
      status: 200,
      headers: new Headers({ 'x-request-id': 'req-123' }),
      json: async () => ({ success: true, data: { ok: true } }),
    })
    globalThis.fetch = fetchMock

    const res = await apiRequest('/v1/portal/overview', {
      role: 'MERCHANT_ADMIN',
      query: { page: 1, empty: '' },
    })

    expect(res.data.ok).toBe(true)
    expect(fetchMock).toHaveBeenCalledTimes(1)
    const [calledUrl, options] = fetchMock.mock.calls[0]
    expect(calledUrl).toContain('/v1/portal/overview?page=1')
    expect(options.headers['Accept-Language']).toBe('en')
    expect(options.headers.Authorization).toBe('Bearer jwt-admin-token')
    expect(options.headers['X-Tenant-Id']).toBe('tenant-1')
  })

  it('propagates x-request-id onto ApiClientError on API failure', async () => {
    globalThis.fetch = vi.fn().mockResolvedValue({
      ok: false,
      status: 422,
      headers: new Headers({ 'x-request-id': 'req-err-422' }),
      json: async () => ({
        success: false,
        message: 'Invalid payload',
        error_code: 'VALIDATION_ERROR',
      }),
    })

    let caught = null
    try {
      await apiRequest('/v1/portal/staff', { method: 'POST', body: { username: '' } })
    } catch (err) {
      caught = err
    }

    expect(caught).toBeInstanceOf(ApiClientError)
    expect(caught.status).toBe(422)
    expect(caught.errorCode).toBe('VALIDATION_ERROR')
    expect(caught.requestId).toBe('req-err-422')
  })

  it('throws ERR_CANCELED when caller AbortController aborts', async () => {
    const controller = new AbortController()
    controller.abort()

    await expect(apiRequest('/v1/health', { signal: controller.signal })).rejects.toMatchObject({
      name: 'ApiClientError',
      errorCode: 'ERR_CANCELED',
      status: 0,
    })
  })

  it('throws ERR_INVALID_RESPONSE when response body is non-JSON or array', async () => {
    globalThis.fetch = vi.fn().mockResolvedValue({
      ok: true,
      status: 200,
      headers: new Headers({ 'x-request-id': 'req-bad-json' }),
      json: async () => {
        throw new SyntaxError('Unexpected token <')
      },
    })

    await expect(apiRequest('/v1/health')).rejects.toMatchObject({
      name: 'ApiClientError',
      errorCode: 'ERR_INVALID_RESPONSE',
      requestId: 'req-bad-json',
    })

    globalThis.fetch = vi.fn().mockResolvedValue({
      ok: true,
      status: 200,
      headers: new Headers({ 'x-request-id': 'req-arr' }),
      json: async () => ['unexpected-array'],
    })

    await expect(apiRequest('/v1/health')).rejects.toMatchObject({
      name: 'ApiClientError',
      errorCode: 'ERR_INVALID_RESPONSE',
      requestId: 'req-arr',
    })
  })
})
