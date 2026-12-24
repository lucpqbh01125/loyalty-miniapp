<script setup>
import { computed, reactive, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { Building2, Clock, Palette, Send, ShieldCheck, Sparkles, Store } from 'lucide-vue-next'
import BaseModal from '@/components/base/BaseModal.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import { CCard, VButton, VInput, VSelect, VStatus, VTextarea } from '@/components/ui'
import { PRESET_THEMES, ROLES, SAAS_PLANS, getPlanLabel } from '@/constants'
import { useI18n } from '@/i18n'
import { isNativeZaloMiniAppMode } from '@/services/zalo.bridge'
import { DEFAULT_WHITELABEL_THEME } from '@/styles/themeTokens'
import {
  latestPendingEnterpriseRequest,
  normalizeEnterpriseCode,
  queuePlatformProvisionFromRequest,
  submitEnterpriseRequest,
} from '@/stores/enterpriseRequest.store'
import { pushToast } from '@/stores/toast.store'
import { workspaceStore } from '@/stores/workspace.store'

defineProps({
  mode: {
    type: String,
    default: 'portal',
  },
})

const router = useRouter()
const { t } = useI18n()
const nativeZalo = computed(() => isNativeZaloMiniAppMode())

const showRequestModal = ref(false)
const codeTouched = ref(false)

const form = reactive({
  name: '',
  code: '',
  saas_plan: 'BUSINESS',
  contact_email: '',
  primary_color: PRESET_THEMES[3]?.primary_color || DEFAULT_WHITELABEL_THEME.primary_color,
  tagline: '',
  contract_note: '',
})

const saasPlanOptions = computed(() =>
  SAAS_PLANS.map((plan) => ({
    label: plan.label,
    sub: plan.summary,
    value: plan.code,
  }))
)

const roadmapSteps = computed(() => [
  {
    key: 'provision',
    icon: Building2,
    tone: 'fox',
    title: t('workspace.gate.step1Title'),
    desc: t('workspace.gate.step1Desc'),
  },
  {
    key: 'configure',
    icon: Palette,
    tone: 'info',
    title: t('workspace.gate.step2Title'),
    desc: t('workspace.gate.step2Desc'),
  },
  {
    key: 'operate',
    icon: Sparkles,
    tone: 'success',
    title: t('workspace.gate.step3Title'),
    desc: t('workspace.gate.step3Desc'),
  },
])

watch(
  () => form.name,
  (nextName) => {
    if (!codeTouched.value) {
      form.code = normalizeEnterpriseCode(nextName)
    }
  }
)

function openRequestModal(prefill = null) {
  const source = prefill || latestPendingEnterpriseRequest.value
  codeTouched.value = Boolean(source?.code)
  form.name = source?.name || ''
  form.code = source?.code || ''
  form.saas_plan = source?.saas_plan || 'BUSINESS'
  form.contact_email = source?.contact_email || ''
  form.primary_color =
    source?.primary_color ||
    PRESET_THEMES[3]?.primary_color ||
    DEFAULT_WHITELABEL_THEME.primary_color
  form.tagline = source?.tagline || t('workspace.newTenant.defaultTagline')
  form.contract_note = source?.contract_note || ''
  showRequestModal.value = true
}

function handleCodeInput(val) {
  codeTouched.value = true
  form.code = normalizeEnterpriseCode(val)
}

function handleSubmitRequest() {
  const cleanName = form.name.trim()
  const cleanCode = normalizeEnterpriseCode(form.code || cleanName)
  if (!cleanName || !cleanCode) {
    pushToast({
      title: t('common.missingInfo'),
      message: t('workspace.newTenant.missingMsg'),
      type: 'warning',
    })
    return
  }

  const created = submitEnterpriseRequest({
    name: cleanName,
    code: cleanCode,
    saas_plan: form.saas_plan,
    contact_email: form.contact_email,
    primary_color: form.primary_color,
    tagline: form.tagline || t('workspace.newTenant.defaultTagline'),
    contract_note: form.contract_note,
  })

  if (created) {
    showRequestModal.value = false
    pushToast({
      title: t('workspace.gate.reqSubmittedToastTitle'),
      message: t('workspace.gate.reqSubmittedToastMsg', {
        name: created.name,
        code: created.code,
      }),
      type: 'success',
    })
  }
}

function openPlatformToApprove(req) {
  queuePlatformProvisionFromRequest(req)
  workspaceStore.isSplitView = false
  workspaceStore.activeRole = ROLES.PLATFORM_ADMIN
  workspaceStore.platformSection = 'tenants'
  router.push('/platform')
}

function openPlatformDirectProvision() {
  queuePlatformProvisionFromRequest(null)
  workspaceStore.isSplitView = false
  workspaceStore.activeRole = ROLES.PLATFORM_ADMIN
  workspaceStore.platformSection = 'tenants'
  router.push('/platform')
}

function goToPortalSetup() {
  workspaceStore.isSplitView = false
  workspaceStore.activeRole = ROLES.MERCHANT_ADMIN
  workspaceStore.portalSection = 'overview'
  router.push('/portal')
}
</script>

<template>
  <!-- Mode 1: Merchant Admin Portal (/portal) -->
  <div v-if="mode === 'portal'" class="page-stack">
    <PageHeader
      :title="t('workspace.gate.portalPageTitle')"
      :subtitle="t('workspace.gate.portalPageSubtitle')"
    >
      <template #badge>
        <VStatus tone="warning" size="sm" dot>
          {{ t('workspace.gate.unassignedBadge') }}
        </VStatus>
      </template>
    </PageHeader>

    <CCard :title="t('workspace.gate.cardTitle')" :icon="Building2" tone="fox">
      <div class="gate-stack">
        <div class="gate-hero">
          <span class="gate-medallion">
            <Building2 :size="24" />
          </span>
          <div class="gate-hero-copy">
            <h2 class="gate-title">{{ t('workspace.gate.title') }}</h2>
            <p class="gate-desc">{{ t('workspace.gate.description') }}</p>
          </div>
        </div>

        <!-- Pending Request Notification Banner -->
        <div v-if="latestPendingEnterpriseRequest" class="pending-card" role="status">
          <div class="pending-head">
            <div class="pending-ident">
              <span
                class="pending-swatch"
                :style="{
                  background:
                    latestPendingEnterpriseRequest.primary_color || 'var(--primary-600)',
                }"
              />
              <div>
                <div class="pending-title">
                  {{
                    t('workspace.gate.pendingTitle', {
                      name: latestPendingEnterpriseRequest.name,
                      code: latestPendingEnterpriseRequest.code,
                    })
                  }}
                </div>
                <div class="pending-meta">
                  <span class="pending-chip">
                    <Clock :size="12" />
                    {{
                      t('workspace.gate.pendingMetaPlan', {
                        plan: getPlanLabel(latestPendingEnterpriseRequest.saas_plan),
                      })
                    }}
                  </span>
                  <span v-if="latestPendingEnterpriseRequest.contact_email" class="pending-chip">
                    {{
                      t('workspace.gate.pendingMetaContact', {
                        contact: latestPendingEnterpriseRequest.contact_email,
                      })
                    }}
                  </span>
                </div>
              </div>
            </div>
            <VStatus tone="orange" size="xs" dot>
              {{ t('workspace.gate.pendingStatusBadge') }}
            </VStatus>
          </div>

          <p v-if="latestPendingEnterpriseRequest.contract_note" class="pending-note">
            {{ latestPendingEnterpriseRequest.contract_note }}
          </p>
          <p class="pending-hint">{{ t('workspace.gate.pendingHint') }}</p>

          <div class="gate-actions">
            <VButton
              v-if="workspaceStore.demoMode"
              variant="primary"
              size="sm"
              :icon="ShieldCheck"
              :label="t('workspace.gate.approveInPlatformBtn')"
              @click="openPlatformToApprove(latestPendingEnterpriseRequest)"
            />
            <VButton
              variant="tertiary"
              size="sm"
              :icon="Send"
              :label="t('workspace.gate.submitAnotherBtn')"
              @click="openRequestModal(latestPendingEnterpriseRequest)"
            />
          </div>
        </div>

        <!-- 3-Step Setup Roadmap -->
        <div class="gate-steps-grid">
          <div v-for="step in roadmapSteps" :key="step.key" class="gate-step-card">
            <span class="gate-step-ico" :class="`tone--${step.tone}`">
              <component :is="step.icon" :size="18" />
            </span>
            <div class="gate-step-title">{{ step.title }}</div>
            <p class="gate-step-desc">{{ step.desc }}</p>
          </div>
        </div>

        <!-- Primary Action Bar -->
        <div v-if="!latestPendingEnterpriseRequest" class="gate-actions">
          <VButton
            variant="primary"
            size="md"
            :icon="Send"
            :label="t('workspace.gate.requestBtn')"
            @click="openRequestModal()"
          />
          <VButton
            v-if="workspaceStore.demoMode"
            variant="secondary"
            size="md"
            :icon="ShieldCheck"
            :label="t('workspace.gate.directPlatformBtn')"
            @click="openPlatformDirectProvision()"
          />
        </div>
      </div>
    </CCard>

    <!-- Request Enterprise Provisioning Modal -->
    <BaseModal
      :open="showRequestModal"
      :title="t('workspace.gate.modalTitle')"
      width="36rem"
      @close="showRequestModal = false"
    >
      <div class="form-stack">
        <div class="form-grid-2">
          <div>
            <label class="field-label">{{ t('workspace.gate.reqNameLabel') }}</label>
            <VInput
              v-model="form.name"
              :placeholder="t('workspace.gate.reqNamePlaceholder')"
            />
          </div>
          <div>
            <label class="field-label">{{ t('workspace.gate.reqCodeLabel') }}</label>
            <VInput
              :model-value="form.code"
              mono
              :placeholder="t('workspace.gate.reqCodePlaceholder')"
              @update:model-value="handleCodeInput"
            />
          </div>
        </div>

        <div class="form-grid-2">
          <div>
            <label class="field-label">{{ t('workspace.gate.reqPlanLabel') }}</label>
            <VSelect v-model="form.saas_plan" :options="saasPlanOptions" />
          </div>
          <div>
            <label class="field-label">{{ t('workspace.gate.reqContactLabel') }}</label>
            <VInput
              v-model="form.contact_email"
              :placeholder="t('workspace.gate.reqContactPlaceholder')"
            />
          </div>
        </div>

        <div>
          <label class="field-label">{{ t('workspace.newTenant.colorLabel') }}</label>
          <div class="color-row">
            <input v-model="form.primary_color" type="color" class="color-picker" />
            <div class="preset-dots">
              <button
                v-for="preset in PRESET_THEMES"
                :key="preset.name"
                type="button"
                class="preset-dot"
                :style="{ background: preset.primary_color }"
                :title="preset.name"
                @click="form.primary_color = preset.primary_color"
              />
            </div>
          </div>
        </div>

        <div>
          <label class="field-label">{{ t('workspace.newTenant.taglineLabel') }}</label>
          <VInput
            v-model="form.tagline"
            :placeholder="t('workspace.newTenant.defaultTagline')"
          />
        </div>

        <div>
          <label class="field-label">{{ t('workspace.gate.reqNoteLabel') }}</label>
          <VTextarea
            v-model="form.contract_note"
            :rows="2"
            :placeholder="t('workspace.gate.reqNotePlaceholder')"
          />
        </div>
      </div>

      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="showRequestModal = false"
        />
        <VButton
          variant="primary"
          size="sm"
          :icon="Send"
          :label="t('workspace.gate.submitReqBtn')"
          @click="handleSubmitRequest()"
        />
      </template>
    </BaseModal>
  </div>

  <!-- Mode 2: Staff Mini POS (/pos) -->
  <div v-else-if="mode === 'pos'" class="page-stack">
    <PageHeader :title="t('workspace.gate.posPageTitle')">
      <template #badge>
        <VStatus tone="warning" size="sm" dot>
          {{ t('workspace.gate.unassignedBadge') }}
        </VStatus>
      </template>
    </PageHeader>

    <CCard :title="t('workspace.gate.posCardTitle')" :icon="Store" tone="warning">
      <div class="gate-stack">
        <div class="gate-hero">
          <span class="gate-medallion gate-medallion--warn">
            <Store :size="24" />
          </span>
          <div class="gate-hero-copy">
            <h2 class="gate-title">{{ t('workspace.gate.posCardTitle') }}</h2>
            <p class="gate-desc">{{ t('workspace.gate.posDescription') }}</p>
          </div>
        </div>

        <div class="gate-actions">
          <VButton
            variant="primary"
            size="md"
            :icon="Building2"
            :label="t('workspace.gate.goPortalSetupBtn')"
            @click="goToPortalSetup()"
          />
          <VButton
            v-if="workspaceStore.demoMode"
            variant="secondary"
            size="md"
            :icon="ShieldCheck"
            :label="t('workspace.gate.directPlatformBtn')"
            @click="openPlatformDirectProvision()"
          />
        </div>
      </div>
    </CCard>
  </div>

  <!-- Mode 3: Customer Mini App (/app) -->
  <div v-else class="app-gate-card" role="status">
    <span class="gate-medallion">
      <Building2 :size="22" />
    </span>
    <VStatus tone="warning" size="xs" dot>
      {{ t('workspace.gate.unassignedBadge') }}
    </VStatus>
    <h2 class="app-gate-title">{{ t('workspace.gate.appTitle') }}</h2>
    <p class="app-gate-desc">{{ t('workspace.gate.appDescription') }}</p>
    <VButton
      v-if="!nativeZalo"
      variant="primary"
      size="sm"
      :icon="Building2"
      :label="t('workspace.gate.goPortalSetupBtn')"
      @click="goToPortalSetup()"
    />
  </div>
</template>

<style scoped>
.gate-stack {
  display: flex;
  flex-direction: column;
  gap: var(--space-5);
}

.gate-hero {
  display: flex;
  align-items: flex-start;
  gap: var(--space-4);
}

.gate-medallion {
  width: 3.4286rem;
  height: 3.4286rem;
  border-radius: var(--radius-lg);
  background: var(--primary-50);
  border: 0.1429rem solid var(--primary-border);
  color: var(--primary-600);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.gate-medallion--warn {
  background: var(--amber-50);
  border-color: var(--amber-border);
  color: var(--amber-700);
}

.gate-hero-copy {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
  min-width: 0;
}

.gate-title {
  margin: 0;
  font-size: var(--text-lg);
  font-weight: 800;
  color: var(--text-primary);
  line-height: 1.3;
}

.gate-desc {
  margin: 0;
  font-size: var(--text-base);
  color: var(--text-secondary);
  line-height: 1.6;
  max-width: 52rem;
}

.pending-card {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
  padding: var(--space-4);
  border-radius: var(--radius-lg);
  background: var(--primary-50);
  border: 0.1429rem solid var(--primary-border);
}

.pending-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: var(--space-3);
  flex-wrap: wrap;
}

.pending-ident {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  min-width: 0;
}

.pending-swatch {
  width: 1rem;
  height: 1rem;
  border-radius: var(--radius-full);
  flex-shrink: 0;
}

.pending-title {
  font-size: var(--text-md);
  font-weight: 800;
  color: var(--text-primary);
}

.pending-meta {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-3);
  margin-top: var(--space-1);
}

.pending-chip {
  display: inline-flex;
  align-items: center;
  gap: var(--space-1);
  font-size: var(--text-sm);
  font-weight: 600;
  color: var(--text-secondary);
}

.pending-note {
  margin: 0;
  padding: var(--space-2) var(--space-3);
  border-radius: var(--radius-sm);
  background: var(--bg-surface);
  border: 0.0714rem solid var(--border-color);
  font-size: var(--text-sm);
  color: var(--text-primary);
  line-height: 1.5;
}

.pending-hint {
  margin: 0;
  font-size: var(--text-sm);
  color: var(--text-secondary);
  line-height: 1.5;
}

.gate-steps-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: var(--space-4);
}

.gate-step-card {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
  padding: var(--space-4);
  border-radius: var(--radius-lg);
  background: var(--bg-canvas);
  border: 0.1071rem solid var(--border-color);
}

.gate-step-ico {
  width: 2.5714rem;
  height: 2.5714rem;
  border-radius: var(--radius-md);
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.gate-step-title {
  font-size: var(--text-base);
  font-weight: 800;
  color: var(--text-primary);
}

.gate-step-desc {
  margin: 0;
  font-size: var(--text-sm);
  color: var(--text-secondary);
  line-height: 1.5;
}

.gate-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-3);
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
  border-radius: var(--radius-sm);
  cursor: pointer;
}

.preset-dots {
  display: flex;
  gap: 0.5714rem;
}

.preset-dot {
  width: 1.7143rem;
  height: 1.7143rem;
  border-radius: var(--radius-full);
  border: 0.1429rem solid var(--color-white);
  box-shadow: 0 0 0 0.0714rem var(--border-strong);
  cursor: pointer;
}

.app-gate-card {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  gap: var(--space-3);
  padding: var(--space-6) var(--space-4);
  border-radius: var(--radius-xl);
  background: var(--bg-surface);
  border: 0.1071rem dashed var(--border-strong);
}

.app-gate-title {
  margin: 0;
  font-size: var(--m-font-title);
  font-weight: 800;
  color: var(--text-primary);
  line-height: 1.3;
}

.app-gate-desc {
  margin: 0;
  font-size: var(--m-font-body);
  color: var(--text-secondary);
  line-height: 1.5;
}

@media (max-width: 56rem) {
  .gate-steps-grid {
    grid-template-columns: 1fr;
  }
}

@media (max-width: 36rem) {
  .gate-hero {
    flex-direction: column;
  }
}
</style>
