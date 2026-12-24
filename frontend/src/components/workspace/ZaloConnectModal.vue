<script setup>
import { computed, ref, watch } from 'vue'
import {
  AlertTriangle,
  Check,
  Copy,
  ExternalLink,
  Globe,
  KeyRound,
  ShieldCheck,
  Smartphone,
  Sparkles,
  UserPlus,
} from 'lucide-vue-next'
import BaseModal from '@/components/base/BaseModal.vue'
import BaseBadge from '@/components/base/BaseBadge.vue'
import BaseQrView from '@/components/base/BaseQrView.vue'
import { authApi } from '@/api'
import { ROLES } from '@/constants'
import { formatDateTime } from '@/composables/useFormat'
import { useI18n } from '@/i18n'
import {
  detectZaloMiniAppRuntime,
  getActiveCallbackUrl,
  isLocalHttpOrigin,
  loginWithZaloAccessToken,
  loginWithZaloMiniAppSdk,
  loginWithZaloSandbox,
} from '@/services/zalo.bridge'
import {
  activeTenant,
  saveZaloCustomerSession,
  selectCustomerPersona,
  workspaceStore,
} from '@/stores/workspace.store'
import { fetchAppHomeData } from '@/stores/platform.store'
import { pushToast } from '@/stores/toast.store'

const props = defineProps({
  open: { type: Boolean, default: false },
})

const emit = defineEmits(['close'])
const { t } = useI18n()

const isZaloRuntime = computed(() => detectZaloMiniAppRuntime())
const isLocalHttp = computed(() => isLocalHttpOrigin())
const callbackUrl = computed(() => getActiveCallbackUrl())

const appVersion = import.meta.env.VITE_APP_VERSION || '1.0.0'
const buildTimeIso = import.meta.env.VITE_BUILD_TIME || ''
const zaloTestingVersion = import.meta.env.VITE_ZALO_TESTING_VERSION || '20'
const zaloDeployedAtIso = import.meta.env.VITE_ZALO_DEPLOYED_AT || ''

const zaloTestingQrUrl = computed(() => {
  const miniAppId = import.meta.env.VITE_ZALO_MINI_APP_ID || '354838590194035512'
  return `https://zalo.me/s/${miniAppId}/?env=TESTING&version=${zaloTestingVersion}`
})

function formatRelativeFromIso(iso) {
  if (!iso) return t('workspace.zaloHub.justNow')
  const diffMs = Math.max(0, Date.now() - new Date(iso).getTime())
  const mins = Math.floor(diffMs / 60000)
  if (mins < 1) return t('workspace.zaloHub.justNow')
  if (mins < 60) return t('workspace.zaloHub.minutesAgo', { count: mins })
  const hours = Math.floor(mins / 60)
  if (hours < 24) return t('workspace.zaloHub.hoursAgo', { count: hours })
  return t('workspace.zaloHub.daysAgo', { count: Math.floor(hours / 24) })
}

const buildRelativeLabel = computed(() => formatRelativeFromIso(buildTimeIso))
const zaloDeployRelativeLabel = computed(() => formatRelativeFromIso(zaloDeployedAtIso))

const buildFormattedTime = computed(() => {
  return buildTimeIso ? formatDateTime(buildTimeIso) : '—'
})

const zaloDeployFormattedTime = computed(() => {
  return zaloDeployedAtIso ? formatDateTime(zaloDeployedAtIso) : '—'
})

const isWebNewerThanZalo = computed(() => {
  if (!buildTimeIso || !zaloDeployedAtIso) return false
  return new Date(buildTimeIso).getTime() - new Date(zaloDeployedAtIso).getTime() > 120000
})

const devTab = ref('localhost')
const backendStatus = ref(null)
const copied = ref(false)
const oauthLoading = ref(false)
const tokenInput = ref('')
const tokenLoading = ref(false)
const sandboxLoading = ref(false)
const verifierInput = ref('')
const verifierSaving = ref(false)
const savedVerifier = ref(null)

async function loadBackendStatus() {
  try {
    const res = await authApi.getZaloStatus()
    backendStatus.value = res.data || null
    if (res.data?.domain_verifier_code) {
      savedVerifier.value = {
        code: res.data.domain_verifier_code,
        file_path: `/zalo_verifier${res.data.domain_verifier_code}.html`,
      }
    }
  } catch {
    backendStatus.value = null
  }
}

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      loadBackendStatus()
    }
  },
  { immediate: true }
)

async function copyCallback() {
  try {
    await navigator.clipboard.writeText(callbackUrl.value)
    copied.value = true
    setTimeout(() => {
      copied.value = false
    }, 2000)
  } catch {
    pushToast({ title: 'Callback URL', message: callbackUrl.value, type: 'info' })
  }
}

async function applyZaloLoginResult(data, title) {
  saveZaloCustomerSession({
    token: data.token,
    tenantId: data.tenant_id,
    member: data.member,
    zaloProfile: data.zalo_profile,
  })
  workspaceStore.activeRole = ROLES.CUSTOMER
  await fetchAppHomeData()
  pushToast({
    title,
    message: t('workspace.zaloHub.memberToastMsg', {
      name: data.zalo_profile?.name || data.member?.full_name || '',
      id: data.zalo_profile?.id || '',
    }),
    type: 'success',
  })
  emit('close')
}

async function handleVerifyToken() {
  if (!tokenInput.value.trim()) return
  tokenLoading.value = true
  try {
    const data = await loginWithZaloAccessToken(tokenInput.value, workspaceStore.activeTenantId)
    tokenInput.value = ''
    await applyZaloLoginResult(data, t('workspace.zaloHub.realZaloSuccess'))
  } catch (err) {
    pushToast({ title: t('workspace.zaloHub.zaloGraphRejected'), message: err.message, type: 'error' })
  } finally {
    tokenLoading.value = false
  }
}

async function handleSandboxLogin(forceNewConsent) {
  sandboxLoading.value = true
  try {
    const data = await loginWithZaloSandbox({
      tenantId: workspaceStore.activeTenantId,
      forceNewConsent,
    })
    await applyZaloLoginResult(
      data,
      forceNewConsent
        ? t('workspace.zaloHub.sandboxNewConsentSuccess')
        : t('workspace.zaloHub.sandboxLoginSuccess')
    )
  } catch (err) {
    pushToast({ title: t('workspace.zaloHub.sandboxError'), message: err.message, type: 'error' })
  } finally {
    sandboxLoading.value = false
  }
}

async function handleZaloOAuthRedirect() {
  oauthLoading.value = true
  try {
    const result = await loginWithZaloMiniAppSdk(workspaceStore.activeTenantId, {
      allowHttpRedirect: true,
    })
    if (result.mode === 'zmp_sdk' && result.data?.token) {
      await applyZaloLoginResult(result.data, t('workspace.zaloHub.sdkConnectSuccess'))
    }
  } catch (err) {
    pushToast({ title: t('workspace.zaloHub.oauthConnectFailed'), message: err.message, type: 'error' })
  } finally {
    oauthLoading.value = false
  }
}

async function handleSaveVerifier() {
  if (!verifierInput.value.trim()) return
  verifierSaving.value = true
  try {
    const res = await authApi.setZaloDomainVerifier(verifierInput.value.trim())
    savedVerifier.value = res.data
    verifierInput.value = ''
    pushToast({
      title: t('workspace.zaloHub.verifierActivatedTitle'),
      message: t('workspace.zaloHub.verifierActivatedMsg', { path: res.data?.file_path || '' }),
      type: 'success',
    })
  } catch (err) {
    pushToast({ title: t('workspace.zaloHub.verifierInvalidTitle'), message: err.message, type: 'error' })
  } finally {
    verifierSaving.value = false
  }
}

async function switchToGuestOnboarding() {
  await selectCustomerPersona({ guestMode: true })
  workspaceStore.activeRole = ROLES.CUSTOMER
  await fetchAppHomeData()
  emit('close')
}
</script>

<template>
  <BaseModal
    :open="open"
    :title="t('workspace.zaloHub.modalTitle')"
    width="44.2857rem"
    @close="emit('close')"
  >
    <div class="zalo-hub">
      <!-- Friendly Status Header -->
      <div class="zh-status-card">
        <div class="zh-status-top">
          <div class="zh-brand">
            <span class="zh-z-badge">Z</span>
            <div>
              <div class="zh-title">{{ activeTenant?.name || 'Primera Loyalty' }}</div>
              <div class="zh-sub">{{ t('workspace.zaloHub.modalTitle') }}</div>
            </div>
          </div>
          <BaseBadge :tone="workspaceStore.zaloProfile ? 'success' : 'indigo'">
            {{
              workspaceStore.zaloProfile
                ? workspaceStore.zaloProfile.mode === 'sandbox'
                  ? t('workspace.zaloHub.linkedSandbox')
                  : t('workspace.zaloHub.linkedReal')
                : isZaloRuntime
                  ? t('workspace.zaloHub.inZaloApp')
                  : t('workspace.zaloHub.webPreview')
            }}
          </BaseBadge>
        </div>

        <div v-if="workspaceStore.zaloProfile" class="zh-logged-banner">
          {{ t('workspace.zaloHub.linkedAccountPrefix') }}
          <strong>{{ workspaceStore.zaloProfile.name }}</strong>
        </div>
      </div>

      <!-- Primary Action 1: Scan QR in Zalo App -->
      <div class="zh-section">
        <div class="zh-sec-head">
          <div class="zh-sec-title">{{ t('workspace.zaloHub.scanQrTitle') }}</div>
          <BaseBadge :tone="isWebNewerThanZalo ? 'warning' : 'success'">
            {{
              isWebNewerThanZalo
                ? t('workspace.zaloHub.qrOutdatedBadge', { ver: zaloTestingVersion })
                : t('workspace.zaloHub.qrLatestBadge', { ver: zaloTestingVersion })
            }}
          </BaseBadge>
        </div>
        <div class="qr-center">
          <BaseQrView :value="zaloTestingQrUrl" :size="176" />
        </div>
        <div class="zh-build-meta">
          <span class="zh-build-ver mono">
            {{
              t('workspace.zaloHub.zaloVersionLine', {
                ver: zaloTestingVersion,
                ago: zaloDeployRelativeLabel,
                time: zaloDeployFormattedTime,
              })
            }}
          </span>
          <span class="zh-build-time tabular">
            {{
              t('workspace.zaloHub.webBuildLine', {
                version: appVersion,
                ago: buildRelativeLabel,
                time: buildFormattedTime,
              })
            }}
          </span>
          <p class="zh-build-hint">{{ t('workspace.zaloHub.qrDeployHint') }}</p>
        </div>
        <div class="zh-callout warn">
          <AlertTriangle :size="16" class="callout-icon" />
          <div>
            <strong>{{ t('workspace.zaloHub.testingWarnTitle') }}</strong>
            <p>{{ t('workspace.zaloHub.testingWarnBody') }}</p>
          </div>
        </div>
      </div>

      <!-- Primary Action 2: 1-Click Quick Browser Preview -->
      <div class="zh-section">
        <div class="zh-sec-title">{{ t('workspace.zaloHub.quickTryTitle') }}</div>
        <div class="sandbox-actions">
          <button
            type="button"
            class="zalo-cta-btn"
            :disabled="sandboxLoading"
            @click="handleSandboxLogin(false)"
          >
            <Sparkles :size="15" />
            <span>{{
              sandboxLoading
                ? t('workspace.zaloHub.loggingIn')
                : t('workspace.zaloHub.sandboxLoginBtn')
            }}</span>
          </button>
          <button
            type="button"
            class="btn btn-secondary"
            :disabled="sandboxLoading"
            @click="handleSandboxLogin(true)"
          >
            <UserPlus :size="15" />
            <span>{{ t('workspace.zaloHub.newZaloGuestBtn') }}</span>
          </button>
        </div>

        <div class="zh-foot-action">
          <span class="muted zh-foot-hint">
            {{ t('workspace.zaloHub.guestFooterHint') }}
          </span>
          <button type="button" class="btn btn-sm btn-secondary" @click="switchToGuestOnboarding()">
            <UserPlus :size="14" />
            <span>{{ t('workspace.zaloHub.guestFooterBtn') }}</span>
          </button>
        </div>
      </div>

      <!-- Collapsed Developer Settings -->
      <details class="zh-dev-details">
        <summary class="zh-dev-summary">
          {{ t('workspace.zaloHub.devSectionSummary') }}
        </summary>

        <div class="zh-dev-body">
          <div class="zh-meta-grid">
            <div class="zh-meta-pill">
              <ShieldCheck :size="14" class="text-emerald" />
              <span>
                Backend ↔ graph.zalo.me:
                <strong>{{
                  backendStatus?.secret_configured === false
                    ? t('workspace.zaloHub.missingSecret')
                    : t('workspace.zaloHub.secretOk')
                }}</strong>
              </span>
            </div>
            <div class="zh-meta-pill">
              <Smartphone :size="14" class="text-indigo" />
              <span class="mono">
                App ID: <strong>{{ backendStatus?.app_id || workspaceStore.zaloAppId }}</strong>
              </span>
            </div>
          </div>

          <div class="zh-tabs zh-tabs--2" role="tablist">
            <button
              type="button"
              class="zh-tab"
              :class="{ active: devTab === 'localhost' }"
              @click="devTab = 'localhost'"
            >
              <KeyRound :size="14" />
              <span>{{ t('workspace.zaloHub.tabLocalhost') }}</span>
            </button>
            <button
              type="button"
              class="zh-tab"
              :class="{ active: devTab === 'oauth' }"
              @click="devTab = 'oauth'"
            >
              <Globe :size="14" />
              <span>{{ t('workspace.zaloHub.tabOAuth') }}</span>
            </button>
          </div>

          <!-- DEV TAB 1: REAL ACCESS TOKEN -->
          <div v-if="devTab === 'localhost'" class="zh-panel">
            <div class="zh-section">
              <div class="zh-sec-head">
                <div class="zh-sec-title">{{ t('workspace.zaloHub.wayATitle') }}</div>
                <a
                  href="https://developers.zalo.me/tools/explorer"
                  target="_blank"
                  rel="noopener noreferrer"
                  class="explorer-link"
                >
                  <span>{{ t('workspace.zaloHub.openExplorer') }}</span>
                  <ExternalLink :size="13" />
                </a>
              </div>
              <p class="zh-sec-desc">
                {{ t('workspace.zaloHub.wayADescBefore') }}
                <code>graph.zalo.me/v2.0/me</code>
                {{ t('workspace.zaloHub.wayADescAfter') }}
              </p>
              <div class="inline-form">
                <input
                  v-model="tokenInput"
                  class="input mono"
                  :placeholder="t('workspace.zaloHub.tokenPlaceholder')"
                />
                <button
                  type="button"
                  class="btn btn-primary"
                  :disabled="!tokenInput.trim() || tokenLoading"
                  @click="handleVerifyToken()"
                >
                  {{
                    tokenLoading
                      ? t('workspace.zaloHub.callingZalo')
                      : t('workspace.zaloHub.verifyRealZalo')
                  }}
                </button>
              </div>
            </div>
          </div>

          <!-- DEV TAB 2: WEB OAUTH V4 OVER HTTPS DOMAIN / TUNNEL -->
          <div v-else class="zh-panel">
            <div class="zh-section">
              <div class="zh-sec-head">
                <div class="zh-sec-title">{{ t('workspace.zaloHub.oauthTitle') }}</div>
                <BaseBadge :tone="isLocalHttp ? 'warning' : 'success'">
                  {{
                    isLocalHttp
                      ? t('workspace.zaloHub.httpBlockedBadge')
                      : t('workspace.zaloHub.httpsReadyBadge')
                  }}
                </BaseBadge>
              </div>
              <p class="zh-sec-desc">
                {{ t('workspace.zaloHub.oauthDescBefore') }}
                <code>https://</code>
                {{ t('workspace.zaloHub.oauthDescMid') }}
                <code>cloudflared tunnel --url http://localhost:5173</code>
                {{ t('workspace.zaloHub.oauthDescAfter') }}
              </p>

              <div class="cb-box">
                <span class="muted zh-small-lbl">
                  {{ t('workspace.zaloHub.callbackAutoLabel') }}
                </span>
                <div class="cb-row">
                  <code class="mono cb-url">{{ callbackUrl }}</code>
                  <button type="button" class="btn btn-sm btn-secondary" @click="copyCallback()">
                    <Check v-if="copied" :size="13" />
                    <Copy v-else :size="13" />
                    <span>{{ copied ? t('common.copied') : t('common.copy') }}</span>
                  </button>
                </div>
              </div>

              <div class="verifier-box">
                <div class="zh-sec-title zh-verif-title">
                  {{ t('workspace.zaloHub.verifierTitleBefore') }}
                  <code>{{ t('workspace.zaloHub.verifierTitleCode') }}</code>
                  {{ t('workspace.zaloHub.verifierTitleAfter') }}
                </div>
                <p class="zh-sec-desc">{{ t('workspace.zaloHub.verifierDesc') }}</p>
                <div class="inline-form">
                  <input
                    v-model="verifierInput"
                    class="input mono"
                    :placeholder="t('workspace.zaloHub.verifierPlaceholder')"
                  />
                  <button
                    type="button"
                    class="btn btn-secondary"
                    :disabled="!verifierInput.trim() || verifierSaving"
                    @click="handleSaveVerifier()"
                  >
                    {{
                      verifierSaving
                        ? t('workspace.zaloHub.savingVerifier')
                        : t('workspace.zaloHub.activateFileBtn')
                    }}
                  </button>
                </div>
                <div v-if="savedVerifier" class="verifier-ok mono">
                  {{ t('workspace.zaloHub.servingVerifierPrefix') }}
                  <strong>{{ savedVerifier.file_path }}</strong>
                </div>
              </div>

              <button
                type="button"
                class="zalo-cta-btn"
                :disabled="oauthLoading"
                @click="handleZaloOAuthRedirect()"
              >
                <ExternalLink :size="16" />
                <span>
                  {{
                    oauthLoading
                      ? t('workspace.zaloHub.redirectingZalo')
                      : isLocalHttp
                        ? t('workspace.zaloHub.tryOAuthLocal')
                        : t('workspace.zaloHub.openOAuthHttps')
                  }}
                </span>
              </button>
            </div>
          </div>
        </div>
      </details>
    </div>
  </BaseModal>
</template>

<style scoped>
.zalo-hub {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}
.zh-status-card {
  background: linear-gradient(135deg, var(--zalo-50) 0%, var(--violet-75) 100%);
  border: 0.0714rem solid var(--zalo-200);
  border-radius: 1rem;
  padding: 0.9286rem 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.6429rem;
}
.zh-status-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.7143rem;
  flex-wrap: wrap;
}
.zh-brand {
  display: flex;
  align-items: center;
  gap: 0.7143rem;
}
.zh-z-badge {
  width: 2.5714rem;
  height: 2.5714rem;
  border-radius: 0.7857rem;
  background: var(--zalo-500);
  color: var(--color-white);
  font-weight: 900;
  font-size: 1.2857rem;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  box-shadow: 0 0.4286rem 1.1429rem var(--zalo-glow);
}
.zh-title {
  font-size: 1rem;
  font-weight: 800;
  color: var(--slate-900);
}
.zh-sub {
  font-size: 0.8571rem;
  color: var(--slate-600);
}
.zh-meta-grid {
  display: flex;
  gap: 0.5714rem;
  flex-wrap: wrap;
}
.zh-meta-pill {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
  background: var(--color-white);
  border: 0.0714rem solid var(--zalo-100);
  padding: 0.3571rem 0.7143rem;
  border-radius: 7.0714rem;
  font-size: 0.8214rem;
}
.zh-logged-banner {
  background: var(--emerald-75);
  border: 0.0714rem solid var(--emerald-150);
  color: var(--emerald-800);
  padding: 0.5714rem 0.7857rem;
  border-radius: 0.7143rem;
  font-size: 0.8571rem;
}
.zh-tabs {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.4286rem;
  background: var(--slate-100);
  padding: 0.2857rem;
  border-radius: 0.8571rem;
}
.zh-tabs--2 {
  grid-template-columns: repeat(2, minmax(0, 1fr));
}
.qr-center {
  display: flex;
  justify-content: center;
  padding: 0.4286rem 0;
}
.zh-foot-hint {
  font-size: 0.8571rem;
}
.zh-small-lbl {
  font-size: 0.8214rem;
}
.zh-verif-title {
  font-size: 0.8929rem;
}
.zh-dev-details {
  border-top: 0.0714rem solid var(--border-color);
  padding-top: 0.7143rem;
}
.zh-dev-summary {
  cursor: pointer;
  font-size: 0.8571rem;
  font-weight: 700;
  color: var(--text-muted);
}
.zh-dev-body {
  margin-top: 0.7857rem;
  display: flex;
  flex-direction: column;
  gap: 0.7857rem;
}
.zh-tab {
  border: none;
  background: transparent;
  color: var(--slate-600);
  border-radius: 0.6429rem;
  padding: 0.5714rem 0.5714rem;
  font-size: 0.8571rem;
  font-weight: 700;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.4286rem;
  cursor: pointer;
  transition: all 140ms ease;
}
.zh-tab.active {
  background: var(--color-white);
  color: var(--zalo-500);
  box-shadow: 0 0.1429rem 0.5714rem var(--alpha-ink-8);
}
.zh-panel {
  display: flex;
  flex-direction: column;
  gap: 0.8571rem;
}
.zh-callout {
  display: flex;
  align-items: flex-start;
  gap: 0.7143rem;
  padding: 0.7857rem 0.9286rem;
  border-radius: 0.8571rem;
  font-size: 0.8571rem;
  line-height: 1.45;
}
.zh-callout.warn {
  background: var(--amber-75);
  border: 0.0714rem solid var(--amber-200);
  color: var(--amber-900);
}
.zh-callout p {
  margin: 0.2857rem 0 0;
}
.callout-icon {
  flex-shrink: 0;
  margin-top: 0.1429rem;
  color: var(--amber-650);
}
.zh-section {
  border: 0.0714rem solid var(--border-color);
  border-radius: 1rem;
  padding: 0.9286rem;
  display: flex;
  flex-direction: column;
  gap: 0.6429rem;
}
.zh-sec-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
  flex-wrap: wrap;
}
.zh-sec-title {
  font-size: 0.9286rem;
  font-weight: 800;
  color: var(--text-primary);
}
.zh-sec-desc {
  margin: 0;
  font-size: 0.8571rem;
  color: var(--text-secondary);
  line-height: 1.48;
}
.explorer-link {
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
  background: var(--zalo-75);
  color: var(--zalo-500);
  border: 0.0714rem solid var(--zalo-200);
  padding: 0.3571rem 0.7143rem;
  border-radius: 7.0714rem;
  font-size: 0.8214rem;
  font-weight: 700;
  text-decoration: none;
}
.explorer-link:hover {
  background: var(--zalo-100);
}
.inline-form {
  display: flex;
  gap: 0.5714rem;
}
.sandbox-actions {
  display: grid;
  grid-template-columns: 1.35fr 1fr;
  gap: 0.5714rem;
}
.studio-steps {
  margin: 0;
  padding-left: 1.2857rem;
  display: flex;
  flex-direction: column;
  gap: 0.5714rem;
  font-size: 0.8929rem;
  color: var(--text-secondary);
  line-height: 1.5;
}
.cb-box {
  background: var(--bg-canvas);
  border: 0.0714rem solid var(--border-color);
  border-radius: 0.7143rem;
  padding: 0.6429rem 0.7857rem;
  display: flex;
  flex-direction: column;
  gap: 0.3571rem;
}
.cb-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
}
.cb-url {
  font-size: 0.8571rem;
  font-weight: 700;
  color: var(--indigo-600);
  word-break: break-all;
}
.verifier-box {
  background: var(--slate-50);
  border: 0.0714rem dashed var(--slate-300);
  border-radius: 0.7857rem;
  padding: 0.7857rem;
  display: flex;
  flex-direction: column;
  gap: 0.5714rem;
}
.verifier-ok {
  font-size: 0.8214rem;
  color: var(--emerald-800);
  background: var(--emerald-75);
  border: 0.0714rem solid var(--emerald-150);
  padding: 0.4286rem 0.7143rem;
  border-radius: 0.5714rem;
}
.zalo-cta-btn {
  width: 100%;
  min-height: 2.8571rem;
  padding: 0 1rem;
  border-radius: 0.7857rem;
  border: none;
  background: linear-gradient(135deg, var(--zalo-500) 0%, var(--zalo-700) 100%);
  color: var(--color-white);
  font-size: 0.8929rem;
  font-weight: 700;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
  cursor: pointer;
  box-shadow: 0 0.5714rem 1.4286rem -0.4286rem var(--zalo-glow-strong);
  transition:
    transform 160ms var(--spring-bounce),
    filter 160ms ease;
}
.zalo-cta-btn:hover:not(:disabled) {
  filter: brightness(1.06);
  transform: translateY(-0.0714rem);
}
.zh-foot-action {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.7143rem;
  flex-wrap: wrap;
  padding-top: 0.1429rem;
}
.zh-sec-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  flex-wrap: wrap;
}
.zh-build-meta {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  gap: 0.2857rem;
  padding: 0.6429rem 0.7857rem;
  border-radius: 0.7857rem;
  background: var(--bg-subtle);
  border: 0.0714rem solid var(--border-color);
}
.zh-build-ver {
  font-size: 0.8214rem;
  font-weight: 700;
  color: var(--text-primary);
}
.zh-build-time {
  font-size: 0.7857rem;
  font-weight: 600;
  color: var(--brand-primary);
}
.zh-build-hint {
  margin: 0.1429rem 0 0;
  font-size: 0.75rem;
  color: var(--text-secondary);
  line-height: 1.4;
}
</style>
