<script setup>
import { computed, ref } from 'vue'
import { ArrowRight, Phone, User } from 'lucide-vue-next'
import MembershipHero from '@/components/customer/MembershipHero.vue'
import { appApi } from '@/api'
import { ROLES } from '@/constants'
import { formatNumber } from '@/composables/useFormat'
import { useI18n } from '@/i18n'
import { loginWithZaloMiniAppSdk } from '@/services/zalo.bridge'
import {
  bumpSyncTick,
  refreshTenantSampleMembers,
  saveZaloCustomerSession,
  workspaceStore,
} from '@/stores/workspace.store'
import { fetchAppHomeData } from '@/stores/platform.store'
import { notify } from '@/services/miniappNotification.service'

const props = defineProps({
  brandName: { type: String, default: 'Primera Loyalty' },
  logoText: { type: String, default: 'PR' },
  tagline: { type: String, default: '' },
  welcomeBonusPoints: { type: Number, default: 0 },
  existingMember: { type: Object, default: null },
  previewMode: { type: Boolean, default: false },
})

const emit = defineEmits(['activated'])
const { t } = useI18n()

const fullName = ref(props.existingMember?.full_name || '')
const phone = ref(props.existingMember?.phone || '')
const accepted = ref(true)
const submitting = ref(false)
const zaloLoading = ref(false)

const phoneError = computed(() => {
  const cleaned = phone.value.trim()
  if (!cleaned) return ''
  return /^[0-9+\s]{8,15}$/.test(cleaned) ? '' : t('app.onboarding.phoneInvalid')
})

async function applyZaloLoginSession(data) {
  saveZaloCustomerSession({
    token: data.token,
    tenantId: data.tenant_id,
    member: data.member,
    zaloProfile: data.zalo_profile,
  })
  if (data.member?.full_name && !fullName.value.trim()) {
    fullName.value = data.member.full_name
  }
  if (data.member?.phone && !phone.value.trim()) {
    phone.value = data.member.phone
  }
  await fetchAppHomeData()
  await refreshTenantSampleMembers()
  bumpSyncTick()
  if (!data.needs_consent) {
    notify.success({
      title: t('app.onboarding.loginSuccessTitle'),
      message: data.member?.full_name || data.zalo_profile?.name || t('common.member'),
      actionKey: 'onboarding:zalo',
    })
    emit('activated')
  } else {
    accepted.value = true
  }
}

async function handleZaloLogin() {
  if (props.previewMode) return
  zaloLoading.value = true
  try {
    const result = await loginWithZaloMiniAppSdk(workspaceStore.activeTenantId)
    if (result.mode === 'open_hub_required') {
      workspaceStore.showZaloModal = true
      notify.info({
        title: t('app.onboarding.openHubTitle'),
        actionKey: 'onboarding:zalo-hub',
      })
      return
    }
    if (result.mode === 'zmp_sdk' && result.data?.token) {
      await applyZaloLoginSession(result.data)
    }
  } catch (err) {
    notify.error({
      title: t('app.onboarding.zaloErrorTitle'),
      message: err.message,
      actionKey: 'onboarding:zalo',
    })
  } finally {
    zaloLoading.value = false
  }
}

async function handleActivateConsent() {
  if (props.previewMode) return
  if (phoneError.value) {
    return
  }
  if (!accepted.value) {
    notify.warning({
      title: t('app.onboarding.needConsentTitle'),
      actionKey: 'onboarding:consent-check',
    })
    return
  }
  submitting.value = true
  try {
    const res = await appApi.submitConsent({
      accepted: true,
      full_name: fullName.value.trim() || undefined,
      phone: phone.value.trim() || undefined,
    })
    const data = res.data || {}
    if (data.token) {
      workspaceStore.roleTokens[ROLES.CUSTOMER] = data.token
      workspaceStore.isGuestMode = false
      workspaceStore.activeMemberId = data.member?.id || workspaceStore.activeMemberId
    }
    if (data.existing_member) {
      notify.success({
        title: t('app.onboarding.loginSuccessTitle'),
        message: data.member?.full_name || t('common.member'),
        actionKey: 'onboarding:activate',
      })
    } else {
      notify.points({
        title: t('app.onboarding.activatedTitle'),
        pointsDelta: data.welcome_points_awarded || null,
        actionKey: 'onboarding:activate',
      })
    }
    await fetchAppHomeData()
    await refreshTenantSampleMembers()
    bumpSyncTick()
    emit('activated')
  } catch (err) {
    notify.error({
      title: t('app.onboarding.activateFailedTitle'),
      message: err.message,
      actionKey: 'onboarding:activate',
    })
  } finally {
    submitting.value = false
  }
}
</script>

<template>
  <div class="onb-screen">
    <MembershipHero
      :brand-name="brandName"
      :logo-text="logoText || 'PR'"
      :card-title="t('app.onboarding.cardLabel')"
    />

    <!-- Bottom sheet form -->
    <div class="onb-sheet">
      <div class="onb-sheet-head">
        <h2 class="onb-title">{{ t('app.onboarding.heroTitle') }}</h2>
        <p class="onb-sub">{{ tagline || t('app.onboarding.defaultTagline') }}</p>
      </div>

      <button
        type="button"
        class="btn btn-touch zalo-btn"
        :class="{ 'is-loading': zaloLoading }"
        :disabled="zaloLoading || previewMode"
        @click="handleZaloLogin()"
      >
        <span class="zalo-bubble" aria-hidden="true">
          <svg viewBox="0 0 28 24" fill="none" class="zalo-bubble-svg">
            <path
              d="M14 1.5C6.8 1.5 1 6.2 1 12C1 15.1 2.7 17.9 5.4 19.8L4.2 23.2L8.1 21.3C9.9 22.1 11.9 22.5 14 22.5C21.2 22.5 27 17.8 27 12C27 6.2 21.2 1.5 14 1.5Z"
              fill="var(--color-white)"
            />
            <text
              x="14"
              y="14.5"
              text-anchor="middle"
              fill="var(--zalo-500)"
              font-size="7.5"
              font-weight="800"
              font-family="system-ui, -apple-system, sans-serif"
            >
              {{ t('app.onboarding.zaloBadgeText') }}
            </text>
          </svg>
        </span>
        <span>{{
          zaloLoading ? t('app.onboarding.connectingZalo') : t('app.onboarding.zaloLoginBtn')
        }}</span>
      </button>

      <div class="divider-or">
        <span>{{ t('app.onboarding.orQuickRegister') }}</span>
      </div>

      <div class="onb-fields">
        <div class="onb-field-wrap">
          <User :size="16" class="onb-field-ico" aria-hidden="true" />
          <input
            id="onb-fullname"
            v-model="fullName"
            class="input input-touch onb-input"
            :aria-label="t('app.onboarding.fullNameLabel')"
            :placeholder="t('app.onboarding.fullNamePlaceholder')"
            :disabled="previewMode"
          />
        </div>

        <div>
          <div class="onb-field-wrap">
            <Phone :size="16" class="onb-field-ico" aria-hidden="true" />
            <input
              id="onb-phone"
              v-model="phone"
              type="tel"
              class="input input-touch mono onb-input"
              :class="{ 'is-invalid': Boolean(phoneError) }"
              :aria-label="t('app.onboarding.phoneLabel')"
              :aria-invalid="Boolean(phoneError)"
              :aria-describedby="phoneError ? 'onb-phone-error' : undefined"
              :placeholder="t('app.onboarding.phonePlaceholder')"
              :disabled="previewMode"
            />
          </div>
          <p v-if="phoneError" id="onb-phone-error" role="alert" class="field-error">
            {{ phoneError }}
          </p>
        </div>
      </div>

      <label class="consent-box check-field">
        <input v-model="accepted" type="checkbox" :disabled="previewMode" />
        <span>{{ t('app.onboarding.consentText') }}</span>
      </label>

      <button
        type="button"
        class="btn btn-brand btn-touch onb-submit"
        :class="{ 'is-loading': submitting }"
        style="width: 100%"
        :disabled="submitting || !accepted || Boolean(phoneError) || previewMode"
        @click="handleActivateConsent()"
      >
        <span>{{
          submitting
            ? t('app.onboarding.activating')
            : welcomeBonusPoints > 0
              ? t('app.onboarding.activateBtnBonus', { points: formatNumber(welcomeBonusPoints) })
              : t('app.onboarding.activateBtnPlain')
        }}</span>
        <ArrowRight :size="17" aria-hidden="true" />
      </button>
    </div>
  </div>
</template>

<style scoped>
.onb-screen {
  display: flex;
  flex-direction: column;
  min-height: 100%;
  background: var(--bg-surface);
}

.onb-sheet {
  position: relative;
  z-index: 4;
  margin-top: -1.1429rem;
  flex: 1;
  background: var(--bg-surface);
  border-radius: 1.5rem 1.5rem 0 0;
  padding: 1.4286rem 1.1429rem 1.2857rem;
  display: flex;
  flex-direction: column;
  gap: 0.8571rem;
  box-shadow: 0 -0.2857rem 1.2857rem var(--alpha-ink-6);
}

.onb-sheet-head {
  text-align: center;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.2857rem;
  margin-bottom: 0.1429rem;
}

.onb-title {
  margin: 0;
  font-size: 1.5714rem;
  font-weight: 800;
  color: var(--brand-primary);
  line-height: 1.25;
  letter-spacing: -0.02em;
}

.onb-sub {
  margin: 0;
  font-size: 0.8571rem;
  color: var(--text-secondary);
  line-height: 1.45;
  max-width: 21rem;
}

.zalo-btn {
  width: 100%;
  border-radius: 0.8571rem;
  font-weight: 700;
  background: var(--zalo-500);
  border-color: var(--zalo-500);
  color: var(--color-white);
  box-shadow: var(--m-card-shadow);
  transition: transform 160ms var(--spring-bounce);
}

.zalo-btn:active:not(:disabled) {
  transform: scale(0.98);
}

.zalo-btn:hover:not(:disabled) {
  background: var(--zalo-600);
  border-color: var(--zalo-600);
}

.zalo-bubble {
  width: 1.7143rem;
  height: 1.5rem;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.zalo-bubble-svg {
  width: 100%;
  height: 100%;
}

.divider-or {
  text-align: center;
  position: relative;
  font-size: 0.7857rem;
  color: var(--text-muted);
}

.divider-or::before {
  content: '';
  position: absolute;
  left: 0;
  right: 0;
  top: 50%;
  height: 0.0714rem;
  background: var(--border-color);
}

.divider-or span {
  position: relative;
  background: var(--bg-surface);
  padding: 0 0.6429rem;
}

.onb-fields {
  display: flex;
  flex-direction: column;
  gap: 0.6429rem;
}

.onb-field-wrap {
  position: relative;
  display: flex;
  align-items: center;
}

.onb-field-ico {
  position: absolute;
  left: 0.8571rem;
  color: var(--brand-primary);
  pointer-events: none;
  z-index: 1;
}

.onb-input {
  width: 100%;
  padding-left: 2.5rem;
  border-radius: 0.8571rem;
  background: var(--bg-surface);
  border-color: var(--border-color);
}

.onb-input:focus {
  background: var(--bg-surface);
  border-color: var(--brand-primary);
  box-shadow: none;
}

.consent-box {
  align-items: center;
  font-size: 0.8214rem;
  color: var(--text-secondary);
  line-height: 1.4;
  padding: 0.1429rem 0.1429rem;
}

.consent-box input[type='checkbox'] {
  accent-color: var(--brand-primary);
}

.onb-submit {
  border-radius: 0.8571rem;
  font-weight: 700;
  box-shadow: var(--m-card-shadow);
  transition: transform 160ms var(--spring-bounce);
}

.onb-submit:active:not(:disabled) {
  transform: scale(0.98);
}
</style>
