<script setup>
import { computed, reactive, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import {
  ArrowUpRight,
  Building2,
  Check,
  Copy,
  Download,
  KeyRound,
  Plus,
  Power,
  RefreshCw,
  Search,
  Settings2,
} from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BaseModal from '@/components/base/BaseModal.vue'
import BasePagination from '@/components/base/BasePagination.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import { CCard, VButton, VInput, VSelect, VStatus, VTextarea } from '@/components/ui'
import { platformApi } from '@/api'
import { PRESET_THEMES, SAAS_PLANS, getPlanLabel } from '@/constants'
import { DEFAULT_WHITELABEL_THEME } from '@/styles/themeTokens'
import { useI18n } from '@/i18n'
import { formatDateTime, formatNumber } from '@/composables/useFormat'
import { exportRowsToCsv } from '@/utils/exportCsv'
import {
  bootstrapWorkspace,
  inspectTenantWorkspace,
  workspaceStore,
} from '@/stores/workspace.store'
import {
  consumePlatformProvisionQueue,
  enterpriseRequestStore,
  markEnterpriseRequestApproved,
  pendingEnterpriseRequests,
  rejectEnterpriseRequest,
} from '@/stores/enterpriseRequest.store'
import { pushToast } from '@/stores/toast.store'

const router = useRouter()
const { t } = useI18n()

const tenants = ref([])
const loading = ref(false)
const loadError = ref('')
const searchQuery = ref('')
const planFilter = ref('ALL')
const statusFilter = ref('ALL')
const page = ref(1)
const PAGE_SIZE = 8

const showProvisionModal = ref(false)
const activeRequestId = ref(null)
const provisioning = ref(false)
const provisionForm = reactive({
  code: '',
  name: '',
  saas_plan: 'ENTERPRISE',
  primary_color: PRESET_THEMES[3]?.primary_color || DEFAULT_WHITELABEL_THEME.primary_color,
  tagline: '',
  max_stores_override: '',
  open_api_enabled: true,
  contact_email: '',
  contract_note: '',
  expires_days: '365',
})

const editingTenant = ref(null)
const savingGovernance = ref(false)
const govForm = reactive({
  name: '',
  saas_plan: 'BUSINESS',
  max_stores_override: '',
  open_api_enabled: true,
  contact_email: '',
  contract_note: '',
  expires_days: '',
})

const rotatedKeyModal = ref(null)
const copiedKey = ref(false)

const planFilterOptions = computed(() => [
  { label: t('platform.tenants.allPlans'), value: 'ALL' },
  ...SAAS_PLANS.map((p) => ({ label: p.label, value: p.code })),
])

const statusFilterOptions = computed(() => [
  { label: t('platform.tenants.allStatuses'), value: 'ALL' },
  { label: t('common.active'), value: 'ACTIVE' },
  { label: t('platform.tenants.statusSuspended'), value: 'SUSPENDED' },
])

const saasPlanOptions = computed(() =>
  SAAS_PLANS.map((p) => ({
    label: p.label,
    sub: p.summary,
    value: p.code,
  }))
)

async function loadTenants() {
  loading.value = true
  loadError.value = ''
  try {
    const res = await platformApi.getTenants()
    tenants.value = Array.isArray(res.data) ? res.data : []
  } catch (err) {
    loadError.value = err.message || t('platform.tenants.loadFailed')
  } finally {
    loading.value = false
  }
}

watch(
  () => workspaceStore.syncTick,
  () => {
    loadTenants()
  },
  { immediate: true }
)

const filteredTenants = computed(() => {
  const q = searchQuery.value.trim().toLowerCase()
  return tenants.value.filter((tn) => {
    const matchPlan = planFilter.value === 'ALL' || tn.saas_plan === planFilter.value
    const matchStatus =
      statusFilter.value === 'ALL' ||
      (statusFilter.value === 'ACTIVE' && tn.is_active) ||
      (statusFilter.value === 'SUSPENDED' && !tn.is_active)
    const matchQ =
      !q ||
      (tn.name || '').toLowerCase().includes(q) ||
      (tn.code || '').toLowerCase().includes(q) ||
      (tn.contact_email || '').toLowerCase().includes(q) ||
      (tn.contract_note || '').toLowerCase().includes(q)
    return matchPlan && matchStatus && matchQ
  })
})

const tenantSuggestions = computed(() => {
  const q = searchQuery.value.trim().toLowerCase()
  if (!q) return []
  return filteredTenants.value.slice(0, 6).map((tn) => ({
    key: tn.id,
    label: tn.name,
    sub: tn.code,
    meta: getPlanLabel(tn.saas_plan),
    value: tn.code,
  }))
})

watch([searchQuery, planFilter, statusFilter], () => {
  page.value = 1
})

const pagedTenants = computed(() => {
  const start = (page.value - 1) * PAGE_SIZE
  return filteredTenants.value.slice(start, start + PAGE_SIZE)
})

function openProvisionModal() {
  activeRequestId.value = null
  provisionForm.code = ''
  provisionForm.name = ''
  provisionForm.saas_plan = 'ENTERPRISE'
  provisionForm.primary_color =
    PRESET_THEMES[3]?.primary_color || DEFAULT_WHITELABEL_THEME.primary_color
  provisionForm.tagline = t('workspace.newTenant.defaultTagline')
  provisionForm.max_stores_override = ''
  provisionForm.open_api_enabled = true
  provisionForm.contact_email = ''
  provisionForm.contract_note = ''
  provisionForm.expires_days = '365'
  showProvisionModal.value = true
}

function openProvisionFromRequest(req) {
  if (!req) {
    openProvisionModal()
    return
  }
  activeRequestId.value = req.id || null
  provisionForm.code = req.code || ''
  provisionForm.name = req.name || ''
  provisionForm.saas_plan = req.saas_plan || 'BUSINESS'
  provisionForm.primary_color =
    req.primary_color || PRESET_THEMES[3]?.primary_color || DEFAULT_WHITELABEL_THEME.primary_color
  provisionForm.tagline = req.tagline || t('workspace.newTenant.defaultTagline')
  provisionForm.max_stores_override = ''
  provisionForm.open_api_enabled = req.saas_plan !== 'BASIC'
  provisionForm.contact_email = req.contact_email || ''
  provisionForm.contract_note = req.contract_note || ''
  provisionForm.expires_days = '365'
  showProvisionModal.value = true
}

watch(
  [() => enterpriseRequestStore.autoOpenProvision, () => enterpriseRequestStore.prefillDraft],
  () => {
    if (!enterpriseRequestStore.autoOpenProvision) return
    const queued = consumePlatformProvisionQueue()
    if (queued.prefillDraft) {
      openProvisionFromRequest(queued.prefillDraft)
    } else {
      openProvisionModal()
    }
  },
  { immediate: true }
)

async function submitProvision() {
  if (!provisionForm.code.trim() || !provisionForm.name.trim()) {
    pushToast({
      title: t('common.missingInfo'),
      message: t('workspace.newTenant.missingMsg'),
      type: 'warning',
    })
    return
  }
  provisioning.value = true
  try {
    const maxOverride = Number(provisionForm.max_stores_override)
    const expDays = Number(provisionForm.expires_days)
    const res = await platformApi.provisionTenant({
      code: provisionForm.code.trim().toUpperCase(),
      name: provisionForm.name.trim(),
      saas_plan: provisionForm.saas_plan,
      primary_color: provisionForm.primary_color,
      tagline: provisionForm.tagline.trim() || t('workspace.newTenant.defaultTagline'),
      max_stores_override: maxOverride > 0 ? maxOverride : null,
      open_api_enabled: provisionForm.open_api_enabled,
      contact_email: provisionForm.contact_email.trim(),
      contract_note: provisionForm.contract_note.trim(),
      expires_days: expDays > 0 ? expDays : null,
    })
    showProvisionModal.value = false
    const provisionedId = res.data?.id || null
    const provisionedCode = res.data?.code || provisionForm.code.trim().toUpperCase()
    markEnterpriseRequestApproved(activeRequestId.value || provisionedCode, provisionedId)
    activeRequestId.value = null
    rotatedKeyModal.value = {
      tenant_id: provisionedId,
      tenant_code: provisionedCode,
      api_key: res.data?.api_key || '',
      api_key_preview: res.data?.api_key_preview || '',
    }
    pushToast({
      title: t('platform.tenants.provisionedTitle'),
      message: res.message || provisionForm.name,
      type: 'success',
    })
    await Promise.all([bootstrapWorkspace({ preferredTenantId: res.data?.id }), loadTenants()])
  } catch (err) {
    pushToast({ title: t('common.saveFailed'), message: err.message, type: 'error' })
  } finally {
    provisioning.value = false
  }
}

function openGovernanceModal(tn) {
  editingTenant.value = tn
  govForm.name = tn.name || ''
  govForm.saas_plan = tn.saas_plan || 'BUSINESS'
  govForm.max_stores_override = tn.max_stores_override ? String(tn.max_stores_override) : ''
  govForm.open_api_enabled = tn.open_api_enabled !== false
  govForm.contact_email = tn.contact_email || ''
  govForm.contract_note = tn.contract_note || ''
  govForm.expires_days = ''
}

async function submitGovernance() {
  if (!editingTenant.value) return
  savingGovernance.value = true
  try {
    const rawOverride = String(govForm.max_stores_override || '').trim()
    const parsedOverride = rawOverride ? Number(rawOverride) : null
    const rawExp = String(govForm.expires_days || '').trim()
    const parsedExp = rawExp ? Number(rawExp) : null

    await platformApi.updateTenantGovernance(editingTenant.value.id, {
      name: govForm.name.trim() || null,
      saas_plan: govForm.saas_plan,
      max_stores_override: parsedOverride && parsedOverride > 0 ? parsedOverride : null,
      clear_max_stores_override: !rawOverride,
      open_api_enabled: govForm.open_api_enabled,
      contact_email: govForm.contact_email.trim(),
      contract_note: govForm.contract_note.trim(),
      expires_days: parsedExp && parsedExp > 0 ? parsedExp : null,
      clear_expires_at: false,
    })
    pushToast({
      title: t('platform.tenants.governanceSavedTitle'),
      message: `${govForm.name} · ${getPlanLabel(govForm.saas_plan)}`,
      type: 'success',
    })
    editingTenant.value = null
    await Promise.all([bootstrapWorkspace(), loadTenants()])
  } catch (err) {
    pushToast({ title: t('common.updateFailed'), message: err.message, type: 'error' })
  } finally {
    savingGovernance.value = false
  }
}

async function handleToggleStatus(tn) {
  try {
    const res = await platformApi.toggleTenantStatus(tn.id, {
      is_active: !tn.is_active,
      reason: '',
    })
    pushToast({
      title: tn.is_active
        ? t('platform.tenants.suspendedToastTitle')
        : t('platform.tenants.activatedToastTitle'),
      message: res.message || tn.name,
      type: tn.is_active ? 'warning' : 'success',
    })
    await Promise.all([bootstrapWorkspace(), loadTenants()])
  } catch (err) {
    pushToast({ title: t('common.updateFailed'), message: err.message, type: 'error' })
  }
}

async function handleRotateKey(tn) {
  try {
    const res = await platformApi.rotateTenantApiKey(tn.id)
    rotatedKeyModal.value = {
      tenant_code: res.data?.tenant_code || tn.code,
      api_key: res.data?.api_key || '',
      api_key_preview: res.data?.api_key_preview || '',
    }
    pushToast({
      title: t('platform.tenants.keyRotatedTitle'),
      message: res.data?.api_key_preview || tn.code,
      type: 'success',
    })
    await Promise.all([bootstrapWorkspace(), loadTenants()])
  } catch (err) {
    pushToast({ title: t('common.actionFailed'), message: err.message, type: 'error' })
  }
}

async function copyModalKey() {
  const val = rotatedKeyModal.value?.api_key
  if (!val) return
  try {
    await navigator.clipboard?.writeText(val)
    copiedKey.value = true
    setTimeout(() => {
      copiedKey.value = false
    }, 1800)
  } catch {
    pushToast({ title: t('portal.apiAudit.connectCodeLabel'), message: val, type: 'info' })
  }
}

async function openTenantPortal(tn) {
  if (!tn.is_active) {
    pushToast({
      title: t('platform.tenants.suspendedHintTitle'),
      message: t('platform.tenants.suspendedHintMsg'),
      type: 'warning',
    })
    return
  }
  const ok = await inspectTenantWorkspace(tn.id, 'overview')
  if (ok) {
    router.push('/portal')
  }
}

async function configureProvisionedTenant() {
  const tenantId = rotatedKeyModal.value?.tenant_id
  rotatedKeyModal.value = null
  if (!tenantId) return
  const ok = await inspectTenantWorkspace(tenantId, 'whitelabel')
  if (ok) {
    router.push('/portal')
  }
}

function handleExportCsv() {
  exportRowsToCsv(
    'primera-platform-tenants.csv',
    [
      { label: t('common.code'), key: 'code' },
      { label: t('platform.tenants.colTenant'), key: 'name' },
      { label: t('platform.tenants.colPlan'), key: 'saas_plan' },
      { label: t('common.status'), key: 'status_label' },
      { label: t('platform.tenants.colBranches'), key: 'branch_quota' },
      { label: t('platform.tenants.colPosConnectors'), key: 'pos_connectors_count' },
      { label: t('platform.tenants.colMembers'), key: 'members_count' },
      { label: t('platform.tenants.contractNoteLabel'), key: 'contract_note' },
    ],
    filteredTenants.value.map((tn) => ({
      ...tn,
      status_label: tn.is_active ? 'ACTIVE' : 'SUSPENDED',
      branch_quota: `${tn.active_stores_count}/${tn.effective_max_stores}`,
    }))
  )
}
</script>

<template>
  <div class="page-stack">
    <PageHeader :title="t('platform.tenants.title')" :subtitle="t('platform.tenants.subtitle')">
      <template #actions>
        <VButton
          variant="tertiary"
          size="sm"
          :icon="Download"
          :label="t('common.exportCsv')"
          @click="handleExportCsv()"
        />
        <VButton
          variant="tertiary"
          size="sm"
          :icon="RefreshCw"
          :loading="loading"
          :label="t('common.refresh')"
          @click="loadTenants()"
        />
        <VButton
          variant="primary"
          size="sm"
          uppercase
          :icon="Plus"
          :label="t('platform.tenants.provisionBtn')"
          @click="openProvisionModal()"
        />
      </template>
    </PageHeader>

    <CCard
      v-if="pendingEnterpriseRequests.length > 0"
      :title="t('platform.tenants.pendingRequestsTitle')"
      :icon="Building2"
      tone="fox"
    >
      <template #actions>
        <VStatus tone="orange" size="xs" dot>
          {{
            t('platform.tenants.pendingRequestsBadge', {
              count: pendingEnterpriseRequests.length,
            })
          }}
        </VStatus>
      </template>

      <div class="req-queue-list">
        <div v-for="req in pendingEnterpriseRequests" :key="req.id" class="req-queue-row">
          <div class="req-queue-info">
            <span
              class="tenant-swatch"
              :style="{ background: req.primary_color || 'var(--primary-600)' }"
            />
            <div class="req-queue-copy">
              <div class="req-queue-title">
                <span class="cell-primary">{{ req.name }}</span>
                <span class="mono cell-sub">{{ req.code }}</span>
                <VStatus tone="orange" size="xs">{{ getPlanLabel(req.saas_plan) }}</VStatus>
              </div>
              <div v-if="req.contact_email || req.contract_note" class="cell-sub">
                <template v-if="req.contact_email">{{ req.contact_email }}</template>
                <template v-if="req.contact_email && req.contract_note"> · </template>
                <template v-if="req.contract_note">{{ req.contract_note }}</template>
              </div>
            </div>
          </div>
          <div class="action-row">
            <VButton
              variant="primary"
              size="xs"
              :icon="Plus"
              :label="t('platform.tenants.reviewApproveBtn')"
              @click="openProvisionFromRequest(req)"
            />
            <VButton
              variant="tertiary"
              size="xs"
              :label="t('platform.tenants.rejectReqBtn')"
              @click="rejectEnterpriseRequest(req.id)"
            />
          </div>
        </div>
      </div>
    </CCard>

    <CCard
      :title="t('platform.tenants.tableTitle')"
      :icon="Building2"
      tone="violet"
      padding="flush"
    >
      <template #toolbar>
        <div class="search-col">
          <VInput
            v-model="searchQuery"
            :prefix-icon="Search"
            clearable
            :suggestions="tenantSuggestions"
            :placeholder="t('platform.tenants.searchPlaceholder')"
          />
        </div>
        <div class="filter-col">
          <VSelect v-model="planFilter" :options="planFilterOptions" />
        </div>
        <div class="filter-col">
          <VSelect v-model="statusFilter" :options="statusFilterOptions" />
        </div>
        <span class="fx-filter-count">
          {{ t('platform.tenants.countBadge', { count: filteredTenants.length }) }}
        </span>
      </template>

      <AsyncStateBlock
        v-if="loading || loadError || filteredTenants.length === 0"
        :loading="loading"
        :error="loadError"
        :empty="filteredTenants.length === 0"
        :loading-text="t('common.loadingData')"
        :empty-title="t('platform.tenants.emptyTitle')"
        @retry="loadTenants()"
      />

      <template v-else>
        <div class="data-table-wrap">
          <table class="data-table">
            <thead>
              <tr>
                <th>{{ t('platform.tenants.colTenant') }}</th>
                <th>{{ t('platform.tenants.colPlan') }}</th>
                <th class="col-right">{{ t('platform.tenants.colBranches') }}</th>
                <th>{{ t('platform.tenants.colOpenApi') }}</th>
                <th>{{ t('platform.tenants.colApiKey') }}</th>
                <th>{{ t('common.status') }}</th>
                <th class="col-right">{{ t('common.actions') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="tn in pagedTenants" :key="tn.id">
                <td>
                  <div class="tenant-cell">
                    <span
                      class="tenant-swatch"
                      :style="{
                        background: tn.whitelabel_config?.primary_color || 'var(--primary-600)',
                      }"
                    />
                    <div>
                      <div class="cell-primary">{{ tn.name }}</div>
                      <div class="cell-sub mono">
                        {{ tn.code }}
                        <template v-if="tn.contract_note"> · {{ tn.contract_note }}</template>
                      </div>
                    </div>
                  </div>
                </td>
                <td>
                  <div class="plan-cell">
                    <VStatus
                      :tone="
                        tn.saas_plan === 'ENTERPRISE'
                          ? 'indigo'
                          : tn.saas_plan === 'BUSINESS'
                            ? 'orange'
                            : 'neutral'
                      "
                      size="xs"
                    >
                      {{ getPlanLabel(tn.saas_plan) }}
                    </VStatus>
                    <div v-if="tn.expires_at" class="cell-sub mono">
                      {{ formatDateTime(tn.expires_at) }}
                    </div>
                  </div>
                </td>
                <td class="mono col-right">
                  {{ formatNumber(tn.active_stores_count) }} /
                  {{ formatNumber(tn.effective_max_stores) }}
                </td>
                <td>
                  <VStatus
                    :tone="
                      tn.saas_plan === 'BASIC'
                        ? 'neutral'
                        : tn.open_api_enabled
                          ? 'success'
                          : 'danger'
                    "
                    size="xs"
                    dot
                  >
                    {{
                      tn.saas_plan === 'BASIC'
                        ? t('platform.tenants.apiPlanBasic')
                        : tn.open_api_enabled
                          ? t('platform.tenants.apiEnabled')
                          : t('platform.tenants.apiLocked')
                    }}
                  </VStatus>
                </td>
                <td class="mono cell-sub">{{ tn.api_key_preview }}</td>
                <td>
                  <VStatus :tone="tn.is_active ? 'success' : 'danger'" size="xs" dot>
                    {{
                      tn.is_active ? t('common.active') : t('platform.tenants.statusSuspended')
                    }}
                  </VStatus>
                </td>
                <td class="col-right">
                  <div class="action-row justify-end">
                    <VButton
                      variant="secondary"
                      size="xs"
                      icon-only
                      :icon="Settings2"
                      :aria-label="t('platform.tenants.editGovAria')"
                      @click="openGovernanceModal(tn)"
                    />
                    <VButton
                      variant="tertiary"
                      size="xs"
                      icon-only
                      :icon="KeyRound"
                      :aria-label="t('platform.tenants.rotateKeyAria')"
                      @click="handleRotateKey(tn)"
                    />
                    <VButton
                      :variant="tn.is_active ? 'danger' : 'success'"
                      size="xs"
                      icon-only
                      :icon="Power"
                      :aria-label="t('platform.tenants.toggleStatusAria')"
                      @click="handleToggleStatus(tn)"
                    />
                    <VButton
                      variant="tertiary"
                      size="xs"
                      icon-only
                      :disabled="!tn.is_active"
                      :icon="ArrowUpRight"
                      :aria-label="t('platform.tenants.inspectBtn')"
                      @click="openTenantPortal(tn)"
                    />
                  </div>
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <BasePagination
          :page="page"
          :total-items="filteredTenants.length"
          :page-size="PAGE_SIZE"
          @update:page="page = $event"
        />
      </template>
    </CCard>

    <!-- Provision New Tenant Modal -->
    <BaseModal
      :open="showProvisionModal"
      :title="t('platform.tenants.provisionModalTitle')"
      width="38rem"
      @close="showProvisionModal = false"
    >
      <div class="form-stack">
        <div class="form-grid-2">
          <div>
            <label class="field-label">{{ t('workspace.newTenant.codeLabel') }}</label>
            <VInput
              v-model="provisionForm.code"
              mono
              :placeholder="t('platform.tenants.codeExamplePlaceholder')"
            />
          </div>
          <div>
            <label class="field-label">{{ t('workspace.newTenant.nameLabel') }}</label>
            <VInput
              v-model="provisionForm.name"
              :placeholder="t('platform.tenants.nameExamplePlaceholder')"
            />
          </div>
        </div>

        <div class="form-grid-2">
          <div>
            <label class="field-label">{{ t('workspace.newTenant.planLabel') }}</label>
            <VSelect v-model="provisionForm.saas_plan" :options="saasPlanOptions" />
          </div>
          <div>
            <label class="field-label">{{ t('platform.tenants.maxStoresOverrideLabel') }}</label>
            <VInput
              v-model="provisionForm.max_stores_override"
              type="number"
              mono
              :placeholder="t('platform.tenants.maxStoresOverridePlaceholder')"
            />
          </div>
        </div>

        <div class="form-grid-2">
          <div>
            <label class="field-label">{{ t('platform.tenants.contactEmailLabel') }}</label>
            <VInput
              v-model="provisionForm.contact_email"
              :placeholder="t('platform.tenants.contactEmailPlaceholder')"
            />
          </div>
          <div>
            <label class="field-label">{{ t('platform.tenants.expiresDaysLabel') }}</label>
            <VInput v-model="provisionForm.expires_days" type="number" mono placeholder="365" />
          </div>
        </div>

        <label class="switch-row">
          <input v-model="provisionForm.open_api_enabled" type="checkbox" class="switch-toggle" />
          <span>{{ t('platform.tenants.enableOpenApiLabel') }}</span>
        </label>

        <div>
          <label class="field-label">{{ t('workspace.newTenant.colorLabel') }}</label>
          <div class="color-row">
            <input v-model="provisionForm.primary_color" type="color" class="color-picker" />
            <div class="preset-dots">
              <button
                v-for="preset in PRESET_THEMES"
                :key="preset.name"
                type="button"
                class="preset-dot"
                :style="{ background: preset.primary_color }"
                :title="preset.name"
                @click="provisionForm.primary_color = preset.primary_color"
              />
            </div>
          </div>
        </div>

        <div>
          <label class="field-label">{{ t('platform.tenants.contractNoteLabel') }}</label>
          <VTextarea
            v-model="provisionForm.contract_note"
            :rows="2"
            :placeholder="t('platform.tenants.contractNotePlaceholder')"
          />
        </div>
      </div>

      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="showProvisionModal = false"
        />
        <VButton
          variant="primary"
          size="sm"
          :loading="provisioning"
          :label="t('platform.tenants.provisionSubmitBtn')"
          @click="submitProvision()"
        />
      </template>
    </BaseModal>

    <!-- Edit Governance Modal -->
    <BaseModal
      :open="Boolean(editingTenant)"
      :title="t('platform.tenants.govModalTitle', { code: editingTenant?.code || '' })"
      width="36rem"
      @close="editingTenant = null"
    >
      <div class="form-stack">
        <div class="form-grid-2">
          <div>
            <label class="field-label">{{ t('workspace.newTenant.nameLabel') }}</label>
            <VInput v-model="govForm.name" />
          </div>
          <div>
            <label class="field-label">{{ t('workspace.newTenant.planLabel') }}</label>
            <VSelect v-model="govForm.saas_plan" :options="saasPlanOptions" />
          </div>
        </div>

        <div class="form-grid-2">
          <div>
            <label class="field-label">{{ t('platform.tenants.maxStoresOverrideLabel') }}</label>
            <VInput
              v-model="govForm.max_stores_override"
              type="number"
              mono
              :placeholder="t('platform.tenants.maxStoresOverridePlaceholder')"
            />
          </div>
          <div>
            <label class="field-label">{{ t('platform.tenants.extendDaysLabel') }}</label>
            <VInput v-model="govForm.expires_days" type="number" mono placeholder="365" />
          </div>
        </div>

        <label class="switch-row">
          <input v-model="govForm.open_api_enabled" type="checkbox" class="switch-toggle" />
          <span>{{ t('platform.tenants.enableOpenApiLabel') }}</span>
        </label>

        <div>
          <label class="field-label">{{ t('platform.tenants.contactEmailLabel') }}</label>
          <VInput v-model="govForm.contact_email" />
        </div>

        <div>
          <label class="field-label">{{ t('platform.tenants.contractNoteLabel') }}</label>
          <VTextarea v-model="govForm.contract_note" :rows="2" />
        </div>
      </div>

      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="editingTenant = null"
        />
        <VButton
          variant="primary"
          size="sm"
          :loading="savingGovernance"
          :label="t('common.saveChanges')"
          @click="submitGovernance()"
        />
      </template>
    </BaseModal>

    <!-- One-Time API Key Reveal Modal -->
    <BaseModal
      :open="Boolean(rotatedKeyModal)"
      :title="t('platform.tenants.keyRevealTitle', { code: rotatedKeyModal?.tenant_code || '' })"
      width="32rem"
      @close="rotatedKeyModal = null"
    >
      <div class="form-stack">
        <p class="muted">{{ t('platform.tenants.keyRevealDesc') }}</p>
        <div class="key-reveal-box">
          <span class="mono key-reveal-val">{{ rotatedKeyModal?.api_key }}</span>
          <VButton
            variant="secondary"
            size="xs"
            :icon="copiedKey ? Check : Copy"
            :label="copiedKey ? t('common.copied') : t('common.copy')"
            @click="copyModalKey()"
          />
        </div>
      </div>
      <template #footer>
        <VButton
          :variant="rotatedKeyModal?.tenant_id ? 'tertiary' : 'primary'"
          size="sm"
          :label="t('common.close')"
          @click="rotatedKeyModal = null"
        />
        <VButton
          v-if="rotatedKeyModal?.tenant_id"
          variant="primary"
          size="sm"
          :icon="ArrowUpRight"
          :label="t('platform.tenants.configureNowBtn')"
          @click="configureProvisionedTenant()"
        />
      </template>
    </BaseModal>
  </div>
</template>

<style scoped>
.search-col {
  flex: 1;
  min-width: 15rem;
  max-width: 24rem;
}

.filter-col {
  width: 12rem;
}

.tenant-cell {
  display: inline-flex;
  align-items: center;
  gap: 0.6429rem;
}

.tenant-swatch {
  width: 0.8571rem;
  height: 0.8571rem;
  border-radius: 999rem;
  flex-shrink: 0;
}

.plan-cell {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 0.2143rem;
}

.switch-row {
  display: inline-flex;
  align-items: center;
  gap: 0.5714rem;
  font-size: 0.9286rem;
  font-weight: 700;
  color: var(--text-primary);
  cursor: pointer;
}

.color-row {
  display: flex;
  align-items: center;
  gap: 0.8571rem;
}

.color-picker {
  width: 3.1429rem;
  height: 2.5714rem;
  border: 0.0714rem solid var(--border-color);
  border-radius: 0.5714rem;
  cursor: pointer;
}

.preset-dots {
  display: flex;
  gap: 0.5714rem;
}

.preset-dot {
  width: 1.7143rem;
  height: 1.7143rem;
  border-radius: 999rem;
  border: 0.1429rem solid var(--color-white);
  box-shadow: 0 0 0 0.0714rem var(--border-strong);
  cursor: pointer;
}

.key-reveal-box {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.7143rem;
  padding: 0.8571rem 1rem;
  border-radius: var(--radius-md);
  background: var(--bg-canvas);
  border: 0.1429rem solid var(--primary-border);
}

.key-reveal-val {
  font-size: 0.9643rem;
  font-weight: 800;
  color: var(--text-primary);
  word-break: break-all;
}

.req-queue-list {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
}

.req-queue-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
  flex-wrap: wrap;
  padding: var(--space-3) var(--space-4);
  border-radius: var(--radius-md);
  background: var(--primary-50);
  border: 0.1071rem solid var(--primary-border);
}

.req-queue-info {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  min-width: 0;
  flex: 1;
}

.req-queue-copy {
  display: flex;
  flex-direction: column;
  gap: var(--space-1);
  min-width: 0;
}

.req-queue-title {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  flex-wrap: wrap;
}

@media (max-width: 40rem) {
  .search-col,
  .filter-col {
    width: 100%;
    max-width: 100%;
  }
}
</style>
