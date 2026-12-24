import { t } from '@/i18n'
import { WHITELABEL_PRESET_THEMES } from '@/styles/themeTokens'

export const ROLES = {
  CUSTOMER: 'CUSTOMER',
  STAFF_POS: 'STAFF_POS',
  MERCHANT_ADMIN: 'MERCHANT_ADMIN',
  PLATFORM_ADMIN: 'PLATFORM_ADMIN',
}

export const ROLE_TABS = [
  {
    key: ROLES.CUSTOMER,
    route: '/app',
    shortcut: '1',
    get label() {
      return t('constants.roles.customer')
    },
    shortLabel: 'Mini App',
  },
  {
    key: ROLES.STAFF_POS,
    route: '/pos',
    shortcut: '2',
    get label() {
      return t('constants.roles.staffPos')
    },
    shortLabel: 'Mini POS',
  },
  {
    key: ROLES.MERCHANT_ADMIN,
    route: '/portal',
    shortcut: '3',
    get label() {
      return t('constants.roles.merchantAdmin')
    },
    shortLabel: 'Admin Portal',
  },
  {
    key: ROLES.PLATFORM_ADMIN,
    route: '/platform',
    shortcut: '4',
    get label() {
      return t('constants.roles.platformAdmin')
    },
    shortLabel: 'Platform',
  },
]

export const TIERS = {
  STANDARD: 'STANDARD',
  GOLD: 'GOLD',
  DIAMOND: 'DIAMOND',
}

export const TIER_META = {
  STANDARD: {
    get label() {
      return t('constants.tiers.STANDARD')
    },
    tone: 'neutral',
    badgeBg: 'var(--bg-subtle)',
    badgeColor: 'var(--text-secondary)',
  },
  GOLD: {
    get label() {
      return t('constants.tiers.GOLD')
    },
    tone: 'warning',
    badgeBg: 'var(--amber-150)',
    badgeColor: 'var(--amber-750)',
  },
  DIAMOND: {
    get label() {
      return t('constants.tiers.DIAMOND')
    },
    tone: 'indigo',
    badgeBg: 'var(--violet-100)',
    badgeColor: 'var(--violet-800)',
  },
}

export const SAAS_PLANS = [
  {
    code: 'BASIC',
    get label() {
      return getPlanLabel('BASIC')
    },
    maxStores: 2,
    openApi: false,
    get summary() {
      return t('constants.plans.BASIC')
    },
  },
  {
    code: 'BUSINESS',
    get label() {
      return getPlanLabel('BUSINESS')
    },
    maxStores: 15,
    openApi: true,
    get summary() {
      return t('constants.plans.BUSINESS')
    },
  },
  {
    code: 'ENTERPRISE',
    get label() {
      return getPlanLabel('ENTERPRISE')
    },
    maxStores: 999,
    openApi: true,
    get summary() {
      return t('constants.plans.ENTERPRISE')
    },
  },
]

export const LEDGER_TYPE_META = {
  EARN_BILL: {
    get label() {
      return t('constants.ledgerTypes.EARN_BILL')
    },
    tone: 'success',
  },
  WELCOME_BONUS: {
    get label() {
      return t('constants.ledgerTypes.WELCOME_BONUS')
    },
    tone: 'success',
  },
  MISSION_REWARD: {
    get label() {
      return t('constants.ledgerTypes.MISSION_REWARD')
    },
    tone: 'success',
  },
  REFERRAL_BONUS: {
    get label() {
      return t('constants.ledgerTypes.REFERRAL_BONUS')
    },
    tone: 'orange',
  },
  REDEEM_LOCK: {
    get label() {
      return t('constants.ledgerTypes.REDEEM_LOCK')
    },
    tone: 'warning',
  },
  REDEEM_COMMIT: {
    get label() {
      return t('constants.ledgerTypes.REDEEM_COMMIT')
    },
    tone: 'indigo',
  },
  REDEEM_RELEASE: {
    get label() {
      return t('constants.ledgerTypes.REDEEM_RELEASE')
    },
    tone: 'info',
  },
  REFUND_COMPENSATE: {
    get label() {
      return t('constants.ledgerTypes.REFUND_COMPENSATE')
    },
    tone: 'danger',
  },
  MANUAL_ADJUST: {
    get label() {
      return t('constants.ledgerTypes.MANUAL_ADJUST')
    },
    tone: 'indigo',
  },
  EXPIRE: {
    get label() {
      return t('constants.ledgerTypes.EXPIRE')
    },
    tone: 'danger',
  },
  WORKFLOW_CREDIT: {
    get label() {
      return t('constants.ledgerTypes.WORKFLOW_CREDIT')
    },
    tone: 'success',
  },
  WORKFLOW_DEBIT: {
    get label() {
      return t('constants.ledgerTypes.WORKFLOW_DEBIT')
    },
    tone: 'danger',
  },
}

export const REDEMPTION_STATUS_META = {
  RESERVED: {
    get label() {
      return t('constants.redemptionStatuses.RESERVED')
    },
    tone: 'warning',
  },
  CONFIRMED: {
    get label() {
      return t('constants.redemptionStatuses.CONFIRMED')
    },
    tone: 'success',
  },
  CANCELLED: {
    get label() {
      return t('constants.redemptionStatuses.CANCELLED')
    },
    tone: 'neutral',
  },
  EXPIRED: {
    get label() {
      return t('constants.redemptionStatuses.EXPIRED')
    },
    tone: 'danger',
  },
}

export const REALTIME_EVENTS = [
  'points.earned',
  'redemption.reserved',
  'redemption.confirmed',
  'redemption.released',
  'bill.refunded',
  'whitelabel.updated',
  'inventory.updated',
  'shift.updated',
  'platform.updated',
  'workflow.executed',
  'demo.reset',
]

export const POS_VENDORS = [
  {
    code: 'KIOTVIET',
    tone: 'info',
    get label() {
      return t('constants.posVendors.KIOTVIET')
    },
  },
  {
    code: 'SAPO',
    tone: 'success',
    get label() {
      return t('constants.posVendors.SAPO')
    },
  },
  {
    code: 'HARAVAN',
    tone: 'indigo',
    get label() {
      return t('constants.posVendors.HARAVAN')
    },
  },
  {
    code: 'IPOS',
    tone: 'orange',
    get label() {
      return t('constants.posVendors.IPOS')
    },
  },
  {
    code: 'POSAPP',
    tone: 'warning',
    get label() {
      return t('constants.posVendors.POSAPP')
    },
  },
  {
    code: 'CUKCUK',
    tone: 'danger',
    get label() {
      return t('constants.posVendors.CUKCUK')
    },
  },
  {
    code: 'POS365',
    tone: 'info',
    get label() {
      return t('constants.posVendors.POS365')
    },
  },
  {
    code: 'CUSTOM_API',
    tone: 'neutral',
    get label() {
      return t('constants.posVendors.CUSTOM_API')
    },
  },
]

export function getPosVendorLabel(vendor) {
  if (!vendor) return ''
  return t(`constants.posVendors.${vendor}`, {}, vendor)
}

export const DEFAULT_HOME_BLOCKS = [
  {
    key: 'hero_card',
    get label() {
      return t('constants.homeBlocks.hero_card')
    },
    enabled: true,
    order: 1,
  },
  {
    key: 'quick_actions',
    get label() {
      return t('constants.homeBlocks.quick_actions')
    },
    enabled: true,
    order: 2,
  },
  {
    key: 'featured_rewards',
    get label() {
      return t('constants.homeBlocks.featured_rewards')
    },
    enabled: true,
    order: 3,
  },
  {
    key: 'active_campaigns',
    get label() {
      return t('constants.homeBlocks.active_campaigns')
    },
    enabled: true,
    order: 4,
  },
]

export function getHomeBlockLabel(key, fallback = '') {
  return t(`constants.homeBlocks.${key}`, {}, fallback || key)
}

export function getTierLabel(tier) {
  if (!tier) return ''
  return t(`constants.tiers.${tier}`, {}, tier)
}

export function getPlanLabel(code) {
  if (!code) return ''
  return t(`constants.planNames.${code}`, {}, code)
}

export function getRewardTypeLabel(type) {
  if (!type) return ''
  return t(`constants.rewardTypes.${type}`, {}, type)
}

export function getCampaignTypeLabel(type) {
  if (!type) return ''
  return t(`constants.campaignTypes.${type}`, {}, type)
}

export function getMissionTypeLabel(type) {
  if (!type) return ''
  return t(`constants.missionTypes.${type}`, {}, type)
}

export function getActorRoleLabel(role) {
  if (!role) return ''
  return t(`constants.actorRoles.${role}`, {}, role)
}

export function getAuditActionLabel(action) {
  if (!action) return ''
  return t(`constants.auditActions.${action}`, {}, action)
}

export function getAuditEntityLabel(entity) {
  if (!entity) return ''
  return t(`constants.auditEntities.${entity}`, {}, entity)
}

export const PRESET_THEMES = WHITELABEL_PRESET_THEMES
