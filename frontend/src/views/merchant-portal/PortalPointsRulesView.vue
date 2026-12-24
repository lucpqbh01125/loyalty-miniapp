<script setup>
import { computed, reactive, ref, watch } from 'vue'
import {
  ArrowRight,
  Download,
  PlusCircle,
  Scale,
  Search,
  SlidersHorizontal,
  Sparkles,
} from 'lucide-vue-next'
import BaseModal from '@/components/base/BaseModal.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import LedgerTable from '@/components/shared/LedgerTable.vue'
import { CCard, VButton, VInput, VSelect, VTextarea } from '@/components/ui'
import { portalApi } from '@/api'
import { getTierLabel } from '@/constants'
import { useI18n } from '@/i18n'
import { formatCurrency, formatNumber } from '@/composables/useFormat'
import { exportRowsToCsv } from '@/utils/exportCsv'
import { activeSampleMembers, bumpSyncTick, workspaceStore } from '@/stores/workspace.store'
import { pushNotification } from '@/stores/notification.store'
import { pushToast } from '@/stores/toast.store'

const { t } = useI18n()

const LEDGER_TYPE_OPTIONS = computed(() => [
  { label: t('portal.pointsRules.allTypes'), value: 'ALL' },
  { label: t('constants.ledgerTypes.EARN_BILL'), value: 'EARN_BILL' },
  { label: t('constants.ledgerTypes.WELCOME_BONUS'), value: 'WELCOME_BONUS' },
  { label: t('constants.ledgerTypes.MISSION_REWARD'), value: 'MISSION_REWARD' },
  { label: t('constants.ledgerTypes.REFERRAL_BONUS'), value: 'REFERRAL_BONUS' },
  { label: t('constants.ledgerTypes.REDEEM_LOCK'), value: 'REDEEM_LOCK' },
  { label: t('constants.ledgerTypes.REDEEM_COMMIT'), value: 'REDEEM_COMMIT' },
  { label: t('constants.ledgerTypes.REDEEM_RELEASE'), value: 'REDEEM_RELEASE' },
  { label: t('constants.ledgerTypes.REFUND_COMPENSATE'), value: 'REFUND_COMPENSATE' },
  { label: t('constants.ledgerTypes.MANUAL_ADJUST'), value: 'MANUAL_ADJUST' },
])

const ROUNDING_OPTIONS = computed(() => [
  { label: t('portal.pointsRules.roundingRound'), value: 'ROUND' },
  { label: t('portal.pointsRules.roundingFloor'), value: 'FLOOR' },
  { label: t('portal.pointsRules.roundingCeil'), value: 'CEIL' },
])

const SIM_TIER_OPTIONS = computed(() => [
  { label: t('constants.tiers.STANDARD'), value: 'STANDARD' },
  { label: t('constants.tiers.GOLD'), value: 'GOLD' },
  { label: t('constants.tiers.DIAMOND'), value: 'DIAMOND' },
])

const activeTab = ref('rules')
const ledgerEntries = ref([])
const loadingLedger = ref(false)
const ledgerError = ref('')
const ledgerQuery = ref('')
const ledgerType = ref('ALL')
const showAdjustModal = ref(false)
const adjustForm = reactive({
  member_id: '',
  points_delta: 100,
  reason: '',
})

function openAdjustModal() {
  adjustForm.reason = t('portal.pointsRules.defaultAdjustReason')
  showAdjustModal.value = true
}

const ruleForm = reactive({
  vnd_per_point: 10000,
  std_mult: 1.0,
  gold_mult: 1.5,
  diamond_mult: 2.0,
  rounding_mode: 'ROUND',
  max_points_per_bill: '',
  point_expiry_days: 365,
})
const savingRule = ref(false)

const simInput = reactive({
  amount_vnd: 350000,
  tier: 'GOLD',
  apply_active_campaigns: true,
})
const simResult = ref(null)

const hasLedgerFilter = computed(
  () => Boolean(ledgerQuery.value.trim()) || ledgerType.value !== 'ALL'
)

const filteredLedger = computed(() => {
  const q = ledgerQuery.value.trim().toLowerCase()
  return ledgerEntries.value.filter((entry) => {
    const matchType = ledgerType.value === 'ALL' || entry.entry_type === ledgerType.value
    const matchQ =
      !q ||
      (entry.ref_id || '').toLowerCase().includes(q) ||
      (entry.member_name || '').toLowerCase().includes(q) ||
      (entry.member_code || '').toLowerCase().includes(q) ||
      (entry.reason || '').toLowerCase().includes(q)
    return matchType && matchQ
  })
})

const ledgerSuggestions = computed(() => {
  const needle = ledgerQuery.value.trim().toLowerCase()
  if (!needle) return []
  const seen = new Set()
  const out = []
  for (const entry of ledgerEntries.value) {
    const matches =
      (entry.ref_id || '').toLowerCase().includes(needle) ||
      (entry.member_name || '').toLowerCase().includes(needle) ||
      (entry.member_code || '').toLowerCase().includes(needle) ||
      (entry.reason || '').toLowerCase().includes(needle)
    if (!matches) continue
    const key = entry.ref_id || entry.member_code || entry.id
    if (seen.has(key)) continue
    seen.add(key)
    out.push({
      key,
      label: entry.ref_id || entry.member_name,
      sub: `${entry.member_name || ''} · ${entry.reason || entry.entry_type}`,
      meta: `${entry.points_delta > 0 ? '+' : ''}${formatNumber(entry.points_delta)} ${t('common.pointsShort')}`,
      value: entry.ref_id || entry.member_name,
    })
    if (out.length >= 7) break
  }
  return out
})

const memberSelectOptions = computed(() =>
  activeSampleMembers.value.map((m) => ({
    label: m.full_name,
    sub: m.member_code,
    value: m.id,
  }))
)

function resetLedgerFilter() {
  ledgerQuery.value = ''
  ledgerType.value = 'ALL'
}

function exportLedgerCsv() {
  exportRowsToCsv(
    'primera-point-ledger.csv',
    [
      { label: t('portal.pointsRules.csvTime'), key: 'created_at' },
      { label: t('portal.pointsRules.csvMemberCode'), key: 'member_code' },
      { label: t('portal.pointsRules.csvMember'), key: 'member_name' },
      { label: t('portal.pointsRules.csvType'), key: 'entry_type' },
      { label: t('portal.pointsRules.csvRef'), key: 'ref_id' },
      { label: t('portal.pointsRules.csvDelta'), key: 'points_delta' },
      { label: t('portal.pointsRules.csvBalance'), key: 'balance_after' },
      { label: t('portal.pointsRules.csvReason'), key: 'reason' },
    ],
    filteredLedger.value
  )
  pushToast({
    title: t('portal.pointsRules.csvExportedTitle'),
    message: t('portal.pointsRules.csvExportedMsg', { count: filteredLedger.value.length }),
    type: 'info',
  })
}

async function loadLedger() {
  if (!workspaceStore.activeTenantId) return
  loadingLedger.value = true
  ledgerError.value = ''
  try {
    const res = await portalApi.getLedger({ per_page: 50 })
    ledgerEntries.value = Array.isArray(res.data) ? res.data : []
  } catch (err) {
    ledgerError.value = err.message || t('portal.pointsRules.loadLedgerFailed')
  } finally {
    loadingLedger.value = false
  }
}

async function submitAdjust() {
  try {
    await portalApi.adjustPoints({
      member_id: adjustForm.member_id,
      points_delta: Number(adjustForm.points_delta),
      reason: adjustForm.reason.trim(),
    })
    const delta = Number(adjustForm.points_delta)
    const formattedDelta = delta >= 0 ? `+${delta}` : String(delta)
    pushToast({
      title: t('notification.templates.pointsAdjustedTitle'),
      message: t('portal.pointsRules.adjustSuccessMsg', { points: formattedDelta }),
      type: 'points',
      pointsDelta: delta,
    })
    pushNotification({
      type: 'points_adjusted',
      category: 'transaction',
      tone: 'fox',
      titleKey: 'notification.templates.pointsAdjustedTitle',
      messageKey: 'notification.templates.pointsAdjustedMsg',
      params: {
        points: formattedDelta,
        reason: adjustForm.reason.trim(),
      },
      area: 'portal',
      section: 'points_rules',
      refCode: 'ADJUST',
      dedupKey: `pts:${adjustForm.reason.trim() || 'Ledger'}:${delta}`,
    })
    showAdjustModal.value = false
    await loadLedger()
    bumpSyncTick()
  } catch (err) {
    pushToast({
      title: t('portal.pointsRules.adjustFailedTitle'),
      message: err.message,
      type: 'error',
    })
  }
}

async function loadRules() {
  if (!workspaceStore.activeTenantId) return
  try {
    const res = await portalApi.getRules()
    const r = res.data?.active_rule
    if (r) {
      ruleForm.vnd_per_point = r.vnd_per_point
      ruleForm.std_mult = Number(r.tier_multipliers?.STANDARD ?? 1.0)
      ruleForm.gold_mult = Number(r.tier_multipliers?.GOLD ?? 1.5)
      ruleForm.diamond_mult = Number(r.tier_multipliers?.DIAMOND ?? 2.0)
      ruleForm.rounding_mode = r.rounding_mode || 'ROUND'
      ruleForm.max_points_per_bill = r.max_points_per_bill ?? ''
      ruleForm.point_expiry_days = r.point_expiry_days || 365
    }
    await runSimulation()
  } catch (err) {
    pushToast({
      title: t('portal.pointsRules.loadRulesFailed'),
      message: err.message,
      type: 'error',
    })
  }
}

async function saveRules() {
  savingRule.value = true
  try {
    await portalApi.updateRules({
      vnd_per_point: Number(ruleForm.vnd_per_point),
      tier_multipliers: {
        STANDARD: Number(ruleForm.std_mult),
        GOLD: Number(ruleForm.gold_mult),
        DIAMOND: Number(ruleForm.diamond_mult),
      },
      rounding_mode: ruleForm.rounding_mode,
      max_points_per_bill:
        ruleForm.max_points_per_bill === '' || ruleForm.max_points_per_bill === null
          ? null
          : Number(ruleForm.max_points_per_bill),
      point_expiry_days: Number(ruleForm.point_expiry_days),
    })
    pushToast({
      title: t('notification.templates.rulePublishedTitle'),
      message: t('portal.pointsRules.ruleSavedMsg'),
      type: 'success',
    })
    pushNotification({
      type: 'system_announcement',
      category: 'system',
      tone: 'info',
      titleKey: 'notification.templates.rulePublishedTitle',
      messageKey: 'notification.templates.rulePublishedMsg',
      area: 'portal',
      section: 'points_rules',
      refCode: 'RULE',
    })
    await loadRules()
    bumpSyncTick()
  } catch (err) {
    pushToast({ title: t('common.saveFailed'), message: err.message, type: 'error' })
  } finally {
    savingRule.value = false
  }
}

async function runSimulation() {
  if (!workspaceStore.activeTenantId) return
  try {
    const res = await portalApi.simulateRules({
      amount_vnd: Number(simInput.amount_vnd) || 0,
      tier: simInput.tier,
      apply_active_campaigns: simInput.apply_active_campaigns,
      override_vnd_per_point: Number(ruleForm.vnd_per_point) || 10000,
      override_tier_multipliers: {
        STANDARD: Number(ruleForm.std_mult),
        GOLD: Number(ruleForm.gold_mult),
        DIAMOND: Number(ruleForm.diamond_mult),
      },
      override_rounding_mode: ruleForm.rounding_mode,
      override_max_points_per_bill:
        ruleForm.max_points_per_bill === '' || ruleForm.max_points_per_bill === null
          ? null
          : Number(ruleForm.max_points_per_bill),
    })
    simResult.value = res.data || null
  } catch {
    simResult.value = null
  }
}

watch(
  [() => workspaceStore.activeTenantId, () => workspaceStore.syncTick],
  () => {
    loadLedger()
    loadRules()
    if (!adjustForm.member_id && activeSampleMembers.value[0]) {
      adjustForm.member_id = activeSampleMembers.value[0].id
    }
  },
  { immediate: true }
)

watch([ruleForm, simInput], runSimulation, { deep: true })
</script>

<template>
  <div class="page-stack">
    <PageHeader :title="t('portal.pointsRulesTitle')">
      <template #actions>
        <template v-if="activeTab === 'ledger'">
          <VButton
            variant="tertiary"
            size="sm"
            :icon="Download"
            :disabled="filteredLedger.length === 0"
            :label="t('common.exportCsv')"
            @click="exportLedgerCsv()"
          />
          <VButton
            variant="primary"
            size="sm"
            uppercase
            :icon="PlusCircle"
            :label="t('portal.adjustBtn')"
            @click="openAdjustModal()"
          />
        </template>
        <VButton
          v-else
          variant="primary"
          size="sm"
          uppercase
          :loading="savingRule"
          :label="t('portal.publishRuleBtn')"
          @click="saveRules()"
        />
      </template>
    </PageHeader>

    <div class="tab-bar-wrap">
      <VButton
        variant="select"
        size="sm"
        :icon="SlidersHorizontal"
        :active="activeTab === 'rules'"
        @click="activeTab = 'rules'"
      >
        {{ t('portal.pointsRules.tabRules') }}
      </VButton>
      <VButton
        variant="select"
        size="sm"
        :icon="Scale"
        :active="activeTab === 'ledger'"
        @click="activeTab = 'ledger'"
      >
        {{ t('portal.pointsRules.tabLedger', { count: ledgerEntries.length }) }}
      </VButton>
    </div>

    <!-- TAB 1: Point History -->
    <div v-if="activeTab === 'ledger'" class="page-stack">
      <CCard
        :title="t('portal.pointsRules.ledgerCardTitle')"
        :icon="Scale"
        tone="fox"
        padding="flush"
      >
        <template #toolbar>
          <div class="search-col">
            <VInput
              v-model="ledgerQuery"
              :prefix-icon="Search"
              clearable
              :suggestions="ledgerSuggestions"
              :placeholder="t('portal.ledgerSearch')"
            />
          </div>

          <div class="type-col">
            <VSelect v-model="ledgerType" :options="LEDGER_TYPE_OPTIONS" />
          </div>

          <VButton
            v-if="hasLedgerFilter"
            variant="ghost"
            size="sm"
            :label="t('common.resetFilter')"
            @click="resetLedgerFilter()"
          />

          <span class="fx-filter-count">
            {{ t('portal.pointsRules.entriesCount', { count: filteredLedger.length }) }}
          </span>
        </template>

        <LedgerTable
          :entries="filteredLedger"
          :loading="loadingLedger"
          :error="ledgerError"
          :page-size="10"
          @retry="loadLedger()"
        />
      </CCard>
    </div>

    <!-- TAB 2: Rule Engine & Simulator -->
    <div v-else class="page-stack">
      <CCard
        :title="t('portal.pointsRules.configCardTitle')"
        :icon="SlidersHorizontal"
        tone="violet"
      >
        <div class="status-banner info rule-summary-banner">
          <span>
            {{
              t('portal.pointsRules.activeRuleSummary', {
                vnd: formatCurrency(ruleForm.vnd_per_point),
                days: ruleForm.point_expiry_days,
              })
            }}
          </span>
        </div>

        <div class="form-grid-auto">
          <div>
            <label class="field-label">{{ t('portal.pointsRules.vndPerPointLabel') }}</label>
            <VInput v-model="ruleForm.vnd_per_point" type="number" :step="1000" mono />
          </div>
          <div>
            <label class="field-label">{{ t('portal.pointsRules.roundingLabel') }}</label>
            <VSelect v-model="ruleForm.rounding_mode" :options="ROUNDING_OPTIONS" />
          </div>
          <div>
            <label class="field-label">{{ t('portal.pointsRules.stdMultLabel') }}</label>
            <VInput v-model="ruleForm.std_mult" type="number" :step="0.1" mono />
          </div>
          <div>
            <label class="field-label">{{ t('portal.pointsRules.goldMultLabel') }}</label>
            <VInput v-model="ruleForm.gold_mult" type="number" :step="0.1" mono />
          </div>
          <div>
            <label class="field-label">{{ t('portal.pointsRules.diamondMultLabel') }}</label>
            <VInput v-model="ruleForm.diamond_mult" type="number" :step="0.1" mono />
          </div>
          <div>
            <label class="field-label">{{ t('portal.pointsRules.maxPointsLabel') }}</label>
            <VInput
              v-model="ruleForm.max_points_per_bill"
              type="number"
              mono
              :placeholder="t('portal.pointsRules.unlimitedPlaceholder')"
            />
          </div>
          <div>
            <label class="field-label">{{ t('portal.pointsRules.expiryDaysLabel') }}</label>
            <VInput v-model="ruleForm.point_expiry_days" type="number" mono />
          </div>
        </div>
      </CCard>

      <CCard :title="t('portal.pointsRules.simCardTitle')" :icon="Sparkles" tone="fox">
        <div class="sim-controls">
          <div>
            <label class="field-label">{{ t('portal.pointsRules.simAmountLabel') }}</label>
            <VInput v-model="simInput.amount_vnd" type="number" :step="10000" mono />
          </div>
          <div>
            <label class="field-label">{{ t('portal.pointsRules.simTierLabel') }}</label>
            <VSelect v-model="simInput.tier" :options="SIM_TIER_OPTIONS" />
          </div>
          <label class="sim-check">
            <input
              v-model="simInput.apply_active_campaigns"
              type="checkbox"
              class="switch-toggle"
            />
            <span>{{ t('portal.pointsRules.simApplyCampaigns') }}</span>
          </label>
        </div>

        <div v-if="simResult" class="pipeline-box">
          <div class="pipe-node">
            <div class="pipe-lbl">
              {{
                t('portal.pointsRules.pipeBase', {
                  amount: formatCurrency(simResult.net_amount_vnd),
                })
              }}
            </div>
            <div class="pipe-val mono">{{ simResult.base_points }}</div>
          </div>
          <div class="pipe-op mono">
            × {{ simResult.tier_multiplier }} <ArrowRight :size="14" />
          </div>
          <div class="pipe-node">
            <div class="pipe-lbl">
              {{ t('portal.pointsRules.pipeTier', { tier: getTierLabel(simResult.member_tier) }) }}
            </div>
            <div class="pipe-val mono">{{ simResult.after_tier }}</div>
          </div>
          <div class="pipe-op mono">
            × {{ simResult.campaign_multiplier }} <ArrowRight :size="14" />
          </div>
          <div class="pipe-node pipe-final">
            <div class="pipe-lbl">{{ t('portal.pointsRules.pipeFinal') }}</div>
            <div class="pipe-val mono">+{{ formatNumber(simResult.final_points) }}</div>
          </div>
        </div>
      </CCard>
    </div>

    <!-- Manual Point Adjust Modal -->
    <BaseModal
      :open="showAdjustModal"
      :title="t('portal.pointsRules.adjustModalTitle')"
      @close="showAdjustModal = false"
    >
      <div class="form-stack">
        <div>
          <label class="field-label">{{ t('common.member') }}</label>
          <VSelect v-model="adjustForm.member_id" :options="memberSelectOptions" searchable />
        </div>
        <div>
          <label class="field-label">{{ t('portal.pointsRules.adjustDeltaLabel') }}</label>
          <VInput v-model="adjustForm.points_delta" type="number" mono />
        </div>
        <div>
          <label class="field-label">{{ t('common.reason') }}</label>
          <VTextarea v-model="adjustForm.reason" :rows="2" />
        </div>
      </div>
      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="showAdjustModal = false"
        />
        <VButton
          variant="primary"
          size="sm"
          :label="t('portal.pointsRules.recordLedgerBtn')"
          @click="submitAdjust()"
        />
      </template>
    </BaseModal>
  </div>
</template>

<style scoped>
.tab-bar-wrap {
  display: flex;
  align-items: center;
  gap: 0.5714rem;
  flex-wrap: wrap;
}

.search-col {
  flex: 1;
  min-width: 15.7143rem;
  max-width: 24.2857rem;
}

.type-col {
  width: 15rem;
}

.rule-summary-banner {
  margin-bottom: 1rem;
  font-weight: 600;
}

.sim-controls {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(13.5714rem, 1fr));
  gap: 0.8571rem;
  align-items: end;
  margin-bottom: 1.1429rem;
}

.sim-check {
  display: inline-flex;
  align-items: center;
  gap: 0.5714rem;
  height: var(--control-height);
  font-size: 0.9286rem;
  font-weight: 600;
  color: var(--text-primary);
  cursor: pointer;
}

.pipeline-box {
  display: grid;
  grid-template-columns: 1fr auto 1fr auto 1fr;
  align-items: center;
  gap: 0.8571rem;
  background: var(--bg-canvas);
  border: 0.1429rem solid var(--border-subtle);
  border-radius: 1rem;
  padding: 1rem;
}

.pipe-node {
  background: var(--bg-surface);
  border: 0.1429rem solid var(--border-color);
  border-radius: 0.8571rem;
  padding: 0.9286rem 1rem;
  text-align: center;
}

.pipe-final {
  background: var(--primary-600);
  border: 0.2857rem solid var(--primary-500);
  color: var(--color-white);
  box-shadow: 0 0.2857rem 0 0 var(--primary-700);
}

.pipe-lbl {
  font-size: 0.75rem;
  font-weight: 700;
  letter-spacing: 0.04em;
  color: var(--text-muted);
}

.pipe-final .pipe-lbl {
  color: var(--glass-white-88);
}

.pipe-val {
  font-size: 1.7143rem;
  font-weight: 800;
  margin-top: 0.2857rem;
}

.pipe-op {
  display: inline-flex;
  align-items: center;
  gap: 0.2857rem;
  font-size: 0.8929rem;
  font-weight: 800;
  color: var(--primary-600);
}

@media (max-width: 51.25rem) {
  .pipeline-box {
    grid-template-columns: 1fr;
  }
  .pipe-op {
    justify-content: center;
  }
  .search-col,
  .type-col {
    width: 100%;
    max-width: 100%;
  }
}
</style>
