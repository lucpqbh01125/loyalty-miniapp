import fs from 'node:fs'
import path from 'node:path'
import { describe, expect, it } from 'vitest'
import { buildCsvContent, escapeCsvCell } from '@/utils/exportCsv'
import vi from '@/i18n/locales/vi'
import en from '@/i18n/locales/en'

const srcRoot = path.resolve(process.cwd(), 'src')

function readSrc(relPath) {
  return fs.readFileSync(path.join(srcRoot, relPath), 'utf8')
}

describe('Ecosystem Expansion: Missions/Referrals, SKU Bonus, Shifts, Staff & CSV', () => {
  it('escapes CSV values safely and neutralizes spreadsheet formula injection with UTF-8 BOM', () => {
    expect(escapeCsvCell('=CMD("calc")')).toBe(`"'=CMD(""calc"")"`)
    expect(escapeCsvCell('+1234')).toBe("'+1234")
    expect(escapeCsvCell('-99')).toBe("'-99")
    expect(escapeCsvCell('@SUM(A1:A2)')).toBe("'@SUM(A1:A2)")
    expect(escapeCsvCell('Cà phê, "Đặc sản"')).toBe('"Cà phê, ""Đặc sản"""')

    const csv = buildCsvContent(
      [
        { label: 'Mã', key: 'code' },
        { label: 'Tên', key: 'name' },
      ],
      [{ code: 'CF-001', name: 'Cà phê Arabica' }]
    )
    expect(csv.startsWith('\uFEFF')).toBe(true)
    expect(csv).toContain('Mã,Tên\r\nCF-001,Cà phê Arabica')
  })

  it('wires SKU promo bonus points (LC-02) and removes unused SePay modal', () => {
    expect(fs.existsSync(path.join(srcRoot, 'components/pos/PosVietQrModal.vue'))).toBe(false)

    const checkout = readSrc('views/mini-pos/PosCheckoutView.vue')
    expect(checkout).toContain('sku.bonus_points')
    expect(checkout).not.toContain('PosVietQrModal')

    const catalog = readSrc('views/merchant-portal/PortalCatalogInventoryView.vue')
    expect(catalog).toContain('skuForm.bonus_points')
  })

  it('wires Gamified Missions, Daily Check-In Streak, Referral & Admin Missions Manager', () => {
    const missionsTab = readSrc('views/customer-app/MissionsTab.vue')
    expect(missionsTab).toContain('appApi.getMissions')
    expect(missionsTab).toContain('appApi.checkInDaily')
    expect(missionsTab).toContain('appApi.claimMission')
    expect(missionsTab).toContain('appApi.applyReferral')
    expect(missionsTab).toContain('BaseSkeleton')

    const appShell = readSrc('views/customer-app/CustomerAppShell.vue')
    expect(appShell).toContain('MissionsTab')
    expect(appShell).toContain("key: 'missions'")

    const rewardsView = readSrc('views/merchant-portal/PortalRewardsCampaignsView.vue')
    expect(rewardsView).toContain('portalApi.getMissions')
    expect(rewardsView).toContain('portalApi.createMission')
    expect(rewardsView).toContain('portalApi.toggleMission')
  })

  it('wires POS Cashier Shifts, Admin Staff CRUD, Branch Breakdown & CSV Export', () => {
    const shiftsView = readSrc('views/mini-pos/PosShiftsView.vue')
    expect(shiftsView).toContain('PageHeader')
    expect(shiftsView).toContain('posApi.openShift')
    expect(shiftsView).toContain('posApi.closeShift')

    const posShell = readSrc('views/mini-pos/MiniPosShell.vue')
    expect(posShell).toContain('PosShiftsView')
    expect(posShell).toContain("key: 'shifts'")

    const wlView = readSrc('views/merchant-portal/PortalWhiteLabelView.vue')
    expect(wlView).toContain('portalApi.getStaff')
    expect(wlView).toContain('portalApi.createStaff')
    expect(wlView).toContain('portalApi.toggleStaff')

    const overview = readSrc('views/merchant-portal/PortalOverviewView.vue')
    expect(overview).toContain('overview.store_breakdown')

    expect(readSrc('views/merchant-portal/PortalMembersView.vue')).toContain('exportRowsToCsv')
    expect(readSrc('views/merchant-portal/PortalPointsRulesView.vue')).toContain('exportRowsToCsv')
    expect(readSrc('views/mini-pos/PosBillsRefundView.vue')).toContain('exportRowsToCsv')
  })

  it('keeps new vi and en i18n keys synchronized', () => {
    for (const dict of [vi, en]) {
      expect(dict.common.exportCsv).toBeTruthy()
      expect(dict.nav.shifts).toBeTruthy()
      expect(dict.pos.shiftsTitle).toBeTruthy()
      expect(dict.portal.missionsTab).toBeTruthy()
      expect(dict.portal.staffTitle).toBeTruthy()
      expect(dict.portal.branchPerfTitle).toBeTruthy()
      expect(dict.notification.templates.shiftClosedTitle).toBeTruthy()
      expect(dict.notification.templates.missionClaimedTitle).toBeTruthy()
    }
  })
})
