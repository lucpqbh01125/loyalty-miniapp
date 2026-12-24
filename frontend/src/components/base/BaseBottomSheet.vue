<script setup>
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { X } from 'lucide-vue-next'
import { useI18n } from '@/i18n'

const { t } = useI18n()

const props = defineProps({
  open: { type: Boolean, default: false },
  title: { type: String, default: '' },
})

const emit = defineEmits(['close'])
const sheetRef = ref(null)
let previousFocus = null

function onKeydown(e) {
  if (props.open && e.key === 'Escape') {
    emit('close')
  }
}

watch(
  () => props.open,
  async (isOpen) => {
    if (isOpen) {
      previousFocus = typeof document !== 'undefined' ? document.activeElement : null
      await nextTick()
      sheetRef.value?.focus({ preventScroll: true })
    } else if (previousFocus && typeof previousFocus.focus === 'function') {
      previousFocus.focus({ preventScroll: true })
      previousFocus = null
    }
  }
)

onMounted(() => {
  window.addEventListener('keydown', onKeydown)
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKeydown)
})
</script>

<template>
  <transition name="sheet-fade">
    <div v-if="open" class="sheet-overlay" @click.self="emit('close')">
      <div
        ref="sheetRef"
        tabindex="-1"
        class="sheet-card"
        role="dialog"
        aria-modal="true"
        :aria-label="title || t('common.detailSheet')"
      >
        <div class="sheet-handle" />
        <div class="sheet-head">
          <h4 class="sheet-title">{{ title }}</h4>
          <button
            type="button"
            class="sheet-close"
            :aria-label="t('common.close')"
            @click="emit('close')"
          >
            <X :size="18" />
          </button>
        </div>
        <div class="sheet-content">
          <slot />
        </div>
      </div>
    </div>
  </transition>
</template>

<style scoped>
.sheet-overlay {
  position: absolute;
  inset: 0;
  z-index: var(--z-sheet);
  background: var(--alpha-ink-52);
  display: flex;
  align-items: flex-end;
  will-change: opacity;
}

.sheet-card {
  width: 100%;
  background: var(--bg-surface);
  border-radius: var(--radius-2xl) var(--radius-2xl) 0 0;
  padding: 0.7143rem 1.2857rem calc(1.1429rem + env(safe-area-inset-bottom, 0rem));
  max-height: 90%;
  overflow-y: auto;
  box-shadow: 0 -0.8571rem 2.4286rem var(--alpha-ink-22);
  outline: none;
  contain: layout style;
  will-change: transform;
  transform: translate3d(0, 0, 0);
}

.sheet-handle {
  width: 3.1429rem;
  height: 0.3571rem;
  background: var(--border-strong);
  border-radius: var(--radius-full);
  margin: 0 auto 0.8571rem;
}

.sheet-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.7143rem;
  margin-bottom: 1rem;
  padding-bottom: 0.7857rem;
  border-bottom: 0.0714rem solid var(--border-subtle);
}

.sheet-title {
  margin: 0;
  font-size: 1.1429rem;
  font-weight: 800;
  color: var(--text-primary);
}

.sheet-close {
  width: 2.4286rem;
  height: 2.4286rem;
  border-radius: var(--radius-full);
  border: 0.0714rem solid var(--border-color);
  background: var(--bg-subtle);
  color: var(--text-secondary);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  flex-shrink: 0;
  transition:
    transform var(--duration-fast) var(--spring-bounce),
    background-color var(--duration-fast) ease;
}

.sheet-close:active {
  transform: scale(0.92);
}

.sheet-fade-enter-active {
  transition: opacity 240ms cubic-bezier(0.22, 1, 0.36, 1);
}

.sheet-fade-leave-active {
  transition: opacity 180ms ease-in;
}

.sheet-fade-enter-active .sheet-card {
  transition: transform 240ms cubic-bezier(0.22, 1, 0.36, 1);
}

.sheet-fade-leave-active .sheet-card {
  transition: transform 180ms ease-in;
}

.sheet-fade-enter-from,
.sheet-fade-leave-to {
  opacity: 0;
}

.sheet-fade-enter-from .sheet-card,
.sheet-fade-leave-to .sheet-card {
  transform: translate3d(0, 100%, 0);
}

@media (prefers-reduced-motion: reduce) {
  .sheet-fade-enter-active,
  .sheet-fade-leave-active,
  .sheet-fade-enter-active .sheet-card,
  .sheet-fade-leave-active .sheet-card {
    transition: none;
  }
}
</style>
