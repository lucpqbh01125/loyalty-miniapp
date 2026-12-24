<script setup>
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import {
  Bell,
  ChevronDown,
  ChevronRight,
  Columns2,
  Laptop,
  Menu,
  PanelLeftClose,
  PanelLeftOpen,
  RotateCcw,
  ShieldCheck,
  Smartphone,
  Snowflake,
  Store,
} from 'lucide-vue-next'
import NotificationBellPanel from '@/components/notification/NotificationBellPanel.vue'
import { VLanguage } from '@/components/ui'
import { ROLES, getPlanLabel } from '@/constants'
import { useSeasonalTheme } from '@/composables/useSeasonalTheme'
import { useI18n } from '@/i18n'
import { notificationStore, unreadNotificationCount } from '@/stores/notification.store'
import { activeTenant, resetAllDemoData, workspaceStore } from '@/stores/workspace.store'

const props = defineProps({
  areaLabel: { type: String, required: true },
  currentTitle: { type: String, required: true },
  roleName: { type: String, required: true },
  roleSubLabel: { type: String, default: '' },
  roleCode: { type: String, default: 'AD' },
  collapsed: { type: Boolean, default: false },
  embedded: { type: Boolean, default: false },
})

const emit = defineEmits(['open-mobile-menu', 'toggle-collapse', 'select-home'])
const router = useRouter()
const { t } = useI18n()
const { isChristmasSeason, toggleChristmasTheme } = useSeasonalTheme()

const notifOpen = ref(false)
const userMenuOpen = ref(false)
const headerRightRef = ref(null)
const isRinging = ref(false)
let ringTimer = null

watch(
  () => notificationStore.bellPulse,
  () => {
    isRinging.value = true
    if (ringTimer) clearTimeout(ringTimer)
    ringTimer = setTimeout(() => {
      isRinging.value = false
    }, 650)
  }
)

function toggleNotif() {
  notifOpen.value = !notifOpen.value
  if (notifOpen.value) userMenuOpen.value = false
}

function toggleUserMenu() {
  userMenuOpen.value = !userMenuOpen.value
  if (userMenuOpen.value) notifOpen.value = false
}

function onClickOutside(event) {
  if (!headerRightRef.value) return
  if (!headerRightRef.value.contains(event.target)) {
    notifOpen.value = false
    userMenuOpen.value = false
  }
}

function switchArea(role, routePath) {
  userMenuOpen.value = false
  workspaceStore.isSplitView = false
  workspaceStore.activeRole = role
  router.push(routePath)
}

function openSplitView() {
  userMenuOpen.value = false
  workspaceStore.isSplitView = !workspaceStore.isSplitView
}

function openZaloCenter() {
  userMenuOpen.value = false
  workspaceStore.showZaloModal = true
}

function handleResetDemo() {
  userMenuOpen.value = false
  resetAllDemoData()
}

onMounted(() => {
  document.addEventListener('click', onClickOutside)
})

onBeforeUnmount(() => {
  document.removeEventListener('click', onClickOutside)
  if (ringTimer) clearTimeout(ringTimer)
})
</script>

<template>
  <header
    class="app-header"
    :class="{ embedded, 'has-context': Boolean($slots.context), 'is-xmas': isChristmasSeason }"
  >
    <!-- Left: sidebar fold toggle + breadcrumb -->
    <div class="header-left">
      <button
        type="button"
        class="mobile-menu-btn"
        :class="{ 'mobile-menu-btn--embedded': embedded }"
        :aria-label="t('layout.expandSidebar')"
        @click="emit('open-mobile-menu')"
      >
        <Menu :size="18" />
      </button>

      <button
        type="button"
        class="icon-btn desktop-toggle-btn"
        :aria-label="props.collapsed ? t('layout.expandSidebar') : t('layout.collapseSidebar')"
        :title="props.collapsed ? t('layout.expandSidebar') : t('layout.collapseSidebar')"
        @click="emit('toggle-collapse')"
      >
        <PanelLeftOpen v-if="props.collapsed" :size="17" />
        <PanelLeftClose v-else :size="17" />
      </button>

      <nav class="header-breadcrumb" aria-label="Breadcrumb">
        <button type="button" class="crumb-link" @click="emit('select-home')">
          {{ areaLabel }}
        </button>
        <ChevronRight :size="13" class="crumb-sep" />
        <span class="crumb-current" :title="currentTitle">{{ currentTitle }}</span>
      </nav>
    </div>

    <!-- Right: context + notifications + theme + Foxgo VLanguage + user dropdown -->
    <div ref="headerRightRef" class="header-right">
      <div v-if="$slots.context" class="header-context">
        <slot name="context" />
      </div>

      <span v-if="$slots.context" class="header-divider" aria-hidden="true" />

      <!-- Foxgo Notification Bell & Panel -->
      <div class="popover-anchor">
        <button
          type="button"
          class="icon-btn notif-btn"
          :class="{ 'is-open': notifOpen, 'is-ringing': isRinging }"
          :aria-label="t('notification.title')"
          :title="t('notification.title')"
          @click.stop="toggleNotif()"
        >
          <Bell :size="17" />
          <span v-if="unreadNotificationCount > 0" class="notif-badge">
            {{ unreadNotificationCount > 99 ? '99+' : unreadNotificationCount }}
          </span>
        </button>

        <NotificationBellPanel v-if="notifOpen" @close="notifOpen = false" />
      </div>

      <!-- Seasonal Christmas Toggle -->
      <button
        type="button"
        class="icon-btn xmas-toggle-btn"
        :class="{ 'is-active': isChristmasSeason }"
        :aria-pressed="isChristmasSeason"
        :aria-label="
          isChristmasSeason
            ? t('seasonal.christmas.toggleOnTitle')
            : t('seasonal.christmas.toggleOffTitle')
        "
        :title="
          isChristmasSeason
            ? t('seasonal.christmas.toggleOnTitle')
            : t('seasonal.christmas.toggleOffTitle')
        "
        @click="toggleChristmasTheme()"
      >
        <Snowflake :size="17" />
      </button>

      <!-- Foxgo i18n Language Switcher -->
      <VLanguage />

      <span class="header-divider" aria-hidden="true" />

      <!-- User Trigger & Dropdown -->
      <div class="popover-anchor">
        <button type="button" class="user-trigger" @click.stop="toggleUserMenu()">
          <span class="account-avatar">{{ roleCode }}</span>
          <div class="account-meta">
            <div class="account-role">{{ roleName }}</div>
            <div
              class="account-tenant"
              :title="
                !activeTenant && roleCode !== 'PA'
                  ? t('workspace.gate.unassignedBadge')
                  : roleSubLabel || activeTenant?.name || activeTenant?.code || 'Primera'
              "
            >
              {{
                !activeTenant && roleCode !== 'PA'
                  ? t('workspace.gate.unassignedBadge')
                  : roleSubLabel || activeTenant?.name || activeTenant?.code || 'Primera'
              }}
            </div>
          </div>
          <ChevronDown :size="13" class="user-chevron" />
        </button>

        <div v-if="userMenuOpen" class="fox-popover user-popover" role="menu">
          <div class="user-pop-head">
            <div class="user-pop-name">{{ roleName }}</div>
            <div class="user-pop-sub">
              <template v-if="!activeTenant && roleCode !== 'PA'">
                {{ t('workspace.gate.unassignedBadge') }}
              </template>
              <template v-else>
                {{ activeTenant?.name || 'PrimeraLabs Loyalty' }} ·
                <span>{{ getPlanLabel(activeTenant?.saas_plan || 'BUSINESS') }}</span>
              </template>
            </div>
          </div>

          <button
            type="button"
            class="pop-menu-item"
            @click="switchArea(ROLES.PLATFORM_ADMIN, '/platform')"
          >
            <ShieldCheck :size="14" />
            <span>{{ t('layout.switchPlatform') }}</span>
          </button>
          <button
            type="button"
            class="pop-menu-item"
            @click="switchArea(ROLES.MERCHANT_ADMIN, '/portal')"
          >
            <Laptop :size="14" />
            <span>{{ t('layout.switchAdmin') }}</span>
          </button>
          <button type="button" class="pop-menu-item" @click="switchArea(ROLES.STAFF_POS, '/pos')">
            <Store :size="14" />
            <span>{{ t('layout.switchPos') }}</span>
          </button>
          <button type="button" class="pop-menu-item" @click="switchArea(ROLES.CUSTOMER, '/app')">
            <Smartphone :size="14" />
            <span>{{ t('layout.switchApp') }}</span>
          </button>

          <div class="pop-divider" />

          <button type="button" class="pop-menu-item" @click="openSplitView()">
            <Columns2 :size="14" />
            <span>{{
              workspaceStore.isSplitView ? t('layout.splitOff') : t('layout.toggleSplit')
            }}</span>
          </button>
          <button type="button" class="pop-menu-item" @click="openZaloCenter()">
            <Bell :size="14" />
            <span>{{ t('layout.zaloCenter') }}</span>
          </button>
          <button type="button" class="pop-menu-item pop-menu-danger" @click="handleResetDemo()">
            <RotateCcw :size="14" />
            <span>{{ t('layout.resetData') }}</span>
          </button>
        </div>
      </div>
    </div>
  </header>
</template>

<style scoped>
.app-header {
  height: var(--header-height);
  min-height: var(--header-height);
  background: var(--bg-surface);
  border-bottom: 0.1429rem solid var(--border-subtle);
  padding: 0 1.2857rem;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.8571rem;
  position: sticky;
  top: var(--sysbar-height);
  z-index: 42;
}

.app-header.embedded {
  top: 0;
  padding: 0 1rem;
}

.header-left {
  display: flex;
  align-items: center;
  gap: 0.5714rem;
  flex: 1 1 auto;
  min-width: 2.5714rem;
  overflow: hidden;
}

.mobile-menu-btn {
  display: none;
  width: 2.5714rem;
  height: 2.5714rem;
  border-radius: 0.7143rem;
  border: 0.1429rem solid var(--border-color);
  background: var(--bg-surface);
  color: var(--text-primary);
  align-items: center;
  justify-content: center;
  cursor: pointer;
  flex-shrink: 0;
}

.icon-btn {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 2.4286rem;
  height: 2.4286rem;
  border: 0.1429rem solid transparent;
  background: transparent;
  border-radius: 0.7143rem;
  color: var(--text-secondary);
  cursor: pointer;
  flex-shrink: 0;
  transition:
    background-color 140ms ease,
    border-color 140ms ease,
    color 140ms ease;
}

.icon-btn:hover,
.icon-btn.is-open {
  background: var(--primary-50);
  border-color: var(--primary-border);
  color: var(--primary-600);
}

.notif-btn.is-ringing {
  animation: bell-ring 0.6s ease;
}

@keyframes bell-ring {
  0%,
  100% {
    transform: rotate(0deg);
  }
  20% {
    transform: rotate(15deg);
  }
  40% {
    transform: rotate(-14deg);
  }
  60% {
    transform: rotate(10deg);
  }
  80% {
    transform: rotate(-8deg);
  }
}

.header-breadcrumb {
  display: flex;
  align-items: center;
  gap: 0.4286rem;
  font-size: 0.9286rem;
  flex: 1 1 auto;
  min-width: 0;
  overflow: hidden;
}

.crumb-link {
  border: none;
  background: transparent;
  padding: 0.1429rem 0.2857rem;
  border-radius: 0.2857rem;
  color: var(--text-muted);
  font-size: 0.9286rem;
  font-weight: 600;
  white-space: nowrap;
  cursor: pointer;
}

.crumb-link:hover {
  color: var(--primary-600);
}

.crumb-sep {
  color: var(--border-strong);
  flex-shrink: 0;
}

.crumb-current {
  color: var(--text-primary);
  font-weight: 700;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.header-right {
  display: flex;
  align-items: center;
  gap: 0.4286rem;
  min-width: 0;
  flex-shrink: 1;
}

.header-context {
  display: flex;
  align-items: center;
  gap: 0.5714rem;
  min-width: 0;
  flex-shrink: 1;
}

.header-divider {
  width: 0.0714rem;
  height: 1.2857rem;
  background: var(--border-color);
  margin: 0 0.2143rem;
  flex-shrink: 0;
}

.notif-badge {
  position: absolute;
  top: 0;
  right: 0;
  min-width: 1.2143rem;
  height: 1.2143rem;
  padding: 0 0.2857rem;
  border-radius: 999rem;
  background: var(--rose-700);
  color: var(--color-white);
  font-size: 0.6786rem;
  font-weight: 800;
  line-height: 1.2143rem;
  text-align: center;
  box-shadow: 0 0 0 0.1429rem var(--bg-surface);
}

.popover-anchor {
  position: relative;
}

.user-trigger {
  display: inline-flex;
  align-items: center;
  gap: 0.5714rem;
  padding: 0.2857rem 0.5714rem 0.2857rem 0.3571rem;
  border: 0.1429rem solid transparent;
  border-radius: 0.8571rem;
  background: transparent;
  cursor: pointer;
  transition:
    background-color 140ms ease,
    border-color 140ms ease;
}

.user-trigger:hover {
  background: var(--bg-subtle);
  border-color: var(--border-color);
}

.account-avatar {
  width: 2.1429rem;
  height: 2.1429rem;
  border-radius: 0.7143rem;
  background: var(--primary-600);
  border: 0.2143rem solid var(--primary-500);
  box-shadow: 0 0.1429rem 0 0 var(--primary-700);
  color: var(--color-white);
  font-size: 0.7857rem;
  font-weight: 800;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.account-meta {
  display: flex;
  flex-direction: column;
  text-align: left;
  line-height: 1.2;
}

.account-role {
  font-size: 0.8929rem;
  font-weight: 700;
  color: var(--text-primary);
  white-space: nowrap;
}

.account-tenant {
  font-size: 0.75rem;
  color: var(--text-muted);
  max-width: 11rem;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.user-chevron {
  color: var(--text-muted);
  flex-shrink: 0;
}

.fox-popover {
  position: absolute;
  top: calc(100% + 0.5714rem);
  right: 0;
  background: var(--bg-surface);
  border: 0.1429rem solid var(--border-color);
  border-radius: 1rem;
  box-shadow: var(--shadow-float);
  z-index: 160;
}

.user-popover {
  width: 16.8571rem;
  padding: 0.4286rem;
}

.user-pop-head {
  padding: 0.5714rem 0.7143rem 0.6429rem;
  border-bottom: 0.1071rem solid var(--border-subtle);
  margin-bottom: 0.2857rem;
}

.user-pop-name {
  font-size: 0.9286rem;
  font-weight: 800;
  color: var(--text-primary);
}

.user-pop-sub {
  font-size: 0.8214rem;
  color: var(--text-muted);
  margin-top: 0.1429rem;
}

.pop-menu-item {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 0.5714rem;
  padding: 0.5714rem 0.7143rem;
  border: none;
  border-radius: 0.5714rem;
  background: transparent;
  color: var(--text-secondary);
  font-family: inherit;
  font-size: 0.8929rem;
  font-weight: 600;
  cursor: pointer;
  text-align: left;
  transition:
    background-color 120ms ease,
    color 120ms ease;
}

.pop-menu-item:hover {
  background: var(--primary-50);
  color: var(--text-primary);
}

.pop-menu-danger {
  color: var(--rose-600);
}

.pop-menu-danger:hover {
  background: var(--rose-50);
  color: var(--rose-600);
}

.pop-divider {
  height: 0.1071rem;
  background: var(--border-subtle);
  margin: 0.2857rem 0.1429rem;
}

@media (max-width: 60rem) {
  .app-header:not(.embedded) {
    padding: 0 0.8571rem;
  }
  .mobile-menu-btn:not(.mobile-menu-btn--embedded) {
    display: inline-flex;
  }
  .app-header:not(.embedded) .desktop-toggle-btn {
    display: none;
  }
  .crumb-link,
  .crumb-sep {
    display: none;
  }
}

@media (max-width: 42.5rem) {
  .app-header,
  .app-header.embedded {
    padding: 0 0.7143rem;
    gap: 0.5714rem;
  }
  .mobile-menu-btn {
    display: inline-flex;
    width: 2.4286rem;
    height: 2.4286rem;
  }
  .desktop-toggle-btn {
    display: none;
  }
  .header-right {
    gap: 0.2857rem;
  }
  .icon-btn {
    width: 2.2857rem;
    height: 2.2857rem;
  }
  .user-trigger {
    padding: 0.1429rem;
  }
  .account-meta,
  .header-divider,
  .user-chevron {
    display: none;
  }
  .app-header.has-context .header-breadcrumb {
    display: none;
  }
}

@media (max-width: 30rem) {
  .header-breadcrumb {
    display: none;
  }
}

.app-header.is-xmas::after {
  content: '';
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  height: 0.1429rem;
  background: var(--xmas-garland-stripe);
  opacity: 0.72;
  pointer-events: none;
}

.xmas-toggle-btn.is-active {
  background: var(--xmas-berry-50);
  border-color: var(--xmas-berry-200);
  color: var(--xmas-berry-700);
}
</style>
