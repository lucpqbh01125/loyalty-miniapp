<script setup>
import { computed } from 'vue'
import { AlertCircle, Inbox, Loader2, RefreshCw } from 'lucide-vue-next'
import BaseSkeleton from '@/components/base/BaseSkeleton.vue'
import { useI18n } from '@/i18n'

const { t } = useI18n()

const props = defineProps({
  loading: { type: Boolean, default: false },
  error: { type: String, default: '' },
  empty: { type: Boolean, default: false },
  compact: { type: Boolean, default: false },
  skeletonVariant: { type: String, default: '' },
  skeletonCount: { type: Number, default: 4 },
  loadingText: { type: String, default: '' },
  emptyTitle: { type: String, default: '' },
  emptyDescription: { type: String, default: '' },
})

const emit = defineEmits(['retry'])

const resolvedLoadingText = computed(() => props.loadingText || t('common.loadingData'))
const resolvedEmptyTitle = computed(() => props.emptyTitle || t('common.noData'))
</script>

<template>
  <BaseSkeleton
    v-if="loading && skeletonVariant"
    :variant="skeletonVariant"
    :count="skeletonCount"
    role="status"
    aria-live="polite"
  />

  <div v-else-if="loading" class="state-box" :class="{ compact }" role="status" aria-live="polite">
    <span class="state-medallion medallion-load">
      <Loader2 :size="20" class="state-spin" />
    </span>
    <div class="state-title">{{ resolvedLoadingText }}</div>
  </div>

  <div v-else-if="error" class="state-box state-error" :class="{ compact }" role="alert">
    <span class="state-medallion medallion-err">
      <AlertCircle :size="20" />
    </span>
    <div class="state-title">{{ t('common.loadFailed') }}</div>
    <p class="state-desc">{{ error }}</p>
    <button type="button" class="btn btn-sm btn-secondary" @click="emit('retry')">
      <RefreshCw :size="13" />
      <span>{{ t('common.retry') }}</span>
    </button>
  </div>

  <div v-else-if="empty" class="state-box" :class="{ compact }">
    <span class="state-medallion medallion-empty">
      <Inbox :size="20" />
    </span>
    <div class="state-title">{{ resolvedEmptyTitle }}</div>
    <p v-if="emptyDescription" class="state-desc">{{ emptyDescription }}</p>
    <slot />
  </div>
</template>

<style scoped>
.state-box {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  text-align: center;
  gap: 0.5714rem;
  padding: 2.5714rem 1.4286rem;
  color: var(--text-secondary);
}

.state-box.compact {
  background: var(--bg-surface);
  border: 0.1071rem dashed var(--border-strong);
  border-radius: var(--radius-xl);
  padding: 1.8571rem 1.2857rem;
}

.state-medallion {
  width: 3.1429rem;
  height: 3.1429rem;
  border-radius: var(--radius-lg);
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.medallion-load {
  background: var(--primary-50);
  color: var(--primary-600);
}

.medallion-err {
  background: var(--rose-50);
  color: var(--rose-600);
}

.medallion-empty {
  background: var(--bg-subtle);
  color: var(--text-muted);
}

.state-title {
  font-size: 1rem;
  font-weight: 700;
  color: var(--text-primary);
}

.state-desc {
  margin: 0 0 0.2857rem;
  font-size: 0.9643rem;
  color: var(--text-muted);
  max-width: 25.7143rem;
  line-height: 1.5;
}

.state-spin {
  animation: spin 0.9s linear infinite;
}

@keyframes spin {
  from {
    transform: rotate(0deg);
  }
  to {
    transform: rotate(360deg);
  }
}
</style>
