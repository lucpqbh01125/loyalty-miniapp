<script setup>
import { computed } from 'vue'
import { Building2, Globe2, PlugZap, ShieldCheck } from 'lucide-vue-next'
import WorkspaceLayout from '@/components/layout/WorkspaceLayout.vue'
import { VStatus } from '@/components/ui'
import { useI18n } from '@/i18n'
import { workspaceStore } from '@/stores/workspace.store'
import PlatformOverviewView from './PlatformOverviewView.vue'
import PlatformTenantsView from './PlatformTenantsView.vue'
import PlatformPosHubView from './PlatformPosHubView.vue'
import PlatformAuditHealthView from './PlatformAuditHealthView.vue'

const { t } = useI18n()

const navItems = computed(() => [
  {
    key: 'overview',
    label: t('platform.nav.overview'),
    icon: Globe2,
    group: t('platform.nav.grpControl'),
  },
  {
    key: 'tenants',
    label: t('platform.nav.tenants'),
    icon: Building2,
    group: t('platform.nav.grpControl'),
  },
  {
    key: 'pos_hub',
    label: t('platform.nav.posHub'),
    icon: PlugZap,
    group: t('platform.nav.grpOps'),
  },
  {
    key: 'audit_health',
    label: t('platform.nav.auditHealth'),
    icon: ShieldCheck,
    group: t('platform.nav.grpOps'),
  },
])
</script>

<template>
  <WorkspaceLayout
    area-key="platform"
    :area-label="t('layout.areaPlatform')"
    :role-name="t('layout.rolePlatform')"
    :role-sub-label="t('layout.platformScopeSub')"
    role-code="PA"
    :nav-items="navItems"
    :active-key="workspaceStore.platformSection"
    @update:active-key="workspaceStore.platformSection = $event"
  >
    <template #context>
      <div class="platform-ctx-badge">
        <VStatus tone="indigo" size="sm" dot>
          {{ t('platform.masterControlBadge') }}
        </VStatus>
      </div>
    </template>

    <PlatformOverviewView v-if="workspaceStore.platformSection === 'overview'" />
    <PlatformTenantsView v-else-if="workspaceStore.platformSection === 'tenants'" />
    <PlatformPosHubView v-else-if="workspaceStore.platformSection === 'pos_hub'" />
    <PlatformAuditHealthView v-else-if="workspaceStore.platformSection === 'audit_health'" />
  </WorkspaceLayout>
</template>

<style scoped>
.platform-ctx-badge {
  display: inline-flex;
  align-items: center;
}

@media (max-width: 42.5rem) {
  .platform-ctx-badge {
    display: none;
  }
}
</style>
