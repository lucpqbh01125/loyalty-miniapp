<script setup>
import { computed, ref, watch } from 'vue'
import {
  Check,
  Clock,
  Crown,
  Flame,
  Gift,
  RotateCcw,
  ShieldCheck,
  ShoppingBag,
  Sparkles,
  Store,
} from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BaseBadge from '@/components/base/BaseBadge.vue'
import BaseSkeleton from '@/components/base/BaseSkeleton.vue'
import { appApi } from '@/api'
import { LEDGER_TYPE_META } from '@/constants'
import { formatDateTime, formatNumber, formatPointsDelta } from '@/composables/useFormat'
import { useDelayedLoading } from '@/composables/useDelayedLoading'
import { useI18n } from '@/i18n'
import { platformStore } from '@/stores/platform.store'
import { workspaceStore } from '@/stores/workspace.store'

const { t, te } = useI18n()

const viewMode = ref('ledger')
const category = ref('all')
const loading = ref(false)
const showSkeleton = useDelayedLoading(loading)
const hasLoadedOnce = ref(false)
const loadError = ref('')
const entries = ref([])
const tierBenefits = ref([])
const stores = ref([])

const currentMemberTier = computed(() => platformStore.appHome?.member?.tier || 'STANDARD')

const CATS = computed(() => [
  { key: 'all', label: t('app.history.catAll') },
  { key: 'earn', label: t('app.history.catEarn') },
  { key: 'redeem', label: t('app.history.catRedeem') },
  { key: 'other', label: t('app.history.catOther') },
])

async function loadHistory() {
  loading.value = true
  loadError.value = ''
  try {
    const res = await appApi.getLedger(category.value)
    entries.value = Array.isArray(res.data?.entries) ? res.data.entries : []
    tierBenefits.value = Array.isArray(res.data?.tier_benefits) ? res.data.tier_benefits : []
    stores.value = Array.isArray(res.data?.stores) ? res.data.stores : []
  } catch (err) {
    loadError.value = err.message || t('app.history.loadFailed')
  } finally {
    loading.value = false
    hasLoadedOnce.value = true
  }
}

watch(
  [category, () => workspaceStore.syncTick],
  () => {
    loadHistory()
  },
  { immediate: true }
)

function metaFor(type) {
  return LEDGER_TYPE_META[type] || { label: type, tone: 'neutral' }
}

function displayReason(entry) {
  const raw = String(entry?.reason || '').trim()
  if (!raw) return metaFor(entry?.entry_type).label
  const earnMatch = raw.match(/^Earned points from online order\s+(.+)$/i)
  if (earnMatch) return t('app.history.onlineEarnReason', { code: earnMatch[1] })
  const redeemMatch = raw.match(/^Redeem points for online order\s+(.+)$/i)
  if (redeemMatch) return t('app.history.onlineRedeemReason', { code: redeemMatch[1] })
  const refundMatch = raw.match(/^Refund points for cancelled order\s+(.+)$/i)
  if (refundMatch) return t('app.history.onlineRefundReason', { code: refundMatch[1] })
  return raw
}

function txIconKind(entry) {
  if (entry.points_delta < 0) return 'redeem'
  if (entry.points_delta > 0) {
    if (entry.ref_id === 'CHECKIN' || entry.ref_id === 'WELCOME_100') return 'flame'
    return 'earn'
  }
  return 'refund'
}

function localizedTierLabel(tb) {
  const key = `app.history.tierLabel.${tb.tier}`
  return te(key) ? t(key) : tb.label
}

function localizedTierPerks(tb) {
  const raw = Array.isArray(tb.perks) ? tb.perks : []
  return raw.map((fallback, idx) => {
    const key = `app.history.perks.${tb.tier}.${idx}`
    return te(key) ? t(key) : fallback
  })
}
</script>

<template>
  <div class="hist-pad">
    <template v-if="loading && !hasLoadedOnce">
      <BaseSkeleton v-if="showSkeleton" variant="history-page" :count="5" />
    </template>

    <template v-else>
      <div class="m-seg" role="tablist" :aria-label="t('app.history.modeAria')">
      <button
        type="button"
        class="m-seg-btn"
        :class="{ active: viewMode === 'ledger' }"
        @click="viewMode = 'ledger'"
      >
        {{ t('app.history.tabLedger') }}
      </button>
      <button
        type="button"
        class="m-seg-btn"
        :class="{ active: viewMode === 'info' }"
        @click="viewMode = 'info'"
      >
        {{ t('app.history.tabInfo') }}
      </button>
    </div>

    <!-- View 1: Clean Statement-Style Points History -->
    <template v-if="viewMode === 'ledger'">
      <div class="cat-strip" role="tablist" :aria-label="t('app.history.txTypeAria')">
        <button
          v-for="c in CATS"
          :key="c.key"
          type="button"
          class="cat-btn"
          :class="{ active: category === c.key }"
          @click="category = c.key"
        >
          {{ c.label }}
        </button>
      </div>

      <BaseSkeleton v-if="loading" variant="list" :count="4" />
      <AsyncStateBlock
        v-else-if="loadError || entries.length === 0"
        compact
        :error="loadError"
        :empty="entries.length === 0"
        :empty-title="t('app.history.emptyTitle')"
        :empty-description="t('app.history.emptyDesc')"
        @retry="loadHistory()"
      />
      <div v-else class="m-list-card list-elevated">
        <div v-for="e in entries" :key="e.id" class="m-list-row tx-row">
          <span class="tx-ico-box" :class="`is-${txIconKind(e)}`">
            <Gift v-if="txIconKind(e) === 'redeem'" :size="16" />
            <Flame v-else-if="txIconKind(e) === 'flame'" :size="16" />
            <RotateCcw v-else-if="txIconKind(e) === 'refund'" :size="16" />
            <ShoppingBag v-else :size="16" />
          </span>

          <div class="tx-main">
            <div class="tx-title">{{ displayReason(e) }}</div>
            <div class="tx-sub">
              <span>{{ formatDateTime(e.created_at) }}</span>
            </div>
          </div>

          <div class="tx-right">
            <div
              class="tabular tx-delta"
              :class="
                e.points_delta > 0
                  ? 'delta-earn'
                  : e.points_delta < 0
                    ? 'delta-redeem'
                    : 'delta-neutral'
              "
            >
              {{
                e.points_delta !== 0 ? formatPointsDelta(e.points_delta) : t('app.history.delivered')
              }}
            </div>
            <div class="tabular tx-bal">
              {{ t('app.history.balancePrefix', { balance: formatNumber(e.balance_after) }) }}
            </div>
          </div>
        </div>
      </div>
    </template>

    <!-- View 2: Distinct Tier Benefit Cards & Store Locations -->
    <template v-else>
      <section v-if="tierBenefits.length > 0" class="info-sec">
        <h4 class="sec-title">{{ t('app.history.tierBenefitsTitle') }}</h4>
        <div class="tier-cards-stack">
          <div
            v-for="tb in tierBenefits"
            :key="tb.tier"
            class="tier-card"
            :class="[`tier-${tb.tier.toLowerCase()}`, { 'is-current': currentMemberTier === tb.tier }]"
          >
            <div class="tier-head">
              <div class="tier-title-wrap">
                <span class="tier-ico-box" :class="`tier-${tb.tier.toLowerCase()}`">
                  <Sparkles v-if="tb.tier === 'DIAMOND'" :size="16" />
                  <Crown v-else-if="tb.tier === 'GOLD'" :size="16" />
                  <ShieldCheck v-else :size="16" />
                </span>
                <div class="tier-head-copy">
                  <div class="tier-name-row">
                    <span class="tier-name">{{ localizedTierLabel(tb) }}</span>
                    <span v-if="currentMemberTier === tb.tier" class="tier-current-pill">
                      {{ t('app.history.currentTierBadge') }}
                    </span>
                  </div>
                  <div class="tier-min tabular">
                    {{ t('app.history.fromPoints', { points: formatNumber(tb.min_points) }) }}
                  </div>
                </div>
              </div>
              <BaseBadge tone="neutral">
                {{ t('app.history.multiplierBadge', { mult: tb.multiplier }) }}
              </BaseBadge>
            </div>

            <div class="perk-list">
              <div v-for="(p, pIdx) in localizedTierPerks(tb)" :key="pIdx" class="perk-item">
                <Check :size="13" class="perk-ico" />
                <span>{{ p }}</span>
              </div>
            </div>
          </div>
        </div>
      </section>

      <section v-if="stores.length > 0" class="info-sec">
        <h4 class="sec-title">{{ t('app.history.storesTitle') }}</h4>
        <div class="m-list-card list-elevated">
          <div v-for="s in stores" :key="s.id" class="m-list-row store-row">
            <span class="store-ico"><Store :size="16" /></span>
            <div class="store-copy">
              <div class="store-name">{{ s.name }}</div>
              <div class="store-addr">{{ s.address }}</div>
              <div class="store-hours">
                <Clock :size="11" />
                <span>{{ s.open_hours || t('app.history.storeHoursDefault') }}</span>
              </div>
            </div>
          </div>
        </div>
      </section>
    </template>
    </template>
  </div>
</template>

<style scoped>
.hist-pad {
  padding: 0.9286rem;
  display: flex;
  flex-direction: column;
  gap: 0.7857rem;
}

.cat-strip {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 0.3571rem;
}

.cat-btn {
  height: 2.2857rem;
  min-height: 2.2857rem;
  padding: 0 0.4286rem;
  border-radius: var(--radius-full);
  border: 0.0714rem solid var(--m-card-border);
  background: var(--bg-surface);
  color: var(--text-secondary);
  font-size: 0.8214rem;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  box-shadow: var(--m-card-shadow);
  transition: transform 160ms var(--spring-bounce);
}

.cat-btn:active {
  transform: scale(0.95);
}

.cat-btn.active {
  background: var(--brand-soft);
  border-color: var(--brand-primary);
  color: var(--brand-primary);
  font-weight: 600;
}

.list-elevated {
  box-shadow: var(--m-card-shadow);
}

.tx-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.7143rem;
}

.tx-ico-box {
  width: 2.4286rem;
  height: 2.4286rem;
  border-radius: 0.7143rem;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.tx-ico-box.is-earn,
.tx-ico-box.is-flame {
  background: var(--emerald-75);
  color: var(--emerald-650);
}

.tx-ico-box.is-redeem {
  background: var(--rose-50);
  color: var(--rose-650);
}

.tx-ico-box.is-refund {
  background: var(--bg-subtle);
  color: var(--text-secondary);
}

.tx-main {
  flex: 1;
  min-width: 0;
}

.tx-title {
  font-size: 0.8929rem;
  font-weight: 600;
  color: var(--text-primary);
  line-height: 1.35;
}

.tx-sub {
  margin-top: 0.1429rem;
  font-size: 0.75rem;
  color: var(--text-muted);
}

.tx-right {
  text-align: right;
  flex-shrink: 0;
}

.tx-delta {
  font-size: 0.9286rem;
  font-weight: 700;
}

.delta-earn {
  color: var(--emerald-650);
}

.delta-redeem {
  color: var(--rose-650);
}

.delta-neutral {
  color: var(--text-secondary);
}

.tx-bal {
  margin-top: 0.1429rem;
  font-size: 0.75rem;
  color: var(--text-muted);
}

.info-sec {
  display: flex;
  flex-direction: column;
  gap: 0.5714rem;
}

.sec-title {
  margin: 0;
  font-size: 0.9286rem;
  font-weight: 700;
  color: var(--text-primary);
}

.tier-cards-stack {
  display: flex;
  flex-direction: column;
  gap: 0.7143rem;
}

.tier-card {
  background: var(--color-white);
  border: 0.0714rem solid var(--border-subtle);
  border-radius: 1.3571rem;
  padding: 1rem;
  box-shadow: var(--loyalty-card-shadow);
  display: flex;
  flex-direction: column;
  gap: 0.7857rem;
}

.tier-card.is-current {
  border-color: var(--brand-primary);
  box-shadow: var(--loyalty-card-shadow);
}

.tier-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 0.5rem;
}

.tier-title-wrap {
  display: flex;
  align-items: flex-start;
  gap: 0.7143rem;
  min-width: 0;
  flex: 1;
}

.tier-head-copy {
  min-width: 0;
  flex: 1;
}

.tier-ico-box {
  width: 2.5rem;
  height: 2.5rem;
  border-radius: 0.8571rem;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  background: var(--bg-subtle);
  color: var(--slate-700);
}

.tier-card.is-current .tier-ico-box {
  background: var(--brand-soft);
  color: var(--brand-primary);
}

.tier-ico-box.tier-gold {
  background: var(--amber-100);
  color: var(--amber-850);
}

.tier-ico-box.tier-diamond {
  background: var(--violet-100);
  color: var(--violet-600);
}

.tier-name-row {
  display: flex;
  align-items: center;
  gap: 0.3571rem;
  flex-wrap: wrap;
}

.tier-name {
  font-size: 0.9643rem;
  font-weight: 700;
  color: var(--loyalty-text-primary);
  line-height: 1.3;
}

.tier-current-pill {
  display: inline-flex;
  align-items: center;
  padding: 0.1429rem 0.5rem;
  border-radius: var(--radius-full);
  background: var(--brand-soft);
  color: var(--brand-primary);
  font-size: 0.7143rem;
  font-weight: 700;
  line-height: 1.25;
  white-space: nowrap;
}

.tier-min {
  font-size: 0.7857rem;
  color: var(--loyalty-text-secondary);
  margin-top: 0.2143rem;
}

.perk-list {
  display: flex;
  flex-direction: column;
  gap: 0.4286rem;
  padding-top: 0.6429rem;
  border-top: 0.0714rem dashed var(--border-subtle);
}

.perk-item {
  display: flex;
  align-items: flex-start;
  gap: 0.4286rem;
  font-size: 0.8214rem;
  color: var(--text-secondary);
  line-height: 1.4;
}

.perk-ico {
  color: var(--brand-primary);
  flex-shrink: 0;
  margin-top: 0.1429rem;
}

.store-row {
  display: flex;
  align-items: flex-start;
  gap: 0.7143rem;
}

.store-ico {
  width: 2.5rem;
  height: 2.5rem;
  border-radius: 0.8571rem;
  background: var(--brand-soft);
  color: var(--brand-primary);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.store-copy {
  flex: 1;
  min-width: 0;
}

.store-name {
  font-size: 0.9286rem;
  font-weight: 700;
  color: var(--text-primary);
}

.store-addr {
  font-size: 0.8214rem;
  color: var(--text-secondary);
  margin-top: 0.1429rem;
  line-height: 1.35;
}

.store-hours {
  display: inline-flex;
  align-items: center;
  gap: 0.2857rem;
  margin-top: 0.2857rem;
  font-size: 0.75rem;
  color: var(--text-muted);
}
</style>
