<script setup>
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import {
  Flame,
  Gift,
  History,
  Home,
  MoreHorizontal,
  QrCode,
  RefreshCw,
  ShoppingBag,
  Snowflake,
  Wallet,
  X,
} from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BaseSkeleton from '@/components/base/BaseSkeleton.vue'
import PrimeraBrandMark from '@/components/base/PrimeraBrandMark.vue'
import SeasonalSnowfall from '@/components/base/SeasonalSnowfall.vue'
import EnterpriseProvisionGate from '@/components/workspace/EnterpriseProvisionGate.vue'
import { appApi, orderApi } from '@/api'
import { getTierLabel } from '@/constants'
import { useDelayedLoading } from '@/composables/useDelayedLoading'
import { formatNumber } from '@/composables/useFormat'
import { useSeasonalTheme } from '@/composables/useSeasonalTheme'
import { useWhiteLabel } from '@/composables/useWhiteLabel'
import { useI18n } from '@/i18n'
import { isNativeZaloMiniAppMode } from '@/services/zalo.bridge'
import { activeTenant, bumpSyncTick, workspaceStore } from '@/stores/workspace.store'
import { fetchAppHomeData, platformStore, refreshReservedCount } from '@/stores/platform.store'
import { cartTotalCount, loadCartForTenant } from '@/stores/cart.store'
import { pushNotification } from '@/stores/notification.store'
import { notify } from '@/services/miniappNotification.service'
import MiniAppToast from '@/components/customer/MiniAppToast.vue'
import OnboardingConsentView from './OnboardingConsentView.vue'
import CustomerOrderView from './CustomerOrderView.vue'
import HomeTab from './HomeTab.vue'
import MissionsTab from './MissionsTab.vue'
import RewardsTab from './RewardsTab.vue'
import WalletTab from './WalletTab.vue'
import HistoryTierTab from './HistoryTierTab.vue'
import MemberQrSheet from './MemberQrSheet.vue'

const props = defineProps({
  embedded: { type: Boolean, default: false },
  previewMode: { type: Boolean, default: false },
  previewConfig: { type: Object, default: null },
  previewOrderConfig: { type: Object, default: null },
  previewAsGuest: { type: Boolean, default: false },
  initialTab: { type: String, default: 'home' },
})

const { t } = useI18n()
const { isChristmasSeason } = useSeasonalTheme()

const appOrderConfig = ref({ enable_ordering: true })

async function loadAppOrderConfig() {
  if (props.previewMode || !activeTenant.value) {
    appOrderConfig.value = { enable_ordering: true }
    return
  }
  try {
    const res = await orderApi.getAppConfig()
    if (res?.data) {
      appOrderConfig.value = res.data
    }
  } catch {
    // Keep default ordering enabled if config endpoint fails
  }
}

watch(
  [() => activeTenant.value?.id, () => workspaceStore.syncTick, () => props.previewMode],
  () => {
    if (activeTenant.value?.id) {
      loadCartForTenant(activeTenant.value.id)
    }
    loadAppOrderConfig()
  },
  { immediate: true }
)

const effectiveOrderConfig = computed(() => {
  if (props.previewMode && props.previewOrderConfig) {
    return props.previewOrderConfig
  }
  return appOrderConfig.value
})

const TABS = computed(() => {
  const list = [{ key: 'home', label: t('app.tabs.home'), icon: Home }]
  if (effectiveOrderConfig.value?.enable_ordering !== false) {
    list.push({ key: 'order', label: t('app.tabs.order'), icon: ShoppingBag })
  }
  list.push(
    { key: 'missions', label: t('app.tabs.missions'), icon: Flame },
    { key: 'rewards', label: t('app.tabs.rewards'), icon: Gift },
    { key: 'wallet', label: t('app.tabs.wallet'), icon: Wallet },
    { key: 'history', label: t('app.tabs.history'), icon: History }
  )
  return list
})

watch(
  () => effectiveOrderConfig.value?.enable_ordering,
  (enabled) => {
    if (enabled === false && activeTab.value === 'order') {
      activeTab.value = 'home'
    }
  }
)

const activeTab = ref(props.initialTab || 'home')
watch(
  () => props.initialTab,
  (val) => {
    if (val) activeTab.value = val
  }
)
const qrSheetOpen = ref(false)
const preselectedReward = ref(null)
const claimingBill = ref(false)
const showHomeSkeleton = useDelayedLoading(() => platformStore.appHomeLoading, 200)
const tierUpKey = ref(0)
const TIER_RANK = { STANDARD: 0, SILVER: 1, GOLD: 2, DIAMOND: 3 }
let lastMemberIdentity = ''
let lastKnownTier = ''
const footerHidden = ref(false)
let lastScrollTop = 0
let scrollIdleTimer = null

const PULL_TRIGGER_PX = 54
const PULL_MAX_PX = 76
const pullDistance = ref(0)
const pullRefreshing = ref(false)
const pullBodyRef = ref(null)
let pullStartX = 0
let pullStartY = 0
let pullTracking = false

function readClientPoint(e) {
  const touch = e.touches?.[0] || e.changedTouches?.[0]
  if (touch) return { x: touch.clientX, y: touch.clientY }
  return { x: e.clientX ?? 0, y: e.clientY ?? 0 }
}

function onPullStart(e) {
  if (props.previewMode || pullRefreshing.value || needsOnboarding.value) return
  if (e.button !== undefined && e.button !== 0) return
  const el = pullBodyRef.value
  if (!el || el.scrollTop > 0) return
  const tag = String(e.target?.tagName || '').toLowerCase()
  if (['input', 'textarea', 'select', 'button', 'a'].includes(tag)) return
  const pt = readClientPoint(e)
  pullStartX = pt.x
  pullStartY = pt.y
  pullTracking = true
}

function onPullMove(e) {
  if (!pullTracking || pullRefreshing.value) return
  const el = pullBodyRef.value
  if (!el || el.scrollTop > 0) {
    pullTracking = false
    pullDistance.value = 0
    return
  }
  const pt = readClientPoint(e)
  const dx = pt.x - pullStartX
  const dy = pt.y - pullStartY
  if (dy <= 6 || dy <= Math.abs(dx)) {
    if (dy <= 0) pullDistance.value = 0
    return
  }
  pullDistance.value = Math.min(PULL_MAX_PX, Math.round(dy * 0.45))
}

async function triggerPullRefresh() {
  if (pullRefreshing.value || props.previewMode) return
  pullRefreshing.value = true
  pullDistance.value = 44
  try {
    bumpSyncTick()
    await Promise.all([fetchAppHomeData(), refreshReservedCount()])
  } finally {
    pullRefreshing.value = false
    pullDistance.value = 0
  }
}

function onPullEnd() {
  if (!pullTracking) return
  pullTracking = false
  if (pullDistance.value >= PULL_TRIGGER_PX && !pullRefreshing.value) {
    triggerPullRefresh()
  } else if (!pullRefreshing.value) {
    pullDistance.value = 0
  }
}

const pullHeightRem = computed(() => `${(pullDistance.value / 14).toFixed(4)}rem`)
const pullArmed = computed(() => pullDistance.value >= PULL_TRIGGER_PX)

function handleBodyScroll(e) {
  const el = e.target
  if (!el) return
  const top = el.scrollTop || 0
  if (top <= 16) {
    footerHidden.value = false
    lastScrollTop = top
    if (scrollIdleTimer) {
      clearTimeout(scrollIdleTimer)
      scrollIdleTimer = null
    }
    return
  }
  if (Math.abs(top - lastScrollTop) > 4) {
    footerHidden.value = true
    lastScrollTop = top
  }
  if (scrollIdleTimer) {
    clearTimeout(scrollIdleTimer)
  }
  scrollIdleTimer = setTimeout(() => {
    footerHidden.value = false
    scrollIdleTimer = null
  }, 260)
}

watch(activeTab, () => {
  footerHidden.value = false
  lastScrollTop = 0
})

onBeforeUnmount(() => {
  if (scrollIdleTimer) {
    clearTimeout(scrollIdleTimer)
    scrollIdleTimer = null
  }
})
const pendingClaimCode = ref('')

const nativeZalo = computed(
  () => !props.previewMode && !props.embedded && isNativeZaloMiniAppMode()
)

const effectiveConfig = computed(() => {
  if (props.previewMode && props.previewConfig) {
    return props.previewConfig
  }
  return (
    platformStore.appHome?.tenant?.whitelabel_config || activeTenant.value?.whitelabel_config || {}
  )
})

const { brandStyle, visibleBlocks } = useWhiteLabel(() => effectiveConfig.value)

const effectiveHomeData = computed(() => {
  if (props.previewMode) {
    const base = platformStore.appHome || {}
    return {
      is_guest: props.previewAsGuest,
      needs_consent: props.previewAsGuest,
      tenant: {
        name: effectiveConfig.value?.brand_name || activeTenant.value?.name || 'Primera',
        whitelabel_config: effectiveConfig.value,
      },
      member: props.previewAsGuest
        ? null
        : base.member || {
            full_name: t('app.shell.previewMemberName'),
            member_code: 'MBR-DEMO-0108',
            tier: 'GOLD',
            available_points: 1250,
            locked_points: 0,
          },
      tier_multiplier: base.tier_multiplier || 1.5,
      tier_progress: base.tier_progress || {
        current_tier: 'GOLD',
        next_tier: 'DIAMOND',
        points_to_next_tier: 1150,
        progress_percent: 42,
      },
      expiring_soon_points: base.expiring_soon_points || 200,
      featured_rewards: base.featured_rewards || [],
      active_campaigns: base.active_campaigns || [],
    }
  }
  return platformStore.appHome
})

const needsOnboarding = computed(() => {
  if (props.previewMode) return props.previewAsGuest
  return Boolean(
    effectiveHomeData.value?.is_guest ||
    effectiveHomeData.value?.needs_consent ||
    !effectiveHomeData.value?.member
  )
})

const reservedBadgeCount = computed(() => {
  if (props.previewMode || needsOnboarding.value) return 0
  return platformStore.reservedCount
})

const welcomeBonusPoints = computed(() => {
  const campaigns = effectiveHomeData.value?.active_campaigns || []
  const welcome = campaigns.find(
    (c) => c.campaign_type === 'WELCOME_BONUS' && Number(c.bonus_points) > 0
  )
  return Number(welcome?.bonus_points || 0)
})

watch(
  () => [
    effectiveHomeData.value?.tenant?.id || workspaceStore.activeTenantId || '',
    effectiveHomeData.value?.member?.id || effectiveHomeData.value?.member?.member_code || '',
    effectiveHomeData.value?.member?.tier || '',
  ],
  ([tenantId, memberId, tier]) => {
    if (!memberId || !tier) {
      lastMemberIdentity = ''
      lastKnownTier = ''
      return
    }
    const identity = `${tenantId}:${memberId}`
    if (identity !== lastMemberIdentity) {
      lastMemberIdentity = identity
      lastKnownTier = tier
      return
    }
    const prevRank = TIER_RANK[lastKnownTier] ?? -1
    const nextRank = TIER_RANK[tier] ?? -1
    if (prevRank >= 0 && nextRank > prevRank) {
      tierUpKey.value += 1
    }
    lastKnownTier = tier
  }
)

watch(
  [() => workspaceStore.activeTenantId, () => workspaceStore.syncTick],
  async () => {
    if (!props.previewMode && workspaceStore.initialized) {
      await fetchAppHomeData()
      if (
        platformStore.appHome &&
        !platformStore.appHome.is_guest &&
        platformStore.appHome.member
      ) {
        refreshReservedCount()
      }
    }
  },
  { immediate: true }
)

function handleSelectRewardFromHome(reward) {
  if (props.previewMode) return
  preselectedReward.value = reward
  activeTab.value = 'rewards'
}

function handleReserved() {
  activeTab.value = 'wallet'
}

function openZaloHub() {
  if (props.previewMode) return
  workspaceStore.showZaloModal = true
}

async function handleClaimBill(code) {
  const clean = String(code || '').trim()
  if (!clean || props.previewMode || claimingBill.value) return
  claimingBill.value = true
  try {
    const res = await appApi.claimBillPoints(clean)
    const pts = Number(res.data?.points_earned || 0)
    const billNum = res.data?.bill_number || ''
    notify.points({
      title: t('app.shell.claimSuccessTitle', { points: pts }),
      pointsDelta: pts,
      actionKey: `bill:claim:${billNum || clean}`,
    })
    pushNotification({
      type: 'points_earned',
      category: 'transaction',
      tone: 'fox',
      titleKey: 'notification.templates.billClaimedTitle',
      messageKey: 'notification.templates.billClaimedMsg',
      params: { bill: billNum || 'BILL', code: clean, points: `+${pts}` },
      area: 'pos',
      section: 'bills',
      refCode: billNum || clean,
      dedupKey: `claim:${billNum || clean}`,
    })
    pendingClaimCode.value = ''
    await fetchAppHomeData()
    bumpSyncTick()
  } catch (err) {
    notify.error({
      title: t('app.shell.claimFailedTitle'),
      message: err.message,
      actionKey: `bill:claim:${clean}`,
    })
  } finally {
    claimingBill.value = false
  }
}

watch(
  () => workspaceStore.appIncomingClaimCode,
  async (incoming) => {
    if (!incoming || props.previewMode) return
    const code = incoming
    workspaceStore.appIncomingClaimCode = ''
    activeTab.value = 'home'
    pendingClaimCode.value = code
    if (!needsOnboarding.value) {
      await handleClaimBill(code)
    }
  },
  { immediate: true }
)
</script>

<template>
  <div class="iphone-stage" :class="{ embedded, preview: previewMode, 'native-zalo': nativeZalo }">
    <div class="titanium-shell" :style="brandStyle">
      <template v-if="!nativeZalo">
        <span class="hw-btn vol-up" aria-hidden="true" />
        <span class="hw-btn vol-down" aria-hidden="true" />
        <span class="hw-btn power" aria-hidden="true" />
      </template>

      <div class="iphone-screen">
        <SeasonalSnowfall scope="mobile" />
        <MiniAppToast v-if="!previewMode" />
        <div v-if="!nativeZalo" class="ios-statusbar" aria-hidden="true">
          <span class="ios-time">9:41</span>
          <span class="ios-island" />
          <span class="ios-icons">
            <svg width="15" height="10" viewBox="0 0 15 10" fill="currentColor">
              <rect x="0" y="6" width="2.4" height="4" rx="0.8" />
              <rect x="4" y="4" width="2.4" height="6" rx="0.8" />
              <rect x="8" y="2" width="2.4" height="8" rx="0.8" />
              <rect x="12" y="0" width="2.4" height="10" rx="0.8" />
            </svg>
            <svg width="21" height="10" viewBox="0 0 21 10" fill="none">
              <rect
                x="0.6"
                y="0.6"
                width="17.2"
                height="8.8"
                rx="2.4"
                stroke="currentColor"
                stroke-width="1.1"
                opacity="0.45"
              />
              <rect x="2.2" y="2.2" width="13.5" height="5.6" rx="1.2" fill="currentColor" />
              <rect
                x="18.6"
                y="3.2"
                width="1.6"
                height="3.6"
                rx="0.8"
                fill="currentColor"
                opacity="0.55"
              />
            </svg>
          </span>
        </div>

        <!-- Scrollable App Viewport with Clean Sticky Header -->
        <div
          ref="pullBodyRef"
          class="phone-body"
          :class="{ 'has-dock': !needsOnboarding && (previewMode || Boolean(activeTenant)) }"
          @scroll.passive="handleBodyScroll"
          @touchstart.passive="onPullStart"
          @touchmove.passive="onPullMove"
          @touchend="onPullEnd"
          @touchcancel="onPullEnd"
          @mousedown="onPullStart"
          @mousemove="onPullMove"
          @mouseup="onPullEnd"
          @mouseleave="onPullEnd"
        >
          <header class="zalo-topbar" :class="{ 'is-xmas': isChristmasSeason }">
            <div class="brand-ident">
              <span class="brand-logo" :class="{ 'is-mark': (effectiveConfig?.logo_text || 'PR').trim().toUpperCase() === 'PR' }">
                <PrimeraBrandMark
                  v-if="(effectiveConfig?.logo_text || 'PR').trim().toUpperCase() === 'PR'"
                  size="sm"
                  class="brand-logo-mark"
                />
                <template v-else>{{ effectiveConfig?.logo_text }}</template>
                <Snowflake v-if="isChristmasSeason" :size="10" class="brand-xmas-spark" />
              </span>
              <div class="brand-text">
                <div
                  class="brand-title"
                  :title="effectiveConfig?.brand_name || activeTenant?.name || 'Primera'"
                >
                  {{ effectiveConfig?.brand_name || activeTenant?.name || 'Primera' }}
                </div>
                <div class="brand-greet">
                  <span v-if="needsOnboarding" class="greet-name">
                    {{ t('app.shell.guestGreet') }}
                  </span>
                  <span v-else class="greet-name">
                    {{
                      t('app.shell.memberGreet', {
                        name:
                          effectiveHomeData?.member?.full_name?.split(' ').slice(-1)[0] ||
                          t('common.member'),
                      })
                    }}
                    <template v-if="effectiveHomeData?.member?.tier">
                      · {{ getTierLabel(effectiveHomeData.member.tier) }}
                    </template>
                  </span>
                </div>
              </div>
            </div>

            <div class="zalo-right-cluster">
              <button
                v-if="!needsOnboarding && !previewMode && effectiveHomeData?.member"
                type="button"
                class="hdr-qr-btn"
                :aria-label="t('app.shell.openQrAria')"
                :title="t('app.shell.openQrAria')"
                @click="qrSheetOpen = true"
              >
                <span class="hdr-pts tabular">{{
                  formatNumber(effectiveHomeData.member.available_points)
                }}</span>
                <QrCode :size="15" class="hdr-qr-ico" />
              </button>

              <div v-if="!nativeZalo" class="zalo-capsule">
                <button
                  type="button"
                  class="cap-btn"
                  :aria-label="t('app.shell.zaloSettingsAria')"
                  :title="t('app.shell.zaloSettingsTitle')"
                  @click="openZaloHub()"
                >
                  <MoreHorizontal :size="14" />
                </button>
                <span class="cap-sep" />
                <button
                  type="button"
                  class="cap-btn"
                  :aria-label="t('app.shell.zaloCenterAria')"
                  :title="t('layout.zaloCenter')"
                  @click="openZaloHub()"
                >
                  <X :size="13" />
                </button>
              </div>
            </div>
          </header>

          <div
            v-if="!previewMode && (pullDistance > 0 || pullRefreshing)"
            class="pull-refresh-bar"
            :style="{ height: pullHeightRem }"
            aria-live="polite"
          >
            <RefreshCw
              :size="14"
              class="pull-refresh-ico"
              :class="{ 'is-spinning': pullRefreshing, 'is-armed': pullArmed && !pullRefreshing }"
              aria-hidden="true"
            />
            <span>
              {{
                pullRefreshing
                  ? t('app.shell.refreshing')
                  : pullArmed
                    ? t('app.shell.releaseToRefresh')
                    : t('app.shell.pullToRefresh')
              }}
            </span>
          </div>

          <div v-if="!previewMode && !activeTenant" class="m-boot-pad">
            <EnterpriseProvisionGate mode="app" />
          </div>

          <div
            v-else-if="!previewMode && platformStore.appHomeLoading && !effectiveHomeData"
            class="m-boot-pad home-boot-slot"
            :aria-busy="platformStore.appHomeLoading"
          >
            <template v-if="showHomeSkeleton">
              <BaseSkeleton variant="pass" />
              <BaseSkeleton variant="tiles" />
              <BaseSkeleton variant="ticket" :count="2" />
            </template>
          </div>

          <div
            v-else-if="!previewMode && platformStore.appHomeError && !effectiveHomeData"
            class="m-boot-pad"
          >
            <AsyncStateBlock
              compact
              :error="platformStore.appHomeError"
              @retry="fetchAppHomeData()"
            />
          </div>

          <transition name="m-tab-fade" mode="out-in">
            <OnboardingConsentView
              v-if="needsOnboarding"
              key="onboarding"
              :brand-name="effectiveConfig?.brand_name || activeTenant?.name"
              :logo-text="effectiveConfig?.logo_text || 'PR'"
              :tagline="effectiveConfig?.tagline"
              :welcome-bonus-points="welcomeBonusPoints"
              :existing-member="effectiveHomeData?.member"
              :preview-mode="previewMode"
              @activated="activeTab = 'home'"
            />

            <div v-else-if="effectiveHomeData" :key="activeTab" class="m-tab-stage">
              <CustomerOrderView
                v-if="activeTab === 'order'"
                :member="effectiveHomeData.member"
                :preview-mode="previewMode"
                :preview-order-config="effectiveOrderConfig"
              />
              <HomeTab
                v-else-if="activeTab === 'home'"
                :home-data="effectiveHomeData"
                :visible-blocks="visibleBlocks"
                :preview-mode="previewMode"
                :enable-ordering="effectiveOrderConfig.enable_ordering !== false"
                :incoming-claim-code="pendingClaimCode"
                :claiming-bill="claimingBill"
                :tier-up-key="tierUpKey"
                @open-qr="!previewMode && (qrSheetOpen = true)"
                @go-tab="!previewMode && (activeTab = $event)"
                @select-reward="handleSelectRewardFromHome"
                @claim-bill="handleClaimBill"
              />
              <MissionsTab
                v-else-if="activeTab === 'missions'"
                @go-tab="!previewMode && (activeTab = $event)"
              />
              <RewardsTab
                v-else-if="activeTab === 'rewards'"
                :preselected-reward="preselectedReward"
                @clear-preselect="preselectedReward = null"
                @reserved="handleReserved"
              />
              <WalletTab v-else-if="activeTab === 'wallet'" @go-rewards="activeTab = 'rewards'" />
              <HistoryTierTab v-else-if="activeTab === 'history'" />
            </div>
          </transition>
        </div>

        <!-- 2026 Floating Liquid-Glass Pill Navigation Dock -->
        <nav
          v-if="(previewMode || activeTenant) && !needsOnboarding && effectiveHomeData"
          class="bottom-nav"
          :class="{ 'is-hidden': footerHidden }"
          :aria-label="t('app.shell.bottomNavAria')"
        >
          <div class="dock-pill">
            <div
              class="bottom-nav-row"
              :class="{ 'is-compact': TABS.length > 5 }"
              :style="{ gridTemplateColumns: `repeat(${TABS.length}, minmax(0, 1fr))` }"
            >
              <button
                v-for="tab in TABS"
                :key="tab.key"
                type="button"
                class="dock-tab"
                :class="{ active: activeTab === tab.key }"
                :aria-current="activeTab === tab.key ? 'page' : undefined"
                @click="(!previewMode || previewOrderConfig) && (activeTab = tab.key)"
              >
                <span class="dock-ico-wrap">
                  <component
                    :is="tab.icon"
                    :size="19"
                    :stroke-width="activeTab === tab.key ? 2.35 : 1.9"
                  />
                  <span
                    v-if="tab.key === 'order' && !previewMode && cartTotalCount > 0"
                    class="dock-badge tabular"
                  >
                    {{ cartTotalCount > 9 ? '9+' : cartTotalCount }}
                  </span>
                  <span
                    v-else-if="tab.key === 'wallet' && reservedBadgeCount > 0"
                    class="dock-badge tabular"
                  >
                    {{ reservedBadgeCount > 9 ? '9+' : reservedBadgeCount }}
                  </span>
                </span>
                <span class="dock-lbl">{{ tab.label }}</span>
              </button>
            </div>
          </div>
        </nav>

        <MemberQrSheet v-if="!previewMode" :open="qrSheetOpen" @close="qrSheetOpen = false" />
      </div>
    </div>
  </div>
</template>

<style scoped>
.iphone-stage {
  display: flex;
  justify-content: center;
  padding: 1.4286rem 1.1429rem 2.2857rem;
}

.iphone-stage.embedded,
.iphone-stage.preview {
  padding: 0;
  width: 100%;
  max-width: 100%;
}

.titanium-shell {
  position: relative;
  width: 28rem;
  max-width: 100%;
  height: 56.4286rem;
  padding: 0.7857rem;
  border-radius: 3.5714rem;
  background: linear-gradient(
    155deg,
    var(--slate-700) 0%,
    var(--slate-800) 35%,
    var(--slate-950) 100%
  );
  box-shadow:
    inset 0 0 0 0.1071rem var(--alpha-white-22),
    0 0 0 0.1429rem var(--alpha-ink-45),
    0 2.2857rem 5.1429rem -1.2857rem var(--alpha-ink-42),
    0 0.8571rem 1.7143rem -0.7143rem var(--alpha-ink-22);
}

.iphone-stage.preview .titanium-shell {
  width: min(26.7143rem, 100%);
  height: 52.8571rem;
}

.hw-btn {
  position: absolute;
  width: 0.2143rem;
  border-radius: 0.2143rem;
  background: linear-gradient(180deg, var(--slate-500), var(--slate-800));
}

.hw-btn.vol-up {
  left: -0.2143rem;
  top: 10rem;
  height: 3rem;
}

.hw-btn.vol-down {
  left: -0.2143rem;
  top: 13.8571rem;
  height: 3rem;
}

.hw-btn.power {
  right: -0.2143rem;
  top: 12rem;
  height: 4.5714rem;
}

.iphone-screen {
  position: relative;
  width: 100%;
  height: 100%;
  border-radius: 2.8571rem;
  background: var(--bg-subtle);
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.ios-statusbar {
  display: grid;
  grid-template-columns: 1fr auto 1fr;
  align-items: center;
  padding: 0.7143rem 1.5714rem 0.4286rem;
  font-size: 0.8929rem;
  font-weight: 800;
  color: var(--text-primary);
  background: var(--bg-surface);
}

.ios-island {
  width: 7rem;
  height: 1.8571rem;
  border-radius: var(--radius-full);
  background: var(--slate-950);
  color: var(--color-white);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.3571rem;
  padding: 0 0.7143rem;
  font-size: 0.7857rem;
  font-weight: 700;
  overflow: hidden;
  white-space: nowrap;
  transition:
    width 340ms var(--spring-bounce),
    background var(--duration-normal) ease;
}

.ios-island.live {
  width: 15rem;
  background: var(--emerald-800);
}

.ios-island.live.err {
  background: var(--rose-900);
}

.island-text {
  overflow: hidden;
  text-overflow: ellipsis;
}

.ios-icons {
  justify-self: end;
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
  color: var(--text-primary);
}

.zalo-topbar {
  position: sticky;
  top: 0;
  z-index: 25;
  min-height: 3.8571rem;
  padding: 0.5714rem 1rem;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.7143rem;
  background: var(--bg-surface);
  border-bottom: 0.0714rem solid var(--border-color);
  flex-shrink: 0;
}

.zalo-topbar.is-xmas::after {
  content: '';
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  height: 0.1429rem;
  background: var(--xmas-garland-stripe);
  opacity: 0.85;
}

.brand-ident {
  display: flex;
  align-items: center;
  gap: 0.6429rem;
  min-width: 0;
  flex: 1;
}

.brand-logo.is-mark {
  background: transparent;
  padding: 0;
  border: none;
  box-shadow: none;
}

.brand-logo-mark {
  width: 100%;
  height: 100%;
  border-radius: inherit;
}

.brand-logo {
  position: relative;
  width: 2.4286rem;
  height: 2.4286rem;
  border-radius: 0.5714rem;
  background: var(--brand-primary);
  color: var(--color-white);
  font-weight: 700;
  font-size: 0.8571rem;
  letter-spacing: 0.02em;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.brand-xmas-spark {
  position: absolute;
  top: -0.2143rem;
  right: -0.2143rem;
  color: var(--xmas-gold-300);
  background: var(--xmas-berry-700);
  border-radius: 50%;
  padding: 0.0714rem;
}

.brand-text {
  min-width: 0;
  flex: 1;
}

.brand-title {
  font-size: 1rem;
  font-weight: 700;
  letter-spacing: -0.01em;
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  line-height: 1.25;
}

.brand-greet {
  display: flex;
  align-items: center;
  margin-top: 0.0714rem;
  font-size: 0.7857rem;
  color: var(--text-secondary);
  font-weight: 500;
  min-width: 0;
}

.greet-name {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.zalo-right-cluster {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
  flex-shrink: 0;
}

.hdr-qr-btn {
  height: 2.2857rem;
  min-height: 2.2857rem;
  padding: 0 0.6429rem;
  border-radius: var(--radius-full);
  border: 0.0714rem solid var(--border-color);
  background: var(--bg-subtle);
  color: var(--text-primary);
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
  cursor: pointer;
  transition:
    transform 140ms var(--spring),
    background-color 140ms ease,
    opacity 140ms ease;
}

.hdr-qr-btn:active {
  transform: scale(0.95);
  opacity: 0.88;
}

.hdr-pts {
  font-size: 0.8571rem;
  font-weight: 700;
  color: var(--text-primary);
}

.hdr-qr-ico {
  color: var(--brand-primary);
  flex-shrink: 0;
}

.zalo-capsule {
  display: inline-flex;
  align-items: center;
  background: var(--alpha-ink-4);
  border: 0.0714rem solid var(--alpha-ink-8);
  border-radius: var(--radius-full);
  height: 2.1429rem;
  padding: 0 0.2857rem;
}

.cap-btn {
  border: none;
  background: transparent;
  width: 1.7143rem;
  height: 1.7143rem;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: var(--text-primary);
  cursor: pointer;
}

.cap-sep {
  width: 0.0714rem;
  height: 0.8571rem;
  background: var(--alpha-ink-14);
}

.phone-body {
  flex: 1;
  overflow-y: auto;
  scrollbar-width: none;
}

.phone-body::-webkit-scrollbar {
  display: none;
}

.phone-body.has-dock {
  padding-bottom: 6rem;
}

.m-boot-pad {
  padding: 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.8571rem;
}

.home-boot-slot {
  min-height: 28rem;
}

.pull-refresh-bar {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 0.4286rem;
  overflow: hidden;
  font-size: 0.7857rem;
  font-weight: 600;
  color: var(--brand-primary);
  background: var(--bg-subtle);
  border-bottom: 0.0714rem solid var(--border-subtle);
  transition: height 160ms ease;
}

.pull-refresh-ico {
  transition: transform 160ms ease;
}

.pull-refresh-ico.is-armed {
  transform: rotate(180deg);
}

.pull-refresh-ico.is-spinning {
  animation: pull-spin 0.7s linear infinite;
}

@keyframes pull-spin {
  to {
    transform: rotate(360deg);
  }
}

@media (prefers-reduced-motion: reduce) {
  .pull-refresh-bar,
  .pull-refresh-ico {
    transition: none;
  }

  .pull-refresh-ico.is-spinning {
    animation: none;
  }
}

.bottom-nav {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  z-index: var(--z-dock);
  pointer-events: none;
  padding: 0.4286rem 0.7143rem max(0.6429rem, env(safe-area-inset-bottom));
  background: var(--m-dock-fade);
  will-change: transform, opacity;
  transition:
    transform 240ms cubic-bezier(0.22, 1, 0.36, 1),
    opacity 180ms ease;
}

.bottom-nav.is-hidden {
  transform: translate3d(0, calc(100% + 1rem), 0);
  opacity: 0;
}

.dock-pill {
  pointer-events: auto;
  padding: 0.2857rem;
  border-radius: var(--radius-full);
  background: var(--m-dock-bg);
  backdrop-filter: saturate(200%) blur(1.7143rem);
  -webkit-backdrop-filter: saturate(200%) blur(1.7143rem);
  border: 0.0714rem solid var(--m-dock-border);
  box-shadow: var(--m-dock-shadow);
}

.bottom-nav-row {
  display: grid;
  grid-template-columns: repeat(5, minmax(0, 1fr));
  gap: 0.1429rem;
}

.bottom-nav-row.is-compact .dock-tab {
  font-size: 0.6786rem;
  padding: 0.2857rem 0.0714rem;
}

.dock-tab {
  border: none;
  background: transparent;
  min-height: 3.1429rem;
  padding: 0.2857rem 0.1429rem;
  border-radius: var(--radius-full);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 0.1786rem;
  color: var(--text-muted);
  font-size: 0.7143rem;
  font-weight: 600;
  cursor: pointer;
  transition:
    color var(--duration-fast) var(--spring),
    background-color var(--duration-fast) var(--spring),
    transform 160ms var(--spring-bounce);
}

.dock-tab:active {
  transform: scale(0.92);
}

.dock-tab.active {
  background: var(--brand-soft);
  color: var(--brand-primary);
  font-weight: 700;
}

.dock-ico-wrap {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  transition: transform 200ms var(--spring-bounce);
}

.dock-tab.active .dock-ico-wrap {
  transform: translateY(-0.0714rem) scale(1.08);
}

.dock-lbl {
  line-height: 1.15;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 100%;
}

.dock-badge {
  position: absolute;
  top: -0.3571rem;
  right: -0.7143rem;
  min-width: 1.1429rem;
  height: 1.1429rem;
  padding: 0 0.2857rem;
  border-radius: var(--radius-full);
  background: var(--rose-500);
  color: var(--color-white);
  border: 0.1071rem solid var(--color-white);
  font-size: 0.6786rem;
  font-weight: 700;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.iphone-stage.native-zalo {
  padding: 0;
  width: 100%;
}

.iphone-stage.native-zalo .titanium-shell {
  width: 100%;
  max-width: 37.1429rem;
  height: 100dvh;
  padding: 0;
  border-radius: 0;
  background: transparent;
  box-shadow: none;
}

.iphone-stage.native-zalo .iphone-screen {
  border-radius: 0;
}

.iphone-stage.native-zalo .zalo-topbar {
  padding-top: max(0.7143rem, env(safe-area-inset-top));
  padding-right: 6.5714rem;
}

.iphone-stage.native-zalo .brand-logo {
  width: 2.5714rem;
  height: 2.5714rem;
}

.iphone-stage.native-zalo .hdr-qr-btn {
  padding: 0.2143rem 0.2143rem 0.2143rem 0.6429rem;
  gap: 0.3571rem;
}

.iphone-stage.native-zalo .bottom-nav {
  left: 0;
  right: 0;
  bottom: 0;
}

@media (max-width: 24.3125rem) {
  .iphone-stage.native-zalo .hdr-pts {
    display: none;
  }
  .iphone-stage.native-zalo .hdr-qr-btn {
    width: 2.2857rem;
    padding: 0;
    justify-content: center;
  }
}

@media (max-width: 21.8125rem) {
  .hdr-pts {
    display: none;
  }
  .hdr-qr-btn {
    width: 2.2857rem;
    padding: 0;
    justify-content: center;
  }
}

@media (max-width: 40rem) {
  .iphone-stage {
    padding: 0;
  }
  .titanium-shell {
    width: 100%;
    height: calc(100dvh - var(--sysbar-height));
    padding: 0;
    border-radius: 0;
    background: transparent;
    box-shadow: none;
  }
  .hw-btn,
  .ios-statusbar {
    display: none;
  }
  .iphone-screen {
    border-radius: 0;
  }
  .bottom-nav {
    left: 0;
    right: 0;
    bottom: 0;
  }
}
</style>
