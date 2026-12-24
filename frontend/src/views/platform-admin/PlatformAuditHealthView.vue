<script setup>
import { computed, ref, watch } from 'vue'
import {
  Activity,
  CheckCircle2,
  Download,
  RefreshCw,
  Search,
  ShieldAlert,
  ShieldCheck,
} from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BasePagination from '@/components/base/BasePagination.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import { CCard, VButton, VInput, VSelect, VStatus } from '@/components/ui'
import { platformApi } from '@/api'
import { getActorRoleLabel, getAuditActionLabel, getAuditEntityLabel } from '@/constants'
import { useI18n } from '@/i18n'
import { formatDateTime, formatNumber } from '@/composables/useFormat'
import { exportRowsToCsv } from '@/utils/exportCsv'
import { workspaceStore } from '@/stores/workspace.store'
import { pushToast } from '@/stores/toast.store'

const { t } = useI18n()

const auditLogs = ref([])
const tenantsList = ref([])
const reconcileReport = ref(null)
const loadingLogs = ref(false)
const reconciling = ref(false)
const loadError = ref('')

const tenantFilter = ref('ALL')
const roleFilter = ref('ALL')
const searchQuery = ref('')
const page = ref(1)
const PAGE_SIZE = 10

const tenantOptions = computed(() => [
  { label: t('platform.posHub.allTenants'), value: 'ALL' },
  ...tenantsList.value.map((tn) => ({ label: `${tn.name} (${tn.code})`, value: tn.id })),
])

const roleOptions = computed(() => [
  { label: t('portal.apiAudit.allRoles'), value: 'ALL' },
  { label: getActorRoleLabel('PLATFORM_ADMIN'), value: 'PLATFORM_ADMIN' },
  { label: getActorRoleLabel('OPEN_API'), value: 'OPEN_API' },
  { label: getActorRoleLabel('MERCHANT_ADMIN'), value: 'MERCHANT_ADMIN' },
  { label: getActorRoleLabel('STAFF_POS'), value: 'STAFF_POS' },
])

async function loadAuditStream() {
  loadingLogs.value = true
  loadError.value = ''
  try {
    const [logsRes, tnRes] = await Promise.all([
      platformApi.getAuditLogs({
        tenant_id: tenantFilter.value !== 'ALL' ? tenantFilter.value : undefined,
        actor_role: roleFilter.value !== 'ALL' ? roleFilter.value : undefined,
        q: searchQuery.value.trim() || undefined,
      }),
      platformApi.getTenants(),
    ])
    auditLogs.value = Array.isArray(logsRes.data) ? logsRes.data : []
    tenantsList.value = Array.isArray(tnRes.data) ? tnRes.data : []
  } catch (err) {
    loadError.value = err.message || t('portal.apiAudit.loadLogsFailed')
  } finally {
    loadingLogs.value = false
  }
}

async function runGlobalReconcile() {
  reconciling.value = true
  try {
    const res = await platformApi.reconcileGlobalLedgers()
    reconcileReport.value = res.data || null
    pushToast({
      title: t('platform.audit.reconcileDoneTitle'),
      message: reconcileReport.value?.is_healthy
        ? t('platform.audit.reconcileHealthyMsg', {
            tenants: reconcileReport.value?.total_tenants_checked || 0,
            members: reconcileReport.value?.total_members_checked || 0,
          })
        : t('platform.audit.reconcileWarnMsg', {
            count: reconcileReport.value?.discrepancy_count || 0,
          }),
      type: reconcileReport.value?.is_healthy ? 'success' : 'warning',
    })
  } catch (err) {
    pushToast({ title: t('common.actionFailed'), message: err.message, type: 'error' })
  } finally {
    reconciling.value = false
  }
}

watch(
  [() => workspaceStore.syncTick, tenantFilter, roleFilter],
  () => {
    page.value = 1
    loadAuditStream()
  },
  { immediate: true }
)

const filteredLogs = computed(() => {
  const q = searchQuery.value.trim().toLowerCase()
  if (!q) return auditLogs.value
  return auditLogs.value.filter((log) => {
    const act = getAuditActionLabel(log.action).toLowerCase()
    const ent = getAuditEntityLabel(log.entity_type).toLowerCase()
    return (
      (log.action || '').toLowerCase().includes(q) ||
      act.includes(q) ||
      ent.includes(q) ||
      (log.tenant_code || '').toLowerCase().includes(q) ||
      (log.tenant_name || '').toLowerCase().includes(q) ||
      (log.reason || '').toLowerCase().includes(q)
    )
  })
})

const logSuggestions = computed(() => {
  const q = searchQuery.value.trim().toLowerCase()
  if (!q) return []
  const seen = new Set()
  const out = []
  for (const log of filteredLogs.value) {
    const key = `${log.tenant_code}-${log.action}`
    if (seen.has(key)) continue
    seen.add(key)
    out.push({
      key,
      label: getAuditActionLabel(log.action),
      sub: log.tenant_name,
      meta: getActorRoleLabel(log.actor_role),
      value: log.action,
    })
    if (out.length >= 6) break
  }
  return out
})

const pagedLogs = computed(() => {
  const start = (page.value - 1) * PAGE_SIZE
  return filteredLogs.value.slice(start, start + PAGE_SIZE)
})

function exportAuditCsv() {
  exportRowsToCsv(
    'primera-platform-audit.csv',
    [
      { label: t('common.time'), key: 'created_at' },
      { label: t('platform.tenants.colTenant'), key: 'tenant_code' },
      { label: t('portal.apiAudit.colRole'), key: 'actor_role' },
      { label: t('portal.apiAudit.colAction'), key: 'action' },
      { label: t('portal.apiAudit.colEntity'), key: 'entity_type' },
      { label: t('common.note'), key: 'reason' },
    ],
    filteredLogs.value
  )
}
</script>

<template>
  <div class="page-stack">
    <PageHeader :title="t('platform.audit.title')" :subtitle="t('platform.audit.subtitle')">
      <template #actions>
        <VButton
          variant="tertiary"
          size="sm"
          :icon="Download"
          :label="t('common.exportCsv')"
          @click="exportAuditCsv()"
        />
        <VButton
          variant="primary"
          size="sm"
          :icon="ShieldCheck"
          :loading="reconciling"
          :label="t('platform.audit.reconcileBtn')"
          @click="runGlobalReconcile()"
        />
      </template>
    </PageHeader>

    <!-- Global Immutable Ledger Reconciliation Card -->
    <CCard
      :title="t('platform.audit.reconcileCardTitle')"
      :icon="reconcileReport && !reconcileReport.is_healthy ? ShieldAlert : CheckCircle2"
      :tone="reconcileReport && !reconcileReport.is_healthy ? 'danger' : 'success'"
    >
      <template #actions>
        <VStatus
          v-if="reconcileReport"
          :tone="reconcileReport.is_healthy ? 'success' : 'danger'"
          size="xs"
          dot
        >
          {{
            reconcileReport.is_healthy
              ? t('platform.audit.statusHealthy')
              : t('platform.audit.statusMismatch')
          }}
        </VStatus>
      </template>

      <div v-if="!reconcileReport" class="reconcile-empty">
        <p class="muted">{{ t('platform.audit.reconcileHint') }}</p>
        <VButton
          variant="secondary"
          size="sm"
          :icon="ShieldCheck"
          :loading="reconciling"
          :label="t('platform.audit.reconcileBtn')"
          @click="runGlobalReconcile()"
        />
      </div>

      <div v-else class="reconcile-body">
        <div class="fx-stat-grid">
          <div class="fx-stat-card">
            <span class="fx-stat-icon tone--violet"><Activity :size="18" /></span>
            <div class="fx-stat-body">
              <p class="fx-stat-label">{{ t('platform.audit.tenantsChecked') }}</p>
              <div class="fx-stat-value">
                {{ formatNumber(reconcileReport.total_tenants_checked) }}
              </div>
            </div>
          </div>
          <div class="fx-stat-card">
            <span class="fx-stat-icon tone--info"><ShieldCheck :size="18" /></span>
            <div class="fx-stat-body">
              <p class="fx-stat-label">{{ t('platform.audit.membersChecked') }}</p>
              <div class="fx-stat-value">
                {{ formatNumber(reconcileReport.total_members_checked) }}
              </div>
            </div>
          </div>
          <div class="fx-stat-card">
            <span class="fx-stat-icon tone--success"><CheckCircle2 :size="18" /></span>
            <div class="fx-stat-body">
              <p class="fx-stat-label">{{ t('platform.audit.balancedMembers') }}</p>
              <div class="fx-stat-value">{{ formatNumber(reconcileReport.balanced_count) }}</div>
            </div>
          </div>
          <div class="fx-stat-card">
            <span
              class="fx-stat-icon"
              :class="reconcileReport.discrepancy_count > 0 ? 'tone--danger' : 'tone--success'"
            >
              <ShieldAlert :size="18" />
            </span>
            <div class="fx-stat-body">
              <p class="fx-stat-label">{{ t('platform.audit.discrepancies') }}</p>
              <div class="fx-stat-value">
                {{ formatNumber(reconcileReport.discrepancy_count) }}
              </div>
            </div>
          </div>
        </div>

        <div class="reconcile-pills">
          <div v-for="tr in reconcileReport.tenants || []" :key="tr.tenant_id" class="rec-pill">
            <span class="mono cell-primary">{{ tr.tenant_code }}</span>
            <span class="muted">
              {{ formatNumber(tr.balanced_count) }}/{{ formatNumber(tr.members_checked) }}
            </span>
            <VStatus :tone="tr.is_healthy ? 'success' : 'danger'" size="xs">
              {{ tr.is_healthy ? 'OK' : `${tr.discrepancy_count}` }}
            </VStatus>
          </div>
        </div>
      </div>
    </CCard>

    <!-- Cross-Tenant Audit Stream -->
    <CCard
      :title="t('platform.audit.streamTitle')"
      :icon="Activity"
      tone="info"
      padding="flush"
    >
      <template #toolbar>
        <div class="search-col">
          <VInput
            v-model="searchQuery"
            :prefix-icon="Search"
            clearable
            :suggestions="logSuggestions"
            :placeholder="t('portal.auditSearch')"
          />
        </div>
        <div class="filter-col">
          <VSelect v-model="tenantFilter" :options="tenantOptions" />
        </div>
        <div class="filter-col">
          <VSelect v-model="roleFilter" :options="roleOptions" />
        </div>
        <VButton
          variant="tertiary"
          size="sm"
          icon-only
          :icon="RefreshCw"
          :loading="loadingLogs"
          :aria-label="t('common.refresh')"
          @click="loadAuditStream()"
        />
      </template>

      <AsyncStateBlock
        v-if="loadingLogs || loadError || filteredLogs.length === 0"
        :loading="loadingLogs"
        :error="loadError"
        :empty="filteredLogs.length === 0"
        :loading-text="t('portal.apiAudit.loadingLogs')"
        :empty-title="t('portal.apiAudit.emptyLogs')"
        @retry="loadAuditStream()"
      />

      <template v-else>
        <div class="data-table-wrap">
          <table class="data-table">
            <thead>
              <tr>
                <th>{{ t('common.time') }}</th>
                <th>{{ t('platform.tenants.colTenant') }}</th>
                <th>{{ t('portal.apiAudit.colRole') }}</th>
                <th>{{ t('portal.apiAudit.colAction') }}</th>
                <th>{{ t('portal.apiAudit.colEntity') }}</th>
                <th>{{ t('common.note') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="log in pagedLogs" :key="log.id">
                <td class="mono time-cell">{{ formatDateTime(log.created_at) }}</td>
                <td>
                  <div class="cell-primary">{{ log.tenant_name }}</div>
                  <div class="cell-sub mono">{{ log.tenant_code }}</div>
                </td>
                <td>
                  <VStatus
                    :tone="log.actor_role === 'PLATFORM_ADMIN' ? 'indigo' : 'orange'"
                    size="xs"
                  >
                    {{ getActorRoleLabel(log.actor_role) }}
                  </VStatus>
                </td>
                <td class="cell-primary">{{ getAuditActionLabel(log.action) }}</td>
                <td>
                  {{ getAuditEntityLabel(log.entity_type) }}
                  <span v-if="log.entity_id" class="mono muted"> · {{ log.entity_id }}</span>
                </td>
                <td class="muted">{{ log.reason || '—' }}</td>
              </tr>
            </tbody>
          </table>
        </div>

        <BasePagination
          :page="page"
          :total-items="filteredLogs.length"
          :page-size="PAGE_SIZE"
          @update:page="page = $event"
        />
      </template>
    </CCard>
  </div>
</template>

<style scoped>
.reconcile-empty {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  flex-wrap: wrap;
}

.reconcile-body {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.reconcile-pills {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5714rem;
}

.rec-pill {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.4286rem 0.7143rem;
  border-radius: var(--radius-md);
  border: 0.0714rem solid var(--border-color);
  background: var(--bg-canvas);
  font-size: 0.8571rem;
}

.search-col {
  flex: 1;
  min-width: 14rem;
  max-width: 22rem;
}

.filter-col {
  width: 13rem;
}

.time-cell {
  font-size: 0.8571rem;
  white-space: nowrap;
}

@media (max-width: 40rem) {
  .search-col,
  .filter-col {
    width: 100%;
    max-width: 100%;
  }
}
</style>
