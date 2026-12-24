<script setup>
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { X } from 'lucide-vue-next'
import { useI18n } from '@/i18n'

const { t } = useI18n()

const props = defineProps({
  open: { type: Boolean, default: false },
  title: { type: String, default: '' },
  width: { type: String, default: '37.1429rem' },
})

const emit = defineEmits(['close'])
const panelRef = ref(null)
let previousFocus = null

watch(
  () => props.open,
  async (isOpen) => {
    if (isOpen) {
      previousFocus = typeof document !== 'undefined' ? document.activeElement : null
      await nextTick()
      panelRef.value?.focus()
    } else if (previousFocus && typeof previousFocus.focus === 'function') {
      previousFocus.focus()
      previousFocus = null
    }
  }
)

function onKeydown(e) {
  if (props.open && e.key === 'Escape') {
    emit('close')
  }
}

onMounted(() => {
  window.addEventListener('keydown', onKeydown)
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKeydown)
})
</script>

<template>
  <Teleport to="body">
    <transition name="m-sheet-slide">
      <div v-if="open" class="modal-backdrop" @click.self="emit('close')">
      <div
        ref="panelRef"
        tabindex="-1"
        class="modal-panel"
        role="dialog"
        aria-modal="true"
        :aria-label="title || t('common.dialog')"
        :style="{ maxWidth: width }"
      >
        <div class="modal-header">
          <h3 class="modal-title">{{ title }}</h3>
          <button
            type="button"
            class="icon-close-btn"
            :aria-label="t('common.closeDialog')"
            @click="emit('close')"
          >
            <X :size="16" />
          </button>
        </div>
        <div class="modal-body">
          <slot />
        </div>
        <div v-if="$slots.footer" class="modal-footer">
          <slot name="footer" />
        </div>
      </div>
      </div>
    </transition>
  </Teleport>
</template>

<style scoped>
.modal-backdrop {
  position: fixed;
  inset: 0;
  z-index: var(--z-modal);
  background: var(--alpha-ink-48);
  backdrop-filter: blur(0.2857rem);
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 1.1429rem;
}
.modal-panel {
  width: 100%;
  background: var(--bg-surface);
  border-radius: 1.1429rem;
  border: 0.1429rem solid var(--border-color);
  box-shadow: var(--shadow-modal);
  overflow: hidden;
  max-height: 90vh;
  display: flex;
  flex-direction: column;
}
.modal-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.8571rem;
  padding: 1rem 1.4286rem;
  border-bottom: 0.1429rem solid var(--border-subtle);
}
.modal-title {
  margin: 0;
  font-size: 1.1071rem;
  font-weight: 800;
  color: var(--text-primary);
}
.icon-close-btn {
  width: 2.4286rem;
  height: 2.4286rem;
  border-radius: 0.7143rem;
  border: 0.1429rem solid var(--border-color);
  background: var(--bg-surface);
  color: var(--text-secondary);
  box-shadow: 0 0.1429rem 0 0 var(--border-color);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  flex-shrink: 0;
  transition:
    background-color var(--duration-fast) ease,
    border-color var(--duration-fast) ease,
    transform 100ms ease;
}
.icon-close-btn:hover {
  background: var(--primary-50);
  border-color: var(--primary-border);
  color: var(--primary-700);
}
.icon-close-btn:active {
  transform: translateY(0.0714rem);
  box-shadow: none;
}
.modal-body {
  padding: 1.4286rem;
  overflow-y: auto;
}
.modal-footer {
  padding: 0.8571rem 1.4286rem;
  border-top: 0.1429rem solid var(--border-subtle);
  background: var(--bg-canvas);
  display: flex;
  justify-content: flex-end;
  gap: 0.5714rem;
  flex-wrap: wrap;
}
@media (max-width: 40rem) {
  .modal-backdrop {
    align-items: flex-end;
    padding: 0;
  }
  .modal-panel {
    max-width: 100% !important;
    border-radius: var(--radius-xl) var(--radius-xl) 0 0;
    max-height: 92dvh;
  }
  .modal-header {
    padding: 1rem 1.1429rem;
  }
  .modal-body {
    padding: 1.1429rem;
  }
  .modal-footer {
    padding: 0.8571rem 1.1429rem max(1.1429rem, env(safe-area-inset-bottom));
  }
  .icon-close-btn {
    width: 3.1429rem;
    height: 3.1429rem;
  }
}
</style>
