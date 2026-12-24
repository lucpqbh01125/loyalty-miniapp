<script setup>
import { computed, reactive, ref, watch } from 'vue'
import {
  BookOpen,
  CheckCircle2,
  Eye,
  Pencil,
  PlugZap,
  Plus,
  Power,
  RefreshCw,
  Send,
  Webhook,
  Zap,
} from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BaseModal from '@/components/base/BaseModal.vue'
import BasePagination from '@/components/base/BasePagination.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import PosIntegrationGuideModal from '@/components/workspace/PosIntegrationGuideModal.vue'
import { CCard, VButton, VInput, VSelect, VStatus } from '@/components/ui'
import { platformApi } from '@/api'
import { POS_VENDORS, getPosVendorLabel } from '@/constants'
import { useI18n } from '@/i18n'
import { formatCurrency, formatDateTime, formatNumber } from '@/composables/useFormat'
import { bumpSyncTick, workspaceStore } from '@/stores/workspace.store'
import { fetchAppHomeData } from '@/stores/platform.store'
import { pushToast } from '@/stores/toast.store'

const { t } = useI18n()

const connectors = ref([])
const vendorBreakdown = ref([])
const webhookLogs = ref([])
const tenantsList = ref([])
const loading = ref(false)
const loadError = ref('')
const tenantFilter = ref('ALL')
const vendorFilter = ref('ALL')
const page = ref(1)
const PAGE_SIZE = 8

const guideOpen = ref(false)
const guideConnector = ref(null)
const inspectingWebhook = ref(null)

const showConnectorModal = ref(false)
const editingConnectorId = ref(null)
const savingConnector = ref(false)
const connForm = reactive({
  tenant_id: '',
  connector_code: '',
  vendor: 'KIOTVIET',
  display_name: '',
  store_id: '',
  sync_bills: true,
  sync_refunds: true,
  sync_members: true,
  is_active: true,
})

const simForm = reactive({
  connector_id: '',
  member_ref: '',
  external_order_id: '',
  amount_vnd: 250000,
})
const simulating = ref(false)
const simFeedback = ref(null)

const vendorStatsMap = computed(() => {
  const map = new Map()
  for (const row of vendorBreakdown.value) {
    map.set(row.vendor, row)
  }
  return map
})

const tenantFilterOptions = computed(() => [
  { label: t('platform.posHub.allTenants'), value: 'ALL' },
  ...tenantsList.value.map((tn) => ({ label: `${tn.name} (${tn.code})`, value: tn.id })),
])

const tenantSelectOptions = computed(() =>
  tenantsList.value.map((tn) => ({ label: tn.name, sub: tn.code, value: tn.id }))
)

const vendorFilterOptions = computed(() => [
  { label: t('platform.posHub.allVendors'), value: 'ALL' },
  ...POS_VENDORS.map((v) => ({ label: v.label, value: v.code })),
])

const vendorSelectOptions = computed(() =>
  POS_VENDORS.map((v) => ({ label: v.label, value: v.code }))
)

const activeConnectorOptions = computed(() =>
  connectors.value.map((c) => ({
    label: `${c.display_name} (${getPosVendorLabel(c.vendor)})`,
    sub: `${c.tenant_code} · ${c.connector_code}`,
    value: c.id,
  }))
)

const selectedSimConnector = computed(
  () => connectors.value.find((c) => c.id === simForm.connector_id) || null
)

const simMemberSuggestions = computed(() => {
  const tid = selectedSimConnector.value?.tenant_id
  if (!tid) return []
  const wsTenant = workspaceStore.tenants.find((tn) => tn.id === tid)
  const list = Array.isArray(wsTenant?.sample_members) ? wsTenant.sample_members : []
  return list.map((m) => ({
    key: m.id,
    label: m.full_name,
    sub: m.phone || m.member_code,
    meta: m.member_code,
    value: m.member_code,
  }))
})

const modalStoreOptions = computed(() => {
  const wsTenant = workspaceStore.tenants.find((tn) => tn.id === connForm.tenant_id)
  const stores = Array.isArray(wsTenant?.stores) ? wsTenant.stores : []
  return [
    { label: t('platform.posHub.allBranchesOpt'), value: '' },
    ...stores.map((s) => ({ label: `${s.name} (${s.code})`, value: s.id })),
  ]
})

function vendorTone(code) {
  const found = POS_VENDORS.find((v) => v.code === code)
  return found?.tone || 'neutral'
}

async function loadHubData() {
  loading.value = true
  loadError.value = ''
  try {
    const [hubRes, tnRes, whRes] = await Promise.all([
      platformApi.getPosConnectors({
        tenant_id: tenantFilter.value !== 'ALL' ? tenantFilter.value : undefined,
        vendor: vendorFilter.value !== 'ALL' ? vendorFilter.value : undefined,
      }),
      platformApi.getTenants(),
      platformApi.getPosWebhooks({
        tenant_id: tenantFilter.value !== 'ALL' ? tenantFilter.value : undefined,
        vendor: vendorFilter.value !== 'ALL' ? vendorFilter.value : undefined,
        limit: 30,
      }),
    ])
    connectors.value = Array.isArray(hubRes.data?.connectors) ? hubRes.data.connectors : []
    vendorBreakdown.value = Array.isArray(hubRes.data?.vendor_breakdown)
      ? hubRes.data.vendor_breakdown
      : []
    tenantsList.value = Array.isArray(tnRes.data) ? tnRes.data : []
    webhookLogs.value = Array.isArray(whRes.data) ? whRes.data : []

    if (!simForm.connector_id && connectors.value.length > 0) {
      const firstActive = connectors.value.find((c) => c.is_active) || connectors.value[0]
      simForm.connector_id = firstActive.id
    }
  } catch (err) {
    loadError.value = err.message || t('platform.posHub.loadFailed')
  } finally {
    loading.value = false
  }
}

watch(
  [() => workspaceStore.syncTick, tenantFilter, vendorFilter],
  () => {
    page.value = 1
    loadHubData()
  },
  { immediate: true }
)

watch(
  () => simForm.connector_id,
  () => {
    const first = simMemberSuggestions.value[0]
    if (first && !simForm.member_ref) {
      simForm.member_ref = first.value
    }
  }
)

const pagedConnectors = computed(() => {
  const start = (page.value - 1) * PAGE_SIZE
  return connectors.value.slice(start, start + PAGE_SIZE)
})

const guideApiKey = computed(() => {
  const tid = guideConnector.value?.tenant_id
  const wsTenant = workspaceStore.tenants.find((tn) => tn.id === tid) || workspaceStore.tenants[0]
  return wsTenant?.demo_api_key || ''
})

function openGuide(connector = null) {
  guideConnector.value = connector
  guideOpen.value = true
}

async function onWebhookSimulated() {
  await Promise.all([loadHubData(), fetchAppHomeData()])
  bumpSyncTick()
}

function openCreateConnector() {
  editingConnectorId.value = null
  const firstTenant = tenantsList.value[0]
  connForm.tenant_id = firstTenant?.id || ''
  connForm.vendor = 'SAPO'
  connForm.connector_code = firstTenant ? `${firstTenant.code}-SAPO-02` : 'POS-SAPO-01'
  connForm.display_name = firstTenant ? `${firstTenant.name} - Sapo POS` : 'Sapo POS'
  connForm.store_id = ''
  connForm.sync_bills = true
  connForm.sync_refunds = true
  connForm.sync_members = true
  connForm.is_active = true
  showConnectorModal.value = true
}

function openEditConnector(c) {
  editingConnectorId.value = c.id
  connForm.tenant_id = c.tenant_id
  connForm.vendor = c.vendor
  connForm.connector_code = c.connector_code
  connForm.display_name = c.display_name
  connForm.store_id = c.store_id || ''
  connForm.sync_bills = Boolean(c.sync_bills)
  connForm.sync_refunds = Boolean(c.sync_refunds)
  connForm.sync_members = Boolean(c.sync_members)
  connForm.is_active = Boolean(c.is_active)
  showConnectorModal.value = true
}

async function submitConnector() {
  if (savingConnector.value) return
  savingConnector.value = true
  try {
    if (editingConnectorId.value) {
      await platformApi.updatePosConnector(editingConnectorId.value, {
        display_name: connForm.display_name.trim(),
        store_id: connForm.store_id || null,
        sync_bills: connForm.sync_bills,
        sync_refunds: connForm.sync_refunds,
        sync_members: connForm.sync_members,
        is_active: connForm.is_active,
      })
      pushToast({
        title: t('platform.posHub.connectorUpdatedTitle'),
        message: connForm.display_name,
        type: 'success',
      })
    } else {
      await platformApi.createPosConnector({
        tenant_id: connForm.tenant_id,
        connector_code: connForm.connector_code.trim().toUpperCase(),
        vendor: connForm.vendor,
        display_name: connForm.display_name.trim(),
        store_id: connForm.store_id || null,
        sync_bills: connForm.sync_bills,
        sync_refunds: connForm.sync_refunds,
        sync_members: connForm.sync_members,
      })
      pushToast({
        title: t('platform.posHub.connectorCreatedTitle'),
        message: `${connForm.connector_code} (${getPosVendorLabel(connForm.vendor)})`,
        type: 'success',
      })
    }
    showConnectorModal.value = false
    await loadHubData()
  } catch (err) {
    pushToast({ title: t('common.saveFailed'), message: err.message, type: 'error' })
  } finally {
    savingConnector.value = false
  }
}

async function handleToggleConnector(c) {
  try {
    const res = await platformApi.togglePosConnector(c.id)
    pushToast({
      title: res.message || c.connector_code,
      message: `${c.tenant_code} · ${getPosVendorLabel(c.vendor)}`,
      type: c.is_active ? 'warning' : 'success',
    })
    await loadHubData()
  } catch (err) {
    pushToast({ title: t('common.updateFailed'), message: err.message, type: 'error' })
  }
}

async function runLivePosSimulation() {
  if (!simForm.connector_id || simulating.value) return
  const refVal = String(simForm.member_ref || '').trim()
  if (!refVal) {
    pushToast({
      title: t('common.missingInfo'),
      message: t('platform.posHub.simMissingMember'),
      type: 'warning',
    })
    return
  }
  simulating.value = true
  simFeedback.value = null
  const isPhone = /^0?\d{8,13}$/.test(refVal.replace(/\s+/g, ''))
  try {
    const res = await platformApi.simulatePosOrder({
      connector_id: simForm.connector_id,
      member_code: isPhone ? null : refVal,
      phone: isPhone ? refVal : null,
      external_order_id: simForm.external_order_id.trim() || null,
      amount_vnd: Number(simForm.amount_vnd) || 0,
    })
    const d = res.data || {}
    const msg = t('platform.posHub.simSuccessBanner', {
      source: d.pos_source || selectedSimConnector.value?.vendor || 'POS',
      orderId: d.external_order_id || 'POS',
      points: formatNumber(d.points_earned || 0),
      amount: formatCurrency(d.amount_vnd || simForm.amount_vnd),
    })
    simFeedback.value = { type: 'success', text: msg }
    pushToast({
      title: t('platform.posHub.simSuccessTitle'),
      message: msg,
      type: 'success',
    })
    simForm.external_order_id = ''
    await Promise.all([loadHubData(), fetchAppHomeData()])
    bumpSyncTick()
  } catch (err) {
    simFeedback.value = { type: 'error', text: err.message }
    pushToast({
      title: t('platform.posHub.simFailedTitle'),
      message: err.message,
      type: 'error',
    })
  } finally {
    simulating.value = false
  }
}
</script>

<template>
  <div class="page-stack">
    <PageHeader :title="t('platform.posHub.title')" :subtitle="t('platform.posHub.subtitle')">
      <template #badge>
        <VStatus tone="success" size="sm" dot>{{ t('platform.posHub.vendorAgnosticBadge') }}</VStatus>
      </template>
      <template #actions>
        <VButton
          variant="secondary"
          size="sm"
          :icon="BookOpen"
          :label="t('platform.guide.openBlueprintBtn')"
          @click="openGuide(connectors[0] || null)"
        />
        <VButton
          variant="tertiary"
          size="sm"
          :icon="RefreshCw"
          :loading="loading"
          :label="t('common.refresh')"
          @click="loadHubData()"
        />
        <VButton
          variant="primary"
          size="sm"
          uppercase
          :icon="Plus"
          :label="t('platform.posHub.addConnectorBtn')"
          @click="openCreateConnector()"
        />
      </template>
    </PageHeader>

    <!-- Supported Multi-POS Vendors Grid -->
    <div class="vendor-card-grid">
      <button
        v-for="v in POS_VENDORS"
        :key="v.code"
        type="button"
        class="vendor-eco-card"
        :class="{ active: vendorFilter === v.code }"
        @click="vendorFilter = vendorFilter === v.code ? 'ALL' : v.code"
      >
        <div class="vendor-eco-top">
          <VStatus :tone="v.tone" size="xs">{{ v.label }}</VStatus>
          <span class="mono vendor-eco-cnt">
            {{ formatNumber(vendorStatsMap.get(v.code)?.active_count || 0) }}
          </span>
        </div>
        <div class="vendor-eco-sub">
          {{
            t('platform.posHub.syncedOrdersSub', {
              count: formatNumber(vendorStatsMap.get(v.code)?.total_synced_orders || 0),
            })
          }}
        </div>
      </button>
    </div>

    <!-- Cross-Tenant POS Connectors Table -->
    <CCard
      :title="t('platform.posHub.connectorsCardTitle')"
      :icon="PlugZap"
      tone="success"
      padding="flush"
    >
      <template #toolbar>
        <div class="filter-col">
          <VSelect v-model="tenantFilter" :options="tenantFilterOptions" />
        </div>
        <div class="filter-col">
          <VSelect v-model="vendorFilter" :options="vendorFilterOptions" />
        </div>
        <span class="fx-filter-count">
          {{ t('platform.posHub.connectorsCount', { count: connectors.length }) }}
        </span>
      </template>

      <AsyncStateBlock
        v-if="loading || loadError || connectors.length === 0"
        :loading="loading"
        :error="loadError"
        :empty="connectors.length === 0"
        :loading-text="t('common.loadingData')"
        :empty-title="t('platform.posHub.emptyConnectors')"
        @retry="loadHubData()"
      />

      <template v-else>
        <div class="data-table-wrap">
          <table class="data-table">
            <thead>
              <tr>
                <th>{{ t('platform.posHub.colConnector') }}</th>
                <th>{{ t('platform.posHub.colVendor') }}</th>
                <th>{{ t('platform.tenants.colTenant') }}</th>
                <th>{{ t('platform.posHub.colBranch') }}</th>
                <th>{{ t('platform.posHub.colCapabilities') }}</th>
                <th class="col-right">{{ t('platform.posHub.colSyncedOrders') }}</th>
                <th>{{ t('common.status') }}</th>
                <th class="col-right">{{ t('common.actions') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="c in pagedConnectors" :key="c.id">
                <td>
                  <div class="cell-primary">{{ c.display_name }}</div>
                  <div class="cell-sub mono">{{ c.connector_code }} · {{ c.webhook_secret_preview }}</div>
                </td>
                <td>
                  <VStatus :tone="vendorTone(c.vendor)" size="xs">
                    {{ getPosVendorLabel(c.vendor) }}
                  </VStatus>
                </td>
                <td>
                  <div class="cell-primary">{{ c.tenant_name }}</div>
                  <div class="cell-sub mono">{{ c.tenant_code }}</div>
                </td>
                <td class="muted">{{ c.store_name || t('platform.posHub.allBranchesOpt') }}</td>
                <td>
                  <div class="cap-row">
                    <span v-if="c.sync_bills" class="cap-pill">
                      <CheckCircle2 :size="11" /> {{ t('platform.posHub.capBills') }}
                    </span>
                    <span v-if="c.sync_refunds" class="cap-pill">
                      <CheckCircle2 :size="11" /> {{ t('platform.posHub.capRefunds') }}
                    </span>
                    <span v-if="c.sync_members" class="cap-pill">
                      <CheckCircle2 :size="11" /> {{ t('platform.posHub.capMembers') }}
                    </span>
                  </div>
                </td>
                <td class="col-right">
                  <div class="mono cell-primary">{{ formatNumber(c.total_synced_orders) }}</div>
                  <div v-if="c.last_synced_at" class="cell-sub mono">
                    {{ formatDateTime(c.last_synced_at) }}
                  </div>
                </td>
                <td>
                  <VStatus :tone="c.is_active ? 'success' : 'warning'" size="xs" dot>
                    {{ c.is_active ? t('common.active') : t('common.paused') }}
                  </VStatus>
                </td>
                <td class="col-right">
                  <div class="action-row justify-end">
                    <VButton
                      variant="secondary"
                      size="xs"
                      icon-only
                      :icon="BookOpen"
                      :aria-label="t('platform.guide.openBlueprintBtn')"
                      @click="openGuide(c)"
                    />
                    <VButton
                      variant="tertiary"
                      size="xs"
                      icon-only
                      :icon="Pencil"
                      :aria-label="t('common.edit')"
                      @click="openEditConnector(c)"
                    />
                    <VButton
                      :variant="c.is_active ? 'danger' : 'success'"
                      size="xs"
                      icon-only
                      :icon="Power"
                      :aria-label="t('platform.posHub.toggleAria')"
                      @click="handleToggleConnector(c)"
                    />
                  </div>
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <BasePagination
          :page="page"
          :total-items="connectors.length"
          :page-size="PAGE_SIZE"
          @update:page="page = $event"
        />
      </template>
    </CCard>

    <!-- Multi-POS Live Adapter Simulator -->
    <CCard :title="t('platform.posHub.simTitle')" :icon="Zap" tone="fox">
      <div class="form-stack">
        <p class="sim-desc">{{ t('platform.posHub.simDesc') }}</p>
        <div class="sim-grid">
          <div>
            <label class="field-label">{{ t('platform.posHub.simConnectorLabel') }}</label>
            <VSelect
              v-model="simForm.connector_id"
              :options="activeConnectorOptions"
              searchable
            />
          </div>
          <div>
            <label class="field-label">{{ t('platform.posHub.simMemberLabel') }}</label>
            <VInput
              v-model="simForm.member_ref"
              :suggestions="simMemberSuggestions"
              :placeholder="t('platform.posHub.simMemberPlaceholder')"
            />
          </div>
          <div>
            <label class="field-label">{{ t('platform.posHub.simOrderIdLabel') }}</label>
            <VInput
              v-model="simForm.external_order_id"
              mono
              :placeholder="t('platform.posHub.simOrderIdPlaceholder')"
            />
          </div>
          <div>
            <label class="field-label">{{ t('portal.apiAudit.billAmountLabel') }}</label>
            <VInput v-model="simForm.amount_vnd" type="number" :step="10000" mono />
          </div>
        </div>

        <div class="sim-actions">
          <VButton
            variant="primary"
            size="md"
            uppercase
            :icon="Send"
            :loading="simulating"
            :disabled="!simForm.connector_id"
            :label="t('platform.posHub.simRunBtn')"
            @click="runLivePosSimulation()"
          />
        </div>

        <div v-if="simFeedback" class="status-banner" :class="simFeedback.type">
          <span>{{ simFeedback.text }}</span>
        </div>
      </div>
    </CCard>

    <!-- Native Multi-POS Webhook Delivery & Payload Inspector -->
    <CCard
      :title="t('platform.webhooks.cardTitle')"
      :icon="Webhook"
      tone="info"
      padding="flush"
    >
      <template #actions>
        <VStatus tone="info" size="xs">
          {{ t('platform.webhooks.recordsCount', { count: webhookLogs.length }) }}
        </VStatus>
      </template>

      <AsyncStateBlock
        v-if="webhookLogs.length === 0"
        empty
        :empty-title="t('platform.webhooks.emptyTitle')"
      />

      <div v-else class="data-table-wrap">
        <table class="data-table">
          <thead>
            <tr>
              <th>{{ t('common.time') }}</th>
              <th>{{ t('platform.tenants.colTenant') }}</th>
              <th>{{ t('platform.posHub.colVendor') }}</th>
              <th>{{ t('platform.webhooks.colEventOrder') }}</th>
              <th>{{ t('platform.webhooks.colCustomer') }}</th>
              <th class="col-right">{{ t('platform.webhooks.colAmountPts') }}</th>
              <th>{{ t('common.status') }}</th>
              <th class="col-right">{{ t('platform.webhooks.colInspect') }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="wl in webhookLogs" :key="wl.id">
              <td class="mono cell-sub">{{ formatDateTime(wl.created_at) }}</td>
              <td>
                <div class="cell-primary">{{ wl.tenant_name }}</div>
                <div class="cell-sub mono">{{ wl.connector_code }}</div>
              </td>
              <td>
                <VStatus :tone="vendorTone(wl.vendor)" size="xs">
                  {{ getPosVendorLabel(wl.vendor) }}
                </VStatus>
              </td>
              <td>
                <div class="mono cell-primary">{{ wl.external_order_id }}</div>
                <div class="cell-sub">
                  {{
                    wl.event_type === 'ORDER_REFUNDED'
                      ? t('platform.guide.eventRefundOpt')
                      : t('platform.guide.eventPaidOpt')
                  }}
                </div>
              </td>
              <td>
                <div class="mono cell-primary">{{ wl.member_phone || '—' }}</div>
                <div v-if="wl.member_code" class="cell-sub mono">{{ wl.member_code }}</div>
              </td>
              <td class="col-right mono">
                <div class="cell-primary">{{ formatCurrency(wl.amount_vnd) }}</div>
                <div :class="wl.points_delta >= 0 ? 'text-emerald' : 'text-rose'">
                  {{ wl.points_delta >= 0 ? '+' : '' }}{{ formatNumber(wl.points_delta) }}
                  {{ t('common.pointsShort') }}
                </div>
              </td>
              <td>
                <VStatus
                  :tone="
                    wl.process_status === 'PROCESSED'
                      ? 'success'
                      : wl.process_status === 'REPLAYED'
                        ? 'warning'
                        : 'danger'
                  "
                  size="xs"
                >
                  {{ wl.process_status }}
                </VStatus>
              </td>
              <td class="col-right">
                <VButton
                  variant="tertiary"
                  size="xs"
                  :icon="Eye"
                  :label="t('platform.webhooks.viewJsonBtn')"
                  @click="inspectingWebhook = wl"
                />
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </CCard>

    <PosIntegrationGuideModal
      :open="guideOpen"
      :connector="guideConnector"
      :api-key="guideApiKey"
      allow-live-webhook-test
      @close="guideOpen = false"
      @simulated="onWebhookSimulated()"
    />

    <!-- Raw vs Normalized Webhook JSON Modal -->
    <BaseModal
      :open="Boolean(inspectingWebhook)"
      :title="
        t('platform.webhooks.inspectModalTitle', {
          vendor: getPosVendorLabel(inspectingWebhook?.vendor || ''),
          order: inspectingWebhook?.external_order_id || '',
        })
      "
      width="50rem"
      @close="inspectingWebhook = null"
    >
      <div v-if="inspectingWebhook" class="wh-json-grid">
        <div>
          <div class="field-label">
            {{
              t('platform.guide.rawPayloadLabel', {
                vendor: getPosVendorLabel(inspectingWebhook.vendor),
              })
            }}
          </div>
          <pre class="wh-code mono">{{ JSON.stringify(inspectingWebhook.raw_payload, null, 2) }}</pre>
        </div>
        <div>
          <div class="field-label">{{ t('platform.guide.normalizedLabel') }}</div>
          <pre class="wh-code mono">{{
            JSON.stringify(inspectingWebhook.normalized_payload, null, 2)
          }}</pre>
        </div>
      </div>
      <template #footer>
        <VButton
          variant="primary"
          size="sm"
          :label="t('common.close')"
          @click="inspectingWebhook = null"
        />
      </template>
    </BaseModal>

    <!-- Add / Edit POS Connector Modal -->
    <BaseModal
      :open="showConnectorModal"
      :title="
        editingConnectorId
          ? t('platform.posHub.editModalTitle')
          : t('platform.posHub.addModalTitle')
      "
      width="35rem"
      @close="showConnectorModal = false"
    >
      <div class="form-stack">
        <div class="form-grid-2">
          <div>
            <label class="field-label">{{ t('platform.tenants.colTenant') }}</label>
            <VSelect
              v-model="connForm.tenant_id"
              :options="tenantSelectOptions"
              :disabled="Boolean(editingConnectorId)"
            />
          </div>
          <div>
            <label class="field-label">{{ t('platform.posHub.colVendor') }}</label>
            <VSelect
              v-model="connForm.vendor"
              :options="vendorSelectOptions"
              :disabled="Boolean(editingConnectorId)"
            />
          </div>
        </div>

        <div class="form-grid-2">
          <div>
            <label class="field-label">{{ t('platform.posHub.connectorCodeLabel') }}</label>
            <VInput
              v-model="connForm.connector_code"
              mono
              :disabled="Boolean(editingConnectorId)"
              placeholder="HAI-SAPO-HCM"
            />
          </div>
          <div>
            <label class="field-label">{{ t('platform.posHub.colBranch') }}</label>
            <VSelect v-model="connForm.store_id" :options="modalStoreOptions" />
          </div>
        </div>

        <div>
          <label class="field-label">{{ t('platform.posHub.displayNameLabel') }}</label>
          <VInput v-model="connForm.display_name" />
        </div>

        <div class="caps-switches">
          <label class="switch-row">
            <input v-model="connForm.sync_bills" type="checkbox" class="switch-toggle" />
            <span>{{ t('platform.posHub.capBills') }}</span>
          </label>
          <label class="switch-row">
            <input v-model="connForm.sync_refunds" type="checkbox" class="switch-toggle" />
            <span>{{ t('platform.posHub.capRefunds') }}</span>
          </label>
          <label class="switch-row">
            <input v-model="connForm.sync_members" type="checkbox" class="switch-toggle" />
            <span>{{ t('platform.posHub.capMembers') }}</span>
          </label>
        </div>
      </div>

      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="showConnectorModal = false"
        />
        <VButton
          variant="primary"
          size="sm"
          :loading="savingConnector"
          :label="t('common.save')"
          @click="submitConnector()"
        />
      </template>
    </BaseModal>
  </div>
</template>

<style scoped>
.vendor-card-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 0.7143rem;
}

.vendor-eco-card {
  padding: 0.8571rem 1rem;
  border-radius: var(--radius-xl);
  border: 0.1429rem solid var(--border-subtle);
  background: var(--bg-surface);
  box-shadow: 0 0.2143rem 0 0 var(--border-subtle);
  display: flex;
  flex-direction: column;
  gap: 0.4286rem;
  text-align: left;
  cursor: pointer;
  transition:
    border-color 140ms ease,
    transform 140ms ease;
}

.vendor-eco-card:hover,
.vendor-eco-card.active {
  border-color: var(--primary-400);
  background: var(--primary-50);
  transform: translateY(-0.0714rem);
}

.vendor-eco-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
}

.vendor-eco-cnt {
  font-size: 1.2857rem;
  font-weight: 800;
  color: var(--text-primary);
}

.vendor-eco-sub {
  font-size: 0.7857rem;
  color: var(--text-muted);
}

.filter-col {
  width: 14rem;
}

.cap-row {
  display: flex;
  align-items: center;
  gap: 0.3571rem;
  flex-wrap: wrap;
}

.cap-pill {
  display: inline-flex;
  align-items: center;
  gap: 0.2143rem;
  padding: 0.1429rem 0.5rem;
  border-radius: 999rem;
  background: var(--emerald-50);
  color: var(--emerald-800);
  font-size: 0.75rem;
  font-weight: 700;
}

.sim-desc {
  margin: 0;
  font-size: 0.9286rem;
  color: var(--text-secondary);
}

.sim-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 0.8571rem;
}

.sim-actions {
  display: flex;
  justify-content: flex-end;
}

.caps-switches {
  display: flex;
  flex-wrap: wrap;
  gap: 1rem;
}

.switch-row {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
  font-size: 0.8929rem;
  font-weight: 600;
  color: var(--text-primary);
  cursor: pointer;
}

.wh-json-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.8571rem;
}

.wh-code {
  margin: 0;
  padding: 0.8571rem;
  border-radius: var(--radius-md);
  border: 0.0714rem solid var(--border-color);
  background: var(--bg-canvas);
  font-size: 0.7857rem;
  line-height: 1.45;
  overflow-x: auto;
  white-space: pre-wrap;
  word-break: break-word;
}

@media (max-width: 72rem) {
  .vendor-card-grid,
  .sim-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  .wh-json-grid {
    grid-template-columns: 1fr;
  }
}

@media (max-width: 40rem) {
  .vendor-card-grid,
  .sim-grid {
    grid-template-columns: 1fr;
  }
  .filter-col {
    width: 100%;
  }
}
</style>
