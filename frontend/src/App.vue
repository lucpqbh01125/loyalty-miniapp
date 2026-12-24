<script setup>
import { computed, onMounted, watch } from 'vue'
import { useRoute } from 'vue-router'
import UnifiedWorkspaceBar from '@/components/workspace/UnifiedWorkspaceBar.vue'
import SplitViewContainer from '@/components/workspace/SplitViewContainer.vue'
import ZaloConnectModal from '@/components/workspace/ZaloConnectModal.vue'
import BaseToastStack from '@/components/base/BaseToastStack.vue'
import NotificationCenterModal from '@/components/notification/NotificationCenterModal.vue'
import { Loader2 } from 'lucide-vue-next'
import { API_BASE } from '@/api/http.client'
import {
  bootstrapWorkspace,
  saveZaloCustomerSession,
  selectCustomerPersona,
  workspaceStore,
} from '@/stores/workspace.store'
import {
  detectZaloMiniAppRuntime,
  isNativeZaloMiniAppMode,
  loginWithZaloMiniAppSdk,
} from '@/services/zalo.bridge'
import { useRealtimeSync } from '@/composables/useRealtimeSync'
import { clearMiniAppToasts } from '@/services/miniappNotification.service'
import { useI18n } from '@/i18n'

const VALID_PORTAL_SECTIONS = new Set([
  'overview',
  'members',
  'points_rules',
  'rewards_campaigns',
  'catalog_inventory',
  'workflows',
  'whitelabel',
  'api_audit',
])

const VALID_POS_TABS = new Set(['checkout', 'redeem', 'bills', 'inventory', 'shifts'])
const VALID_PLATFORM_SECTIONS = new Set(['overview', 'tenants', 'pos_hub', 'audit_health'])

const route = useRoute()
const { t } = useI18n()
const nativeZalo = isNativeZaloMiniAppMode()
const showWebToastStack = computed(
  () => !nativeZalo && (route.path !== '/app' || workspaceStore.isSplitView)
)
useRealtimeSync()

watch(
  () => route.path,
  () => {
    clearMiniAppToasts()
  }
)

function retryBootstrap() {
  bootstrapWorkspace()
}

function applyQueryState() {
  if (route.query.split === '1') {
    workspaceStore.isSplitView = true
  }
  if (route.query.zalo === '1') {
    workspaceStore.showZaloModal = true
  }
  if (route.query.collapsed === '1') {
    workspaceStore.sidebarCollapsed = true
  }
  if (typeof route.query.section === 'string') {
    if (route.path === '/platform' && VALID_PLATFORM_SECTIONS.has(route.query.section)) {
      workspaceStore.platformSection = route.query.section
    } else if (VALID_PORTAL_SECTIONS.has(route.query.section)) {
      workspaceStore.portalSection = route.query.section
    }
  }
  if (typeof route.query.tab === 'string' && VALID_POS_TABS.has(route.query.tab)) {
    workspaceStore.posSubTab = route.query.tab
  }
}

watch(() => route.query, applyQueryState)

onMounted(async () => {
  applyQueryState()
  await bootstrapWorkspace()
  if (route.query.guest === '1') {
    await selectCustomerPersona({ guestMode: true })
  } else if (detectZaloMiniAppRuntime() && !workspaceStore.zaloProfile) {
    try {
      const res = await loginWithZaloMiniAppSdk(workspaceStore.activeTenantId)
      if (res.mode === 'zmp_sdk' && res.data?.token) {
        saveZaloCustomerSession({
          token: res.data.token,
          tenantId: res.data.tenant_id,
          member: res.data.member,
          zaloProfile: res.data.zalo_profile,
        })
      }
    } catch {
      // User declined Zalo permission or SDK unavailable: fallback gracefully to Consent screen
    }
  }
})
</script>

<template>
  <div class="app-root">
    <UnifiedWorkspaceBar v-if="!nativeZalo" />

    <div v-if="!workspaceStore.initialized && route.name !== 'ZaloCallback'" class="boot-stage">
      <div v-if="workspaceStore.bootError" class="boot-error-card">
        <div class="boot-error-title">{{ t('workspace.boot.connectErrorTitle') }}</div>
        <p class="boot-error-msg">{{ workspaceStore.bootError }}</p>
        <div class="boot-error-api">API: {{ API_BASE }}</div>
        <p class="boot-error-hint">
          {{ t('workspace.boot.zaloDomainHint') }}
        </p>
        <button
          type="button"
          class="btn btn-primary"
          :disabled="workspaceStore.loading"
          @click="retryBootstrap()"
        >
          {{
            workspaceStore.loading
              ? t('workspace.boot.reconnecting')
              : t('workspace.boot.retryConnect')
          }}
        </button>
      </div>
      <div v-else class="boot-loader-card">
        <Loader2 :size="22" class="boot-spin" />
        <span>{{ t('workspace.boot.loadingApp') }}</span>
      </div>
    </div>

    <template v-else>
      <SplitViewContainer v-if="workspaceStore.isSplitView && route.name !== 'ZaloCallback'" />
      <router-view v-else />
    </template>

    <ZaloConnectModal
      :open="workspaceStore.showZaloModal"
      @close="workspaceStore.showZaloModal = false"
    />
    <NotificationCenterModal />
    <BaseToastStack v-if="showWebToastStack" />
  </div>
</template>

<style scoped>
.app-root {
  min-height: 100vh;
  display: flex;
  flex-direction: column;
  background: var(--bg-canvas);
}

.boot-stage {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 1.7143rem 1.1429rem;
}

.boot-loader-card {
  display: inline-flex;
  align-items: center;
  gap: 0.7143rem;
  padding: 1rem 1.4286rem;
  border-radius: var(--radius-full);
  background: var(--bg-surface);
  border: 0.1071rem solid var(--border-color);
  box-shadow: var(--shadow-card);
  color: var(--text-secondary);
  font-size: 0.9643rem;
  font-weight: 700;
}

.boot-spin {
  color: var(--primary-600);
  animation: boot-rotate 0.85s linear infinite;
}

@keyframes boot-rotate {
  to {
    transform: rotate(360deg);
  }
}

.boot-error-card {
  width: 100%;
  max-width: 27.1429rem;
  background: var(--bg-surface);
  border: 0.1071rem solid var(--border-color);
  border-radius: var(--radius-xl);
  padding: 1.4286rem;
  box-shadow: var(--shadow-card);
  display: flex;
  flex-direction: column;
  gap: 0.7143rem;
}

.boot-error-title {
  font-size: 1.0714rem;
  font-weight: 700;
  color: var(--text-primary);
}

.boot-error-msg {
  margin: 0;
  font-size: 0.9286rem;
  line-height: 1.5;
  color: var(--danger);
  word-break: break-word;
}

.boot-error-api {
  padding: 0.5714rem 0.7143rem;
  border-radius: var(--radius-sm);
  background: var(--bg-subtle);
  border: 0.0714rem solid var(--border-subtle);
  font-family: var(--font-mono);
  font-size: 0.8214rem;
  color: var(--text-secondary);
  word-break: break-all;
}

.boot-error-hint {
  margin: 0;
  font-size: 0.8571rem;
  line-height: 1.5;
  color: var(--text-secondary);
}
</style>
