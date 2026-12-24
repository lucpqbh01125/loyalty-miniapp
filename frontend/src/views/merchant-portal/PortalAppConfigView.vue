<script setup>
import { onMounted, reactive, ref } from 'vue'
import { MapPin, Save, SlidersHorizontal, Smartphone, Store, Truck } from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import CustomerAppShell from '@/views/customer-app/CustomerAppShell.vue'
import { CCard, VButton, VInput, VStatus } from '@/components/ui'
import { orderApi } from '@/api'
import { useI18n } from '@/i18n'
import { pushToast } from '@/stores/toast.store'
import { bumpSyncTick } from '@/stores/workspace.store'

defineProps({
  embedded: { type: Boolean, default: false },
})

const { t } = useI18n()

const loading = ref(true)
const loadError = ref('')
const saving = ref(false)
const savingStoreId = ref(null)
const stores = ref([])

const form = reactive({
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

function hasPayment(code) {
  return Array.isArray(form.payment_methods) && form.payment_methods.includes(code)
}

function togglePayment(code) {
  const list = Array.isArray(form.payment_methods) ? [...form.payment_methods] : []
  const idx = list.indexOf(code)
  if (idx >= 0) {
    if (list.length > 1) list.splice(idx, 1)
  } else {
    list.push(code)
  }
  form.payment_methods = list
}

async function loadConfig() {
  loading.value = true
  loadError.value = ''
  try {
    const [cfgRes, storesRes] = await Promise.all([
      orderApi.getPortalAppConfig(),
      orderApi.listPortalStoreLocations().catch(() => ({ data: [] })),
    ])
    const data = cfgRes?.data || {}
    Object.assign(form, {
      enable_ordering: data.enable_ordering ?? true,
      enable_delivery: data.enable_delivery ?? true,
      enable_pickup: data.enable_pickup ?? true,
      enable_store_locator: data.enable_store_locator ?? true,
      enable_loyalty_checkout: data.enable_loyalty_checkout ?? true,
      delivery_fee_default: Number(data.delivery_fee_default ?? 15000),
      free_delivery_threshold: Number(data.free_delivery_threshold ?? 200000),
      max_delivery_radius_km: Number(data.max_delivery_radius_km ?? 15),
      min_order_amount: Number(data.min_order_amount ?? 0),
      payment_methods: Array.isArray(data.payment_methods)
        ? data.payment_methods
        : ['COD', 'BANK_TRANSFER'],
    })

    const rawStores = Array.isArray(storesRes?.data) ? storesRes.data : []
    stores.value = rawStores.map((s) => ({
      ...s,
      latitude: s.latitude ?? 21.0645,
      longitude: s.longitude ?? 105.7875,
      open_hours: s.open_hours || '07:30 - 22:30',
      phone: s.phone || '0909123456',
    }))
  } catch (e) {
    loadError.value = e?.message || t('portal.appConfig.loadError')
  } finally {
    loading.value = false
  }
}

async function saveConfig() {
  saving.value = true
  try {
    await orderApi.updatePortalAppConfig({ ...form })
    pushToast({ title: t('portal.appConfig.savedToast'), type: 'success' })
    bumpSyncTick()
  } catch (e) {
    pushToast({ title: e?.message || t('portal.appConfig.saveError'), type: 'error' })
  } finally {
    saving.value = false
  }
}

function fillSampleCoords(store, idx) {
  if (idx === 0) {
    store.address = t('portal.appConfig.defaultHanoiAddr')
  }
  store.latitude = Number((21.0645 + idx * 0.012).toFixed(4))
  store.longitude = Number((105.7875 + idx * 0.015).toFixed(4))
  if (!store.open_hours) store.open_hours = '07:30 - 22:30'
  if (!store.phone) store.phone = '0909123456'
}

async function saveStoreLocation(store) {
  savingStoreId.value = store.id
  try {
    await orderApi.updateStoreLocation(store.id, {
      address: store.address,
      latitude: Number(store.latitude),
      longitude: Number(store.longitude),
      open_hours: store.open_hours,
      phone: store.phone,
    })
    pushToast({ title: t('portal.appConfig.storeSavedToast'), type: 'success' })
    bumpSyncTick()
  } catch (e) {
    pushToast({ title: e?.message || t('portal.appConfig.saveError'), type: 'error' })
  } finally {
    savingStoreId.value = null
  }
}

onMounted(loadConfig)
</script>

<template>
  <div class="cfg-page">
    <PageHeader
      v-if="!embedded"
      :title="t('portal.appConfig.pageTitle')"
      :subtitle="t('portal.appConfig.pageSubtitle')"
      :icon="SlidersHorizontal"
    >
      <template #actions>
        <VButton
          variant="primary"
          size="sm"
          :icon="Save"
          :loading="saving"
          :disabled="loading"
          :label="saving ? t('portal.appConfig.savingBtn') : t('portal.appConfig.saveBtn')"
          @click="saveConfig()"
        />
      </template>
    </PageHeader>

    <div v-else class="embedded-bar">
      <VButton
        variant="primary"
        size="sm"
        :icon="Save"
        :loading="saving"
        :disabled="loading"
        :label="saving ? t('portal.appConfig.savingBtn') : t('portal.appConfig.saveBtn')"
        @click="saveConfig()"
      />
    </div>

    <AsyncStateBlock
      v-if="loading || loadError"
      :loading="loading"
      :error="loadError"
      @retry="loadConfig()"
    />

    <div v-else class="cfg-split">
      <div class="cfg-main">
        <!-- Feature Toggles -->
        <CCard :title="t('portal.appConfig.togglesTitle')" :icon="SlidersHorizontal" tone="fox">
          <div class="toggle-list">
            <label class="toggle-row">
              <div>
                <div class="toggle-name">{{ t('portal.appConfig.orderingLabel') }}</div>
                <div class="toggle-desc">{{ t('portal.appConfig.orderingDesc') }}</div>
              </div>
              <input type="checkbox" v-model="form.enable_ordering" class="switch-toggle" />
            </label>

            <label class="toggle-row">
              <div>
                <div class="toggle-name">{{ t('portal.appConfig.deliveryLabel') }}</div>
                <div class="toggle-desc">{{ t('portal.appConfig.deliveryDesc') }}</div>
              </div>
              <input
                type="checkbox"
                v-model="form.enable_delivery"
                :disabled="!form.enable_ordering"
                class="switch-toggle"
              />
            </label>

            <label class="toggle-row">
              <div>
                <div class="toggle-name">{{ t('portal.appConfig.pickupLabel') }}</div>
                <div class="toggle-desc">{{ t('portal.appConfig.pickupDesc') }}</div>
              </div>
              <input
                type="checkbox"
                v-model="form.enable_pickup"
                :disabled="!form.enable_ordering"
                class="switch-toggle"
              />
            </label>

            <label class="toggle-row">
              <div>
                <div class="toggle-name">{{ t('portal.appConfig.locatorLabel') }}</div>
                <div class="toggle-desc">{{ t('portal.appConfig.locatorDesc') }}</div>
              </div>
              <input type="checkbox" v-model="form.enable_store_locator" class="switch-toggle" />
            </label>

            <label class="toggle-row">
              <div>
                <div class="toggle-name">{{ t('portal.appConfig.loyaltyLabel') }}</div>
                <div class="toggle-desc">{{ t('portal.appConfig.loyaltyDesc') }}</div>
              </div>
              <input
                type="checkbox"
                v-model="form.enable_loyalty_checkout"
                :disabled="!form.enable_ordering"
                class="switch-toggle"
              />
            </label>
          </div>
        </CCard>

        <!-- Delivery & Payment Rules -->
        <CCard :title="t('portal.appConfig.rulesTitle')" :icon="Truck" tone="info">
          <div class="rules-grid">
            <div class="field-item">
              <label class="field-lbl">{{ t('portal.appConfig.deliveryFeeLabel') }}</label>
              <VInput v-model.number="form.delivery_fee_default" type="number" size="sm" />
            </div>
            <div class="field-item">
              <label class="field-lbl">{{ t('portal.appConfig.freeThresholdLabel') }}</label>
              <VInput v-model.number="form.free_delivery_threshold" type="number" size="sm" />
            </div>
            <div class="field-item">
              <label class="field-lbl">{{ t('portal.appConfig.maxRadiusLabel') }}</label>
              <VInput
                v-model.number="form.max_delivery_radius_km"
                type="number"
                step="0.5"
                size="sm"
              />
            </div>
            <div class="field-item">
              <label class="field-lbl">{{ t('portal.appConfig.minOrderLabel') }}</label>
              <VInput v-model.number="form.min_order_amount" type="number" size="sm" />
            </div>
          </div>

          <div class="pay-section">
            <div class="field-lbl">{{ t('portal.appConfig.paymentMethodsLabel') }}</div>
            <div class="pay-chips">
              <VButton
                size="xs"
                :variant="hasPayment('COD') ? 'primary' : 'tertiary'"
                :label="t('portal.appConfig.codLabel')"
                @click="togglePayment('COD')"
              />
              <VButton
                size="xs"
                :variant="hasPayment('BANK_TRANSFER') ? 'primary' : 'tertiary'"
                :label="t('portal.appConfig.bankLabel')"
                @click="togglePayment('BANK_TRANSFER')"
              />
            </div>
          </div>
        </CCard>

        <!-- Branch GPS Coordinates -->
        <CCard
          :title="t('portal.appConfig.storesTitle')"
          :subtitle="t('portal.appConfig.storesDesc')"
          :icon="Store"
          tone="success"
        >
          <div class="stores-list">
            <div v-for="(store, idx) in stores" :key="store.id" class="store-box">
              <div class="store-box-head">
                <div class="store-box-title">
                  <Store :size="16" />
                  <strong>{{ store.name }}</strong>
                  <VStatus tone="neutral" size="xs">{{ store.code }}</VStatus>
                </div>
                <div class="store-box-actions">
                  <VButton
                    variant="tertiary"
                    size="xs"
                    :icon="MapPin"
                    :label="t('portal.appConfig.fillSampleBtn')"
                    @click="fillSampleCoords(store, idx)"
                  />
                  <VButton
                    variant="primary"
                    size="xs"
                    :icon="Save"
                    :loading="savingStoreId === store.id"
                    :label="t('portal.appConfig.saveStoreBtn')"
                    @click="saveStoreLocation(store)"
                  />
                </div>
              </div>

              <div class="store-fields">
                <div class="field-item span-2">
                  <label class="field-lbl">{{ t('portal.appConfig.addressLabel') }}</label>
                  <VInput v-model="store.address" size="sm" />
                </div>
                <div class="field-item">
                  <label class="field-lbl">{{ t('portal.appConfig.latLabel') }}</label>
                  <VInput v-model.number="store.latitude" type="number" step="0.0001" size="sm" />
                </div>
                <div class="field-item">
                  <label class="field-lbl">{{ t('portal.appConfig.lngLabel') }}</label>
                  <VInput v-model.number="store.longitude" type="number" step="0.0001" size="sm" />
                </div>
                <div class="field-item">
                  <label class="field-lbl">{{ t('portal.appConfig.hoursLabel') }}</label>
                  <VInput v-model="store.open_hours" size="sm" />
                </div>
                <div class="field-item">
                  <label class="field-lbl">{{ t('portal.appConfig.phoneLabel') }}</label>
                  <VInput v-model="store.phone" size="sm" />
                </div>
              </div>
            </div>
          </div>
        </CCard>
      </div>

      <!-- Live iPhone Preview -->
      <div class="cfg-preview">
        <CCard padding="sm">
          <div class="preview-head">
            <Smartphone :size="15" />
            <span>{{ t('portal.appConfig.livePreviewTitle') }}</span>
          </div>
        </CCard>
        <CustomerAppShell
          preview-mode
          :preview-order-config="form"
          initial-tab="order"
        />
      </div>
    </div>
  </div>
</template>

<style scoped>
.cfg-page {
  display: flex;
  flex-direction: column;
  gap: 1.1429rem;
}

.embedded-bar {
  display: flex;
  justify-content: flex-end;
}

.cfg-split {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 26.7143rem;
  gap: 1.1429rem;
  align-items: start;
}

.cfg-main {
  display: flex;
  flex-direction: column;
  gap: 1.1429rem;
}

.cfg-preview {
  position: sticky;
  top: 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.7143rem;
}

.preview-head {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
  font-size: var(--text-sm);
  font-weight: 700;
  color: var(--text-primary);
}

.toggle-list {
  display: flex;
  flex-direction: column;
}

.toggle-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.7857rem 0;
  border-bottom: 0.0714rem solid var(--border-subtle);
  cursor: pointer;
}

.toggle-row:last-child {
  border-bottom: none;
}

.toggle-name {
  font-size: var(--text-base);
  font-weight: 600;
  color: var(--text-primary);
}

.toggle-desc {
  font-size: var(--text-xs);
  color: var(--text-secondary);
  margin-top: 0.1429rem;
}

.rules-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.8571rem;
}

.field-item {
  display: flex;
  flex-direction: column;
  gap: 0.3571rem;
}

.field-lbl {
  font-size: var(--text-xs);
  font-weight: 600;
  color: var(--text-secondary);
}

.pay-section {
  margin-top: 1.1429rem;
  padding-top: 1rem;
  border-top: 0.0714rem solid var(--border-subtle);
  display: flex;
  flex-direction: column;
  gap: 0.5714rem;
}

.pay-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5714rem;
}

.stores-list {
  display: flex;
  flex-direction: column;
  gap: 0.8571rem;
}

.store-box {
  padding: 0.8571rem;
  border-radius: var(--radius-md);
  border: 0.0714rem solid var(--border-color);
  background: var(--bg-subtle);
  display: flex;
  flex-direction: column;
  gap: 0.7857rem;
}

.store-box-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.7143rem;
  flex-wrap: wrap;
}

.store-box-title {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  color: var(--text-primary);
}

.store-box-actions {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
}

.store-fields {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 0.7143rem;
}

.span-2 {
  grid-column: span 2;
}

@media (max-width: 78rem) {
  .cfg-split {
    grid-template-columns: 1fr;
  }
  .cfg-preview {
    position: static;
  }
}

@media (max-width: 64rem) {
  .store-fields {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>
