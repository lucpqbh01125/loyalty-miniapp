<script setup>
import { computed, ref, watch } from 'vue'
import SeasonalSnowfall from '@/components/base/SeasonalSnowfall.vue'
import AppSidebar from './AppSidebar.vue'
import AppHeader from './AppHeader.vue'
import AppTagsView from './AppTagsView.vue'
import {
  closeMobileSidebar,
  closeOtherVisitedTabs,
  closeVisitedTab,
  ensureVisitedTab,
  toggleSidebarCollapse,
  workspaceStore,
} from '@/stores/workspace.store'

const props = defineProps({
  areaKey: { type: String, default: 'portal' },
  areaLabel: { type: String, required: true },
  navItems: { type: Array, default: () => [] },
  activeKey: { type: String, required: true },
  roleName: { type: String, required: true },
  roleSubLabel: { type: String, default: '' },
  roleCode: { type: String, default: 'AD' },
  embedded: { type: Boolean, default: false },
})

const emit = defineEmits(['update:activeKey'])

const embeddedCollapsed = ref(true)

const isCollapsed = computed(() => {
  return props.embedded ? embeddedCollapsed.value : workspaceStore.sidebarCollapsed
})

const defaultKey = computed(() => props.navItems[0]?.key || props.activeKey)

const visitedKeys = computed(() => {
  return workspaceStore.visitedTabs[props.areaKey] || [defaultKey.value]
})

const currentTitle = computed(() => {
  const found = props.navItems.find((item) => item.key === props.activeKey)
  return found?.label || ''
})

watch(
  () => props.activeKey,
  (nextKey) => {
    if (nextKey) {
      ensureVisitedTab(props.areaKey, nextKey)
    }
  },
  { immediate: true }
)

function handleToggleCollapse() {
  if (props.embedded) {
    embeddedCollapsed.value = !embeddedCollapsed.value
  } else {
    toggleSidebarCollapse()
  }
}

function handleSelect(key) {
  ensureVisitedTab(props.areaKey, key)
  emit('update:activeKey', key)
}

function handleCloseTab(key) {
  const fallback = closeVisitedTab(props.areaKey, key, defaultKey.value)
  if (key === props.activeKey && fallback) {
    emit('update:activeKey', fallback)
  }
}

function handleCloseOtherTabs() {
  closeOtherVisitedTabs(props.areaKey, props.activeKey, defaultKey.value)
}
</script>

<template>
  <div class="ws-shell" :class="{ embedded }">
    <SeasonalSnowfall v-if="!embedded" scope="web" />
    <AppSidebar
      :area-label="areaLabel"
      :nav-items="navItems"
      :active-key="activeKey"
      :collapsed="isCollapsed"
      :mobile-open="workspaceStore.mobileSidebarOpen"
      :embedded="embedded"
      @select="handleSelect"
      @toggle-collapse="handleToggleCollapse()"
      @close-mobile="closeMobileSidebar()"
    />

    <div class="ws-body">
      <AppHeader
        :area-label="areaLabel"
        :current-title="currentTitle"
        :role-name="roleName"
        :role-sub-label="roleSubLabel"
        :role-code="roleCode"
        :collapsed="isCollapsed"
        :embedded="embedded"
        @open-mobile-menu="workspaceStore.mobileSidebarOpen = true"
        @toggle-collapse="handleToggleCollapse()"
        @select-home="handleSelect(defaultKey)"
      >
        <template v-if="$slots.context" #context>
          <slot name="context" />
        </template>
      </AppHeader>

      <AppTagsView
        v-if="!embedded"
        :nav-items="navItems"
        :visited-keys="visitedKeys"
        :active-key="activeKey"
        :affix-key="defaultKey"
        @select="handleSelect"
        @close="handleCloseTab"
        @close-others="handleCloseOtherTabs()"
      />

      <main class="ws-main">
        <div class="ws-container">
          <transition name="fade-transform" mode="out-in">
            <div :key="activeKey" class="ws-page-slot">
              <slot />
            </div>
          </transition>
        </div>
      </main>
    </div>
  </div>
</template>

<style scoped>
.ws-shell {
  display: flex;
  min-height: calc(100vh - var(--sysbar-height));
  background: var(--ws-content-bg);
}

.ws-shell.embedded {
  min-height: 48.5714rem;
  border: 0.0714rem solid var(--border-color);
  border-radius: var(--radius-lg);
  overflow: hidden;
  background: var(--ws-content-bg);
}

.ws-body {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
}

.ws-main {
  flex: 1;
  padding: var(--space-5);
  background: var(--ws-content-bg);
}

.ws-shell.embedded .ws-main {
  padding: var(--space-4);
}

.ws-container {
  max-width: 999rem;
  width: 100%;
  margin: 0 auto;
}

.ws-page-slot {
  width: 100%;
}

@media (max-width: 60rem) {
  .ws-main {
    padding: var(--space-3);
  }
}
</style>
