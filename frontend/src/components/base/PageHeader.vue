<script setup>
defineProps({
  title: { type: String, required: true },
  description: { type: String, default: '' },
})
</script>

<template>
  <div class="page-header">
    <div class="page-header-copy">
      <div class="page-title-row">
        <h1 class="page-title">{{ title }}</h1>
        <slot name="badge" />
      </div>
      <p v-if="description" class="page-desc">{{ description }}</p>
    </div>
    <div v-if="$slots.actions" class="page-header-actions">
      <slot name="actions" />
    </div>
  </div>
</template>

<style scoped>
.page-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  flex-wrap: wrap;
}
.page-header-copy {
  min-width: 0;
}
.page-title-row {
  display: flex;
  align-items: center;
  gap: 0.7143rem;
  flex-wrap: wrap;
}
.page-title {
  margin: 0;
  font-size: 1.5rem;
  font-weight: 800;
  line-height: 1.3;
  letter-spacing: -0.02em;
  color: var(--text-primary);
}
.page-desc {
  margin: 0.2143rem 0 0;
  font-size: 0.8929rem;
  line-height: 1.4;
  color: var(--text-muted);
}
.page-header-actions {
  display: flex;
  align-items: center;
  gap: 0.5714rem;
  flex-wrap: wrap;
}
</style>
