<template>
  <span
    class="v-status"
    :class="[
      `v-status--${resolvedTone}`,
      `v-status--${size}`,
      { 'v-status--uppercase': uppercase },
    ]"
  >
    <span v-if="dot" class="v-status__dot" aria-hidden="true" />
    <component :is="icon" v-else-if="icon" :size="12" class="v-status__icon" />
    <slot>{{ resolvedLabel }}</slot>
  </span>
</template>

<script setup>
import { computed } from 'vue'
import { useI18n } from '@/i18n'

const { t } = useI18n()

const props = defineProps({
  label: { type: String, default: '' },
  tone: {
    type: String,
    default: 'neutral',
    validator: (v) =>
      ['orange', 'primary', 'success', 'info', 'warning', 'danger', 'violet', 'neutral'].includes(
        v
      ),
  },
  state: { type: [String, Number], default: '' },
  config: { type: Object, default: null },
  size: {
    type: String,
    default: 'sm',
    validator: (v) => ['xs', 'sm', 'md'].includes(v),
  },
  dot: { type: Boolean, default: false },
  icon: { type: [Object, Function], default: null },
  uppercase: { type: Boolean, default: false },
})

const mapped = computed(() => {
  if (props.config && props.state !== '' && props.config[props.state]) {
    return props.config[props.state]
  }
  return null
})

const resolvedTone = computed(() => {
  const tone = mapped.value?.tone || props.tone
  return tone === 'primary' ? 'orange' : tone
})

const resolvedLabel = computed(() => {
  if (mapped.value?.labelKey) return t(mapped.value.labelKey)
  return mapped.value?.label || props.label || String(props.state || '')
})
</script>

<style scoped>
.v-status {
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
  border-radius: 999rem;
  border: 0.1071rem solid transparent;
  font-weight: 700;
  line-height: 1;
  white-space: nowrap;
  flex-shrink: 0;
}

.v-status--xs {
  padding: 0.2143rem 0.5rem;
  font-size: 0.75rem;
}

.v-status--sm {
  padding: 0.2857rem 0.6429rem;
  font-size: 0.8214rem;
}

.v-status--md {
  padding: 0.3571rem 0.7857rem;
  font-size: 0.8571rem;
}

.v-status--uppercase {
  text-transform: uppercase;
  letter-spacing: 0.03em;
}

.v-status__dot {
  width: 0.4286rem;
  height: 0.4286rem;
  border-radius: 999rem;
  background: currentColor;
  flex-shrink: 0;
}

.v-status__icon {
  flex-shrink: 0;
}

.v-status--orange {
  background: var(--primary-50);
  border-color: var(--primary-border);
  color: var(--primary-750);
}

.v-status--success {
  background: var(--emerald-100);
  border-color: var(--emerald-border);
  color: var(--emerald-900);
}

.v-status--info {
  background: var(--sky-100);
  border-color: var(--sky-border);
  color: var(--sky-800);
}

.v-status--warning {
  background: var(--amber-100);
  border-color: var(--amber-border);
  color: var(--amber-800);
}

.v-status--danger {
  background: var(--rose-100);
  border-color: var(--rose-border);
  color: var(--rose-800);
}

.v-status--violet {
  background: var(--violet-50);
  border-color: var(--violet-border);
  color: var(--violet-600);
}

.v-status--neutral {
  background: var(--bg-subtle);
  border-color: var(--border-color);
  color: var(--text-secondary);
}

:global(html.dark) .v-status--orange {
  color: var(--primary-400);
}
:global(html.dark) .v-status--success {
  color: var(--emerald-450);
}
:global(html.dark) .v-status--info {
  color: var(--sky-350);
}
:global(html.dark) .v-status--warning {
  color: var(--amber-400);
}
:global(html.dark) .v-status--danger {
  color: var(--rose-350);
}
:global(html.dark) .v-status--violet {
  color: var(--violet-300);
}
</style>
