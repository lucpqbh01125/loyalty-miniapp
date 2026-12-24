<script setup>
defineProps({
  tone: { type: String, default: 'neutral' },
})
</script>

<template>
  <span class="base-badge" :class="`tone-${tone}`">
    <slot />
  </span>
</template>

<style scoped>
.base-badge {
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
  padding: 0.1429rem 0.5714rem;
  border-radius: var(--radius-sm);
  border: 0.0714rem solid transparent;
  font-size: 0.8214rem;
  font-weight: 600;
  line-height: 1.45;
  white-space: nowrap;
}
.tone-neutral {
  background: var(--bg-subtle);
  border-color: var(--border-color);
  color: var(--text-secondary);
}
.tone-success {
  background: var(--emerald-50);
  border-color: var(--emerald-border);
  color: var(--emerald-650);
}
.tone-warning {
  background: var(--amber-50);
  border-color: var(--amber-border);
  color: var(--amber-600);
}
.tone-danger {
  background: var(--rose-50);
  border-color: var(--rose-border);
  color: var(--rose-600);
}
.tone-indigo,
.tone-primary {
  background: var(--primary-50);
  border-color: var(--primary-border);
  color: var(--primary-700);
}
.tone-info {
  background: var(--sky-50);
  border-color: var(--sky-border);
  color: var(--sky-600);
}
</style>
