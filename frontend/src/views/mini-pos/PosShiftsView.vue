<script setup>
import { computed, reactive, ref, watch } from 'vue'
import {
  Banknote,
  CheckCircle2,
  Clock,
  Lock,
  PlayCircle,
  QrCode,
  Receipt,
  RefreshCw,
  Wallet,
} from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BaseModal from '@/components/base/BaseModal.vue'
import BasePagination from '@/components/base/BasePagination.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import { CCard, VButton, VInput, VStatus } from '@/components/ui'
import { posApi } from '@/api'
import { useI18n } from '@/i18n'
import { formatCurrency, formatDateTime, formatNumber } from '@/composables/useFormat'
import { bumpSyncTick, workspaceStore } from '@/stores/workspace.store'
import { pushNotification } from '@/stores/notification.store'
import { pushToast } from '@/stores/toast.store'

const { t } = useI18n()

const FLOAT_PRESETS = [500000, 1000000, 2000000, 5000000]
const PAGE_SIZE = 8

const currentShift = ref(null)
const shifts = ref([])
const loading = ref(false)
const loadError = ref('')
const submitting = ref(false)
const shiftPage = ref(1)

const openForm = reactive({
  cashier_name: '',
  opening_cash_vnd: 1000000,
  note: '',
})

const showCloseModal = ref(false)
const closeForm = reactive({
  closing_cash_counted_vnd: 0,
  note: '',
})

async function loadShifts() {
  if (!workspaceStore.activeTenantId) return
  loading.value = true
  loadError.value = ''
  try {
    const storeId = workspaceStore.activeStoreId || undefined
    const [curRes, listRes] = await Promise.all([
      posApi.getCurrentShift(storeId),
      posApi.getShifts(storeId),
    ])
    currentShift.value = curRes.data?.has_open_shift ? curRes.data.shift : null
    shifts.value = Array.isArray(listRes.data) ? listRes.data : []
  } catch (err) {
    loadError.value = err.message || t('pos.shifts.loadFailed')
  } finally {
    loading.value = false
  }
}

watch(
  [
    () => workspaceStore.activeTenantId,
    () => workspaceStore.activeStoreId,
    () => workspaceStore.syncTick,
  ],
  () => {
    loadShifts()
  },
  { immediate: true }
)

watch(
  () => shifts.value.length,
  (len) => {
    const maxPage = Math.max(1, Math.ceil(len / PAGE_SIZE))
    if (shiftPage.value > maxPage) shiftPage.value = 1
  }
)

const pagedShifts = computed(() => {
  const start = (shiftPage.value - 1) * PAGE_SIZE
  return shifts.value.slice(start, start + PAGE_SIZE)
})

const previewDiscrepancy = computed(() => {
  const expected = Number(currentShift.value?.expected_cash_vnd || 0)
  const counted = Number(closeForm.closing_cash_counted_vnd || 0)
  return counted - expected
})

async function submitOpenShift() {
  if (submitting.value) return
  submitting.value = true
  try {
    await posApi.openShift({
      store_id: workspaceStore.activeStoreId || undefined,
      opening_cash_vnd: Math.max(0, Number(openForm.opening_cash_vnd) || 0),
      cashier_name: openForm.cashier_name.trim() || t('pos.shifts.defaultCashierFallback'),
      note: openForm.note.trim(),
    })
    pushToast({
      title: t('pos.shifts.openedTitle'),
      message: t('pos.shifts.openedMsg'),
      type: 'success',
    })
    openForm.note = ''
    await loadShifts()
    bumpSyncTick()
  } catch (err) {
    pushToast({ title: t('pos.shifts.openFailedTitle'), message: err.message, type: 'error' })
  } finally {
    submitting.value = false
  }
}

function openCloseDialog() {
  if (!currentShift.value) return
  closeForm.closing_cash_counted_vnd = Number(currentShift.value.expected_cash_vnd || 0)
  closeForm.note = currentShift.value.note || ''
  showCloseModal.value = true
}

async function submitCloseShift() {
  if (!currentShift.value?.id || submitting.value) return
  submitting.value = true
  try {
    const res = await posApi.closeShift(currentShift.value.id, {
      closing_cash_counted_vnd: Math.max(0, Number(closeForm.closing_cash_counted_vnd) || 0),
      note: closeForm.note.trim(),
    })
    const diff = Number(res.data?.cash_discrepancy_vnd || 0)
    const code = res.data?.shift_code || currentShift.value.shift_code
    const diffFormatted = `${diff >= 0 ? '+' : ''}${formatCurrency(diff)}`
    pushToast({
      title: t('notification.templates.shiftClosedTitle'),
      message: t('pos.shifts.closedMsg', { shift: code, diff: diffFormatted }),
      type: diff === 0 ? 'success' : 'warning',
    })
    pushNotification({
      type: 'system_announcement',
      category: 'transaction',
      tone: diff === 0 ? 'success' : 'warning',
      titleKey: 'notification.templates.shiftClosedTitle',
      messageKey: 'notification.templates.shiftClosedMsg',
      params: { shift: code, diff: diffFormatted },
      area: 'pos',
      section: 'shifts',
      refCode: code,
      dedupKey: `shift-close:${code}`,
    })
    showCloseModal.value = false
    await loadShifts()
    bumpSyncTick()
  } catch (err) {
    pushToast({ title: t('pos.shifts.closeFailedTitle'), message: err.message, type: 'error' })
  } finally {
    submitting.value = false
  }
}
</script>

<template>
  <div class="page-stack">
    <PageHeader :title="t('pos.shiftsTitle')">
      <template #badge>
        <VStatus :tone="currentShift ? 'success' : 'neutral'" size="sm" dot>
          {{
            currentShift
              ? t('pos.shifts.badgeOpen', { code: currentShift.shift_code })
              : t('pos.shifts.badgeNotOpen')
          }}
        </VStatus>
      </template>
      <template #actions>
        <VButton
          variant="tertiary"
          size="sm"
          :icon="RefreshCw"
          :loading="loading"
          :label="t('common.refresh')"
          @click="loadShifts()"
        />
        <VButton
          v-if="currentShift"
          variant="primary"
          size="sm"
          uppercase
          :icon="Lock"
          :label="t('pos.shifts.closeShiftBtn')"
          @click="openCloseDialog()"
        />
      </template>
    </PageHeader>

    <div class="fx-stat-grid">
      <div class="fx-stat-card">
        <span class="fx-stat-icon" :class="currentShift ? 'tone--success' : 'tone--warning'">
          <Clock :size="19" />
        </span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('pos.shifts.statCurrentShift') }}</p>
          <div class="fx-stat-value">
            {{ currentShift ? currentShift.shift_code : t('pos.shifts.notOpenShort') }}
          </div>
          <div class="fx-stat-sub">
            {{ currentShift ? currentShift.cashier_name : t('pos.shifts.openToTrackHint') }}
          </div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--fox"><Wallet :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('pos.shifts.statExpectedCash') }}</p>
          <div class="fx-stat-value">
            {{ formatCurrency(currentShift?.expected_cash_vnd || 0) }}
          </div>
          <div class="fx-stat-sub">
            {{
              t('pos.shifts.openingFloatSub', {
                amount: formatCurrency(currentShift?.opening_cash_vnd || 0),
              })
            }}
          </div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--info"><QrCode :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('pos.shifts.statQrSales') }}</p>
          <div class="fx-stat-value">
            {{ formatCurrency(currentShift?.qr_sales_vnd || 0) }}
          </div>
          <div class="fx-stat-sub">
            {{
              t('pos.shifts.cashSalesSub', {
                amount: formatCurrency(currentShift?.cash_sales_vnd || 0),
              })
            }}
          </div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--violet"><Receipt :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('pos.shifts.statBillsPoints') }}</p>
          <div class="fx-stat-value">
            {{ t('pos.shifts.billsCountValue', { count: formatNumber(currentShift?.bills_count || 0) }) }}
          </div>
          <div class="fx-stat-sub">
            {{
              t('pos.shifts.pointsIssuedSub', {
                points: formatNumber(currentShift?.points_issued || 0),
              })
            }}
          </div>
        </div>
      </div>
    </div>

    <!-- Open Shift Form if no active shift -->
    <CCard
      v-if="!currentShift"
      :title="t('pos.shifts.openCardTitle')"
      :icon="PlayCircle"
      tone="fox"
    >
      <div class="open-shift-grid">
        <div>
          <label class="field-label">{{ t('pos.shifts.cashierLabel') }}</label>
          <VInput v-model="openForm.cashier_name" :placeholder="t('pos.shifts.defaultCashier')" />
        </div>
        <div>
          <label class="field-label">{{ t('pos.shifts.openingCashLabel') }}</label>
          <VInput v-model="openForm.opening_cash_vnd" type="number" :min="0" :step="100000" mono />
          <div class="preset-row">
            <button
              v-for="amt in FLOAT_PRESETS"
              :key="amt"
              type="button"
              class="preset-pill"
              @click="openForm.opening_cash_vnd = amt"
            >
              {{ formatNumber(amt / 1000) }}k
            </button>
          </div>
        </div>
        <div>
          <label class="field-label">{{ t('pos.shifts.openNoteLabel') }}</label>
          <VInput v-model="openForm.note" :placeholder="t('pos.shifts.openNotePlaceholder')" />
        </div>
      </div>
      <template #footer>
        <div class="shift-foot">
          <span class="muted">{{ t('pos.shifts.openFooterNote') }}</span>
          <VButton
            variant="primary"
            size="sm"
            uppercase
            :icon="PlayCircle"
            :loading="submitting"
            :label="t('pos.shifts.openShiftBtn')"
            @click="submitOpenShift()"
          />
        </div>
      </template>
    </CCard>

    <!-- Active Shift Live Drawer Breakdown -->
    <CCard v-else :title="t('pos.shifts.liveCardTitle')" :icon="Banknote" tone="success">
      <div class="live-shift-bar">
        <div>
          <div class="cell-primary">
            {{ currentShift.shift_code }} · {{ currentShift.cashier_name }}
          </div>
          <div class="cell-sub mono">
            {{ t('pos.shifts.openedAt', { time: formatDateTime(currentShift.opened_at) }) }}
          </div>
        </div>
        <div class="live-metrics">
          <span>
            {{ t('pos.shifts.refundsLabel') }}
            <strong class="mono text-rose">{{
              formatCurrency(currentShift.refund_total_vnd)
            }}</strong>
          </span>
          <span>
            {{ t('pos.shifts.shiftTotalRevenueLabel') }}
            <strong class="mono text-emerald">
              {{
                formatCurrency(
                  Number(currentShift.cash_sales_vnd || 0) + Number(currentShift.qr_sales_vnd || 0)
                )
              }}
            </strong>
          </span>
        </div>
      </div>
    </CCard>

    <!-- Shift History Table -->
    <CCard :title="t('pos.shifts.historyCardTitle')" :icon="Clock" tone="info" padding="flush">
      <AsyncStateBlock
        v-if="loading || loadError || shifts.length === 0"
        :loading="loading"
        :error="loadError"
        :empty="shifts.length === 0"
        :loading-text="t('pos.shifts.loadingHistory')"
        :empty-title="t('pos.shifts.emptyHistory')"
        @retry="loadShifts()"
      />

      <template v-else>
        <div class="data-table-wrap">
          <table class="data-table">
            <thead>
              <tr>
                <th>{{ t('pos.shifts.colShiftCode') }}</th>
                <th>{{ t('pos.shifts.colCashier') }}</th>
                <th>{{ t('common.time') }}</th>
                <th class="col-right">{{ t('pos.shifts.colOpeningFloat') }}</th>
                <th class="col-right">{{ t('pos.shifts.colCashQr') }}</th>
                <th class="col-right">{{ t('pos.shifts.colCounted') }}</th>
                <th class="col-right">{{ t('pos.shifts.colDiscrepancy') }}</th>
                <th>{{ t('common.status') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="sh in pagedShifts" :key="sh.id">
                <td class="mono cell-primary text-indigo">{{ sh.shift_code }}</td>
                <td class="cell-primary">{{ sh.cashier_name }}</td>
                <td class="mono time-cell">
                  <div>{{ formatDateTime(sh.opened_at) }}</div>
                  <div v-if="sh.closed_at" class="cell-sub">
                    {{ t('pos.shifts.closedAt', { time: formatDateTime(sh.closed_at) }) }}
                  </div>
                </td>
                <td class="mono col-right">{{ formatCurrency(sh.opening_cash_vnd) }}</td>
                <td class="mono col-right">
                  <div>{{ formatCurrency(sh.cash_sales_vnd) }}</div>
                  <div class="cell-sub">QR: {{ formatCurrency(sh.qr_sales_vnd) }}</div>
                </td>
                <td class="mono col-right">
                  {{
                    sh.closing_cash_counted_vnd !== null &&
                    sh.closing_cash_counted_vnd !== undefined
                      ? formatCurrency(sh.closing_cash_counted_vnd)
                      : '—'
                  }}
                </td>
                <td
                  class="mono col-right"
                  :class="
                    sh.cash_discrepancy_vnd === 0
                      ? 'text-emerald'
                      : (sh.cash_discrepancy_vnd || 0) < 0
                        ? 'text-rose'
                        : 'text-amber'
                  "
                >
                  {{
                    sh.cash_discrepancy_vnd !== null && sh.cash_discrepancy_vnd !== undefined
                      ? `${sh.cash_discrepancy_vnd > 0 ? '+' : ''}${formatCurrency(sh.cash_discrepancy_vnd)}`
                      : '—'
                  }}
                </td>
                <td>
                  <VStatus :tone="sh.status === 'OPEN' ? 'success' : 'neutral'" size="xs" dot>
                    {{
                      sh.status === 'OPEN'
                        ? t('pos.shifts.statusOpen')
                        : t('pos.shifts.statusClosed')
                    }}
                  </VStatus>
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <BasePagination
          :page="shiftPage"
          :total-items="shifts.length"
          :page-size="PAGE_SIZE"
          @update:page="shiftPage = $event"
        />
      </template>
    </CCard>

    <!-- Close Shift Modal -->
    <BaseModal
      :open="showCloseModal && Boolean(currentShift)"
      :title="t('pos.shifts.closeModalTitle', { code: currentShift?.shift_code || '' })"
      width="32.8571rem"
      @close="showCloseModal = false"
    >
      <div v-if="currentShift" class="form-stack">
        <div class="reconcile-summary">
          <div class="rec-row">
            <span class="muted">{{ t('pos.shifts.recOpeningCash') }}</span>
            <strong class="mono">{{ formatCurrency(currentShift.opening_cash_vnd) }}</strong>
          </div>
          <div class="rec-row">
            <span class="muted">{{ t('pos.shifts.recCashSales') }}</span>
            <strong class="mono text-emerald"
              >+{{ formatCurrency(currentShift.cash_sales_vnd) }}</strong
            >
          </div>
          <div class="rec-row">
            <span class="muted">{{ t('pos.shifts.recRefunds') }}</span>
            <strong class="mono text-rose"
              >-{{ formatCurrency(currentShift.refund_total_vnd) }}</strong
            >
          </div>
          <div class="rec-row rec-total">
            <span>{{ t('pos.shifts.recExpectedCash') }}</span>
            <strong class="mono">{{ formatCurrency(currentShift.expected_cash_vnd) }}</strong>
          </div>
        </div>

        <div>
          <label class="field-label">{{ t('pos.shifts.countedCashLabel') }}</label>
          <VInput
            v-model="closeForm.closing_cash_counted_vnd"
            type="number"
            :min="0"
            :step="10000"
            mono
          />
        </div>

        <div
          class="variance-pill"
          :class="previewDiscrepancy === 0 ? 'exact' : previewDiscrepancy < 0 ? 'short' : 'over'"
        >
          <CheckCircle2 :size="15" />
          <span v-if="previewDiscrepancy === 0">{{ t('pos.shifts.varianceExact') }}</span>
          <span v-else-if="previewDiscrepancy > 0">
            {{ t('pos.shifts.varianceOver', { amount: formatCurrency(previewDiscrepancy) }) }}
          </span>
          <span v-else>
            {{ t('pos.shifts.varianceShort', { amount: formatCurrency(previewDiscrepancy) }) }}
          </span>
        </div>

        <div>
          <label class="field-label">{{ t('pos.shifts.handoverNoteLabel') }}</label>
          <VInput
            v-model="closeForm.note"
            :placeholder="t('pos.shifts.handoverNotePlaceholder')"
          />
        </div>
      </div>

      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="showCloseModal = false"
        />
        <VButton
          variant="primary"
          size="sm"
          uppercase
          :icon="Lock"
          :loading="submitting"
          :label="t('pos.shifts.confirmCloseBtn')"
          @click="submitCloseShift()"
        />
      </template>
    </BaseModal>
  </div>
</template>

<style scoped>
.open-shift-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.8571rem;
}

.preset-row {
  display: flex;
  flex-wrap: wrap;
  gap: 0.4286rem;
  margin-top: 0.4286rem;
}

.preset-pill {
  border: 0.1071rem solid var(--border-color);
  background: var(--bg-surface);
  color: var(--text-secondary);
  border-radius: 0.5714rem;
  padding: 0.1429rem 0.5714rem;
  font-size: 0.8214rem;
  font-weight: 700;
  cursor: pointer;
}

.preset-pill:hover {
  border-color: var(--primary-500);
  color: var(--primary-700);
}

.shift-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.8571rem;
  flex-wrap: wrap;
  font-size: 0.8929rem;
}

.live-shift-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.8571rem;
  flex-wrap: wrap;
}

.live-metrics {
  display: flex;
  align-items: center;
  gap: 1.1429rem;
  flex-wrap: wrap;
  font-size: 0.9286rem;
}

.reconcile-summary {
  padding: 0.8571rem;
  border-radius: 0.8571rem;
  background: var(--bg-canvas);
  border: 0.1429rem solid var(--border-subtle);
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  font-size: 0.8929rem;
}

.rec-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
}

.rec-total {
  padding-top: 0.5rem;
  border-top: 0.1071rem dashed var(--border-color);
  font-weight: 700;
}

.variance-pill {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.6429rem 0.8571rem;
  border-radius: 0.7143rem;
  font-size: 0.8929rem;
  font-weight: 700;
}

.variance-pill.exact {
  background: var(--emerald-100);
  border: 0.1071rem solid var(--emerald-border);
  color: var(--emerald-900);
}

.variance-pill.over {
  background: var(--amber-100);
  border: 0.1071rem solid var(--amber-border);
  color: var(--amber-800);
}

.variance-pill.short {
  background: var(--rose-100);
  border: 0.1071rem solid var(--rose-border);
  color: var(--rose-800);
}

.time-cell {
  font-size: 0.8571rem;
  white-space: nowrap;
}

@media (max-width: 51.25rem) {
  .open-shift-grid {
    grid-template-columns: 1fr;
  }
}
</style>
