<script setup>
import { computed } from 'vue'
import { Plus, Trash2 } from 'lucide-vue-next'
import { VButton, VInput, VSelect, VStatus, VTextarea } from '@/components/ui'
import { useI18n } from '@/i18n'
import {
  CONDITION_FIELDS,
  CONDITION_OPERATORS,
  getBlockSpec,
} from '@/utils/workflowCatalog'

const props = defineProps({
  node: { type: Object, default: null },
  workflowMeta: { type: Object, required: true },
  rewards: { type: Array, default: () => [] },
})

const emit = defineEmits(['update-node', 'delete-node', 'update-meta'])
const { t } = useI18n()

const spec = computed(() => (props.node ? getBlockSpec(props.node.type) : null))

const fieldOptions = computed(() =>
  CONDITION_FIELDS.map((f) => ({ label: t(f.labelKey), value: f.value }))
)
const opOptions = computed(() =>
  CONDITION_OPERATORS.map((o) => ({ label: t(o.labelKey), value: o.value }))
)
const logicOpOptions = computed(() => [
  { label: t('workflow.inspector.opAnd'), value: 'AND' },
  { label: t('workflow.inspector.opOr'), value: 'OR' },
])
const creditModeOptions = computed(() => [
  { label: t('workflow.inspector.modeFormula'), value: 'FORMULA' },
  { label: t('workflow.inspector.modeFixed'), value: 'FIXED' },
])
const tierOptions = computed(() => [
  { label: t('constants.tiers.GOLD'), value: 'GOLD' },
  { label: t('constants.tiers.DIAMOND'), value: 'DIAMOND' },
])
const stackingOptions = computed(() => [
  { label: t('workflow.meta.stackable'), value: 'STACKABLE' },
  { label: t('workflow.meta.exclusive'), value: 'EXCLUSIVE_GROUP' },
])
const reentryOptions = computed(() => [
  { label: t('workflow.meta.allowAlways'), value: 'ALLOW_ALWAYS' },
  { label: t('workflow.meta.oncePerMember'), value: 'ONCE_PER_MEMBER' },
  { label: t('workflow.meta.cooldownDays'), value: 'COOLDOWN_DAYS' },
])
const rewardOptions = computed(() => [
  { label: t('workflow.inspector.autoFirstReward'), value: '' },
  ...props.rewards.map((r) => ({ label: `${r.name} (${r.code})`, value: r.code })),
])

const conditionGroup = computed(() => {
  const cg = props.node?.config?.condition_group
  if (cg && Array.isArray(cg.rules)) return cg
  return { op: 'AND', rules: [{ field: 'order.amount_vnd', operator: 'GTE', value: 100000 }] }
})

function patchConfig(patch) {
  if (!props.node) return
  emit('update-node', {
    ...props.node,
    config: { ...(props.node.config || {}), ...patch },
  })
}

function updateLabel(label) {
  if (!props.node) return
  emit('update-node', { ...props.node, label })
}

function updateGroupOp(op) {
  patchConfig({ condition_group: { ...conditionGroup.value, op } })
}

function updateRule(idx, key, val) {
  const nextRules = conditionGroup.value.rules.map((r, i) =>
    i === idx ? { ...r, [key]: val } : r
  )
  patchConfig({ condition_group: { ...conditionGroup.value, rules: nextRules } })
}

function addRule() {
  const nextRules = [
    ...conditionGroup.value.rules,
    { field: 'order.amount_vnd', operator: 'GTE', value: 100000 },
  ]
  patchConfig({ condition_group: { ...conditionGroup.value, rules: nextRules } })
}

function removeRule(idx) {
  const nextRules = conditionGroup.value.rules.filter((_, i) => i !== idx)
  patchConfig({ condition_group: { ...conditionGroup.value, rules: nextRules } })
}

function appendVariable(token) {
  const curr = String(props.node?.config?.message_template || '')
  patchConfig({ message_template: `${curr}${curr ? ' ' : ''}${token}` })
}
</script>

<template>
  <aside class="inspector-panel">
    <template v-if="node">
      <div class="insp-head">
        <VStatus tone="violet" size="xs">{{ t(spec.labelKey) }}</VStatus>
        <VButton
          v-if="!String(node.type || '').startsWith('trigger.')"
          variant="danger"
          size="xs"
          icon-only
          :icon="Trash2"
          :aria-label="t('workflow.inspector.deleteBlock')"
          @click="emit('delete-node', node.id)"
        />
      </div>

      <div class="insp-body">
        <div>
          <label class="field-label">{{ t('workflow.inspector.blockLabel') }}</label>
          <VInput :model-value="node.label" @update:model-value="updateLabel" />
        </div>

        <!-- Condition Builder -->
        <div v-if="node.type === 'control.if_else'" class="cond-box">
          <div class="cond-head">
            <span class="field-label">{{ t('workflow.inspector.matchLogic') }}</span>
            <VSelect
              size="sm"
              :model-value="conditionGroup.op || 'AND'"
              :options="logicOpOptions"
              @update:model-value="updateGroupOp"
            />
          </div>

          <div
            v-for="(rule, idx) in conditionGroup.rules"
            :key="idx"
            class="cond-rule-card"
          >
            <VSelect
              size="sm"
              :model-value="rule.field"
              :options="fieldOptions"
              @update:model-value="updateRule(idx, 'field', $event)"
            />
            <div class="cond-row-2">
              <VSelect
                size="sm"
                :model-value="rule.operator"
                :options="opOptions"
                @update:model-value="updateRule(idx, 'operator', $event)"
              />
              <VInput
                size="sm"
                :model-value="String(rule.value ?? '')"
                @update:model-value="updateRule(idx, 'value', isNaN(Number($event)) ? $event : Number($event))"
              />
            </div>
            <button
              v-if="conditionGroup.rules.length > 1"
              type="button"
              class="rule-del-btn"
              @click="removeRule(idx)"
            >
              {{ t('common.delete') }}
            </button>
          </div>

          <VButton
            variant="tertiary"
            size="xs"
            :icon="Plus"
            :label="t('workflow.inspector.addCondition')"
            @click="addRule()"
          />
        </div>

        <!-- Credit Points -->
        <div v-else-if="node.type === 'action.credit_points'" class="form-stack">
          <div>
            <label class="field-label">{{ t('workflow.inspector.creditMode') }}</label>
            <VSelect
              :model-value="node.config?.mode || 'FORMULA'"
              :options="creditModeOptions"
              @update:model-value="patchConfig({ mode: $event })"
            />
          </div>
          <template v-if="(node.config?.mode || 'FORMULA') === 'FORMULA'">
            <div>
              <label class="field-label">{{ t('workflow.inspector.vndPerPoint') }}</label>
              <VInput
                type="number"
                mono
                :model-value="String(node.config?.vnd_per_point ?? 10000)"
                @update:model-value="patchConfig({ vnd_per_point: Number($event) || 10000 })"
              />
            </div>
            <div>
              <label class="field-label">{{ t('workflow.inspector.multiplier') }}</label>
              <VInput
                type="number"
                mono
                :model-value="String(node.config?.multiplier ?? 1)"
                @update:model-value="patchConfig({ multiplier: Number($event) || 1 })"
              />
            </div>
          </template>
          <div v-else>
            <label class="field-label">{{ t('workflow.inspector.fixedPoints') }}</label>
            <VInput
              type="number"
              mono
              :model-value="String(node.config?.points ?? 50)"
              @update:model-value="patchConfig({ points: Number($event) || 1 })"
            />
          </div>
          <div>
            <label class="field-label">{{ t('workflow.inspector.maxCap') }}</label>
            <VInput
              type="number"
              mono
              :model-value="String(node.config?.max_points_cap ?? 500)"
              @update:model-value="patchConfig({ max_points_cap: Number($event) || 500 })"
            />
          </div>
        </div>

        <!-- Issue Voucher -->
        <div v-else-if="node.type === 'action.issue_voucher'" class="form-stack">
          <div>
            <label class="field-label">{{ t('workflow.inspector.rewardSelect') }}</label>
            <VSelect
              :model-value="node.config?.reward_code || ''"
              :options="rewardOptions"
              @update:model-value="patchConfig({ reward_code: $event })"
            />
          </div>
          <div>
            <label class="field-label">{{ t('workflow.inspector.ttlDays') }}</label>
            <VInput
              type="number"
              mono
              :model-value="String(node.config?.ttl_days ?? 7)"
              @update:model-value="patchConfig({ ttl_days: Number($event) || 7 })"
            />
          </div>
        </div>

        <!-- Upgrade Tier -->
        <div v-else-if="node.type === 'action.upgrade_tier'">
          <label class="field-label">{{ t('workflow.inspector.targetTier') }}</label>
          <VSelect
            :model-value="node.config?.target_tier || 'GOLD'"
            :options="tierOptions"
            @update:model-value="patchConfig({ target_tier: $event })"
          />
        </div>

        <!-- Send Notification -->
        <div v-else-if="node.type === 'action.send_notification'" class="form-stack">
          <div>
            <label class="field-label">{{ t('workflow.inspector.messageTemplate') }}</label>
            <VTextarea
              :rows="3"
              :model-value="node.config?.message_template || ''"
              @update:model-value="patchConfig({ message_template: $event })"
            />
          </div>
          <div class="var-chips">
            <button type="button" class="var-chip" @click="appendVariable('{{member.full_name}}')">
              + {{ t('workflow.inspector.varName') }}
            </button>
            <button type="button" class="var-chip" @click="appendVariable('{{steps.last_points}}')">
              + {{ t('workflow.inspector.varPoints') }}
            </button>
            <button
              type="button"
              class="var-chip"
              @click="appendVariable('{{steps.last_voucher_code}}')"
            >
              + {{ t('workflow.inspector.varVoucher') }}
            </button>
          </div>
        </div>

        <!-- Delay Duration -->
        <div v-else-if="node.type === 'delay.duration' || node.type === 'delay.wait_until'">
          <label class="field-label">{{ t('workflow.inspector.delaySeconds') }}</label>
          <VInput
            type="number"
            mono
            :model-value="String(node.config?.duration_seconds ?? 3600)"
            @update:model-value="patchConfig({ duration_seconds: Number($event) || 60 })"
          />
        </div>

        <!-- Outbound Webhook -->
        <div v-else-if="node.type === 'action.outbound_webhook'">
          <label class="field-label">{{ t('workflow.inspector.webhookUrl') }}</label>
          <VInput
            mono
            :model-value="node.config?.url || ''"
            placeholder="https://hooks.example.com/loyalty"
            @update:model-value="patchConfig({ url: $event })"
          />
        </div>
      </div>
    </template>

    <!-- Workflow Governance Meta when no node selected -->
    <div v-else class="insp-body">
      <div class="insp-section-title">{{ t('workflow.meta.settingsTitle') }}</div>
      <div>
        <label class="field-label">{{ t('workflow.meta.priorityLabel') }}</label>
        <VInput
          type="number"
          mono
          :model-value="String(workflowMeta.execution_priority ?? 50)"
          @update:model-value="emit('update-meta', { execution_priority: Number($event) || 50 })"
        />
      </div>
      <div>
        <label class="field-label">{{ t('workflow.meta.stackingLabel') }}</label>
        <VSelect
          :model-value="workflowMeta.stacking_mode || 'STACKABLE'"
          :options="stackingOptions"
          @update:model-value="emit('update-meta', { stacking_mode: $event })"
        />
      </div>
      <div>
        <label class="field-label">{{ t('workflow.meta.reentryLabel') }}</label>
        <VSelect
          :model-value="workflowMeta.re_entry_policy || 'ALLOW_ALWAYS'"
          :options="reentryOptions"
          @update:model-value="emit('update-meta', { re_entry_policy: $event })"
        />
      </div>
      <div v-if="workflowMeta.re_entry_policy === 'COOLDOWN_DAYS'">
        <label class="field-label">{{ t('workflow.meta.cooldownLabel') }}</label>
        <VInput
          type="number"
          mono
          :model-value="String(workflowMeta.cooldown_days ?? 30)"
          @update:model-value="emit('update-meta', { cooldown_days: Number($event) || 0 })"
        />
      </div>
    </div>
  </aside>
</template>

<style scoped>
.inspector-panel {
  width: 21.4286rem;
  background: var(--bg-surface);
  border-left: 0.1071rem solid var(--border-color);
  padding: var(--space-4);
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
  overflow-y: auto;
}

.insp-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-2);
  padding-bottom: var(--space-2);
  border-bottom: 0.0714rem solid var(--border-subtle);
}

.insp-body {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
}

.insp-section-title {
  font-size: var(--text-md);
  font-weight: 800;
  color: var(--text-primary);
}

.cond-box {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}

.cond-head {
  display: flex;
  flex-direction: column;
  gap: var(--space-1);
}

.cond-rule-card {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
  padding: var(--space-2);
  border-radius: var(--radius-md);
  background: var(--bg-canvas);
  border: 0.0714rem solid var(--border-color);
}

.cond-row-2 {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: var(--space-2);
}

.rule-del-btn {
  align-self: flex-end;
  border: none;
  background: transparent;
  color: var(--rose-600);
  font-size: var(--text-xs);
  font-weight: 700;
  cursor: pointer;
}

.var-chips {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-1);
}

.var-chip {
  padding: 0.2143rem 0.5rem;
  border-radius: var(--radius-full);
  border: 0.0714rem solid var(--primary-border);
  background: var(--primary-50);
  color: var(--primary-700);
  font-size: var(--text-xs);
  font-weight: 700;
  cursor: pointer;
}

@media (max-width: 68rem) {
  .inspector-panel {
    width: 100%;
    border-left: none;
    border-top: 0.1071rem solid var(--border-color);
  }
}
</style>
