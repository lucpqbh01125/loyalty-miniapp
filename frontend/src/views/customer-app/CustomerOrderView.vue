<script setup>
import { computed, reactive, ref, watch } from 'vue'
import {
  Banknote,
  Check,
  Clock,
  FileText,
  MapPin,
  MessageSquarePlus,
  Minus,
  Package,
  Phone,
  Plus,
  QrCode,
  RotateCcw,
  Search,
  ShoppingBag,
  Sparkles,
  Store,
  Trash2,
  Truck,
  User,
  X,
} from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BaseBadge from '@/components/base/BaseBadge.vue'
import BaseBottomSheet from '@/components/base/BaseBottomSheet.vue'
import BaseQrView from '@/components/base/BaseQrView.vue'
import BaseSkeleton from '@/components/base/BaseSkeleton.vue'
import VSelect from '@/components/ui/VSelect.vue'
import { orderApi } from '@/api'
import { formatCurrency, formatDateTime, formatNumber } from '@/composables/useFormat'
import { useDelayedLoading } from '@/composables/useDelayedLoading'
import { useI18n } from '@/i18n'
import {
  adjustCartItem,
  cartItemsList,
  cartStore,
  cartSubtotalVnd,
  cartTotalCount,
  clearCart,
  getCartQty,
  loadCartForTenant,
  removeCartItem,
  replaceCartFromOrder,
  saveDeliveryProfile,
  setCartItemNote,
} from '@/stores/cart.store'
import { fetchAppHomeData } from '@/stores/platform.store'
import { notify } from '@/services/miniappNotification.service'
import { bumpSyncTick, workspaceStore } from '@/stores/workspace.store'
import { resolveSkuImageUrl } from '@/utils/productMedia'

const props = defineProps({
  member: { type: Object, default: null },
  previewMode: { type: Boolean, default: false },
  previewOrderConfig: { type: Object, default: null },
})

const { t } = useI18n()

const subTab = ref('menu')
const loading = ref(true)
const showSkeleton = useDelayedLoading(loading)
const loadError = ref('')
const locating = ref(false)
const storeSheetOpen = ref(false)
const submitting = ref(false)
const cancellingId = ref(null)
const editingNoteId = ref(null)

const appConfig = reactive({
  enable_ordering: true,
  enable_delivery: true,
  enable_pickup: true,
  enable_store_locator: true,
  enable_loyalty_checkout: true,
  delivery_fee_default: 15000,
  free_delivery_threshold: 200000,
  max_delivery_radius_km: 15,
  min_order_amount: 0,
  payment_methods: ['COD', 'BANK_TRANSFER'],
})

const stores = ref([])
const selectedStoreId = ref('')
const skus = ref([])
const searchQuery = ref('')
const activeCategory = ref('ALL')
const brokenImgIds = ref(new Set())
const myOrders = ref([])

const fulfillmentType = ref('DELIVERY')
const recipientName = ref('')
const recipientPhone = ref('')
const deliveryAddress = ref('')
const deliveryLat = ref(null)
const deliveryLng = ref(null)
const pickupTimeSlot = ref('ASAP')
const pickupSlotOptions = computed(() => [
  { value: 'ASAP', label: t('app.order.slotAsap') },
  { value: '30M', label: t('app.order.slot30m') },
  { value: '1H', label: t('app.order.slot1h') },
])
const paymentMethod = ref('COD')
const pointsToRedeem = ref(0)
const orderNote = ref('')
const formErrors = reactive({
  phone: '',
  address: '',
})

const QUICK_NOTE_KEYS = [
  'app.order.noteLessIce',
  'app.order.noteHalfSugar',
  'app.order.noteNoSugar',
  'app.order.noteSeparateIce',
]

const HANOI_ADDR_KEYS = [
  'app.order.addrPreset1',
  'app.order.addrPreset2',
  'app.order.addrPreset3',
]

const selectedStore = computed(() => stores.value.find((s) => s.id === selectedStoreId.value))

const categories = computed(() => {
  const set = new Set()
  for (const s of skus.value) {
    if (s.category) set.add(s.category)
  }
  return ['ALL', ...Array.from(set)]
})

const filteredSkus = computed(() => {
  const q = searchQuery.value.trim().toLowerCase()
  return skus.value.filter((s) => {
    if (activeCategory.value !== 'ALL' && s.category !== activeCategory.value) return false
    if (q && !s.name.toLowerCase().includes(q) && !s.sku_code.toLowerCase().includes(q)) {
      return false
    }
    return true
  })
})

const cartItems = computed(() => cartItemsList.value)
const cartPreviewItems = computed(() => cartItems.value.slice(0, 3))
const cartExtraCount = computed(() => Math.max(0, cartItems.value.length - 3))
const cartCount = computed(() => cartTotalCount.value)
const subtotal = computed(() => cartSubtotalVnd.value)

const deliveryFee = computed(() => {
  if (fulfillmentType.value !== 'DELIVERY') return 0
  const threshold = Number(appConfig.free_delivery_threshold || 0)
  if (threshold > 0 && subtotal.value >= threshold) return 0
  return Number(appConfig.delivery_fee_default || 0)
})

const freeShipProgressPct = computed(() => {
  const threshold = Number(appConfig.free_delivery_threshold || 0)
  if (threshold <= 0) return 100
  return Math.min(100, Math.round((subtotal.value / threshold) * 100))
})

const freeShipRemaining = computed(() => {
  const threshold = Number(appConfig.free_delivery_threshold || 0)
  if (threshold <= 0 || subtotal.value >= threshold) return 0
  return threshold - subtotal.value
})

const maxRedeemablePoints = computed(() => {
  const avail = Number(props.member?.available_points || 0)
  const maxByTotal = Math.floor((subtotal.value + deliveryFee.value) / 100)
  return Math.max(0, Math.min(avail, maxByTotal))
})

const usePointsEnabled = computed({
  get: () => Number(pointsToRedeem.value || 0) > 0,
  set: (val) => {
    pointsToRedeem.value = val ? maxRedeemablePoints.value : 0
  },
})

const pointsDiscount = computed(() => {
  if (!appConfig.enable_loyalty_checkout) return 0
  const pts = Math.max(0, Math.min(Number(pointsToRedeem.value || 0), maxRedeemablePoints.value))
  return pts * 100
})

const totalAmount = computed(() =>
  Math.max(0, subtotal.value + deliveryFee.value - pointsDiscount.value)
)

const allowedPayments = computed(() => {
  const list = Array.isArray(appConfig.payment_methods) ? appConfig.payment_methods : ['COD']
  return list.length > 0 ? list : ['COD']
})

const activeOrdersCount = computed(
  () => myOrders.value.filter((o) => !['COMPLETED', 'CANCELLED'].includes(o.status)).length
)

const ORDER_PAGE_SIZE = 10
const orderSearchQuery = ref('')
const orderStatusFilter = ref('ALL')
const orderDisplayLimit = ref(ORDER_PAGE_SIZE)
const selectedOrder = ref(null)

function orderMatchesFilterGroup(order, groupKey) {
  const s = order?.status
  if (groupKey === 'ALL') return true
  if (groupKey === 'PENDING') return s === 'PENDING' || s === 'CONFIRMED'
  if (groupKey === 'PREPARING') return s === 'PREPARING'
  if (groupKey === 'DELIVERING') return s === 'DELIVERING' || s === 'READY'
  if (groupKey === 'COMPLETED') return s === 'COMPLETED'
  if (groupKey === 'CANCELLED') return s === 'CANCELLED'
  return true
}

const ORDER_STATUS_FILTERS = computed(() => {
  const list = myOrders.value
  return [
    { key: 'ALL', label: t('app.order.orderFilterAll'), count: list.length },
    {
      key: 'PENDING',
      label: t('app.order.orderFilterPending'),
      count: list.filter((o) => orderMatchesFilterGroup(o, 'PENDING')).length,
    },
    {
      key: 'PREPARING',
      label: t('app.order.orderFilterPreparing'),
      count: list.filter((o) => orderMatchesFilterGroup(o, 'PREPARING')).length,
    },
    {
      key: 'DELIVERING',
      label: t('app.order.orderFilterDelivering'),
      count: list.filter((o) => orderMatchesFilterGroup(o, 'DELIVERING')).length,
    },
    {
      key: 'COMPLETED',
      label: t('app.order.orderFilterCompleted'),
      count: list.filter((o) => orderMatchesFilterGroup(o, 'COMPLETED')).length,
    },
    {
      key: 'CANCELLED',
      label: t('app.order.orderFilterCancelled'),
      count: list.filter((o) => orderMatchesFilterGroup(o, 'CANCELLED')).length,
    },
  ]
})

const filteredOrders = computed(() => {
  const q = orderSearchQuery.value.trim().toLowerCase()
  return myOrders.value.filter((ord) => {
    if (!orderMatchesFilterGroup(ord, orderStatusFilter.value)) return false
    if (!q) return true
    const code = String(ord.order_code || '').toLowerCase()
    const store = String(ord.store_name || '').toLowerCase()
    const itemsText = (ord.items || [])
      .map((it) => String(it.sku_name || '').toLowerCase())
      .join(' ')
    return code.includes(q) || store.includes(q) || itemsText.includes(q)
  })
})

const visibleOrders = computed(() => filteredOrders.value.slice(0, orderDisplayLimit.value))
const remainingOrdersCount = computed(() =>
  Math.max(0, filteredOrders.value.length - visibleOrders.value.length)
)

watch([orderSearchQuery, orderStatusFilter], () => {
  orderDisplayLimit.value = ORDER_PAGE_SIZE
})

watch(myOrders, (list) => {
  if (selectedOrder.value) {
    selectedOrder.value = list.find((o) => o.id === selectedOrder.value.id) || null
  }
})

function resetOrderFilters() {
  orderSearchQuery.value = ''
  orderStatusFilter.value = 'ALL'
}

function formatOrderItemsSummary(ord) {
  const items = ord?.items || []
  if (items.length === 0) return ''
  const first = `${items[0].quantity}x ${items[0].sku_name}`
  if (items.length === 1) return first
  return `${first} ${t('app.order.orderItemsMore', { count: items.length - 1 })}`
}

function syncConfigFlags(cfg) {
  if (!cfg) return
  Object.assign(appConfig, cfg)
  if (!appConfig.enable_delivery && appConfig.enable_pickup) {
    fulfillmentType.value = 'PICKUP'
  } else if (appConfig.enable_delivery && !appConfig.enable_pickup) {
    fulfillmentType.value = 'DELIVERY'
  }
  if (allowedPayments.value.length > 0 && !allowedPayments.value.includes(paymentMethod.value)) {
    paymentMethod.value = allowedPayments.value[0]
  }
}

function updateCart(sku, delta) {
  adjustCartItem(workspaceStore.activeTenantId, sku, delta)
}

function toggleQuickNote(item, noteText) {
  const current = (item.note || '').trim()
  const parts = current
    ? current.split(',').map((s) => s.trim()).filter(Boolean)
    : []
  const idx = parts.indexOf(noteText)
  if (idx >= 0) {
    parts.splice(idx, 1)
  } else {
    parts.push(noteText)
  }
  setCartItemNote(workspaceStore.activeTenantId, item.id, parts.join(', '))
}

function hasQuickNote(item, noteText) {
  return (item.note || '')
    .split(',')
    .map((s) => s.trim())
    .includes(noteText)
}

function onImgError(skuId) {
  brokenImgIds.value = new Set([...brokenImgIds.value, skuId])
}

function statusTone(status) {
  if (status === 'COMPLETED') return 'success'
  if (status === 'CANCELLED') return 'danger'
  if (status === 'READY' || status === 'DELIVERING') return 'info'
  return 'warning'
}

function statusLabel(status) {
  return t(`app.order.status${status}`)
}

function orderStepsFor(order) {
  const isDelivery = order.fulfillment_type === 'DELIVERY'
  const steps = [
    { key: 'PENDING', label: t('app.order.stepPending') },
    { key: 'CONFIRMED', label: t('app.order.stepConfirmed') },
    { key: 'PREPARING', label: t('app.order.stepPreparing') },
    {
      key: isDelivery ? 'DELIVERING' : 'READY',
      label: isDelivery ? t('app.order.stepDelivering') : t('app.order.stepReady'),
    },
    { key: 'COMPLETED', label: t('app.order.stepCompleted') },
  ]
  const currentIdx = steps.findIndex((s) => s.key === order.status)
  return steps.map((s, idx) => ({
    ...s,
    past: idx < currentIdx || order.status === 'COMPLETED',
    current: idx === currentIdx && order.status !== 'COMPLETED',
  }))
}

function orderProgressPct(order) {
  if (order.status === 'COMPLETED') return 100
  const keys = [
    'PENDING',
    'CONFIRMED',
    'PREPARING',
    order.fulfillment_type === 'DELIVERY' ? 'DELIVERING' : 'READY',
    'COMPLETED',
  ]
  const idx = keys.indexOf(order.status)
  return Math.max(0, idx) * 25
}

function orderElapsedLabel(createdAt) {
  if (!createdAt) return ''
  const mins = Math.max(0, Math.floor((Date.now() - new Date(createdAt).getTime()) / 60000))
  if (mins < 1) return t('app.order.justOrdered')
  if (mins < 60) return t('app.order.orderedMinsAgo', { mins })
  return formatDateTime(createdAt)
}

async function loadCatalog() {
  if (props.previewMode) return
  try {
    const res = await orderApi.getAppCatalog(
      selectedStoreId.value ? { store_id: selectedStoreId.value } : {}
    )
    skus.value = Array.isArray(res.data?.items) ? res.data.items : []
    if (!selectedStoreId.value && res.data?.store_id) {
      selectedStoreId.value = res.data.store_id
    }
  } catch (err) {
    loadError.value = err.message || t('app.order.emptyDesc')
  }
}

async function locateNearestStores(openSheet = false) {
  if (props.previewMode) return
  locating.value = true
  const fetchWithCoords = async (lat, lng) => {
    try {
      const res = await orderApi.getNearestStores(lat, lng)
      stores.value = Array.isArray(res.data) ? res.data : []
      if (stores.value.length > 0 && !selectedStoreId.value) {
        selectedStoreId.value = stores.value[0].id
      }
    } catch {
      stores.value = []
    }
  }

  const finish = async (lat, lng) => {
    await fetchWithCoords(lat, lng)
    locating.value = false
    if (openSheet && stores.value.length > 0) {
      storeSheetOpen.value = true
    }
  }

  await finish(21.0722, 105.7841)
}

function pinGpsDeliveryAddress() {
  deliveryLat.value = 21.0722
  deliveryLng.value = 105.7841
  deliveryAddress.value = t('app.order.gpsPinnedPrefix')
  formErrors.address = ''
}

async function selectStore(storeId) {
  selectedStoreId.value = storeId
  storeSheetOpen.value = false
  await loadCatalog()
}

async function loadMyOrders() {
  if (props.previewMode) return
  try {
    const res = await orderApi.listAppOrders()
    myOrders.value = Array.isArray(res.data) ? res.data : []
  } catch {
    myOrders.value = []
  }
}

function hydrateDeliveryFields() {
  if (!recipientName.value) {
    recipientName.value = cartStore.deliveryProfile.recipientName || props.member?.full_name || ''
  }
  if (!recipientPhone.value) {
    recipientPhone.value = cartStore.deliveryProfile.recipientPhone || props.member?.phone || ''
  }
  if (!deliveryAddress.value) {
    const cachedAddr = cartStore.deliveryProfile.deliveryAddress || ''
    const isStaleGps = /\(\s*21\.\d+,\s*105\.\d+\s*\)$/.test(cachedAddr)
    deliveryAddress.value = !cachedAddr || isStaleGps ? t('app.order.gpsPinnedPrefix') : cachedAddr
  }
  if (deliveryLat.value == null) deliveryLat.value = 21.0722
  if (deliveryLng.value == null) deliveryLng.value = 105.7841
}

async function loadAll() {
  if (props.previewMode) {
    syncConfigFlags(props.previewOrderConfig)
    stores.value = [
      {
        id: 'preview-store-1',
        name: 'PrimeraLabs - Hanoi',
        address: t('portal.appConfig.defaultHanoiAddr'),
        open_hours: '07:30 - 22:30',
        distance_km: 0.4,
      },
    ]
    selectedStoreId.value = 'preview-store-1'
    skus.value = [
      {
        id: 'preview-sku-1',
        sku_code: 'PR-01',
        name: t('portal.appConfig.previewDemoSku1'),
        category: 'Tea',
        image_url: '/images/products/cf-peachtea.jpg',
        sale_price_vnd: 45000,
        stock_quantity: 25,
        bonus_points: 5,
      },
      {
        id: 'preview-sku-2',
        sku_code: 'PR-02',
        name: t('portal.appConfig.previewDemoSku2'),
        category: 'Coffee',
        image_url: '/images/products/cf-arabica.jpg',
        sale_price_vnd: 40000,
        stock_quantity: 18,
        bonus_points: 0,
      },
    ]
    loading.value = false
    return
  }

  if (!workspaceStore.activeTenantId) {
    loading.value = false
    return
  }

  loadCartForTenant(workspaceStore.activeTenantId)
  hydrateDeliveryFields()
  loading.value = true
  loadError.value = ''
  try {
    const cfgRes = await orderApi.getAppConfig()
    if (cfgRes?.data) {
      syncConfigFlags(cfgRes.data)
    }
    await locateNearestStores(false)
    await Promise.all([loadCatalog(), loadMyOrders()])
  } catch (err) {
    loadError.value = err.message || t('app.order.emptyDesc')
  } finally {
    loading.value = false
  }
}

function validateCheckout() {
  formErrors.phone = ''
  formErrors.address = ''
  if (!selectedStoreId.value) {
    notify.warning({ title: t('app.order.errStoreRequired'), actionKey: 'order:validate-store' })
    return false
  }
  if (fulfillmentType.value === 'DELIVERY') {
    if (!recipientPhone.value.trim()) {
      formErrors.phone = t('app.order.errPhoneRequired')
    }
    if (!deliveryAddress.value.trim()) {
      formErrors.address = t('app.order.errAddressRequired')
    }
    if (formErrors.phone || formErrors.address) {
      return false
    }
  }
  return true
}

async function submitOrder() {
  if (props.previewMode || submitting.value || cartItems.value.length === 0) return
  if (!validateCheckout()) return

  submitting.value = true
  try {
    saveDeliveryProfile(workspaceStore.activeTenantId, {
      recipientName: recipientName.value.trim(),
      recipientPhone: recipientPhone.value.trim(),
      deliveryAddress: deliveryAddress.value.trim(),
    })

    const res = await orderApi.createAppOrder({
      store_id: selectedStoreId.value,
      fulfillment_type: fulfillmentType.value,
      items: cartItems.value.map((i) => ({
        sku_id: i.id,
        quantity: i.quantity,
        note: i.note || '',
      })),
      payment_method: paymentMethod.value,
      delivery_address: fulfillmentType.value === 'DELIVERY' ? deliveryAddress.value.trim() : null,
      delivery_lat: fulfillmentType.value === 'DELIVERY' ? deliveryLat.value : null,
      delivery_lng: fulfillmentType.value === 'DELIVERY' ? deliveryLng.value : null,
      recipient_name: recipientName.value.trim() || null,
      recipient_phone: recipientPhone.value.trim() || null,
      pickup_time_slot: fulfillmentType.value === 'PICKUP' ? pickupTimeSlot.value : null,
      points_to_redeem: appConfig.enable_loyalty_checkout
        ? Math.min(Number(pointsToRedeem.value || 0), maxRedeemablePoints.value)
        : 0,
      note: orderNote.value.trim() || null,
    })
    const created = res.data
    notify.success({
      title: t('app.order.orderPlacedToast', { code: created.order_code }),
      actionKey: 'order:create',
    })
    clearCart(workspaceStore.activeTenantId)
    pointsToRedeem.value = 0
    orderNote.value = ''
    editingNoteId.value = null
    subTab.value = 'orders'
    await Promise.all([loadCatalog(), loadMyOrders(), fetchAppHomeData()])
    bumpSyncTick()
  } catch (err) {
    notify.error({ title: err.message, actionKey: 'order:create' })
  } finally {
    submitting.value = false
  }
}

async function cancelOrder(order) {
  cancellingId.value = order.id
  try {
    await orderApi.cancelAppOrder(order.id, 'Customer cancelled')
    notify.info({
      title: t('app.order.orderCancelledToast', { code: order.order_code }),
      actionKey: `order:cancel:${order.id}`,
    })
    await Promise.all([loadCatalog(), loadMyOrders(), fetchAppHomeData()])
    bumpSyncTick()
  } catch (err) {
    notify.error({ title: err.message, actionKey: `order:cancel:${order.id}` })
  } finally {
    cancellingId.value = null
  }
}

function reorder(order) {
  replaceCartFromOrder(workspaceStore.activeTenantId, order.items, skus.value)
  notify.success({ title: t('app.order.reorderedToast'), actionKey: `order:reorder:${order.id}` })
  subTab.value = 'cart'
}

watch(
  () => props.previewOrderConfig,
  (cfg) => {
    if (props.previewMode && cfg) {
      syncConfigFlags(cfg)
    }
  },
  { deep: true }
)

watch(
  [() => workspaceStore.activeTenantId, () => workspaceStore.syncTick, () => props.previewMode],
  () => {
    loadAll()
  },
  { immediate: true }
)
</script>

<template>
  <div class="tab-pad">
    <template v-if="loading && skus.length === 0 && stores.length === 0">
      <BaseSkeleton v-if="showSkeleton" variant="order-page" />
    </template>

    <AsyncStateBlock
      v-else-if="!appConfig.enable_ordering"
      compact
      empty
      :empty-title="t('app.order.disabledTitle')"
      :empty-description="t('app.order.disabledDesc')"
    />

    <template v-else>
      <div class="m-seg" role="tablist">
        <button
          type="button"
          class="m-seg-btn"
          :class="{ active: subTab === 'menu' }"
          @click="subTab = 'menu'"
        >
          {{ t('app.order.tabMenu') }}
        </button>
        <button
          type="button"
          class="m-seg-btn"
          :class="{ active: subTab === 'cart' }"
          @click="subTab = 'cart'"
        >
          <span>{{ t('app.order.tabCart') }}</span>
          <span v-if="cartCount > 0" class="seg-count tabular">{{ cartCount }}</span>
        </button>
        <button
          type="button"
          class="m-seg-btn"
          :class="{ active: subTab === 'orders' }"
          @click="subTab = 'orders'"
        >
          <span>{{ t('app.order.tabOrders') }}</span>
          <span v-if="activeOrdersCount > 0" class="seg-count tabular">{{ activeOrdersCount }}</span>
        </button>
      </div>

      <!-- SUB-TAB 1: MENU -->
      <template v-if="subTab === 'menu'">
        <div v-if="appConfig.enable_store_locator" class="m-list-card store-card">
          <div class="store-head-row">
            <div class="store-title-wrap">
              <span class="store-ico-box">
                <Store :size="16" />
              </span>
              <span class="store-name">{{ selectedStore?.name || t('app.order.storeLabel') }}</span>
            </div>
            <button
              type="button"
              class="locate-btn"
              :disabled="locating"
              @click="locateNearestStores(true)"
            >
              <MapPin :size="13" />
              <span>{{ locating ? t('app.order.locatingBtn') : t('app.order.changeStoreBtn') }}</span>
            </button>
          </div>
          <div v-if="selectedStore" class="store-details-block">
            <div class="store-sub">{{ selectedStore.address }}</div>
            <div class="store-pills-row">
              <span class="store-meta-pill">
                <Clock :size="11" />
                <span>{{ t('app.order.openHoursPrefix', { hours: selectedStore.open_hours || '07:30 - 22:30' }) }}</span>
              </span>
              <span v-if="selectedStore.distance_km != null" class="store-meta-pill accent">
                <MapPin :size="11" />
                <span>{{ t('app.order.distanceAway', { km: selectedStore.distance_km }) }}</span>
              </span>
            </div>
          </div>
        </div>

        <div class="search-wrap">
          <Search :size="15" class="search-ico" />
          <input
            v-model="searchQuery"
            type="text"
            class="search-input"
            :placeholder="t('app.order.searchPlaceholder')"
          />
          <button
            v-if="searchQuery"
            type="button"
            class="search-clear"
            @click="searchQuery = ''"
          >
            <X :size="13" />
          </button>
        </div>

        <div class="cat-scroll">
          <button
            v-for="cat in categories"
            :key="cat"
            type="button"
            class="cat-chip"
            :class="{ active: activeCategory === cat }"
            @click="activeCategory = cat"
          >
            {{ cat === 'ALL' ? t('app.order.allCategories') : cat }}
          </button>
        </div>

        <AsyncStateBlock
          v-if="loadError || filteredSkus.length === 0"
          compact
          :error="loadError"
          :empty="filteredSkus.length === 0"
          :empty-title="t('app.order.emptyTitle')"
          :empty-description="t('app.order.emptyDesc')"
          @retry="loadAll()"
        />

        <div v-else class="sku-grid">
          <article
            v-for="sku in filteredSkus"
            :key="sku.id"
            class="sku-card"
            :class="{ 'in-cart': getCartQty(sku.id) > 0, 'is-out': sku.stock_quantity <= 0 }"
          >
            <div class="sku-media">
              <img
                v-if="!brokenImgIds.has(sku.id)"
                :src="resolveSkuImageUrl(sku)"
                :alt="sku.name"
                class="sku-photo"
                loading="lazy"
                @error="onImgError(sku.id)"
              />
              <div v-else class="sku-media-fallback">
                <Package :size="24" />
              </div>

              <span v-if="sku.bonus_points > 0" class="sku-bonus-pill tabular">
                <Sparkles :size="10" />
                <span>{{ t('app.order.bonusPts', { pts: sku.bonus_points }) }}</span>
              </span>

              <span class="sku-stock-pill">
                {{
                  sku.stock_quantity > 0
                    ? t('app.order.inStock', { qty: sku.stock_quantity })
                    : t('app.order.outOfStock')
                }}
              </span>
            </div>

            <div class="sku-body">
              <div class="sku-name">{{ sku.name }}</div>
              <div class="sku-desc">{{ sku.description || t('app.order.defaultDrinkDesc') }}</div>
            </div>

            <div class="sku-foot">
              <span class="sku-price tabular">{{ formatCurrency(sku.sale_price_vnd) }}</span>
              <div v-if="getCartQty(sku.id) > 0" class="sku-stepper">
                <button type="button" class="step-btn" @click="updateCart(sku, -1)">
                  <Minus :size="12" />
                </button>
                <span class="step-val tabular">{{ getCartQty(sku.id) }}</span>
                <button
                  type="button"
                  class="step-btn primary"
                  :disabled="sku.stock_quantity <= 0 || getCartQty(sku.id) >= sku.stock_quantity"
                  @click="updateCart(sku, 1)"
                >
                  <Plus :size="12" />
                </button>
              </div>
              <button
                v-else
                type="button"
                class="sku-add-btn"
                :disabled="sku.stock_quantity <= 0"
                @click="updateCart(sku, 1)"
              >
                <Plus :size="15" />
              </button>
            </div>
          </article>
        </div>

        <div v-if="cartCount > 0" class="cart-bar">
          <div class="cart-bar-info" @click="subTab = 'cart'">
            <div class="cart-bar-thumbs">
              <template v-for="item in cartPreviewItems" :key="item.id">
                <img
                  v-if="!brokenImgIds.has(item.id)"
                  :src="resolveSkuImageUrl(item)"
                  :alt="item.name"
                  class="cart-bar-thumb"
                />
                <span v-else class="cart-bar-thumb cart-bar-thumb--fallback" aria-hidden="true">
                  <ShoppingBag :size="14" />
                </span>
              </template>
              <span v-if="cartExtraCount > 0" class="cart-bar-more tabular">
                +{{ cartExtraCount }}
              </span>
            </div>
            <div class="cart-bar-copy">
              <span class="cart-bar-cnt">{{ t('app.order.cartSummary', { count: cartCount }) }}</span>
              <strong class="tabular">{{ formatCurrency(subtotal) }}</strong>
            </div>
          </div>
          <button type="button" class="btn btn-brand cart-go-btn" @click="subTab = 'cart'">
            {{ t('app.order.viewCartBtn') }}
          </button>
        </div>
      </template>

      <!-- SUB-TAB 2: CART & CHECKOUT -->
      <template v-else-if="subTab === 'cart'">
        <AsyncStateBlock
          v-if="cartItems.length === 0"
          compact
          empty
          :empty-title="t('app.order.cartEmptyTitle')"
          :empty-description="t('app.order.cartEmptyDesc')"
        >
          <button type="button" class="btn btn-brand" @click="subTab = 'menu'">
            {{ t('app.order.goMenuBtn') }}
          </button>
        </AsyncStateBlock>

        <div v-else class="cart-flow">
          <!-- Cart Items Flat List -->
          <div class="m-list-card">
            <div class="card-head-row">
              <span class="flow-title">{{ t('app.order.cartSummary', { count: cartCount }) }}</span>
              <div class="flow-head-actions">
                <button type="button" class="ghost-act-btn" @click="subTab = 'menu'">
                  <Plus :size="13" />
                  <span>{{ t('app.order.addMoreBtn') }}</span>
                </button>
                <button
                  type="button"
                  class="ghost-act-btn danger"
                  @click="clearCart(workspaceStore.activeTenantId)"
                >
                  <Trash2 :size="13" />
                  <span>{{ t('app.order.clearCartBtn') }}</span>
                </button>
              </div>
            </div>

            <div
              v-for="item in cartItems"
              :key="item.id"
              class="cart-row-block"
            >
              <div class="cart-row">
                <img
                  v-if="!brokenImgIds.has(item.id)"
                  :src="resolveSkuImageUrl(item)"
                  :alt="item.name"
                  class="cart-thumb"
                  @error="onImgError(item.id)"
                />
                <div v-else class="cart-thumb cart-thumb-fallback">
                  <Package :size="18" />
                </div>

                <div class="cart-row-info">
                  <div class="sku-name">{{ item.name }}</div>
                  <div class="sku-price tabular">
                    {{ formatCurrency(item.sale_price_vnd * item.quantity) }}
                  </div>
                  <button
                    type="button"
                    class="note-toggle-pill"
                    :class="{ active: Boolean(item.note) }"
                    @click="editingNoteId = editingNoteId === item.id ? null : item.id"
                  >
                    <MessageSquarePlus :size="11" />
                    <span>{{ item.note || t('app.order.addNoteBtn') }}</span>
                  </button>
                </div>

                <div class="unified-stepper">
                  <button
                    type="button"
                    class="u-step-btn"
                    :class="{ 'is-remove': item.quantity === 1 }"
                    :aria-label="item.quantity === 1 ? t('app.order.removeItemAria') : '-'"
                    @click="
                      item.quantity === 1
                        ? removeCartItem(workspaceStore.activeTenantId, item.id)
                        : updateCart(item, -1)
                    "
                  >
                    <Trash2 v-if="item.quantity === 1" :size="13" />
                    <Minus v-else :size="13" />
                  </button>
                  <span class="u-step-val tabular">{{ item.quantity }}</span>
                  <button
                    type="button"
                    class="u-step-btn"
                    :disabled="item.stock_quantity != null && item.quantity >= item.stock_quantity"
                    @click="updateCart(item, 1)"
                  >
                    <Plus :size="13" />
                  </button>
                </div>
              </div>

              <div v-if="editingNoteId === item.id" class="note-drawer">
                <div class="note-chips">
                  <button
                    v-for="nk in QUICK_NOTE_KEYS"
                    :key="nk"
                    type="button"
                    class="note-chip"
                    :class="{ active: hasQuickNote(item, t(nk)) }"
                    @click="toggleQuickNote(item, t(nk))"
                  >
                    {{ t(nk) }}
                  </button>
                </div>
                <input
                  :value="item.note"
                  type="text"
                  class="note-input"
                  :placeholder="t('app.order.itemNotePlaceholder')"
                  @input="setCartItemNote(workspaceStore.activeTenantId, item.id, $event.target.value)"
                />
              </div>
            </div>
          </div>

          <!-- Fulfillment & Delivery Address -->
          <div class="m-list-card flow-card">
            <div class="flow-title">{{ t('app.order.fulfillmentLabel') }}</div>

            <div v-if="!appConfig.enable_delivery && !appConfig.enable_pickup" class="warn-box">
              {{ t('app.order.noFulfillmentWarn') }}
            </div>

            <div v-else class="m-seg">
              <button
                v-if="appConfig.enable_delivery"
                type="button"
                class="m-seg-btn seg-flex"
                :class="{ active: fulfillmentType === 'DELIVERY' }"
                @click="fulfillmentType = 'DELIVERY'"
              >
                <Truck :size="14" />
                <span>{{ t('app.order.deliveryBtn') }}</span>
              </button>
              <button
                v-if="appConfig.enable_pickup"
                type="button"
                class="m-seg-btn seg-flex"
                :class="{ active: fulfillmentType === 'PICKUP' }"
                @click="fulfillmentType = 'PICKUP'"
              >
                <Store :size="14" />
                <span>{{ t('app.order.pickupBtn') }}</span>
              </button>
            </div>

            <div v-if="fulfillmentType === 'DELIVERY'" class="form-stack">
              <div v-if="selectedStore" class="serving-hint">
                <Store :size="14" class="serving-ico" />
                <span>
                  {{
                    t('app.order.servingFromHint', {
                      store: selectedStore.name,
                      address: selectedStore.address,
                    })
                  }}
                </span>
              </div>

              <div class="ico-input-wrap">
                <User :size="15" class="ico-input-lead" />
                <input
                  v-model="recipientName"
                  type="text"
                  class="m-input has-lead"
                  :placeholder="t('app.order.recipientNamePh')"
                />
              </div>

              <div>
                <div class="ico-input-wrap">
                  <Phone :size="15" class="ico-input-lead" />
                  <input
                    v-model="recipientPhone"
                    type="tel"
                    class="m-input has-lead"
                    :class="{ 'is-invalid': Boolean(formErrors.phone) }"
                    :placeholder="t('app.order.recipientPhonePh')"
                    @input="formErrors.phone = ''"
                  />
                </div>
                <div v-if="formErrors.phone" class="field-error">{{ formErrors.phone }}</div>
              </div>

              <div>
                <div class="ico-input-wrap is-textarea">
                  <MapPin :size="15" class="ico-input-lead" />
                  <textarea
                    v-model="deliveryAddress"
                    rows="2"
                    class="m-input m-textarea has-lead"
                    :class="{ 'is-invalid': Boolean(formErrors.address) }"
                    :placeholder="t('app.order.deliveryAddressPh')"
                    @input="formErrors.address = ''"
                  />
                </div>
                <div v-if="formErrors.address" class="field-error">{{ formErrors.address }}</div>
              </div>

              <div class="preset-wrap">
                <div class="preset-head">
                  <div class="muted-meta">{{ t('app.order.quickAddrLabel') }}</div>
                  <button type="button" class="gps-btn" @click="pinGpsDeliveryAddress()">
                    <MapPin :size="13" />
                    <span>{{ t('app.order.useGpsAddrBtn') }}</span>
                  </button>
                </div>
                <div class="addr-preset-list">
                  <button
                    v-for="ak in HANOI_ADDR_KEYS"
                    :key="ak"
                    type="button"
                    class="addr-preset-row"
                    :class="{ active: deliveryAddress === t(ak) }"
                    @click="(deliveryAddress = t(ak)), (formErrors.address = '')"
                  >
                    <MapPin :size="13" class="preset-pin" />
                    <span>{{ t(ak) }}</span>
                  </button>
                </div>
              </div>

              <div v-if="appConfig.free_delivery_threshold > 0" class="ship-progress-box">
                <div class="ship-hint">
                  {{
                    freeShipRemaining === 0
                      ? t('app.order.freeShipReached')
                      : t('app.order.freeShipProgress', { amount: formatCurrency(freeShipRemaining) })
                  }}
                </div>
                <div class="ship-track">
                  <div class="ship-fill" :style="{ width: `${freeShipProgressPct}%` }" />
                </div>
              </div>
            </div>

            <div v-else class="form-stack">
              <div v-if="selectedStore" class="pickup-store-box">
                <strong>{{ selectedStore.name }}</strong>
                <div class="muted-meta">{{ selectedStore.address }}</div>
                <div class="muted-meta">{{ selectedStore.open_hours || '07:30 - 22:30' }}</div>
              </div>
              <div class="field-label">{{ t('app.order.pickupSlotLabel') }}</div>
              <VSelect
                v-model="pickupTimeSlot"
                :options="pickupSlotOptions"
                :searchable="false"
                :prefix-icon="Clock"
              />
            </div>

            <div class="ico-input-wrap">
              <FileText :size="15" class="ico-input-lead" />
              <input
                v-model="orderNote"
                type="text"
                class="m-input has-lead"
                :placeholder="t('app.order.orderNotePh')"
              />
            </div>
          </div>

          <!-- Payment & Loyalty Switch -->
          <div class="m-list-card flow-card">
            <div class="flow-title">{{ t('app.order.paymentMethodLabel') }}</div>
            <div class="pay-tiles">
              <button
                v-for="pm in allowedPayments"
                :key="pm"
                type="button"
                class="pay-tile"
                :class="{ active: paymentMethod === pm }"
                @click="paymentMethod = pm"
              >
                <QrCode v-if="pm === 'BANK_TRANSFER'" :size="16" />
                <Banknote v-else :size="16" />
                <span>{{ pm === 'BANK_TRANSFER' ? t('app.order.payBank') : t('app.order.payCod') }}</span>
              </button>
            </div>

            <div v-if="paymentMethod === 'BANK_TRANSFER'" class="muted-meta">
              {{ t('app.order.vietqrHint') }}
            </div>

            <div
              v-if="appConfig.enable_loyalty_checkout && (member?.available_points || 0) > 0"
              class="loyalty-switch-wrap"
            >
              <label class="loyalty-switch-row">
                <div class="loyalty-copy">
                  <div class="loyalty-title">
                    <Sparkles :size="14" class="loyalty-ico" />
                    <span>
                      {{ t('app.order.usePointsTitle', { pts: formatNumber(member.available_points) }) }}
                    </span>
                  </div>
                  <div class="muted-meta">
                    {{
                      t('app.order.usePointsSub', {
                        amount: formatCurrency(maxRedeemablePoints * 100),
                      })
                    }}
                  </div>
                </div>
                <input v-model="usePointsEnabled" type="checkbox" class="switch-toggle" />
              </label>

              <div v-if="usePointsEnabled" class="custom-pts-row">
                <span class="muted-meta">{{ t('app.order.customPointsLabel') }}</span>
                <input
                  v-model.number="pointsToRedeem"
                  type="number"
                  min="0"
                  :max="maxRedeemablePoints"
                  class="m-input points-inp tabular"
                />
              </div>
            </div>
          </div>

          <!-- Ticket Receipt Summary -->
          <div class="m-ticket">
            <div class="m-ticket-top sum-top">
              <div class="sum-row">
                <span>{{ t('app.order.subtotalLabel') }}</span>
                <span class="tabular">{{ formatCurrency(subtotal) }}</span>
              </div>
              <div v-if="fulfillmentType === 'DELIVERY'" class="sum-row">
                <span>{{ t('app.order.deliveryFeeLabel') }}</span>
                <span class="tabular">
                  {{ deliveryFee === 0 ? t('app.order.freeLabel') : formatCurrency(deliveryFee) }}
                </span>
              </div>
              <div v-if="pointsDiscount > 0" class="sum-row text-emerald">
                <span>{{ t('app.order.discountLabel') }}</span>
                <span class="tabular">-{{ formatCurrency(pointsDiscount) }}</span>
              </div>
            </div>
            <div class="m-ticket-perf" aria-hidden="true" />
            <div class="m-ticket-foot">
              <strong>{{ t('app.order.totalLabel') }}</strong>
              <strong class="tabular total-val">{{ formatCurrency(totalAmount) }}</strong>
            </div>
          </div>

          <div v-if="subtotal < Number(appConfig.min_order_amount || 0)" class="warn-box">
            {{ t('app.order.minOrderWarn', { amount: formatCurrency(appConfig.min_order_amount) }) }}
          </div>

          <button
            type="button"
            class="btn btn-brand btn-touch place-order-btn"
            :class="{ 'is-loading': submitting }"
            :disabled="
              submitting ||
              (!appConfig.enable_delivery && !appConfig.enable_pickup) ||
              subtotal < Number(appConfig.min_order_amount || 0)
            "
            @click="submitOrder()"
          >
            {{
              submitting
                ? t('app.order.placingBtn')
                : `${t('app.order.placeOrderBtn')} • ${formatCurrency(totalAmount)}`
            }}
          </button>
        </div>
      </template>

      <!-- SUB-TAB 3: MY ORDERS -->
      <template v-else>
        <AsyncStateBlock
          v-if="myOrders.length === 0"
          compact
          empty
          :empty-title="t('app.order.ordersEmptyTitle')"
          :empty-description="t('app.order.ordersEmptyDesc')"
        >
          <button type="button" class="btn btn-brand pressable" @click="subTab = 'menu'">
            {{ t('app.order.goMenuBtn') }}
          </button>
        </AsyncStateBlock>

        <div v-else class="orders-list">
          <!-- Search & Status Filter Bar -->
          <div class="orders-toolbar">
            <div class="orders-search-wrap">
              <Search :size="15" class="orders-search-ico" aria-hidden="true" />
              <input
                v-model="orderSearchQuery"
                type="search"
                class="orders-search-input"
                :placeholder="t('app.order.orderSearchPlaceholder')"
                :aria-label="t('app.order.orderSearchPlaceholder')"
              />
              <button
                v-if="orderSearchQuery"
                type="button"
                class="orders-search-clear"
                :aria-label="t('common.close')"
                @click="orderSearchQuery = ''"
              >
                <X :size="14" />
              </button>
            </div>

            <div class="orders-filter-strip" role="tablist">
              <button
                v-for="f in ORDER_STATUS_FILTERS"
                :key="f.key"
                type="button"
                class="orders-filter-chip"
                :class="{ active: orderStatusFilter === f.key }"
                @click="orderStatusFilter = f.key"
              >
                <span>{{ f.label }}</span>
                <span class="orders-chip-count tabular">{{ f.count }}</span>
              </button>
            </div>
          </div>

          <AsyncStateBlock
            v-if="filteredOrders.length === 0"
            compact
            empty
            :empty-title="t('app.order.ordersFilterEmptyTitle')"
            :empty-description="t('app.order.ordersFilterEmptyDesc')"
          >
            <button type="button" class="btn btn-secondary pressable" @click="resetOrderFilters()">
              {{ t('app.order.resetOrderFilterBtn') }}
            </button>
          </AsyncStateBlock>

          <template v-else>
            <div class="orders-count-bar tabular">
              {{
                t('app.order.ordersShowingCount', {
                  shown: visibleOrders.length,
                  total: filteredOrders.length,
                })
              }}
            </div>

            <article
              v-for="ord in visibleOrders"
              :key="ord.id"
              class="m-ticket order-compact-card"
              @click="selectedOrder = ord"
            >
              <div class="m-ticket-top order-compact-top">
                <div class="order-head">
                  <div>
                    <div class="order-code mono">{{ ord.order_code }}</div>
                    <div class="order-store">
                      {{ ord.store_name }} • {{ orderElapsedLabel(ord.created_at) }}
                    </div>
                  </div>
                  <BaseBadge :tone="statusTone(ord.status)">{{ statusLabel(ord.status) }}</BaseBadge>
                </div>

                <div class="order-compact-summary">
                  <span class="order-compact-items">{{ formatOrderItemsSummary(ord) }}</span>
                  <strong class="order-total tabular">{{ formatCurrency(ord.total_amount) }}</strong>
                </div>
              </div>

              <div class="m-ticket-perf" aria-hidden="true" />

              <div class="m-ticket-foot order-compact-foot">
                <div class="order-meta">
                  <BaseBadge tone="indigo">
                    {{
                      ord.fulfillment_type === 'DELIVERY'
                        ? t('app.order.deliveryBtn')
                        : t('app.order.pickupBtn')
                    }}
                  </BaseBadge>
                  <span v-if="ord.points_earned > 0" class="pts-earn">
                    {{ t('app.order.pointsEarnedLabel', { pts: formatNumber(ord.points_earned) }) }}
                  </span>
                </div>

                <div class="order-compact-actions" @click.stop>
                  <button
                    type="button"
                    class="btn btn-outline act-btn"
                    @click="selectedOrder = ord"
                  >
                    {{ t('app.order.orderDetailBtn') }}
                  </button>
                  <button type="button" class="btn btn-outline act-btn" @click="reorder(ord)">
                    <RotateCcw :size="13" />
                    <span>{{ t('app.order.reorderBtn') }}</span>
                  </button>
                  <button
                    v-if="ord.status === 'PENDING'"
                    type="button"
                    class="btn btn-danger act-btn"
                    :disabled="cancellingId === ord.id"
                    @click="cancelOrder(ord)"
                  >
                    {{ t('app.order.cancelOrderBtn') }}
                  </button>
                </div>
              </div>
            </article>

            <button
              v-if="remainingOrdersCount > 0"
              type="button"
              class="btn btn-secondary btn-touch pressable"
              style="width: 100%"
              @click="orderDisplayLimit += ORDER_PAGE_SIZE"
            >
              {{
                t('app.order.loadMoreOrdersBtn', {
                  count: Math.min(ORDER_PAGE_SIZE, remainingOrdersCount),
                })
              }}
            </button>
          </template>
        </div>

        <!-- Order Full Detail Bottom Sheet (Stepper, Address, Items & QR) -->
        <BaseBottomSheet
          :open="Boolean(selectedOrder)"
          :title="selectedOrder ? selectedOrder.order_code : t('app.order.orderSheetTitle')"
          @close="selectedOrder = null"
        >
          <div v-if="selectedOrder" class="order-detail-sheet">
            <div class="order-head">
              <div class="order-store">
                {{ selectedOrder.store_name }} • {{ orderElapsedLabel(selectedOrder.created_at) }}
              </div>
              <BaseBadge :tone="statusTone(selectedOrder.status)">
                {{ statusLabel(selectedOrder.status) }}
              </BaseBadge>
            </div>

            <div v-if="selectedOrder.status !== 'CANCELLED'" class="stepper-wrap">
              <div class="stepper-rail">
                <div
                  class="stepper-rail-fill"
                  :style="{ width: `${orderProgressPct(selectedOrder)}%` }"
                />
              </div>
              <div class="progress-steps">
                <div
                  v-for="st in orderStepsFor(selectedOrder)"
                  :key="st.key"
                  class="step-node"
                  :class="{ past: st.past, current: st.current }"
                >
                  <span class="step-dot">
                    <Check v-if="st.past" :size="10" />
                    <span v-else-if="st.current" class="step-inner-dot" />
                  </span>
                  <span class="step-lbl">{{ st.label }}</span>
                </div>
              </div>
            </div>

            <div class="order-recipient-box">
              <MapPin
                v-if="selectedOrder.fulfillment_type === 'DELIVERY'"
                :size="14"
                class="rec-ico"
              />
              <Store v-else :size="14" class="rec-ico" />
              <div class="rec-copy">
                <template v-if="selectedOrder.fulfillment_type === 'DELIVERY'">
                  <div class="rec-top">
                    {{ selectedOrder.recipient_name }} • {{ selectedOrder.recipient_phone }}
                  </div>
                  <div class="rec-sub">{{ selectedOrder.delivery_address }}</div>
                </template>
                <template v-else>
                  <div class="rec-top">{{ t('app.order.pickupBtn') }}</div>
                  <div class="rec-sub">{{ selectedOrder.pickup_time_slot || 'ASAP' }}</div>
                </template>
              </div>
            </div>

            <div class="order-items">
              <div v-for="item in selectedOrder.items || []" :key="item.id" class="order-item-row">
                <img
                  v-if="!brokenImgIds.has(item.sku_id)"
                  :src="resolveSkuImageUrl({ name: item.sku_name, image_url: item.image_url })"
                  :alt="item.sku_name"
                  class="order-item-thumb"
                  @error="onImgError(item.sku_id)"
                />
                <div class="order-item-copy">
                  <span>{{ item.quantity }}x {{ item.sku_name }}</span>
                  <em v-if="item.note" class="muted-meta">({{ item.note }})</em>
                </div>
                <span class="tabular order-item-price">{{ formatCurrency(item.line_total) }}</span>
              </div>
            </div>

            <div
              v-if="
                selectedOrder.fulfillment_type === 'PICKUP' &&
                selectedOrder.pickup_code &&
                !['COMPLETED', 'CANCELLED'].includes(selectedOrder.status)
              "
              class="pickup-qr-box"
            >
              <BaseQrView
                :value="selectedOrder.pickup_code"
                :size="112"
                :caption="selectedOrder.pickup_code"
              />
              <div class="pickup-qr-hint">{{ t('app.order.pickupQrCaption') }}</div>
            </div>

            <div
              v-if="
                selectedOrder.payment_method === 'BANK_TRANSFER' &&
                selectedOrder.payment_status !== 'PAID' &&
                !['COMPLETED', 'CANCELLED'].includes(selectedOrder.status)
              "
              class="pickup-qr-box"
            >
              <BaseQrView
                :value="`VIETQR|${selectedOrder.order_code}|${selectedOrder.total_amount}`"
                :size="112"
                :caption="selectedOrder.order_code"
              />
              <div class="pickup-qr-hint">
                {{
                  t('app.order.vietqrPayCaption', {
                    amount: formatCurrency(selectedOrder.total_amount),
                    code: selectedOrder.order_code,
                  })
                }}
              </div>
            </div>

            <div class="order-foot">
              <div class="order-meta">
                <span v-if="selectedOrder.points_earned > 0" class="pts-earn">
                  {{
                    t('app.order.pointsEarnedLabel', {
                      pts: formatNumber(selectedOrder.points_earned),
                    })
                  }}
                </span>
                <span v-if="selectedOrder.points_redeemed > 0" class="pts-redeem">
                  {{
                    t('app.order.pointsRedeemedLabel', {
                      pts: formatNumber(selectedOrder.points_redeemed),
                    })
                  }}
                </span>
              </div>
              <strong class="order-total tabular">
                {{ formatCurrency(selectedOrder.total_amount) }}
              </strong>
            </div>

            <div class="order-actions-row">
              <button
                type="button"
                class="btn btn-outline act-btn pressable"
                @click="reorder(selectedOrder)"
              >
                <RotateCcw :size="13" />
                <span>{{ t('app.order.reorderBtn') }}</span>
              </button>
              <button
                v-if="selectedOrder.status === 'PENDING'"
                type="button"
                class="btn btn-danger act-btn pressable"
                :disabled="cancellingId === selectedOrder.id"
                @click="cancelOrder(selectedOrder)"
              >
                {{ t('app.order.cancelOrderBtn') }}
              </button>
            </div>
          </div>
        </BaseBottomSheet>
      </template>

      <!-- Nearest Store Picker Sheet -->
      <BaseBottomSheet
        :open="storeSheetOpen"
        :title="t('app.order.chooseStoreTitle')"
        @close="storeSheetOpen = false"
      >
        <div class="store-sheet-list">
          <button
            v-for="s in stores"
            :key="s.id"
            type="button"
            class="store-option"
            :class="{ active: s.id === selectedStoreId }"
            @click="selectStore(s.id)"
          >
            <div class="store-opt-top">
              <strong>{{ s.name }}</strong>
              <BaseBadge v-if="s.distance_km != null" tone="indigo">
                {{ t('app.order.distanceKm', { km: s.distance_km }) }}
              </BaseBadge>
            </div>
            <div class="store-opt-sub">{{ s.address }}</div>
            <div class="store-opt-sub">{{ s.open_hours || '07:30 - 22:30' }}</div>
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

.seg-count {
  margin-left: 0.2857rem;
  padding: 0.0714rem 0.3571rem;
  border-radius: var(--radius-full);
  background: var(--brand-primary);
  color: var(--text-on-brand);
  font-size: 0.7143rem;
  font-weight: 700;
}

.seg-flex {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.3571rem;
}

.store-card {
  padding: 0.7857rem 0.8571rem;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.store-head-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
}

.store-title-wrap {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  min-width: 0;
  flex: 1;
}

.store-ico-box {
  width: 2rem;
  height: 2rem;
  border-radius: 0.5714rem;
  background: var(--brand-soft);
  color: var(--brand-primary);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.store-name {
  font-size: var(--m-font-body);
  font-weight: 700;
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.store-details-block {
  display: flex;
  flex-direction: column;
  gap: 0.3571rem;
}

.store-sub {
  font-size: var(--m-font-meta);
  color: var(--text-secondary);
  line-height: 1.35;
}

.store-pills-row {
  display: flex;
  flex-wrap: wrap;
  gap: 0.3571rem;
}

.store-meta-pill {
  display: inline-flex;
  align-items: center;
  gap: 0.2143rem;
  padding: 0.1429rem 0.5rem;
  border-radius: var(--radius-full);
  background: var(--bg-subtle);
  color: var(--text-secondary);
  font-size: 0.75rem;
  font-weight: 600;
}

.store-meta-pill.accent {
  background: var(--brand-soft);
  color: var(--brand-primary);
}

.locate-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.2857rem;
  padding: 0.4286rem 0.7143rem;
  border-radius: 0.6429rem;
  border: 0.0714rem solid var(--border-strong);
  background: var(--bg-subtle);
  color: var(--text-primary);
  font-size: var(--m-font-meta);
  font-weight: 600;
  cursor: pointer;
  flex-shrink: 0;
}

.search-wrap {
  position: relative;
  display: flex;
  align-items: center;
}

.search-ico {
  position: absolute;
  left: 0.8571rem;
  color: var(--text-muted);
  pointer-events: none;
}

.search-clear {
  position: absolute;
  right: 0.6429rem;
  width: 1.5rem;
  height: 1.5rem;
  border: none;
  border-radius: var(--radius-full);
  background: var(--bg-muted);
  color: var(--text-secondary);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
}

.search-input {
  width: 100%;
  height: var(--control-height);
  padding: 0 2.2857rem 0 2.4286rem;
  border-radius: 0.6429rem;
  border: 0.0714rem solid var(--border-strong);
  background: var(--bg-surface);
  color: var(--text-primary);
  font-size: var(--m-font-body);
}

.cat-scroll {
  display: flex;
  gap: 0.4286rem;
  overflow-x: auto;
  scrollbar-width: none;
  padding-bottom: 0.1429rem;
}

.cat-scroll::-webkit-scrollbar {
  display: none;
}

.cat-chip {
  padding: 0.3929rem 0.8571rem;
  border-radius: var(--radius-full);
  border: 0.0714rem solid var(--m-card-border);
  background: var(--bg-surface);
  color: var(--text-secondary);
  font-size: var(--m-font-meta);
  font-weight: 600;
  white-space: nowrap;
  cursor: pointer;
  box-shadow: var(--m-card-shadow);
  transition:
    transform 160ms var(--spring-bounce),
    background-color var(--duration-fast) ease,
    color var(--duration-fast) ease;
}

.cat-chip:active {
  transform: scale(0.94);
}

.cat-chip.active {
  background: var(--brand-primary);
  border-color: var(--brand-primary);
  color: var(--text-on-brand);
}

.sku-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.7143rem;
}

.sku-card {
  background: var(--bg-surface);
  border: 0.0714rem solid var(--m-card-border);
  border-radius: var(--radius-mobile-card);
  overflow: hidden;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  box-shadow: var(--m-card-shadow), var(--m-neu-inset);
  transition:
    transform 180ms var(--spring-bounce),
    box-shadow 200ms var(--spring),
    border-color var(--duration-fast) ease;
}

.sku-card:active {
  transform: scale(0.97);
}

.sku-card.in-cart {
  border-color: var(--brand-primary);
}

.sku-card.is-out {
  opacity: 0.65;
}

.sku-media {
  position: relative;
  width: 100%;
  aspect-ratio: 4 / 3;
  background: var(--bg-subtle);
  overflow: hidden;
}

.sku-photo {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
  transition: transform 280ms var(--spring);
}

.sku-card:hover .sku-photo {
  transform: scale(1.05);
}

.sku-media-fallback {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--text-muted);
}

.sku-bonus-pill {
  position: absolute;
  top: 0.4286rem;
  left: 0.4286rem;
  display: inline-flex;
  align-items: center;
  gap: 0.2143rem;
  padding: 0.1429rem 0.4286rem;
  border-radius: var(--radius-full);
  background: var(--emerald-600);
  color: var(--color-white);
  font-size: 0.6786rem;
  font-weight: 700;
}

.sku-stock-pill {
  position: absolute;
  top: 0.4286rem;
  right: 0.4286rem;
  padding: 0.1429rem 0.4286rem;
  border-radius: var(--radius-full);
  background: var(--alpha-ink-52);
  color: var(--color-white);
  font-size: 0.6786rem;
  font-weight: 600;
}

.sku-body {
  padding: 0.5714rem 0.6429rem 0.2857rem;
  display: flex;
  flex-direction: column;
  gap: 0.2143rem;
  flex: 1;
}

.sku-name {
  font-size: 0.9286rem;
  font-weight: 700;
  color: var(--text-primary);
  line-height: 1.3;
}

.sku-desc {
  font-size: 0.75rem;
  color: var(--text-muted);
  line-height: 1.35;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.sku-foot {
  padding: 0.4286rem 0.6429rem 0.6429rem;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.3571rem;
}

.sku-price {
  font-size: 0.9286rem;
  font-weight: 700;
  color: var(--brand-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 100%;
}

.sku-add-btn {
  width: 2.1429rem;
  height: 2.1429rem;
  margin-left: auto;
  flex-shrink: 0;
  border-radius: 0.5714rem;
  border: none;
  background: var(--brand-primary);
  color: var(--text-on-brand);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
}

.sku-add-btn:disabled {
  background: var(--bg-muted);
  color: var(--text-disabled);
  cursor: not-allowed;
}

.sku-stepper {
  display: inline-flex;
  align-items: center;
  margin-left: auto;
  flex-shrink: 0;
  max-width: 100%;
  gap: 0.2857rem;
}

.step-btn {
  width: 1.7143rem;
  height: 1.7143rem;
  flex-shrink: 0;
  border-radius: 0.4286rem;
  border: 0.0714rem solid var(--border-strong);
  background: var(--bg-surface);
  color: var(--text-primary);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
}

.step-btn.primary {
  background: var(--brand-primary);
  border-color: var(--brand-primary);
  color: var(--text-on-brand);
}

.step-val {
  min-width: 1.1429rem;
  padding: 0 0.1429rem;
  text-align: center;
  font-size: 0.8571rem;
  font-weight: 700;
}

.cart-bar {
  position: sticky;
  bottom: 0.4286rem;
  z-index: var(--z-sticky);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.7143rem;
  padding: 0.5714rem 0.7857rem;
  border-radius: 0.8571rem;
  background: var(--slate-900);
  color: var(--color-white);
  box-shadow: var(--shadow-float);
}

.cart-bar-info {
  display: flex;
  align-items: center;
  gap: 0.5714rem;
  cursor: pointer;
  min-width: 0;
}

.cart-bar-thumbs {
  display: flex;
  align-items: center;
  flex-shrink: 0;
}

.cart-bar-thumb {
  width: 2.2857rem;
  height: 2.2857rem;
  border-radius: 0.6429rem;
  border: 0.1429rem solid var(--slate-900);
  object-fit: cover;
  background: var(--bg-surface);
  flex-shrink: 0;
  box-sizing: border-box;
}

.cart-bar-thumb + .cart-bar-thumb,
.cart-bar-thumb + .cart-bar-more {
  margin-left: -0.6429rem;
}

.cart-bar-thumb--fallback {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: var(--slate-800);
  color: var(--color-white);
}

.cart-bar-more {
  min-width: 2rem;
  height: 2.2857rem;
  padding: 0 0.3571rem;
  border-radius: 0.6429rem;
  border: 0.1429rem solid var(--slate-900);
  background: var(--slate-700);
  color: var(--color-white);
  font-size: 0.7143rem;
  font-weight: 700;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  box-sizing: border-box;
}

.cart-bar-copy {
  display: flex;
  flex-direction: column;
  line-height: 1.2;
}

.cart-bar-cnt {
  font-size: 0.75rem;
  color: var(--slate-300);
}

.cart-go-btn {
  height: var(--m-btn-sm-h);
  padding: 0 0.9286rem;
}

.cart-flow,
.orders-list,
.store-sheet-list {
  display: flex;
  flex-direction: column;
  gap: 0.7143rem;
}

.orders-toolbar {
  display: flex;
  flex-direction: column;
  gap: 0.5714rem;
}

.orders-search-wrap {
  position: relative;
  display: flex;
  align-items: center;
}

.orders-search-ico {
  position: absolute;
  left: 0.7857rem;
  color: var(--text-muted);
  pointer-events: none;
}

.orders-search-input {
  width: 100%;
  height: 2.7143rem;
  padding: 0 2.2857rem 0 2.2857rem;
  border-radius: var(--radius-lg);
  border: 0.0714rem solid var(--border-color);
  background: var(--bg-surface);
  color: var(--text-primary);
  font-size: 0.9286rem;
  font-family: inherit;
}

.orders-search-input:focus {
  outline: none;
  border-color: var(--brand-primary);
}

.orders-search-clear {
  position: absolute;
  right: 0.5rem;
  width: 1.7143rem;
  height: 1.7143rem;
  border-radius: var(--radius-full);
  border: none;
  background: var(--bg-muted);
  color: var(--text-secondary);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
}

.orders-filter-strip {
  display: flex;
  gap: 0.4286rem;
  overflow-x: auto;
  padding-bottom: 0.1429rem;
  scrollbar-width: none;
}

.orders-filter-strip::-webkit-scrollbar {
  display: none;
}

.orders-filter-chip {
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
  padding: 0.3571rem 0.7143rem;
  border-radius: var(--radius-full);
  border: 0.0714rem solid var(--border-color);
  background: var(--bg-surface);
  color: var(--text-secondary);
  font-size: 0.8214rem;
  font-weight: 600;
  white-space: nowrap;
  cursor: pointer;
  flex-shrink: 0;
}

.orders-filter-chip.active {
  background: var(--brand-primary);
  border-color: var(--brand-primary);
  color: var(--color-white);
}

.orders-chip-count {
  font-size: 0.75rem;
  opacity: 0.85;
}

.orders-count-bar {
  font-size: 0.7857rem;
  color: var(--text-muted);
  font-weight: 600;
}

.order-compact-card {
  cursor: pointer;
}

.order-compact-top {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.order-compact-summary {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 0.5714rem;
}

.order-compact-items {
  font-size: 0.8571rem;
  color: var(--text-secondary);
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.order-compact-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  flex-wrap: wrap;
}

.order-compact-actions {
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
}

.order-compact-actions .act-btn {
  flex: 0 0 auto;
  height: 1.9286rem;
  min-height: 1.9286rem;
  padding: 0 0.6429rem;
  font-size: 0.7857rem;
  border-radius: var(--radius-sm);
}

.order-detail-sheet {
  display: flex;
  flex-direction: column;
  gap: 0.8571rem;
}

.card-head-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  padding: 0.7857rem 0.8571rem;
  border-bottom: 0.0714rem solid var(--border-subtle);
}

.flow-title {
  font-size: var(--m-font-body);
  font-weight: 700;
  color: var(--text-primary);
}

.flow-head-actions {
  display: inline-flex;
  align-items: center;
  gap: 0.7143rem;
}

.ghost-act-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.2143rem;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  font-size: var(--m-font-meta);
  font-weight: 600;
  cursor: pointer;
  padding: 0.2143rem 0.3571rem;
  border-radius: 0.4286rem;
}

.ghost-act-btn.danger {
  color: var(--rose-600);
}

.cart-row-block {
  border-bottom: 0.0714rem solid var(--border-subtle);
}

.cart-row-block:last-child {
  border-bottom: none;
}

.cart-row {
  display: flex;
  align-items: center;
  gap: 0.7143rem;
  padding: 0.7857rem 0.8571rem;
}

.cart-thumb {
  width: 3.5714rem;
  height: 3.5714rem;
  border-radius: 0.6429rem;
  object-fit: cover;
  flex-shrink: 0;
  border: 0.0714rem solid var(--border-subtle);
}

.cart-thumb-fallback {
  background: var(--bg-subtle);
  color: var(--text-muted);
  display: flex;
  align-items: center;
  justify-content: center;
}

.cart-row-info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 0.2143rem;
}

.note-toggle-pill {
  align-self: flex-start;
  display: inline-flex;
  align-items: center;
  gap: 0.2143rem;
  padding: 0.1429rem 0.5rem;
  border-radius: var(--radius-full);
  border: 0.0714rem dashed var(--border-strong);
  background: var(--bg-subtle);
  color: var(--text-secondary);
  font-size: 0.7143rem;
  font-weight: 600;
  cursor: pointer;
}

.note-toggle-pill.active {
  border-style: solid;
  border-color: var(--brand-primary);
  background: var(--brand-soft);
  color: var(--brand-primary);
}

.unified-stepper {
  display: inline-flex;
  align-items: center;
  height: 2.1429rem;
  border-radius: 0.5714rem;
  border: 0.0714rem solid var(--border-strong);
  background: var(--bg-surface);
  overflow: hidden;
  flex-shrink: 0;
}

.u-step-btn {
  width: 2rem;
  height: 100%;
  border: none;
  background: transparent;
  color: var(--text-primary);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
}

.u-step-btn.is-remove {
  color: var(--rose-600);
}

.u-step-val {
  min-width: 1.5714rem;
  text-align: center;
  font-size: 0.8571rem;
  font-weight: 700;
  border-left: 0.0714rem solid var(--border-subtle);
  border-right: 0.0714rem solid var(--border-subtle);
  line-height: 2.1429rem;
}

.note-drawer {
  padding: 0 0.8571rem 0.7857rem;
  display: flex;
  flex-direction: column;
  gap: 0.4286rem;
}

.note-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 0.3571rem;
}

.note-chip {
  padding: 0.2143rem 0.5714rem;
  border-radius: 0.5rem;
  border: 0.0714rem solid var(--border-color);
  background: var(--bg-subtle);
  color: var(--text-secondary);
  font-size: var(--text-xs);
  font-weight: 600;
  cursor: pointer;
}

.note-chip.active {
  background: var(--brand-soft);
  border-color: var(--brand-primary);
  color: var(--brand-primary);
}

.note-input {
  width: 100%;
  height: 2.4286rem;
  padding: 0 0.7143rem;
  border-radius: 0.5714rem;
  border: 0.0714rem solid var(--border-strong);
  background: var(--bg-surface);
  font-size: var(--m-font-meta);
  color: var(--text-primary);
}

.flow-card {
  padding: 0.8571rem;
  display: flex;
  flex-direction: column;
  gap: 0.7143rem;
  overflow: visible;
}

.serving-hint,
.pickup-store-box {
  display: flex;
  align-items: flex-start;
  gap: 0.4286rem;
  padding: 0.6429rem 0.7857rem;
  border-radius: 0.8571rem;
  background: var(--bg-subtle);
  font-size: var(--m-font-meta);
  color: var(--text-secondary);
}

.pickup-store-box {
  flex-direction: column;
  gap: 0.1429rem;
}

.serving-ico {
  color: var(--brand-primary);
  flex-shrink: 0;
  margin-top: 0.1429rem;
}

.form-stack {
  display: flex;
  flex-direction: column;
  gap: 0.5714rem;
}

.ico-input-wrap {
  position: relative;
  display: flex;
  align-items: center;
}

.flex-1 {
  flex: 1;
  min-width: 0;
}

.ico-input-lead {
  position: absolute;
  left: 0.8571rem;
  color: var(--text-muted);
  pointer-events: none;
}

.m-input {
  width: 100%;
  height: 2.9286rem;
  padding: 0 0.8571rem;
  border-radius: 0.8571rem;
  border: 0.0714rem solid var(--border-color);
  background: var(--bg-subtle);
  color: var(--text-primary);
  font-size: var(--m-font-body);
  transition:
    border-color var(--duration-fast) ease,
    background-color var(--duration-fast) ease,
    box-shadow var(--duration-fast) ease;
}

.m-input:focus {
  outline: none;
  background: var(--bg-surface);
  border-color: var(--brand-primary);
  box-shadow: var(--shadow-focus-orange);
}

.ico-input-wrap.is-textarea {
  align-items: flex-start;
}

.ico-input-wrap.is-textarea .ico-input-lead {
  top: 0.8571rem;
}

.m-textarea {
  height: auto;
  min-height: 3.9rem;
  padding-top: 0.6429rem;
  padding-bottom: 0.6429rem;
  line-height: 1.45;
  font-family: inherit;
  resize: none;
  field-sizing: content;
}

.m-input.has-lead {
  padding-left: 2.4286rem;
}

.m-input.is-invalid {
  border-color: var(--rose-500);
  box-shadow: var(--shadow-focus-rose);
}

.preset-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
}

.gps-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.2857rem;
  height: 1.8571rem;
  padding: 0 0.65rem;
  border-radius: 64rem;
  border: 0.0714rem solid color-mix(in srgb, var(--brand-primary) 28%, transparent);
  background: color-mix(in srgb, var(--brand-primary) 8%, transparent);
  color: var(--brand-primary);
  font-size: 0.7857rem;
  font-weight: 600;
  white-space: nowrap;
  cursor: pointer;
  transition: transform 160ms var(--spring-bounce);
}

.gps-btn:active {
  transform: scale(0.95);
}

.preset-wrap {
  display: flex;
  flex-direction: column;
  gap: 0.3571rem;
}

.addr-preset-list {
  display: flex;
  flex-direction: column;
  gap: 0.3571rem;
}

.addr-preset-row {
  display: flex;
  align-items: flex-start;
  gap: 0.4286rem;
  padding: 0.5714rem 0.7857rem;
  border-radius: 0.8571rem;
  border: 0.0714rem solid var(--border-subtle);
  background: var(--bg-subtle);
  color: var(--text-secondary);
  font-size: 0.7857rem;
  line-height: 1.35;
  text-align: left;
  cursor: pointer;
  transition:
    transform 160ms var(--spring-bounce),
    border-color var(--duration-fast) ease,
    background-color var(--duration-fast) ease;
}

.addr-preset-row:active {
  transform: scale(0.985);
}

.addr-preset-row.active {
  border-color: var(--brand-primary);
  background: var(--brand-soft);
  color: var(--text-primary);
  font-weight: 600;
}

.preset-pin {
  flex-shrink: 0;
  margin-top: 0.1429rem;
  color: var(--brand-primary);
}

.ship-progress-box {
  display: flex;
  flex-direction: column;
  gap: 0.3571rem;
}

.ship-hint {
  font-size: var(--m-font-meta);
  color: var(--emerald-700);
  font-weight: 600;
}

.ship-track {
  width: 100%;
  height: 0.2857rem;
  border-radius: var(--radius-full);
  background: var(--bg-muted);
  overflow: hidden;
}

.ship-fill {
  height: 100%;
  background: var(--emerald-600);
  border-radius: var(--radius-full);
  transition: width 220ms ease;
}

.pay-tiles {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 0.5rem;
}

.pay-tile {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.3571rem;
  height: 2.7143rem;
  padding: 0 0.6429rem;
  border-radius: 0.6429rem;
  border: 0.0714rem solid var(--border-strong);
  background: var(--bg-surface);
  color: var(--text-secondary);
  font-size: var(--m-font-meta);
  font-weight: 600;
  cursor: pointer;
}

.pay-tile.active {
  border-color: var(--brand-primary);
  background: var(--brand-soft);
  color: var(--brand-primary);
  font-weight: 700;
}

.loyalty-switch-wrap {
  padding-top: 0.5714rem;
  border-top: 0.0714rem dashed var(--border-color);
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.loyalty-switch-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.7143rem;
  cursor: pointer;
}

.loyalty-copy {
  min-width: 0;
  flex: 1;
}

.loyalty-title {
  display: inline-flex;
  align-items: center;
  gap: 0.2857rem;
  font-size: var(--m-font-meta);
  font-weight: 700;
  color: var(--text-primary);
}

.loyalty-ico {
  color: var(--brand-primary);
}

.custom-pts-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
}

.points-inp {
  width: 6.4286rem;
  height: 2.4286rem;
  text-align: right;
}

.sum-top {
  display: flex;
  flex-direction: column;
  gap: 0.3571rem;
}

.sum-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: var(--m-font-meta);
  color: var(--text-secondary);
}

.total-val {
  font-size: 1.0714rem;
  color: var(--brand-primary);
}

.place-order-btn {
  width: 100%;
  height: 3.2857rem;
  border-radius: 0.7143rem;
}

.muted-meta {
  font-size: var(--m-font-meta);
  color: var(--text-secondary);
}

.field-label {
  font-size: var(--m-font-meta);
  font-weight: 700;
  color: var(--text-secondary);
}

.warn-box {
  padding: 0.5714rem 0.7857rem;
  border-radius: 0.6429rem;
  background: var(--amber-50);
  border: 0.0714rem solid var(--amber-border);
  color: var(--amber-800);
  font-size: var(--m-font-meta);
}

.order-top {
  display: flex;
  flex-direction: column;
  gap: 0.5714rem;
}

.order-head,
.order-foot,
.store-opt-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
}

.order-code {
  font-size: var(--m-font-body);
  font-weight: 700;
  color: var(--text-primary);
}

.order-store {
  font-size: var(--m-font-meta);
  color: var(--text-secondary);
}

.stepper-wrap {
  position: relative;
  padding: 0.2857rem 0;
}

.stepper-rail {
  position: absolute;
  left: 10%;
  right: 10%;
  top: 0.8571rem;
  height: 0.1429rem;
  background: var(--bg-muted);
  border-radius: var(--radius-full);
  overflow: hidden;
}

.stepper-rail-fill {
  height: 100%;
  background: var(--brand-primary);
  transition: width 240ms ease;
}

.progress-steps {
  position: relative;
  z-index: 1;
  display: grid;
  grid-template-columns: repeat(5, minmax(0, 1fr));
  gap: 0.2143rem;
}

.step-node {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.2857rem;
  text-align: center;
}

.step-dot {
  width: 1.2857rem;
  height: 1.2857rem;
  border-radius: var(--radius-full);
  background: var(--bg-surface);
  border: 0.1071rem solid var(--border-strong);
  color: var(--color-white);
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.step-node.past .step-dot {
  background: var(--emerald-600);
  border-color: var(--emerald-600);
}

.step-node.current .step-dot {
  background: var(--bg-surface);
  border: 0.1429rem solid var(--brand-primary);
  box-shadow: 0 0 0 0.2143rem var(--brand-soft);
}

.step-inner-dot {
  width: 0.4286rem;
  height: 0.4286rem;
  border-radius: var(--radius-full);
  background: var(--brand-primary);
}

.step-lbl {
  font-size: 0.6786rem;
  color: var(--text-muted);
  line-height: 1.15;
}

.step-node.past .step-lbl,
.step-node.current .step-lbl {
  color: var(--text-primary);
  font-weight: 700;
}

.order-recipient-box {
  display: flex;
  align-items: flex-start;
  gap: 0.5rem;
  padding: 0.5714rem 0.7143rem;
  border-radius: 0.6429rem;
  background: var(--bg-subtle);
}

.rec-ico {
  color: var(--brand-primary);
  flex-shrink: 0;
  margin-top: 0.1429rem;
}

.rec-copy {
  min-width: 0;
  flex: 1;
}

.rec-top {
  font-size: var(--m-font-meta);
  font-weight: 700;
  color: var(--text-primary);
}

.rec-sub {
  font-size: var(--m-font-meta);
  color: var(--text-secondary);
  margin-top: 0.1429rem;
  line-height: 1.35;
}

.order-items {
  display: flex;
  flex-direction: column;
  gap: 0.4286rem;
  padding-top: 0.4286rem;
  border-top: 0.0714rem dashed var(--border-color);
}

.order-item-row {
  display: flex;
  align-items: center;
  gap: 0.5714rem;
  font-size: var(--m-font-meta);
}

.order-item-thumb {
  width: 2.5714rem;
  height: 2.5714rem;
  border-radius: 0.5rem;
  object-fit: cover;
  flex-shrink: 0;
}

.order-item-copy {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
}

.order-item-price {
  font-weight: 600;
  color: var(--text-primary);
}

.pickup-qr-box {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.3571rem;
  padding: 0.5rem;
  border-radius: 0.6429rem;
  background: var(--bg-subtle);
}

.pickup-qr-hint {
  font-size: var(--m-font-meta);
  color: var(--text-secondary);
  text-align: center;
}

.order-foot-col {
  flex-direction: column;
  align-items: stretch;
  gap: 0.5714rem;
}

.order-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.3571rem;
}

.pts-earn {
  font-size: var(--m-font-meta);
  font-weight: 600;
  color: var(--emerald-700);
}

.pts-redeem {
  font-size: var(--m-font-meta);
  font-weight: 600;
  color: var(--brand-primary);
}

.order-total {
  font-size: var(--m-font-body);
  color: var(--brand-primary);
}

.order-actions-row {
  display: flex;
  gap: 0.5rem;
}

.act-btn {
  flex: 1;
  height: var(--m-btn-sm-h);
}

.store-option {
  text-align: left;
  padding: 0.7857rem;
  border-radius: 0.6429rem;
  border: 0.0714rem solid var(--border-color);
  background: var(--bg-surface);
  cursor: pointer;
}

.store-option.active {
  border-color: var(--brand-primary);
  background: var(--brand-soft);
}

.store-opt-sub {
  font-size: var(--m-font-meta);
  color: var(--text-secondary);
  margin-top: 0.2143rem;
}

@media (max-width: 21.5rem) {
  .sku-grid {
    grid-template-columns: 1fr;
  }
}
</style>
