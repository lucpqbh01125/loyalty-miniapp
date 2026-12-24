<script setup>
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import {
  Columns2,
  Globe,
  Laptop,
  Plus,
  RotateCcw,
  ShieldCheck,
  Smartphone,
  Snowflake,
  Store,
  UserCheck,
} from 'lucide-vue-next'
import { ROLE_TABS, ROLES, getTierLabel } from '@/constants'
import PrimeraBrandMark from '@/components/base/PrimeraBrandMark.vue'
import { useSeasonalTheme } from '@/composables/useSeasonalTheme'
import { useI18n } from '@/i18n'
import {
  activeSampleMembers,
  resetAllDemoData,
  selectCustomerPersona,
  selectTenant,
  workspaceStore,
} from '@/stores/workspace.store'
import NewTenantModal from './NewTenantModal.vue'

const router = useRouter()
const { locale, setLocale, t } = useI18n()
const { isChristmasSeason, toggleChristmasTheme } = useSeasonalTheme()
const showNewTenantModal = ref(false)

function toggleLocale() {
  setLocale(locale.value === 'vi' ? 'en' : 'vi')
}

const roleLabels = computed(() => ({
  [ROLES.CUSTOMER]: t('sysbar.miniApp'),
  [ROLES.STAFF_POS]: t('sysbar.posStaff'),
  [ROLES.MERCHANT_ADMIN]: t('sysbar.adminPortal'),
  [ROLES.PLATFORM_ADMIN]: t('sysbar.platformAdmin'),
}))

function chooseRole(tab) {
  workspaceStore.isSplitView = false
  workspaceStore.activeRole = tab.key
  router.push(tab.route)
}

function toggleSplitView() {
  workspaceStore.isSplitView = !workspaceStore.isSplitView
  if (!workspaceStore.isSplitView) {
    const activeTab = ROLE_TABS.find((t) => t.key === workspaceStore.activeRole) || ROLE_TABS[0]
    router.push(activeTab.route)
  }
}

async function onPersonaChange(event) {
  const val = event.target.value
  if (val === '__GUEST__') {
    await selectCustomerPersona({ guestMode: true })
  } else {
    await selectCustomerPersona({ memberId: val, guestMode: false })
  }
}

function onKeyDown(e) {
  const tag = (e.target?.tagName || '').toLowerCase()
  if (
    tag === 'input' ||
    tag === 'textarea' ||
    tag === 'select' ||
    e.ctrlKey ||
    e.metaKey ||
    e.altKey
  ) {
    return
  }
  if (e.key === '1') chooseRole(ROLE_TABS[0])
  if (e.key === '2') chooseRole(ROLE_TABS[1])
  if (e.key === '3') chooseRole(ROLE_TABS[2])
  if (e.key === '4') chooseRole(ROLE_TABS[3])
}

onMounted(() => {
  window.addEventListener('keydown', onKeyDown)
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKeyDown)
})
</script>

<template>
  <header class="sys-bar">
    <!-- Left: Brand + Tenant Switcher -->
    <div class="sys-group">
      <div class="sys-brand">
        <PrimeraBrandMark size="sm" />
        <span class="sys-title">PrimeraLabs Loyalty</span>
      </div>

      <div class="sys-seg" role="group" :aria-label="t('sysbar.selectTenantAria')">
        <button
          v-for="tenant in workspaceStore.tenants"
          :key="tenant.id"
          type="button"
          class="sys-btn"
          :class="{ active: tenant.id === workspaceStore.activeTenantId }"
          @click="selectTenant(tenant.id)"
        >
          <span
            class="tenant-dot"
            :style="{
              background: tenant.whitelabel_config?.primary_color || 'var(--violet-500)',
            }"
          />
          <span class="tenant-name" :title="tenant.whitelabel_config?.brand_name || tenant.name">
            {{ tenant.whitelabel_config?.brand_name || tenant.name }}
          </span>
        </button>
        <button
          type="button"
          class="sys-btn sys-add"
          :title="t('sysbar.createTenantTitle')"
          @click="showNewTenantModal = true"
        >
          <Plus :size="12" />
          <span>{{ t('sysbar.addTenant') }}</span>
        </button>
      </div>
    </div>

    <!-- Center: 3-Role Switcher -->
    <nav class="sys-seg" :aria-label="t('sysbar.switchWorkspaceAria')">
      <button
        v-for="tab in ROLE_TABS"
        :key="tab.key"
        type="button"
        class="sys-role-btn"
        :class="{ active: !workspaceStore.isSplitView && workspaceStore.activeRole === tab.key }"
        :aria-current="
          !workspaceStore.isSplitView && workspaceStore.activeRole === tab.key ? 'page' : undefined
        "
        @click="chooseRole(tab)"
      >
        <Smartphone v-if="tab.key === ROLES.CUSTOMER" :size="13" />
        <Store v-else-if="tab.key === ROLES.STAFF_POS" :size="13" />
        <ShieldCheck v-else-if="tab.key === ROLES.PLATFORM_ADMIN" :size="13" />
        <Laptop v-else :size="13" />
        <span>{{ roleLabels[tab.key] || tab.shortLabel }}</span>
        <kbd class="sys-keycap">{{ tab.shortcut }}</kbd>
      </button>
    </nav>

    <!-- Right: Seasonal + Zalo Connection + Customer Persona + Split-View + Reset -->
    <div class="sys-group sys-right">
      <button
        type="button"
        class="sys-xmas-pill"
        :class="{ active: isChristmasSeason }"
        :aria-pressed="isChristmasSeason"
        :title="
          isChristmasSeason
            ? t('seasonal.christmas.toggleOnTitle')
            : t('seasonal.christmas.toggleOffTitle')
        "
        @click="toggleChristmasTheme()"
      >
        <Snowflake :size="12" />
        <span>{{ t('seasonal.christmas.pillLabel') }}</span>
      </button>

      <button
        type="button"
        class="sys-action"
        :class="{ connected: Boolean(workspaceStore.zaloProfile) }"
        :title="t('layout.zaloCenter')"
        @click="workspaceStore.showZaloModal = true"
      >
        <span class="z-badge">Z</span>
        <span>{{
          workspaceStore.zaloProfile ? workspaceStore.zaloProfile.name : t('sysbar.connectZalo')
        }}</span>
      </button>

      <div class="sys-persona">
        <UserCheck :size="13" />
        <select
          class="sys-persona-select"
          :aria-label="t('sysbar.customerPersonaAria')"
          :value="workspaceStore.isGuestMode ? '__GUEST__' : workspaceStore.activeMemberId || ''"
          @change="onPersonaChange"
        >
          <option value="__GUEST__">{{ t('sysbar.guestPersona') }}</option>
          <option v-for="m in activeSampleMembers" :key="m.id" :value="m.id">
            {{ m.full_name.split(' ').slice(-1)[0] }} · {{ getTierLabel(m.tier) }}
          </option>
        </select>
      </div>

      <button
        type="button"
        class="sys-action"
        :class="{ 'split-active': workspaceStore.isSplitView }"
        @click="toggleSplitView()"
      >
        <Columns2 :size="13" />
        <span>{{ t('sysbar.splitView') }}</span>
      </button>

      <button
        type="button"
        class="sys-action"
        :aria-label="t('sysbar.switchLangAria')"
        :title="t('sysbar.switchLangAria')"
        @click="toggleLocale()"
      >
        <Globe :size="13" />
        <span>{{ locale === 'en' ? 'EN' : 'VI' }}</span>
      </button>

      <button
        type="button"
        class="sys-icon-btn"
        :disabled="workspaceStore.loading"
        :aria-label="t('sysbar.resetDemo')"
        :title="t('sysbar.resetDemo')"
        @click="resetAllDemoData()"
      >
        <RotateCcw :size="13" />
      </button>
    </div>

    <NewTenantModal :open="showNewTenantModal" @close="showNewTenantModal = false" />
  </header>
</template>

<style scoped>
.sys-bar {
  position: sticky;
  top: 0;
  z-index: 120;
  min-height: var(--sysbar-height);
  background: var(--workspace-bar-bg);
  color: var(--slate-200);
  padding: 0.4286rem 1.1429rem;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.7143rem;
  flex-wrap: wrap;
  border-bottom: 0.0714rem solid var(--slate-800);
}

.sys-group {
  display: flex;
  align-items: center;
  gap: 0.7143rem;
  flex-wrap: wrap;
}

.sys-brand {
  display: inline-flex;
  align-items: center;
  gap: 0.5714rem;
}

.sys-title {
  font-size: 0.8929rem;
  font-weight: 700;
  color: var(--slate-50);
  letter-spacing: -0.01em;
  white-space: nowrap;
}

.sys-seg {
  display: inline-flex;
  align-items: center;
  gap: 0.1429rem;
  background: var(--slate-800);
  border: 0.0714rem solid var(--slate-700);
  padding: 0.1429rem;
  border-radius: var(--radius-md);
}

.sys-btn,
.sys-role-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
  height: 1.8571rem;
  padding: 0 0.5714rem;
  border: none;
  border-radius: var(--radius-sm);
  background: transparent;
  color: var(--slate-400);
  font-size: 0.8214rem;
  font-weight: 600;
  cursor: pointer;
  white-space: nowrap;
  transition:
    background-color 140ms ease,
    color 140ms ease;
}

.sys-btn:hover,
.sys-role-btn:hover {
  color: var(--slate-50);
  background: var(--alpha-white-6);
}

.sys-btn.active {
  background: var(--color-white);
  color: var(--slate-900);
}

.sys-role-btn.active {
  background: var(--primary-600);
  color: var(--color-white);
}

.tenant-dot {
  width: 0.5rem;
  height: 0.5rem;
  border-radius: var(--radius-full);
  flex-shrink: 0;
}

.tenant-name {
  max-width: 11.5rem;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.sys-keycap {
  font-family: var(--font-mono);
  font-size: 0.7143rem;
  padding: 0 0.2857rem;
  border-radius: 0.2857rem;
  background: var(--alpha-white-14);
  color: inherit;
}

.sys-action {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
  height: 2rem;
  padding: 0 0.7143rem;
  border-radius: var(--radius-sm);
  border: 0.0714rem solid var(--slate-700);
  background: var(--slate-800);
  color: var(--slate-200);
  font-size: 0.8214rem;
  font-weight: 600;
  cursor: pointer;
  white-space: nowrap;
  transition:
    background-color 140ms ease,
    border-color 140ms ease;
}

.sys-action:hover {
  background: var(--slate-700);
  color: var(--color-white);
}

.sys-action.connected {
  border-color: var(--emerald-550);
  background: var(--glow-emerald-soft);
  color: var(--emerald-150);
}

.sys-action.split-active {
  background: var(--primary-600);
  border-color: var(--primary-600);
  color: var(--color-white);
}

.z-badge {
  width: 1.1429rem;
  height: 1.1429rem;
  border-radius: 0.2857rem;
  background: var(--zalo-500);
  color: var(--color-white);
  font-size: 0.7143rem;
  font-weight: 800;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.sys-persona {
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
  height: 2rem;
  padding: 0 0.5714rem;
  border-radius: var(--radius-sm);
  border: 0.0714rem solid var(--slate-700);
  background: var(--slate-800);
  color: var(--slate-400);
}

.sys-persona-select {
  background: transparent;
  border: none;
  color: var(--slate-50);
  font-size: 0.8214rem;
  font-weight: 600;
  max-width: 9.4286rem;
  outline: none;
  cursor: pointer;
}

.sys-persona-select option {
  color: var(--slate-900);
}

.sys-icon-btn {
  width: 2rem;
  height: 2rem;
  border-radius: var(--radius-sm);
  border: 0.0714rem solid var(--slate-700);
  background: var(--slate-800);
  color: var(--slate-300);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
}

.sys-icon-btn:hover {
  background: var(--slate-700);
  color: var(--color-white);
}

.sys-xmas-pill {
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
  height: 2rem;
  padding: 0 0.6429rem;
  border-radius: var(--radius-full);
  border: 0.0714rem solid var(--slate-700);
  background: var(--slate-800);
  color: var(--slate-300);
  font-size: 0.7857rem;
  font-weight: 700;
  cursor: pointer;
  white-space: nowrap;
  transition: all 140ms ease;
}

.sys-xmas-pill.active {
  border-color: var(--xmas-berry-600);
  background: var(--xmas-banner-gradient);
  color: var(--color-white);
}

.sys-xmas-pill:hover {
  filter: brightness(1.08);
}

@media (max-width: 85rem) {
  .sys-bar {
    height: var(--sysbar-height);
    padding: 0.4286rem 0.7143rem;
    gap: 0.5714rem;
    flex-wrap: nowrap;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .sys-bar::-webkit-scrollbar {
    display: none;
  }
  .sys-group,
  .sys-seg {
    flex-wrap: nowrap;
    flex-shrink: 0;
  }
  .sys-keycap {
    display: none;
  }
}

@media (max-width: 40rem) {
  .sys-title {
    display: none;
  }
}
</style>
