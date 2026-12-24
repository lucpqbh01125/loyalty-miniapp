<script setup>
import { computed, ref, watch } from 'vue'
import {
  Coins,
  Download,
  Printer,
  QrCode,
  Receipt,
  RefreshCw,
  RotateCcw,
  Search,
  TrendingUp,
} from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BaseModal from '@/components/base/BaseModal.vue'
import BasePagination from '@/components/base/BasePagination.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import PosReceiptModal from '@/components/pos/PosReceiptModal.vue'
import { CCard, VButton, VInput, VSelect, VStatus, VTextarea } from '@/components/ui'
import { posApi } from '@/api'
import { useI18n } from '@/i18n'
import { formatCurrency, formatDateTime, formatNumber } from '@/composables/useFormat'
import { exportRowsToCsv } from '@/utils/exportCsv'
import { bumpSyncTick, workspaceStore } from '@/stores/workspace.store'
import { fetchAppHomeData } from '@/stores/platform.store'
import { pushNotification } from '@/stores/notification.store'
import { pushToast } from '@/stores/toast.store'

const { t } = useI18n()

const STATUS_OPTIONS = computed(() => [
  { label: t('pos.bills.statusAll'), value: 'ALL' },
  { label: t('pos.bills.statusCompleted'), value: 'COMPLETED' },
  { label: t('pos.bills.statusRefunded'), value: 'REFUNDED' },
])

const bills = ref([])
const loading = ref(false)
const loadError = ref('')
const billQuery = ref('')
const statusFilter = ref('ALL')
const billsPage = ref(1)
const PAGE_SIZE = 8

const refundTarget = ref(null)
const refundReason = ref('')
const submitting = ref(false)
const receiptTarget = ref(null)

function openRefundModal(bill) {
  refundTarget.value = bill
  refundReason.value = t('pos.bills.defaultRefundReason')
}

const hasFilter = computed(() => Boolean(billQuery.value.trim()) || statusFilter.value !== 'ALL')

const billStats = computed(() => {
  let completedRev = 0
  let refundedCount = 0
  let totalPoints = 0
  for (const b of bills.value) {
    if (b.status === 'COMPLETED') {
      completedRev += Number(b.total_vnd || 0)
      totalPoints += Number(b.points_earned || 0)
    } else if (b.status === 'REFUNDED') {
      refundedCount += 1
    }
  }
  return { total: bills.value.length, completedRev, refundedCount, totalPoints }
})

function memberInitials(name = '') {
  const parts = String(name).trim().split(/\s+/).filter(Boolean)
  if (parts.length === 0) return 'KH'
  if (parts.length === 1) return parts[0].slice(0, 2).toUpperCase()
  return `${parts[0][0]}${parts[parts.length - 1][0]}`.toUpperCase()
}

function resetFilter() {
  billQuery.value = ''
  statusFilter.value = 'ALL'
}

async function loadBills() {
  if (!workspaceStore.activeTenantId) return
  loading.value = true
  loadError.value = ''
  try {
    const res = await posApi.getBills()
    bills.value = Array.isArray(res.data) ? res.data : []
    billsPage.value = 1
  } catch (err) {
    loadError.value = err.message || t('pos.bills.loadFailed')
  } finally {
    loading.value = false
  }
}

watch(
  [() => workspaceStore.activeTenantId, () => workspaceStore.syncTick],
  () => {
    loadBills()
  },
  { immediate: true }
)

const filteredBills = computed(() => {
  const q = billQuery.value.trim().toLowerCase()
  return bills.value.filter((b) => {
    const matchStatus = statusFilter.value === 'ALL' || b.status === statusFilter.value
    const matchQ =
      !q ||
      (b.bill_number || '').toLowerCase().includes(q) ||
      (b.member_name || '').toLowerCase().includes(q) ||
      (b.member_code || '').toLowerCase().includes(q)
    return matchStatus && matchQ
  })
})

const billSuggestions = computed(() => {
  const q = billQuery.value.trim().toLowerCase()
  if (!q) return []
  return filteredBills.value.slice(0, 7).map((b) => ({
    key: b.id,
    label: b.bill_number,
    sub: b.member_name ? `${b.member_name} (${b.member_code})` : t('common.walkInGuest'),
    meta: formatCurrency(b.total_vnd),
    value: b.bill_number,
  }))
})

watch([billQuery, statusFilter], () => {
  billsPage.value = 1
})

const pagedBills = computed(() => {
  const start = (billsPage.value - 1) * PAGE_SIZE
  return filteredBills.value.slice(start, start + PAGE_SIZE)
})

async function submitRefund() {
  if (!refundTarget.value) return
  submitting.value = true
  try {
    await posApi.refundBill(refundTarget.value.id, refundReason.value.trim())
    const billNum = refundTarget.value.bill_number
    const delta = -Math.abs(Number(refundTarget.value.points_earned || 0))
    pushToast({
      title: `${t('notification.templates.billRefundedTitle')} · ${billNum}`,
      message: t('pos.bills.refundSuccessMsg', { bill: billNum }),
      type: 'warning',
    })
    pushNotification({
      type: 'bill_refunded',
      category: 'transaction',
      tone: 'warning',
      titleKey: 'notification.templates.billRefundedTitle',
      messageKey: 'notification.templates.billRefundedMsg',
      params: { bill: billNum, points: delta },
      area: 'pos',
      section: 'bills',
      refCode: billNum,
      dedupKey: `refund:${billNum}`,
    })
    refundTarget.value = null
    await Promise.all([loadBills(), fetchAppHomeData()])
    bumpSyncTick()
  } catch (err) {
    pushToast({ title: t('pos.bills.refundFailedTitle'), message: err.message, type: 'error' })
  } finally {
    submitting.value = false
  }
}

function exportBillsCsv() {
  exportRowsToCsv(
    'primera-pos-bills.csv',
    [
      { label: t('pos.bills.csvBillCode'), key: 'bill_number' },
      { label: t('pos.bills.csvTime'), key: 'created_at' },
      { label: t('pos.bills.csvMember'), key: 'member_name' },
      { label: t('pos.bills.csvPaymentMethod'), key: 'payment_method' },
      { label: t('pos.bills.csvTotalVnd'), key: 'total_vnd' },
      { label: t('pos.bills.csvPointsEarned'), key: 'points_earned' },
      { label: t('pos.bills.csvStatus'), key: 'status' },
    ],
    filteredBills.value
  )
  pushToast({
    title: t('pos.bills.csvExportedTitle'),
    message: t('pos.bills.csvExportedMsg', { count: filteredBills.value.length }),
    type: 'info',
  })
}
</script>

<template>
  <div class="page-stack">
    <PageHeader :title="t('pos.billsTitle')">
      <template #actions>
        <VButton
          variant="tertiary"
          size="sm"
          :icon="Download"
          :disabled="filteredBills.length === 0"
          :label="t('common.exportCsv')"
          @click="exportBillsCsv()"
        />
        <VButton
          variant="tertiary"
          size="sm"
          :icon="RefreshCw"
          :loading="loading"
          :label="t('common.refresh')"
          @click="loadBills()"
        />
      </template>
    </PageHeader>

    <div class="fx-stat-grid">
      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--info"><Receipt :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('pos.bills.statBills') }}</p>
          <div class="fx-stat-value">{{ formatNumber(billStats.total) }}</div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--success"><TrendingUp :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('pos.bills.statRevenue') }}</p>
          <div class="fx-stat-value">{{ formatCurrency(billStats.completedRev) }}</div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--fox"><Coins :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('pos.bills.statPointsIssued') }}</p>
          <div class="fx-stat-value">+{{ formatNumber(billStats.totalPoints) }}</div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--danger"><RotateCcw :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('pos.bills.statRefunded') }}</p>
          <div class="fx-stat-value">{{ formatNumber(billStats.refundedCount) }}</div>
        </div>
      </div>
    </div>

    <CCard padding="flush">
      <template #toolbar>
        <div class="search-col">
          <VInput
            v-model="billQuery"
            :prefix-icon="Search"
            clearable
            :suggestions="billSuggestions"
            :placeholder="t('pos.billsSearch')"
          />
        </div>

        <div class="status-col">
          <VSelect v-model="statusFilter" :options="STATUS_OPTIONS" />
        </div>

        <VButton
          v-if="hasFilter"
          variant="ghost"
          size="sm"
          :label="t('common.resetFilter')"
          @click="resetFilter()"
        />

        <span class="fx-filter-count">
          {{ t('pos.bills.billsCount', { count: filteredBills.length }) }}
        </span>
      </template>

      <AsyncStateBlock
        v-if="loading || loadError || filteredBills.length === 0"
        :loading="loading"
        :error="loadError"
        :empty="filteredBills.length === 0"
        :loading-text="t('pos.bills.loadingBills')"
        :empty-title="t('pos.bills.emptyBills')"
        @retry="loadBills()"
      />

      <template v-else>
        <div class="data-table-wrap">
          <table class="data-table">
            <thead>
              <tr>
                <th class="col-idx">#</th>
                <th>{{ t('pos.bills.colBillCode') }}</th>
                <th>{{ t('common.time') }}</th>
                <th>{{ t('common.member') }}</th>
                <th>{{ t('pos.bills.colProducts') }}</th>
                <th class="col-right">{{ t('pos.bills.colTotal') }}</th>
                <th class="col-right">{{ t('pos.bills.colPoints') }}</th>
                <th>{{ t('common.status') }}</th>
                <th class="col-right">{{ t('common.actions') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="(b, idx) in pagedBills" :key="b.id">
                <td class="col-idx">{{ (billsPage - 1) * PAGE_SIZE + idx + 1 }}</td>
                <td class="mono cell-primary text-indigo">{{ b.bill_number }}</td>
                <td class="mono time-cell">{{ formatDateTime(b.created_at) }}</td>
                <td>
                  <div v-if="b.member_name" class="fx-user-cell">
                    <span class="fx-avatar fx-avatar--sm tone--fox">
                      {{ memberInitials(b.member_name) }}
                    </span>
                    <div>
                      <div class="cell-primary">{{ b.member_name }}</div>
                      <div class="mono cell-sub">{{ b.member_code }}</div>
                    </div>
                  </div>
                  <span v-else class="muted">{{ t('common.retailGuest') }}</span>
                </td>
                <td class="items-cell">
                  <div
                    v-for="(it, iIdx) in b.items || []"
                    :key="`${b.id}-${it.sku_name}-${iIdx}`"
                    class="item-line"
                  >
                    <span
                      >{{ it.sku_name }} <span class="mono">×{{ it.quantity }}</span></span
                    >
                    <span v-if="it.note" class="item-note-pill">{{ it.note }}</span>
                  </div>
                </td>
                <td class="mono col-right cell-primary">{{ formatCurrency(b.total_vnd) }}</td>
                <td class="mono col-right cell-primary">
                  <span v-if="Number(b.points_earned || 0) > 0" class="text-emerald">
                    +{{ formatNumber(b.points_earned) }}
                  </span>
                  <VStatus
                    v-else-if="
                      b.claim_code &&
                      !b.claimed_at &&
                      b.status === 'COMPLETED' &&
                      Number(b.claimable_points || 0) > 0
                    "
                    tone="orange"
                    size="xs"
                  >
                    <QrCode :size="11" />
                    {{
                      t('pos.bills.waitingCustomerScan', {
                        points: formatNumber(b.claimable_points),
                      })
                    }}
                  </VStatus>
                  <span v-else class="muted">0</span>
                </td>
                <td>
                  <VStatus :tone="b.status === 'COMPLETED' ? 'success' : 'danger'" size="xs" dot>
                    {{
                      b.status === 'COMPLETED'
                        ? t('pos.bills.statusCompleted')
                        : t('pos.bills.statusRefundedShort')
                    }}
                  </VStatus>
                </td>
                <td class="col-right">
                  <div class="action-row justify-end">
                    <VButton
                      variant="tertiary"
                      size="xs"
                      :icon="Printer"
                      :label="t('pos.viewReceiptBtn')"
                      @click="receiptTarget = b"
                    />
                    <VButton
                      v-if="b.status === 'COMPLETED'"
                      variant="danger"
                      size="xs"
                      :icon="RotateCcw"
                      :label="t('pos.bills.refundBtn')"
                      @click="openRefundModal(b)"
                    />
                    <span v-else class="cell-sub">
                      {{ b.refund_reason || t('pos.bills.statusRefundedShort') }}
                    </span>
                  </div>
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <BasePagination
          :page="billsPage"
          :total-items="filteredBills.length"
          :page-size="PAGE_SIZE"
          @update:page="billsPage = $event"
        />
      </template>
    </CCard>

    <BaseModal
      :open="Boolean(refundTarget)"
      :title="t('pos.bills.refundModalTitle', { bill: refundTarget?.bill_number || '' })"
      @close="refundTarget = null"
    >
      <div v-if="refundTarget" class="form-stack">
        <p class="modal-note">
          {{ t('pos.bills.refundNoteBefore') }}
          <strong>
            -{{ formatNumber(refundTarget.points_earned) }} {{ t('common.pointsUnit') }} </strong
          >.
        </p>
        <div>
          <label class="field-label">{{ t('pos.bills.refundReasonLabel') }}</label>
          <VTextarea v-model="refundReason" :rows="2" />
        </div>
      </div>
      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="refundTarget = null"
        />
        <VButton
          variant="danger"
          size="sm"
          :loading="submitting"
          :label="t('pos.bills.confirmRefundBtn')"
          @click="submitRefund()"
        />
      </template>
    </BaseModal>

    <PosReceiptModal
      :open="Boolean(receiptTarget)"
      :bill="receiptTarget"
      @close="receiptTarget = null"
      @claimed="loadBills()"
    />
  </div>
</template>

<style scoped>
.search-col {
  flex: 1;
  min-width: 15.7143rem;
  max-width: 24.2857rem;
}

.status-col {
  width: 12.5rem;
}

.time-cell {
  font-size: 0.8571rem;
  white-space: nowrap;
}

.items-cell {
  font-size: 0.8571rem;
  color: var(--text-secondary);
}

.item-line + .item-line {
  margin-top: 0.1429rem;
}

.item-note-pill {
  display: inline-block;
  margin-left: 0.4286rem;
  padding: 0.0714rem 0.4286rem;
  border-radius: 999rem;
  background: var(--primary-50);
  color: var(--primary-700);
  font-size: 0.75rem;
  font-weight: 700;
}

.justify-end {
  justify-content: flex-end;
}

.modal-note {
  margin: 0;
  font-size: 0.9286rem;
  line-height: 1.5;
  color: var(--text-secondary);
}

@media (max-width: 40rem) {
  .search-col,
  .status-col {
    width: 100%;
    max-width: 100%;
  }
}
</style>
