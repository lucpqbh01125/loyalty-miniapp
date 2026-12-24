<script setup>
import { computed } from 'vue'
import { X } from 'lucide-vue-next'
import { useI18n } from '@/i18n'

const { t } = useI18n()

const props = defineProps({
  navItems: { type: Array, default: () => [] },
  visitedKeys: { type: Array, default: () => [] },
  activeKey: { type: String, required: true },
  affixKey: { type: String, default: '' },
})

const emit = defineEmits(['select', 'close', 'close-others'])

const tabs = computed(() => {
  const byKey = new Map(props.navItems.map((item) => [item.key, item]))
  const keys = props.visitedKeys.length > 0 ? props.visitedKeys : [props.activeKey]
  return keys.map((key) => byKey.get(key)).filter(Boolean)
})
</script>

<template>
  <div class="tags-view" role="tablist" :aria-label="t('layout.openTabsAria')">
    <div class="tags-scroll">
      <div class="tags-list">
        <button
          v-for="tab in tabs"
          :key="tab.key"
          type="button"
          role="tab"
          class="tag-item"
          :class="{ 'tag-item--active': tab.key === activeKey }"
          :aria-selected="tab.key === activeKey"
          @click="emit('select', tab.key)"
        >
          <span v-if="tab.key === activeKey" class="tag-dot" />
          <span class="tag-label">{{ tab.label }}</span>
          <span
            v-if="tab.key !== affixKey"
            role="button"
            tabindex="0"
            class="tag-close"
            :aria-label="t('layout.closeTabAria', { tab: tab.label })"
            @click.stop="emit('close', tab.key)"
            @keydown.enter.stop="emit('close', tab.key)"
          >
            <X :size="11" />
          </span>
        </button>
      </div>
    </div>

    <button
      v-if="tabs.length > 1"
      type="button"
      class="tags-clear-others"
      :title="t('layout.closeOtherTabs')"
      @click="emit('close-others')"
    >
      {{ t('layout.closeOtherTabs') }}
    </button>
  </div>
</template>

<style scoped>
.tags-view {
  height: var(--tags-height);
  min-height: var(--tags-height);
  background: var(--bg-surface);
  border-bottom: 0.1429rem solid var(--border-subtle);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
  padding: 0 1rem;
  flex-shrink: 0;
}

.tags-scroll {
  flex: 1;
  min-width: 0;
  overflow-x: auto;
  scrollbar-width: none;
}

.tags-scroll::-webkit-scrollbar {
  display: none;
}

.tags-list {
  display: flex;
  align-items: center;
  gap: 0.3571rem;
  white-space: nowrap;
}

.tag-item {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
  padding: 0.2857rem 0.7143rem;
  font-size: 0.8571rem;
  font-weight: 500;
  border-radius: 999rem;
  color: var(--text-muted);
  background: transparent;
  border: 0.0714rem solid transparent;
  cursor: pointer;
  user-select: none;
  transition: all 140ms ease;
}

.tag-item:hover {
  color: var(--text-primary);
  background: var(--bg-subtle);
  border-color: var(--border-color);
}

.tag-item--active {
  background: var(--primary-50);
  border-color: var(--primary-border);
  color: var(--primary-700);
  font-weight: 700;
}

:global(html.dark) .tag-item--active {
  color: var(--primary-400);
}

.tag-dot {
  width: 0.4286rem;
  height: 0.4286rem;
  border-radius: 50%;
  background: var(--primary-600);
  flex-shrink: 0;
}

:global(html.dark) .tag-dot {
  background: var(--primary-500);
}

.tag-label {
  line-height: 1.25;
}

.tag-close {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 1.0714rem;
  height: 1.0714rem;
  border-radius: 50%;
  color: currentColor;
  opacity: 0.65;
  transition:
    opacity 120ms ease,
    background-color 120ms ease;
}

.tag-close:hover {
  opacity: 1;
  background: var(--alpha-ink-10);
}

html.dark .tag-close:hover {
  background: var(--alpha-white-14);
}

.tags-clear-others {
  border: none;
  background: transparent;
  color: var(--text-muted);
  font-size: 0.8214rem;
  font-weight: 600;
  padding: 0.2143rem 0.5714rem;
  border-radius: 0.3571rem;
  cursor: pointer;
  white-space: nowrap;
  flex-shrink: 0;
}

.tags-clear-others:hover {
  background: var(--bg-subtle);
  color: var(--primary-600);
}
</style>
