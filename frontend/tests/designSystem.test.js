import fs from 'node:fs'
import path from 'node:path'
import { describe, expect, it } from 'vitest'

const srcRoot = path.resolve(process.cwd(), 'src')

function readSrc(relPath) {
  return fs.readFileSync(path.join(srcRoot, relPath), 'utf8')
}

function walkSrc(dir = srcRoot) {
  const out = []
  for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, ent.name)
    if (ent.isDirectory()) {
      out.push(...walkSrc(full))
    } else {
      out.push(full)
    }
  }
  return out
}

describe('Unified Admin & Employee SaaS Layout & Design System', () => {
  it('provides shared layout and base UI primitives', () => {
    const requiredFiles = [
      'components/layout/WorkspaceLayout.vue',
      'components/layout/AppSidebar.vue',
      'components/layout/AppHeader.vue',
      'components/base/PageHeader.vue',
      'components/base/BasePagination.vue',
      'components/base/AsyncStateBlock.vue',
      'components/base/BaseBadge.vue',
      'components/base/BaseModal.vue',
    ]
    for (const file of requiredFiles) {
      expect(fs.existsSync(path.join(srcRoot, file))).toBe(true)
    }
  })

  it('mounts both Admin and Employee shells on the same WorkspaceLayout', () => {
    const adminShell = readSrc('views/merchant-portal/MerchantPortalShell.vue')
    const employeeShell = readSrc('views/mini-pos/MiniPosShell.vue')
    expect(adminShell).toContain(
      "import WorkspaceLayout from '@/components/layout/WorkspaceLayout.vue'"
    )
    expect(employeeShell).toContain(
      "import WorkspaceLayout from '@/components/layout/WorkspaceLayout.vue'"
    )
    expect(employeeShell).not.toContain('pos-topbar')
    expect(adminShell).not.toContain('portal-sidebar')
  })

  it('uses shared PageHeader across all 6 Admin and 4 Employee views', () => {
    const pages = [
      'views/merchant-portal/PortalOverviewView.vue',
      'views/merchant-portal/PortalMembersView.vue',
      'views/merchant-portal/PortalPointsRulesView.vue',
      'views/merchant-portal/PortalRewardsCampaignsView.vue',
      'views/merchant-portal/PortalWhiteLabelView.vue',
      'views/merchant-portal/PortalApiAuditView.vue',
      'views/mini-pos/PosCheckoutView.vue',
      'views/mini-pos/PosRedeemVerifyView.vue',
      'views/mini-pos/PosBillsRefundView.vue',
      'views/mini-pos/PosInventoryView.vue',
    ]
    for (const page of pages) {
      const content = readSrc(page)
      expect(content, `${page} should import PageHeader`).toContain('PageHeader')
    }
  })

  it('provides unified mobile typography, button scale, segmented tabs, and shared skeleton', () => {
    expect(fs.existsSync(path.join(srcRoot, 'components/base/BaseSkeleton.vue'))).toBe(true)

    const tokens = readSrc('styles/tokens.css')
    for (const token of [
      '--mobile-canvas',
      '--m-font-body: 1rem',
      '--m-btn-h: 3.1429rem',
      '--m-btn-sm-h: 2.4286rem',
      '--z-toast',
    ]) {
      expect(tokens, `tokens.css should define ${token}`).toContain(token)
    }

    const components = readSrc('styles/components.css')
    for (const cls of [
      '.btn-outline',
      '.btn-ghost',
      '.btn-icon',
      '.m-seg',
      '.m-list-card',
      '.m-ticket',
      '.m-ticket-perf',
      '.switch-toggle',
      '.field-error',
    ]) {
      expect(components, `components.css should define ${cls}`).toContain(cls)
    }
  })

  it('uses BaseSkeleton and guards desktop-only POS demo buttons in native Zalo mode', () => {
    for (const tab of [
      'views/customer-app/RewardsTab.vue',
      'views/customer-app/WalletTab.vue',
      'views/customer-app/HistoryTierTab.vue',
    ]) {
      const content = readSrc(tab)
      expect(content, `${tab} should use BaseSkeleton`).toContain('BaseSkeleton')
    }

    expect(readSrc('views/customer-app/MemberQrSheet.vue')).toContain('isNativeZaloMiniAppMode')
    expect(readSrc('views/customer-app/WalletTab.vue')).toContain('isNativeZaloMiniAppMode')
    expect(readSrc('App.vue')).toContain('ZaloConnectModal')
  })

  it('satisfies UI Guidelines accessibility, focus-visible, reduced-motion, and rem touch rules', () => {
    const mainCss = readSrc('styles/main.css')
    expect(mainCss).toContain(':focus-visible')
    expect(mainCss).toContain('prefers-reduced-motion: reduce')

    const tokens = readSrc('styles/tokens.css')
    expect(tokens).toContain('--control-height-md: 3.1429rem')
    expect(tokens).toContain('--control-height-touch: 3.4286rem')

    const customerShell = readSrc('views/customer-app/CustomerAppShell.vue')
    const sidebar = readSrc('components/layout/AppSidebar.vue')
    expect(customerShell).toContain('aria-current')
    expect(sidebar).toContain('aria-current')
  })

  it('implements Foxgo Admin workspace shell, TagsView, multi-tone stat cards, and isolated dark mode', () => {
    expect(fs.existsSync(path.join(srcRoot, 'components/layout/AppTagsView.vue'))).toBe(true)

    const tokens = readSrc('styles/tokens.css')
    expect(tokens).toContain('html.dark')
    expect(tokens).toContain('html.dark .iphone-screen')
    expect(tokens).toContain('--ws-content-bg')

    const components = readSrc('styles/components.css')
    for (const cls of ['.fx-stat-card', '.fx-filter-bar', '.fx-quick-card', '.tone--primary']) {
      expect(components, `components.css should define ${cls}`).toContain(cls)
    }

    const layout = readSrc('components/layout/WorkspaceLayout.vue')
    expect(layout).toContain('AppTagsView')
  })

  it('provides reusable Foxgo UI library (VButton, VInput, VSelect, VStatus, CCard, VTextarea) with tactile shadow and safe live autocomplete', () => {
    const uiFiles = [
      'components/ui/VButton.vue',
      'components/ui/VInput.vue',
      'components/ui/VSelect.vue',
      'components/ui/VStatus.vue',
      'components/ui/CCard.vue',
      'components/ui/VTextarea.vue',
      'components/ui/index.js',
    ]
    for (const file of uiFiles) {
      expect(fs.existsSync(path.join(srcRoot, file)), `${file} should exist`).toBe(true)
    }

    const vButton = readSrc('components/ui/VButton.vue')
    expect(vButton).toContain('border-width: 0.2857rem')
    expect(vButton).toContain('0 0.2857rem 0 0 var(--btn-primary-lip)')
    expect(vButton).toContain('0 0.2857rem 0 0 var(--btn-secondary-lip)')

    const vInput = readSrc('components/ui/VInput.vue')
    expect(vInput).toContain('suggestions')
    expect(vInput).toContain('splitHighlight')
    expect(vInput).not.toContain('v-html')

    const cCard = readSrc('components/ui/CCard.vue')
    expect(cCard).toContain('overflow: visible')

    const mainJs = readSrc('main.js')
    expect(mainJs).toContain('FoxgoUiPlugin')

    const viewsUsingFoxgoUi = [
      'views/merchant-portal/PortalOverviewView.vue',
      'views/merchant-portal/PortalMembersView.vue',
      'views/merchant-portal/PortalPointsRulesView.vue',
      'views/merchant-portal/PortalRewardsCampaignsView.vue',
      'views/merchant-portal/PortalWhiteLabelView.vue',
      'views/merchant-portal/PortalApiAuditView.vue',
      'views/mini-pos/PosCheckoutView.vue',
      'views/mini-pos/PosRedeemVerifyView.vue',
      'views/mini-pos/PosBillsRefundView.vue',
      'views/mini-pos/PosInventoryView.vue',
    ]
    for (const view of viewsUsingFoxgoUi) {
      const content = readSrc(view)
      expect(content, `${view} should use CCard`).toContain('CCard')
      expect(content, `${view} should use VButton`).toContain('VButton')
    }

    const membersView = readSrc('views/merchant-portal/PortalMembersView.vue')
    expect(membersView).toContain(':suggestions="memberSuggestions"')
    expect(membersView).not.toContain('>Tìm kiếm<')

    const checkoutView = readSrc('views/mini-pos/PosCheckoutView.vue')
    expect(checkoutView).toContain(':suggestions="skuSuggestions"')
    expect(checkoutView).toContain(':suggestions="memberSuggestions"')

    const appHeader = readSrc('components/layout/AppHeader.vue')
    expect(appHeader).toContain('min-width: 2.5714rem')
    expect(appHeader).toContain('flex-shrink: 1')

    const componentsCss = readSrc('styles/components.css')
    expect(componentsCss).toContain('min-width: 48.5714rem')
  })

  it('budgets VButton 3D box-shadow inside control height so VButton, VInput, and VSelect align on the same row', () => {
    const vButton = readSrc('components/ui/VButton.vue')
    expect(vButton).toContain('height: calc(var(--btn-h) - var(--btn-lip))')
    expect(vButton).toContain('margin-bottom: var(--btn-lip)')
    for (const token of [
      '--btn-h: 2.2857rem',
      '--btn-h: 2.5714rem',
      '--btn-h: 2.8571rem',
      '--btn-h: 3.4286rem',
      '--btn-lip: 0.2857rem',
      '--btn-lip: 0rem',
    ]) {
      expect(vButton, `VButton.vue should define ${token}`).toContain(token)
    }

    const vInput = readSrc('components/ui/VInput.vue')
    const vSelect = readSrc('components/ui/VSelect.vue')
    for (const h of [
      'height: 2.2857rem',
      'height: 2.5714rem',
      'height: 2.8571rem',
      'height: 3.4286rem',
    ]) {
      expect(vInput, `VInput.vue should define ${h}`).toContain(h)
      expect(vSelect, `VSelect.vue should define ${h}`).toContain(h)
    }
  })

  it('sets Foxgo 14px = 1rem root scale in styles/main.css', () => {
    const mainCss = readSrc('styles/main.css')
    expect(mainCss).toMatch(/html\s*\{[^}]*font-size:\s*14px;/)
    expect(mainCss).toMatch(/body\s*\{[^}]*font-size:\s*1rem;/)
  })

  it('enforces zero raw color codes outside styles/tokens.css and styles/themeTokens.js', () => {
    const colorRe = /#(?:[0-9a-fA-F]{3,8})\b|rgba?\([^)]+\)|hsla?\([^)]+\)/gi
    const violations = []

    for (const file of walkSrc()) {
      const rel = path.relative(srcRoot, file).replace(/\\/g, '/')
      if (rel === 'styles/tokens.css' || rel === 'styles/themeTokens.js') continue
      const lines = fs.readFileSync(file, 'utf8').split('\n')
      lines.forEach((line, idx) => {
        const matches = line.match(colorRe)
        if (matches) {
          violations.push(`${rel}:${idx + 1} -> ${matches.join(', ')}`)
        }
      })
    }

    expect(violations, `Raw color literals found:\n${violations.join('\n')}`).toEqual([])
  })

  it('enforces zero px units across frontend/src except root html font-size: 14px in styles/main.css', () => {
    const pxRe = /(?:\d+(?:\.\d+)?|\})px\b/gi
    const violations = []

    for (const file of walkSrc()) {
      const rel = path.relative(srcRoot, file).replace(/\\/g, '/')
      const lines = fs.readFileSync(file, 'utf8').split('\n')
      lines.forEach((line, idx) => {
        if (rel === 'styles/main.css' && /^\s*font-size:\s*14px;/.test(line)) return
        const matches = line.match(pxRe)
        if (matches) {
          violations.push(`${rel}:${idx + 1} -> ${matches.join(', ')}`)
        }
      })
    }

    expect(violations, `Raw px units found:\n${violations.join('\n')}`).toEqual([])
  })

  it('enforces a single unified font family across Admin, POS, and MiniApp screens', () => {
    const tokens = readSrc('styles/tokens.css')
    expect(tokens).toMatch(/--font-sans:\s*'Plus Jakarta Sans',\s*'Be Vietnam Pro'/)
    expect(tokens).toMatch(/--font-mono:\s*var\(--font-sans\);/)

    const mainCss = readSrc('styles/main.css')
    expect(mainCss).toMatch(/html\s*\{[^}]*font-family:\s*var\(--font-sans\);/)
    expect(mainCss).toMatch(/body\s*\{[^}]*font-family:\s*var\(--font-sans\);/)
    expect(mainCss).toMatch(/code,\s*pre,\s*kbd,\s*samp\s*\{[^}]*font-family:\s*inherit;/)

    const fontViolations = []
    for (const file of walkSrc()) {
      const rel = path.relative(srcRoot, file).replace(/\\/g, '/')
      if (rel === 'styles/tokens.css') continue
      const lines = fs.readFileSync(file, 'utf8').split('\n')
      lines.forEach((line, idx) => {
        const m = line.match(/font-family:\s*([^;]+);/)
        if (!m) return
        const val = m[1].trim()
        if (!['inherit', 'var(--font-sans)', 'var(--font-mono)'].includes(val)) {
          fontViolations.push(`${rel}:${idx + 1} -> ${val}`)
        }
      })
    }

    expect(fontViolations, `Inconsistent font-family found:\n${fontViolations.join('\n')}`).toEqual(
      []
    )
  })
})
