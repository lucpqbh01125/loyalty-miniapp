<template>
  <section class="c-card" :class="[`c-card--${elevation}`, { 'c-card--interactive': interactive }]">
    <header v-if="hasHeader" class="c-card__header">
      <slot name="header">
        <div class="c-card__title-wrap">
          <span v-if="icon" class="c-card__icon" :class="`tone--${tone}`">
            <component :is="icon" :size="16" />
          </span>
          <h3 v-if="title" class="c-card__title">{{ title }}</h3>
          <slot name="badge" />
        </div>
      </slot>
      <div v-if="$slots.actions" class="c-card__actions">
        <slot name="actions" />
      </div>
    </header>

    <div v-if="$slots.toolbar" class="c-card__toolbar">
      <slot name="toolbar" />
    </div>

    <div class="c-card__body" :class="`c-card__body--${padding}`">
      <slot />
    </div>

    <footer v-if="$slots.footer" class="c-card__footer">
      <slot name="footer" />
    </footer>
  </section>
</template>

<script setup>
import { computed, useSlots } from 'vue'

const props = defineProps({
  title: { type: String, default: '' },
  icon: { type: [Object, Function], default: null },
  tone: { type: String, default: 'fox' },
  padding: {
    type: String,
    default: 'md',
    validator: (v) => ['flush', 'sm', 'md', 'lg'].includes(v),
  },
  elevation: {
    type: String,
    default: 'soft',
    validator: (v) => ['flat', 'soft', 'tactile'].includes(v),
  },
  interactive: { type: Boolean, default: false },
})

const slots = useSlots()

const hasHeader = computed(() =>
  Boolean(props.title || props.icon || slots.header || slots.actions || slots.badge)
)
</script>

<style scoped>
.c-card {
  background: var(--bg-surface);
  border: 0.1429rem solid var(--border-subtle);
  border-radius: 1.1429rem;
  overflow: visible;
  min-width: 0;
  transition:
    border-color 140ms ease,
    box-shadow 140ms ease,
    transform 120ms ease;
}

.c-card--flat {
  box-shadow: none;
}

.c-card--soft {
  box-shadow: var(--shadow-card);
}

.c-card--tactile {
  border-color: var(--border-color);
  box-shadow:
    0 0.2857rem 0 0 var(--border-subtle),
    var(--shadow-xs);
}

.c-card--interactive:hover {
  border-color: var(--primary-200);
  box-shadow:
    0 0.2857rem 0 0 var(--primary-200),
    var(--shadow-sm);
}

.c-card__header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.8571rem;
  padding: 0.9286rem 1.2857rem;
  border-bottom: 0.1429rem solid var(--border-subtle);
  flex-wrap: wrap;
}

.c-card__title-wrap {
  display: flex;
  align-items: center;
  gap: 0.6429rem;
  min-width: 0;
}

.c-card__icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 2.1429rem;
  height: 2.1429rem;
  border-radius: 0.6429rem;
  flex-shrink: 0;
}

.c-card__title {
  margin: 0;
  font-size: 1.0357rem;
  font-weight: 800;
  letter-spacing: -0.01em;
  color: var(--text-primary);
  line-height: 1.3;
}

.c-card__actions {
  display: flex;
  align-items: center;
  gap: 0.5714rem;
  flex-wrap: wrap;
}

.c-card__toolbar {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 0.7143rem;
  padding: 0.8571rem 1.2857rem;
  border-bottom: 0.1429rem solid var(--border-subtle);
}

.c-card__body--flush {
  padding: 0;
}

.c-card__body--sm {
  padding: 1rem;
}

.c-card__body--md {
  padding: 1.2857rem;
}

.c-card__body--lg {
  padding: 1.5714rem;
}

.c-card__footer {
  padding: 0.8571rem 1.2857rem;
  border-top: 0.1429rem solid var(--border-subtle);
}

@media (max-width: 40rem) {
  .c-card__header,
  .c-card__toolbar,
  .c-card__body--md,
  .c-card__body--lg {
    padding: 1rem;
  }
}
</style>
