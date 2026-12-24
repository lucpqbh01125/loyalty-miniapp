<template>
  <div ref="rootRef" class="v-input-wrap" :class="{ 'v-input-wrap--fluid': fluid }">
    <div
      class="v-input-box"
      :class="[
        `v-input-box--${size}`,
        {
          'is-focused': isFocused || isDropdownVisible,
          'is-invalid': invalid,
          'is-disabled': disabled,
          'has-prefix': Boolean(prefixIcon),
          'has-clear': canClear,
        },
      ]"
    >
      <component :is="prefixIcon" v-if="prefixIcon" :size="iconSize" class="v-input__prefix" />

      <input
        ref="inputRef"
        :value="modelValue"
        :type="type"
        :placeholder="placeholder"
        :disabled="disabled"
        :readonly="readonly"
        :min="min"
        :max="max"
        :step="step"
        :maxlength="maxlength"
        :autocomplete="hasSuggestions ? 'off' : autocomplete"
        :aria-expanded="hasSuggestions ? String(isDropdownVisible) : undefined"
        :aria-autocomplete="hasSuggestions ? 'list' : undefined"
        class="v-input__field"
        :class="{ 'is-mono': mono }"
        @input="onInput"
        @focus="onFocus"
        @blur="onBlur"
        @keydown="onKeydown"
      />

      <span v-if="loading" class="v-input__spinner" aria-hidden="true" />
      <button
        v-else-if="canClear"
        type="button"
        class="v-input__clear"
        :aria-label="t('common.clearInput')"
        @mousedown.prevent
        @click="onClear"
      >
        <X :size="13" />
      </button>

      <button
        v-if="hasSuggestions && !disabled && !hideDropdownToggle"
        type="button"
        class="v-input__chevron-btn"
        tabindex="-1"
        :aria-label="t('common.openSuggestions')"
        @mousedown.prevent
        @click="toggleSuggestions"
      >
        <ChevronDown
          :size="iconSize"
          class="v-input__chevron"
          :class="{ 'is-rotated': isDropdownVisible }"
        />
      </button>
    </div>

    <Transition name="v-pop">
      <div v-if="isDropdownVisible" class="v-suggest-menu" role="listbox">
        <div v-if="loading && !visibleSuggestions.length" class="v-suggest-empty">
          {{ t('common.loading') }}
        </div>

        <template v-else-if="visibleSuggestions.length">
          <button
            v-for="(item, idx) in visibleSuggestions"
            :key="item.key ?? `${item.label}-${idx}`"
            type="button"
            role="option"
            class="v-suggest-item"
            :class="{ 'is-highlighted': idx === highlightedIndex }"
            :aria-selected="idx === highlightedIndex"
            @mousedown.prevent="selectSuggestion(item)"
            @mouseenter="highlightedIndex = idx"
          >
            <div class="v-suggest-main">
              <span class="v-suggest-label">
                <template v-for="(part, pIdx) in splitHighlight(item.label)" :key="pIdx">
                  <mark v-if="part.match" class="v-suggest-mark">{{ part.text }}</mark>
                  <span v-else>{{ part.text }}</span>
                </template>
              </span>
              <span v-if="item.sub" class="v-suggest-sub">
                <template v-for="(part, sIdx) in splitHighlight(item.sub)" :key="sIdx">
                  <mark v-if="part.match" class="v-suggest-mark">{{ part.text }}</mark>
                  <span v-else>{{ part.text }}</span>
                </template>
              </span>
            </div>
            <span v-if="item.meta" class="v-suggest-meta">{{ item.meta }}</span>
          </button>
        </template>

        <div v-else class="v-suggest-empty">
          {{ emptySuggestionText || t('common.noSuggestions') }}
        </div>
      </div>
    </Transition>
  </div>
</template>

<script setup>
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { ChevronDown, X } from 'lucide-vue-next'
import { useI18n } from '@/i18n'

const props = defineProps({
  modelValue: { type: [String, Number], default: '' },
  type: { type: String, default: 'text' },
  placeholder: { type: String, default: '' },
  size: {
    type: String,
    default: 'md',
    validator: (v) => ['xs', 'sm', 'md', 'lg'].includes(v),
  },
  prefixIcon: { type: [Object, Function], default: null },
  clearable: { type: Boolean, default: false },
  mono: { type: Boolean, default: false },
  invalid: { type: Boolean, default: false },
  disabled: { type: Boolean, default: false },
  readonly: { type: Boolean, default: false },
  fluid: { type: Boolean, default: true },
  loading: { type: Boolean, default: false },
  min: { type: [Number, String], default: undefined },
  max: { type: [Number, String], default: undefined },
  step: { type: [Number, String], default: undefined },
  maxlength: { type: [Number, String], default: undefined },
  autocomplete: { type: String, default: 'off' },
  suggestions: { type: Array, default: null },
  maxSuggestions: { type: Number, default: 7 },
  showSuggestionsOnFocus: { type: Boolean, default: false },
  showEmptySuggestions: { type: Boolean, default: false },
  emptySuggestionText: { type: String, default: '' },
  hideDropdownToggle: { type: Boolean, default: false },
})

const emit = defineEmits(['update:modelValue', 'select', 'clear', 'enter', 'focus', 'blur'])
const { t } = useI18n()

const rootRef = ref(null)
const inputRef = ref(null)
const isFocused = ref(false)
const dropdownOpen = ref(false)
const forcedOpen = ref(false)
const highlightedIndex = ref(-1)

const iconSize = computed(() => {
  if (props.size === 'xs') return 13
  if (props.size === 'sm') return 14
  if (props.size === 'lg') return 17
  return 15
})
const queryText = computed(() => String(props.modelValue ?? '').trim())
const hasQuery = computed(() => queryText.value.length > 0)
const hasSuggestions = computed(() => Array.isArray(props.suggestions))
const canClear = computed(
  () => props.clearable && !props.disabled && String(props.modelValue ?? '').length > 0
)

const visibleSuggestions = computed(() => {
  if (!hasSuggestions.value) return []
  return props.suggestions.slice(0, props.maxSuggestions)
})

const isDropdownVisible = computed(() => {
  if (!hasSuggestions.value || !dropdownOpen.value || props.disabled) return false
  if (props.loading) return true
  if (forcedOpen.value) return true
  if (visibleSuggestions.value.length > 0) {
    return hasQuery.value || props.showSuggestionsOnFocus
  }
  return props.showEmptySuggestions && hasQuery.value
})

watch(visibleSuggestions, (items) => {
  if (!items.length) {
    highlightedIndex.value = -1
  } else if (highlightedIndex.value >= items.length) {
    highlightedIndex.value = 0
  }
})

function splitHighlight(text) {
  const source = String(text ?? '')
  const needle = queryText.value
  if (!needle) return [{ text: source, match: false }]

  const lowerSource = source.toLowerCase()
  const lowerNeedle = needle.toLowerCase()
  const index = lowerSource.indexOf(lowerNeedle)
  if (index === -1) return [{ text: source, match: false }]

  const segments = []
  if (index > 0) {
    segments.push({ text: source.slice(0, index), match: false })
  }
  segments.push({ text: source.slice(index, index + needle.length), match: true })
  if (index + needle.length < source.length) {
    segments.push({ text: source.slice(index + needle.length), match: false })
  }
  return segments
}

function toggleSuggestions() {
  if (props.disabled || !hasSuggestions.value) return
  if (isDropdownVisible.value) {
    dropdownOpen.value = false
    forcedOpen.value = false
    highlightedIndex.value = -1
  } else {
    dropdownOpen.value = true
    forcedOpen.value = true
    highlightedIndex.value = visibleSuggestions.value.length ? 0 : -1
    inputRef.value?.focus()
  }
}

function onInput(event) {
  const raw = event.target.value
  const val = props.type === 'number' && raw !== '' ? Number(raw) : raw
  emit('update:modelValue', val)
  if (hasSuggestions.value) {
    dropdownOpen.value = true
    forcedOpen.value = false
    highlightedIndex.value = 0
  }
}

function onFocus(event) {
  isFocused.value = true
  if (
    hasSuggestions.value &&
    (hasQuery.value || props.showSuggestionsOnFocus || visibleSuggestions.value.length > 0)
  ) {
    dropdownOpen.value = true
  }
  emit('focus', event)
}

function onBlur(event) {
  isFocused.value = false
  dropdownOpen.value = false
  forcedOpen.value = false
  highlightedIndex.value = -1
  emit('blur', event)
}

function onClear() {
  emit('update:modelValue', '')
  emit('clear')
  highlightedIndex.value = -1
  forcedOpen.value = false
  if (hasSuggestions.value && !props.showSuggestionsOnFocus) {
    dropdownOpen.value = false
  }
  inputRef.value?.focus()
}

function selectSuggestion(item) {
  const nextVal = item.value !== undefined ? item.value : item.label
  emit('update:modelValue', nextVal)
  emit('select', item)
  dropdownOpen.value = false
  forcedOpen.value = false
  highlightedIndex.value = -1
}

function onKeydown(event) {
  if (isDropdownVisible.value && visibleSuggestions.value.length > 0) {
    if (event.key === 'ArrowDown') {
      event.preventDefault()
      highlightedIndex.value = (highlightedIndex.value + 1) % visibleSuggestions.value.length
      return
    }
    if (event.key === 'ArrowUp') {
      event.preventDefault()
      highlightedIndex.value =
        highlightedIndex.value <= 0
          ? visibleSuggestions.value.length - 1
          : highlightedIndex.value - 1
      return
    }
    if (event.key === 'Enter' && highlightedIndex.value >= 0) {
      event.preventDefault()
      selectSuggestion(visibleSuggestions.value[highlightedIndex.value])
      return
    }
    if (event.key === 'Escape') {
      event.preventDefault()
      dropdownOpen.value = false
      forcedOpen.value = false
      highlightedIndex.value = -1
      return
    }
  }

  if (event.key === 'Enter') {
    emit('enter', props.modelValue)
  }
}

function handleOutsideClick(event) {
  if (rootRef.value && !rootRef.value.contains(event.target)) {
    dropdownOpen.value = false
    forcedOpen.value = false
    highlightedIndex.value = -1
  }
}

onMounted(() => {
  document.addEventListener('mousedown', handleOutsideClick)
})

onBeforeUnmount(() => {
  document.removeEventListener('mousedown', handleOutsideClick)
})

defineExpose({
  focus: () => inputRef.value?.focus(),
})
</script>

<style scoped>
.v-input-wrap {
  position: relative;
  min-width: 0;
}

.v-input-wrap--fluid {
  width: 100%;
}

.v-input-box {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  width: 100%;
  box-sizing: border-box;
  background: var(--bg-surface);
  border: 0.1429rem solid var(--border-color);
  border-radius: 0.8571rem;
  padding: 0 0.7143rem 0 0.8571rem;
  transition:
    border-color 140ms ease,
    box-shadow 140ms ease,
    background-color 140ms ease;
}

.v-input-box:hover:not(.is-disabled):not(.is-focused) {
  border-color: var(--primary-300);
}

.v-input-box.is-focused {
  border-color: var(--primary-500);
  box-shadow: var(--shadow-focus-orange);
}

.v-input-box.is-invalid {
  border-color: var(--rose-500);
  box-shadow: 0 0 0 0.2143rem var(--glow-rose);
}

.v-input-box.is-disabled {
  background: var(--bg-subtle);
  cursor: not-allowed;
  opacity: 0.7;
}

.v-input-box--xs {
  height: 2.2857rem;
  border-radius: 0.7143rem;
  padding: 0 0.5714rem 0 0.7143rem;
}

.v-input-box--sm {
  height: 2.5714rem;
  border-radius: 0.7143rem;
  padding: 0 0.5714rem 0 0.7143rem;
}

.v-input-box--md {
  height: 2.8571rem;
  border-radius: 0.8571rem;
}

.v-input-box--lg {
  height: 3.4286rem;
  border-radius: 0.8571rem;
  padding: 0 0.8571rem 0 1rem;
}

.v-input__prefix {
  color: var(--text-muted);
  flex-shrink: 0;
}

.v-input-box.is-focused .v-input__prefix {
  color: var(--primary-600);
}

.v-input__field {
  flex: 1;
  min-width: 0;
  width: 100%;
  height: 100%;
  border: none;
  outline: none;
  background: transparent;
  color: var(--text-primary);
  font-family: inherit;
  font-size: 0.9643rem;
  font-weight: 500;
}

.v-input-box--xs .v-input__field {
  font-size: 0.8571rem;
}

.v-input-box--sm .v-input__field {
  font-size: 0.8929rem;
}

.v-input-box--lg .v-input__field {
  font-size: 1.0714rem;
  font-weight: 600;
}

.v-input__field.is-mono {
  font-family: var(--font-mono);
  font-variant-numeric: tabular-nums;
}

.v-input__field::placeholder {
  color: var(--text-muted);
  font-weight: 400;
}

.v-input__clear {
  width: 1.4286rem;
  height: 1.4286rem;
  border: none;
  border-radius: 999rem;
  background: var(--bg-subtle);
  color: var(--text-muted);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  flex-shrink: 0;
  transition:
    background-color 120ms ease,
    color 120ms ease;
}

.v-input__clear:hover {
  background: var(--primary-100);
  color: var(--primary-700);
}

.v-input__chevron-btn {
  width: 1.7143rem;
  height: 1.7143rem;
  border: none;
  border-radius: 0.5rem;
  background: transparent;
  color: var(--text-muted);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  flex-shrink: 0;
}

.v-input__chevron-btn:hover {
  background: var(--primary-50);
  color: var(--primary-600);
}

.v-input__chevron {
  transition:
    transform 160ms ease,
    color 140ms ease;
}

.v-input__chevron.is-rotated {
  transform: rotate(180deg);
  color: var(--primary-600);
}

.v-input__spinner {
  width: 1rem;
  height: 1rem;
  border-radius: 999rem;
  border: 0.1429rem solid var(--primary-600);
  border-right-color: transparent;
  animation: v-input-spin 0.65s linear infinite;
  flex-shrink: 0;
}

@keyframes v-input-spin {
  to {
    transform: rotate(360deg);
  }
}

/* Autocomplete Suggestion Popover */
.v-suggest-menu {
  position: absolute;
  top: calc(100% + 0.4286rem);
  left: 0;
  right: 0;
  z-index: var(--z-dropdown);
  background: var(--bg-surface);
  border: 0.1429rem solid var(--border-color);
  border-radius: 1rem;
  padding: 0.3571rem;
  box-shadow:
    0 0.8571rem 2rem var(--glow-dark),
    0 0.2143rem 0 0 var(--border-subtle);
  max-height: 20rem;
  overflow-y: auto;
}

.v-suggest-item {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.7143rem;
  padding: 0.5714rem 0.7143rem;
  border: none;
  border-radius: 0.6429rem;
  background: transparent;
  color: var(--text-primary);
  text-align: left;
  font: inherit;
  cursor: pointer;
  transition: background-color 100ms ease;
}

.v-suggest-item:hover,
.v-suggest-item.is-highlighted {
  background: var(--primary-50);
}

.v-suggest-main {
  min-width: 0;
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 0.0714rem;
}

.v-suggest-label {
  font-size: 0.9286rem;
  font-weight: 700;
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.v-suggest-sub {
  font-size: 0.8214rem;
  color: var(--text-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.v-suggest-meta {
  font-size: 0.8214rem;
  font-weight: 700;
  color: var(--primary-700);
  background: var(--primary-50);
  border: 0.0714rem solid var(--primary-border);
  border-radius: 0.5714rem;
  padding: 0.1429rem 0.5rem;
  white-space: nowrap;
  flex-shrink: 0;
}

.v-suggest-mark {
  background: var(--primary-100);
  color: var(--primary-800);
  font-weight: 800;
  border-radius: 0.2143rem;
  padding: 0 0.1429rem;
}

:global(html.dark) .v-suggest-mark {
  background: var(--glow-primary-strong);
  color: var(--primary-300);
}

.v-suggest-empty {
  padding: 0.8571rem 0.7143rem;
  text-align: center;
  font-size: 0.8929rem;
  color: var(--text-muted);
}

.v-pop-enter-active,
.v-pop-leave-active {
  transition:
    opacity 120ms ease,
    transform 120ms ease;
}
.v-pop-enter-from,
.v-pop-leave-to {
  opacity: 0;
  transform: translateY(-0.2857rem);
}
</style>
