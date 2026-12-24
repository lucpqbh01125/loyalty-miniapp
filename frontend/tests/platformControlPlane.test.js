import fs from 'node:fs'
import path from 'node:path'
import { afterEach, describe, expect, it } from 'vitest'
import { POS_VENDORS, ROLES, ROLE_TABS, getPosVendorLabel } from '@/constants'
import { platformApi, portalApi } from '@/api'
import {
  buildNormalizedPreview,
  buildVendorSamplePayload,
  getOpenApiEndpointsCatalog,
  getVendorAdminSetupKey,
  getVendorFieldMappings,
} from '@/utils/posIntegrationBlueprints'
import { setLocale, t } from '@/i18n'
import vi from '@/i18n/locales/vi'
import en from '@/i18n/locales/en'
import {
  clearEnterpriseRequests,
  consumePlatformProvisionQueue,
  latestPendingEnterpriseRequest,
  markEnterpriseRequestApproved,
  normalizeEnterpriseCode,
  pendingEnterpriseRequests,
  queuePlatformProvisionFromRequest,
  rejectEnterpriseRequest,
  submitEnterpriseRequest,
} from '@/stores/enterpriseRequest.store'
import { notificationStore, resetNotifications } from '@/stores/notification.store'

const srcRoot = path.resolve(process.cwd(), 'src')

function readSrc(relPath) {
  return fs.readFileSync(path.join(srcRoot, relPath), 'utf8')
}

describe('Platform Control Plane (4th Role: PLATFORM_ADMIN & Multi-POS Hub)', () => {
  afterEach(() => {
    setLocale('vi')
  })

  it('registers PLATFORM_ADMIN as the 4th workspace role with /platform route and shortcut 4', () => {
    expect(ROLES.PLATFORM_ADMIN).toBe('PLATFORM_ADMIN')
    const platTab = ROLE_TABS.find((tab) => tab.key === ROLES.PLATFORM_ADMIN)
    expect(platTab).toBeTruthy()
    expect(platTab.route).toBe('/platform')
    expect(platTab.shortcut).toBe('4')

    const routerSrc = readSrc('router/index.js')
    expect(routerSrc).toContain("path: '/platform'")
    expect(routerSrc).toContain('PlatformAdminShell')
    expect(routerSrc).toContain('ROLES.PLATFORM_ADMIN')
  })

  it('supports vendor-agnostic Multi-POS ecosystem constants and bilingual labels', () => {
    const codes = POS_VENDORS.map((v) => v.code)
    for (const vendor of [
      'KIOTVIET',
      'SAPO',
      'HARAVAN',
      'IPOS',
      'POSAPP',
      'CUKCUK',
      'POS365',
      'CUSTOM_API',
    ]) {
      expect(codes).toContain(vendor)
    }

    setLocale('vi')
    expect(t('constants.roles.platformAdmin')).toBe('4. Quản trị Nền tảng')
    expect(getPosVendorLabel('SAPO')).toBe('Sapo POS')

    setLocale('en')
    expect(t('constants.roles.platformAdmin')).toBe('4. Platform Admin')
    expect(getPosVendorLabel('SAPO')).toBe('Sapo POS')
  })

  it('mounts PlatformAdminShell on WorkspaceLayout and uses Foxgo primitives across all 4 platform views', () => {
    const shell = readSrc('views/platform-admin/PlatformAdminShell.vue')
    expect(shell).toContain("import WorkspaceLayout from '@/components/layout/WorkspaceLayout.vue'")
    expect(shell).toContain('PlatformOverviewView')
    expect(shell).toContain('PlatformTenantsView')
    expect(shell).toContain('PlatformPosHubView')
    expect(shell).toContain('PlatformAuditHealthView')

    for (const view of [
      'views/platform-admin/PlatformOverviewView.vue',
      'views/platform-admin/PlatformTenantsView.vue',
      'views/platform-admin/PlatformPosHubView.vue',
      'views/platform-admin/PlatformAuditHealthView.vue',
    ]) {
      const content = readSrc(view)
      expect(content, `${view} should use PageHeader`).toContain('PageHeader')
      expect(content, `${view} should use CCard`).toContain('CCard')
      expect(content, `${view} should use VButton`).toContain('VButton')
    }
  })

  it('locks SaaS plan self-upgrade in Merchant Portal so only Platform Admin governs plans', () => {
    const wl = readSrc('views/merchant-portal/PortalWhiteLabelView.vue')
    expect(wl).not.toContain('v-model="draft.saas_plan"')
    expect(wl).toContain('managedByPlatformHint')
    expect(wl).toContain('openPlatformGovernance')
  })

  it('exposes complete platformApi contract and synchronized platform.* i18n keys', () => {
    for (const fn of [
      'getOverview',
      'getTenants',
      'provisionTenant',
      'updateTenantGovernance',
      'toggleTenantStatus',
      'rotateTenantApiKey',
      'getPosConnectors',
      'createPosConnector',
      'updatePosConnector',
      'togglePosConnector',
      'simulatePosOrder',
      'getPosWebhooks',
      'simulateNativeWebhook',
      'getAuditLogs',
      'reconcileGlobalLedgers',
    ]) {
      expect(typeof platformApi[fn]).toBe('function')
    }
    expect(typeof portalApi.getPosHub).toBe('function')

    for (const dict of [vi, en]) {
      expect(dict.platform.masterControlBadge).toBeTruthy()
      expect(dict.platform.overview.title).toBeTruthy()
      expect(dict.platform.tenants.provisionBtn).toBeTruthy()
      expect(dict.platform.posHub.simRunBtn).toBeTruthy()
      expect(dict.platform.audit.reconcileBtn).toBeTruthy()
      expect(dict.platform.guide.modalTitle).toBeTruthy()
      expect(dict.platform.webhooks.cardTitle).toBeTruthy()
    }
  })

  it('builds native POS webhook blueprints, field mappings, and full 8-endpoint Open API catalog', () => {
    const kv = buildVendorSamplePayload('KIOTVIET', {
      orderId: 'HD001',
      amountVnd: 250000,
      phone: '0988777666',
    })
    expect(kv.Notifications[0].Action).toBe('invoice.update')
    expect(kv.Notifications[0].Data[0].Code).toBe('HD001')

    const sapo = buildVendorSamplePayload('SAPO', {
      eventType: 'ORDER_REFUNDED',
      orderId: 'SP-99',
      amountVnd: 120000,
      phone: '0912345678',
    })
    expect(sapo.financial_status).toBe('refunded')
    expect(sapo.order_number).toBe('SP-99')

    const haravan = buildVendorSamplePayload('HARAVAN', {
      orderId: 'HV-77',
      amountVnd: 450000,
      phone: '0909123123',
    })
    expect(haravan.financial_status).toBe('paid')
    expect(haravan.total_price).toBe('450000.00')

    const norm = buildNormalizedPreview('SAPO', { orderId: 'SP-01', amountVnd: 350000 })
    expect(norm.idempotency_key).toBe('wh:sapo:order_paid:SP-01')
    expect(norm.auto_enroll_if_new_phone).toBe(true)

    for (const vendor of ['KIOTVIET', 'SAPO', 'HARAVAN', 'IPOS', 'CUSTOM_API']) {
      expect(getVendorFieldMappings(vendor).length).toBe(5)
      expect(getVendorAdminSetupKey(vendor)).toContain('platform.guide.vendorSteps')
    }

    const catalog = getOpenApiEndpointsCatalog({
      origin: 'https://demo.primeralabs.vn',
      apiKey: 'hai_live_demo',
      vendor: 'SAPO',
      connectorCode: 'HAI-SAPO-01',
    })
    expect(catalog.length).toBe(8)
    expect(catalog[0].path).toBe('/api/open/v1/webhooks/SAPO/HAI-SAPO-01')
    expect(catalog[0].curl).toContain('hai_live_demo')
  })

  it('mounts PosIntegrationGuideModal in both Platform POS Hub and Merchant Portal API Audit', () => {
    const modal = readSrc('components/workspace/PosIntegrationGuideModal.vue')
    expect(modal).toContain('buildVendorSamplePayload')
    expect(modal).toContain('getOpenApiEndpointsCatalog')
    expect(modal).toContain('platformApi.simulateNativeWebhook')

    const posHub = readSrc('views/platform-admin/PlatformPosHubView.vue')
    expect(posHub).toContain('PosIntegrationGuideModal')
    expect(posHub).toContain('platformApi.getPosWebhooks')

    const portalApiView = readSrc('views/merchant-portal/PortalApiAuditView.vue')
    expect(portalApiView).toContain('PosIntegrationGuideModal')
    expect(portalApiView).toContain('portalApi.getPosHub')
  })

  it('guards Portal, POS, and App shells with EnterpriseProvisionGate when no active tenant exists and wires Platform approval flow', () => {
    expect(fs.existsSync(path.join(srcRoot, 'components/workspace/EnterpriseProvisionGate.vue'))).toBe(
      true
    )

    for (const shell of [
      'views/merchant-portal/MerchantPortalShell.vue',
      'views/mini-pos/MiniPosShell.vue',
      'views/customer-app/CustomerAppShell.vue',
    ]) {
      const content = readSrc(shell)
      expect(content, `${shell} should import EnterpriseProvisionGate`).toContain(
        'EnterpriseProvisionGate'
      )
      expect(content, `${shell} should gate when !activeTenant`).toContain('!activeTenant')
    }

    const tenantsView = readSrc('views/platform-admin/PlatformTenantsView.vue')
    expect(tenantsView).toContain('pendingEnterpriseRequests')
    expect(tenantsView).toContain('openProvisionFromRequest')
    expect(tenantsView).toContain('configureProvisionedTenant')
    expect(tenantsView).toContain("inspectTenantWorkspace(tenantId, 'whitelabel')")

    const overviewView = readSrc('views/platform-admin/PlatformOverviewView.vue')
    expect(overviewView).toContain('pendingEnterpriseRequests')

    clearEnterpriseRequests()
    resetNotifications()

    expect(normalizeEnterpriseCode('Cà Phê Đặc Sản 01!')).toBe('CA_PHE_DAC_SAN_01')

    const created = submitEnterpriseRequest({
      name: 'Cà Phê Primera',
      code: 'ca phe primera',
      saas_plan: 'ENTERPRISE',
      contact_email: 'owner@primera.vn',
      contract_note: '3 stores using KiotViet',
    })
    expect(created).not.toBeNull()
    expect(created.code).toBe('CA_PHE_PRIMERA')
    expect(pendingEnterpriseRequests.value.length).toBe(1)
    expect(latestPendingEnterpriseRequest.value?.id).toBe(created.id)
    expect(
      notificationStore.items.some(
        (n) => n.titleKey === 'notification.templates.enterpriseReqSubmittedTitle'
      )
    ).toBe(true)

    queuePlatformProvisionFromRequest(created)
    const queued = consumePlatformProvisionQueue()
    expect(queued.autoOpenProvision).toBe(true)
    expect(queued.prefillDraft?.code).toBe('CA_PHE_PRIMERA')
    expect(consumePlatformProvisionQueue().autoOpenProvision).toBe(false)

    const approved = markEnterpriseRequestApproved(created.id, 'tenant-uuid-1')
    expect(approved?.status).toBe('APPROVED')
    expect(pendingEnterpriseRequests.value.length).toBe(0)
    expect(
      notificationStore.items.some(
        (n) => n.titleKey === 'notification.templates.enterpriseReqApprovedTitle'
      )
    ).toBe(true)

    const second = submitEnterpriseRequest({ name: 'Bakery Demo', code: 'BAKERY' })
    expect(pendingEnterpriseRequests.value.length).toBe(1)
    rejectEnterpriseRequest(second.id)
    expect(pendingEnterpriseRequests.value.length).toBe(0)

    clearEnterpriseRequests()
    resetNotifications()
  })
})
