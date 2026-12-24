<script setup>
import { computed } from 'vue'
import { Clock, Package, Receipt, ShoppingBag, ShoppingCart, Store, TicketCheck } from 'lucide-vue-next'
import WorkspaceLayout from '@/components/layout/WorkspaceLayout.vue'
import EnterpriseProvisionGate from '@/components/workspace/EnterpriseProvisionGate.vue'
import { VSelect, VStatus } from '@/components/ui'
import { useI18n } from '@/i18n'
import { activeStores, activeTenant, selectStore, workspaceStore } from '@/stores/workspace.store'
import PosCheckoutView from './PosCheckoutView.vue'
import PosRedeemVerifyView from './PosRedeemVerifyView.vue'
import PosBillsRefundView from './PosBillsRefundView.vue'
import PosInventoryView from './PosInventoryView.vue'
import PosShiftsView from './PosShiftsView.vue'
import PortalOrdersView from '../merchant-portal/PortalOrdersView.vue'

defineProps({
  embedded: { type: Boolean, default: false },
})

const { t } = useI18n()

const navItems = computed(() => [
  { key: 'checkout', label: t('nav.checkout'), icon: ShoppingCart, group: t('nav.grpCounter') },
  { key: 'online_orders', label: t('nav.posOrders'), icon: ShoppingBag, group: t('nav.grpCounter') },
  { key: 'redeem', label: t('nav.redeem'), icon: TicketCheck, group: t('nav.grpCounter') },
  { key: 'bills', label: t('nav.bills'), icon: Receipt, group: t('nav.grpDocsStock') },
  { key: 'inventory', label: t('nav.inventory'), icon: Package, group: t('nav.grpDocsStock') },
  { key: 'shifts', label: t('nav.shifts'), icon: Clock, group: t('nav.grpDocsStock') },
])

const storeOptions = computed(() =>
  activeStores.value.map((s) => ({
    label: s.name,
    sub: s.code,
    value: s.id,
  }))
)

const activeStoreName = computed(() => {
  const found = activeStores.value.find((s) => s.id === workspaceStore.activeStoreId)
  return found?.name || activeStores.value[0]?.name || t('layout.cashierScopeFallback')
})

function onStoreChange(storeId) {
  selectStore(storeId)
}
</script>

<template>
  <WorkspaceLayout
    area-key="pos"
    :area-label="t('layout.areaPos')"
    :role-name="t('layout.rolePos')"
    :role-sub-label="activeStoreName"
    role-code="NV"
    :nav-items="navItems"
    :active-key="workspaceStore.posSubTab"
    :embedded="embedded"
    @update:active-key="workspaceStore.posSubTab = $event"
  >
    <template #context>
      <VStatus v-if="!activeTenant" tone="warning" size="sm" dot>
        {{ t('workspace.gate.unassignedBadge') }}
      </VStatus>
      <div v-else class="store-ctx">
        <VSelect
          size="sm"
          :prefix-icon="Store"
          :model-value="workspaceStore.activeStoreId || ''"
          :options="storeOptions"
          :placeholder="t('layout.branchPlaceholder')"
          @update:model-value="onStoreChange"
        />
      </div>
    </template>

    <EnterpriseProvisionGate v-if="!activeTenant" mode="pos" />
    <PosCheckoutView v-else-if="workspaceStore.posSubTab === 'checkout'" />
    <PortalOrdersView v-else-if="workspaceStore.posSubTab === 'online_orders'" mode="pos" />
    <PosRedeemVerifyView v-else-if="workspaceStore.posSubTab === 'redeem'" />
    <PosBillsRefundView v-else-if="workspaceStore.posSubTab === 'bills'" />
    <PosShiftsView v-else-if="workspaceStore.posSubTab === 'shifts'" />
    <PosInventoryView v-else-if="workspaceStore.posSubTab === 'inventory'" />
  </WorkspaceLayout>
</template>

<style scoped>
.store-ctx {
  width: 15.3571rem;
  max-width: 100%;
  min-width: 0;
}

@media (max-width: 42.5rem) {
  .store-ctx {
    width: clamp(7.5714rem, 35vw, 11.7857rem);
  }
}
</style>
