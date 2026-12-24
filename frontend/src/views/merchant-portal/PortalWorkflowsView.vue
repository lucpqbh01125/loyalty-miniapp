<script setup>
import { computed, reactive, ref, watch } from 'vue'
import {
  Activity,
  GitBranch,
  History,
  Pencil,
  Play,
  Plus,
  RefreshCw,
  RotateCcw,
  Sparkles,
} from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BaseModal from '@/components/base/BaseModal.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import WorkflowCanvasStudio from '@/components/workflow/WorkflowCanvasStudio.vue'
import { CCard, VButton, VInput, VSelect, VStatus } from '@/components/ui'
import { portalApi, workflowApi } from '@/api'
import { useI18n } from '@/i18n'
import { formatDateTime, formatNumber } from '@/composables/useFormat'
import { pushToast } from '@/stores/toast.store'
import { workspaceStore } from '@/stores/workspace.store'

const { t } = useI18n()

const subTab = ref('list')
const workflows = ref([])
const templates = ref([])
const executions = ref([])
const rewards = ref([])
const members = ref([])

const loading = ref(false)
const loadError = ref('')
const activeStudioWorkflow = ref(null)
const selectedExecution = ref(null)
const statusFilter = ref('ALL')

const showCreateModal = ref(false)
const creating = ref(false)
const createForm = reactive({
  name: '',
  template_code: '',
  trigger_type: 'trigger.order_completed',
})

const triggerOptions = computed(() => [
  { label: t('workflow.blocks.orderCompleted'), value: 'trigger.order_completed' },
  { label: t('workflow.blocks.orderRefunded'), value: 'trigger.order_refunded' },
  { label: t('workflow.blocks.memberRegistered'), value: 'trigger.member_registered' },
  { label: t('workflow.blocks.redemptionCreated'), value: 'trigger.redemption_created' },
  { label: t('workflow.blocks.memberBirthday'), value: 'trigger.member_birthday' },
  { label: t('workflow.blocks.memberInactive'), value: 'trigger.member_inactive' },
])

const execStatusOptions = computed(() => [
  { label: t('workflow.exec.allStatuses'), value: 'ALL' },
  { label: 'COMPLETED', value: 'COMPLETED' },
  { label: 'WAITING', value: 'WAITING' },
  { label: 'FAILED', value: 'FAILED' },
])

async function loadAll() {
  if (!workspaceStore.activeTenantId) return
  loading.value = true
  loadError.value = ''
  try {
    const [wfRes, tplRes, execRes, rwRes, memRes] = await Promise.all([
      workflowApi.listWorkflows(),
      workflowApi.getTemplates(),
      workflowApi.listExecutions({ status: statusFilter.value, limit: 50 }),
      portalApi.getRewards().catch(() => ({ data: [] })),
      portalApi.getMembers({ per_page: 25 }).catch(() => ({ data: { items: [] } })),
    ])
    workflows.value = Array.isArray(wfRes.data) ? wfRes.data : []
    templates.value = Array.isArray(tplRes.data) ? tplRes.data : []
    executions.value = Array.isArray(execRes.data) ? execRes.data : []
    rewards.value = Array.isArray(rwRes.data) ? rwRes.data : []
    members.value = Array.isArray(memRes.data?.items) ? memRes.data.items : []
  } catch (err) {
    loadError.value = err.message || t('common.loadFailed')
  } finally {
    loading.value = false
  }
}

watch(
  [() => workspaceStore.activeTenantId, () => workspaceStore.syncTick, statusFilter],
  () => {
    loadAll()
  },
  { immediate: true }
)

const activeCount = computed(() => workflows.value.filter((w) => w.status === 'ACTIVE').length)
const totalRuns = computed(() => workflows.value.reduce((s, w) => s + Number(w.total_runs || 0), 0))
const totalFailed = computed(() => workflows.value.reduce((s, w) => s + Number(w.failed_runs || 0), 0))

async function openStudio(wf) {
  try {
    const res = await workflowApi.getWorkflow(wf.id)
    activeStudioWorkflow.value = res.data || wf
  } catch (err) {
    pushToast({ title: t('common.loadFailed'), message: err.message, type: 'error' })
  }
}

async function createFromTemplate(tpl) {
  creating.value = true
  try {
    const res = await workflowApi.createWorkflow({
      name: t(`workflow.tplNames.${tpl.template_code}`, {}, tpl.template_code),
      template_code: tpl.template_code,
    })
    pushToast({ title: t('workflow.createdTitle'), message: res.data?.name || '', type: 'success' })
    await loadAll()
    if (res.data) await openStudio(res.data)
  } catch (err) {
    pushToast({ title: t('common.saveFailed'), message: err.message, type: 'error' })
  } finally {
    creating.value = false
  }
}

async function submitCreateBlank() {
  if (!createForm.name.trim()) return
  creating.value = true
  try {
    const res = await workflowApi.createWorkflow({
      name: createForm.name.trim(),
      trigger_type: createForm.trigger_type,
    })
    showCreateModal.value = false
    createForm.name = ''
    await loadAll()
    if (res.data) await openStudio(res.data)
  } catch (err) {
    pushToast({ title: t('common.saveFailed'), message: err.message, type: 'error' })
  } finally {
    creating.value = false
  }
}

async function handleToggleStatus(wf) {
  const next = wf.status === 'ACTIVE' ? 'PAUSED' : 'ACTIVE'
  try {
    await workflowApi.toggleStatus(wf.id, next)
    pushToast({ title: t('workflow.statusUpdated'), message: `${wf.name} -> ${next}`, type: 'success' })
    await loadAll()
  } catch (err) {
    pushToast({ title: t('common.updateFailed'), message: err.message, type: 'error' })
  }
}

async function handleTriggerCohort(wf) {
  try {
    const res = await workflowApi.triggerCohort(wf.id, 20)
    pushToast({ title: t('workflow.cohortDone'), message: res.message || '', type: 'success' })
    await loadAll()
  } catch (err) {
    pushToast({ title: t('common.actionFailed'), message: err.message, type: 'error' })
  }
}

async function handleRetryExecution(exec) {
  try {
    await workflowApi.retryExecution(exec.id)
    pushToast({ title: t('workflow.exec.retriedTitle'), message: exec.workflow_name, type: 'success' })
    selectedExecution.value = null
    await loadAll()
  } catch (err) {
    pushToast({ title: t('common.actionFailed'), message: err.message, type: 'error' })
  }
}
</script>

<template>
  <div class="page-stack">
    <WorkflowCanvasStudio
      v-if="activeStudioWorkflow"
      :workflow="activeStudioWorkflow"
      :rewards="rewards"
      :members="members"
      @back="activeStudioWorkflow = null; loadAll()"
      @updated="openStudio(activeStudioWorkflow); loadAll()"
    />

    <template v-else>
      <PageHeader :title="t('workflow.pageTitle')" :subtitle="t('workflow.pageSubtitle')">
        <template #actions>
          <VButton
            variant="tertiary"
            size="sm"
            :icon="RefreshCw"
            :loading="loading"
            :label="t('common.refresh')"
            @click="loadAll()"
          />
          <VButton
            variant="primary"
            size="sm"
            :icon="Plus"
            :label="t('workflow.createBtn')"
            @click="showCreateModal = true"
          />
        </template>
      </PageHeader>

      <!-- KPI Strip -->
      <div class="fx-stat-grid">
        <div class="fx-stat-card">
          <span class="fx-stat-icon tone--fox"><GitBranch :size="20" /></span>
          <div class="fx-stat-body">
            <p class="fx-stat-label">{{ t('workflow.kpiTotal') }}</p>
            <div class="fx-stat-value">{{ formatNumber(workflows.length) }}</div>
          </div>
        </div>
        <div class="fx-stat-card">
          <span class="fx-stat-icon tone--success"><Play :size="20" /></span>
          <div class="fx-stat-body">
            <p class="fx-stat-label">{{ t('workflow.kpiActive') }}</p>
            <div class="fx-stat-value">{{ formatNumber(activeCount) }}</div>
          </div>
        </div>
        <div class="fx-stat-card">
          <span class="fx-stat-icon tone--info"><Activity :size="20" /></span>
          <div class="fx-stat-body">
            <p class="fx-stat-label">{{ t('workflow.kpiRuns') }}</p>
            <div class="fx-stat-value">{{ formatNumber(totalRuns) }}</div>
          </div>
        </div>
        <div class="fx-stat-card">
          <span class="fx-stat-icon tone--warning"><History :size="20" /></span>
          <div class="fx-stat-body">
            <p class="fx-stat-label">{{ t('workflow.kpiFailed') }}</p>
            <div class="fx-stat-value">{{ formatNumber(totalFailed) }}</div>
          </div>
        </div>
      </div>

      <!-- Sub-tab Switcher -->
      <div class="subtab-bar">
        <VButton
          variant="select"
          size="sm"
          :icon="GitBranch"
          :active="subTab === 'list'"
          :label="t('workflow.tabWorkflows')"
          @click="subTab = 'list'"
        />
        <VButton
          variant="select"
          size="sm"
          :icon="History"
          :active="subTab === 'logs'"
          :label="t('workflow.tabExecutions')"
          @click="subTab = 'logs'"
        />
      </div>

      <template v-if="subTab === 'list'">
        <!-- 1-Click Templates -->
        <CCard :title="t('workflow.templatesTitle')" :icon="Sparkles" tone="fox">
          <div class="tpl-grid">
            <button
              v-for="tpl in templates"
              :key="tpl.template_code"
              type="button"
              class="tpl-card"
              :disabled="creating"
              @click="createFromTemplate(tpl)"
            >
              <VStatus tone="orange" size="xs">{{ tpl.category }}</VStatus>
              <div class="tpl-name">{{ t(`workflow.tplNames.${tpl.template_code}`, {}, tpl.template_code) }}</div>
              <div class="tpl-sub mono">{{ tpl.trigger_type }}</div>
            </button>
          </div>
        </CCard>

        <!-- Workflows Directory -->
        <CCard :title="t('workflow.directoryTitle')" :icon="GitBranch" tone="violet" padding="flush">
          <AsyncStateBlock
            v-if="loading || loadError || workflows.length === 0"
            :loading="loading"
            :error="loadError"
            :empty="workflows.length === 0"
            :empty-title="t('workflow.emptyTitle')"
            @retry="loadAll()"
          />
          <div v-else class="data-table-wrap">
            <table class="data-table">
              <thead>
                <tr>
                  <th>{{ t('workflow.colName') }}</th>
                  <th>{{ t('workflow.colTrigger') }}</th>
                  <th>{{ t('workflow.colVersion') }}</th>
                  <th class="col-right">{{ t('workflow.colRuns') }}</th>
                  <th>{{ t('common.status') }}</th>
                  <th class="col-right">{{ t('common.actions') }}</th>
                </tr>
              </thead>
              <tbody>
                <tr v-for="wf in workflows" :key="wf.id">
                  <td>
                    <div class="cell-primary">{{ wf.name }}</div>
                    <div class="cell-sub mono">{{ wf.code }}</div>
                  </td>
                  <td class="mono cell-sub">{{ wf.trigger_type }}</td>
                  <td class="mono">v{{ wf.current_version }}</td>
                  <td class="mono col-right">{{ formatNumber(wf.total_runs) }} ({{ formatNumber(wf.failed_runs) }})</td>
                  <td>
                    <VStatus :tone="wf.status === 'ACTIVE' ? 'success' : wf.status === 'KILLED' ? 'danger' : 'neutral'" size="xs" dot>
                      {{ wf.status }}
                    </VStatus>
                  </td>
                  <td class="col-right">
                    <div class="action-row justify-end">
                      <VButton
                        variant="secondary"
                        size="xs"
                        :icon="Pencil"
                        :label="t('workflow.editStudioBtn')"
                        @click="openStudio(wf)"
                      />
                      <VButton
                        v-if="wf.status === 'ACTIVE' && (wf.trigger_type.includes('birthday') || wf.trigger_type.includes('inactive') || wf.trigger_type.includes('expiring'))"
                        variant="tertiary"
                        size="xs"
                        :icon="Play"
                        :label="t('workflow.runCohortBtn')"
                        @click="handleTriggerCohort(wf)"
                      />
                      <VButton
                        variant="tertiary"
                        size="xs"
                        :label="wf.status === 'ACTIVE' ? t('workflow.pauseBtn') : t('workflow.activateBtn')"
                        @click="handleToggleStatus(wf)"
                      />
                    </div>
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </CCard>
      </template>

      <!-- Executions & Error Logs -->
      <CCard v-else :title="t('workflow.exec.title')" :icon="History" tone="info" padding="flush">
        <template #toolbar>
          <div class="filter-col">
            <VSelect v-model="statusFilter" :options="execStatusOptions" />
          </div>
        </template>
        <AsyncStateBlock
          v-if="executions.length === 0"
          empty
          :empty-title="t('workflow.exec.empty')"
        />
        <div v-else class="data-table-wrap">
          <table class="data-table">
            <thead>
              <tr>
                <th>{{ t('workflow.exec.colWorkflow') }}</th>
                <th>{{ t('workflow.exec.colMember') }}</th>
                <th>{{ t('workflow.exec.colEffects') }}</th>
                <th>{{ t('common.status') }}</th>
                <th>{{ t('workflow.exec.colTime') }}</th>
                <th class="col-right">{{ t('common.actions') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="ex in executions" :key="ex.id">
                <td>
                  <div class="cell-primary">{{ ex.workflow_name }}</div>
                  <div class="cell-sub mono">v{{ ex.version_number }} · {{ ex.trigger_type }}</div>
                </td>
                <td class="mono cell-sub">{{ ex.member_code || '-' }}</td>
                <td class="mono">
                  <span v-if="ex.points_delta !== 0">{{ ex.points_delta > 0 ? `+${ex.points_delta}` : ex.points_delta }} pts</span>
                  <span v-if="ex.vouchers_issued > 0"> · {{ ex.vouchers_issued }} vch</span>
                </td>
                <td>
                  <VStatus :tone="ex.status === 'COMPLETED' ? 'success' : ex.status === 'FAILED' ? 'danger' : 'warning'" size="xs">
                    {{ ex.status }}
                  </VStatus>
                </td>
                <td class="mono cell-sub">{{ formatDateTime(ex.started_at) }}</td>
                <td class="col-right">
                  <div class="action-row justify-end">
                    <VButton variant="tertiary" size="xs" :label="t('workflow.exec.inspectBtn')" @click="selectedExecution = ex" />
                    <VButton
                      v-if="ex.status === 'FAILED'"
                      variant="secondary"
                      size="xs"
                      :icon="RotateCcw"
                      :label="t('workflow.exec.retryBtn')"
                      @click="handleRetryExecution(ex)"
                    />
                  </div>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </CCard>
    </template>

    <!-- Create Blank Workflow Modal -->
    <BaseModal :open="showCreateModal" :title="t('workflow.createBtn')" @close="showCreateModal = false">
      <div class="form-stack">
        <div>
          <label class="field-label">{{ t('workflow.colName') }}</label>
          <VInput v-model="createForm.name" :placeholder="t('workflow.namePlaceholder')" />
        </div>
        <div>
          <label class="field-label">{{ t('workflow.colTrigger') }}</label>
          <VSelect v-model="createForm.trigger_type" :options="triggerOptions" />
        </div>
      </div>
      <template #footer>
        <VButton variant="tertiary" size="sm" :label="t('common.cancel')" @click="showCreateModal = false" />
        <VButton variant="primary" size="sm" :loading="creating" :label="t('workflow.createBtn')" @click="submitCreateBlank()" />
      </template>
    </BaseModal>

    <!-- Execution Step Trace Modal -->
    <BaseModal
      :open="Boolean(selectedExecution)"
      :title="selectedExecution?.workflow_name || ''"
      width="36rem"
      @close="selectedExecution = null"
    >
      <div v-if="selectedExecution" class="form-stack">
        <div v-if="selectedExecution.error_message" class="err-box">{{ selectedExecution.error_message }}</div>
        <div v-for="(step, idx) in selectedExecution.step_logs_json || []" :key="idx" class="trace-step">
          <div>
            <div class="cell-primary">{{ step.label || step.type }}</div>
            <div class="cell-sub mono">{{ step.node_id }} · {{ step.duration_ms || 0 }}ms</div>
          </div>
          <VStatus :tone="step.status === 'SUCCESS' ? 'success' : 'warning'" size="xs">{{ step.status }}</VStatus>
        </div>
      </div>
      <template #footer>
        <VButton variant="primary" size="sm" :label="t('common.close')" @click="selectedExecution = null" />
      </template>
    </BaseModal>
  </div>
</template>

<style scoped>
.subtab-bar {
  display: flex;
  gap: var(--space-2);
}

.tpl-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(14rem, 1fr));
  gap: var(--space-3);
}

.tpl-card {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: var(--space-1);
  padding: var(--space-3);
  border-radius: var(--radius-md);
  border: 0.0714rem solid var(--border-color);
  background: var(--bg-canvas);
  text-align: left;
  cursor: pointer;
}

.tpl-card:hover {
  border-color: var(--primary-400);
  background: var(--primary-50);
}

.tpl-name {
  font-size: var(--text-sm);
  font-weight: 700;
  color: var(--text-primary);
}

.tpl-sub {
  font-size: var(--text-xs);
  color: var(--text-muted);
}

.filter-col {
  width: 14rem;
}

.trace-step {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: var(--space-2) var(--space-3);
  border-radius: var(--radius-sm);
  background: var(--bg-canvas);
  border: 0.0714rem solid var(--border-color);
}

.err-box {
  padding: var(--space-3);
  border-radius: var(--radius-sm);
  background: var(--rose-50);
  color: var(--rose-700);
  font-size: var(--text-sm);
}
</style>
