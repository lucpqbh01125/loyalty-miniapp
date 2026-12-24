import fs from 'node:fs'
import path from 'node:path'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { authApi } from '@/api'
import {
  detectZaloMiniAppRuntime,
  isLocalHttpOrigin,
  isNativeZaloMiniAppMode,
  loginWithZaloMiniAppSdk,
} from '@/services/zalo.bridge'

describe('Zalo Mini App integration', () => {
  afterEach(() => {
    vi.restoreAllMocks()
    vi.unstubAllGlobals()
  })

  it('returns false in non-browser Node runtime without throwing', () => {
    expect(detectZaloMiniAppRuntime()).toBe(false)
    expect(isLocalHttpOrigin()).toBe(false)
    expect(isNativeZaloMiniAppMode()).toBe(false)
  })

  it('activates native Zalo mode when ?native=1 or ZaloJavaScriptInterface is present', () => {
    vi.stubGlobal('window', {
      location: { search: '?native=1' },
    })
    expect(isNativeZaloMiniAppMode()).toBe(true)
  })

  it('returns open_hub_required on http://localhost instead of dead-end OAuth redirect', async () => {
    vi.stubGlobal('window', {
      location: {
        protocol: 'http:',
        hostname: 'localhost',
        origin: 'http://localhost:5173',
        href: 'http://localhost:5173/app',
      },
    })
    expect(isLocalHttpOrigin()).toBe(true)
    const res = await loginWithZaloMiniAppSdk('tenant-1')
    expect(res.mode).toBe('open_hub_required')
  })

  it('calls authApi.getZaloLoginUrl when allowHttpRedirect is explicitly true', async () => {
    const loc = {
      protocol: 'http:',
      hostname: 'localhost',
      origin: 'http://localhost:5173',
      href: 'http://localhost:5173/app',
    }
    vi.stubGlobal('window', { location: loc })
    const spy = vi.spyOn(authApi, 'getZaloLoginUrl').mockResolvedValue({
      data: {
        authorization_url: 'https://oauth.zaloapp.com/v4/permission?app_id=3943211615741207291',
      },
    })

    const res = await loginWithZaloMiniAppSdk('tenant-1', { allowHttpRedirect: true })
    expect(spy).toHaveBeenCalledWith('tenant-1', 'http://localhost:5173/auth/zalo/callback')
    expect(res.mode).toBe('web_oauth_redirect')
    expect(loc.href).toContain('oauth.zaloapp.com')
  })

  it('includes valid app-config.json and zmp-cli.json bound to PrimeraLoyalty Mini App', () => {
    const root = path.resolve(process.cwd())
    const appConfig = JSON.parse(fs.readFileSync(path.join(root, 'app-config.json'), 'utf8'))
    const zmpCli = JSON.parse(fs.readFileSync(path.join(root, 'zmp-cli.json'), 'utf8'))
    expect(appConfig.app.title).toBe('Primera Loyalty')
    expect(zmpCli.appId).toBe('354838590194035512')
    expect(zmpCli.name).toBe('PrimeraLoyalty')
  })
})
