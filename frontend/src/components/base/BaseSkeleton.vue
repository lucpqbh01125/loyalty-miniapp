<script setup>
defineProps({
  variant: { type: String, default: 'card' },
  count: { type: Number, default: 3 },
})
</script>

<template>
  <div class="sk-stack" aria-hidden="true">
    <div v-if="variant === 'pass'" class="sk-box sk-pass" />

    <div v-else-if="variant === 'tiles'" class="sk-tiles">
      <div v-for="i in 4" :key="i" class="sk-box sk-tile" />
    </div>

    <div v-else-if="variant === 'qr'" class="sk-qr-wrap">
      <div class="sk-box sk-line-md" />
      <div class="sk-box sk-qr" />
      <div class="sk-box sk-line-sm" />
    </div>

    <template v-else-if="variant === 'order-page'">
      <div class="sk-store-card">
        <div class="sk-box sk-ico-sm" />
        <div class="sk-col">
          <div class="sk-box sk-line-md" />
          <div class="sk-box sk-line-sm" />
        </div>
        <div class="sk-box sk-pill" />
      </div>
      <div class="sk-box sk-search-bar" />
      <div class="sk-chip-row">
        <div v-for="i in 4" :key="i" class="sk-box sk-chip" />
      </div>
      <div class="sk-sku-grid">
        <div v-for="i in 4" :key="i" class="sk-sku-card">
          <div class="sk-box sk-sku-img" />
          <div class="sk-sku-body">
            <div class="sk-box sk-line-lg" />
            <div class="sk-box sk-line-sm" />
            <div class="sk-sku-foot">
              <div class="sk-box sk-price" />
              <div class="sk-box sk-add-btn" />
            </div>
          </div>
        </div>
      </div>
    </template>

    <template v-else-if="variant === 'history-page'">
      <div class="sk-box sk-seg-bar" />
      <div class="sk-chip-row">
        <div v-for="i in 4" :key="i" class="sk-box sk-chip-eq" />
      </div>
      <div class="sk-list-group">
        <div v-for="i in count" :key="i" class="sk-list-group-row">
          <div class="sk-box sk-ico-sm" />
          <div class="sk-col">
            <div class="sk-box sk-line-lg" />
            <div class="sk-box sk-line-sm" />
          </div>
          <div class="sk-col-right">
            <div class="sk-box sk-pill" />
            <div class="sk-box sk-line-xs" />
          </div>
        </div>
      </div>
    </template>

    <template v-else-if="variant === 'rewards-page'">
      <div class="sk-head-row">
        <div class="sk-box sk-title-pill" />
        <div class="sk-box sk-pill" />
      </div>
      <div v-for="i in count" :key="i" class="sk-ticket">
        <div class="sk-box sk-ico" />
        <div class="sk-col">
          <div class="sk-box sk-line-sm" />
          <div class="sk-box sk-line-lg" />
          <div class="sk-box sk-line-md" />
        </div>
      </div>
    </template>

    <template v-else-if="variant === 'wallet-page'">
      <div class="sk-box sk-seg-bar" />
      <div v-for="i in count" :key="i" class="sk-ticket">
        <div class="sk-box sk-ico" />
        <div class="sk-col">
          <div class="sk-box sk-line-lg" />
          <div class="sk-box sk-line-sm" />
          <div class="sk-box sk-line-md" />
        </div>
      </div>
    </template>

    <template v-else-if="variant === 'saas-overview'">
      <div class="sk-kpi-grid">
        <div v-for="i in 4" :key="i" class="sk-kpi-card">
          <div class="sk-box sk-ico" />
          <div class="sk-col">
            <div class="sk-box sk-line-sm" />
            <div class="sk-box sk-line-md" />
          </div>
        </div>
      </div>
      <div class="sk-saas-split">
        <div class="sk-saas-panel">
          <div class="sk-box sk-title-pill" />
          <div class="sk-box sk-chart-block" />
        </div>
        <div class="sk-saas-panel">
          <div class="sk-box sk-title-pill" />
          <div v-for="i in 3" :key="i" class="sk-list-group-row">
            <div class="sk-box sk-ico-sm" />
            <div class="sk-col">
              <div class="sk-box sk-line-lg" />
              <div class="sk-box sk-line-sm" />
            </div>
          </div>
        </div>
      </div>
    </template>

    <template v-else-if="variant === 'saas-table'">
      <div class="sk-saas-panel">
        <div class="sk-toolbar">
          <div class="sk-box sk-search-wide" />
          <div class="sk-box sk-pill" />
          <div class="sk-box sk-pill" />
        </div>
        <div v-for="i in count" :key="i" class="sk-table-row">
          <div class="sk-box sk-ico-sm" />
          <div class="sk-col">
            <div class="sk-box sk-line-md" />
            <div class="sk-box sk-line-sm" />
          </div>
          <div class="sk-box sk-pill" />
          <div class="sk-box sk-pill" />
        </div>
      </div>
    </template>

    <template v-else-if="variant === 'saas-pos'">
      <div class="sk-pos-split">
        <div class="sk-saas-panel">
          <div class="sk-box sk-search-bar" />
          <div class="sk-sku-grid">
            <div v-for="i in 4" :key="i" class="sk-sku-card">
              <div class="sk-box sk-sku-img" />
              <div class="sk-sku-body">
                <div class="sk-box sk-line-md" />
                <div class="sk-box sk-line-sm" />
              </div>
            </div>
          </div>
        </div>
        <div class="sk-saas-panel">
          <div class="sk-box sk-title-pill" />
          <div class="sk-box sk-search-bar" />
          <div class="sk-box sk-chart-block" />
        </div>
      </div>
    </template>

    <template v-else-if="variant === 'ticket'">
      <div v-for="i in count" :key="i" class="sk-ticket">
        <div class="sk-box sk-ico" />
        <div class="sk-col">
          <div class="sk-box sk-line-sm" />
          <div class="sk-box sk-line-lg" />
          <div class="sk-box sk-line-md" />
        </div>
      </div>
    </template>

    <template v-else-if="variant === 'list'">
      <div v-for="i in count" :key="i" class="sk-list-row">
        <div class="sk-box sk-ico-sm" />
        <div class="sk-col">
          <div class="sk-box sk-line-lg" />
          <div class="sk-box sk-line-sm" />
        </div>
        <div class="sk-box sk-pill" />
      </div>
    </template>

    <template v-else>
      <div v-for="i in count" :key="i" class="sk-box sk-card" />
    </template>
  </div>
</template>

<style scoped>
.sk-stack {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
}

.sk-box {
  border-radius: var(--radius-md);
  background: linear-gradient(
    90deg,
    var(--bg-subtle) 25%,
    var(--bg-muted) 50%,
    var(--bg-subtle) 75%
  );
  background-size: 200% 100%;
  animation: sk-shimmer 1.3s ease-in-out infinite;
}

.sk-pass {
  height: 13.2857rem;
  border-radius: var(--radius-2xl);
}

.sk-tiles {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: var(--space-2);
}

.sk-tile {
  height: 6.1429rem;
  border-radius: var(--radius-xl);
}

.sk-store-card {
  display: flex;
  align-items: center;
  gap: 0.7143rem;
  padding: 0.9286rem;
  border-radius: var(--radius-mobile-card);
  background: var(--bg-surface);
  border: 0.0714rem solid var(--m-card-border);
}

.sk-search-bar {
  height: 2.8571rem;
  border-radius: 0.8571rem;
}

.sk-seg-bar {
  height: 2.7143rem;
  border-radius: var(--radius-full);
}

.sk-chip-row {
  display: flex;
  gap: 0.4286rem;
}

.sk-chip {
  height: 2.1429rem;
  width: 5.5rem;
  border-radius: var(--radius-full);
}

.sk-chip-eq {
  flex: 1;
  height: 2.2857rem;
  border-radius: var(--radius-full);
}

.sk-sku-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.7143rem;
}

.sk-sku-card {
  border-radius: var(--radius-mobile-card);
  background: var(--bg-surface);
  border: 0.0714rem solid var(--m-card-border);
  overflow: hidden;
}

.sk-sku-img {
  width: 100%;
  aspect-ratio: 4 / 3;
  border-radius: 0;
}

.sk-sku-body {
  padding: 0.7143rem;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.sk-sku-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-top: 0.2143rem;
}

.sk-price {
  width: 4.5rem;
  height: 1rem;
  border-radius: var(--radius-full);
}

.sk-add-btn {
  width: 2rem;
  height: 2rem;
  border-radius: var(--radius-full);
}

.sk-head-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
}

.sk-title-pill {
  width: 9.5rem;
  height: 1.2857rem;
  border-radius: var(--radius-full);
}

.sk-list-group {
  border-radius: var(--radius-mobile-card);
  background: var(--bg-surface);
  border: 0.0714rem solid var(--m-card-border);
  overflow: hidden;
}

.sk-list-group-row {
  display: flex;
  align-items: center;
  gap: 0.7143rem;
  padding: 0.8571rem 1rem;
  border-bottom: 0.0714rem solid var(--border-subtle);
}

.sk-list-group-row:last-child {
  border-bottom: none;
}

.sk-col-right {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 0.3571rem;
  flex-shrink: 0;
}

.sk-ticket {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  padding: 1rem;
  border-radius: var(--radius-mobile-card);
  background: var(--bg-surface);
  border: 0.0714rem solid var(--m-card-border);
}

.sk-list-row {
  display: flex;
  align-items: center;
  gap: 0.7143rem;
  padding: 0.8571rem;
  border-radius: var(--radius-mobile-card);
  background: var(--bg-surface);
  border: 0.0714rem solid var(--m-card-border);
}

.sk-kpi-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: var(--space-4);
}

.sk-kpi-card {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  padding: 1.1429rem;
  border-radius: var(--radius-xl);
  background: var(--bg-surface);
  border: 0.0714rem solid var(--border-color);
}

.sk-saas-split {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: var(--space-4);
}

.sk-pos-split {
  display: grid;
  grid-template-columns: 1.4fr 1fr;
  gap: var(--space-4);
}

.sk-saas-panel {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
  padding: 1.1429rem;
  border-radius: var(--radius-xl);
  background: var(--bg-surface);
  border: 0.0714rem solid var(--border-color);
}

.sk-chart-block {
  height: 12rem;
  border-radius: var(--radius-lg);
}

.sk-toolbar {
  display: flex;
  align-items: center;
  gap: var(--space-3);
}

.sk-search-wide {
  flex: 1;
  max-width: 20rem;
  height: 2.5714rem;
  border-radius: var(--radius-md);
}

.sk-table-row {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  padding: 0.7857rem 0;
  border-top: 0.0714rem solid var(--border-subtle);
}

.sk-ico {
  width: 3.4286rem;
  height: 3.4286rem;
  border-radius: var(--radius-lg);
  flex-shrink: 0;
}

.sk-ico-sm {
  width: 2.5714rem;
  height: 2.5714rem;
  border-radius: var(--radius-md);
  flex-shrink: 0;
}

.sk-col {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.sk-line-xs {
  height: 0.6429rem;
  width: 3.2rem;
  border-radius: var(--radius-full);
}

.sk-line-sm {
  height: 0.7143rem;
  width: 42%;
  border-radius: var(--radius-full);
}

.sk-line-md {
  height: 0.8571rem;
  width: 68%;
  border-radius: var(--radius-full);
}

.sk-line-lg {
  height: 1rem;
  width: 88%;
  border-radius: var(--radius-full);
}

.sk-pill {
  width: 4rem;
  height: 1.5714rem;
  border-radius: var(--radius-full);
  flex-shrink: 0;
}

.sk-qr-wrap {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.8571rem;
  padding: 0.8571rem 0;
}

.sk-qr {
  width: 14.5714rem;
  height: 14.5714rem;
  border-radius: var(--radius-xl);
}

.sk-card {
  height: 6.2857rem;
  border-radius: var(--radius-lg);
}

@media (max-width: 64rem) {
  .sk-kpi-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  .sk-saas-split,
  .sk-pos-split {
    grid-template-columns: minmax(0, 1fr);
  }
}

@media (max-width: 34rem) {
  .sk-kpi-grid {
    grid-template-columns: minmax(0, 1fr);
  }
}

@media (prefers-reduced-motion: reduce) {
  .sk-box {
    animation: none;
  }
}

@keyframes sk-shimmer {
  0% {
    background-position: 200% 0;
  }
  100% {
    background-position: -200% 0;
  }
}
</style>
