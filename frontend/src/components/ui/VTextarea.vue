<template>
  <textarea
    :value="modelValue"
    :rows="rows"
    :placeholder="placeholder"
    :disabled="disabled"
    :readonly="readonly"
    class="v-textarea"
    :class="{ 'is-invalid': invalid }"
    @input="$emit('update:modelValue', $event.target.value)"
  />
</template>

<script setup>
defineProps({
  modelValue: { type: String, default: '' },
  rows: { type: Number, default: 3 },
  placeholder: { type: String, default: '' },
  disabled: { type: Boolean, default: false },
  readonly: { type: Boolean, default: false },
  invalid: { type: Boolean, default: false },
})

defineEmits(['update:modelValue'])
</script>

<style scoped>
.v-textarea {
  width: 100%;
  min-height: 5.4286rem;
  padding: 0.7143rem 0.8571rem;
  border-radius: 0.8571rem;
  border: 0.1429rem solid var(--border-color);
  background: var(--bg-surface);
  color: var(--text-primary);
  font-family: inherit;
  font-size: 0.9643rem;
  line-height: 1.5;
  resize: vertical;
  transition:
    border-color 140ms ease,
    box-shadow 140ms ease;
}

.v-textarea:hover:not(:disabled):not(:focus) {
  border-color: var(--primary-300);
}

.v-textarea:focus {
  outline: none;
  border-color: var(--primary-500);
  box-shadow: var(--shadow-focus-orange);
}

.v-textarea.is-invalid {
  border-color: var(--rose-500);
}

.v-textarea:disabled {
  background: var(--bg-subtle);
  color: var(--text-disabled);
  cursor: not-allowed;
}
</style>
