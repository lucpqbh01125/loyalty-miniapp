import fs from 'node:fs'
import path from 'node:path'
import { describe, expect, it } from 'vitest'
import vi from '@/i18n/locales/vi'
import en from '@/i18n/locales/en'

const srcRoot = path.resolve(process.cwd(), 'src')

function readSrc(relPath) {
  return fs.readFileSync(path.join(srcRoot, relPath), 'utf8')
}

function walkFiles(dir) {
  const results = []
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name)
    if (entry.isDirectory()) {
      results.push(...walkFiles(full))
    } else if (/\.(vue|js|css)$/.test(entry.name)) {
      results.push(full)
    }
  }
  return results
}

describe('Role Separation (Admin vs Staff POS) & Loyalty Differentiators', () => {
  it('mounts PortalCatalogInventoryView in Admin Portal with Foxgo UI primitives', () => {
    const adminShell = readSrc('views/merchant-portal/MerchantPortalShell.vue')
    expect(adminShell).toContain('PortalCatalogInventoryView')
    expect(adminShell).toContain("key: 'catalog_inventory'")

    const catalogView = readSrc('views/merchant-portal/PortalCatalogInventoryView.vue')
    expect(catalogView).toContain('PageHeader')
    expect(catalogView).toContain('CCard')
    expect(catalogView).toContain('VButton')
    expect(catalogView).toContain('portalApi.adjustInventory')
    expect(catalogView).toContain('portalApi.updateSku')
  })

  it('keeps Staff POS Inventory focused on branch stock-in and removes master SKU/Supplier creation', () => {
    const posInv = readSrc('views/mini-pos/PosInventoryView.vue')
    expect(posInv).toContain('prefillRestock')
    expect(posInv).toContain('adminManagedCatalog')
    expect(posInv).not.toContain('posApi.createSku')
    expect(posInv).not.toContain('posApi.createSupplier')
  })

  it('equips Staff POS Checkout with Quick Member, Parked Bills, Cashier Copilot, and 80mm Claim QR Receipt', () => {
    const checkout = readSrc('views/mini-pos/PosCheckoutView.vue')
    expect(checkout).toContain('PosReceiptModal')
    expect(checkout).toContain('posApi.createMember')
    expect(checkout).toContain('copilotUpgradeHint')
    expect(checkout).toContain('assistRedeemReward')
    expect(checkout).toContain('confirmParkBill')
    expect(checkout).toContain('changeDueVnd')

    const receipt = readSrc('components/pos/PosReceiptModal.vue')
    expect(receipt).toContain('BaseQrView')
    expect(receipt).toContain('PRIMERA_CLAIM|')
    expect(receipt).toContain('bridgeClaimCodeToApp')

    const homeTab = readSrc('views/customer-app/HomeTab.vue')
    expect(homeTab).toContain('claim-bill')
    const appShell = readSrc('views/customer-app/CustomerAppShell.vue')
    expect(appShell).toContain('appApi.claimBillPoints')
  })

  it('wires full CRUD & Segment Bonus in Admin Portal views', () => {
    const members = readSrc('views/merchant-portal/PortalMembersView.vue')
    expect(members).toContain('portalApi.createMember')
    expect(members).toContain('portalApi.updateMember')
    expect(members).toContain('portalApi.grantSegmentBonus')

    const rewards = readSrc('views/merchant-portal/PortalRewardsCampaignsView.vue')
    expect(rewards).toContain('portalApi.updateReward')
    expect(rewards).toContain('portalApi.updateCampaign')

    const wl = readSrc('views/merchant-portal/PortalWhiteLabelView.vue')
    expect(wl).toContain('portalApi.getStores')
    expect(wl).toContain('portalApi.updateStore')
  })

  it('provides synchronized vi and en i18n keys for new modules and templates', () => {
    for (const dict of [vi, en]) {
      expect(dict.nav.catalogInventory).toBeTruthy()
      expect(dict.portal.catalogTitle).toBeTruthy()
      expect(dict.portal.segmentBonusBtn).toBeTruthy()
      expect(dict.pos.parkBillBtn).toBeTruthy()
      expect(dict.pos.adminManagedCatalog).toBeTruthy()
      expect(dict.notification.templates.billClaimedTitle).toBeTruthy()
      expect(dict.notification.templates.segmentBonusTitle).toBeTruthy()
      expect(dict.notification.templates.inventoryAdjustedTitle).toBeTruthy()
    }
  })

  it('enforces zero v-html and zero ₫ currency symbols across frontend/src', () => {
    const files = walkFiles(srcRoot)
    for (const file of files) {
      const content = fs.readFileSync(file, 'utf8')
      expect(content, `${file} must not use v-html`).not.toContain('v-html')
      expect(content, `${file} must not use raw ₫ symbol`).not.toContain('₫')
    }
  })
})
