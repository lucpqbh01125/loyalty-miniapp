<script setup>
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { Clock, QrCode, RotateCcw, Send, Ticket } from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BaseBadge from '@/components/base/BaseBadge.vue'
import BaseBottomSheet from '@/components/base/BaseBottomSheet.vue'
import BaseQrView from '@/components/base/BaseQrView.vue'
import BaseSkeleton from '@/components/base/BaseSkeleton.vue'
import { appApi } from '@/api'
import { REDEMPTION_STATUS_META } from '@/constants'
import { formatCountdown, formatCurrency, formatDateTime, formatNumber } from '@/composables/useFormat'
import { useDelayedLoading } from '@/composables/useDelayedLoading'
import { useI18n } from '@/i18n'
import { isNativeZaloMiniAppMode } from '@/services/zalo.bridge'
import { bridgeRedemptionCodeToPos, bumpSyncTick, workspaceStore } from '@/stores/workspace.store'
import { fetchAppHomeData, setReservedCount } from '@/stores/platform.store'
import { notify } from '@/services/miniappNotification.service'

const emit = defineEmits(['go-rewards'])
const { t } = useI18n()

const nativeZalo = isNativeZaloMiniAppMode()
const activeTab = ref('RESERVED')
const items = ref([])
const loading = ref(false)
const showSkeleton = useDelayedLoading(loading)
const hasLoadedOnce = ref(false)
const loadError = ref('')
const activeItem = ref(null)
const cancelling = ref(false)
const nowMs = ref(Date.now())
let timerId = null

const reservedItemsCount = computed(() => {
  return items.value.filter((i) => i.status === 'RESERVED').length
})

const activeTabIndex = computed(() => {
  if (activeTab.value === 'CONFIRMED') return 1
  if (activeTab.value === 'OTHER') return 2
  return 0
})

async function loadWallet() {
  loading.value = true
  loadError.value = ''
  try {
    const res = await appApi.getWallet()
    items.value = Array.isArray(res.data) ? res.data : []
    setReservedCount(items.value.filter((i) => i.status === 'RESERVED').length)
    if (activeItem.value) {
      activeItem.value = items.value.find((i) => i.id === activeItem.value.id) || null
    }
  } catch (err) {
    loadError.value = err.message || t('app.wallet.loadFailed')
  } finally {
    loading.value = false
    hasLoadedOnce.value = true
  }
}

watch(
  () => workspaceStore.syncTick,
  () => {
    loadWallet()
  },
  { immediate: true }
)

onMounted(() => {
  timerId = setInterval(() => {
    nowMs.value = Date.now()
  }, 1000)
})

onBeforeUnmount(() => {
  if (timerId) clearInterval(timerId)
})

const filtered = computed(() => {
  if (activeTab.value === 'RESERVED') {
    return items.value.filter((i) => i.status === 'RESERVED')
  }
  if (activeTab.value === 'CONFIRMED') {
    return items.value.filter((i) => i.status === 'CONFIRMED')
  }
  return items.value.filter((i) => i.status === 'CANCELLED' || i.status === 'EXPIRED')
})

function statusMeta(status) {
  return REDEMPTION_STATUS_META[status] || { label: status, tone: 'neutral' }
}

function displayRewardName(name) {
  const raw = String(name || '').trim()
  if (/^\d{4,}$/.test(raw)) {
    return t('app.voucherCard.numericVoucherTitle', { amount: formatCurrency(Number(raw)) })
  }
  return raw
}

function sendCodeToPos(item) {
  bridgeRedemptionCodeToPos(item.one_time_code)
  activeItem.value = null
}

async function cancelItem(item) {
  cancelling.value = true
  try {
    await appApi.cancelRedemption(item.id)
    notify.info({
      title: t('app.wallet.cancelSuccessTitle'),
      actionKey: `redemption:cancel:${item.id}`,
    })
    activeItem.value = null
    await Promise.all([loadWallet(), fetchAppHomeData()])
    bumpSyncTick()
  } catch (err) {
    notify.error({
      title: t('app.wallet.cancelFailedTitle'),
      message: err.message,
      actionKey: `redemption:cancel:${item.id}`,
    })
  } finally {
    cancelling.value = false
  }
}
</script>

<template>
  <div class="wallet-pad">
    <template v-if="loading && !hasLoadedOnce">
      <BaseSkeleton v-if="showSkeleton" variant="wallet-page" :count="3" />
    </template>

    <template v-else>
      <div class="tab-head">
      <h3 class="tab-title">{{ t('app.wallet.pageTitle') }}</h3>
      <span class="tab-count tabular">
        {{ t('app.wallet.availableCount', { count: reservedItemsCount }) }}
      </span>
    </div>

    <div class="m-seg wallet-seg" role="tablist" :aria-label="t('app.wallet.statusAria')">
      <span
        class="wallet-seg-indicator"
        :style="{ transform: `translateX(${activeTabIndex * 100}%)` }"
        aria-hidden="true"
      />
      <button
        type="button"
        class="m-seg-btn wallet-seg-btn"
        :class="{ active: activeTab === 'RESERVED' }"
        @click="activeTab = 'RESERVED'"
      >
        {{ t('app.wallet.tabAvailable')
        }}{{ reservedItemsCount > 0 ? ` (${reservedItemsCount})` : '' }}
      </button>
      <button
        type="button"
        class="m-seg-btn wallet-seg-btn"
        :class="{ active: activeTab === 'CONFIRMED' }"
        @click="activeTab = 'CONFIRMED'"
      >
        {{ t('app.wallet.tabUsed') }}
      </button>
      <button
        type="button"
        class="m-seg-btn wallet-seg-btn"
        :class="{ active: activeTab === 'OTHER' }"
        @click="activeTab = 'OTHER'"
      >
        {{ t('app.wallet.tabExpired') }}
      </button>
    </div>

    <BaseSkeleton v-if="loading" variant="ticket" :count="3" />
    <AsyncStateBlock
      v-else-if="loadError || filtered.length === 0"
      compact
      :error="loadError"
      :empty="filtered.length === 0"
      :empty-title="t('app.wallet.emptyTitle')"
      :empty-description="t('app.wallet.emptyDesc')"
      @retry="loadWallet()"
    >
      <button
        v-if="!loadError && activeTab === 'RESERVED'"
        type="button"
        class="btn m-btn-sm btn-brand"
        @click="emit('go-rewards')"
      >
        {{ t('app.wallet.browseRewardsBtn') }}
      </button>
    </AsyncStateBlock>

    <TransitionGroup v-else name="wallet-list" tag="div" class="ticket-stack">
      <article
        v-for="item in filtered"
        :key="item.id"
        class="m-ticket coupon-card"
        @click="activeItem = item"
      >
        <div class="m-ticket-top coupon-top">
          <span class="coupon-ico">
            <Ticket :size="18" />
          </span>

          <div class="coupon-info">
            <div class="coupon-name">{{ displayRewardName(item.reward_name) }}</div>
            <div class="coupon-meta">
              <span class="tabular">
                {{ formatNumber(item.points_locked) }} {{ t('common.pointsUnit') }}
              </span>
              <span aria-hidden="true">·</span>
              <span v-if="item.status === 'RESERVED'" class="coupon-exp tabular">
                <Clock :size="11" />
                <span>
                  {{
                    t('app.wallet.countdownLeft', {
                      time: formatCountdown(item.expires_at, nowMs),
                    })
                  }}
                </span>
              </span>
              <span v-else class="coupon-date">
                {{ formatDateTime(item.confirmed_at || item.created_at) }}
              </span>
            </div>
          </div>
        </div>

        <div class="m-ticket-perf" aria-hidden="true" />

        <div class="m-ticket-foot coupon-foot">
          <div class="coupon-code-wrap">
            <span class="coupon-code-lbl">{{ t('app.wallet.codeLabel') }}</span>
            <span class="mono coupon-code">{{ item.one_time_code }}</span>
          </div>

          <button
            v-if="item.status === 'RESERVED'"
            type="button"
            class="btn m-btn-sm btn-brand coupon-qr-btn"
            @click.stop="activeItem = item"
          >
            <QrCode :size="14" />
            <span>{{ t('app.wallet.qrBtn') }}</span>
          </button>
          <BaseBadge v-else :tone="statusMeta(item.status).tone">
            {{ statusMeta(item.status).label }}
          </BaseBadge>
        </div>
      </article>
    </TransitionGroup>

    <BaseBottomSheet
      :open="Boolean(activeItem)"
      :title="t('app.wallet.sheetTitle')"
      @close="activeItem = null"
    >
      <div v-if="activeItem" class="voucher-sheet">
        <div class="sheet-item-head">
          <div class="sheet-item-name">{{ displayRewardName(activeItem.reward_name) }}</div>
          <BaseBadge :tone="statusMeta(activeItem.status).tone">
            {{ statusMeta(activeItem.status).label }}
          </BaseBadge>
        </div>

        <div class="sheet-qr-pedestal">
          <BaseQrView
            :value="activeItem.one_time_code"
            :size="188"
            :caption="activeItem.one_time_code"
          />
        </div>

        <div v-if="activeItem.status === 'RESERVED'" class="sheet-timer tabular">
          <Clock :size="13" />
          <span>
            {{
              t('app.wallet.validFor', { time: formatCountdown(activeItem.expires_at, nowMs) })
            }}
          </span>
        </div>

        <p v-if="activeItem.status === 'RESERVED'" class="sheet-hint">
          {{ t('app.wallet.cashierHint') }}
        </p>

        <div v-if="activeItem.status === 'RESERVED'" class="sheet-actions">
          <button
            v-if="workspaceStore.isSplitView && !nativeZalo"
            type="button"
            class="btn btn-primary btn-touch"
            style="width: 100%"
            @click="sendCodeToPos(activeItem)"
          >
            <Send :size="15" />
            <span>{{ t('app.wallet.sendToPosBtn') }}</span>
          </button>
          <button
            type="button"
            class="btn btn-danger btn-touch"
            :class="{ 'is-loading': cancelling }"
            style="width: 100%"
            :disabled="cancelling"
            @click="cancelItem(activeItem)"
          >
            <RotateCcw :size="15" />
            <span>{{
              cancelling ? t('app.wallet.refunding') : t('app.wallet.cancelAndRefundBtn')
            }}</span>
          </button>
        </div>
      </div>
    </BaseBottomSheet>
    </template>
  </div>
</template>

<style scoped>
.wallet-pad {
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

.tab-count {
  font-size: 0.8214rem;
  font-weight: 600;
  color: var(--text-muted);
}

.ticket-stack {
  display: flex;
  flex-direction: column;
  gap: 0.6429rem;
}

.wallet-seg {
  position: relative;
}

.wallet-seg-indicator {
  position: absolute;
  left: 0.2143rem;
  top: 0.2143rem;
  width: calc((100% - 0.4286rem) / 3);
  height: 2.2857rem;
  border-radius: var(--radius-full);
  background: var(--bg-surface);
  box-shadow: var(--m-card-shadow);
  pointer-events: none;
  transition: transform 180ms cubic-bezier(0.22, 1, 0.36, 1);
}

.wallet-seg-btn {
  position: relative;
  z-index: 1;
}

.wallet-seg-btn.active {
  background: transparent;
  box-shadow: none;
}

.wallet-list-move,
.wallet-list-enter-active,
.wallet-list-leave-active {
  transition:
    transform 180ms cubic-bezier(0.22, 1, 0.36, 1),
    opacity 160ms ease;
}

.wallet-list-enter-from,
.wallet-list-leave-to {
  opacity: 0;
  transform: translateY(0.3571rem);
}

@media (prefers-reduced-motion: reduce) {
  .wallet-seg-indicator,
  .wallet-list-move,
  .wallet-list-enter-active,
  .wallet-list-leave-active {
    transition: none;
  }
}

.coupon-card {
  cursor: pointer;
}

.coupon-top {
  display: flex;
  align-items: center;
  gap: 0.7857rem;
}

.coupon-ico {
  width: 2.7143rem;
  height: 2.7143rem;
  border-radius: 0.5714rem;
  background: var(--bg-subtle);
  color: var(--brand-primary);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.coupon-info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 0.2143rem;
}

.coupon-name {
  font-size: 0.9643rem;
  font-weight: 600;
  color: var(--text-primary);
  line-height: 1.35;
}

.coupon-meta {
  display: flex;
  align-items: center;
  gap: 0.3571rem;
  flex-wrap: wrap;
  font-size: 0.8214rem;
  color: var(--text-secondary);
}

.coupon-exp {
  display: inline-flex;
  align-items: center;
  gap: 0.2143rem;
  font-size: 0.8214rem;
  font-weight: 600;
  color: var(--amber-750);
}

.coupon-date {
  font-size: 0.8214rem;
  color: var(--text-muted);
}

.coupon-code-wrap {
  display: inline-flex;
  align-items: baseline;
  gap: 0.3571rem;
  min-width: 0;
}

.coupon-code-lbl {
  font-size: 0.7857rem;
  color: var(--text-muted);
}

.coupon-code {
  font-size: 0.8929rem;
  color: var(--text-primary);
  font-weight: 700;
}

.coupon-qr-btn {
  height: 2.2143rem;
  min-height: 2.2143rem;
  border-radius: 0.5rem;
  padding: 0 0.7857rem;
  font-weight: 600;
  box-shadow: none;
  flex-shrink: 0;
}

.voucher-sheet {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.8571rem;
}

.sheet-item-head {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.3571rem;
  text-align: center;
}

.sheet-item-name {
  font-size: 1.0357rem;
  font-weight: 700;
  color: var(--text-primary);
}

.sheet-timer {
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
  font-size: 0.8214rem;
  font-weight: 600;
  color: var(--amber-750);
}

.sheet-hint {
  margin: 0;
  font-size: 0.8214rem;
  color: var(--text-secondary);
  text-align: center;
  line-height: 1.45;
}

.sheet-actions {
  width: 100%;
  display: flex;
  flex-direction: column;
  gap: 0.5714rem;
}
</style>
