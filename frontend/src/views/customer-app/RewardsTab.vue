<script setup>
import { computed, ref, watch } from 'vue'
import { Clock, Gift, Ticket } from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BaseBottomSheet from '@/components/base/BaseBottomSheet.vue'
import BaseSkeleton from '@/components/base/BaseSkeleton.vue'
import VoucherTicketCard from '@/components/shared/VoucherTicketCard.vue'
import { appApi } from '@/api'
import { formatCurrency, formatNumber } from '@/composables/useFormat'
import { useDelayedLoading } from '@/composables/useDelayedLoading'
import { useI18n } from '@/i18n'
import { bumpSyncTick, workspaceStore } from '@/stores/workspace.store'
import { fetchAppHomeData, refreshReservedCount } from '@/stores/platform.store'

const props = defineProps({
  preselectedReward: { type: Object, default: null },
})

const emit = defineEmits(['reserved', 'clear-preselect'])
const { t } = useI18n()

const filter = ref('all')
const loading = ref(false)
const showSkeleton = useDelayedLoading(loading)
const hasLoadedOnce = ref(false)
const loadError = ref('')
const rewards = ref([])
const memberPoints = ref(0)
const selectedReward = ref(null)
const reserving = ref(false)
const reconciling = ref(false)
const redeemed = ref(false)
const reserveError = ref('')
const reserveIdempotencyKey = ref('')
const lastReservedData = ref(null)

const selectedRewardTitle = computed(() => {
  const raw = String(selectedReward.value?.name || '').trim()
  if (/^\d{4,}$/.test(raw)) {
    return t('app.voucherCard.numericVoucherTitle', { amount: formatCurrency(Number(raw)) })
  }
  return raw
})

const selectedRewardSubtitle = computed(() => {
  const rw = selectedReward.value
  if (!rw) return ''
  if (rw.description) return rw.description
  if (rw.discount_vnd > 0) {
    return t('app.voucherCard.directDiscount', { amount: formatCurrency(rw.discount_vnd) })
  }
  return t('app.voucherCard.inStoreGift')
})

const insufficientShortfall = computed(() => {
  if (!selectedReward.value) return 0
  return Math.max(0, Number(selectedReward.value.points_cost || 0) - Number(memberPoints.value || 0))
})

const isOutOfStock = computed(() => {
  if (!selectedReward.value) return false
  return Number(selectedReward.value.stock_available || 0) <= 0
})

const reserveDisabledReason = computed(() => {
  if (reserveError.value) return reserveError.value
  if (isOutOfStock.value) return t('app.rewards.outOfStockReason')
  if (insufficientShortfall.value > 0) {
    return t('app.rewards.insufficientPointsReason', {
      points: formatNumber(insufficientShortfall.value),
    })
  }
  return ''
})

const canConfirmReserve = computed(
  () =>
    Boolean(selectedReward.value) &&
    !reserving.value &&
    !reconciling.value &&
    !redeemed.value &&
    !isOutOfStock.value &&
    insufficientShortfall.value === 0
)

function openRewardSheet(reward) {
  selectedReward.value = reward
  reserving.value = false
  reconciling.value = false
  redeemed.value = false
  reserveError.value = ''
  lastReservedData.value = null
  reserveIdempotencyKey.value = reward
    ? `rdm-${reward.id}-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`
    : ''
}

function closeRewardSheet() {
  selectedReward.value = null
  reserving.value = false
  reconciling.value = false
  redeemed.value = false
  reserveError.value = ''
  lastReservedData.value = null
  reserveIdempotencyKey.value = ''
}

const FILTERS = computed(() => [
  { key: 'all', label: t('app.rewards.filterAll') },
  { key: 'affordable', label: t('app.rewards.filterAffordable') },
  { key: 'voucher', label: t('app.rewards.filterVoucher') },
  { key: 'gift', label: t('app.rewards.filterGift') },
])

async function loadRewards() {
  loading.value = true
  loadError.value = ''
  try {
    const res = await appApi.getRewards(filter.value)
    rewards.value = Array.isArray(res.data?.rewards) ? res.data.rewards : []
    memberPoints.value = Number(res.data?.member_available_points ?? 0)
  } catch (err) {
    loadError.value = err.message || t('app.rewards.loadFailed')
  } finally {
    loading.value = false
    hasLoadedOnce.value = true
  }
}

watch(
  [filter, () => workspaceStore.syncTick],
  () => {
    loadRewards()
  },
  { immediate: true }
)

watch(
  () => props.preselectedReward,
  (val) => {
    if (val) {
      openRewardSheet(val)
      emit('clear-preselect')
    }
  },
  { immediate: true }
)

async function reconcileRedemption(rewardId, startedAtMs) {
  reconciling.value = true
  try {
    const walletRes = await appApi.getWallet()
    const items = Array.isArray(walletRes?.data) ? walletRes.data : []
    const matched = items.find((item) => {
      if (item.status !== 'RESERVED' || item.reward_id !== rewardId) return false
      const createdMs = Date.parse(item.created_at || '')
      return Number.isNaN(createdMs) || createdMs >= startedAtMs - 5000
    })
    if (matched) {
      lastReservedData.value = matched
      redeemed.value = true
      await Promise.all([loadRewards(), fetchAppHomeData(), refreshReservedCount()])
      bumpSyncTick()
      return true
    }
  } catch {
    // Keep error state so user can safely retry with the same idempotency key
  } finally {
    reconciling.value = false
  }
  return false
}

async function confirmReserve() {
  if (!canConfirmReserve.value) return
  reserving.value = true
  reserveError.value = ''
  const rewardId = selectedReward.value.id
  const startedAtMs = Date.now()
  try {
    const res = await appApi.reserveRedemption(rewardId, reserveIdempotencyKey.value)
    lastReservedData.value = res.data || null
    redeemed.value = true
    await Promise.all([loadRewards(), fetchAppHomeData(), refreshReservedCount()])
    bumpSyncTick()
  } catch (err) {
    const isNetworkOrTimeout =
      err?.status === 0 ||
      err?.status >= 500 ||
      err?.code === 'NETWORK_ERROR' ||
      err?.code === 'REQUEST_TIMEOUT'
    if (isNetworkOrTimeout) {
      const recovered = await reconcileRedemption(rewardId, startedAtMs)
      if (recovered) return
    }
    reserveError.value = err.message || t('app.rewards.reserveFailedTitle')
  } finally {
    reserving.value = false
  }
}

function openReceivedVoucher() {
  const data = lastReservedData.value
  closeRewardSheet()
  emit('reserved', data)
}
</script>

<template>
  <div class="tab-pad">
    <template v-if="loading && !hasLoadedOnce">
      <BaseSkeleton v-if="showSkeleton" variant="rewards-page" :count="3" />
    </template>

    <template v-else>
      <div class="tab-head">
      <h3 class="tab-title">{{ t('app.rewards.pageTitle') }}</h3>
      <span class="tab-bal tabular">
        {{ t('app.rewards.pointsBalance', { points: formatNumber(memberPoints) }) }}
      </span>
    </div>

    <div class="m-seg" role="tablist" :aria-label="t('app.rewards.filterAria')">
      <button
        v-for="f in FILTERS"
        :key="f.key"
        type="button"
        class="m-seg-btn"
        :class="{ active: filter === f.key }"
        @click="filter = f.key"
      >
        {{ f.label }}
      </button>
    </div>

    <BaseSkeleton v-if="loading" variant="ticket" :count="3" />
    <AsyncStateBlock
      v-else-if="loadError || rewards.length === 0"
      compact
      :error="loadError"
      :empty="rewards.length === 0"
      :empty-title="t('app.rewards.emptyTitle')"
      :empty-description="t('app.rewards.emptyDesc')"
      @retry="loadRewards()"
    />
    <TransitionGroup v-else name="reward-list" tag="div" class="list-stack">
      <VoucherTicketCard
        v-for="r in rewards"
        :key="r.id"
        :reward="r"
        :member-points="memberPoints"
        :can-redeem="memberPoints >= r.points_cost"
        @select="openRewardSheet"
      />
    </TransitionGroup>

    <BaseBottomSheet
      :open="Boolean(selectedReward)"
      :title="t('app.rewards.confirmSheetTitle')"
      @close="closeRewardSheet()"
    >
      <div v-if="selectedReward" class="confirm-body">
        <div class="confirm-hero">
          <span class="confirm-hero-ico" aria-hidden="true">
            <Ticket v-if="selectedReward.reward_type === 'VOUCHER'" :size="20" />
            <Gift v-else :size="20" />
          </span>
          <div class="confirm-hero-copy">
            <div class="confirm-title">{{ selectedRewardTitle }}</div>
            <p v-if="selectedRewardSubtitle" class="confirm-desc">
              {{ selectedRewardSubtitle }}
            </p>
          </div>
        </div>

        <div class="m-list-card">
          <div class="m-list-row calc-row">
            <span>{{ t('app.rewards.currentPoints') }}</span>
            <strong class="mono">
              {{ t('app.rewards.pointsBalance', { points: formatNumber(memberPoints) }) }}
            </strong>
          </div>
          <div class="m-list-row calc-row text-rose">
            <span>{{ t('app.rewards.redeemCost') }}</span>
            <strong class="mono">
              -{{
                t('app.rewards.pointsBalance', { points: formatNumber(selectedReward.points_cost) })
              }}
            </strong>
          </div>
          <div class="m-list-row calc-row">
            <span>{{ t('app.rewards.remainingPoints') }}</span>
            <strong class="mono text-emerald">
              {{
                t('app.rewards.pointsBalance', {
                  points: formatNumber(Math.max(0, memberPoints - selectedReward.points_cost)),
                })
              }}
            </strong>
          </div>
        </div>

        <div class="confirm-terms">
          <div class="confirm-terms-label">
            <Clock :size="13" aria-hidden="true" />
            <span>{{ t('app.rewards.termsLabel') }}</span>
          </div>
          <p class="confirm-note">{{ t('app.rewards.holdNote') }}</p>
        </div>

        <p v-if="reserveDisabledReason && !redeemed" class="reserve-reason" role="alert">
          {{ reserveDisabledReason }}
        </p>

        <button
          type="button"
          class="btn btn-touch pressable"
          :class="redeemed ? 'btn-emerald' : 'btn-brand'"
          style="width: 100%"
          :disabled="redeemed ? false : !canConfirmReserve"
          @click="redeemed ? openReceivedVoucher() : confirmReserve()"
        >
          <svg
            v-if="redeemed"
            class="redeem-check-svg"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2.6"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
          >
            <path class="redeem-check-path" d="M5 12.5l4.5 4.5L19 7.5" />
          </svg>
          <span>
            {{
              redeemed
                ? t('app.rewards.redeemedBtn')
                : reconciling
                  ? t('app.rewards.reconciling')
                  : reserving
                    ? t('app.rewards.redeeming')
                    : t('app.rewards.redeemWithPoints', {
                        points: formatNumber(selectedReward.points_cost),
                      })
            }}
          </span>
        </button>

        <button
          v-if="redeemed"
          type="button"
          class="btn btn-secondary btn-touch pressable"
          style="width: 100%"
          @click="openReceivedVoucher()"
        >
          {{ t('app.rewards.openVoucherBtn') }}
        </button>
      </div>
    </BaseBottomSheet>
    </template>
  </div>
</template>

<style scoped>
.tab-pad {
  padding: 0.9286rem;
  display: flex;
  flex-direction: column;
  gap: 0.7857rem;
}

.tab-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 0.5714rem;
}

.tab-title {
  margin: 0;
  font-size: 1.0714rem;
  font-weight: 700;
  color: var(--text-primary);
}

.tab-bal {
  font-size: 0.9286rem;
  font-weight: 700;
  color: var(--brand-primary);
}

.list-stack {
  display: flex;
  flex-direction: column;
  gap: 0.6429rem;
}

.confirm-body {
  display: flex;
  flex-direction: column;
  gap: 0.8571rem;
}

.confirm-hero {
  display: flex;
  align-items: center;
  gap: 0.7857rem;
}

.confirm-hero-ico {
  width: 2.8571rem;
  height: 2.8571rem;
  border-radius: 0.9286rem;
  background: var(--brand-soft);
  color: var(--brand-primary);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.confirm-hero-copy {
  min-width: 0;
  flex: 1;
}

.confirm-title {
  font-size: 1.0714rem;
  font-weight: 700;
  color: var(--text-primary);
  line-height: 1.3;
}

.confirm-desc {
  margin: 0.2143rem 0 0;
  font-size: 0.8571rem;
  color: var(--text-secondary);
  line-height: 1.45;
}

.calc-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 0.5714rem;
  font-size: 0.9286rem;
}

.confirm-terms {
  display: flex;
  flex-direction: column;
  gap: 0.2857rem;
  padding: 0.7143rem 0.8571rem;
  border-radius: var(--radius-lg);
  background: var(--bg-subtle);
  border: 0.0714rem solid var(--border-subtle);
}

.confirm-terms-label {
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
  font-size: 0.8214rem;
  font-weight: 700;
  color: var(--text-primary);
}

.confirm-note {
  margin: 0;
  font-size: 0.8214rem;
  color: var(--text-muted);
  line-height: 1.45;
}

.reserve-reason {
  margin: 0;
  font-size: 0.8214rem;
  font-weight: 600;
  color: var(--rose-600);
}

.redeem-check-svg {
  width: 1.2857rem;
  height: 1.2857rem;
  flex-shrink: 0;
}

.redeem-check-path {
  stroke-dasharray: 24;
  stroke-dashoffset: 24;
  animation: redeem-check-draw 250ms ease-out forwards;
}

@keyframes redeem-check-draw {
  to {
    stroke-dashoffset: 0;
  }
}

.reward-list-move {
  transition: transform 180ms ease;
}

@media (prefers-reduced-motion: reduce) {
  .reward-list-move {
    transition: none;
  }

  .redeem-check-path {
    animation: none;
    stroke-dashoffset: 0;
  }
}
</style>
