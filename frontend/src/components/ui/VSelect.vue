<template>
  <div ref="rootRef" class="v-select-wrap" :class="{ 'v-select-wrap--fluid': fluid }">
    <div
      class="v-select-box"
      :class="[
        `v-select-box--${size}`,
        {
          'is-open': isOpen,
          'is-disabled': disabled,
          'is-invalid': invalid,
          'is-placeholder': !selectedOption && !isTyping,
        },
      ]"
      @click="onBoxClick"
    >
      <component :is="prefixIcon" v-if="prefixIcon" :size="iconSize" class="v-select__prefix" />

      <input
        ref="inputRef"
        type="text"
        class="v-select__input"
        role="combobox"
        autocomplete="off"
        :value="displayInputValue"
        :placeholder="resolvedPlaceholder"
        :readonly="!searchable"
        :disabled="disabled"
        :aria-expanded="String(isOpen)"
        aria-haspopup="listbox"
        :aria-autocomplete="searchable ? 'list' : 'none'"
        @focus="onInputFocus"
        @input="onInputTyping"
        @keydown="onKeydown"
      />

      <button
        v-if="showClearBtn"
        type="button"
        class="v-select__clear"
        :aria-label="t('common.clearSelection')"
        @mousedown.prevent
        @click.stop="clearValue"
      >
        <X :size="12" />
      </button>

      <button
        type="button"
        class="v-select__toggle"
        tabindex="-1"
        :disabled="disabled"
        :aria-label="t('common.openDropdown')"
        @mousedown.prevent
        @click.stop="toggleMenu"
      >
        <ChevronDown :size="iconSize" class="v-select__chevron" :class="{ 'is-rotated': isOpen }" />
      </button>
    </div>

    <Transition name="v-pop">
      <div v-if="isOpen" class="v-select-menu" role="listbox">
        <div class="v-select-list">
          <button
            v-for="(opt, idx) in filteredOptions"
            :key="String(getValue(opt))"
            type="button"
            role="option"
            class="v-select-option"
            :class="{
              'is-selected': isSelected(opt),
              'is-highlighted': idx === highlightedIndex,
            }"
            :aria-selected="isSelected(opt)"
            @mousedown.prevent="selectOption(opt)"
            @mouseenter="highlightedIndex = idx"
          >
            <span class="v-select-option__main">
              <span class="v-select-option__label">
                <template v-for="(part, pIdx) in splitHighlight(getLabel(opt))" :key="pIdx">
                  <mark v-if="part.match" class="v-select-mark">{{ part.text }}</mark>
                  <span v-else>{{ part.text }}</span>
                </template>
              </span>
              <span v-if="opt && typeof opt === 'object' && opt.sub" class="v-select-option__sub">
                <template v-for="(part, sIdx) in splitHighlight(opt.sub)" :key="sIdx">
                  <mark v-if="part.match" class="v-select-mark">{{ part.text }}</mark>
                  <span v-else>{{ part.text }}</span>
                </template>
              </span>
            </span>
            <Check v-if="isSelected(opt)" :size="15" class="v-select-option__check" />
          </button>

          <div v-if="!filteredOptions.length" class="v-select-empty">
            {{ t('common.noOptions') }}
          </div>
        </div>
      </div>
    </Transition>
  </div>
</template>

<script setup>
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { Check, ChevronDown, X } from 'lucide-vue-next'
import { useI18n } from '@/i18n'

const props = defineProps({
  modelValue: { type: [String, Number, Boolean], default: '' },
  options: { type: Array, default: () => [] },
  optionLabel: { type: String, default: 'label' },
  optionValue: { type: String, default: 'value' },
  placeholder: { type: String, default: '' },
  size: {
    type: String,
    default: 'md',
    validator: (v) => ['xs', 'sm', 'md', 'lg'].includes(v),
  },
  prefixIcon: { type: [Object, Function], default: null },
  searchable: { type: Boolean, default: true },
  clearable: { type: Boolean, default: false },
  disabled: { type: Boolean, default: false },
  invalid: { type: Boolean, default: false },
  fluid: { type: Boolean, default: true },
})

const emit = defineEmits(['update:modelValue', 'change'])
const { t } = useI18n()

const resolvedPlaceholder = computed(() => props.placeholder || t('common.selectPlaceholder'))

const rootRef = ref(null)
const inputRef = ref(null)
const isOpen = ref(false)
const isTyping = ref(false)
const searchQuery = ref('')
const highlightedIndex = ref(-1)

const iconSize = computed(() => {
  if (props.size === 'xs') return 13
  if (props.size === 'sm') return 14
  return 16
})

function getLabel(opt) {
  if (opt && typeof opt === 'object')
    return opt[props.optionLabel] ?? String(opt[props.optionValue] ?? '')
  return String(opt ?? '')
}

function getValue(opt) {
  if (opt && typeof opt === 'object') return opt[props.optionValue]
  return opt
}

function isSelected(opt) {
  return getValue(opt) === props.modelValue
}

const selectedOption = computed(() => props.options.find((opt) => isSelected(opt)) || null)
const selectedLabel = computed(() => (selectedOption.value ? getLabel(selectedOption.value) : ''))
const hasValue = computed(
  () => props.modelValue !== '' && props.modelValue !== null && props.modelValue !== undefined
)

const displayInputValue = computed(() => (isTyping.value ? searchQuery.value : selectedLabel.value))

const showClearBtn = computed(() => {
  if (props.disabled) return false
  if (isTyping.value && searchQuery.value.length > 0) return true
  return props.clearable && hasValue.value
})

const filteredOptions = computed(() => {
  if (!isTyping.value) return props.options
  const q = searchQuery.value.trim().toLowerCase()
  if (!q) return props.options
  return props.options.filter((opt) => {
    const label = getLabel(opt).toLowerCase()
    const sub = typeof opt === 'object' && opt?.sub ? String(opt.sub).toLowerCase() : ''
    return label.includes(q) || sub.includes(q)
  })
})

function splitHighlight(text) {
  const source = String(text ?? '')
  const needle = isTyping.value ? searchQuery.value.trim() : ''
  if (!needle) return [{ text: source, match: false }]

  const lowerSource = source.toLowerCase()
  const lowerNeedle = needle.toLowerCase()
  const index = lowerSource.indexOf(lowerNeedle)
  if (index === -1) return [{ text: source, match: false }]

  const segments = []
  if (index > 0) segments.push({ text: source.slice(0, index), match: false })
  segments.push({ text: source.slice(index, index + needle.length), match: true })
  if (index + needle.length < source.length) {
    segments.push({ text: source.slice(index + needle.length), match: false })
  }
  return segments
}

function openMenu() {
  if (props.disabled) return
  isOpen.value = true
  const selectedIdx = filteredOptions.value.findIndex((opt) => isSelected(opt))
  highlightedIndex.value = selectedIdx >= 0 ? selectedIdx : 0
}

function closeMenu() {
  isOpen.value = false
  isTyping.value = false
  searchQuery.value = ''
  highlightedIndex.value = -1
}

function toggleMenu() {
  if (props.disabled) return
  if (isOpen.value) {
    closeMenu()
  } else {
    openMenu()
    inputRef.value?.focus()
  }
}

function onBoxClick() {
  if (props.disabled) return
  if (!isOpen.value) {
    openMenu()
  }
  inputRef.value?.focus()
}

function onInputFocus() {
  if (props.disabled) return
  if (!isOpen.value) {
    openMenu()
  }
  if (props.searchable) {
    inputRef.value?.select()
  }
}

function onInputTyping(event) {
  if (!props.searchable || props.disabled) return
  isTyping.value = true
  searchQuery.value = event.target.value
  isOpen.value = true
  highlightedIndex.value = 0
}

function selectOption(opt) {
  const val = getValue(opt)
  emit('update:modelValue', val)
  emit('change', val, opt)
  closeMenu()
  inputRef.value?.blur()
}

function clearValue() {
  if (isTyping.value && searchQuery.value.length > 0) {
    searchQuery.value = ''
    isTyping.value = false
    highlightedIndex.value = 0
    inputRef.value?.focus()
    return
  }
  emit('update:modelValue', '')
  emit('change', '', null)
  closeMenu()
}

function moveHighlight(delta) {
  const len = filteredOptions.value.length
  if (!len) return
  highlightedIndex.value = (highlightedIndex.value + delta + len) % len
}

function onKeydown(event) {
  if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
    event.preventDefault()
    if (!isOpen.value) openMenu()
    else moveHighlight(event.key === 'ArrowDown' ? 1 : -1)
    return
  }
  if (event.key === 'Enter') {
    if (
      isOpen.value &&
      highlightedIndex.value >= 0 &&
      filteredOptions.value[highlightedIndex.value]
    ) {
      event.preventDefault()
      selectOption(filteredOptions.value[highlightedIndex.value])
    } else if (!isOpen.value) {
      event.preventDefault()
      openMenu()
    }
    return
  }
  if (event.key === 'Escape') {
    event.preventDefault()
    closeMenu()
    inputRef.value?.blur()
  }
}

function handleOutsideClick(event) {
  if (rootRef.value && !rootRef.value.contains(event.target)) {
    closeMenu()
  }
}

onMounted(() => {
  document.addEventListener('mousedown', handleOutsideClick)
})

onBeforeUnmount(() => {
  document.removeEventListener('mousedown', handleOutsideClick)
})
</script>

<style scoped>
.v-select-wrap {
  position: relative;
  min-width: 0;
}

.v-select-wrap--fluid {
  width: 100%;
}

.v-select-box {
  display: flex;
  align-items: center;
  gap: 0.4286rem;
  width: 100%;
  box-sizing: border-box;
  background: var(--bg-surface);
  border: 0.1429rem solid var(--border-color);
  border-radius: 0.8571rem;
  padding: 0 0.5714rem 0 0.8571rem;
  cursor: text;
  transition:
    border-color 140ms ease,
    box-shadow 140ms ease,
    background-color 140ms ease;
}

.v-select-box--xs {
  height: 2.2857rem;
  border-radius: 0.7143rem;
  padding: 0 0.4286rem 0 0.7143rem;
}

.v-select-box--sm {
  height: 2.5714rem;
  border-radius: 0.7143rem;
  padding: 0 0.4286rem 0 0.7143rem;
}

.v-select-box--md {
  height: 2.8571rem;
  border-radius: 0.8571rem;
}

.v-select-box--lg {
  height: 3.4286rem;
  border-radius: 0.8571rem;
  padding: 0 0.7143rem 0 1rem;
}

.v-select-box:hover:not(.is-disabled):not(.is-open) {
  border-color: var(--primary-300);
}

.v-select-box.is-open {
  border-color: var(--primary-500);
  box-shadow: var(--shadow-focus-orange);
}

.v-select-box.is-invalid {
  border-color: var(--rose-500);
}

.v-select-box.is-disabled {
  background: var(--bg-subtle);
  cursor: not-allowed;
  opacity: 0.7;
}

.v-select__prefix {
  color: var(--text-muted);
  flex-shrink: 0;
}

.v-select-box.is-open .v-select__prefix {
  color: var(--primary-600);
}

.v-select__input {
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
  font-weight: 600;
  text-overflow: ellipsis;
}

.v-select-box--xs .v-select__input {
  font-size: 0.8571rem;
}

.v-select-box--sm .v-select__input {
  font-size: 0.8929rem;
}

.v-select-box--lg .v-select__input {
  font-size: 1.0357rem;
}

.v-select__input::placeholder {
  color: var(--text-muted);
  font-weight: 500;
}

.v-select__input[readonly] {
  cursor: pointer;
}

.v-select__clear {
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
}

.v-select__clear:hover {
  background: var(--primary-100);
  color: var(--primary-700);
}

.v-select__toggle {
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

.v-select__toggle:hover:not(:disabled) {
  background: var(--primary-50);
  color: var(--primary-600);
}

.v-select__chevron {
  transition:
    transform 160ms ease,
    color 140ms ease;
}

.v-select__chevron.is-rotated {
  transform: rotate(180deg);
  color: var(--primary-600);
}

.v-select-menu {
  position: absolute;
  top: calc(100% + 0.4286rem);
  left: 0;
  right: 0;
  min-width: 100%;
  max-width: min(22.8571rem, calc(100vw - 1.7143rem));
  z-index: var(--z-dropdown);
  background: var(--bg-surface);
  border: 0.1429rem solid var(--border-color);
  border-radius: 1rem;
  box-shadow:
    0 0.8571rem 2rem var(--glow-dark),
    0 0.2143rem 0 0 var(--border-subtle);
  overflow: hidden;
}

.v-select-list {
  padding: 0.3571rem;
  max-height: 17.7143rem;
  overflow-y: auto;
}

.v-select-option {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
  padding: 0.5714rem 0.7143rem;
  border: none;
  border-radius: 0.6429rem;
  background: transparent;
  color: var(--text-primary);
  font-family: inherit;
  font-size: 0.9286rem;
  font-weight: 600;
  text-align: left;
  cursor: pointer;
  transition:
    background-color 100ms ease,
    color 100ms ease;
}

.v-select-option:hover,
.v-select-option.is-highlighted {
  background: var(--bg-subtle);
}

.v-select-option.is-selected {
  background: var(--primary-50);
  color: var(--primary-700);
}

:global(html.dark) .v-select-option.is-selected {
  color: var(--primary-400);
}

.v-select-option__main {
  min-width: 0;
  flex: 1;
  display: flex;
  flex-direction: column;
}

.v-select-option__label {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.v-select-option__sub {
  font-size: 0.7857rem;
  font-weight: 500;
  color: var(--text-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.v-select-mark {
  background: var(--primary-100);
  color: var(--primary-800);
  font-weight: 800;
  border-radius: 0.2143rem;
  padding: 0 0.1429rem;
}

:global(html.dark) .v-select-mark {
  background: var(--glow-primary-strong);
  color: var(--primary-300);
}

.v-select-option__check {
  color: var(--primary-600);
  flex-shrink: 0;
}

.v-select-empty {
  padding: 0.8571rem 0.7143rem;
  text-align: center;
  font-size: 0.8929rem;
  color: var(--text-muted);
}

:global(.iphone-screen) .v-select-box:hover:not(.is-disabled):not(.is-open) {
  border-color: var(--brand-primary);
}

:global(.iphone-screen) .v-select-box.is-open {
  border-color: var(--brand-primary);
  box-shadow: 0 0 0 0.2143rem var(--brand-soft);
}

:global(.iphone-screen) .v-select-box.is-open .v-select__prefix,
:global(.iphone-screen) .v-select__chevron.is-rotated,
:global(.iphone-screen) .v-select-option__check {
  color: var(--brand-primary);
}

:global(.iphone-screen) .v-select__toggle:hover:not(:disabled),
:global(.iphone-screen) .v-select__clear:hover {
  background: var(--brand-soft);
  color: var(--brand-primary);
}

:global(.iphone-screen) .v-select-option.is-selected {
  background: var(--brand-soft);
  color: var(--brand-primary);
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
