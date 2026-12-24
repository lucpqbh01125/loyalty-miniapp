<script setup>
import { computed, reactive, ref, watch } from 'vue'
import {
  ArrowLeft,
  CheckCircle2,
  LayoutGrid,
  Play,
  Rocket,
  Save,
  Search,
  ShieldCheck,
  ZoomIn,
  ZoomOut,
} from 'lucide-vue-next'
import BaseModal from '@/components/base/BaseModal.vue'
import { VButton, VInput, VSelect, VStatus } from '@/components/ui'
import WorkflowNodeInspector from './WorkflowNodeInspector.vue'
import { workflowApi } from '@/api'
import { useI18n } from '@/i18n'
import { pushToast } from '@/stores/toast.store'
import {
  WORKFLOW_BLOCK_CATALOG,
  WORKFLOW_CATEGORIES,
  autoLayoutWorkflowGraph,
  getBlockSpec,
  wouldCreateCycle,
} from '@/utils/workflowCatalog'

const props = defineProps({
  workflow: { type: Object, required: true },
  rewards: { type: Array, default: () => [] },
  members: { type: Array, default: () => [] },
})

const emit = defineEmits(['back', 'updated'])
const { t } = useI18n()

const paletteQuery = ref('')
const zoom = ref(1)
const selectedNodeId = ref(null)
const pendingPort = ref(null)
const draggingNode = ref(null)

const saving = ref(false)
const validating = ref(false)
const publishing = ref(false)
const simulating = ref(false)
const showSimModal = ref(false)
const validationIssues = ref([])
const simResult = ref(null)

const meta = reactive({
  name: props.workflow.name || '',
  execution_priority: props.workflow.execution_priority ?? 50,
  stacking_mode: props.workflow.stacking_mode || 'STACKABLE',
  re_entry_policy: props.workflow.re_entry_policy || 'ALLOW_ALWAYS',
  cooldown_days: props.workflow.cooldown_days ?? 0,
})

const nodes = ref([])
const edges = ref([])

const simForm = reactive({
  member_id: '',
  amount_vnd: '650000',
  category: 'CA_PHE_HAT',
})

watch(
  () => props.workflow,
  (wf) => {
    meta.name = wf.name || ''
    meta.execution_priority = wf.execution_priority ?? 50
    meta.stacking_mode = wf.stacking_mode || 'STACKABLE'
    meta.re_entry_policy = wf.re_entry_policy || 'ALLOW_ALWAYS'
    meta.cooldown_days = wf.cooldown_days ?? 0
    const def = wf.draft_definition || {}
    nodes.value = Array.isArray(def.nodes) ? JSON.parse(JSON.stringify(def.nodes)) : []
    edges.value = Array.isArray(def.edges) ? JSON.parse(JSON.stringify(def.edges)) : []
    selectedNodeId.value = nodes.value[0]?.id || null
    validationIssues.value = []
    simResult.value = null
  },
  { immediate: true }
)

const selectedNode = computed(
  () => nodes.value.find((n) => n.id === selectedNodeId.value) || null
)

const filteredCategories = computed(() => {
  const q = paletteQuery.value.trim().toLowerCase()
  return WORKFLOW_CATEGORIES.map((cat) => ({
    ...cat,
    items: WORKFLOW_BLOCK_CATALOG.filter(
      (b) => b.category === cat.key && (!q || t(b.labelKey).toLowerCase().includes(q))
    ),
  })).filter((c) => c.items.length > 0)
})

const memberOptions = computed(() => [
  { label: t('workflow.sim.mockMemberOpt'), value: '' },
  ...props.members.map((m) => ({
    label: `${m.full_name} (${m.member_code} · ${m.tier})`,
    value: m.id,
  })),
])

function buildDefinitionPayload() {
  return {
    schema_version: '1.0',
    settings: { timezone: 'Asia/Ho_Chi_Minh', max_points_cap_per_execution: 5000 },
    nodes: nodes.value,
    edges: edges.value,
  }
}

function addBlockToCanvas(block, pos = null) {
  const id = `n_${Date.now().toString(36)}_${Math.random().toString(36).slice(2, 5)}`
  const newNode = {
    id,
    type: block.type,
    label: t(block.labelKey),
    position: pos || { x: 240, y: 80 + nodes.value.length * 110 },
    config: JSON.parse(JSON.stringify(block.defaultConfig || {})),
  }
  nodes.value.push(newNode)
  if (selectedNodeId.value && !String(block.type).startsWith('trigger.')) {
    const srcSpec = getBlockSpec(selectedNode.value?.type)
    const handle = srcSpec.ports?.[0]?.id || 'next'
    if (!wouldCreateCycle(edges.value, selectedNodeId.value, id)) {
      edges.value.push({
        id: `e_${Date.now().toString(36)}`,
        source: selectedNodeId.value,
        sourceHandle: handle,
        target: id,
      })
    }
  }
  selectedNodeId.value = id
}

function onCanvasDrop(ev) {
  const raw = ev.dataTransfer?.getData('application/x-primera-block')
  if (!raw) return
  try {
    const block = JSON.parse(raw)
    const rect = ev.currentTarget.getBoundingClientRect()
    const x = Math.max(20, Math.round((ev.clientX - rect.left) / zoom.value - 90))
    const y = Math.max(20, Math.round((ev.clientY - rect.top) / zoom.value - 30))
    addBlockToCanvas(block, { x, y })
  } catch {
    // ignore malformed drop
  }
}

function onDragStartPalette(ev, block) {
  ev.dataTransfer?.setData('application/x-primera-block', JSON.stringify(block))
}

function startNodeDrag(ev, node) {
  selectedNodeId.value = node.id
  draggingNode.value = {
    id: node.id,
    startX: ev.clientX,
    startY: ev.clientY,
    origX: node.position?.x || 0,
    origY: node.position?.y || 0,
  }
}

function onCanvasMouseMove(ev) {
  if (!draggingNode.value) return
  const dx = (ev.clientX - draggingNode.value.startX) / zoom.value
  const dy = (ev.clientY - draggingNode.value.startY) / zoom.value
  const target = nodes.value.find((n) => n.id === draggingNode.value.id)
  if (target) {
    target.position = {
      x: Math.max(16, Math.round(draggingNode.value.origX + dx)),
      y: Math.max(16, Math.round(draggingNode.value.origY + dy)),
    }
  }
}

function stopNodeDrag() {
  draggingNode.value = null
}

function onPortClick(nodeId, handle) {
  if (pendingPort.value && pendingPort.value.nodeId === nodeId && pendingPort.value.handle === handle) {
    pendingPort.value = null
    return
  }
  pendingPort.value = { nodeId, handle }
}

function onNodeTargetClick(targetNodeId) {
  if (!pendingPort.value) {
    selectedNodeId.value = targetNodeId
    return
  }
  const { nodeId: sourceId, handle } = pendingPort.value
  pendingPort.value = null
  if (wouldCreateCycle(edges.value, sourceId, targetNodeId)) {
    pushToast({
      title: t('workflow.studio.cycleBlockedTitle'),
      message: t('workflow.studio.cycleBlockedMsg'),
      type: 'warning',
    })
    return
  }
  edges.value = edges.value.filter(
    (e) => !(e.source === sourceId && e.sourceHandle === handle)
  )
  edges.value.push({
    id: `e_${Date.now().toString(36)}`,
    source: sourceId,
    sourceHandle: handle,
    target: targetNodeId,
  })
}

function removeEdge(edgeId) {
  edges.value = edges.value.filter((e) => e.id !== edgeId)
}

function updateNode(updated) {
  nodes.value = nodes.value.map((n) => (n.id === updated.id ? updated : n))
}

function deleteNode(nodeId) {
  nodes.value = nodes.value.filter((n) => n.id !== nodeId)
  edges.value = edges.value.filter((e) => e.source !== nodeId && e.target !== nodeId)
  if (selectedNodeId.value === nodeId) {
    selectedNodeId.value = nodes.value[0]?.id || null
  }
}

function runAutoLayout() {
  nodes.value = autoLayoutWorkflowGraph(nodes.value, edges.value)
}

function edgePath(edge) {
  const src = nodes.value.find((n) => n.id === edge.source)
  const dst = nodes.value.find((n) => n.id === edge.target)
  if (!src || !dst) return ''
  const sx = (src.position?.x || 0) + 104
  const sy = (src.position?.y || 0) + 84
  const tx = (dst.position?.x || 0) + 104
  const ty = dst.position?.y || 0
  const midY = (sy + ty) / 2
  return `M ${sx} ${sy} C ${sx} ${midY}, ${tx} ${midY}, ${tx} ${ty}`
}

async function handleSaveDraft() {
  saving.value = true
  try {
    await workflowApi.saveDraft(props.workflow.id, {
      name: meta.name,
      execution_priority: meta.execution_priority,
      stacking_mode: meta.stacking_mode,
      re_entry_policy: meta.re_entry_policy,
      cooldown_days: meta.cooldown_days,
      definition: buildDefinitionPayload(),
    })
    pushToast({ title: t('workflow.studio.savedTitle'), message: meta.name, type: 'success' })
    emit('updated')
  } catch (err) {
    pushToast({ title: t('common.saveFailed'), message: err.message, type: 'error' })
  } finally {
    saving.value = false
  }
}

async function handleValidate() {
  validating.value = true
  try {
    const res = await workflowApi.validateWorkflow(props.workflow.id, buildDefinitionPayload())
    validationIssues.value = res.data?.issues || []
    pushToast({
      title: res.data?.is_valid
        ? t('workflow.studio.validOkTitle')
        : t('workflow.studio.validFailTitle'),
      message: res.data?.is_valid
        ? t('workflow.studio.validOkMsg')
        : `${validationIssues.value.length}`,
      type: res.data?.is_valid ? 'success' : 'warning',
    })
  } catch (err) {
    pushToast({ title: t('common.actionFailed'), message: err.message, type: 'error' })
  } finally {
    validating.value = false
  }
}

async function handlePublish() {
  publishing.value = true
  try {
    await workflowApi.saveDraft(props.workflow.id, {
      name: meta.name,
      execution_priority: meta.execution_priority,
      stacking_mode: meta.stacking_mode,
      re_entry_policy: meta.re_entry_policy,
      cooldown_days: meta.cooldown_days,
      definition: buildDefinitionPayload(),
    })
    const res = await workflowApi.publishWorkflow(props.workflow.id)
    pushToast({
      title: t('workflow.studio.publishedTitle'),
      message: res.message || meta.name,
      type: 'success',
    })
    emit('updated')
  } catch (err) {
    pushToast({ title: t('common.saveFailed'), message: err.message, type: 'error' })
  } finally {
    publishing.value = false
  }
}

async function runSimulation() {
  simulating.value = true
  try {
    const res = await workflowApi.simulateWorkflow(props.workflow.id, {
      member_id: simForm.member_id || null,
      mock_event: {
        external_order_id: 'SIM-HD-2026',
        amount_vnd: Number(simForm.amount_vnd) || 0,
        items: [{ sku_code: 'CF-001', category: simForm.category, quantity: 1 }],
      },
      definition_override: buildDefinitionPayload(),
    })
    simResult.value = res.data || null
  } catch (err) {
    pushToast({ title: t('common.actionFailed'), message: err.message, type: 'error' })
  } finally {
    simulating.value = false
  }
}
</script>

<template>
  <div class="studio-shell">
    <!-- Top Studio Header -->
    <div class="studio-bar">
      <div class="studio-left">
        <VButton
          variant="tertiary"
          size="xs"
          :icon="ArrowLeft"
          :label="t('workflow.studio.backBtn')"
          @click="emit('back')"
        />
        <VInput v-model="meta.name" size="sm" class="studio-name-input" />
        <VStatus :tone="workflow.status === 'ACTIVE' ? 'success' : 'neutral'" size="xs" dot>
          v{{ workflow.current_version || 0 }} · {{ workflow.status }}
        </VStatus>
      </div>

      <div class="studio-actions">
        <VButton
          variant="tertiary"
          size="xs"
          :icon="ShieldCheck"
          :loading="validating"
          :label="t('workflow.studio.validateBtn')"
          @click="handleValidate()"
        />
        <VButton
          variant="secondary"
          size="xs"
          :icon="Play"
          :label="t('workflow.studio.simulateBtn')"
          @click="showSimModal = true"
        />
        <VButton
          variant="tertiary"
          size="xs"
          :icon="Save"
          :loading="saving"
          :label="t('workflow.studio.saveDraftBtn')"
          @click="handleSaveDraft()"
        />
        <VButton
          variant="primary"
          size="xs"
          :icon="Rocket"
          :loading="publishing"
          :label="t('workflow.studio.publishBtn')"
          @click="handlePublish()"
        />
      </div>
    </div>

    <!-- 3-Column Designer Body -->
    <div class="studio-body">
      <!-- Left Palette -->
      <aside class="palette-panel">
        <VInput
          v-model="paletteQuery"
          size="sm"
          :prefix-icon="Search"
          :placeholder="t('workflow.studio.searchBlock')"
        />
        <div v-for="cat in filteredCategories" :key="cat.key" class="palette-group">
          <div class="palette-cat">{{ t(cat.labelKey) }}</div>
          <button
            v-for="blk in cat.items"
            :key="blk.type"
            type="button"
            class="palette-item"
            draggable="true"
            @dragstart="onDragStartPalette($event, blk)"
            @click="addBlockToCanvas(blk)"
          >
            <span class="palette-dot" :class="`tone--${cat.tone}`" />
            <span>{{ t(blk.labelKey) }}</span>
          </button>
        </div>
      </aside>

      <!-- Center Interactive DAG Canvas -->
      <div
        class="canvas-stage"
        @dragover.prevent
        @drop="onCanvasDrop"
        @mousemove="onCanvasMouseMove"
        @mouseup="stopNodeDrag()"
        @click.self="selectedNodeId = null; pendingPort = null"
      >
        <div class="canvas-toolbar">
          <VButton variant="tertiary" size="xs" icon-only :icon="ZoomOut" @click="zoom = Math.max(0.6, zoom - 0.1)" />
          <span class="mono zoom-lbl">{{ Math.round(zoom * 100) }}%</span>
          <VButton variant="tertiary" size="xs" icon-only :icon="ZoomIn" @click="zoom = Math.min(1.4, zoom + 0.1)" />
          <VButton
            variant="tertiary"
            size="xs"
            :icon="LayoutGrid"
            :label="t('workflow.studio.autoLayoutBtn')"
            @click="runAutoLayout()"
          />
        </div>

        <div class="canvas-world" :style="{ transform: `scale(${zoom})` }">
          <svg class="edges-svg" width="1600" height="1200">
            <g v-for="edge in edges" :key="edge.id">
              <path
                :d="edgePath(edge)"
                fill="none"
                :stroke="
                  (simResult?.taken_edge_ids || []).includes(edge.id)
                    ? 'var(--emerald-600)'
                    : 'var(--slate-400)'
                "
                stroke-width="2.4"
                class="edge-line"
                @click="removeEdge(edge.id)"
              />
            </g>
          </svg>

          <div
            v-for="node in nodes"
            :key="node.id"
            class="dag-node"
            :class="{
              'is-selected': selectedNodeId === node.id,
              'is-sim-hit': (simResult?.visited_node_ids || []).includes(node.id),
              'is-err': validationIssues.some((i) => i.node_id === node.id),
            }"
            :style="{ left: `${(node.position?.x || 0) / 14}rem`, top: `${(node.position?.y || 0) / 14}rem` }"
            @mousedown.stop="startNodeDrag($event, node)"
            @click.stop="onNodeTargetClick(node.id)"
          >
            <div class="node-head">
              <span class="node-type">{{ t(getBlockSpec(node.type).labelKey) }}</span>
            </div>
            <div class="node-label">{{ node.label }}</div>

            <div v-if="getBlockSpec(node.type).ports.length > 0" class="node-ports">
              <button
                v-for="port in getBlockSpec(node.type).ports"
                :key="port.id"
                type="button"
                class="port-btn"
                :class="{ active: pendingPort?.nodeId === node.id && pendingPort?.handle === port.id }"
                @click.stop="onPortClick(node.id, port.id)"
              >
                {{ t(port.labelKey) }}
              </button>
            </div>
          </div>
        </div>
      </div>

      <!-- Right Inspector -->
      <WorkflowNodeInspector
        :node="selectedNode"
        :workflow-meta="meta"
        :rewards="rewards"
        @update-node="updateNode"
        @delete-node="deleteNode"
        @update-meta="Object.assign(meta, $event)"
      />
    </div>

    <!-- Dry-Run Simulator Modal -->
    <BaseModal
      :open="showSimModal"
      :title="t('workflow.sim.modalTitle')"
      width="36rem"
      @close="showSimModal = false"
    >
      <div class="form-stack">
        <div>
          <label class="field-label">{{ t('workflow.sim.memberLabel') }}</label>
          <VSelect v-model="simForm.member_id" :options="memberOptions" />
        </div>
        <div class="cond-row-2">
          <div>
            <label class="field-label">{{ t('workflow.sim.amountLabel') }}</label>
            <VInput v-model="simForm.amount_vnd" type="number" mono />
          </div>
          <div>
            <label class="field-label">{{ t('workflow.sim.categoryLabel') }}</label>
            <VInput v-model="simForm.category" mono />
          </div>
        </div>

        <div v-if="simResult" class="sim-result-box">
          <div class="sim-res-head">
            <CheckCircle2 :size="16" />
            <span>{{ t('workflow.sim.resultTitle') }}</span>
          </div>
          <div class="sim-metrics">
            <span>{{ t('workflow.sim.predPoints') }}: <strong>{{ simResult.predicted_effects?.points_delta || 0 }}</strong></span>
            <span>{{ t('workflow.sim.predVouchers') }}: <strong>{{ (simResult.predicted_effects?.vouchers_issued || []).length }}</strong></span>
          </div>
          <div v-for="(tr, idx) in simResult.step_traces || []" :key="idx" class="sim-trace-row">
            <span class="mono">#{{ idx + 1 }}</span>
            <span>{{ tr.label || tr.type }}</span>
            <VStatus tone="success" size="xs">{{ tr.status }}</VStatus>
          </div>
        </div>
      </div>

      <template #footer>
        <VButton variant="tertiary" size="sm" :label="t('common.close')" @click="showSimModal = false" />
        <VButton
          variant="primary"
          size="sm"
          :icon="Play"
          :loading="simulating"
          :label="t('workflow.sim.runBtn')"
          @click="runSimulation()"
        />
      </template>
    </BaseModal>
  </div>
</template>

<style scoped>
.studio-shell {
  display: flex;
  flex-direction: column;
  border: 0.1071rem solid var(--border-color);
  border-radius: var(--radius-xl);
  background: var(--bg-surface);
  overflow: hidden;
  min-height: 44rem;
}

.studio-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
  flex-wrap: wrap;
  padding: var(--space-3) var(--space-4);
  border-bottom: 0.1071rem solid var(--border-color);
  background: var(--bg-canvas);
}

.studio-left,
.studio-actions {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  flex-wrap: wrap;
}

.studio-name-input {
  width: 16rem;
}

.studio-body {
  display: flex;
  flex: 1;
  min-height: 38rem;
}

.palette-panel {
  width: 16.5rem;
  border-right: 0.1071rem solid var(--border-color);
  padding: var(--space-3);
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
  overflow-y: auto;
}

.palette-group {
  display: flex;
  flex-direction: column;
  gap: var(--space-1);
}

.palette-cat {
  font-size: var(--text-xs);
  font-weight: 800;
  color: var(--text-muted);
  text-transform: uppercase;
}

.palette-item {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  padding: var(--space-2);
  border-radius: var(--radius-sm);
  border: 0.0714rem solid var(--border-color);
  background: var(--bg-surface);
  color: var(--text-primary);
  font-size: var(--text-sm);
  font-weight: 600;
  cursor: grab;
  text-align: left;
}

.palette-item:hover {
  border-color: var(--primary-400);
  background: var(--primary-50);
}

.palette-dot {
  width: 0.6429rem;
  height: 0.6429rem;
  border-radius: var(--radius-full);
  flex-shrink: 0;
}

.canvas-stage {
  position: relative;
  flex: 1;
  overflow: auto;
  background: var(--bg-canvas);
}

.canvas-toolbar {
  position: sticky;
  top: var(--space-2);
  left: var(--space-2);
  z-index: 10;
  display: inline-flex;
  align-items: center;
  gap: var(--space-2);
  margin: var(--space-2);
  padding: var(--space-1) var(--space-2);
  border-radius: var(--radius-md);
  background: var(--bg-surface);
  border: 0.0714rem solid var(--border-color);
}

.zoom-lbl {
  font-size: var(--text-xs);
  font-weight: 700;
}

.canvas-world {
  position: relative;
  width: 114rem;
  height: 85rem;
  transform-origin: top left;
}

.edges-svg {
  position: absolute;
  inset: 0;
  pointer-events: none;
}

.edge-line {
  pointer-events: stroke;
  cursor: pointer;
}

.dag-node {
  position: absolute;
  width: 14.8571rem;
  padding: var(--space-3);
  border-radius: var(--radius-lg);
  background: var(--bg-surface);
  border: 0.1429rem solid var(--border-color);
  box-shadow: var(--shadow-sm);
  cursor: move;
  user-select: none;
}

.dag-node.is-selected {
  border-color: var(--primary-600);
  box-shadow: var(--shadow-focus-orange);
}

.dag-node.is-sim-hit {
  border-color: var(--emerald-600);
}

.dag-node.is-err {
  border-color: var(--rose-600);
}

.node-head {
  font-size: var(--text-xs);
  font-weight: 800;
  color: var(--text-muted);
  margin-bottom: var(--space-1);
}

.node-label {
  font-size: var(--text-sm);
  font-weight: 700;
  color: var(--text-primary);
}

.node-ports {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-1);
  margin-top: var(--space-2);
}

.port-btn {
  padding: 0.1429rem 0.4286rem;
  border-radius: var(--radius-full);
  border: 0.0714rem solid var(--border-strong);
  background: var(--bg-subtle);
  color: var(--text-secondary);
  font-size: var(--text-xs);
  font-weight: 700;
  cursor: pointer;
}

.port-btn.active {
  border-color: var(--primary-600);
  background: var(--primary-50);
  color: var(--primary-700);
}

.cond-row-2 {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: var(--space-3);
}

.sim-result-box {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
  padding: var(--space-3);
  border-radius: var(--radius-md);
  background: var(--emerald-25);
  border: 0.0714rem solid var(--emerald-300);
}

.sim-res-head {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  font-weight: 800;
  color: var(--emerald-800);
}

.sim-metrics {
  display: flex;
  gap: var(--space-4);
  font-size: var(--text-sm);
}

.sim-trace-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-2);
  font-size: var(--text-xs);
}

@media (max-width: 68rem) {
  .studio-body {
    flex-direction: column;
  }
  .palette-panel {
    width: 100%;
    border-right: none;
    border-bottom: 0.1071rem solid var(--border-color);
  }
}
</style>
