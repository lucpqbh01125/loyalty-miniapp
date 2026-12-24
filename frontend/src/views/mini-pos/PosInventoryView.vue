<script setup>
import { computed, reactive, ref, watch } from 'vue'
import {
  AlertTriangle,
  CheckCircle2,
  ClipboardList,
  Package,
  PackagePlus,
  RefreshCw,
  Search,
  ShieldCheck,
} from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BasePagination from '@/components/base/BasePagination.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import { CCard, VButton, VInput, VSelect, VStatus } from '@/components/ui'
import { posApi } from '@/api'
import { useI18n } from '@/i18n'
import { formatCurrency, formatDateTime, formatNumber } from '@/composables/useFormat'
import { bumpSyncTick, workspaceStore } from '@/stores/workspace.store'
import { pushNotification } from '@/stores/notification.store'
import { pushToast } from '@/stores/toast.store'

const { t } = useI18n()

const STOCK_FILTER_OPTIONS = computed(() => [
  { label: t('pos.inventory.filterAll'), value: 'ALL' },
  { label: t('pos.inventory.filterLow'), value: 'LOW' },
  { label: t('pos.inventory.filterOk'), value: 'OK' },
])

const skus = ref([])
const suppliers = ref([])
const receipts = ref([])
const loading = ref(false)
const loadError = ref('')
const submitting = ref(false)
const stockCardRef = ref(null)

const invTab = ref('skus')
const skuQuery = ref('')
const stockFilter = ref('ALL')
const skusPage = ref(1)
const receiptsPage = ref(1)
const PAGE_SIZE = 8

const stockForm = reactive({
  supplier_id: '',
  sku_id: '',
  quantity: 20,
  unit_cost_vnd: 80000,
  note: '',
})

const supplierOptions = computed(() =>
  suppliers.value.map((sup) => ({
    label: sup.name,
    sub: sup.code,
    value: sup.id,
  }))
)

const skuOptions = computed(() =>
  skus.value.map((s) => ({
    label: s.name,
    sub: t('pos.inventory.skuOptionSub', { code: s.sku_code, qty: s.stock_quantity }),
    value: s.id,
  }))
)

const invStats = computed(() => {
  let healthy = 0
  let warning = 0
  for (const s of skus.value) {
    if (s.stock_quantity <= 0 || s.is_low_stock) warning += 1
    else healthy += 1
  }
  return {
    totalSkus: skus.value.length,
    healthy,
    warning,
    totalReceipts: receipts.value.length,
  }
})

const hasSkuFilter = computed(() => Boolean(skuQuery.value.trim()) || stockFilter.value !== 'ALL')

function resetSkuFilter() {
  skuQuery.value = ''
  stockFilter.value = 'ALL'
}

async function loadAll() {
  if (!workspaceStore.activeTenantId) return
  loading.value = true
  loadError.value = ''
  try {
    const [catRes, supRes, recRes] = await Promise.all([
      posApi.getCatalog({ store_id: workspaceStore.activeStoreId || undefined }),
      posApi.getSuppliers(),
      posApi.getStockInReceipts(),
    ])
    skus.value = Array.isArray(catRes.data?.items) ? catRes.data.items : []
    suppliers.value = Array.isArray(supRes.data) ? supRes.data : []
    receipts.value = Array.isArray(recRes.data) ? recRes.data : []

    if (!stockForm.supplier_id && suppliers.value[0]) {
      stockForm.supplier_id = suppliers.value[0].id
    }
    if (!stockForm.sku_id && skus.value[0]) {
      stockForm.sku_id = skus.value[0].id
      stockForm.unit_cost_vnd = skus.value[0].cost_price_vnd || 50000
    }
  } catch (err) {
    loadError.value = err.message || t('pos.inventory.loadFailed')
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
    loadAll()
  },
  { immediate: true }
)

const filteredSkus = computed(() => {
  const q = skuQuery.value.trim().toLowerCase()
  return skus.value.filter((s) => {
    const matchStock =
      stockFilter.value === 'ALL' ||
      (stockFilter.value === 'LOW' && (s.stock_quantity <= 0 || s.is_low_stock)) ||
      (stockFilter.value === 'OK' && s.stock_quantity > 0 && !s.is_low_stock)
    const matchQ =
      !q ||
      s.name.toLowerCase().includes(q) ||
      s.sku_code.toLowerCase().includes(q) ||
      (s.category || '').toLowerCase().includes(q)
    return matchStock && matchQ
  })
})

const skuSuggestions = computed(() => {
  const q = skuQuery.value.trim().toLowerCase()
  if (!q) return []
  return filteredSkus.value.slice(0, 7).map((s) => ({
    key: s.id,
    label: s.name,
    sub: `${s.sku_code} · ${s.category}`,
    meta: t('pos.inventory.stockSuggestMeta', { qty: s.stock_quantity }),
    value: s.name,
  }))
})

watch([skuQuery, stockFilter], () => {
  skusPage.value = 1
})

const pagedSkus = computed(() => {
  const start = (skusPage.value - 1) * PAGE_SIZE
  return filteredSkus.value.slice(start, start + PAGE_SIZE)
})

const pagedReceipts = computed(() => {
  const start = (receiptsPage.value - 1) * PAGE_SIZE
  return receipts.value.slice(start, start + PAGE_SIZE)
})

async function submitStockIn() {
  if (!stockForm.supplier_id || !stockForm.sku_id) return
  submitting.value = true
  try {
    await posApi.createStockIn({
      store_id: workspaceStore.activeStoreId || undefined,
      supplier_id: stockForm.supplier_id,
      sku_id: stockForm.sku_id,
      quantity: Number(stockForm.quantity),
      unit_cost_vnd: Number(stockForm.unit_cost_vnd),
      note: stockForm.note.trim() || t('pos.inventory.defaultNote'),
    })
    const skuObj = skus.value.find((s) => s.id === stockForm.sku_id)
    pushToast({
      title: t('notification.templates.stockInCreatedTitle'),
      message: t('pos.inventory.stockInSuccessMsg', { qty: Number(stockForm.quantity) }),
      type: 'success',
    })
    pushNotification({
      type: 'inventory_updated',
      category: 'transaction',
      tone: 'success',
      titleKey: 'notification.templates.stockInCreatedTitle',
      messageKey: 'notification.templates.stockInCreatedMsg',
      params: { qty: Number(stockForm.quantity), sku: skuObj?.name || 'SKU' },
      area: 'pos',
      section: 'inventory',
      refCode: skuObj?.sku_code || 'STOCK',
    })
    await loadAll()
    bumpSyncTick()
  } catch (err) {
    pushToast({
      title: t('pos.inventory.stockInFailedTitle'),
      message: err.message,
      type: 'error',
    })
  } finally {
    submitting.value = false
  }
}

function prefillRestock(sku) {
  stockForm.sku_id = sku.id
  stockForm.unit_cost_vnd = Number(sku.cost_price_vnd || 0)
  stockForm.quantity = Math.max(10, Number(sku.low_stock_threshold || 10) * 2)
  stockForm.note = t('pos.inventory.restockNote', { code: sku.sku_code })
  stockCardRef.value?.$el?.scrollIntoView?.({ behavior: 'smooth', block: 'center' })
}
</script>

<template>
  <div class="page-stack">
    <PageHeader :title="t('pos.inventoryTitle')">
      <template #badge>
        <VStatus tone="info" size="xs">
          <ShieldCheck :size="12" /> {{ t('pos.adminManagedCatalog') }}
        </VStatus>
      </template>
      <template #actions>
        <VButton
          variant="tertiary"
          size="sm"
          :icon="RefreshCw"
          :loading="loading"
          :label="t('common.refresh')"
          @click="loadAll()"
        />
      </template>
    </PageHeader>

    <div class="fx-stat-grid">
      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--info"><Package :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('pos.inventory.statTotalSkus') }}</p>
          <div class="fx-stat-value">{{ formatNumber(invStats.totalSkus) }}</div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--success"><CheckCircle2 :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('pos.inventory.statHealthy') }}</p>
          <div class="fx-stat-value">{{ formatNumber(invStats.healthy) }}</div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--warning"><AlertTriangle :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('pos.inventory.statLowOut') }}</p>
          <div class="fx-stat-value">{{ formatNumber(invStats.warning) }}</div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--fox"><ClipboardList :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('pos.inventory.statReceipts') }}</p>
          <div class="fx-stat-value">{{ formatNumber(invStats.totalReceipts) }}</div>
          <div class="fx-stat-sub">
            {{ t('pos.inventory.suppliersSub', { count: suppliers.length }) }}
          </div>
        </div>
      </div>
    </div>

    <!-- Tabbed Inventory Data (Primary for Counter Staff) -->
    <CCard padding="flush">
      <template #toolbar>
        <div class="inv-tabs">
          <VButton variant="select" size="sm" :active="invTab === 'skus'" @click="invTab = 'skus'">
            {{ t('pos.inventory.tabSkuStock', { count: skus.length }) }}
          </VButton>
          <VButton
            variant="select"
            size="sm"
            :active="invTab === 'receipts'"
            @click="invTab = 'receipts'"
          >
            {{ t('pos.inventory.tabReceipts', { count: receipts.length }) }}
          </VButton>
        </div>

        <template v-if="invTab === 'skus'">
          <div class="search-col">
            <VInput
              v-model="skuQuery"
              :prefix-icon="Search"
              clearable
              :suggestions="skuSuggestions"
              :placeholder="t('pos.skuFilterPlaceholder')"
            />
          </div>

          <div class="stock-col">
            <VSelect v-model="stockFilter" :options="STOCK_FILTER_OPTIONS" />
          </div>

          <VButton
            v-if="hasSkuFilter"
            variant="ghost"
            size="sm"
            :label="t('common.resetFilter')"
            @click="resetSkuFilter()"
          />

          <span class="fx-filter-count">
            {{ t('pos.itemsCountUnit', { count: filteredSkus.length }) }}
          </span>
        </template>
      </template>

      <template v-if="invTab === 'skus'">
        <AsyncStateBlock
          v-if="loading || loadError || filteredSkus.length === 0"
          :loading="loading"
          :error="loadError"
          :empty="filteredSkus.length === 0"
          :loading-text="t('pos.inventory.loadingInventory')"
          :empty-title="t('pos.inventory.emptySkus')"
          @retry="loadAll()"
        />

        <template v-else>
          <div class="data-table-wrap">
            <table class="data-table">
              <thead>
                <tr>
                  <th class="col-idx">#</th>
                  <th>{{ t('pos.inventory.colSkuCode') }}</th>
                  <th>{{ t('pos.inventory.colProduct') }}</th>
                  <th>{{ t('pos.inventory.colCategory') }}</th>
                  <th class="col-right">{{ t('pos.inventory.colSalePrice') }}</th>
                  <th class="col-right">{{ t('pos.inventory.colStock') }}</th>
                  <th>{{ t('common.status') }}</th>
                  <th class="col-right">{{ t('common.actions') }}</th>
                </tr>
              </thead>
              <tbody>
                <tr v-for="(s, idx) in pagedSkus" :key="s.id">
                  <td class="col-idx">{{ (skusPage - 1) * PAGE_SIZE + idx + 1 }}</td>
                  <td class="mono cell-primary text-indigo">{{ s.sku_code }}</td>
                  <td class="cell-primary">{{ s.name }}</td>
                  <td>
                    <VStatus tone="neutral" size="xs">{{ s.category }}</VStatus>
                  </td>
                  <td class="mono col-right">{{ formatCurrency(s.sale_price_vnd) }}</td>
                  <td class="mono col-right cell-primary">{{ s.stock_quantity }}</td>
                  <td>
                    <VStatus
                      :tone="
                        s.stock_quantity <= 0 ? 'danger' : s.is_low_stock ? 'warning' : 'success'
                      "
                      size="xs"
                      dot
                    >
                      {{
                        s.stock_quantity <= 0
                          ? t('pos.inventory.statusOut')
                          : s.is_low_stock
                            ? t('pos.inventory.statusLow')
                            : t('pos.inventory.statusOk')
                      }}
                    </VStatus>
                  </td>
                  <td class="col-right">
                    <VButton
                      :variant="s.stock_quantity <= 0 || s.is_low_stock ? 'secondary' : 'tertiary'"
                      size="xs"
                      :icon="PackagePlus"
                      :label="t('pos.restockAction')"
                      @click="prefillRestock(s)"
                    />
                  </td>
                </tr>
              </tbody>
            </table>
          </div>

          <BasePagination
            :page="skusPage"
            :total-items="filteredSkus.length"
            :page-size="PAGE_SIZE"
            @update:page="skusPage = $event"
          />
        </template>
      </template>

      <template v-else>
        <AsyncStateBlock
          v-if="loading || loadError || receipts.length === 0"
          :loading="loading"
          :error="loadError"
          :empty="receipts.length === 0"
          :loading-text="t('pos.inventory.loadingReceipts')"
          :empty-title="t('pos.inventory.emptyReceipts')"
          @retry="loadAll()"
        />

        <template v-else>
          <div class="data-table-wrap">
            <table class="data-table">
              <thead>
                <tr>
                  <th class="col-idx">#</th>
                  <th>{{ t('common.time') }}</th>
                  <th>{{ t('pos.inventory.colSupplier') }}</th>
                  <th>{{ t('pos.inventory.colProduct') }}</th>
                  <th class="col-right">{{ t('pos.inventory.colQty') }}</th>
                  <th class="col-right">{{ t('pos.inventory.colUnitPrice') }}</th>
                  <th class="col-right">{{ t('pos.inventory.colTotalPrice') }}</th>
                </tr>
              </thead>
              <tbody>
                <tr v-for="(r, idx) in pagedReceipts" :key="r.id">
                  <td class="col-idx">{{ (receiptsPage - 1) * PAGE_SIZE + idx + 1 }}</td>
                  <td class="mono time-cell">{{ formatDateTime(r.created_at) }}</td>
                  <td>{{ r.supplier_name }}</td>
                  <td>
                    <span class="cell-primary">{{ r.sku_name }}</span>
                    <span class="mono muted"> ({{ r.sku_code }})</span>
                  </td>
                  <td class="mono col-right text-emerald cell-primary">+{{ r.quantity }}</td>
                  <td class="mono col-right">{{ formatCurrency(r.unit_cost_vnd) }}</td>
                  <td class="mono col-right cell-primary">
                    {{ formatCurrency(r.total_cost_vnd) }}
                  </td>
                </tr>
              </tbody>
            </table>
          </div>

          <BasePagination
            :page="receiptsPage"
            :total-items="receipts.length"
            :page-size="PAGE_SIZE"
            @update:page="receiptsPage = $event"
          />
        </template>
      </template>
    </CCard>

    <!-- Quick Stock-In -->
    <CCard
      ref="stockCardRef"
      :title="t('pos.inventory.quickStockInTitle')"
      :icon="PackagePlus"
      tone="success"
    >
      <div class="form-grid-auto">
        <div>
          <label class="field-label">{{ t('pos.inventory.supplierLabel') }}</label>
          <VSelect v-model="stockForm.supplier_id" :options="supplierOptions" searchable />
        </div>
        <div>
          <label class="field-label">{{ t('pos.inventory.productSkuLabel') }}</label>
          <VSelect v-model="stockForm.sku_id" :options="skuOptions" searchable />
        </div>
        <div>
          <label class="field-label">{{ t('pos.inventory.quantityLabel') }}</label>
          <VInput v-model="stockForm.quantity" type="number" :min="1" mono />
        </div>
        <div>
          <label class="field-label">{{ t('pos.inventory.unitCostLabel') }}</label>
          <VInput v-model="stockForm.unit_cost_vnd" type="number" :min="0" :step="5000" mono />
        </div>
      </div>

      <div class="stock-foot">
        <div class="stock-total">
          <span class="muted">{{ t('pos.inventory.totalValueLabel') }}</span>
          <strong class="mono text-indigo">
            {{
              formatCurrency(
                (Number(stockForm.quantity) || 0) * (Number(stockForm.unit_cost_vnd) || 0)
              )
            }}
          </strong>
        </div>
        <VButton
          variant="primary"
          size="sm"
          uppercase
          :icon="PackagePlus"
          :loading="submitting"
          :label="t('pos.stockInBtn')"
          @click="submitStockIn()"
        />
      </div>
    </CCard>
  </div>
</template>

<style scoped>
.inv-tabs {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
}

.search-col {
  flex: 1;
  min-width: 15rem;
  max-width: 22.8571rem;
}

.stock-col {
  width: 12.5rem;
}

.stock-foot {
  margin-top: 1rem;
  padding-top: 1rem;
  border-top: 0.1429rem solid var(--border-subtle);
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 0.7143rem;
}

.stock-total {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
  font-size: 0.9286rem;
  padding: 0.4286rem 0.8571rem;
  border-radius: 0.7143rem;
  background: var(--bg-subtle);
}

.time-cell {
  font-size: 0.8571rem;
  white-space: nowrap;
}

@media (max-width: 40rem) {
  .search-col,
  .stock-col {
    width: 100%;
    max-width: 100%;
  }
}
</style>
