<script setup>
import { computed } from 'vue'
import { ChevronsLeft, ChevronsRight, X } from 'lucide-vue-next'
import PrimeraBrandMark from '@/components/base/PrimeraBrandMark.vue'
import { useI18n } from '@/i18n'

const { t } = useI18n()

const props = defineProps({
  areaLabel: { type: String, required: true },
  navItems: { type: Array, default: () => [] },
  activeKey: { type: String, required: true },
  collapsed: { type: Boolean, default: false },
  mobileOpen: { type: Boolean, default: false },
  embedded: { type: Boolean, default: false },
})

const emit = defineEmits(['select', 'toggle-collapse', 'close-mobile'])

const groupedNav = computed(() => {
  const groups = []
  const map = new Map()
  for (const item of props.navItems) {
    const gName = item.group || t('layout.defaultNavGroup')
    if (!map.has(gName)) {
      const bucket = { label: gName, items: [] }
      map.set(gName, bucket)
      groups.push(bucket)
    }
    map.get(gName).items.push(item)
  }
  return groups
})

function handleSelect(key) {
  emit('select', key)
  if (props.mobileOpen) {
    emit('close-mobile')
  }
}
</script>

<template>
  <div>
    <div
      v-if="mobileOpen"
      class="sidebar-backdrop"
      :class="{ 'sidebar-backdrop--embedded': embedded }"
      @click="emit('close-mobile')"
    />

    <aside
      class="app-sidebar"
      :class="{
        collapsed,
        embedded,
        'mobile-open': mobileOpen,
      }"
      :aria-label="t('layout.mainNav')"
    >
      <div class="sidebar-top">
        <!-- PrimeraLabs Loyalty Brand Header -->
        <div class="sidebar-brand">
          <PrimeraBrandMark size="md" />
          <div v-if="!collapsed" class="brand-copy">
            <div class="brand-name" title="PrimeraLabs Loyalty">PrimeraLabs Loyalty</div>
            <div class="brand-area">{{ areaLabel }}</div>
          </div>
          <button
            v-if="mobileOpen"
            type="button"
            class="mobile-close-btn"
            :aria-label="t('layout.closeMenu')"
            @click="emit('close-mobile')"
          >
            <X :size="16" />
          </button>
        </div>

        <!-- Grouped Dark Navigation -->
        <nav class="sidebar-nav">
          <div v-for="grp in groupedNav" :key="grp.label" class="nav-group">
            <div v-if="!collapsed" class="nav-group-label">{{ grp.label }}</div>
            <div v-else class="nav-group-divider" aria-hidden="true" />

            <button
              v-for="item in grp.items"
              :key="item.key"
              type="button"
              class="nav-item"
              :class="{ active: activeKey === item.key }"
              :aria-current="activeKey === item.key ? 'page' : undefined"
              :title="item.label"
              @click="handleSelect(item.key)"
            >
              <component :is="item.icon" :size="16" class="nav-ico" />
              <span v-if="!collapsed" class="nav-label">{{ item.label }}</span>
              <span v-if="!collapsed && item.badge" class="nav-badge">{{ item.badge }}</span>
            </button>
          </div>
        </nav>
      </div>

      <!-- Foxgo Dark Collapse Footer -->
      <div class="sidebar-footer">
        <button
          type="button"
          class="collapse-btn"
          :aria-label="collapsed ? t('layout.expandSidebar') : t('layout.collapseSidebar')"
          :title="collapsed ? t('layout.expandSidebar') : t('layout.collapseSidebar')"
          @click="emit('toggle-collapse')"
        >
          <ChevronsRight v-if="collapsed" :size="15" />
          <ChevronsLeft v-else :size="15" />
          <span v-if="!collapsed" class="collapse-label">{{ t('layout.collapseSidebar') }}</span>
        </button>
      </div>
    </aside>
  </div>
</template>

<style scoped>
.sidebar-backdrop {
  display: none;
}

.app-sidebar {
  width: var(--sidebar-width);
  flex-shrink: 0;
  background: var(--sidebar-bg);
  border-right: 0.1429rem solid var(--sidebar-border);
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  position: sticky;
  top: var(--sysbar-height);
  height: calc(100vh - var(--sysbar-height));
  transition: width 220ms ease;
  z-index: 50;
}

.app-sidebar.embedded {
  top: 0;
  height: 100%;
  min-height: 48.5714rem;
}

.app-sidebar.collapsed {
  width: var(--sidebar-collapsed-width);
}

.sidebar-top {
  display: flex;
  flex-direction: column;
  min-height: 0;
  overflow-y: auto;
  overflow-x: hidden;
}

.sidebar-brand {
  height: var(--header-height);
  padding: 0 1rem;
  border-bottom: 0.1429rem solid var(--sidebar-border);
  display: flex;
  align-items: center;
  gap: 0.6429rem;
  flex-shrink: 0;
}

.app-sidebar.collapsed .sidebar-brand {
  justify-content: center;
  padding: 0;
  gap: 0;
}

.brand-copy {
  min-width: 0;
  flex: 1;
}

.brand-name {
  font-size: 0.9643rem;
  font-weight: 800;
  color: var(--text-primary);
  letter-spacing: -0.02em;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  line-height: 1.25;
}

.brand-area {
  font-size: 0.7143rem;
  font-weight: 700;
  color: var(--primary-600);
  text-transform: uppercase;
  letter-spacing: 0.06em;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  line-height: 1.3;
  margin-top: 0.1429rem;
}

.mobile-close-btn {
  display: none;
}

.sidebar-nav {
  padding: 0.8571rem 0.8571rem;
  display: flex;
  flex-direction: column;
  gap: 0.7143rem;
}

.app-sidebar.collapsed .sidebar-nav {
  padding: 0.8571rem 0.5714rem;
  align-items: center;
  gap: 0.5714rem;
}

.nav-group {
  display: flex;
  flex-direction: column;
  gap: 0.2143rem;
  width: 100%;
}

.app-sidebar.collapsed .nav-group {
  align-items: center;
}

.nav-group-label {
  padding: 0.2857rem 0.7143rem 0.2857rem;
  font-size: 0.7143rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.07em;
  color: var(--text-muted);
}

.nav-group-divider {
  width: 1.7143rem;
  height: 0.1429rem;
  border-radius: 999rem;
  background: var(--border-subtle);
  margin: 0.1429rem 0 0.2857rem;
}

.nav-group:first-child .nav-group-divider {
  display: none;
}

.nav-item {
  position: relative;
  display: flex;
  align-items: center;
  gap: 0.7143rem;
  width: 100%;
  height: 2.8571rem;
  padding: 0 0.8571rem;
  border: 0.1429rem solid transparent;
  border-radius: 0.8571rem;
  background: transparent;
  color: var(--sidebar-text);
  font-size: 0.9286rem;
  font-weight: 600;
  cursor: pointer;
  text-align: left;
  transition:
    background-color 140ms ease,
    border-color 140ms ease,
    color 140ms ease,
    box-shadow 140ms ease;
}

.app-sidebar.collapsed .nav-item {
  width: 3.1429rem;
  padding: 0;
  justify-content: center;
}

.nav-item:hover {
  background: var(--sidebar-hover-bg);
  color: var(--text-primary);
}

.nav-item.active {
  background: var(--primary-50);
  border-color: var(--primary-border);
  box-shadow: 0 0.1429rem 0 0 var(--primary-200);
  color: var(--primary-700);
  font-weight: 700;
}

:global(html.dark) .nav-item.active {
  color: var(--primary-400);
}

.nav-item.active .nav-ico {
  color: var(--primary-600);
}

.nav-ico {
  flex-shrink: 0;
  color: inherit;
}

.nav-label {
  flex: 1;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.nav-badge {
  font-size: 0.75rem;
  font-weight: 800;
  padding: 0.0714rem 0.5rem;
  border-radius: 999rem;
  background: var(--primary-100);
  color: var(--primary-750);
  flex-shrink: 0;
}

.sidebar-footer {
  border-top: 0.1429rem solid var(--sidebar-border);
  flex-shrink: 0;
}

.collapse-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 0.5714rem;
  width: 100%;
  height: 3.1429rem;
  padding: 0 1.1429rem;
  border: none;
  background: transparent;
  color: var(--text-muted);
  font-size: 0.8571rem;
  font-weight: 600;
  cursor: pointer;
  transition:
    background-color 150ms ease,
    color 150ms ease;
}

.collapse-btn:hover {
  background: var(--sidebar-hover-bg);
  color: var(--text-primary);
}

.collapse-label {
  white-space: nowrap;
}

@media (max-width: 60rem) {
  .app-sidebar:not(.embedded) {
    position: fixed;
    left: 0;
    top: 0;
    bottom: 0;
    height: 100dvh;
    width: var(--sidebar-width);
    transform: translateX(-100%);
    transition: transform var(--duration-normal) var(--ease-standard);
    box-shadow: 0.2857rem 0 1.7143rem var(--alpha-black-35);
    z-index: var(--z-sidebar);
  }

  .app-sidebar:not(.embedded).mobile-open {
    transform: translateX(0);
  }

  .app-sidebar:not(.embedded) .nav-item {
    height: 3rem;
    font-size: 0.9643rem;
  }

  .app-sidebar:not(.embedded) .sidebar-footer {
    display: none;
  }

  .sidebar-backdrop:not(.sidebar-backdrop--embedded) {
    display: block;
    position: fixed;
    inset: 0;
    background: var(--overlay-backdrop);
    backdrop-filter: blur(0.1429rem);
    z-index: calc(var(--z-sidebar) - 1);
  }

  .mobile-close-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 2.5714rem;
    height: 2.5714rem;
    border: 0.1429rem solid var(--border-color);
    border-radius: 0.7143rem;
    background: var(--bg-subtle);
    color: var(--text-secondary);
    cursor: pointer;
    flex-shrink: 0;
  }
}

@media (max-width: 42.5rem) {
  .app-sidebar.embedded {
    position: fixed;
    left: 0;
    top: 0;
    bottom: 0;
    height: 100dvh;
    min-height: 0;
    width: var(--sidebar-width);
    transform: translateX(-100%);
    transition: transform var(--duration-normal) var(--ease-standard);
    box-shadow: 0.2857rem 0 1.7143rem var(--alpha-black-35);
    z-index: var(--z-sidebar);
  }

  .app-sidebar.embedded.mobile-open {
    transform: translateX(0);
  }

  .sidebar-backdrop--embedded {
    display: block;
    position: fixed;
    inset: 0;
    background: var(--overlay-backdrop);
    backdrop-filter: blur(0.1429rem);
    z-index: calc(var(--z-sidebar) - 1);
  }
}
</style>
