<script setup>
import CustomerAppShell from '@/views/customer-app/CustomerAppShell.vue'
import MiniPosShell from '@/views/mini-pos/MiniPosShell.vue'
import { useI18n } from '@/i18n'

const { t } = useI18n()
</script>

<template>
  <div class="split-stage">
    <section class="split-left">
      <div class="split-tag">
        <span class="status-dot customer-dot" />
        <span>{{ t('sysbar.splitCustomerTag') }}</span>
      </div>
      <CustomerAppShell embedded />
    </section>

    <section class="split-right">
      <div class="split-tag">
        <span class="status-dot pos-dot" />
        <span>{{ t('sysbar.splitPosTag') }}</span>
      </div>
      <MiniPosShell embedded />
    </section>
  </div>
</template>

<style scoped>
.split-stage {
  background: var(--bg-canvas);
  display: grid;
  grid-template-columns: 28.8571rem minmax(0, 1fr);
  gap: var(--space-4);
  padding: var(--space-4) var(--space-5) var(--space-6);
  min-height: calc(100vh - var(--sysbar-height));
  align-items: start;
}

.split-left,
.split-right {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
  min-width: 0;
}

.split-left {
  align-items: center;
}

.split-tag {
  width: 100%;
  display: inline-flex;
  align-items: center;
  gap: 0.5714rem;
  font-size: 0.8571rem;
  font-weight: 600;
  color: var(--text-primary);
  padding: 0.5714rem 0.8571rem;
  border-radius: var(--radius-md);
  background: var(--bg-surface);
  border: 0.0714rem solid var(--border-color);
}

.status-dot {
  width: 0.5rem;
  height: 0.5rem;
  border-radius: var(--radius-full);
}

.customer-dot {
  background: var(--emerald-500);
}

.pos-dot {
  background: var(--primary-600);
}

@media (max-width: 70rem) {
  .split-stage {
    grid-template-columns: 1fr;
  }
}

@media (max-width: 40rem) {
  .split-stage {
    padding: 0.8571rem 0.7143rem 1.4286rem;
  }
}
</style>
