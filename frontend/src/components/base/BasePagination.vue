<script setup>
import { computed } from 'vue'
import { ChevronLeft, ChevronRight } from 'lucide-vue-next'
import { useI18n } from '@/i18n'

const { t } = useI18n()

const props = defineProps({
  page: { type: Number, default: 1 },
  totalItems: { type: Number, default: 0 },
  pageSize: { type: Number, default: 10 },
})

const emit = defineEmits(['update:page'])

const totalPages = computed(() => {
  if (props.totalItems <= 0 || props.pageSize <= 0) return 1
  return Math.max(1, Math.ceil(props.totalItems / props.pageSize))
})

const safePage = computed(() => Math.min(Math.max(1, props.page), totalPages.value))

const startIndex = computed(() => {
  if (props.totalItems === 0) return 0
  return (safePage.value - 1) * props.pageSize + 1
})

const endIndex = computed(() => {
  if (props.totalItems === 0) return 0
  return Math.min(props.totalItems, safePage.value * props.pageSize)
})

const visiblePages = computed(() => {
  const total = totalPages.value
  const current = safePage.value
  const maxBtns = 5
  let start = Math.max(1, current - Math.floor(maxBtns / 2))
  const end = Math.min(total, start + maxBtns - 1)
  if (end - start + 1 < maxBtns) {
    start = Math.max(1, end - maxBtns + 1)
  }
  const pages = []
  for (let p = start; p <= end; p += 1) {
    pages.push(p)
  }
  return pages
})

function goTo(target) {
  const clamped = Math.min(Math.max(1, target), totalPages.value)
  if (clamped !== safePage.value) {
    emit('update:page', clamped)
  }
}
</script>

<template>
  <div v-if="totalItems > 0" class="pg-bar">
    <div class="pg-info tabular">
      <strong>{{ startIndex }}–{{ endIndex }}</strong> / <strong>{{ totalItems }}</strong>
    </div>

    <div class="pg-controls">
      <button
        type="button"
        class="pg-btn"
        :disabled="safePage <= 1"
        :aria-label="t('common.prevPage')"
        @click="goTo(safePage - 1)"
      >
        <ChevronLeft :size="14" />
        <span>{{ t('common.prev') }}</span>
      </button>

      <button
        v-for="p in visiblePages"
        :key="p"
        type="button"
        class="pg-num tabular"
        :class="{ active: p === safePage }"
        @click="goTo(p)"
      >
        {{ p }}
      </button>

      <button
        type="button"
        class="pg-btn"
        :disabled="safePage >= totalPages"
        :aria-label="t('common.nextPage')"
        @click="goTo(safePage + 1)"
      >
        <span>{{ t('common.next') }}</span>
        <ChevronRight :size="14" />
      </button>
    </div>
  </div>
</template>

<style scoped>
.pg-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.8571rem;
  flex-wrap: wrap;
  padding: 0.7857rem 1.2857rem;
  border-top: 0.1429rem solid var(--border-subtle);
  background: var(--bg-surface);
  border-radius: 0 0 1rem 1rem;
}
.pg-info {
  font-size: 0.8571rem;
  color: var(--text-muted);
}
.pg-info strong {
  color: var(--text-primary);
  font-weight: 700;
}
.pg-controls {
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
}
.pg-btn,
.pg-num {
  height: 2.1429rem;
  min-width: 2.2857rem;
  margin-bottom: 0.1429rem;
  box-sizing: border-box;
  padding: 0 0.6429rem;
  border-radius: 0.6429rem;
  border: 0.1429rem solid var(--border-color);
  background: var(--bg-surface);
  color: var(--text-secondary);
  font-size: 0.8571rem;
  font-weight: 700;
  box-shadow: 0 0.1429rem 0 0 var(--border-subtle);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.2857rem;
  cursor: pointer;
  transition:
    background-color 140ms ease,
    border-color 140ms ease,
    color 140ms ease,
    transform 100ms ease;
}
.pg-btn:hover:not(:disabled),
.pg-num:hover:not(.active) {
  background: var(--primary-50);
  border-color: var(--primary-border);
  color: var(--primary-700);
}
.pg-btn:active:not(:disabled),
.pg-num:active:not(.active) {
  transform: translateY(0.0714rem);
  box-shadow: none;
}
.pg-btn:disabled {
  opacity: 0.45;
  box-shadow: 0 0.1429rem 0 0 var(--border-subtle);
  cursor: not-allowed;
}
.pg-num.active {
  background: var(--primary-600);
  border-color: var(--primary-500);
  color: var(--color-white);
  box-shadow: 0 0.1429rem 0 0 var(--primary-700);
}
@media (max-width: 32.5rem) {
  .pg-bar {
    justify-content: center;
    padding: 0.7143rem 0.8571rem;
  }
  .pg-controls {
    flex-wrap: wrap;
    justify-content: center;
  }
}
</style>
