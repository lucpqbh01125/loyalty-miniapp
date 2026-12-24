<script setup>
import { computed } from 'vue'
import { BarChart3, BookOpenCheck, Code2, Gift, Package, Palette, ShoppingBag, Users } from 'lucide-vue-next'
import WorkspaceLayout from '@/components/layout/WorkspaceLayout.vue'
import EnterpriseProvisionGate from '@/components/workspace/EnterpriseProvisionGate.vue'
import { VStatus } from '@/components/ui'
import { getPlanLabel } from '@/constants'
import { useI18n } from '@/i18n'
import { activeStores, activeTenant, workspaceStore } from '@/stores/workspace.store'
import PortalOverviewView from './PortalOverviewView.vue'
import PortalMembersView from './PortalMembersView.vue'
import PortalPointsRulesView from './PortalPointsRulesView.vue'
import PortalRewardsCampaignsView from './PortalRewardsCampaignsView.vue'
import PortalCatalogInventoryView from './PortalCatalogInventoryView.vue'
import PortalWhiteLabelView from './PortalWhiteLabelView.vue'
import PortalOrdersView from './PortalOrdersView.vue'
import PortalWorkflowsView from './PortalWorkflowsView.vue'
import PortalApiAuditView from './PortalApiAuditView.vue'

const { t } = useI18n()

const navItems = computed(() => [
  { key: 'overview', label: t('nav.overview'), icon: BarChart3, group: t('nav.grpAnalytics') },
  { key: 'members', label: t('nav.members'), icon: Users, group: t('nav.grpAnalytics') },
  {
    key: 'points_rules',
    label: t('nav.pointsRules'),
    icon: BookOpenCheck,
    group: t('nav.grpLoyalty'),
  },
  {
    key: 'rewards_campaigns',
    label: t('nav.rewardsCampaigns'),
    icon: Gift,
    group: t('nav.grpLoyalty'),
  },
  {
    key: 'catalog_inventory',
    label: t('nav.catalogInventory'),
    icon: Package,
    group: t('nav.grpLoyalty'),
  },
  // {
  //   key: 'workflows',
  //   label: t('nav.workflows'),
  //   icon: GitBranch,
  //   group: t('nav.grpLoyalty'),
  // },
  { key: 'whitelabel', label: t('nav.whitelabel'), icon: Palette, group: t('nav.grpBrand') },
  { key: 'orders', label: t('nav.orders'), icon: ShoppingBag, group: t('nav.grpBrand') },
  { key: 'api_audit', label: t('nav.apiAudit'), icon: Code2, group: t('nav.grpBrand') },
])
</script>

<template>
  <WorkspaceLayout
    area-key="portal"
    :area-label="t('layout.areaAdmin')"
    :role-name="t('layout.roleAdmin')"
    :role-sub-label="t('layout.ownerScopeSub', { count: activeStores.length })"
    role-code="AD"
    :nav-items="navItems"
    :active-key="workspaceStore.portalSection"
    @update:active-key="workspaceStore.portalSection = $event"
  >
    <template #context>
      <div class="portal-plan-ctx">
        <VStatus v-if="activeTenant" tone="orange" size="sm">
          {{
            t('layout.planSummary', {
              plan: getPlanLabel(activeTenant?.saas_plan || 'BUSINESS'),
              count: activeStores.length,
            })
          }}
        </VStatus>
        <VStatus v-else tone="warning" size="sm" dot>
          {{ t('workspace.gate.unassignedBadge') }}
        </VStatus>
      </div>
    </template>

    <EnterpriseProvisionGate v-if="!activeTenant" mode="portal" />
    <PortalOverviewView v-else-if="workspaceStore.portalSection === 'overview'" />
    <PortalMembersView v-else-if="workspaceStore.portalSection === 'members'" />
    <PortalPointsRulesView v-else-if="workspaceStore.portalSection === 'points_rules'" />
    <PortalRewardsCampaignsView v-else-if="workspaceStore.portalSection === 'rewards_campaigns'" />
    <PortalCatalogInventoryView v-else-if="workspaceStore.portalSection === 'catalog_inventory'" />
    <PortalWorkflowsView v-else-if="workspaceStore.portalSection === 'workflows'" />
    <PortalWhiteLabelView v-else-if="workspaceStore.portalSection === 'whitelabel'" />
    <PortalOrdersView v-else-if="workspaceStore.portalSection === 'orders'" />
    <PortalWhiteLabelView
      v-else-if="workspaceStore.portalSection === 'appConfig'"
      initial-sub-tab="order_config"
    />
    <PortalApiAuditView v-else-if="workspaceStore.portalSection === 'api_audit'" />
  </WorkspaceLayout>
</template>

<style scoped>
.portal-plan-ctx {
  display: inline-flex;
  align-items: center;
}

@media (max-width: 42.5rem) {
  .portal-plan-ctx {
    display: none;
  }
}
</style>
