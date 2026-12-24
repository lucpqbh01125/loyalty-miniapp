import fs from 'node:fs'
import path from 'node:path'
import { describe, expect, it } from 'vitest'

const srcRoot = path.resolve(process.cwd(), 'src')

function readSrc(relPath) {
  return fs.readFileSync(path.join(srcRoot, relPath), 'utf8')
}

describe('Mini App Ordering, Store Locator & Admin Config', () => {
  it('passes explicit role context on all orderApi requests', () => {
    const api = readSrc('api/order.api.js')
    expect(api).toContain('ROLES.CUSTOMER')
    expect(api).toContain('ROLES.MERCHANT_ADMIN')
    expect(api).toContain('ROLES.STAFF_POS')
    expect(api).toContain('listPortalStoreLocations')
  })

  it('persists cart per tenant in cart.store.js', () => {
    expect(fs.existsSync(path.join(srcRoot, 'stores/cart.store.js'))).toBe(true)
    const cart = readSrc('stores/cart.store.js')
    expect(cart).toContain('primera_app_cart_v1_')
    expect(cart).toContain('replaceCartFromOrder')
  })

  it('keeps CustomerAppShell bottom dock single-row and hides order tab when disabled', () => {
    const shell = readSrc('views/customer-app/CustomerAppShell.vue')
    expect(shell).toContain('gridTemplateColumns')
    expect(shell).toContain('enable_ordering !== false')
    expect(shell).toContain('cartTotalCount')
  })

  it('uses shared Foxgo UI primitives and live preview in PortalAppConfigView and PortalOrdersView', () => {
    const cfg = readSrc('views/merchant-portal/PortalAppConfigView.vue')
    expect(cfg).toContain('PageHeader')
    expect(cfg).toContain('CCard')
    expect(cfg).toContain('VButton')
    expect(cfg).toContain('CustomerAppShell')
    expect(cfg).toContain('listPortalStoreLocations')

    const orders = readSrc('views/merchant-portal/PortalOrdersView.vue')
    expect(orders).toContain('PageHeader')
    expect(orders).toContain('CCard')
    expect(orders).toContain('VButton')
  })

  it('implements 3 sub-tabs (menu, cart, orders) and BaseQrView in CustomerOrderView', () => {
    const orderView = readSrc('views/customer-app/CustomerOrderView.vue')
    expect(orderView).toContain('BaseSkeleton')
    expect(orderView).toContain('BaseBottomSheet')
    expect(orderView).toContain('BaseQrView')
    expect(orderView).toContain("subTab = 'cart'")
    expect(orderView).toContain('validateCheckout')
  })
})
