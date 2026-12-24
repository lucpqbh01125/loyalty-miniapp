<template>
  <button
    :type="type"
    class="v-btn"
    :class="buttonClasses"
    :disabled="disabled || loading"
    :aria-busy="loading || undefined"
    @click="handleClick"
  >
    <span v-if="loading" class="v-btn__spinner" aria-hidden="true" />
    <component
      :is="icon"
      v-else-if="icon && iconPosition === 'left'"
      :size="iconSize"
      class="v-btn__icon"
    />
    <span v-if="$slots.default || label" class="v-btn__label">
      <slot>{{ label }}</slot>
    </span>
    <component
      :is="icon"
      v-if="!loading && icon && iconPosition === 'right'"
      :size="iconSize"
      class="v-btn__icon"
    />
  </button>
</template>

<script setup>
import { computed } from 'vue'

const props = defineProps({
  label: { type: String, default: '' },
  variant: {
    type: String,
    default: 'primary',
    validator: (v) =>
      ['primary', 'secondary', 'tertiary', 'select', 'success', 'danger', 'info', 'ghost'].includes(
        v
      ),
  },
  size: {
    type: String,
    default: 'md',
    validator: (v) => ['xs', 'sm', 'md', 'lg'].includes(v),
  },
  type: { type: String, default: 'button' },
  icon: { type: [Object, Function], default: null },
  iconPosition: {
    type: String,
    default: 'left',
    validator: (v) => ['left', 'right'].includes(v),
  },
  iconOnly: { type: Boolean, default: false },
  active: { type: Boolean, default: false },
  fluid: { type: Boolean, default: false },
  shadow: { type: Boolean, default: true },
  uppercase: { type: Boolean, default: false },
  loading: { type: Boolean, default: false },
  disabled: { type: Boolean, default: false },
})

const emit = defineEmits(['click'])

const iconSize = computed(() => {
  if (props.size === 'xs') return 13
  if (props.size === 'sm') return 15
  if (props.size === 'lg') return 18
  return 16
})

const buttonClasses = computed(() => [
  `v-btn--${props.variant}`,
  `v-btn--${props.size}`,
  {
    'v-btn--shadow': props.shadow && props.variant !== 'ghost',
    'v-btn--icon-only': props.iconOnly,
    'v-btn--active': props.active,
    'v-btn--fluid': props.fluid,
    'v-btn--uppercase': props.uppercase,
    'v-btn--loading': props.loading,
  },
])

function handleClick(event) {
  if (props.disabled || props.loading) return
  emit('click', event)
}
</script>

<style scoped>
.v-btn {
  --btn-h: 2.8571rem;
  --btn-lip: 0rem;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.5714rem;
  height: calc(var(--btn-h) - var(--btn-lip));
  margin-bottom: var(--btn-lip);
  border-radius: 0.8571rem;
  border-style: solid;
  border-width: 0.2857rem;
  border-color: transparent;
  box-sizing: border-box;
  font-family: inherit;
  font-weight: 700;
  line-height: 1;
  white-space: nowrap;
  cursor: pointer;
  user-select: none;
  position: relative;
  transition:
    transform 100ms ease,
    box-shadow 100ms ease,
    background-color 140ms ease,
    border-color 140ms ease,
    color 140ms ease;
}

.v-btn--shadow {
  --btn-lip: 0.2857rem;
}

.v-btn--xs {
  --btn-h: 2.2857rem;
  padding: 0 0.7857rem;
  gap: 0.4286rem;
  font-size: 0.8571rem;
  border-radius: 0.7143rem;
  border-width: 0.2143rem;
}

.v-btn--xs.v-btn--shadow {
  --btn-lip: 0.2143rem;
}

.v-btn--sm {
  --btn-h: 2.5714rem;
  padding: 0 1rem;
  gap: 0.5rem;
  font-size: 0.9286rem;
  border-radius: 0.7143rem;
  border-width: 0.2143rem;
}

.v-btn--md {
  --btn-h: 2.8571rem;
  padding: 0 1.1429rem;
  font-size: 0.9643rem;
  border-radius: 0.8571rem;
  border-width: 0.2857rem;
}

.v-btn--lg {
  --btn-h: 3.4286rem;
  padding: 0 1.5714rem;
  font-size: 1.0714rem;
  border-radius: 0.8571rem;
  border-width: 0.2857rem;
}

.v-btn--icon-only {
  width: var(--btn-h);
  padding: 0;
}

.v-btn--fluid {
  width: 100%;
}

.v-btn--uppercase {
  text-transform: uppercase;
  letter-spacing: 0.03em;
}

.v-btn__icon {
  flex-shrink: 0;
}

.v-btn__spinner {
  width: 1rem;
  height: 1rem;
  border-radius: var(--radius-full);
  border: 0.1429rem solid currentColor;
  border-right-color: transparent;
  animation: v-btn-spin 0.65s linear infinite;
  flex-shrink: 0;
}

@keyframes v-btn-spin {
  to {
    transform: rotate(360deg);
  }
}

/* Primary — Authentic Foxgo Recessed Tray Rim + 3D Lip */
.v-btn--primary {
  background: var(--btn-primary-bg);
  border-color: var(--btn-primary-border);
  color: var(--btn-primary-text);
}
.v-btn--primary.v-btn--shadow {
  box-shadow: 0 0.2857rem 0 0 var(--btn-primary-lip);
}
.v-btn--primary.v-btn--xs.v-btn--shadow {
  box-shadow: 0 0.2143rem 0 0 var(--btn-primary-lip);
}
.v-btn--primary:hover:not(:disabled) {
  background: var(--btn-primary-hover-bg);
  border-color: var(--btn-primary-hover-border);
}
.v-btn--primary.v-btn--shadow:hover:not(:disabled) {
  box-shadow: 0 0.2857rem 0 0 var(--btn-primary-hover-lip);
}
.v-btn--primary.v-btn--xs.v-btn--shadow:hover:not(:disabled) {
  box-shadow: 0 0.2143rem 0 0 var(--btn-primary-hover-lip);
}
.v-btn--primary:active:not(:disabled) {
  background: var(--btn-primary-active-bg);
  border-color: var(--btn-primary-active-border);
  transform: translateY(0.1429rem);
  box-shadow: 0 0.1429rem 0 0 var(--btn-primary-lip);
}
.v-btn--primary.v-btn--xs:active:not(:disabled) {
  transform: translateY(0.0714rem);
  box-shadow: 0 0.0714rem 0 0 var(--btn-primary-lip);
}

/* Secondary — Crisp Surface + Soft Peach Rim + Orange Lip */
.v-btn--secondary {
  background: var(--btn-secondary-bg);
  border-color: var(--btn-secondary-border);
  color: var(--btn-secondary-text);
}
.v-btn--secondary.v-btn--shadow {
  box-shadow: 0 0.2857rem 0 0 var(--btn-secondary-lip);
}
.v-btn--secondary.v-btn--xs.v-btn--shadow {
  box-shadow: 0 0.2143rem 0 0 var(--btn-secondary-lip);
}
.v-btn--secondary:hover:not(:disabled) {
  background: var(--btn-secondary-hover-bg);
  border-color: var(--btn-secondary-hover-border);
  color: var(--btn-secondary-text);
}
.v-btn--secondary.v-btn--shadow:hover:not(:disabled) {
  box-shadow: 0 0.2857rem 0 0 var(--btn-secondary-hover-lip);
}
.v-btn--secondary.v-btn--xs.v-btn--shadow:hover:not(:disabled) {
  box-shadow: 0 0.2143rem 0 0 var(--btn-secondary-hover-lip);
}
.v-btn--secondary:active:not(:disabled) {
  background: var(--btn-secondary-active-bg);
  border-color: var(--btn-secondary-active-border);
  transform: translateY(0.1429rem);
  box-shadow: 0 0.1429rem 0 0 var(--btn-secondary-active-lip);
}
.v-btn--secondary.v-btn--xs:active:not(:disabled) {
  transform: translateY(0.0714rem);
  box-shadow: 0 0.0714rem 0 0 var(--btn-secondary-active-lip);
}

/* Tertiary — Crisp Surface + Recessed Neutral Rim + Gray Lip */
.v-btn--tertiary {
  background: var(--btn-tertiary-bg);
  border-color: var(--btn-tertiary-border);
  color: var(--btn-tertiary-text);
}
.v-btn--tertiary.v-btn--shadow {
  box-shadow: 0 0.2857rem 0 0 var(--btn-tertiary-lip);
}
.v-btn--tertiary.v-btn--xs.v-btn--shadow {
  box-shadow: 0 0.2143rem 0 0 var(--btn-tertiary-lip);
}
.v-btn--tertiary:hover:not(:disabled) {
  background: var(--btn-tertiary-hover-bg);
  border-color: var(--btn-tertiary-hover-border);
}
.v-btn--tertiary.v-btn--shadow:hover:not(:disabled) {
  box-shadow: 0 0.2857rem 0 0 var(--btn-tertiary-hover-lip);
}
.v-btn--tertiary.v-btn--xs.v-btn--shadow:hover:not(:disabled) {
  box-shadow: 0 0.2143rem 0 0 var(--btn-tertiary-hover-lip);
}
.v-btn--tertiary:active:not(:disabled) {
  background: var(--btn-tertiary-active-bg);
  border-color: var(--btn-tertiary-active-border);
  transform: translateY(0.1429rem);
  box-shadow: 0 0.1429rem 0 0 var(--btn-tertiary-active-lip);
}
.v-btn--tertiary.v-btn--xs:active:not(:disabled) {
  transform: translateY(0.0714rem);
  box-shadow: 0 0.0714rem 0 0 var(--btn-tertiary-active-lip);
}

/* Select — Foxgo Toggle / Filter Chip Button */
.v-btn--select {
  border-width: 0.1429rem;
  background: var(--btn-select-bg);
  border-color: var(--btn-select-border);
  color: var(--btn-select-text);
}
.v-btn--select.v-btn--shadow,
.v-btn--select.v-btn--xs.v-btn--shadow {
  --btn-lip: 0.1429rem;
  box-shadow: 0 0.1429rem 0 0 var(--btn-select-lip);
}
.v-btn--select:hover:not(:disabled) {
  background: var(--btn-select-hover-bg);
  border-color: var(--btn-select-hover-border);
  color: var(--btn-select-hover-text);
}
.v-btn--select.v-btn--active {
  background: var(--btn-select-active-bg);
  border-color: var(--btn-select-active-border);
  color: var(--btn-select-active-text);
}
.v-btn--select.v-btn--active.v-btn--shadow {
  box-shadow: 0 0.1429rem 0 0 var(--btn-select-active-lip);
}
.v-btn--select:active:not(:disabled) {
  transform: translateY(0.0714rem);
  box-shadow: none;
}

/* Success — Foxgo Mask Green Tray */
.v-btn--success {
  background: var(--btn-success-bg);
  border-color: var(--btn-success-border);
  color: var(--btn-success-text);
}
.v-btn--success.v-btn--shadow {
  box-shadow: 0 0.2857rem 0 0 var(--btn-success-lip);
}
.v-btn--success.v-btn--xs.v-btn--shadow {
  box-shadow: 0 0.2143rem 0 0 var(--btn-success-lip);
}
.v-btn--success:hover:not(:disabled) {
  background: var(--btn-success-hover-bg);
  border-color: var(--btn-success-hover-border);
}
.v-btn--success:active:not(:disabled) {
  transform: translateY(0.1429rem);
  box-shadow: 0 0.1429rem 0 0 var(--btn-success-active-lip);
}
.v-btn--success.v-btn--xs:active:not(:disabled) {
  transform: translateY(0.0714rem);
  box-shadow: 0 0.0714rem 0 0 var(--btn-success-active-lip);
}

/* Danger — Foxgo Cardinal Red Tray */
.v-btn--danger {
  background: var(--btn-danger-bg);
  border-color: var(--btn-danger-border);
  color: var(--btn-danger-text);
}
.v-btn--danger.v-btn--shadow {
  box-shadow: 0 0.2857rem 0 0 var(--btn-danger-lip);
}
.v-btn--danger.v-btn--xs.v-btn--shadow {
  box-shadow: 0 0.2143rem 0 0 var(--btn-danger-lip);
}
.v-btn--danger:hover:not(:disabled) {
  background: var(--btn-danger-hover-bg);
  border-color: var(--btn-danger-hover-border);
}
.v-btn--danger:active:not(:disabled) {
  transform: translateY(0.1429rem);
  box-shadow: 0 0.1429rem 0 0 var(--btn-danger-active-lip);
}
.v-btn--danger.v-btn--xs:active:not(:disabled) {
  transform: translateY(0.0714rem);
  box-shadow: 0 0.0714rem 0 0 var(--btn-danger-active-lip);
}

/* Info — Foxgo Macaw Sky Tray */
.v-btn--info {
  background: var(--btn-info-bg);
  border-color: var(--btn-info-border);
  color: var(--btn-info-text);
}
.v-btn--info.v-btn--shadow {
  box-shadow: 0 0.2857rem 0 0 var(--btn-info-lip);
}
.v-btn--info.v-btn--xs.v-btn--shadow {
  box-shadow: 0 0.2143rem 0 0 var(--btn-info-lip);
}
.v-btn--info:hover:not(:disabled) {
  background: var(--btn-info-hover-bg);
  border-color: var(--btn-info-hover-border);
}
.v-btn--info:active:not(:disabled) {
  transform: translateY(0.1429rem);
  box-shadow: 0 0.1429rem 0 0 var(--btn-info-active-lip);
}
.v-btn--info.v-btn--xs:active:not(:disabled) {
  transform: translateY(0.0714rem);
  box-shadow: 0 0.0714rem 0 0 var(--btn-info-active-lip);
}

/* Ghost */
.v-btn--ghost {
  border-width: 0.1429rem;
  background: transparent;
  border-color: transparent;
  color: var(--text-secondary);
}
.v-btn--ghost:hover:not(:disabled) {
  background: var(--bg-subtle);
  color: var(--text-primary);
}

/* Disabled — Foxgo Recessed Gray Tray */
.v-btn:disabled {
  background: var(--btn-disabled-bg);
  border-color: var(--btn-disabled-border);
  color: var(--btn-disabled-text);
  box-shadow: none;
  cursor: not-allowed;
  opacity: 0.9;
}
.v-btn--shadow:disabled {
  box-shadow: 0 0.2857rem 0 0 var(--btn-disabled-lip);
}
.v-btn--xs.v-btn--shadow:disabled {
  box-shadow: 0 0.2143rem 0 0 var(--btn-disabled-lip);
}
.v-btn--select.v-btn--shadow:disabled,
.v-btn--select.v-btn--xs.v-btn--shadow:disabled {
  box-shadow: 0 0.1429rem 0 0 var(--btn-disabled-lip);
}
.v-btn--ghost:disabled {
  background: transparent;
  border-color: transparent;
  box-shadow: none;
  opacity: 0.5;
}
</style>
