import { computed, reactive } from 'vue'

export const cartStore = reactive({
  tenantId: null,
  itemsBySku: {},
  deliveryProfile: {
    recipientName: '',
    recipientPhone: '',
    deliveryAddress: '',
  },
})

function cartKey(tenantId) {
  return `primera_app_cart_v1_${tenantId || 'default'}`
}

function profileKey(tenantId) {
  return `primera_app_delivery_v1_${tenantId || 'default'}`
}

function persistCart(tenantId) {
  if (typeof window === 'undefined' || !window.localStorage) return
  try {
    window.localStorage.setItem(cartKey(tenantId || cartStore.tenantId), JSON.stringify(cartStore.itemsBySku))
  } catch {
    // Ignore storage quota errors
  }
}

export function saveDeliveryProfile(tenantId, profile) {
  Object.assign(cartStore.deliveryProfile, profile)
  if (typeof window === 'undefined' || !window.localStorage) return
  try {
    window.localStorage.setItem(
      profileKey(tenantId || cartStore.tenantId),
      JSON.stringify(cartStore.deliveryProfile)
    )
  } catch {
    // Ignore storage quota errors
  }
}

export function loadCartForTenant(tenantId) {
  if (!tenantId) return
  cartStore.tenantId = tenantId
  if (typeof window === 'undefined' || !window.localStorage) return
  try {
    const raw = window.localStorage.getItem(cartKey(tenantId))
    cartStore.itemsBySku = raw ? JSON.parse(raw) : {}
  } catch {
    cartStore.itemsBySku = {}
  }
  try {
    const rawProf = window.localStorage.getItem(profileKey(tenantId))
    if (rawProf) {
      const parsed = JSON.parse(rawProf)
      cartStore.deliveryProfile.recipientName = parsed.recipientName || ''
      cartStore.deliveryProfile.recipientPhone = parsed.recipientPhone || ''
      cartStore.deliveryProfile.deliveryAddress = parsed.deliveryAddress || ''
    }
  } catch {
    // Ignore parse errors
  }
}

export function getCartQty(skuId) {
  return cartStore.itemsBySku[skuId]?.quantity || 0
}

export function setCartItemQty(tenantId, sku, nextQty) {
  const maxQty = sku.stock_quantity != null ? Number(sku.stock_quantity) : 99
  const clamped = Math.max(0, Math.min(maxQty, Number(nextQty || 0)))
  if (clamped === 0) {
    delete cartStore.itemsBySku[sku.id]
  } else {
    cartStore.itemsBySku[sku.id] = {
      ...sku,
      image_url: sku.image_url || '',
      category: sku.category || '',
      unit: sku.unit || '',
      description: sku.description || '',
      quantity: clamped,
      note: cartStore.itemsBySku[sku.id]?.note || '',
    }
  }
  persistCart(tenantId)
}

export function adjustCartItem(tenantId, sku, delta) {
  const current = getCartQty(sku.id)
  setCartItemQty(tenantId, sku, current + delta)
}

export function setCartItemNote(tenantId, skuId, note) {
  if (cartStore.itemsBySku[skuId]) {
    cartStore.itemsBySku[skuId].note = note
    persistCart(tenantId)
  }
}

export function removeCartItem(tenantId, skuId) {
  delete cartStore.itemsBySku[skuId]
  persistCart(tenantId)
}

export function clearCart(tenantId) {
  cartStore.itemsBySku = {}
  persistCart(tenantId)
}

export function replaceCartFromOrder(tenantId, orderItems, catalogSkus = []) {
  const next = {}
  for (const item of orderItems || []) {
    const matched = catalogSkus.find((s) => s.id === item.sku_id)
    const skuObj = matched || {
      id: item.sku_id,
      sku_code: item.sku_code,
      name: item.sku_name,
      sale_price_vnd: Number(item.unit_price || 0),
      image_url: item.image_url || '',
      stock_quantity: 99,
    }
    const maxQty = Number(skuObj.stock_quantity ?? 99)
    const qty = Math.min(maxQty, Math.max(1, Number(item.quantity || 1)))
    if (qty > 0) {
      next[skuObj.id] = {
        ...skuObj,
        image_url: skuObj.image_url || '',
        category: skuObj.category || '',
        unit: skuObj.unit || '',
        description: skuObj.description || '',
        quantity: qty,
        note: item.note || '',
      }
    }
  }
  cartStore.itemsBySku = next
  persistCart(tenantId)
}

export const cartItemsList = computed(() =>
  Object.values(cartStore.itemsBySku).filter((i) => i.quantity > 0)
)

export const cartTotalCount = computed(() =>
  cartItemsList.value.reduce((sum, i) => sum + Number(i.quantity || 0), 0)
)

export const cartSubtotalVnd = computed(() =>
  cartItemsList.value.reduce(
    (sum, i) => sum + Number(i.sale_price_vnd || 0) * Number(i.quantity || 0),
    0
  )
)
