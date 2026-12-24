<script setup>
import { computed, reactive, ref, watch } from 'vue'
import {
  Activity,
  BookOpen,
  Check,
  Copy,
  Link2,
  RefreshCw,
  Search,
  Send,
  ShieldCheck,
  Store,
  UserCheck,
} from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BasePagination from '@/components/base/BasePagination.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import PosIntegrationGuideModal from '@/components/workspace/PosIntegrationGuideModal.vue'
import { CCard, VButton, VInput, VSelect, VStatus } from '@/components/ui'
import { openApi, portalApi } from '@/api'
import {
  getActorRoleLabel,
  getAuditActionLabel,
  getAuditEntityLabel,
  getPosVendorLabel,
} from '@/constants'
import { useI18n } from '@/i18n'
import {
  formatCurrency,
  formatDateTime,
  formatNumber,
  generateIdempotencyKey,
} from '@/composables/useFormat'
import {
  activeSampleMembers,
  activeTenant,
  bumpSyncTick,
  workspaceStore,
} from '@/stores/workspace.store'
import { fetchAppHomeData } from '@/stores/platform.store'
import { pushToast } from '@/stores/toast.store'

const { t } = useI18n()

const POS_PARTNERS = ['KiotViet', 'Sapo', 'iPOS', 'PosApp', 'Haravan']

const ROLE_OPTIONS = computed(() => [
  { label: t('portal.apiAudit.allRoles'), value: 'ALL' },
  { label: getActorRoleLabel('MERCHANT_ADMIN'), value: 'MERCHANT_ADMIN' },
  { label: getActorRoleLabel('STAFF_POS'), value: 'STAFF_POS' },
  { label: getActorRoleLabel('OPEN_API'), value: 'OPEN_API' },
])

const sandbox = reactive({
  apiKey: '',
  memberCode: '',
  amountVnd: 200000,
})

const sending = ref(false)
const copiedKey = ref(false)
const simFeedback = ref(null)
const auditLogs = ref([])
const portalConnectors = ref([])
const showGuideModal = ref(false)
const selectedGuideConnector = ref(null)
const loadingLogs = ref(false)
const logsError = ref('')
const logQuery = ref('')
const roleFilter = ref('ALL')
const logsPage = ref(1)
const PAGE_SIZE = 8

const hasLogFilter = computed(() => Boolean(logQuery.value.trim()) || roleFilter.value !== 'ALL')

const counterLogsCount = computed(
  () => auditLogs.value.filter((log) => log.actor_role === 'STAFF_POS').length
)

const ownerLogsCount = computed(
  () => auditLogs.value.filter((log) => log.actor_role === 'MERCHANT_ADMIN').length
)

const maskedConnectCode = computed(() => {
  if (activeTenant.value?.api_key_preview) return activeTenant.value.api_key_preview
  const raw = String(sandbox.apiKey || '')
  if (raw.length <= 8) return '••••••••'
  return `${raw.slice(0, 6)}••••••${raw.slice(-4)}`
})

const customerSelectOptions = computed(() =>
  activeSampleMembers.value.map((m) => ({
    label: m.full_name,
    sub: m.phone || m.member_code,
    value: m.member_code,
  }))
)

function isUuidLike(val) {
  return /^[0-9a-f-]{32,}$/i.test(String(val || '').trim())
}

const filteredLogs = computed(() => {
  const q = logQuery.value.trim().toLowerCase()
  return auditLogs.value.filter((log) => {
    const matchRole = roleFilter.value === 'ALL' || log.actor_role === roleFilter.value
    const actionLabel = getAuditActionLabel(log.action).toLowerCase()
    const entityLabel = getAuditEntityLabel(log.entity_type).toLowerCase()
    const roleLabel = getActorRoleLabel(log.actor_role).toLowerCase()
    const matchQ =
      !q ||
      (log.action || '').toLowerCase().includes(q) ||
      actionLabel.includes(q) ||
      (log.entity_type || '').toLowerCase().includes(q) ||
      entityLabel.includes(q) ||
      (log.entity_id || '').toLowerCase().includes(q) ||
      roleLabel.includes(q) ||
      (log.reason || '').toLowerCase().includes(q)
    return matchRole && matchQ
  })
})

const logSuggestions = computed(() => {
  const q = logQuery.value.trim().toLowerCase()
  if (!q) return []
  const seen = new Set()
  const out = []
  for (const log of filteredLogs.value) {
    const key = `${log.action}-${log.entity_type}`
    if (seen.has(key)) continue
    seen.add(key)
    const entitySub =
      log.entity_id && !isUuidLike(log.entity_id)
        ? `${getAuditEntityLabel(log.entity_type)} · ${log.entity_id}`
        : getAuditEntityLabel(log.entity_type)
    out.push({
      key,
      label: getAuditActionLabel(log.action),
      sub: entitySub,
      meta: getActorRoleLabel(log.actor_role),
      value: getAuditActionLabel(log.action),
    })
    if (out.length >= 6) break
  }
  return out
})

watch([logQuery, roleFilter], () => {
  logsPage.value = 1
})

function resetLogFilter() {
  logQuery.value = ''
  roleFilter.value = 'ALL'
}

function syncSandboxDefaults() {
  sandbox.apiKey = activeTenant.value?.demo_api_key || ''
  sandbox.memberCode = activeSampleMembers.value[0]?.member_code || ''
}

async function copyConnectCode() {
  const value = sandbox.apiKey.trim()
  if (!value) return
  try {
    await navigator.clipboard?.writeText(value)
    copiedKey.value = true
    pushToast({
      title: t('portal.apiAudit.copiedCodeToast'),
      message: maskedConnectCode.value,
      type: 'success',
    })
    setTimeout(() => {
      copiedKey.value = false
    }, 1800)
  } catch {
    pushToast({
      title: t('portal.apiAudit.connectCodeLabel'),
      message: value,
      type: 'info',
    })
  }
}

async function loadAuditLogs() {
  if (!workspaceStore.activeTenantId) return
  loadingLogs.value = true
  logsError.value = ''
  try {
    const [res, hubRes] = await Promise.all([
      portalApi.getAuditLogs(),
      portalApi.getPosHub().catch(() => ({ data: { connectors: [] } })),
    ])
    auditLogs.value = Array.isArray(res.data) ? res.data : []
    portalConnectors.value = Array.isArray(hubRes.data?.connectors) ? hubRes.data.connectors : []
    logsPage.value = 1
  } catch (err) {
    logsError.value = err.message || t('portal.apiAudit.loadLogsFailed')
  } finally {
    loadingLogs.value = false
  }
}

watch(
  [() => workspaceStore.activeTenantId, () => workspaceStore.syncTick],
  () => {
    loadAuditLogs()
  },
  { immediate: true }
)

watch(
  () => workspaceStore.activeTenantId,
  () => {
    syncSandboxDefaults()
    simFeedback.value = null
  },
  { immediate: true }
)

watch(activeSampleMembers, (list) => {
  if (!sandbox.memberCode && list.length > 0) {
    sandbox.memberCode = list[0].member_code
  }
})

const pagedLogs = computed(() => {
  const start = (logsPage.value - 1) * PAGE_SIZE
  return filteredLogs.value.slice(start, start + PAGE_SIZE)
})

function openPortalPosGuide(connector = null) {
  selectedGuideConnector.value = connector
  showGuideModal.value = true
}

async function sendSampleOrder() {
  if (!sandbox.memberCode || sending.value) return
  sending.value = true
  simFeedback.value = null
  const orderId = `POS-${Math.floor(1000 + Math.random() * 9000)}`
  const idempotencyKey = generateIdempotencyKey('pos-ext')
  const amount = Number(sandbox.amountVnd) || 0
  const selectedMember = activeSampleMembers.value.find(
    (m) => m.member_code === sandbox.memberCode
  )
  const memberName = selectedMember?.full_name || sandbox.memberCode
  try {
    await openApi.sendTransaction(sandbox.apiKey.trim(), idempotencyKey, {
      member_code: sandbox.memberCode.trim(),
      external_order_id: orderId,
      amount_vnd: amount,
    })
    const successText = t('portal.apiAudit.simResultSuccess', {
      orderId,
      amount: formatCurrency(amount),
      member: memberName,
    })
    simFeedback.value = { type: 'success', text: successText }
    pushToast({
      title: t('notification.templates.pointsEarnedTitle'),
      message: successText,
      type: 'success',
    })
    await Promise.all([loadAuditLogs(), fetchAppHomeData()])
    bumpSyncTick()
  } catch (err) {
    simFeedback.value = { type: 'danger', text: err.message }
    pushToast({
      title: t('portal.apiAudit.openApiErrorTitle'),
      message: err.message,
      type: 'error',
    })
  } finally {
    sending.value = false
  }
}
</script>

<template>
  <div class="page-stack">
    <PageHeader :title="t('portal.apiAuditTitle')">
      <template #badge>
        <VStatus :tone="activeTenant?.saas_plan === 'BASIC' ? 'warning' : 'success'" size="sm" dot>
          {{
            activeTenant?.saas_plan === 'BASIC'
              ? t('portal.apiAudit.badgeLocked')
              : t('portal.apiAudit.badgeActive')
          }}
        </VStatus>
      </template>
      <template #actions>
        <VButton
          variant="tertiary"
          size="sm"
          :icon="RefreshCw"
          :loading="loadingLogs"
          :label="t('common.refresh')"
          @click="loadAuditLogs()"
        />
      </template>
    </PageHeader>

    <!-- Activity Summary Stats -->
    <div class="fx-stat-grid cols-3">
      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--info"><Activity :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('portal.apiAudit.statTotalLogs') }}</p>
          <div class="fx-stat-value">{{ formatNumber(auditLogs.length) }}</div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--fox"><Store :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('portal.apiAudit.statCounterLogs') }}</p>
          <div class="fx-stat-value">{{ formatNumber(counterLogsCount) }}</div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--violet"><UserCheck :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('portal.apiAudit.statOwnerLogs') }}</p>
          <div class="fx-stat-value">{{ formatNumber(ownerLogsCount) }}</div>
        </div>
      </div>
    </div>

    <!-- Store Activity Log (Primary Card) -->
    <CCard
      :title="t('portal.apiAudit.auditCardTitle')"
      :icon="ShieldCheck"
      tone="info"
      padding="flush"
    >
      <template #toolbar>
        <div class="search-col">
          <VInput
            v-model="logQuery"
            :prefix-icon="Search"
            clearable
            :suggestions="logSuggestions"
            :placeholder="t('portal.auditSearch')"
          />
        </div>

        <div class="role-col">
          <VSelect v-model="roleFilter" :options="ROLE_OPTIONS" />
        </div>

        <VButton
          v-if="hasLogFilter"
          variant="ghost"
          size="sm"
          :label="t('common.resetFilter')"
          @click="resetLogFilter()"
        />

        <span class="fx-filter-count">
          {{ t('portal.apiAudit.recordsCount', { count: filteredLogs.length }) }}
        </span>
      </template>

      <AsyncStateBlock
        v-if="loadingLogs || logsError || filteredLogs.length === 0"
        :loading="loadingLogs"
        :error="logsError"
        :empty="filteredLogs.length === 0"
        :loading-text="t('portal.apiAudit.loadingLogs')"
        :empty-title="t('portal.apiAudit.emptyLogs')"
        @retry="loadAuditLogs()"
      />

      <template v-else>
        <div class="data-table-wrap">
          <table class="data-table">
            <thead>
              <tr>
                <th class="col-idx">#</th>
                <th>{{ t('common.time') }}</th>
                <th>{{ t('portal.apiAudit.colRole') }}</th>
                <th>{{ t('portal.apiAudit.colAction') }}</th>
                <th>{{ t('portal.apiAudit.colEntity') }}</th>
                <th>{{ t('common.note') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="(log, idx) in pagedLogs" :key="log.id">
                <td class="col-idx">{{ (logsPage - 1) * PAGE_SIZE + idx + 1 }}</td>
                <td class="mono time-cell">{{ formatDateTime(log.created_at) }}</td>
                <td>
                  <VStatus tone="orange" size="xs">{{ getActorRoleLabel(log.actor_role) }}</VStatus>
                </td>
                <td class="cell-primary">{{ getAuditActionLabel(log.action) }}</td>
                <td class="entity-cell">
                  {{ getAuditEntityLabel(log.entity_type) }}
                  <template v-if="log.entity_id && !isUuidLike(log.entity_id)">
                    · <span class="mono">{{ log.entity_id }}</span>
                  </template>
                </td>
                <td class="muted">{{ log.reason || '—' }}</td>
              </tr>
            </tbody>
          </table>
        </div>

        <BasePagination
          :page="logsPage"
          :total-items="filteredLogs.length"
          :page-size="PAGE_SIZE"
          @update:page="logsPage = $event"
        />
      </template>
    </CCard>

    <!-- External POS Software Connection -->
    <CCard :title="t('portal.apiAudit.posConnectTitle')" :icon="Link2" tone="fox">
      <template #actions>
        <VButton
          variant="secondary"
          size="xs"
          :icon="BookOpen"
          :label="t('platform.guide.openBlueprintBtn')"
          @click="openPortalPosGuide(portalConnectors[0] || null)"
        />
      </template>
      <div class="form-stack">
        <p class="connect-desc">{{ t('portal.apiAudit.posConnectDesc') }}</p>

        <div v-if="portalConnectors.length > 0" class="partner-strip">
          <span class="partner-label">{{ t('platform.webhooks.activeStoreLinksLabel') }}</span>
          <button
            v-for="conn in portalConnectors"
            :key="conn.id"
            type="button"
            class="partner-pill partner-pill--btn"
            @click="openPortalPosGuide(conn)"
          >
            <span>{{ getPosVendorLabel(conn.vendor) }} · {{ conn.connector_code }}</span>
            <VStatus :tone="conn.is_active ? 'success' : 'warning'" size="xs">
              {{ conn.is_active ? t('common.active') : t('common.paused') }}
            </VStatus>
          </button>
        </div>

        <div class="partner-strip">
          <span class="partner-label">{{ t('portal.apiAudit.posPartnersLabel') }}</span>
          <span v-for="partner in POS_PARTNERS" :key="partner" class="partner-pill">
            {{ partner }}
          </span>
        </div>

        <div class="connect-code-box">
          <div>
            <div class="field-label">{{ t('portal.apiAudit.connectCodeLabel') }}</div>
            <div class="mono connect-code-val">{{ maskedConnectCode }}</div>
          </div>
          <VButton
            variant="secondary"
            size="sm"
            :icon="copiedKey ? Check : Copy"
            :label="copiedKey ? t('common.copied') : t('portal.apiAudit.copyCodeBtn')"
            @click="copyConnectCode()"
          />
        </div>

        <div class="quick-sim-box">
          <div class="quick-sim-title">{{ t('portal.apiAudit.quickSimTitle') }}</div>
          <div class="quick-sim-row">
            <div class="sim-customer-col">
              <label class="field-label">{{ t('portal.apiAudit.selectCustomerLabel') }}</label>
              <VSelect
                v-model="sandbox.memberCode"
                :options="customerSelectOptions"
                searchable
              />
            </div>
            <div class="sim-amount-col">
              <label class="field-label">{{ t('portal.apiAudit.billAmountLabel') }}</label>
              <VInput v-model="sandbox.amountVnd" type="number" :step="10000" mono />
            </div>
            <div class="sim-btn-col">
              <VButton
                variant="primary"
                size="md"
                uppercase
                :icon="Send"
                :loading="sending"
                :label="t('portal.apiAudit.sendSimOrderBtn')"
                @click="sendSampleOrder()"
              />
            </div>
          </div>

          <div v-if="simFeedback" class="status-banner" :class="simFeedback.type">
            <span>{{ simFeedback.text }}</span>
          </div>
        </div>
      </div>
    </CCard>

    <PosIntegrationGuideModal
      :open="showGuideModal"
      :connector="selectedGuideConnector"
      :api-key="sandbox.apiKey"
      @close="showGuideModal = false"
    />
  </div>
</template>

<style scoped>
.search-col {
  flex: 1;
  min-width: 15.7143rem;
  max-width: 24.2857rem;
}

.role-col {
  width: 13.5714rem;
}

.time-cell,
.entity-cell {
  font-size: 0.8571rem;
  white-space: nowrap;
}

.connect-desc {
  margin: 0;
  font-size: 0.9286rem;
  color: var(--text-secondary);
  line-height: 1.5;
}

.partner-strip {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  flex-wrap: wrap;
}

.partner-label {
  font-size: 0.8571rem;
  font-weight: 700;
  color: var(--text-muted);
}

.partner-pill {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
  padding: 0.2857rem 0.7143rem;
  border-radius: 999rem;
  background: var(--bg-canvas);
  border: 0.0714rem solid var(--border-color);
  font-size: 0.8214rem;
  font-weight: 700;
  color: var(--text-primary);
}

.partner-pill--btn {
  cursor: pointer;
}

.partner-pill--btn:hover {
  border-color: var(--primary-400);
  background: var(--primary-50);
}

.connect-code-box {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.8571rem;
  flex-wrap: wrap;
  padding: 0.8571rem 1rem;
  border-radius: 0.8571rem;
  background: var(--bg-canvas);
  border: 0.1429rem solid var(--border-subtle);
}

.connect-code-val {
  font-size: 1rem;
  font-weight: 800;
  color: var(--text-primary);
  margin-top: 0.1429rem;
}

.quick-sim-box {
  border-top: 0.0714rem solid var(--border-subtle);
  padding-top: 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.7143rem;
}

.quick-sim-title {
  font-size: 0.9286rem;
  font-weight: 800;
  color: var(--text-primary);
}

.quick-sim-row {
  display: flex;
  align-items: flex-end;
  gap: 0.8571rem;
  flex-wrap: wrap;
}

.sim-customer-col {
  flex: 1.4;
  min-width: 15rem;
}

.sim-amount-col {
  flex: 1;
  min-width: 11.4286rem;
}

.sim-btn-col {
  flex-shrink: 0;
}

@media (max-width: 40rem) {
  .search-col,
  .role-col,
  .sim-customer-col,
  .sim-amount-col,
  .sim-btn-col {
    width: 100%;
    max-width: 100%;
  }
}
</style>
