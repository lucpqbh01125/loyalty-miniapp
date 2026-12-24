<script setup>
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { CheckCircle2, Clock, Eye, RefreshCw, Search, ShoppingBag, Sparkles, XCircle } from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BaseModal from '@/components/base/BaseModal.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import { CCard, VButton, VInput, VSelect, VStatus } from '@/components/ui'
import { orderApi } from '@/api'
import { formatCurrency, formatDateTime } from '@/composables/useFormat'
import { useI18n } from '@/i18n'
import { pushToast } from '@/stores/toast.store'
import { resolveSkuImageUrl } from '@/utils/productMedia'

const props = defineProps({
  mode: { type: String, default: 'portal' }, // 'portal' | 'pos'
})

const { t } = useI18n()

const orders = ref([])
const loading = ref(true)
const loadError = ref('')
const searchQuery = ref('')
const statusFilter = ref('ALL')
const typeFilter = ref('ALL')
const updatingId = ref(null)
const detailOrder = ref(null)
const nowMs = ref(Date.now())
let timerId = null

const statusOptions = computed(() => [
  { label: t('portal.orders.allStatuses'), value: 'ALL' },
  { label: t('app.order.statusPENDING'), value: 'PENDING' },
  { label: t('app.order.statusCONFIRMED'), value: 'CONFIRMED' },
  { label: t('app.order.statusPREPARING'), value: 'PREPARING' },
  { label: t('app.order.statusREADY'), value: 'READY' },
  { label: t('app.order.statusDELIVERING'), value: 'DELIVERING' },
  { label: t('app.order.statusCOMPLETED'), value: 'COMPLETED' },
  { label: t('app.order.statusCANCELLED'), value: 'CANCELLED' },
])

const typeOptions = computed(() => [
  { label: t('portal.orders.allTypes'), value: 'ALL' },
  { label: t('portal.orders.typeDelivery'), value: 'DELIVERY' },
  { label: t('portal.orders.typePickup'), value: 'PICKUP' },
])

const stats = computed(() => {
  let pending = 0
  let active = 0
  let completed = 0
  for (const o of orders.value) {
    if (o.status === 'PENDING') pending += 1
    else if (o.status === 'COMPLETED') completed += 1
    else if (o.status !== 'CANCELLED') active += 1
  }
  return { total: orders.value.length, pending, active, completed }
})

const filteredOrders = computed(() => {
  const q = searchQuery.value.trim().toLowerCase()
  return orders.value.filter((o) => {
    if (statusFilter.value !== 'ALL' && o.status !== statusFilter.value) return false
    if (typeFilter.value !== 'ALL' && o.fulfillment_type !== typeFilter.value) return false
    if (q) {
      const hit =
        (o.order_code || '').toLowerCase().includes(q) ||
        (o.pickup_code || '').toLowerCase().includes(q) ||
        (o.recipient_phone || '').toLowerCase().includes(q) ||
        (o.recipient_name || '').toLowerCase().includes(q)
      if (!hit) return false
    }
    return true
  })
})

function statusTone(status) {
  if (status === 'COMPLETED') return 'success'
  if (status === 'CANCELLED') return 'danger'
  if (status === 'READY' || status === 'DELIVERING') return 'info'
  return 'warning'
}

function waitMinutes(order) {
  if (!order?.created_at) return 0
  return Math.max(0, Math.floor((nowMs.value - new Date(order.created_at).getTime()) / 60000))
}

function waitBadge(order) {
  if (['COMPLETED', 'CANCELLED'].includes(order.status)) return null
  const mins = waitMinutes(order)
  if (mins >= 10) {
    return { tone: 'danger', label: t('portal.orders.waitUrgent', { mins }), urgent: true }
  }
  if (mins >= 5) {
    return { tone: 'warning', label: t('portal.orders.waitMins', { mins }), urgent: false }
  }
  if (mins >= 1) {
    return { tone: 'info', label: t('portal.orders.waitMins', { mins }), urgent: false }
  }
  return { tone: 'neutral', label: t('portal.orders.waitJustNow'), urgent: false }
}

function nextActionFor(order) {
  if (order.status === 'PENDING') {
    return { status: 'CONFIRMED', label: t('portal.orders.confirmBtn') }
  }
  if (order.status === 'CONFIRMED') {
    return { status: 'PREPARING', label: t('portal.orders.prepareBtn') }
  }
  if (order.status === 'PREPARING') {
    return order.fulfillment_type === 'DELIVERY'
      ? { status: 'DELIVERING', label: t('portal.orders.deliverBtn') }
      : { status: 'READY', label: t('portal.orders.readyBtn') }
  }
  if (order.status === 'READY' || order.status === 'DELIVERING') {
    return { status: 'COMPLETED', label: t('portal.orders.completeBtn') }
  }
  return null
}

async function loadOrders() {
  loading.value = true
  loadError.value = ''
  try {
    const res =
      props.mode === 'pos'
        ? await orderApi.listPosOrders()
        : await orderApi.listPortalOrders()
    orders.value = Array.isArray(res?.data) ? res.data : []
  } catch (e) {
    loadError.value = e?.message || 'Failed to load orders'
  } finally {
    loading.value = false
  }
}

async function changeStatus(order, status) {
  updatingId.value = order.id
  try {
    if (props.mode === 'pos') {
      await orderApi.updatePosOrderStatus(order.id, status)
    } else {
      await orderApi.updatePortalOrderStatus(order.id, status)
    }
    pushToast({
      title: t('portal.orders.statusUpdatedToast', { code: order.order_code }),
      type: 'success',
    })
    await loadOrders()
  } catch (e) {
    pushToast({ title: e?.message || 'Failed to update status', type: 'error' })
  } finally {
    updatingId.value = null
  }
}

onMounted(() => {
  loadOrders()
  timerId = setInterval(() => {
    nowMs.value = Date.now()
  }, 15000)
})

onBeforeUnmount(() => {
  if (timerId) clearInterval(timerId)
})
</script>

<template>
  <div class="orders-page">
    <PageHeader
      :title="mode === 'pos' ? t('portal.orders.posTitle') : t('portal.orders.portalTitle')"
      :subtitle="mode === 'pos' ? t('portal.orders.posSubtitle') : t('portal.orders.portalSubtitle')"
      :icon="ShoppingBag"
    >
      <template #actions>
        <VButton
          variant="tertiary"
          size="sm"
          :icon="RefreshCw"
          :loading="loading"
          :label="t('portal.orders.refreshBtn')"
          @click="loadOrders()"
        />
      </template>
    </PageHeader>

    <!-- Stat Cards -->
    <div class="fx-stat-grid">
      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--fox"><ShoppingBag :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('portal.orders.statTotal') }}</p>
          <div class="fx-stat-value">{{ stats.total }}</div>
        </div>
      </div>
      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--warning"><Clock :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('portal.orders.statPending') }}</p>
          <div class="fx-stat-value">{{ stats.pending }}</div>
        </div>
      </div>
      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--info"><Sparkles :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('portal.orders.statActive') }}</p>
          <div class="fx-stat-value">{{ stats.active }}</div>
        </div>
      </div>
      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--success"><CheckCircle2 :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('portal.orders.statCompleted') }}</p>
          <div class="fx-stat-value">{{ stats.completed }}</div>
        </div>
      </div>
    </div>

    <CCard padding="flush">
      <template #toolbar>
        <div class="fx-filter-bar">
          <div class="filter-search">
            <VInput
              v-model="searchQuery"
              size="sm"
              :prefix-icon="Search"
              :placeholder="t('portal.orders.searchPlaceholder')"
            />
          </div>
          <div class="filter-select">
            <VSelect v-model="statusFilter" size="sm" :options="statusOptions" />
          </div>
          <div class="filter-select">
            <VSelect v-model="typeFilter" size="sm" :options="typeOptions" />
          </div>
        </div>
      </template>

      <AsyncStateBlock
        v-if="loading || loadError || filteredOrders.length === 0"
        :loading="loading"
        :error="loadError"
        :empty="filteredOrders.length === 0"
        :empty-title="t('portal.orders.emptyTitle')"
        :empty-description="t('portal.orders.emptyDesc')"
        @retry="loadOrders()"
      />

      <div v-else class="table-wrap">
        <table class="data-table">
          <thead>
            <tr>
              <th>{{ t('portal.orders.colCode') }}</th>
              <th>{{ t('portal.orders.colTime') }}</th>
              <th>{{ t('portal.orders.colType') }}</th>
              <th>{{ t('portal.orders.colCustomer') }}</th>
              <th>{{ t('portal.orders.colItems') }}</th>
              <th>{{ t('portal.orders.colTotal') }}</th>
              <th>{{ t('portal.orders.colStatus') }}</th>
              <th class="text-right">{{ t('portal.orders.colActions') }}</th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="order in filteredOrders"
              :key="order.id"
              :class="{ 'is-urgent-row': waitBadge(order)?.urgent }"
            >
              <td>
                <div class="mono font-bold">{{ order.order_code }}</div>
                <div v-if="order.pickup_code" class="pickup-pill mono">
                  {{ t('portal.orders.pickupCodePrefix') }} {{ order.pickup_code }}
                </div>
              </td>
              <td>
                <div class="cust-name tabular">{{ formatDateTime(order.created_at) }}</div>
                <div v-if="waitBadge(order)" class="wait-pill-wrap">
                  <VStatus :tone="waitBadge(order).tone" size="xs" :dot="waitBadge(order).urgent">
                    {{ waitBadge(order).label }}
                  </VStatus>
                </div>
              </td>
              <td>
                <VStatus
                  :tone="order.fulfillment_type === 'DELIVERY' ? 'info' : 'orange'"
                  size="xs"
                >
                  {{
                    order.fulfillment_type === 'DELIVERY'
                      ? t('portal.orders.typeDelivery')
                      : t('portal.orders.typePickup')
                  }}
                </VStatus>
              </td>
              <td>
                <div class="cust-name">
                  {{ order.recipient_name || '-' }} {{ order.recipient_phone ? `• ${order.recipient_phone}` : '' }}
                </div>
                <div class="cust-sub">
                  {{
                    order.fulfillment_type === 'DELIVERY'
                      ? order.delivery_address
                      : `${t('portal.orders.slotPrefix')} ${order.pickup_time_slot || 'ASAP'}`
                  }}
                </div>
              </td>
              <td>
                <div class="items-summary">
                  {{ (order.items || []).map((i) => `${i.quantity}x ${i.sku_name}`).join(', ') }}
                </div>
                <span class="cust-sub tabular">
                  {{ t('portal.orders.itemsCount', { count: (order.items || []).length }) }}
                </span>
              </td>
              <td class="tabular font-bold">{{ formatCurrency(order.total_amount) }}</td>
              <td>
                <VStatus :tone="statusTone(order.status)" size="xs" dot>
                  {{ t(`app.order.status${order.status}`) }}
                </VStatus>
              </td>
              <td class="text-right">
                <div class="row-actions">
                  <VButton
                    variant="tertiary"
                    size="xs"
                    :icon="Eye"
                    :label="t('portal.orders.detailBtn')"
                    @click="detailOrder = order"
                  />
                  <VButton
                    v-if="nextActionFor(order)"
                    variant="primary"
                    size="xs"
                    :icon="CheckCircle2"
                    :loading="updatingId === order.id"
                    :label="nextActionFor(order).label"
                    @click="changeStatus(order, nextActionFor(order).status)"
                  />
                  <VButton
                    v-if="!['COMPLETED', 'CANCELLED'].includes(order.status)"
                    variant="danger"
                    size="xs"
                    :icon="XCircle"
                    :loading="updatingId === order.id"
                    :label="t('portal.orders.cancelBtn')"
                    @click="changeStatus(order, 'CANCELLED')"
                  />
                </div>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </CCard>

    <BaseModal
      :open="Boolean(detailOrder)"
      :title="detailOrder ? t('portal.orders.detailTitle', { code: detailOrder.order_code }) : ''"
      @close="detailOrder = null"
    >
      <div v-if="detailOrder" class="detail-body">
        <div class="detail-meta">
          <div><strong>{{ detailOrder.store_name }}</strong></div>
          <div class="cust-sub">{{ detailOrder.delivery_address || detailOrder.pickup_time_slot }}</div>
          <div v-if="detailOrder.note" class="cust-sub">
            {{ t('portal.orders.noteLabel') }} {{ detailOrder.note }}
          </div>
        </div>
        <div class="detail-items">
          <div v-for="item in detailOrder.items || []" :key="item.id" class="detail-item-row">
            <div class="detail-item-left">
              <img
                :src="resolveSkuImageUrl({ name: item.sku_name, image_url: item.image_url })"
                :alt="item.sku_name"
                class="detail-item-thumb"
              />
              <span>{{ item.quantity }}x {{ item.sku_name }} <em v-if="item.note">({{ item.note }})</em></span>
            </div>
            <strong class="tabular">{{ formatCurrency(item.line_total) }}</strong>
          </div>
        </div>
        <div class="detail-total">
          <strong>{{ t('portal.orders.colTotal') }}</strong>
          <strong class="tabular">{{ formatCurrency(detailOrder.total_amount) }}</strong>
        </div>
      </div>
    </BaseModal>
  </div>
</template>

<style scoped>
.orders-page {
  display: flex;
  flex-direction: column;
  gap: 1.1429rem;
}

.stats-row {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 0.8571rem;
}

.stat-lbl {
  font-size: var(--text-xs);
  color: var(--text-secondary);
  font-weight: 600;
}

.stat-val {
  font-size: var(--text-xl);
  font-weight: 800;
  color: var(--text-primary);
  margin-top: 0.2857rem;
}

.filter-search {
  flex: 1;
  min-width: 14rem;
}

.filter-select {
  width: 12rem;
}

.table-wrap {
  overflow-x: auto;
}

.is-urgent-row td {
  background: var(--rose-50);
}

.wait-pill-wrap {
  margin-top: 0.2143rem;
}

.items-summary {
  font-size: var(--text-xs);
  font-weight: 600;
  color: var(--text-primary);
  max-width: 15rem;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.pickup-pill {
  display: inline-block;
  margin-top: 0.2143rem;
  font-size: var(--text-xs);
  color: var(--primary-700);
  background: var(--primary-50);
  padding: 0.0714rem 0.4286rem;
  border-radius: var(--radius-sm);
}

.cust-name {
  font-weight: 600;
  color: var(--text-primary);
}

.cust-sub {
  font-size: var(--text-xs);
  color: var(--text-secondary);
}

.row-actions {
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
  justify-content: flex-end;
}

.detail-body {
  display: flex;
  flex-direction: column;
  gap: 0.8571rem;
}

.detail-items {
  display: flex;
  flex-direction: column;
  gap: 0.4286rem;
  padding: 0.7143rem 0;
  border-top: 0.0714rem dashed var(--border-color);
  border-bottom: 0.0714rem dashed var(--border-color);
}

.detail-item-row,
.detail-total {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: var(--text-base);
}

.detail-item-left {
  display: flex;
  align-items: center;
  gap: 0.5714rem;
}

.detail-item-thumb {
  width: 2.2857rem;
  height: 2.2857rem;
  border-radius: 0.4286rem;
  object-fit: cover;
  flex-shrink: 0;
}

@media (max-width: 64rem) {
  .stats-row {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>
