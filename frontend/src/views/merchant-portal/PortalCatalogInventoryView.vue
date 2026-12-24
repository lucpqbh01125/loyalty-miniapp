<script setup>
import { computed, reactive, ref, watch } from 'vue'
import {
  AlertTriangle,
  ClipboardCheck,
  Package,
  PackagePlus,
  Pencil,
  Plus,
  Power,
  RefreshCw,
  Search,
  Store,
  Truck,
  Wallet,
} from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BaseModal from '@/components/base/BaseModal.vue'
import BasePagination from '@/components/base/BasePagination.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import { CCard, VButton, VInput, VSelect, VStatus, VTextarea } from '@/components/ui'
import { portalApi } from '@/api'
import { useI18n } from '@/i18n'
import { formatCurrency, formatDateTime, formatNumber } from '@/composables/useFormat'
import {
  PRODUCT_IMAGE_PRESETS,
  resolveSkuImageUrl,
  toPublicAssetUrl,
} from '@/utils/productMedia'
import { activeStores, bumpSyncTick, workspaceStore } from '@/stores/workspace.store'
import { pushNotification } from '@/stores/notification.store'
import { pushToast } from '@/stores/toast.store'

const { t } = useI18n()

const activeFilterOptions = computed(() => [
  { label: t('portal.catalog.filterAllStatus'), value: 'ALL' },
  { label: t('portal.catalog.filterActive'), value: 'ACTIVE' },
  { label: t('portal.catalog.filterPaused'), value: 'PAUSED' },
  { label: t('portal.catalog.filterLow'), value: 'LOW' },
])

const selectedStoreId = ref('')
const activeTab = ref('skus')
const skus = ref([])
const suppliers = ref([])
const receipts = ref([])
const loading = ref(false)
const loadError = ref('')
const submitting = ref(false)
let loadReqId = 0

const skuQuery = ref('')
const statusFilter = ref('ALL')
const skusPage = ref(1)
const receiptsPage = ref(1)
const PAGE_SIZE = 8

// SKU Create / Edit Modal
const showSkuModal = ref(false)
const editingSkuId = ref(null)
const skuForm = reactive({
  sku_code: '',
  barcode: '',
  name: '',
  category: '',
  description: '',
  image_url: '',
  sale_price_vnd: 45000,
  cost_price_vnd: 18000,
  unit: '',
  bonus_points: 0,
  low_stock_threshold: 10,
  initial_quantity: 20,
  is_active: true,
})

// Stock Audit / Adjust Modal
const adjustTarget = ref(null)
const adjustForm = reactive({
  new_quantity: 0,
  low_stock_threshold: 10,
  reason: '',
})

// Supplier Create / Edit Modal
const showSupModal = ref(false)
const editingSupId = ref(null)
const supForm = reactive({
  code: '',
  name: '',
  phone: '',
  address: '',
})

// Admin Stock-In Form
const stockInForm = reactive({
  supplier_id: '',
  sku_id: '',
  quantity: 20,
  unit_cost_vnd: 50000,
  note: '',
})

const storeOptions = computed(() =>
  activeStores.value.map((s) => ({
    label: s.name,
    sub: s.code,
    value: s.id,
  }))
)

const supplierOptions = computed(() =>
  suppliers.value.map((s) => ({
    label: s.name,
    sub: s.code,
    value: s.id,
  }))
)

const skuSelectOptions = computed(() =>
  skus.value.map((s) => ({
    label: s.name,
    sub: t('portal.catalog.stockSub', { code: s.sku_code, qty: s.stock_quantity }),
    value: s.id,
  }))
)

const catalogStats = computed(() => {
  let activeCount = 0
  let lowCount = 0
  let stockValueVnd = 0
  for (const s of skus.value) {
    if (s.is_active) activeCount += 1
    if (s.is_active && (s.stock_quantity <= 0 || s.is_low_stock)) lowCount += 1
    stockValueVnd += Number(s.stock_quantity || 0) * Number(s.cost_price_vnd || 0)
  }
  return {
    totalSkus: skus.value.length,
    activeCount,
    lowCount,
    stockValueVnd,
    totalSuppliers: suppliers.value.length,
  }
})

function marginPercent(sku) {
  const sale = Number(sku.sale_price_vnd || 0)
  const cost = Number(sku.cost_price_vnd || 0)
  if (sale <= 0) return 0
  return Math.round(((sale - cost) / sale) * 100)
}

async function loadAll() {
  if (!workspaceStore.activeTenantId) return
  if (!selectedStoreId.value || !activeStores.value.some((s) => s.id === selectedStoreId.value)) {
    selectedStoreId.value = workspaceStore.activeStoreId || activeStores.value[0]?.id || ''
  }
  const reqId = ++loadReqId
  loading.value = true
  loadError.value = ''
  try {
    const [skuRes, supRes, recRes] = await Promise.all([
      portalApi.getSkus({ store_id: selectedStoreId.value || undefined }),
      portalApi.getSuppliers(),
      portalApi.getStockInReceipts(),
    ])
    if (reqId !== loadReqId) return
    skus.value = Array.isArray(skuRes.data?.items) ? skuRes.data.items : []
    suppliers.value = Array.isArray(supRes.data) ? supRes.data : []
    receipts.value = Array.isArray(recRes.data) ? recRes.data : []
    if (skuRes.data?.store_id && !selectedStoreId.value) {
      selectedStoreId.value = skuRes.data.store_id
    }
    if (!stockInForm.supplier_id && suppliers.value[0]) {
      stockInForm.supplier_id = suppliers.value[0].id
    }
    if (!stockInForm.sku_id && skus.value[0]) {
      stockInForm.sku_id = skus.value[0].id
      stockInForm.unit_cost_vnd = skus.value[0].cost_price_vnd || 30000
    }
  } catch (err) {
    if (reqId !== loadReqId) return
    loadError.value = err.message || t('portal.catalog.loadFailed')
  } finally {
    if (reqId === loadReqId) {
      loading.value = false
    }
  }
}

watch(
  [() => workspaceStore.activeTenantId, () => workspaceStore.syncTick, selectedStoreId],
  () => {
    loadAll()
  },
  { immediate: true }
)

const filteredSkus = computed(() => {
  const q = skuQuery.value.trim().toLowerCase()
  return skus.value.filter((s) => {
    const matchStatus =
      statusFilter.value === 'ALL' ||
      (statusFilter.value === 'ACTIVE' && s.is_active) ||
      (statusFilter.value === 'PAUSED' && !s.is_active) ||
      (statusFilter.value === 'LOW' && (s.stock_quantity <= 0 || s.is_low_stock))
    const matchQ =
      !q ||
      s.name.toLowerCase().includes(q) ||
      s.sku_code.toLowerCase().includes(q) ||
      (s.category || '').toLowerCase().includes(q) ||
      (s.barcode || '').toLowerCase().includes(q)
    return matchStatus && matchQ
  })
})

const skuSuggestions = computed(() => {
  const q = skuQuery.value.trim().toLowerCase()
  if (!q) return []
  return filteredSkus.value.slice(0, 7).map((s) => ({
    key: s.id,
    label: s.name,
    sub: `${s.sku_code} · ${s.category}`,
    meta: formatCurrency(s.sale_price_vnd),
    value: s.name,
  }))
})

watch([skuQuery, statusFilter], () => {
  skusPage.value = 1
})

watch(
  () => filteredSkus.value.length,
  (len) => {
    const maxPage = Math.max(1, Math.ceil(len / PAGE_SIZE))
    if (skusPage.value > maxPage) {
      skusPage.value = maxPage
    }
  }
)

const pagedSkus = computed(() => {
  const start = (skusPage.value - 1) * PAGE_SIZE
  return filteredSkus.value.slice(start, start + PAGE_SIZE)
})

const pagedReceipts = computed(() => {
  const start = (receiptsPage.value - 1) * PAGE_SIZE
  return receipts.value.slice(start, start + PAGE_SIZE)
})

function openCreateSku() {
  editingSkuId.value = null
  skuForm.sku_code = ''
  skuForm.barcode = ''
  skuForm.name = ''
  skuForm.category = skus.value[0]?.category || t('portal.catalog.defaultCategory')
  skuForm.description = ''
  skuForm.image_url = ''
  skuForm.sale_price_vnd = 45000
  skuForm.cost_price_vnd = 18000
  skuForm.unit = t('portal.catalog.defaultUnit')
  skuForm.bonus_points = 0
  skuForm.low_stock_threshold = 10
  skuForm.initial_quantity = 20
  skuForm.is_active = true
  showSkuModal.value = true
}

function openEditSku(sku) {
  editingSkuId.value = sku.id
  skuForm.sku_code = sku.sku_code
  skuForm.barcode = sku.barcode || ''
  skuForm.name = sku.name
  skuForm.category = sku.category
  skuForm.description = sku.description || ''
  skuForm.image_url = sku.image_url || ''
  skuForm.sale_price_vnd = Number(sku.sale_price_vnd || 0)
  skuForm.cost_price_vnd = Number(sku.cost_price_vnd || 0)
  skuForm.unit = sku.unit || t('portal.catalog.defaultUnit')
  skuForm.bonus_points = Number(sku.bonus_points || 0)
  skuForm.low_stock_threshold = Number(sku.low_stock_threshold ?? 10)
  skuForm.initial_quantity = Number(sku.stock_quantity || 0)
  skuForm.is_active = Boolean(sku.is_active)
  showSkuModal.value = true
}

function autoCode(prefix) {
  return `${prefix}-${Math.floor(1000 + Math.random() * 9000)}`
}

async function submitSku() {
  if (submitting.value) return
  submitting.value = true
  try {
    const skuCode = editingSkuId.value ? skuForm.sku_code : skuForm.sku_code.trim() || autoCode('SP')
    const payload = {
      sku_code: skuCode,
      barcode: skuForm.barcode,
      name: skuForm.name,
      category: skuForm.category || t('portal.catalog.defaultCategory'),
      description: skuForm.description.trim(),
      image_url: skuForm.image_url.trim(),
      sale_price_vnd: Number(skuForm.sale_price_vnd) || 0,
      cost_price_vnd: Number(skuForm.cost_price_vnd) || 0,
      unit: skuForm.unit || t('portal.catalog.defaultUnit'),
      bonus_points: Math.max(0, Number(skuForm.bonus_points) || 0),
      low_stock_threshold: Number(skuForm.low_stock_threshold) || 0,
      initial_quantity: Number(skuForm.initial_quantity) || 0,
      is_active: skuForm.is_active,
      store_id: selectedStoreId.value || undefined,
    }
    if (editingSkuId.value) {
      await portalApi.updateSku(editingSkuId.value, payload)
      pushToast({
        title: t('portal.catalog.skuUpdatedTitle'),
        message: skuForm.name,
        type: 'success',
      })
    } else {
      await portalApi.createSku(payload)
      pushToast({
        title: t('portal.catalog.skuCreatedTitle'),
        message: skuForm.name,
        type: 'success',
      })
    }
    showSkuModal.value = false
    await loadAll()
    bumpSyncTick()
  } catch (err) {
    pushToast({ title: t('portal.catalog.skuSaveFailed'), message: err.message, type: 'error' })
  } finally {
    submitting.value = false
  }
}

async function toggleSkuStatus(sku) {
  try {
    await portalApi.toggleSku(sku.id)
    pushToast({
      title: sku.is_active
        ? t('portal.catalog.skuPausedTitle')
        : t('portal.catalog.skuEnabledTitle'),
      message: sku.name,
      type: 'info',
    })
    await loadAll()
    bumpSyncTick()
  } catch (err) {
    pushToast({ title: t('common.updateFailed'), message: err.message, type: 'error' })
  }
}

function openAdjustStock(sku) {
  adjustTarget.value = sku
  adjustForm.new_quantity = Number(sku.stock_quantity || 0)
  adjustForm.low_stock_threshold = Number(sku.low_stock_threshold ?? 10)
  adjustForm.reason = t('portal.catalog.defaultAuditReason')
}

async function submitAdjustStock() {
  if (!adjustTarget.value || submitting.value) return
  submitting.value = true
  try {
    const oldQty = Number(adjustTarget.value.stock_quantity || 0)
    const nextQty = Number(adjustForm.new_quantity || 0)
    await portalApi.adjustInventory({
      store_id: selectedStoreId.value || undefined,
      sku_id: adjustTarget.value.id,
      new_quantity: nextQty,
      low_stock_threshold: Number(adjustForm.low_stock_threshold ?? 10),
      reason: adjustForm.reason || t('portal.catalog.defaultAuditReason'),
    })
    pushToast({
      title: t('notification.templates.inventoryAdjustedTitle'),
      message: t('portal.catalog.adjustSuccessMsg', { oldQty, newQty: nextQty }),
      type: 'success',
    })
    pushNotification({
      type: 'inventory_updated',
      category: 'system',
      tone: 'info',
      titleKey: 'notification.templates.inventoryAdjustedTitle',
      messageKey: 'notification.templates.inventoryAdjustedMsg',
      params: { sku: adjustTarget.value.name, oldQty, newQty: nextQty },
      area: 'portal',
      section: 'catalog_inventory',
      refCode: adjustTarget.value.sku_code,
    })
    adjustTarget.value = null
    await loadAll()
    bumpSyncTick()
  } catch (err) {
    pushToast({
      title: t('portal.catalog.adjustFailedTitle'),
      message: err.message,
      type: 'error',
    })
  } finally {
    submitting.value = false
  }
}

function openCreateSup() {
  editingSupId.value = null
  supForm.code = ''
  supForm.name = ''
  supForm.phone = ''
  supForm.address = ''
  showSupModal.value = true
}

function openEditSup(sup) {
  editingSupId.value = sup.id
  supForm.code = sup.code
  supForm.name = sup.name
  supForm.phone = sup.phone || ''
  supForm.address = sup.address || ''
  showSupModal.value = true
}

async function submitSupplier() {
  if (submitting.value) return
  submitting.value = true
  try {
    if (editingSupId.value) {
      await portalApi.updateSupplier(editingSupId.value, { ...supForm })
      pushToast({
        title: t('portal.catalog.supUpdatedTitle'),
        message: supForm.name,
        type: 'success',
      })
    } else {
      await portalApi.createSupplier({
        ...supForm,
        code: supForm.code.trim() || autoCode('NCC'),
      })
      pushToast({
        title: t('portal.catalog.supCreatedTitle'),
        message: supForm.name,
        type: 'success',
      })
    }
    showSupModal.value = false
    await loadAll()
    bumpSyncTick()
  } catch (err) {
    pushToast({ title: t('portal.catalog.supSaveFailed'), message: err.message, type: 'error' })
  } finally {
    submitting.value = false
  }
}

async function submitAdminStockIn() {
  if (!stockInForm.supplier_id || !stockInForm.sku_id || submitting.value) return
  submitting.value = true
  try {
    const qty = Number(stockInForm.quantity)
    await portalApi.createStockIn({
      store_id: selectedStoreId.value || undefined,
      supplier_id: stockInForm.supplier_id,
      sku_id: stockInForm.sku_id,
      quantity: qty,
      unit_cost_vnd: Number(stockInForm.unit_cost_vnd),
      note: stockInForm.note || t('portal.catalog.defaultStockInNote'),
    })
    pushToast({
      title: t('notification.templates.stockInCreatedTitle'),
      message: t('portal.catalog.stockInSuccessMsg', { qty }),
      type: 'success',
    })
    await loadAll()
    bumpSyncTick()
  } catch (err) {
    pushToast({
      title: t('portal.catalog.stockInFailedTitle'),
      message: err.message,
      type: 'error',
    })
  } finally {
    submitting.value = false
  }
}
</script>

<template>
  <div class="page-stack">
    <PageHeader :title="t('portal.catalogTitle')">
      <template #actions>
        <div class="branch-pick">
          <VSelect
            v-model="selectedStoreId"
            size="sm"
            :prefix-icon="Store"
            :options="storeOptions"
            :placeholder="t('layout.branchPlaceholder')"
          />
        </div>
        <VButton
          variant="secondary"
          size="sm"
          :icon="Truck"
          :label="t('portal.addSupplierBtn')"
          @click="openCreateSup()"
        />
        <VButton
          variant="primary"
          size="sm"
          uppercase
          :icon="Plus"
          :label="t('portal.addSkuBtn')"
          @click="openCreateSku()"
        />
      </template>
    </PageHeader>

    <div class="fx-stat-grid">
      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--info"><Package :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('portal.catalog.statCatalogSku') }}</p>
          <div class="fx-stat-value">{{ formatNumber(catalogStats.totalSkus) }}</div>
          <div class="fx-stat-sub">
            {{ t('portal.catalog.statActiveSub', { count: catalogStats.activeCount }) }}
          </div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span
          class="fx-stat-icon"
          :class="catalogStats.lowCount > 0 ? 'tone--warning' : 'tone--success'"
        >
          <AlertTriangle :size="19" />
        </span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('portal.catalog.statLowOut') }}</p>
          <div class="fx-stat-value">{{ formatNumber(catalogStats.lowCount) }}</div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--success"><Wallet :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('portal.catalog.statStockValue') }}</p>
          <div class="fx-stat-value">{{ formatCurrency(catalogStats.stockValueVnd) }}</div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--fox"><Truck :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('portal.catalog.statSuppliers') }}</p>
          <div class="fx-stat-value">{{ formatNumber(catalogStats.totalSuppliers) }}</div>
          <div class="fx-stat-sub">
            {{ t('portal.catalog.statReceiptsSub', { count: receipts.length }) }}
          </div>
        </div>
      </div>
    </div>

    <CCard padding="flush">
      <template #toolbar>
        <div class="tab-group">
          <VButton
            variant="select"
            size="sm"
            :active="activeTab === 'skus'"
            @click="activeTab = 'skus'"
          >
            {{ t('portal.catalog.tabSkus', { count: skus.length }) }}
          </VButton>
          <VButton
            variant="select"
            size="sm"
            :active="activeTab === 'suppliers'"
            @click="activeTab = 'suppliers'"
          >
            {{ t('portal.catalog.tabSuppliers', { count: suppliers.length }) }}
          </VButton>
          <VButton
            variant="select"
            size="sm"
            :active="activeTab === 'stockin'"
            @click="activeTab = 'stockin'"
          >
            {{ t('portal.catalog.tabStockIn', { count: receipts.length }) }}
          </VButton>
        </div>

        <template v-if="activeTab === 'skus'">
          <div class="search-col">
            <VInput
              v-model="skuQuery"
              :prefix-icon="Search"
              clearable
              :suggestions="skuSuggestions"
              :placeholder="t('portal.catalog.skuSearchPlaceholder')"
            />
          </div>
          <div class="status-col">
            <VSelect v-model="statusFilter" :options="activeFilterOptions" />
          </div>
          <VButton
            variant="tertiary"
            size="md"
            icon-only
            :icon="RefreshCw"
            :aria-label="t('common.refresh')"
            @click="loadAll()"
          />
        </template>
      </template>

      <!-- Tab 1: Master SKUs & Branch Stock -->
      <template v-if="activeTab === 'skus'">
        <AsyncStateBlock
          v-if="loading || loadError || filteredSkus.length === 0"
          :loading="loading"
          :error="loadError"
          :empty="filteredSkus.length === 0"
          :loading-text="t('portal.catalog.loadingCatalog')"
          :empty-title="t('portal.catalog.emptySkus')"
          @retry="loadAll()"
        />

        <template v-else>
          <div class="data-table-wrap">
            <table class="data-table">
              <thead>
                <tr>
                  <th class="col-idx">#</th>
                  <th>{{ t('portal.catalog.colCodeBarcode') }}</th>
                  <th>{{ t('portal.catalog.colProduct') }}</th>
                  <th class="col-right">{{ t('portal.catalog.colCostPrice') }}</th>
                  <th class="col-right">{{ t('portal.catalog.colSaleMargin') }}</th>
                  <th class="col-right">{{ t('portal.catalog.colBranchChainStock') }}</th>
                  <th>{{ t('common.status') }}</th>
                  <th class="col-right">{{ t('common.actions') }}</th>
                </tr>
              </thead>
              <tbody>
                <tr v-for="(s, idx) in pagedSkus" :key="s.id">
                  <td class="col-idx">{{ (skusPage - 1) * PAGE_SIZE + idx + 1 }}</td>
                  <td>
                    <div class="mono cell-primary text-indigo">{{ s.sku_code }}</div>
                    <div v-if="s.barcode" class="mono cell-sub">{{ s.barcode }}</div>
                  </td>
                  <td>
                    <div class="sku-prod-cell">
                      <img
                        :src="resolveSkuImageUrl(s)"
                        :alt="s.name"
                        class="sku-table-thumb"
                        loading="lazy"
                      />
                      <div class="sku-prod-copy">
                        <div class="cell-primary">{{ s.name }}</div>
                        <div v-if="s.description" class="sku-desc-line">{{ s.description }}</div>
                        <div class="cell-sub">
                          {{ s.category }} · {{ s.unit }}
                          <span v-if="s.bonus_points > 0" class="text-indigo mono">
                            · {{ t('portal.catalog.bonusPerUnit', { points: s.bonus_points }) }}
                          </span>
                        </div>
                      </div>
                    </div>
                  </td>
                  <td class="mono col-right muted">{{ formatCurrency(s.cost_price_vnd) }}</td>
                  <td class="col-right">
                    <div class="mono cell-primary">{{ formatCurrency(s.sale_price_vnd) }}</div>
                    <div class="cell-sub text-emerald">
                      {{ t('portal.catalog.marginLabel', { pct: marginPercent(s) }) }}
                    </div>
                  </td>
                  <td class="col-right">
                    <div class="mono cell-primary">
                      {{ s.stock_quantity }}
                      <span class="muted">/ {{ s.chain_stock_quantity }}</span>
                    </div>
                    <div class="cell-sub">
                      {{ t('portal.catalog.thresholdLabel', { threshold: s.low_stock_threshold }) }}
                    </div>
                  </td>
                  <td>
                    <VStatus :tone="s.is_active ? 'success' : 'neutral'" size="xs" dot>
                      {{
                        s.is_active
                          ? t('portal.catalog.sellingStatus')
                          : t('portal.catalog.pausedStatus')
                      }}
                    </VStatus>
                  </td>
                  <td class="col-right">
                    <div class="action-row justify-end">
                      <VButton
                        variant="secondary"
                        size="xs"
                        :icon="ClipboardCheck"
                        :label="t('portal.adjustStockBtn')"
                        @click="openAdjustStock(s)"
                      />
                      <VButton
                        variant="tertiary"
                        size="xs"
                        icon-only
                        :icon="Pencil"
                        :aria-label="t('portal.catalog.editSkuAria')"
                        @click="openEditSku(s)"
                      />
                      <VButton
                        variant="tertiary"
                        size="xs"
                        icon-only
                        :icon="Power"
                        :aria-label="
                          s.is_active
                            ? t('portal.catalog.pauseSkuAria')
                            : t('portal.catalog.enableSkuAria')
                        "
                        @click="toggleSkuStatus(s)"
                      />
                    </div>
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

      <!-- Tab 2: Suppliers CRUD -->
      <template v-else-if="activeTab === 'suppliers'">
        <div class="data-table-wrap">
          <table class="data-table">
            <thead>
              <tr>
                <th class="col-idx">#</th>
                <th>{{ t('portal.catalog.colSupCode') }}</th>
                <th>{{ t('portal.catalog.colSupName') }}</th>
                <th>{{ t('portal.catalog.colSupPhone') }}</th>
                <th>{{ t('portal.catalog.colSupAddress') }}</th>
                <th class="col-right">{{ t('common.actions') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="(sup, idx) in suppliers" :key="sup.id">
                <td class="col-idx">{{ idx + 1 }}</td>
                <td class="mono cell-primary text-indigo">{{ sup.code }}</td>
                <td class="cell-primary">{{ sup.name }}</td>
                <td class="mono">{{ sup.phone || '—' }}</td>
                <td class="muted">{{ sup.address || '—' }}</td>
                <td class="col-right">
                  <VButton
                    variant="tertiary"
                    size="xs"
                    :icon="Pencil"
                    :label="t('common.edit')"
                    @click="openEditSup(sup)"
                  />
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </template>

      <!-- Tab 3: Chain Stock-In -->
      <template v-else>
        <div class="admin-stockin-box">
          <div class="form-grid-auto">
            <div>
              <label class="field-label">{{ t('portal.catalog.supplierFieldLabel') }}</label>
              <VSelect v-model="stockInForm.supplier_id" :options="supplierOptions" searchable />
            </div>
            <div>
              <label class="field-label">{{ t('portal.catalog.productSkuFieldLabel') }}</label>
              <VSelect v-model="stockInForm.sku_id" :options="skuSelectOptions" searchable />
            </div>
            <div>
              <label class="field-label">{{ t('portal.catalog.quantityFieldLabel') }}</label>
              <VInput v-model="stockInForm.quantity" type="number" :min="1" mono />
            </div>
            <div>
              <label class="field-label">{{ t('portal.catalog.unitCostFieldLabel') }}</label>
              <VInput
                v-model="stockInForm.unit_cost_vnd"
                type="number"
                :min="0"
                :step="5000"
                mono
              />
            </div>
          </div>
          <div class="stockin-foot">
            <span class="muted">
              {{ t('portal.catalog.receiptTotalLabel') }}
              <strong class="mono text-indigo">
                {{
                  formatCurrency(
                    (Number(stockInForm.quantity) || 0) * (Number(stockInForm.unit_cost_vnd) || 0)
                  )
                }}
              </strong>
            </span>
            <VButton
              variant="primary"
              size="sm"
              uppercase
              :icon="PackagePlus"
              :loading="submitting"
              :label="t('portal.catalog.createStockInBtn')"
              @click="submitAdminStockIn()"
            />
          </div>
        </div>

        <div class="data-table-wrap">
          <table class="data-table">
            <thead>
              <tr>
                <th class="col-idx">#</th>
                <th>{{ t('common.time') }}</th>
                <th>{{ t('portal.catalog.colSupShort') }}</th>
                <th>{{ t('portal.catalog.colProduct') }}</th>
                <th class="col-right">{{ t('portal.catalog.colQtyShort') }}</th>
                <th class="col-right">{{ t('portal.catalog.colTotalCost') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="(r, idx) in pagedReceipts" :key="r.id">
                <td class="col-idx">{{ (receiptsPage - 1) * PAGE_SIZE + idx + 1 }}</td>
                <td class="mono">{{ formatDateTime(r.created_at) }}</td>
                <td>{{ r.supplier_name }}</td>
                <td>
                  <span class="cell-primary">{{ r.sku_name }}</span>
                  <span class="mono muted"> ({{ r.sku_code }})</span>
                </td>
                <td class="mono col-right text-emerald cell-primary">+{{ r.quantity }}</td>
                <td class="mono col-right cell-primary">{{ formatCurrency(r.total_cost_vnd) }}</td>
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
    </CCard>

    <!-- Create / Edit SKU Modal -->
    <BaseModal
      :open="showSkuModal"
      :title="editingSkuId ? t('portal.catalog.skuModalEdit') : t('portal.catalog.skuModalAdd')"
      @close="showSkuModal = false"
    >
      <div class="form-grid-2">
        <div>
          <label class="field-label">{{ t('portal.catalog.skuCodeLabel') }}</label>
          <VInput
            v-model="skuForm.sku_code"
            mono
            :disabled="Boolean(editingSkuId)"
            placeholder="CF-010"
          />
        </div>
        <div>
          <label class="field-label">{{ t('portal.catalog.barcodeLabel') }}</label>
          <VInput v-model="skuForm.barcode" mono placeholder="893..." />
        </div>
        <div class="col-span-2">
          <label class="field-label">{{ t('portal.catalog.productNameLabel') }}</label>
          <VInput
            v-model="skuForm.name"
            :placeholder="t('portal.catalog.productNamePlaceholder')"
          />
        </div>
        <div class="col-span-2">
          <label class="field-label">{{ t('portal.catalog.descriptionLabel') }}</label>
          <VTextarea
            v-model="skuForm.description"
            :rows="2"
            :placeholder="t('portal.catalog.descriptionPlaceholder')"
          />
        </div>
        <div class="col-span-2">
          <label class="field-label">{{ t('portal.catalog.imageLabel') }}</label>
          <VInput
            v-model="skuForm.image_url"
            :placeholder="t('portal.catalog.imageUrlPlaceholder')"
          />
          <div class="img-preset-grid">
            <button
              v-for="preset in PRODUCT_IMAGE_PRESETS"
              :key="preset.key"
              type="button"
              class="img-preset-btn"
              :class="{ active: skuForm.image_url === preset.path }"
              :title="preset.label"
              @click="skuForm.image_url = preset.path"
            >
              <img :src="toPublicAssetUrl(preset.path)" :alt="preset.label" loading="lazy" />
            </button>
          </div>
        </div>
        <div>
          <label class="field-label">{{ t('portal.catalog.categoryLabel') }}</label>
          <VInput v-model="skuForm.category" />
        </div>
        <div>
          <label class="field-label">{{ t('portal.catalog.unitLabel') }}</label>
          <VInput v-model="skuForm.unit" :placeholder="t('portal.catalog.unitPlaceholder')" />
        </div>
        <div>
          <label class="field-label">{{ t('portal.catalog.salePriceLabel') }}</label>
          <VInput v-model="skuForm.sale_price_vnd" type="number" :min="0" :step="1000" mono />
        </div>
        <div>
          <label class="field-label">{{ t('portal.catalog.costPriceLabel') }}</label>
          <VInput v-model="skuForm.cost_price_vnd" type="number" :min="0" :step="1000" mono />
        </div>
        <div>
          <label class="field-label">{{ t('portal.catalog.bonusPointsLabel') }}</label>
          <VInput v-model="skuForm.bonus_points" type="number" :min="0" mono />
        </div>
        <div>
          <label class="field-label">{{ t('portal.catalog.lowStockThresholdLabel') }}</label>
          <VInput v-model="skuForm.low_stock_threshold" type="number" :min="0" mono />
        </div>
        <div v-if="!editingSkuId">
          <label class="field-label">{{ t('portal.catalog.initialQtyLabel') }}</label>
          <VInput v-model="skuForm.initial_quantity" type="number" :min="0" mono />
        </div>
      </div>
      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="showSkuModal = false"
        />
        <VButton
          variant="primary"
          size="sm"
          :loading="submitting"
          :label="t('portal.catalog.saveSkuBtn')"
          @click="submitSku()"
        />
      </template>
    </BaseModal>

    <!-- Inventory Adjust / Audit Modal -->
    <BaseModal
      :open="Boolean(adjustTarget)"
      :title="t('portal.catalog.auditModalTitle', { name: adjustTarget?.name || '' })"
      width="31.4286rem"
      @close="adjustTarget = null"
    >
      <div v-if="adjustTarget" class="form-stack">
        <div class="audit-hint">
          {{ t('portal.catalog.currentSystemStock') }}
          <strong class="mono">{{ adjustTarget.stock_quantity }}</strong>
          {{ adjustTarget.unit }}
        </div>
        <div class="form-grid-2">
          <div>
            <label class="field-label">{{ t('portal.catalog.actualQtyLabel') }}</label>
            <VInput v-model="adjustForm.new_quantity" type="number" :min="0" mono />
          </div>
          <div>
            <label class="field-label">{{ t('portal.catalog.lowThresholdShortLabel') }}</label>
            <VInput v-model="adjustForm.low_stock_threshold" type="number" :min="0" mono />
          </div>
        </div>
        <div>
          <label class="field-label">{{ t('portal.catalog.auditReasonLabel') }}</label>
          <VTextarea v-model="adjustForm.reason" :rows="2" />
        </div>
      </div>
      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="adjustTarget = null"
        />
        <VButton
          variant="primary"
          size="sm"
          :loading="submitting"
          :label="t('portal.catalog.saveAuditBtn')"
          @click="submitAdjustStock()"
        />
      </template>
    </BaseModal>

    <!-- Supplier Create / Edit Modal -->
    <BaseModal
      :open="showSupModal"
      :title="editingSupId ? t('portal.catalog.supModalEdit') : t('portal.catalog.supModalAdd')"
      width="31.4286rem"
      @close="showSupModal = false"
    >
      <div class="form-stack">
        <div>
          <label class="field-label">{{ t('portal.catalog.supCodeLabel') }}</label>
          <VInput
            v-model="supForm.code"
            mono
            :disabled="Boolean(editingSupId)"
            placeholder="NCC-04"
          />
        </div>
        <div>
          <label class="field-label">{{ t('portal.catalog.supNameLabel') }}</label>
          <VInput v-model="supForm.name" :placeholder="t('portal.catalog.supNamePlaceholder')" />
        </div>
        <div>
          <label class="field-label">{{ t('common.phone') }}</label>
          <VInput v-model="supForm.phone" mono placeholder="0909..." />
        </div>
        <div>
          <label class="field-label">{{ t('common.address') }}</label>
          <VInput
            v-model="supForm.address"
            :placeholder="t('portal.catalog.supAddressPlaceholder')"
          />
        </div>
      </div>
      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="showSupModal = false"
        />
        <VButton
          variant="primary"
          size="sm"
          :loading="submitting"
          :label="t('portal.catalog.saveSupBtn')"
          @click="submitSupplier()"
        />
      </template>
    </BaseModal>
  </div>
</template>

<style scoped>
.branch-pick {
  width: 15rem;
}

.tab-group {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
  flex-wrap: wrap;
}

.search-col {
  flex: 1;
  min-width: 15rem;
  max-width: 22.8571rem;
}

.status-col {
  width: 12.5rem;
}

.justify-end {
  justify-content: flex-end;
}

.sku-desc-line {
  font-size: 0.8214rem;
  color: var(--text-secondary);
  max-width: 24rem;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  margin-top: 0.1429rem;
}

.sku-prod-cell {
  display: flex;
  align-items: center;
  gap: 0.7143rem;
}

.sku-table-thumb {
  width: 3.1429rem;
  height: 2.4286rem;
  border-radius: 0.5714rem;
  object-fit: cover;
  flex-shrink: 0;
  border: 0.0714rem solid var(--border-subtle);
}

.sku-prod-copy {
  min-width: 0;
}

.img-preset-grid {
  display: grid;
  grid-template-columns: repeat(8, minmax(0, 1fr));
  gap: 0.4286rem;
  margin-top: 0.5rem;
}

.img-preset-btn {
  padding: 0;
  border: 0.1429rem solid var(--border-color);
  border-radius: 0.5714rem;
  overflow: hidden;
  aspect-ratio: 4 / 3;
  cursor: pointer;
  background: var(--bg-subtle);
  transition:
    border-color 140ms ease,
    transform 120ms ease;
}

.img-preset-btn:hover {
  border-color: var(--primary-400);
  transform: translateY(-0.0714rem);
}

.img-preset-btn.active {
  border-color: var(--primary-600);
  box-shadow: 0 0 0 0.1429rem var(--primary-200);
}

.img-preset-btn img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.admin-stockin-box {
  padding: 1rem 1.1429rem;
  border-bottom: 0.1429rem solid var(--border-subtle);
  background: var(--bg-canvas);
}

.stockin-foot {
  margin-top: 0.8571rem;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.7143rem;
  flex-wrap: wrap;
}

.audit-hint {
  padding: 0.7143rem 0.8571rem;
  border-radius: 0.7143rem;
  background: var(--bg-canvas);
  border: 0.1071rem solid var(--border-subtle);
  font-size: 0.9286rem;
}

@media (max-width: 40rem) {
  .branch-pick,
  .search-col,
  .status-col {
    width: 100%;
    max-width: 100%;
  }
}
</style>
