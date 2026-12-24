<script setup>
import { computed, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { AlertCircle, Loader2 } from 'lucide-vue-next'
import { authApi } from '@/api'
import { ROLES } from '@/constants'
import { useI18n } from '@/i18n'
import { saveZaloCustomerSession, workspaceStore } from '@/stores/workspace.store'
import { notify } from '@/services/miniappNotification.service'

const route = useRoute()
const router = useRouter()
const { t } = useI18n()
const statusText = computed(() => t('workspace.callback.verifying'))
const errorText = ref('')

onMounted(async () => {
  const code = route.query.code ? String(route.query.code) : ''
  const state = route.query.state ? String(route.query.state) : ''
  const errDesc = route.query.error_description || route.query.error

  if (errDesc) {
    errorText.value = t('workspace.callback.denied', { error: String(errDesc) })
    return
  }

  if (!code || !state) {
    errorText.value = t('workspace.callback.missingParams')
    return
  }

  try {
    const res = await authApi.exchangeZalo({
      code,
      state,
      tenant_id: workspaceStore.activeTenantId || undefined,
    })
    const data = res.data || {}
    saveZaloCustomerSession({
      token: data.token,
      tenantId: data.tenant_id,
      member: data.member,
      zaloProfile: data.zalo_profile,
    })
    workspaceStore.activeRole = ROLES.CUSTOMER
    notify.success({
      title: t('workspace.callback.loginSuccessTitle'),
      message: data.zalo_profile?.name || data.member?.full_name || t('common.member'),
      actionKey: 'zalo:oauth-callback',
    })
    router.replace('/app')
  } catch (err) {
    errorText.value = err.message || t('workspace.callback.exchangeFailed')
  }
})
</script>

<template>
  <div class="cb-wrap">
    <div class="info-card cb-card">
      <div class="cb-badge" :class="{ err: Boolean(errorText) }">
        <AlertCircle v-if="errorText" :size="22" />
        <Loader2 v-else :size="22" class="cb-spin" />
      </div>
      <h2 class="cb-title">Zalo OAuth Callback (Miniappdemo089)</h2>
      <p v-if="!errorText" class="cb-status">{{ statusText }}</p>
      <div v-else class="err-box">
        <p class="err-text">{{ errorText }}</p>
        <button
          type="button"
          class="btn btn-primary btn-touch btn-tactile"
          style="width: 100%"
          @click="router.replace('/app')"
        >
          {{ t('workspace.callback.backToApp') }}
        </button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.cb-wrap {
  min-height: 70dvh;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: var(--space-5);
  background: var(--mobile-canvas);
}

.cb-card {
  max-width: 31.4286rem;
  width: 100%;
  text-align: center;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.8571rem;
  padding: var(--space-6);
}

.cb-badge {
  width: 3.4286rem;
  height: 3.4286rem;
  border-radius: var(--radius-lg);
  background: var(--primary-50);
  color: var(--primary-600);
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.cb-badge.err {
  background: var(--rose-50);
  color: var(--rose-600);
}

.cb-spin {
  animation: cb-rot 0.9s linear infinite;
}

@keyframes cb-rot {
  to {
    transform: rotate(360deg);
  }
}

.cb-title {
  margin: 0;
  font-size: var(--text-lg);
  font-weight: 800;
  color: var(--text-primary);
}

.cb-status {
  margin: 0;
  font-size: 0.9643rem;
  color: var(--text-secondary);
}

.err-box {
  width: 100%;
  background: var(--rose-50);
  border: 0.0714rem solid var(--rose-border);
  color: var(--rose-600);
  padding: 1rem;
  border-radius: var(--radius-lg);
  font-size: 0.9286rem;
  display: flex;
  flex-direction: column;
  gap: 0.8571rem;
}

.err-text {
  margin: 0;
  line-height: 1.45;
}
</style>
