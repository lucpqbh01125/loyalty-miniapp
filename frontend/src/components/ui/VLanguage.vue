<template>
  <div ref="rootRef" class="v-lang">
    <button
      type="button"
      class="v-lang__trigger"
      :class="{ 'is-open': isOpen }"
      :aria-expanded="String(isOpen)"
      aria-haspopup="menu"
      :title="current.label"
      @click="toggle()"
      @keydown.escape="close()"
    >
      <span class="v-lang__flag" aria-hidden="true">
        <svg v-if="current.value === 'vi'" viewBox="0 0 24 16" class="flag-svg">
          <rect width="24" height="16" rx="2.5" fill="var(--flag-vn-red)" />
          <polygon
            points="12,3.4 13.35,7.55 17.7,7.55 14.18,10.1 15.52,14.25 12,11.68 8.48,14.25 9.82,10.1 6.3,7.55 10.65,7.55"
            fill="var(--flag-vn-star)"
          />
        </svg>
        <svg v-else viewBox="0 0 24 16" class="flag-svg">
          <rect width="24" height="16" rx="2.5" fill="var(--flag-en-blue)" />
          <path d="M0 0 L24 16 M24 0 L0 16" stroke="var(--color-white)" stroke-width="3" />
          <path d="M0 0 L24 16 M24 0 L0 16" stroke="var(--flag-en-red)" stroke-width="1.3" />
          <path d="M12 0 V16 M0 8 H24" stroke="var(--color-white)" stroke-width="4.4" />
          <path d="M12 0 V16 M0 8 H24" stroke="var(--flag-en-red)" stroke-width="2.4" />
        </svg>
      </span>
      <span class="v-lang__label">{{ current.label }}</span>
      <span class="v-lang__short">{{ current.short }}</span>
      <ChevronDown :size="14" class="v-lang__chevron" :class="{ 'is-rotated': isOpen }" />
    </button>

    <Transition name="v-lang-pop">
      <div v-if="isOpen" class="v-lang__menu" role="menu">
        <button
          v-for="item in LANGUAGES"
          :key="item.value"
          type="button"
          role="menuitemradio"
          class="v-lang__option"
          :class="{ 'is-active': locale === item.value }"
          :aria-checked="locale === item.value"
          @click="choose(item.value)"
        >
          <span class="v-lang__flag" aria-hidden="true">
            <svg v-if="item.value === 'vi'" viewBox="0 0 24 16" class="flag-svg">
              <rect width="24" height="16" rx="2.5" fill="var(--flag-vn-red)" />
              <polygon
                points="12,3.4 13.35,7.55 17.7,7.55 14.18,10.1 15.52,14.25 12,11.68 8.48,14.25 9.82,10.1 6.3,7.55 10.65,7.55"
                fill="var(--flag-vn-star)"
              />
            </svg>
            <svg v-else viewBox="0 0 24 16" class="flag-svg">
              <rect width="24" height="16" rx="2.5" fill="var(--flag-en-blue)" />
              <path d="M0 0 L24 16 M24 0 L0 16" stroke="var(--color-white)" stroke-width="3" />
              <path d="M0 0 L24 16 M24 0 L0 16" stroke="var(--flag-en-red)" stroke-width="1.3" />
              <path d="M12 0 V16 M0 8 H24" stroke="var(--color-white)" stroke-width="4.4" />
              <path d="M12 0 V16 M0 8 H24" stroke="var(--flag-en-red)" stroke-width="2.4" />
            </svg>
          </span>
          <span class="v-lang__opt-text">{{ item.label }}</span>
          <Check v-if="locale === item.value" :size="14" class="v-lang__check" />
        </button>
      </div>
    </Transition>
  </div>
</template>

<script setup>
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { Check, ChevronDown } from 'lucide-vue-next'
import { useI18n } from '@/i18n'

const LANGUAGES = [
  { value: 'vi', label: 'Tiếng Việt', short: 'VI' },
  { value: 'en', label: 'English', short: 'EN' },
]

const { locale, setLocale } = useI18n()
const rootRef = ref(null)
const isOpen = ref(false)

const current = computed(() => LANGUAGES.find((l) => l.value === locale.value) || LANGUAGES[0])

function toggle() {
  isOpen.value = !isOpen.value
}

function close() {
  isOpen.value = false
}

function choose(val) {
  setLocale(val)
  close()
}

function onOutsideClick(event) {
  if (rootRef.value && !rootRef.value.contains(event.target)) {
    close()
  }
}

onMounted(() => {
  document.addEventListener('mousedown', onOutsideClick)
})

onBeforeUnmount(() => {
  document.removeEventListener('mousedown', onOutsideClick)
})
</script>

<style scoped>
.v-lang {
  position: relative;
  flex-shrink: 0;
}

.v-lang__trigger {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  height: 2.4286rem;
  padding: 0 0.7143rem;
  border-radius: 0.7143rem;
  border: 0.1429rem solid var(--border-subtle);
  background: var(--bg-surface);
  color: var(--text-primary);
  font-family: inherit;
  font-size: 0.8929rem;
  font-weight: 700;
  cursor: pointer;
  transition:
    border-color 140ms ease,
    background-color 140ms ease,
    box-shadow 140ms ease;
}

.v-lang__trigger:hover,
.v-lang__trigger.is-open {
  border-color: var(--primary-500);
  background: var(--primary-50);
}

.v-lang__flag {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.flag-svg {
  width: 1.4286rem;
  height: 1rem;
  border-radius: 0.2143rem;
  box-shadow: 0 0 0 0.0714rem var(--alpha-black-8);
  display: block;
}

.v-lang__label {
  white-space: nowrap;
}

.v-lang__short {
  display: none;
  font-size: 0.8214rem;
  letter-spacing: 0.03em;
}

.v-lang__chevron {
  color: var(--text-muted);
  transition:
    transform 160ms ease,
    color 140ms ease;
  flex-shrink: 0;
}

.v-lang__chevron.is-rotated {
  transform: rotate(180deg);
  color: var(--primary-600);
}

.v-lang__menu {
  position: absolute;
  top: calc(100% + 0.5rem);
  right: 0;
  min-width: 11.2857rem;
  padding: 0.3571rem;
  background: var(--bg-surface);
  border: 0.1429rem solid var(--border-color);
  border-radius: 0.9286rem;
  box-shadow:
    0 0.8571rem 2rem var(--glow-dark),
    0 0.2143rem 0 0 var(--border-subtle);
  z-index: var(--z-dropdown);
}

.v-lang__option {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 0.6429rem;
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
    background-color 120ms ease,
    color 120ms ease;
}

.v-lang__option:hover {
  background: var(--primary-50);
}

.v-lang__option.is-active {
  background: var(--primary-100);
  color: var(--primary-750);
}

:global(html.dark) .v-lang__option.is-active {
  color: var(--primary-400);
}

.v-lang__opt-text {
  flex: 1;
  white-space: nowrap;
}

.v-lang__check {
  color: var(--primary-600);
  flex-shrink: 0;
}

.v-lang-pop-enter-active,
.v-lang-pop-leave-active {
  transition:
    opacity 120ms ease,
    transform 120ms ease;
}
.v-lang-pop-enter-from,
.v-lang-pop-leave-to {
  opacity: 0;
  transform: translateY(-0.2857rem);
}

@media (max-width: 45rem) {
  .v-lang__label {
    display: none;
  }
  .v-lang__short {
    display: inline;
  }
  .v-lang__trigger {
    padding: 0 0.5714rem;
    gap: 0.3571rem;
  }
}

@media (max-width: 30rem) {
  .v-lang__trigger {
    height: 2.2857rem;
    padding: 0 0.4286rem;
    gap: 0.2857rem;
  }
  .v-lang__chevron {
    display: none;
  }
}
</style>
