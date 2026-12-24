<script setup>
import { AlertTriangle, BellRing, CheckCircle2, Info, X } from 'lucide-vue-next'
import { dismissToast, resolveToast, toastStore } from '@/stores/toast.store'
import { formatPointsDelta } from '@/composables/useFormat'
import { isNativeZaloMiniAppMode } from '@/services/zalo.bridge'
import { useI18n } from '@/i18n'

const { t } = useI18n()
const nativeZalo = isNativeZaloMiniAppMode()
</script>

<template>
  <div class="toast-stack" :class="{ 'toast-stack--native': nativeZalo }" aria-live="polite">
    <transition-group name="toast-slide">
      <div
        v-for="item in toastStore.items"
        :key="item.id"
        class="toast-item"
        :class="`toast-${item.type}`"
        role="status"
      >
        <div class="toast-icon">
          <BellRing v-if="item.type === 'points'" :size="17" />
          <CheckCircle2 v-else-if="item.type === 'success'" :size="17" />
          <AlertTriangle v-else-if="item.type === 'error' || item.type === 'warning'" :size="17" />
          <Info v-else :size="17" />
        </div>

        <div class="toast-body">
          <div class="toast-head">
            <span class="toast-title">{{ resolveToast(item).title }}</span>
            <span
              v-if="item.pointsDelta !== null && item.pointsDelta !== undefined"
              class="points-pill tabular"
            >
              {{ formatPointsDelta(item.pointsDelta) }}
            </span>
          </div>
          <div v-if="resolveToast(item).message" class="toast-msg">
            {{ resolveToast(item).message }}
          </div>
        </div>

        <button
          type="button"
          class="toast-x"
          :aria-label="t('notification.closeToast')"
          @click="dismissToast(item.id)"
        >
          <X :size="14" />
        </button>
      </div>
    </transition-group>
  </div>
</template>

<style scoped>
.toast-stack {
  position: fixed;
  top: calc(var(--sysbar-height) + 0.8571rem);
  right: 1.2857rem;
  z-index: var(--z-toast);
  display: flex;
  flex-direction: column;
  gap: 0.7143rem;
  max-width: 27.8571rem;
  width: calc(100vw - 2rem);
  pointer-events: none;
}

.toast-stack--native {
  top: 1rem;
}

.toast-item {
  pointer-events: auto;
  display: flex;
  align-items: flex-start;
  gap: 0.7857rem;
  padding: 0.8571rem 0.9286rem;
  border-radius: 1rem;
  background: var(--bg-surface);
  border: 0.1429rem solid var(--border-color);
  box-shadow:
    0 0.8571rem 2rem var(--glow-dark),
    0 0.2143rem 0 0 var(--border-subtle);
  color: var(--text-primary);
}

.toast-points {
  background: var(--toast-points-bg);
  border-color: var(--toast-points-border);
  box-shadow: var(--toast-points-shadow);
}

.toast-success {
  background: var(--toast-success-bg);
  border-color: var(--toast-success-border);
  box-shadow: var(--toast-success-shadow);
}

.toast-warning {
  background: var(--toast-warning-bg);
  border-color: var(--toast-warning-border);
  box-shadow: var(--toast-warning-shadow);
}

.toast-error {
  background: var(--toast-error-bg);
  border-color: var(--toast-error-border);
  box-shadow: var(--toast-error-shadow);
}

.toast-info {
  background: var(--toast-info-bg);
  border-color: var(--toast-info-border);
  box-shadow: var(--toast-info-shadow);
}

.toast-icon {
  width: 2.4286rem;
  height: 2.4286rem;
  border-radius: 0.7143rem;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.toast-points .toast-icon {
  background: var(--primary-600);
  color: var(--color-white);
  border: 0.1429rem solid var(--primary-500);
}

.toast-success .toast-icon {
  background: var(--emerald-100);
  color: var(--emerald-900);
}

.toast-warning .toast-icon {
  background: var(--amber-100);
  color: var(--amber-725);
}

.toast-error .toast-icon {
  background: var(--rose-100);
  color: var(--rose-800);
}

.toast-info .toast-icon {
  background: var(--sky-100);
  color: var(--sky-800);
}

.toast-body {
  flex: 1;
  min-width: 0;
  padding-top: 0.0714rem;
}

.toast-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
}

.toast-title {
  font-size: 0.9286rem;
  font-weight: 800;
  line-height: 1.35;
  color: var(--text-primary);
}

.toast-msg {
  font-size: 0.8929rem;
  line-height: 1.45;
  margin-top: 0.1429rem;
  color: var(--text-secondary);
  overflow-wrap: anywhere;
}

.points-pill {
  font-size: 0.8214rem;
  font-weight: 800;
  padding: 0.1429rem 0.5714rem;
  border-radius: var(--radius-full);
  background: var(--primary-600);
  border: 0.1429rem solid var(--primary-500);
  color: var(--color-white);
  white-space: nowrap;
  flex-shrink: 0;
}

.toast-x {
  border: none;
  background: transparent;
  color: var(--text-muted);
  cursor: pointer;
  width: 2rem;
  height: 2rem;
  border-radius: 0.5714rem;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  transition:
    background-color 120ms ease,
    color 120ms ease;
}

.toast-x:hover {
  background: var(--alpha-black-6);
  color: var(--text-primary);
}

.toast-slide-enter-active,
.toast-slide-leave-active {
  transition: all 220ms cubic-bezier(0.22, 1, 0.36, 1);
}

.toast-slide-enter-from,
.toast-slide-leave-to {
  opacity: 0;
  transform: translateY(-0.7143rem) translateX(1.1429rem);
}

@media (max-width: 40rem) {
  .toast-stack {
    top: 0.7143rem;
    left: 0.7143rem;
    right: 0.7143rem;
    width: auto;
    max-width: none;
  }
}
</style>
