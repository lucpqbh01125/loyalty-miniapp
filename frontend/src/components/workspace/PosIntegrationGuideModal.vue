<script setup>
import { computed, reactive, ref, watch } from 'vue'
import {
  ArrowRight,
  BookOpen,
  Check,
  Code2,
  Copy,
  GitCompare,
  Play,
  Terminal,
} from 'lucide-vue-next'
import BaseModal from '@/components/base/BaseModal.vue'
import { VButton, VInput, VSelect, VStatus, VTextarea } from '@/components/ui'
import { platformApi } from '@/api'
import { POS_VENDORS, getPosVendorLabel } from '@/constants'
import { useI18n } from '@/i18n'
import { formatCurrency, formatNumber } from '@/composables/useFormat'
import {
  buildNormalizedPreview,
  buildVendorSamplePayload,
  getOpenApiEndpointsCatalog,
  getVendorAdminSetupKey,
  getVendorFieldMappings,
} from '@/utils/posIntegrationBlueprints'
import { pushToast } from '@/stores/toast.store'

const props = defineProps({
  open: { type: Boolean, default: false },
  connector: { type: Object, default: null },
  apiKey: { type: String, default: '' },
  allowLiveWebhookTest: { type: Boolean, default: false },
})

const emit = defineEmits(['close', 'simulated'])
const { t } = useI18n()

const activeTab = ref('steps')
const selectedVendor = ref('SAPO')
const copiedKey = ref('')
const testing = ref(false)
const testResult = ref(null)

const testForm = reactive({
  eventType: 'ORDER_PAID',
  phone: '0988777666',
  customerName: 'Nguyen Minh Anh',
  orderId: 'SAPO-2026-8801',
  amountVnd: 350000,
  rawJsonText: '',
})

const eventTypeOptions = computed(() => [
  { label: t('platform.guide.eventPaidOpt'), value: 'ORDER_PAID' },
  { label: t('platform.guide.eventRefundOpt'), value: 'ORDER_REFUNDED' },
])

const vendorOptions = computed(() => POS_VENDORS.map((v) => ({ label: v.label, value: v.code })))

const originUrl = computed(() => {
  if (typeof window !== 'undefined' && window.location?.origin) {
    return window.location.origin
  }
  return 'http://localhost:5173'
})

const effectiveCode = computed(
  () => props.connector?.connector_code || `TENANT-${selectedVendor.value}-01`
)

const displayApiKey = computed(() => props.apiKey || 'YOUR_TENANT_API_KEY')

const webhookUrl = computed(
  () =>
    `${originUrl.value}/api/open/v1/webhooks/${selectedVendor.value}/${effectiveCode.value}?api_key=${displayApiKey.value}`
)

const samplePayloadObj = computed(() =>
  buildVendorSamplePayload(selectedVendor.value, {
    eventType: testForm.eventType,
    orderId: testForm.orderId || `${selectedVendor.value}-8801`,
    amountVnd: Number(testForm.amountVnd) || 350000,
    phone: testForm.phone || '0988777666',
    customerName: testForm.customerName || 'Nguyen Minh Anh',
  })
)

const normalizedPreviewObj = computed(() =>
  buildNormalizedPreview(selectedVendor.value, {
    eventType: testForm.eventType,
    orderId: testForm.orderId || `${selectedVendor.value}-8801`,
    amountVnd: Number(testForm.amountVnd) || 350000,
    phone: testForm.phone || '0988777666',
    customerName: testForm.customerName || 'Nguyen Minh Anh',
  })
)

const fieldMappings = computed(() => getVendorFieldMappings(selectedVendor.value))

const endpointsCatalog = computed(() =>
  getOpenApiEndpointsCatalog({
    origin: originUrl.value,
    apiKey: displayApiKey.value,
    vendor: selectedVendor.value,
    connectorCode: effectiveCode.value,
  })
)

function regenerateRawJson() {
  testForm.rawJsonText = JSON.stringify(samplePayloadObj.value, null, 2)
}

watch(
  () => [props.open, props.connector],
  ([isOpen, conn]) => {
    if (!isOpen) return
    activeTab.value = 'steps'
    testResult.value = null
    selectedVendor.value = conn?.vendor || 'SAPO'
    const rand = Math.floor(1000 + Math.random() * 9000)
    testForm.orderId = `${selectedVendor.value}-${rand}`
    regenerateRawJson()
  },
  { immediate: true }
)

watch(
  () => [
    selectedVendor.value,
    testForm.eventType,
    testForm.phone,
    testForm.customerName,
    testForm.orderId,
    testForm.amountVnd,
  ],
  () => {
    regenerateRawJson()
  }
)

async function copyText(id, text) {
  try {
    await navigator.clipboard?.writeText(text)
    copiedKey.value = id
    pushToast({ title: t('common.copied'), message: id, type: 'success' })
    setTimeout(() => {
      if (copiedKey.value === id) copiedKey.value = ''
    }, 1800)
  } catch {
    pushToast({ title: id, message: text, type: 'info' })
  }
}

async function runNativeWebhookTest() {
  if (!props.connector?.id || testing.value) return
  let parsed
  try {
    parsed = JSON.parse(testForm.rawJsonText)
  } catch {
    pushToast({
      title: t('platform.guide.invalidJsonTitle'),
      message: t('platform.guide.invalidJsonMsg'),
      type: 'error',
    })
    return
  }

  testing.value = true
  testResult.value = null
  try {
    const res = await platformApi.simulateNativeWebhook(props.connector.id, {
      raw_payload: parsed,
    })
    testResult.value = { ok: true, message: res.message, data: res.data }
    pushToast({
      title: t('platform.guide.testSuccessTitle'),
      message: res.message,
      type: 'success',
    })
    const rand = Math.floor(1000 + Math.random() * 9000)
    testForm.orderId = `${selectedVendor.value}-${rand}`
    emit('simulated', res.data)
  } catch (err) {
    testResult.value = { ok: false, message: err.message }
    pushToast({
      title: t('platform.guide.testFailedTitle'),
      message: err.message,
      type: 'error',
    })
  } finally {
    testing.value = false
  }
}
</script>

<template>
  <BaseModal
    :open="open"
    :title="t('platform.guide.modalTitle', { vendor: getPosVendorLabel(selectedVendor) })"
    width="56rem"
    @close="emit('close')"
  >
    <div class="guide-stack">
      <!-- Top Bar: Vendor Selector + 4 Tabs -->
      <div class="guide-topbar">
        <div class="guide-tabs">
          <VButton
            variant="select"
            size="xs"
            :icon="BookOpen"
            :active="activeTab === 'steps'"
            :label="t('platform.guide.tabSteps')"
            @click="activeTab = 'steps'"
          />
          <VButton
            variant="select"
            size="xs"
            :icon="GitCompare"
            :active="activeTab === 'mapping'"
            :label="t('platform.guide.tabMapping')"
            @click="activeTab = 'mapping'"
          />
          <VButton
            variant="select"
            size="xs"
            :icon="Terminal"
            :active="activeTab === 'endpoints'"
            :label="t('platform.guide.tabEndpoints')"
            @click="activeTab = 'endpoints'"
          />
          <VButton
            v-if="allowLiveWebhookTest && connector?.id"
            variant="select"
            size="xs"
            :icon="Play"
            :active="activeTab === 'tester'"
            :label="t('platform.guide.tabTester')"
            @click="activeTab = 'tester'"
          />
        </div>

        <div v-if="!connector" class="vendor-pick">
          <VSelect v-model="selectedVendor" :options="vendorOptions" size="xs" />
        </div>
      </div>

      <!-- TAB 1: Step-by-Step Integration Blueprint -->
      <div v-if="activeTab === 'steps'" class="tab-panel">
        <div class="cred-grid">
          <div class="cred-box">
            <div class="cred-head">
              <span class="field-label">{{ t('platform.guide.webhookUrlLabel') }}</span>
              <VButton
                variant="secondary"
                size="xs"
                :icon="copiedKey === 'Webhook URL' ? Check : Copy"
                :label="copiedKey === 'Webhook URL' ? t('common.copied') : t('common.copy')"
                @click="copyText('Webhook URL', webhookUrl)"
              />
            </div>
            <div class="mono cred-val">{{ webhookUrl }}</div>
          </div>

          <div class="cred-box">
            <div class="cred-head">
              <span class="field-label">{{ t('platform.guide.apiKeyHeaderLabel') }}</span>
              <VButton
                variant="secondary"
                size="xs"
                :icon="copiedKey === 'X-Api-Key' ? Check : Copy"
                :label="copiedKey === 'X-Api-Key' ? t('common.copied') : t('common.copy')"
                @click="copyText('X-Api-Key', displayApiKey)"
              />
            </div>
            <div class="mono cred-val">{{ displayApiKey }}</div>
          </div>
        </div>

        <div class="step-list">
          <div class="step-item">
            <span class="step-num">1</span>
            <div class="step-copy">
              <div class="step-title">{{ t('platform.guide.step1Title') }}</div>
              <p class="step-desc">{{ t('platform.guide.step1Desc', { code: effectiveCode }) }}</p>
            </div>
          </div>

          <div class="step-item">
            <span class="step-num">2</span>
            <div class="step-copy">
              <div class="step-title">
                {{ t('platform.guide.step2Title', { vendor: getPosVendorLabel(selectedVendor) }) }}
              </div>
              <p class="step-desc">{{ t(getVendorAdminSetupKey(selectedVendor)) }}</p>
            </div>
          </div>

          <div class="step-item">
            <span class="step-num">3</span>
            <div class="step-copy">
              <div class="step-title">{{ t('platform.guide.step3Title') }}</div>
              <p class="step-desc">{{ t('platform.guide.step3Desc') }}</p>
            </div>
          </div>

          <div class="step-item">
            <span class="step-num">4</span>
            <div class="step-copy">
              <div class="step-title">{{ t('platform.guide.step4Title') }}</div>
              <p class="step-desc">{{ t('platform.guide.step4Desc') }}</p>
            </div>
          </div>
        </div>
      </div>

      <!-- TAB 2: Native POS Payload vs Normalized Field Mapping -->
      <div v-else-if="activeTab === 'mapping'" class="tab-panel">
        <div class="json-compare">
          <div class="json-col">
            <div class="json-col-head">
              <VStatus tone="orange" size="xs">
                {{ t('platform.guide.rawPayloadLabel', { vendor: getPosVendorLabel(selectedVendor) }) }}
              </VStatus>
            </div>
            <pre class="code-block mono">{{ JSON.stringify(samplePayloadObj, null, 2) }}</pre>
          </div>

          <div class="json-col">
            <div class="json-col-head">
              <VStatus tone="success" size="xs">
                {{ t('platform.guide.normalizedLabel') }}
              </VStatus>
            </div>
            <pre class="code-block mono">{{ JSON.stringify(normalizedPreviewObj, null, 2) }}</pre>
          </div>
        </div>

        <div class="data-table-wrap">
          <table class="data-table map-table">
            <thead>
              <tr>
                <th>{{ t('platform.guide.colVendorField') }}</th>
                <th />
                <th>{{ t('platform.guide.colPrimeraField') }}</th>
                <th>{{ t('platform.guide.colMappingRule') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="row in fieldMappings" :key="row.source">
                <td class="mono cell-primary">{{ row.source }}</td>
                <td class="arrow-col"><ArrowRight :size="13" /></td>
                <td class="mono text-indigo">{{ row.target }}</td>
                <td class="muted">{{ t(row.noteKey) }}</td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>

      <!-- TAB 3: Full 8 Open API v1 Endpoints & Copyable cURL -->
      <div v-else-if="activeTab === 'endpoints'" class="tab-panel">
        <div class="ep-list">
          <div v-for="ep in endpointsCatalog" :key="ep.key" class="ep-card">
            <div class="ep-head">
              <div class="ep-left">
                <VStatus :tone="ep.method === 'GET' ? 'info' : 'success'" size="xs">
                  {{ ep.method }}
                </VStatus>
                <span class="mono ep-path">{{ ep.path }}</span>
              </div>
              <VButton
                variant="tertiary"
                size="xs"
                :icon="copiedKey === ep.key ? Check : Copy"
                :label="copiedKey === ep.key ? t('common.copied') : t('platform.guide.copyCurlBtn')"
                @click="copyText(ep.key, ep.curl)"
              />
            </div>
            <div class="ep-title">{{ t(ep.titleKey) }}</div>
            <p class="ep-desc">{{ t(ep.descKey) }}</p>
            <div class="ep-headers">
              <span v-for="h in ep.headers" :key="h" class="hdr-pill mono">{{ h }}</span>
            </div>
            <pre class="code-block code-block--sm mono">{{ ep.curl }}</pre>
          </div>
        </div>
      </div>

      <!-- TAB 4: Live Native Vendor Webhook Payload Tester -->
      <div v-else-if="activeTab === 'tester'" class="tab-panel">
        <div class="tester-grid">
          <div>
            <label class="field-label">{{ t('platform.guide.eventTypeLabel') }}</label>
            <VSelect v-model="testForm.eventType" :options="eventTypeOptions" />
          </div>
          <div>
            <label class="field-label">{{ t('platform.guide.customerPhoneLabel') }}</label>
            <VInput v-model="testForm.phone" mono placeholder="0988777666" />
          </div>
          <div>
            <label class="field-label">{{ t('platform.guide.customerNameLabel') }}</label>
            <VInput v-model="testForm.customerName" placeholder="Nguyen Minh Anh" />
          </div>
          <div>
            <label class="field-label">{{ t('portal.apiAudit.billAmountLabel') }}</label>
            <VInput v-model="testForm.amountVnd" type="number" :step="10000" mono />
          </div>
        </div>

        <div>
          <label class="field-label">
            {{ t('platform.guide.editableRawJsonLabel', { vendor: getPosVendorLabel(selectedVendor) }) }}
          </label>
          <VTextarea v-model="testForm.rawJsonText" :rows="9" />
        </div>

        <div class="tester-actions">
          <VButton
            variant="primary"
            size="md"
            uppercase
            :icon="Code2"
            :loading="testing"
            :label="t('platform.guide.fireNativeWebhookBtn')"
            @click="runNativeWebhookTest()"
          />
        </div>

        <div
          v-if="testResult"
          class="status-banner"
          :class="testResult.ok ? 'success' : 'error'"
        >
          <div class="test-res-copy">
            <strong>{{ testResult.message }}</strong>
            <div v-if="testResult.ok && testResult.data?.transaction" class="test-res-meta mono">
              {{
                t('platform.guide.testResultDetail', {
                  member: testResult.data.transaction.member_code || '—',
                  points: formatNumber(testResult.data.points_delta || 0),
                  amount: formatCurrency(testResult.data.normalized_payload?.amount_vnd || 0),
                })
              }}
              <span v-if="testResult.data.transaction.auto_enrolled">
                · {{ t('platform.guide.autoEnrolledTag') }}
              </span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <template #footer>
      <VButton variant="primary" size="sm" :label="t('common.close')" @click="emit('close')" />
    </template>
  </BaseModal>
</template>

<style scoped>
.guide-stack {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.guide-topbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.7143rem;
  flex-wrap: wrap;
}

.guide-tabs {
  display: flex;
  align-items: center;
  gap: 0.4286rem;
  flex-wrap: wrap;
}

.vendor-pick {
  width: 12rem;
}

.tab-panel {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.cred-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.7143rem;
}

.cred-box {
  padding: 0.7143rem 0.8571rem;
  border-radius: var(--radius-md);
  border: 0.1429rem solid var(--border-subtle);
  background: var(--bg-canvas);
  display: flex;
  flex-direction: column;
  gap: 0.3571rem;
}

.cred-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
}

.cred-val {
  font-size: 0.8214rem;
  font-weight: 700;
  color: var(--text-primary);
  word-break: break-all;
}

.step-list {
  display: flex;
  flex-direction: column;
  gap: 0.7143rem;
}

.step-item {
  display: flex;
  align-items: flex-start;
  gap: 0.7143rem;
  padding: 0.7857rem 0.9286rem;
  border-radius: var(--radius-md);
  border: 0.1071rem solid var(--border-color);
  background: var(--bg-surface);
}

.step-num {
  width: 1.7143rem;
  height: 1.7143rem;
  border-radius: 999rem;
  background: var(--primary-600);
  color: var(--color-white);
  font-size: 0.8214rem;
  font-weight: 800;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.step-title {
  font-size: 0.9286rem;
  font-weight: 800;
  color: var(--text-primary);
  margin-bottom: 0.2143rem;
}

.step-desc {
  margin: 0;
  font-size: 0.8571rem;
  line-height: 1.5;
  color: var(--text-secondary);
}

.json-compare {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.7143rem;
}

.json-col {
  display: flex;
  flex-direction: column;
  gap: 0.4286rem;
  min-width: 0;
}

.code-block {
  margin: 0;
  padding: 0.7857rem;
  border-radius: var(--radius-md);
  border: 0.0714rem solid var(--border-color);
  background: var(--bg-canvas);
  color: var(--text-primary);
  font-size: 0.7857rem;
  line-height: 1.45;
  overflow-x: auto;
  white-space: pre-wrap;
  word-break: break-word;
}

.code-block--sm {
  font-size: 0.75rem;
}

.map-table {
  min-width: 36rem;
}

.arrow-col {
  width: 2rem;
  color: var(--primary-600);
  text-align: center;
}

.ep-list {
  display: flex;
  flex-direction: column;
  gap: 0.7143rem;
  max-height: 29rem;
  overflow-y: auto;
  padding-right: 0.2857rem;
}

.ep-card {
  padding: 0.7857rem 0.9286rem;
  border-radius: var(--radius-md);
  border: 0.1071rem solid var(--border-color);
  background: var(--bg-surface);
  display: flex;
  flex-direction: column;
  gap: 0.4286rem;
}

.ep-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  flex-wrap: wrap;
}

.ep-left {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  flex-wrap: wrap;
}

.ep-path {
  font-size: 0.8571rem;
  font-weight: 800;
  color: var(--text-primary);
}

.ep-title {
  font-size: 0.8929rem;
  font-weight: 700;
  color: var(--text-primary);
}

.ep-desc {
  margin: 0;
  font-size: 0.8214rem;
  color: var(--text-secondary);
}

.ep-headers {
  display: flex;
  gap: 0.3571rem;
  flex-wrap: wrap;
}

.hdr-pill {
  padding: 0.1429rem 0.5rem;
  border-radius: 999rem;
  background: var(--primary-50);
  border: 0.0714rem solid var(--primary-border);
  font-size: 0.7143rem;
  font-weight: 700;
  color: var(--primary-800);
}

.tester-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 0.7143rem;
}

.tester-actions {
  display: flex;
  justify-content: flex-end;
}

.test-res-copy {
  display: flex;
  flex-direction: column;
  gap: 0.2143rem;
}

.test-res-meta {
  font-size: 0.8214rem;
}

@media (max-width: 52rem) {
  .cred-grid,
  .json-compare,
  .tester-grid {
    grid-template-columns: 1fr;
  }
}
</style>
