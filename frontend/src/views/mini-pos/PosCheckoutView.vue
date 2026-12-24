<script setup>
import { computed, onBeforeUnmount, reactive, ref, watch } from 'vue'
import {
  Banknote,
  BookmarkPlus,
  CheckCircle2,
  Clock,
  Coffee,
  Croissant,
  Crown,
  Flower2,
  Gift,
  Leaf,
  MessageSquarePlus,
  Minus,
  Package,
  Plus,
  QrCode,
  Receipt,
  RefreshCw,
  Search,
  ShoppingBag,
  Sparkles,
  Tag,
  TicketCheck,
  Trash2,
  TrendingUp,
  UserPlus,
  X,
} from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BaseModal from '@/components/base/BaseModal.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import WorkspaceHeroBanner from '@/components/base/WorkspaceHeroBanner.vue'
import PosReceiptModal from '@/components/pos/PosReceiptModal.vue'
import { CCard, VButton, VInput, VStatus } from '@/components/ui'
import { posApi, portalApi } from '@/api'
import { getTierLabel } from '@/constants'
import { useI18n } from '@/i18n'
import { formatCurrency, formatNumber } from '@/composables/useFormat'
import { resolveSkuImageUrl } from '@/utils/productMedia'
import {
  activeSampleMembers,
  bootstrapWorkspace,
  bumpSyncTick,
  workspaceStore,
} from '@/stores/workspace.store'
import { fetchAppHomeData } from '@/stores/platform.store'
import { pushNotification } from '@/stores/notification.store'
import { pushToast } from '@/stores/toast.store'

const { t } = useI18n()

const ITEM_NOTE_PRESETS = computed(() => [
  t('pos.checkout.notePresetLessIce'),
  t('pos.checkout.notePresetHalfSugar'),
  t('pos.checkout.notePresetNoSugar'),
  t('pos.checkout.notePresetTakeaway'),
  t('pos.checkout.notePresetLessSweet'),
])
const DISCOUNT_PCT_PRESETS = [5, 10, 15]
const CASH_QUICK_DENOMS = [50000, 100000, 200000, 500000]

const catalog = ref([])
const loadingCatalog = ref(false)
const catalogError = ref('')
const searchText = ref('')
const activeCategory = ref('ALL')

const cart = ref([])
const brokenImgIds = ref(new Set())
const editingNoteSkuId = ref(null)
const manualDiscount = ref(0)
const billNote = ref('')
const paymentMethod = ref('QR_TRANSFER')
const cashReceived = ref(0)

const memberQuery = ref('')
const memberSearchHits = ref([])
const searchingMembers = ref(false)
const attachedMember = ref(null)
const memberMultiplier = ref(1)
const memberCampaignMultiplier = ref(1)
const memberVndPerPoint = ref(10000)
const memberTierProgress = ref(null)
const memberVndToNextTier = ref(0)
const affordableRewards = ref([])
const memberVouchers = ref([])
const appliedVoucherCode = ref('')
const assistingRewardId = ref(null)

const pointsPreview = ref(null)
const checkingOut = ref(false)

// Quick Walk-in Member Registration modal
const showQuickMemberModal = ref(false)
const creatingMember = ref(false)
const quickMemberForm = reactive({
  phone: '',
  full_name: '',
})

// Parked / Held Draft Bills
const parkedBills = ref([])
const showParkedModal = ref(false)
const showParkLabelModal = ref(false)
const parkLabelInput = ref('')

// 80mm Receipt Modal & Active Cashier Shift
const completedReceipt = ref(null)
const activeShift = ref(null)

let memberTimer = null
let memberReqId = 0

function parkedStorageKey() {
  return `primera_pos_parked_v1_${workspaceStore.activeTenantId || 't'}_${workspaceStore.activeStoreId || 's'}`
}

function loadParkedBills() {
  try {
    const raw = localStorage.getItem(parkedStorageKey())
    parkedBills.value = raw ? JSON.parse(raw) : []
  } catch {
    parkedBills.value = []
  }
}

function saveParkedBills() {
  try {
    localStorage.setItem(parkedStorageKey(), JSON.stringify(parkedBills.value))
  } catch {
    // ignore storage errors
  }
}

async function loadCatalog() {
  if (!workspaceStore.activeTenantId) return
  loadingCatalog.value = true
  catalogError.value = ''
  try {
    const storeId = workspaceStore.activeStoreId || undefined
    const [res, shiftRes] = await Promise.all([
      posApi.getCatalog({ store_id: storeId }),
      posApi.getCurrentShift(storeId).catch(() => ({ data: null })),
    ])
    catalog.value = Array.isArray(res.data?.items) ? res.data.items : []
    activeShift.value = shiftRes.data?.has_open_shift ? shiftRes.data.shift : null
  } catch (err) {
    catalogError.value = err.message || t('pos.checkout.loadCatalogFailed')
  } finally {
    loadingCatalog.value = false
  }
}

watch(
  [
    () => workspaceStore.activeTenantId,
    () => workspaceStore.activeStoreId,
    () => workspaceStore.syncTick,
  ],
  () => {
    loadCatalog()
    loadParkedBills()
  },
  { immediate: true }
)

watch(
  () => workspaceStore.activeTenantId,
  () => {
    cart.value = []
    editingNoteSkuId.value = null
    manualDiscount.value = 0
    billNote.value = ''
    cashReceived.value = 0
    attachedMember.value = null
    memberTierProgress.value = null
    memberVndToNextTier.value = 0
    affordableRewards.value = []
    memberVouchers.value = []
    appliedVoucherCode.value = ''
    pointsPreview.value = null
    activeCategory.value = 'ALL'
    memberSearchHits.value = []
  }
)

watch(
  () => workspaceStore.posIncomingMemberQuery,
  async (incoming) => {
    if (!incoming) return
    memberQuery.value = incoming
    workspaceStore.posIncomingMemberQuery = ''
    await lookupMember(incoming)
  },
  { immediate: true }
)

watch(memberQuery, (val) => {
  if (memberTimer) clearTimeout(memberTimer)
  const q = String(val || '').trim()
  if (!q) {
    memberSearchHits.value = []
    searchingMembers.value = false
    return
  }
  memberTimer = setTimeout(async () => {
    const req = ++memberReqId
    searchingMembers.value = true
    try {
      const res = await portalApi.getMembers({ q })
      if (req !== memberReqId) return
      memberSearchHits.value = Array.isArray(res.data) ? res.data : []
    } catch {
      if (req === memberReqId) memberSearchHits.value = []
    } finally {
      if (req === memberReqId) searchingMembers.value = false
    }
  }, 180)
})

onBeforeUnmount(() => {
  if (memberTimer) clearTimeout(memberTimer)
})

const categories = computed(() => {
  const counts = new Map()
  for (const s of catalog.value) {
    if (s.category) {
      counts.set(s.category, (counts.get(s.category) || 0) + 1)
    }
  }
  const result = [{ key: 'ALL', label: t('common.all'), count: catalog.value.length }]
  for (const [cat, count] of counts.entries()) {
    result.push({ key: cat, label: cat, count })
  }
  return result
})

const filteredSkus = computed(() => {
  const q = searchText.value.trim().toLowerCase()
  return catalog.value.filter((s) => {
    const matchCat = activeCategory.value === 'ALL' || s.category === activeCategory.value
    const matchQ =
      !q ||
      s.name.toLowerCase().includes(q) ||
      s.sku_code.toLowerCase().includes(q) ||
      (s.barcode || '').toLowerCase().includes(q)
    return matchCat && matchQ
  })
})

const skuSuggestions = computed(() => {
  const q = searchText.value.trim().toLowerCase()
  if (!q) return []
  return filteredSkus.value
    .filter((s) => s.stock_quantity > 0)
    .slice(0, 7)
    .map((s) => ({
      key: s.id,
      label: s.name,
      sub: t('pos.checkout.skuStockSub', { code: s.sku_code, qty: s.stock_quantity }),
      meta: formatCurrency(s.sale_price_vnd),
      value: s.name,
      raw: s,
    }))
})

const memberSuggestions = computed(() => {
  const q = memberQuery.value.trim().toLowerCase()
  const merged = new Map()
  for (const m of memberSearchHits.value) {
    merged.set(m.id || m.member_code, m)
  }
  for (const m of activeSampleMembers.value) {
    const k = m.id || m.member_code
    if (!merged.has(k)) merged.set(k, m)
  }
  const list = Array.from(merged.values()).filter(
    (m) =>
      !q ||
      (m.full_name || '').toLowerCase().includes(q) ||
      (m.phone || '').toLowerCase().includes(q) ||
      (m.member_code || '').toLowerCase().includes(q)
  )
  return list.slice(0, 6).map((m) => ({
    key: m.id || m.member_code,
    label: m.full_name,
    sub: `${m.member_code} · ${m.phone || ''}`,
    meta: `${getTierLabel(m.tier || 'STANDARD')} · ${formatNumber(m.available_points)} ${t('common.pointsShort')}`,
    value: m.member_code,
    raw: m,
  }))
})

const totalCartQty = computed(() => cart.value.reduce((acc, i) => acc + i.quantity, 0))

const cartQtyBySkuId = computed(() => {
  const map = new Map()
  for (const item of cart.value) {
    map.set(item.sku.id, item.quantity)
  }
  return map
})

function normalizeCategoryKey(category = '') {
  return String(category)
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/\u0111/gi, 'd')
    .toLowerCase()
}

function skuIcon(category = '') {
  const c = normalizeCategoryKey(category)
  if (c.includes('ca phe') || c.includes('tra') || c.includes('matcha') || c.includes('coffee'))
    return Coffee
  if (c.includes('banh') || c.includes('bakery')) return Croissant
  if (c.includes('rau') || c.includes('trai') || c.includes('sua') || c.includes('luong'))
    return Leaf
  if (c.includes('cay') || c.includes('chau') || c.includes('vat tu') || c.includes('plant'))
    return Flower2
  return Package
}

function skuTone(category = '') {
  const c = normalizeCategoryKey(category)
  if (c.includes('ca phe') || c.includes('tra') || c.includes('matcha') || c.includes('coffee'))
    return 'tone--fox'
  if (c.includes('banh') || c.includes('bakery')) return 'tone--warning'
  if (c.includes('rau') || c.includes('trai') || c.includes('sua') || c.includes('luong'))
    return 'tone--success'
  if (c.includes('cay') || c.includes('chau') || c.includes('vat tu') || c.includes('plant'))
    return 'tone--info'
  return 'tone--primary'
}

function markImgBroken(skuId) {
  const next = new Set(brokenImgIds.value)
  next.add(skuId)
  brokenImgIds.value = next
}

function skuDescription(sku) {
  const desc = String(sku?.description || '').trim()
  if (desc) return desc
  return t('pos.checkout.defaultSkuDesc', {
    unit: sku?.unit || '',
  })
}

function updateSkuQty(sku, delta) {
  const existing = cart.value.find((i) => i.sku.id === sku.id)
  if (!existing) {
    if (delta > 0) addToCart(sku)
    return
  }
  updateQty(existing, delta)
}

function memberInitials(name = '') {
  const parts = String(name).trim().split(/\s+/).filter(Boolean)
  if (parts.length === 0) return 'KH'
  if (parts.length === 1) return parts[0].slice(0, 2).toUpperCase()
  return `${parts[0][0]}${parts[parts.length - 1][0]}`.toUpperCase()
}

function onPickSkuSuggestion(item) {
  if (item?.raw) {
    addToCart(item.raw)
    searchText.value = ''
  }
}

function onPickMemberSuggestion(item) {
  if (item?.value) {
    lookupMember(item.value)
  }
}

function addToCart(sku) {
  if (sku.stock_quantity <= 0) return
  const existing = cart.value.find((i) => i.sku.id === sku.id)
  if (existing) {
    if (existing.quantity < sku.stock_quantity) {
      existing.quantity += 1
    } else {
      pushToast({
        title: t('pos.checkout.outOfStockTitle'),
        message: t('pos.checkout.outOfStockMsg', {
          name: sku.name,
          qty: sku.stock_quantity,
          unit: sku.unit,
        }),
        type: 'warning',
      })
    }
  } else {
    cart.value.push({ sku, quantity: 1, note: '' })
  }
}

function toggleItemNoteEditor(skuId) {
  editingNoteSkuId.value = editingNoteSkuId.value === skuId ? null : skuId
}

function togglePresetNote(item, preset) {
  const parts = String(item.note || '')
    .split(',')
    .map((s) => s.trim())
    .filter(Boolean)
  const idx = parts.indexOf(preset)
  if (idx >= 0) {
    parts.splice(idx, 1)
  } else {
    parts.push(preset)
  }
  item.note = parts.join(', ')
}

function openQuickMemberModal() {
  const q = memberQuery.value.trim()
  quickMemberForm.phone = /^[0-9+\s]{6,}$/.test(q) ? q.replace(/\s+/g, '') : ''
  quickMemberForm.full_name = /^[0-9+\s]{6,}$/.test(q) ? '' : q
  showQuickMemberModal.value = true
}

async function submitQuickMember() {
  if (creatingMember.value) return
  if (!quickMemberForm.phone.trim() || !quickMemberForm.full_name.trim()) {
    pushToast({
      title: t('common.missingInfo'),
      message: t('pos.checkout.quickMemberMissingMsg'),
      type: 'warning',
    })
    return
  }
  creatingMember.value = true
  try {
    const memberName = quickMemberForm.full_name.trim()
    const res = await posApi.createMember({
      full_name: memberName,
      phone: quickMemberForm.phone.trim(),
      grant_welcome_bonus: true,
    })
    const created = res.data?.member
    pushToast({
      title: t('pos.checkout.quickMemberCreatedTitle'),
      message: t('pos.checkout.quickMemberCreatedMsg', { name: created?.full_name || memberName }),
      type: 'success',
    })
    showQuickMemberModal.value = false
    quickMemberForm.phone = ''
    quickMemberForm.full_name = ''
    if (created?.member_code) {
      await lookupMember(created.member_code)
    }
    bootstrapWorkspace({ preferredTenantId: workspaceStore.activeTenantId })
  } catch (err) {
    pushToast({
      title: t('pos.checkout.quickMemberFailedTitle'),
      message: err.message,
      type: 'error',
    })
  } finally {
    creatingMember.value = false
  }
}

function openParkBillDialog() {
  if (cart.value.length === 0) return
  parkLabelInput.value =
    billNote.value.trim() ||
    (attachedMember.value
      ? attachedMember.value.full_name
      : t('pos.checkout.parkDefaultLabel', { num: parkedBills.value.length + 1 }))
  showParkLabelModal.value = true
}

function confirmParkBill() {
  if (cart.value.length === 0) return
  const entry = {
    id: `park-${Date.now()}`,
    label:
      parkLabelInput.value.trim() ||
      t('pos.checkout.parkDefaultLabel', { num: parkedBills.value.length + 1 }),
    createdAt: new Date().toISOString(),
    items: cart.value.map((i) => ({
      skuId: i.sku.id,
      skuName: i.sku.name,
      unitPrice: i.sku.sale_price_vnd,
      quantity: i.quantity,
      note: i.note || '',
    })),
    manualDiscount: Number(manualDiscount.value) || 0,
    billNote: billNote.value || '',
    memberCode: attachedMember.value?.member_code || '',
    memberName: attachedMember.value?.full_name || '',
    totalVnd: netTotalVnd.value,
  }
  parkedBills.value.unshift(entry)
  saveParkedBills()
  cart.value = []
  editingNoteSkuId.value = null
  manualDiscount.value = 0
  billNote.value = ''
  cashReceived.value = 0
  detachMember()
  showParkLabelModal.value = false
  pushToast({ title: t('pos.checkout.parkSavedTitle'), message: entry.label, type: 'info' })
}

async function resumeParkedBill(parked) {
  const restored = []
  for (const it of parked.items || []) {
    const skuObj = catalog.value.find((s) => s.id === it.skuId)
    if (skuObj && skuObj.stock_quantity > 0) {
      restored.push({
        sku: skuObj,
        quantity: Math.min(it.quantity, skuObj.stock_quantity),
        note: it.note || '',
      })
    }
  }
  cart.value = restored
  manualDiscount.value = Number(parked.manualDiscount || 0)
  billNote.value = parked.billNote || ''
  parkedBills.value = parkedBills.value.filter((p) => p.id !== parked.id)
  saveParkedBills()
  showParkedModal.value = false
  if (parked.memberCode) {
    await lookupMember(parked.memberCode)
  } else {
    detachMember()
  }
  pushToast({ title: t('pos.checkout.parkResumedTitle'), message: parked.label, type: 'success' })
}

function deleteParkedBill(id) {
  parkedBills.value = parkedBills.value.filter((p) => p.id !== id)
  saveParkedBills()
}

function updateQty(item, delta) {
  const next = item.quantity + delta
  if (next <= 0) {
    cart.value = cart.value.filter((i) => i.sku.id !== item.sku.id)
  } else if (next <= item.sku.stock_quantity) {
    item.quantity = next
  }
}

async function lookupMember(queryOverride = null) {
  const q = String(queryOverride ?? memberQuery.value).trim()
  if (!q) return
  try {
    const res = await posApi.lookupMember(q)
    attachedMember.value = res.data?.member || null
    memberMultiplier.value = Number(res.data?.tier_multiplier || 1)
    memberCampaignMultiplier.value = Number(res.data?.campaign_multiplier || 1)
    memberVndPerPoint.value = Number(res.data?.vnd_per_point || 10000)
    memberTierProgress.value = res.data?.tier_progress || null
    memberVndToNextTier.value = Number(res.data?.vnd_to_next_tier || 0)
    affordableRewards.value = Array.isArray(res.data?.affordable_rewards)
      ? res.data.affordable_rewards
      : []
    memberVouchers.value = Array.isArray(res.data?.available_vouchers)
      ? res.data.available_vouchers
      : []
    appliedVoucherCode.value = ''
    memberQuery.value = ''
  } catch (err) {
    pushToast({ title: t('pos.checkout.memberNotFoundTitle'), message: err.message, type: 'warning' })
  }
}

function detachMember() {
  attachedMember.value = null
  memberTierProgress.value = null
  memberVndToNextTier.value = 0
  affordableRewards.value = []
  memberVouchers.value = []
  appliedVoucherCode.value = ''
  pointsPreview.value = null
}

async function assistRedeemReward(reward) {
  if (!attachedMember.value || !reward?.id) return
  assistingRewardId.value = reward.id
  try {
    const res = await posApi.assistReserveReward(attachedMember.value.id, reward.id)
    const code = res.data?.one_time_code || ''
    pushToast({
      title: t('pos.checkout.assistRedeemSuccessTitle'),
      message: t('pos.checkout.assistRedeemSuccessMsg', { reward: reward.name, code }),
      type: 'success',
    })
    await lookupMember(attachedMember.value.member_code)
    if (reward.reward_type === 'VOUCHER' && code) {
      appliedVoucherCode.value = code
    }
    await fetchAppHomeData()
    bumpSyncTick()
  } catch (err) {
    pushToast({
      title: t('pos.checkout.assistRedeemFailedTitle'),
      message: err.message,
      type: 'error',
    })
  } finally {
    assistingRewardId.value = null
  }
}

const copilotUpgradeHint = computed(() => {
  const prog = memberTierProgress.value
  if (!attachedMember.value || !prog || !prog.next_tier) return null
  const cartPts = Number(pointsPreview.value?.final_points || 0)
  const remainingPts = Math.max(0, Number(prog.points_to_next_tier || 0) - cartPts)
  if (remainingPts === 0 && cartPts > 0) {
    return {
      unlocked: true,
      nextTier: prog.next_tier,
      remainingPts: 0,
      remainingVnd: 0,
    }
  }
  const effMult = Math.max(0.1, memberMultiplier.value * memberCampaignMultiplier.value)
  const remainingVnd =
    remainingPts > 0 ? Math.max(1, Math.ceil(remainingPts / effMult)) * memberVndPerPoint.value : 0
  return {
    unlocked: false,
    nextTier: prog.next_tier,
    remainingPts,
    remainingVnd,
  }
})

function applyPercentDiscount(pct) {
  if (subtotalVnd.value <= 0) return
  manualDiscount.value = Math.round((subtotalVnd.value * pct) / 100 / 1000) * 1000
}

const changeDueVnd = computed(() => {
  if (paymentMethod.value !== 'CASH') return 0
  const rec = Number(cashReceived.value || 0)
  return rec > netTotalVnd.value ? rec - netTotalVnd.value : 0
})

function toggleVoucher(code) {
  appliedVoucherCode.value = appliedVoucherCode.value === code ? '' : code
}

const cartSkuBonusPoints = computed(() =>
  cart.value.reduce((acc, i) => acc + Math.max(0, Number(i.sku.bonus_points || 0)) * i.quantity, 0)
)

const subtotalVnd = computed(() =>
  cart.value.reduce((acc, i) => acc + i.sku.sale_price_vnd * i.quantity, 0)
)

const voucherDiscountVnd = computed(() => {
  if (!appliedVoucherCode.value) return 0
  const v = memberVouchers.value.find((x) => x.one_time_code === appliedVoucherCode.value)
  return Number(v?.discount_vnd || 0)
})

const netTotalVnd = computed(() => {
  const disc = Math.max(0, Number(manualDiscount.value) || 0) + voucherDiscountVnd.value
  return Math.max(0, subtotalVnd.value - Math.min(disc, subtotalVnd.value))
})

async function refreshPointsPreview() {
  if (cart.value.length === 0 || !attachedMember.value) {
    pointsPreview.value = null
    return
  }
  try {
    const res = await posApi.previewPoints({
      items: cart.value.map((i) => ({ sku_id: i.sku.id, quantity: i.quantity })),
      manual_discount_vnd: Math.max(0, Number(manualDiscount.value) || 0),
      member_id: attachedMember.value.id,
      voucher_code: appliedVoucherCode.value || undefined,
    })
    const basePreview = res.data?.points_preview || null
    if (basePreview) {
      pointsPreview.value = {
        ...basePreview,
        sku_bonus_points: Number(res.data?.sku_bonus_points || 0),
        final_points: Number(res.data?.estimated_total_points ?? basePreview.final_points),
      }
    } else {
      pointsPreview.value = null
    }
  } catch {
    pointsPreview.value = null
  }
}

watch([cart, manualDiscount, attachedMember, appliedVoucherCode], refreshPointsPreview, {
  deep: true,
})

async function checkoutBill() {
  if (cart.value.length === 0 || checkingOut.value) return
  checkingOut.value = true
  try {
    const res = await posApi.createBill({
      store_id: workspaceStore.activeStoreId || undefined,
      items: cart.value.map((i) => ({
        sku_id: i.sku.id,
        quantity: i.quantity,
        note: i.note || '',
      })),
      manual_discount_vnd: Math.max(0, Number(manualDiscount.value) || 0),
      payment_method: paymentMethod.value,
      member_id: attachedMember.value?.id || undefined,
      voucher_code: appliedVoucherCode.value || undefined,
      note: billNote.value.trim() || undefined,
      cash_received_vnd:
        paymentMethod.value === 'CASH' && Number(cashReceived.value) > 0
          ? Number(cashReceived.value)
          : undefined,
    })
    const billData = res.data || {}
    const billNum = billData.bill_number || ''
    const earned = Number(billData.points_earned || 0)
    pushToast({
      title: `${t('notification.templates.pointsEarnedTitle')} · ${billNum}`,
      message: t('pos.checkout.checkoutSuccessMsg', {
        bill: billNum || 'POS',
        total: formatCurrency(billData.total_vnd ?? netTotalVnd.value),
      }),
      type: earned > 0 ? 'points' : 'success',
      pointsDelta: earned > 0 ? earned : null,
    })
    pushNotification({
      type: 'points_earned',
      category: 'transaction',
      tone: 'fox',
      titleKey: 'notification.templates.pointsEarnedTitle',
      messageKey: 'notification.templates.pointsEarnedMsg',
      params: { bill: billNum || 'POS', points: `+${earned}` },
      area: 'pos',
      section: 'bills',
      refCode: billNum,
      dedupKey: billNum ? `bill:${billNum}` : '',
    })
    completedReceipt.value = billData
    cart.value = []
    editingNoteSkuId.value = null
    manualDiscount.value = 0
    billNote.value = ''
    cashReceived.value = 0
    appliedVoucherCode.value = ''
    pointsPreview.value = null
    if (attachedMember.value) {
      await lookupMember(attachedMember.value.member_code)
    }
    await Promise.all([loadCatalog(), fetchAppHomeData()])
    bumpSyncTick()
  } catch (err) {
    pushToast({ title: t('pos.checkout.checkoutFailedTitle'), message: err.message, type: 'error' })
  } finally {
    checkingOut.value = false
  }
}
</script>

<template>
  <div class="page-stack">
    <PageHeader :title="t('pos.checkoutTitle')">
      <template #badge>
        <button type="button" class="shift-hdr-btn" @click="workspaceStore.posSubTab = 'shifts'">
          <VStatus :tone="activeShift ? 'success' : 'neutral'" size="xs" dot>
            {{
              activeShift
                ? t('pos.checkout.shiftOpenBadge', { code: activeShift.shift_code })
                : t('pos.checkout.shiftNotOpenBadge')
            }}
          </VStatus>
        </button>
      </template>
      <template #actions>
        <VButton
          variant="secondary"
          size="sm"
          :icon="Clock"
          :label="`${t('pos.parkedBillsBtn')} (${parkedBills.length})`"
          @click="showParkedModal = true"
        />
        <VButton
          variant="tertiary"
          size="sm"
          :icon="RefreshCw"
          :loading="loadingCatalog"
          :label="t('common.refresh')"
          @click="loadCatalog()"
        />
      </template>
    </PageHeader>

    <WorkspaceHeroBanner
      :title="t('pos.heroTitle')"
      :subtitle="t('pos.heroSubtitle')"
      :secondary-action-label="t('pos.heroOrdersBtn')"
      :secondary-action-icon="ShoppingBag"
      :primary-action-label="t('pos.heroRedeemBtn')"
      :primary-action-icon="TicketCheck"
      @secondary="workspaceStore.posSubTab = 'online_orders'"
      @primary="workspaceStore.posSubTab = 'redeem'"
    />

    <div v-if="!activeShift && !loadingCatalog" class="shift-remind-bar">
      <div class="shift-remind-copy">
        <Clock :size="16" />
        <span>{{ t('pos.checkout.openShiftPrompt') }}</span>
      </div>
      <VButton
        variant="secondary"
        size="xs"
        :label="t('pos.checkout.openShiftNowBtn')"
        @click="workspaceStore.posSubTab = 'shifts'"
      />
    </div>

    <div class="checkout-grid">
      <!-- Left Pane: SKU Catalog -->
      <CCard padding="md">
        <template #toolbar>
          <div class="sku-toolbar">
            <VInput
              v-model="searchText"
              :prefix-icon="Search"
              clearable
              :suggestions="skuSuggestions"
              :placeholder="t('pos.skuSearch')"
              @select="onPickSkuSuggestion"
            />
            <div class="cat-pills">
              <VButton
                v-for="cat in categories"
                :key="cat.key"
                variant="select"
                size="xs"
                :icon="cat.key === 'ALL' ? Sparkles : skuIcon(cat.key)"
                :active="activeCategory === cat.key"
                @click="activeCategory = cat.key"
              >
                {{ cat.label }} ({{ cat.count }})
              </VButton>
            </div>
          </div>
        </template>

        <AsyncStateBlock
          v-if="loadingCatalog || catalogError || filteredSkus.length === 0"
          :loading="loadingCatalog"
          :error="catalogError"
          :empty="filteredSkus.length === 0"
          :loading-text="t('pos.checkout.loadingCatalog')"
          :empty-title="t('pos.checkout.emptyCatalog')"
          @retry="loadCatalog()"
        />

        <div v-else class="sku-grid">
          <div
            v-for="sku in filteredSkus"
            :key="sku.id"
            role="button"
            :tabindex="sku.stock_quantity > 0 ? 0 : -1"
            :aria-disabled="sku.stock_quantity <= 0"
            class="sku-card"
            :class="{
              out: sku.stock_quantity <= 0,
              'in-cart': cartQtyBySkuId.has(sku.id),
            }"
            @click="sku.stock_quantity > 0 && addToCart(sku)"
            @keydown.enter.prevent="sku.stock_quantity > 0 && addToCart(sku)"
            @keydown.space.prevent="sku.stock_quantity > 0 && addToCart(sku)"
          >
            <!-- Zone 1: Edge-to-Edge Studio Photo Cover -->
            <div class="sku-media">
              <img
                v-if="!brokenImgIds.has(sku.id)"
                :src="resolveSkuImageUrl(sku)"
                :alt="sku.name"
                class="sku-photo"
                loading="lazy"
                @error="markImgBroken(sku.id)"
              />
              <div v-else class="sku-media-fallback" :class="skuTone(sku.category)">
                <component :is="skuIcon(sku.category)" :size="30" />
              </div>

              <span v-if="sku.bonus_points > 0" class="sku-bonus-float mono">
                <Sparkles :size="11" />
                <span>+{{ sku.bonus_points }} {{ t('common.pointsShort') }}</span>
              </span>

              <span
                class="sku-stock-float"
                :class="
                  sku.stock_quantity <= 0
                    ? 'is-out'
                    : sku.is_low_stock
                      ? 'is-low'
                      : 'is-ok'
                "
              >
                {{
                  sku.stock_quantity <= 0
                    ? t('pos.checkout.stockOut')
                    : t('pos.checkout.stockCount', { qty: sku.stock_quantity })
                }}
              </span>

              <div v-if="sku.stock_quantity <= 0" class="sku-out-scrim">
                <span>{{ t('pos.checkout.stockOut') }}</span>
              </div>
            </div>

            <!-- Zone 2: Clean Editorial Body -->
            <div class="sku-body">
              <div class="sku-cat-label">{{ sku.category }}</div>
              <div class="sku-name">{{ sku.name }}</div>
              <p class="sku-desc">{{ skuDescription(sku) }}</p>
            </div>

            <!-- Zone 3: Single-Line Price & Inline Cart Action -->
            <div class="sku-bottom">
              <div class="sku-price-block">
                <span class="sku-price tabular">{{ formatCurrency(sku.sale_price_vnd) }}</span>
                <span class="sku-unit-sub">/ {{ sku.unit }}</span>
              </div>

              <div
                v-if="cartQtyBySkuId.has(sku.id)"
                class="sku-inline-stepper"
                @click.stop
              >
                <button
                  type="button"
                  class="step-btn"
                  :aria-label="t('pos.checkout.decreaseQtyAria')"
                  @click="updateSkuQty(sku, -1)"
                >
                  <Minus :size="13" />
                </button>
                <span class="step-qty mono">{{ cartQtyBySkuId.get(sku.id) }}</span>
                <button
                  type="button"
                  class="step-btn step-btn--plus"
                  :aria-label="t('pos.checkout.increaseQtyAria')"
                  @click="addToCart(sku)"
                >
                  <Plus :size="13" />
                </button>
              </div>

              <button
                v-else
                type="button"
                class="sku-plus-btn"
                :disabled="sku.stock_quantity <= 0"
                :aria-label="t('pos.checkout.addItemBtn')"
                @click.stop="addToCart(sku)"
              >
                <Plus :size="16" />
              </button>
            </div>
          </div>
        </div>
      </CCard>

      <!-- Right Pane: Bill Terminal -->
      <CCard :title="t('pos.billTitle')" :icon="Receipt" tone="fox" class="bill-card">
        <template #badge>
          <VStatus v-if="totalCartQty > 0" tone="orange" size="xs">{{ totalCartQty }}</VStatus>
        </template>
        <template #actions>
          <div class="action-row">
            <VButton
              v-if="cart.length > 0"
              variant="secondary"
              size="xs"
              :icon="BookmarkPlus"
              :label="t('pos.parkBillBtn')"
              @click="openParkBillDialog()"
            />
            <VButton
              v-if="cart.length > 0"
              variant="danger"
              size="xs"
              :icon="Trash2"
              :label="t('pos.clearCartBtn')"
              @click="cart = []"
            />
          </div>
        </template>

        <div class="bill-body">
          <!-- Member Lookup / Attached Card -->
          <div v-if="!attachedMember" class="member-search-box">
            <div class="member-input-row">
              <div class="member-input-flex">
                <VInput
                  v-model="memberQuery"
                  :prefix-icon="UserPlus"
                  clearable
                  :loading="searchingMembers"
                  show-suggestions-on-focus
                  :suggestions="memberSuggestions"
                  :placeholder="t('pos.memberSearch')"
                  @select="onPickMemberSuggestion"
                  @enter="lookupMember()"
                />
              </div>
              <VButton
                variant="secondary"
                size="md"
                :label="t('pos.attachBtn')"
                @click="lookupMember()"
              />
              <VButton
                variant="tertiary"
                size="md"
                :icon="UserPlus"
                :label="t('pos.quickMemberBtn')"
                @click="openQuickMemberModal()"
              />
            </div>
            <div class="guest-qr-tip">
              <QrCode :size="12" />
              <span>
                {{ t('pos.checkout.guestQrTipBefore') }}
                <strong>{{ t('pos.checkout.guestQrTipBold') }}</strong
                >.
              </span>
            </div>
          </div>

          <div v-else class="attached-member-card">
            <div class="att-top">
              <div class="fx-user-cell">
                <span class="fx-avatar tone--fox">{{
                  memberInitials(attachedMember.full_name)
                }}</span>
                <div>
                  <div class="cell-primary">{{ attachedMember.full_name }}</div>
                  <div class="att-meta">
                    <span class="mono">{{ attachedMember.member_code }}</span>
                    <span>·</span>
                    <span class="att-tier">
                      <Crown :size="12" /> {{ getTierLabel(attachedMember.tier) }} ×{{
                        memberMultiplier
                      }}
                    </span>
                    <span>·</span>
                    <span class="tabular">
                      {{ formatNumber(attachedMember.available_points) }}
                      {{ t('common.pointsShort') }}
                    </span>
                  </div>
                </div>
              </div>
              <VButton
                variant="tertiary"
                size="xs"
                icon-only
                :icon="X"
                :aria-label="t('pos.checkout.detachMemberAria')"
                @click="detachMember()"
              />
            </div>

            <div v-if="pointsPreview" class="preview-points-bar">
              <Sparkles :size="14" />
              <span class="tabular">
                {{ t('pos.checkout.previewPointsPrefix') }}
                <strong>
                  +{{ formatNumber(pointsPreview.final_points) }} {{ t('common.pointsUnit') }}
                </strong>
              </span>
            </div>

            <!-- Smart Cashier Upsell Copilot -->
            <div
              v-if="copilotUpgradeHint"
              class="copilot-bar"
              :class="{ unlocked: copilotUpgradeHint.unlocked }"
            >
              <TrendingUp :size="14" />
              <span v-if="copilotUpgradeHint.unlocked">
                {{ t('pos.checkout.copilotUnlockedBefore') }}
                <strong>{{ getTierLabel(copilotUpgradeHint.nextTier) }}</strong>
                {{ t('pos.checkout.copilotUnlockedAfter') }}
              </span>
              <span v-else>
                {{ t('pos.checkout.copilotUpsellBefore') }}
                <strong>{{ formatCurrency(copilotUpgradeHint.remainingVnd) }}</strong>
                {{
                  t('pos.checkout.copilotUpsellMid', {
                    pts: formatNumber(copilotUpgradeHint.remainingPts),
                  })
                }}
                <strong>{{ getTierLabel(copilotUpgradeHint.nextTier) }}</strong>
              </span>
            </div>

            <div v-if="memberVouchers.length > 0" class="voucher-strip">
              <div class="voucher-lbl">
                <Tag :size="12" />
                <span>{{ t('pos.checkout.reservedVouchersLabel') }}</span>
              </div>
              <div class="voucher-pills">
                <VButton
                  v-for="v in memberVouchers"
                  :key="v.redemption_id"
                  variant="select"
                  size="xs"
                  :active="appliedVoucherCode === v.one_time_code"
                  @click="toggleVoucher(v.one_time_code)"
                >
                  {{ v.reward_name }} ({{ v.one_time_code }})
                </VButton>
              </div>
            </div>

            <div v-if="affordableRewards.length > 0" class="voucher-strip">
              <div class="voucher-lbl">
                <Gift :size="12" />
                <span>{{ t('pos.checkout.affordableRewardsLabel') }}</span>
              </div>
              <div class="voucher-pills">
                <VButton
                  v-for="rw in affordableRewards.slice(0, 3)"
                  :key="rw.id"
                  variant="tertiary"
                  size="xs"
                  :loading="assistingRewardId === rw.id"
                  @click="assistRedeemReward(rw)"
                >
                  {{ rw.name }} ({{ formatNumber(rw.points_cost) }} {{ t('common.pointsShort') }})
                </VButton>
              </div>
            </div>
          </div>

          <!-- Cart List -->
          <div class="cart-list">
            <div v-if="cart.length === 0" class="cart-empty muted">
              {{ t('pos.checkout.emptyCartHint') }}
            </div>
            <div v-for="item in cart" :key="item.sku.id" class="cart-row-wrap">
              <div class="cart-row">
                <img
                  :src="resolveSkuImageUrl(item.sku)"
                  :alt="item.sku.name"
                  class="cart-thumb"
                  loading="lazy"
                />
                <div class="cart-info">
                  <div class="cell-primary">{{ item.sku.name }}</div>
                  <div class="cart-sub-row">
                    <span class="cell-sub tabular">{{
                      formatCurrency(item.sku.sale_price_vnd)
                    }}</span>
                    <button
                      type="button"
                      class="note-chip-btn"
                      :class="{ active: Boolean(item.note) }"
                      @click="toggleItemNoteEditor(item.sku.id)"
                    >
                      <MessageSquarePlus :size="11" />
                      <span>{{ item.note || t('pos.checkout.itemNoteBtn') }}</span>
                    </button>
                  </div>
                </div>
                <div class="qty-ctrl">
                  <button
                    type="button"
                    class="qty-btn"
                    :aria-label="t('pos.checkout.decreaseQtyAria')"
                    @click="updateQty(item, -1)"
                  >
                    <Minus :size="13" />
                  </button>
                  <span class="mono qty-num">{{ item.quantity }}</span>
                  <button
                    type="button"
                    class="qty-btn"
                    :aria-label="t('pos.checkout.increaseQtyAria')"
                    @click="updateQty(item, 1)"
                  >
                    <Plus :size="13" />
                  </button>
                </div>
                <div class="mono cart-line-total">
                  {{ formatCurrency(item.sku.sale_price_vnd * item.quantity) }}
                </div>
              </div>

              <div v-if="editingNoteSkuId === item.sku.id" class="item-note-drawer">
                <div class="preset-tags">
                  <button
                    v-for="preset in ITEM_NOTE_PRESETS"
                    :key="preset"
                    type="button"
                    class="preset-tag"
                    :class="{ active: (item.note || '').includes(preset) }"
                    @click="togglePresetNote(item, preset)"
                  >
                    {{ preset }}
                  </button>
                </div>
                <VInput
                  v-model="item.note"
                  size="sm"
                  :placeholder="t('pos.checkout.itemNotePlaceholder')"
                />
              </div>
            </div>
          </div>

          <!-- Totals & Discount -->
          <div class="bill-summary">
            <div class="sum-row">
              <span class="muted">{{ t('pos.subtotal') }}</span>
              <strong class="mono">{{ formatCurrency(subtotalVnd) }}</strong>
            </div>
            <div class="sum-row">
              <div class="disc-label-group">
                <span class="muted">{{ t('pos.discount') }}</span>
                <div class="pct-chips">
                  <button
                    v-for="pct in DISCOUNT_PCT_PRESETS"
                    :key="pct"
                    type="button"
                    class="pct-chip"
                    @click="applyPercentDiscount(pct)"
                  >
                    -{{ pct }}%
                  </button>
                </div>
              </div>
              <div class="disc-wrap">
                <VInput
                  v-model="manualDiscount"
                  type="number"
                  :min="0"
                  :step="5000"
                  size="sm"
                  mono
                />
              </div>
            </div>
            <div v-if="voucherDiscountVnd > 0" class="sum-row text-emerald">
              <span>Voucher ({{ appliedVoucherCode }})</span>
              <strong class="mono">-{{ formatCurrency(voucherDiscountVnd) }}</strong>
            </div>
            <VInput v-model="billNote" size="sm" :placeholder="t('pos.billNote')" />
          </div>

          <!-- Checkout Panel -->
          <div class="checkout-panel">
            <div class="checkout-top">
              <div>
                <div class="checkout-label">{{ t('pos.totalPay') }}</div>
                <div class="checkout-amount tabular">{{ formatCurrency(netTotalVnd) }}</div>
              </div>
              <div class="pay-methods">
                <VButton
                  variant="select"
                  size="xs"
                  :icon="Banknote"
                  :active="paymentMethod === 'CASH'"
                  :label="t('pos.cash')"
                  @click="paymentMethod = 'CASH'"
                />
                <VButton
                  variant="select"
                  size="xs"
                  :icon="QrCode"
                  :active="paymentMethod === 'QR_TRANSFER'"
                  :label="t('pos.qrTransfer')"
                  @click="paymentMethod = 'QR_TRANSFER'"
                />
              </div>
            </div>

            <!-- Cash Received & Change Due Calculator -->
            <div v-if="paymentMethod === 'CASH' && netTotalVnd > 0" class="cash-calc-box">
              <div class="cash-chips">
                <button type="button" class="pct-chip" @click="cashReceived = netTotalVnd">
                  {{ t('pos.checkout.exactCashBtn') }}
                </button>
                <button
                  v-for="denom in CASH_QUICK_DENOMS"
                  :key="denom"
                  type="button"
                  class="pct-chip"
                  @click="cashReceived = denom"
                >
                  {{ denom / 1000 }}k
                </button>
              </div>
              <div class="cash-row">
                <div class="cash-input-col">
                  <span class="cash-lbl">{{ t('pos.cashReceived') }}</span>
                  <VInput
                    v-model="cashReceived"
                    type="number"
                    :min="0"
                    :step="10000"
                    size="sm"
                    mono
                  />
                </div>
                <div class="cash-change-col">
                  <span class="cash-lbl">{{ t('pos.changeDue') }}</span>
                  <strong class="mono text-emerald">{{ formatCurrency(changeDueVnd) }}</strong>
                </div>
              </div>
            </div>

            <VButton
              variant="primary"
              size="lg"
              fluid
              uppercase
              :icon="CheckCircle2"
              :loading="checkingOut"
              :disabled="cart.length === 0"
              :label="
                cartSkuBonusPoints > 0
                  ? `${t('pos.checkoutCta')} ${t('pos.checkout.skuBonusSuffix', { points: cartSkuBonusPoints })}`
                  : t('pos.checkoutCta')
              "
              @click="checkoutBill()"
            />
          </div>
        </div>
      </CCard>
    </div>

    <!-- Quick Walk-in Member Registration Modal -->
    <BaseModal
      :open="showQuickMemberModal"
      :title="t('pos.checkout.quickMemberModalTitle')"
      width="30rem"
      @close="showQuickMemberModal = false"
    >
      <div class="form-stack">
        <div>
          <label class="field-label">{{ t('common.phone') }}</label>
          <VInput v-model="quickMemberForm.phone" mono placeholder="0909123456" />
        </div>
        <div>
          <label class="field-label">{{ t('pos.checkout.customerNameLabel') }}</label>
          <VInput
            v-model="quickMemberForm.full_name"
            :placeholder="t('pos.checkout.customerNamePlaceholder')"
            @enter="submitQuickMember()"
          />
        </div>
      </div>
      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="showQuickMemberModal = false"
        />
        <VButton
          variant="primary"
          size="sm"
          uppercase
          :loading="creatingMember"
          :label="t('pos.checkout.createAttachBtn')"
          @click="submitQuickMember()"
        />
      </template>
    </BaseModal>

    <!-- Save Park Bill Label Modal -->
    <BaseModal
      :open="showParkLabelModal"
      :title="t('pos.checkout.parkLabelModalTitle')"
      width="28.5714rem"
      @close="showParkLabelModal = false"
    >
      <div class="form-stack">
        <div>
          <label class="field-label">{{ t('pos.checkout.parkLabelField') }}</label>
          <VInput
            v-model="parkLabelInput"
            :placeholder="t('pos.checkout.parkLabelPlaceholder')"
            @enter="confirmParkBill()"
          />
        </div>
      </div>
      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="showParkLabelModal = false"
        />
        <VButton
          variant="primary"
          size="sm"
          :label="t('pos.parkBillBtn')"
          @click="confirmParkBill()"
        />
      </template>
    </BaseModal>

    <!-- Parked Bills Drawer Modal -->
    <BaseModal
      :open="showParkedModal"
      :title="t('pos.checkout.parkedDrawerTitle', { count: parkedBills.length })"
      width="37.1429rem"
      @close="showParkedModal = false"
    >
      <div v-if="parkedBills.length === 0" class="cart-empty muted">
        {{ t('pos.checkout.parkedEmpty') }}
      </div>
      <div v-else class="parked-list">
        <div v-for="p in parkedBills" :key="p.id" class="parked-card">
          <div class="parked-info">
            <div class="cell-primary">{{ p.label }}</div>
            <div class="cell-sub">
              {{ t('pos.checkout.parkedItemsCount', { count: p.items?.length || 0 }) }} ·
              <strong class="mono">{{ formatCurrency(p.totalVnd) }}</strong>
              <span v-if="p.memberName"> · {{ p.memberName }}</span>
            </div>
          </div>
          <div class="action-row">
            <VButton
              variant="secondary"
              size="xs"
              :label="t('pos.checkout.resumeBtn')"
              @click="resumeParkedBill(p)"
            />
            <VButton
              variant="danger"
              size="xs"
              icon-only
              :icon="Trash2"
              :aria-label="t('pos.checkout.deleteParkedAria')"
              @click="deleteParkedBill(p.id)"
            />
          </div>
        </div>
      </div>
    </BaseModal>

    <!-- 80mm Thermal Receipt Modal (with Post-Bill Claim QR) -->
    <PosReceiptModal
      :open="Boolean(completedReceipt)"
      :bill="completedReceipt"
      @close="completedReceipt = null"
    />
  </div>
</template>

<style scoped>
.shift-remind-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.7143rem;
  flex-wrap: wrap;
  padding: 0.6429rem 0.9286rem;
  border-radius: 0.8571rem;
  background: var(--amber-50);
  border: 0.1071rem solid var(--amber-border);
  color: var(--amber-900);
}

.shift-remind-copy {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  font-size: 0.8929rem;
  font-weight: 600;
}

.checkout-grid {
  display: grid;
  grid-template-columns: minmax(0, 1.55fr) minmax(23.5714rem, 1fr);
  gap: var(--space-4);
  align-items: start;
}

.sku-toolbar {
  width: 100%;
  display: flex;
  flex-direction: column;
  gap: 0.7143rem;
}

.cat-pills {
  display: flex;
  align-items: center;
  gap: 0.4286rem;
  flex-wrap: wrap;
}

.sku-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(14.5rem, 1fr));
  gap: 1rem;
}

.shift-hdr-btn {
  border: none;
  background: transparent;
  padding: 0;
  cursor: pointer;
}

.sku-card {
  position: relative;
  text-align: left;
  background: var(--bg-surface);
  border: 0.1429rem solid var(--border-subtle);
  border-radius: 1.1429rem;
  padding: 0;
  overflow: hidden;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  cursor: pointer;
  box-shadow: var(--shadow-card);
  transition:
    transform 160ms var(--ease-standard),
    border-color 160ms ease,
    box-shadow 160ms ease;
}

.sku-card:hover:not(.out) {
  border-color: var(--primary-400);
  box-shadow: var(--shadow-md);
  transform: translateY(-0.1429rem);
}

.sku-card.in-cart {
  border-color: var(--primary-600);
  box-shadow:
    0 0.5rem 1.2857rem var(--glow-primary-soft),
    0 0 0 0.0714rem var(--primary-500);
}

.sku-card.out {
  cursor: not-allowed;
}

.sku-media {
  position: relative;
  width: 100%;
  aspect-ratio: 16 / 10;
  overflow: hidden;
  background: var(--bg-subtle);
}

.sku-photo {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
  transition: transform 280ms var(--ease-standard);
}

.sku-card:hover:not(.out) .sku-photo {
  transform: scale(1.06);
}

.sku-card.out .sku-photo {
  filter: grayscale(0.75) opacity(0.6);
}

.sku-media-fallback {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
}

.sku-bonus-float {
  position: absolute;
  top: 0.5714rem;
  left: 0.5714rem;
  display: inline-flex;
  align-items: center;
  gap: 0.2143rem;
  padding: 0.2143rem 0.5714rem;
  border-radius: 999rem;
  background: var(--primary-600);
  color: var(--color-white);
  font-size: 0.7143rem;
  font-weight: 800;
  box-shadow: 0 0.2143rem 0.6429rem var(--alpha-black-35);
}

.sku-stock-float {
  position: absolute;
  top: 0.5714rem;
  right: 0.5714rem;
  padding: 0.2143rem 0.5714rem;
  border-radius: 999rem;
  font-size: 0.7143rem;
  font-weight: 700;
  backdrop-filter: blur(0.4286rem);
}

.sku-stock-float.is-ok {
  background: var(--alpha-ink-52);
  color: var(--color-white);
}

.sku-stock-float.is-low {
  background: var(--amber-500);
  color: var(--amber-900);
}

.sku-stock-float.is-out {
  background: var(--rose-600);
  color: var(--color-white);
}

.sku-out-scrim {
  position: absolute;
  inset: 0;
  background: var(--alpha-black-35);
  display: flex;
  align-items: center;
  justify-content: center;
}

.sku-out-scrim span {
  padding: 0.2857rem 0.8571rem;
  border-radius: 999rem;
  background: var(--glass-white-92);
  color: var(--rose-700);
  font-size: 0.8214rem;
  font-weight: 800;
}

.sku-body {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 0.2857rem;
  padding: 0.7857rem 0.9286rem 0.7143rem;
}

.sku-cat-label {
  font-size: 0.7143rem;
  font-weight: 800;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--primary-700);
}

:global(html.dark) .sku-cat-label {
  color: var(--primary-400);
}

.sku-name {
  font-size: 1.0357rem;
  font-weight: 800;
  color: var(--text-primary);
  line-height: 1.3;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.sku-desc {
  margin: 0;
  font-size: 0.8214rem;
  color: var(--text-muted);
  line-height: 1.42;
  min-height: 2.32rem;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.sku-bottom {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
  padding: 0.6429rem 0.9286rem 0.7857rem;
  border-top: 0.0714rem solid var(--border-subtle);
}

.sku-card.in-cart .sku-bottom {
  background: var(--primary-50);
  border-top-color: var(--primary-200);
}

.sku-price-block {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 0.0714rem;
}

.sku-price {
  font-size: 1rem;
  font-weight: 800;
  color: var(--text-primary);
  white-space: nowrap;
  line-height: 1.2;
}

.sku-card.in-cart .sku-price {
  color: var(--primary-700);
}

:global(html.dark) .sku-card.in-cart .sku-price {
  color: var(--primary-400);
}

.sku-unit-sub {
  font-size: 0.7143rem;
  font-weight: 600;
  color: var(--text-muted);
  line-height: 1.1;
}

.sku-plus-btn {
  width: 2.4286rem;
  height: 2.4286rem;
  border-radius: 0.7857rem;
  border: none;
  background: linear-gradient(180deg, var(--primary-500) 0%, var(--primary-600) 100%);
  color: var(--color-white);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  cursor: pointer;
  box-shadow: 0 0.2143rem 0.6429rem var(--glow-primary-mid);
  transition:
    transform 120ms ease,
    filter 120ms ease;
}

.sku-plus-btn:hover:not(:disabled) {
  filter: brightness(1.06);
  transform: scale(1.05);
}

.sku-plus-btn:disabled {
  background: var(--bg-muted);
  color: var(--text-disabled);
  box-shadow: none;
  cursor: not-allowed;
}

.sku-inline-stepper {
  display: inline-flex;
  align-items: center;
  gap: 0.2143rem;
  padding: 0.2143rem;
  border-radius: 0.7857rem;
  background: var(--bg-surface);
  border: 0.1071rem solid var(--primary-300);
  flex-shrink: 0;
}

.step-btn {
  width: 1.8571rem;
  height: 1.8571rem;
  border-radius: 0.5714rem;
  border: none;
  background: var(--primary-50);
  color: var(--primary-700);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  transition: background-color 120ms ease;
}

.step-btn:hover {
  background: var(--primary-100);
}

.step-btn--plus {
  background: var(--primary-600);
  color: var(--color-white);
}

.step-btn--plus:hover {
  background: var(--primary-700);
}

.step-qty {
  min-width: 1.5rem;
  text-align: center;
  font-size: 0.8929rem;
  font-weight: 800;
  color: var(--primary-800);
}

.cart-thumb {
  width: 2.8571rem;
  height: 2.8571rem;
  border-radius: 0.6429rem;
  object-fit: cover;
  flex-shrink: 0;
  border: 0.0714rem solid var(--border-subtle);
}

.bill-card {
  position: sticky;
  top: calc(var(--sysbar-height) + var(--header-height) + var(--tags-height) + 1rem);
}

.bill-body {
  display: flex;
  flex-direction: column;
  gap: 0.8571rem;
}

.member-input-row {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 0.5714rem;
}

.member-input-flex {
  flex: 1 1 12.8571rem;
  min-width: 0;
}

.attached-member-card {
  background: var(--primary-50);
  border: 0.1429rem solid var(--primary-border);
  border-radius: 1rem;
  padding: 0.8571rem;
  display: flex;
  flex-direction: column;
  gap: 0.7143rem;
}

.att-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
}

.att-meta {
  display: flex;
  align-items: center;
  gap: 0.3571rem;
  flex-wrap: wrap;
  font-size: 0.8214rem;
  color: var(--text-secondary);
  margin-top: 0.1429rem;
}

.att-tier {
  display: inline-flex;
  align-items: center;
  gap: 0.2143rem;
  color: var(--primary-750);
  font-weight: 700;
}

.preview-points-bar {
  display: flex;
  align-items: center;
  gap: 0.4286rem;
  padding: 0.5rem 0.7143rem;
  border-radius: 0.7143rem;
  background: var(--emerald-100);
  border: 0.1071rem solid var(--emerald-border);
  color: var(--emerald-900);
  font-size: 0.8571rem;
  font-weight: 700;
}

.voucher-strip {
  display: flex;
  flex-direction: column;
  gap: 0.4286rem;
}

.voucher-lbl {
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
  font-size: 0.8214rem;
  font-weight: 700;
  color: var(--text-secondary);
}

.voucher-pills {
  display: flex;
  flex-wrap: wrap;
  gap: 0.4286rem;
}

.cart-list {
  display: flex;
  flex-direction: column;
  gap: 0.5714rem;
  max-height: 17.1429rem;
  overflow-y: auto;
}

.cart-empty {
  text-align: center;
  padding: 1.4286rem 0.8571rem;
  border: 0.1429rem dashed var(--border-color);
  border-radius: 0.8571rem;
  font-size: 0.8929rem;
}

.cart-row {
  display: flex;
  align-items: center;
  gap: 0.7143rem;
  padding: 0.5714rem 0.7143rem;
  border-radius: 0.8571rem;
  background: var(--bg-canvas);
  border: 0.1071rem solid var(--border-subtle);
}

.cart-info {
  flex: 1;
  min-width: 0;
}

.qty-ctrl {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
}

.qty-btn {
  width: 1.8571rem;
  height: 1.8571rem;
  border-radius: 0.5714rem;
  border: 0.1429rem solid var(--border-color);
  background: var(--bg-surface);
  color: var(--text-primary);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
}

.qty-btn:hover {
  border-color: var(--primary-500);
  color: var(--primary-600);
}

.qty-num {
  min-width: 1.4286rem;
  text-align: center;
  font-size: 0.9286rem;
  font-weight: 800;
}

.cart-line-total {
  font-size: 0.8929rem;
  font-weight: 700;
  min-width: 5.1429rem;
  text-align: right;
}

.bill-summary {
  display: flex;
  flex-direction: column;
  gap: 0.5714rem;
  padding-top: 0.7143rem;
  border-top: 0.1429rem solid var(--border-subtle);
}

.sum-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.7143rem;
  font-size: 0.9286rem;
}

.disc-wrap {
  width: 9.2857rem;
}

.checkout-panel {
  background: var(--bg-canvas);
  border: 0.1429rem solid var(--border-color);
  border-radius: 1rem;
  padding: 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.8571rem;
}

.checkout-top {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 0.7143rem;
  flex-wrap: wrap;
}

.checkout-label {
  font-size: 0.7857rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--text-muted);
}

.checkout-amount {
  font-size: 1.5714rem;
  font-weight: 800;
  color: var(--primary-700);
  line-height: 1.2;
}

:global(html.dark) .checkout-amount {
  color: var(--primary-400);
}

.pay-methods {
  display: inline-flex;
  gap: 0.4286rem;
}

.guest-qr-tip {
  margin-top: 0.4286rem;
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
  font-size: 0.8214rem;
  color: var(--text-muted);
}

.copilot-bar {
  display: flex;
  align-items: center;
  gap: 0.4286rem;
  padding: 0.5rem 0.7143rem;
  border-radius: 0.7143rem;
  background: var(--amber-75);
  border: 0.1071rem solid var(--amber-200);
  color: var(--amber-850);
  font-size: 0.8214rem;
  line-height: 1.35;
}

.copilot-bar.unlocked {
  background: var(--emerald-75);
  border-color: var(--emerald-150);
  color: var(--emerald-800);
}

.cart-row-wrap {
  display: flex;
  flex-direction: column;
  gap: 0.4286rem;
}

.cart-sub-row {
  display: flex;
  align-items: center;
  gap: 0.5714rem;
  flex-wrap: wrap;
}

.note-chip-btn {
  border: 0.0714rem dashed var(--border-color);
  background: var(--bg-surface);
  color: var(--text-muted);
  border-radius: 999rem;
  padding: 0.0714rem 0.5rem;
  font-size: 0.75rem;
  font-weight: 600;
  display: inline-flex;
  align-items: center;
  gap: 0.2857rem;
  cursor: pointer;
}

.note-chip-btn.active {
  border-style: solid;
  border-color: var(--primary-500);
  background: var(--primary-50);
  color: var(--amber-750);
}

.item-note-drawer {
  padding: 0.5714rem 0.7143rem;
  border-radius: 0.7143rem;
  background: var(--bg-subtle);
  border: 0.1071rem solid var(--border-subtle);
  display: flex;
  flex-direction: column;
  gap: 0.4286rem;
}

.preset-tags {
  display: flex;
  flex-wrap: wrap;
  gap: 0.3571rem;
}

.preset-tag {
  border: 0.1071rem solid var(--border-color);
  background: var(--bg-surface);
  color: var(--text-secondary);
  border-radius: 999rem;
  padding: 0.1429rem 0.5714rem;
  font-size: 0.7857rem;
  font-weight: 700;
  cursor: pointer;
}

.preset-tag.active {
  border-color: var(--primary-600);
  background: var(--primary-50);
  color: var(--amber-750);
}

.disc-label-group {
  display: flex;
  align-items: center;
  gap: 0.4286rem;
  flex-wrap: wrap;
}

.pct-chips,
.cash-chips {
  display: inline-flex;
  align-items: center;
  gap: 0.2857rem;
  flex-wrap: wrap;
}

.pct-chip {
  border: 0.1071rem solid var(--border-color);
  background: var(--bg-surface);
  color: var(--text-secondary);
  border-radius: 0.5714rem;
  padding: 0.1429rem 0.5rem;
  font-size: 0.7857rem;
  font-weight: 700;
  cursor: pointer;
}

.pct-chip:hover {
  border-color: var(--primary-500);
  color: var(--primary-700);
}

.cash-calc-box {
  padding: 0.6429rem 0.7143rem;
  border-radius: 0.7143rem;
  background: var(--bg-surface);
  border: 0.1071rem solid var(--border-subtle);
  display: flex;
  flex-direction: column;
  gap: 0.5714rem;
}

.cash-row {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 0.7143rem;
}

.cash-input-col {
  flex: 1;
}

.cash-change-col {
  text-align: right;
  min-width: 7.5rem;
}

.cash-lbl {
  display: block;
  font-size: 0.75rem;
  font-weight: 700;
  color: var(--text-muted);
  margin-bottom: 0.2143rem;
}

.parked-list {
  display: flex;
  flex-direction: column;
  gap: 0.5714rem;
}

.parked-card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.7143rem;
  padding: 0.7143rem 0.8571rem;
  border-radius: 0.8571rem;
  background: var(--bg-canvas);
  border: 0.1429rem solid var(--border-subtle);
}

.parked-info {
  min-width: 0;
  flex: 1;
}

@media (max-width: 65rem) {
  .checkout-grid {
    grid-template-columns: 1fr;
  }
  .bill-card {
    position: static;
  }
}

@media (max-width: 30rem) {
  .sku-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 0.6429rem;
  }
}
</style>
