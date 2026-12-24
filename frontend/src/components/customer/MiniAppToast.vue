<script setup>
import { AlertTriangle, BellRing, CheckCircle2, Info } from 'lucide-vue-next'
import { formatPointsDelta } from '@/composables/useFormat'
import { useMiniAppNotification } from '@/composables/useMiniAppNotification'
import { isNativeZaloMiniAppMode } from '@/services/zalo.bridge'

const { currentToast, currentText, dismiss } = useMiniAppNotification()
const nativeZalo = isNativeZaloMiniAppMode()
</script>

<template>
  <div
    class="miniapp-toast-host"
    :class="{ 'miniapp-toast-host--native': nativeZalo }"
    aria-live="polite"
  >
    <transition name="miniapp-toast-pop">
      <div
        v-if="currentToast"
        :key="currentToast.id"
        class="miniapp-toast-pill"
        :class="`miniapp-toast--${currentToast.type}`"
        role="status"
        @click="dismiss(currentToast.id)"
      >
        <span class="miniapp-toast-ico" aria-hidden="true">
          <BellRing v-if="currentToast.type === 'points'" :size="16" />
          <CheckCircle2 v-else-if="currentToast.type === 'success'" :size="16" />
          <AlertTriangle
            v-else-if="currentToast.type === 'error' || currentToast.type === 'warning'"
            :size="16"
          />
          <Info v-else :size="16" />
        </span>

        <span class="miniapp-toast-text">{{ currentText }}</span>

        <span
          v-if="currentToast.pointsDelta !== null && currentToast.pointsDelta !== undefined"
          class="miniapp-toast-pts tabular"
        >
          {{ formatPointsDelta(currentToast.pointsDelta) }}
        </span>
      </div>
    </transition>
  </div>
</template>

<style scoped>
.miniapp-toast-host {
  position: absolute;
  top: 4.5rem;
  left: 0.8571rem;
  right: 0.8571rem;
  z-index: var(--z-toast);
  display: flex;
  justify-content: center;
  pointer-events: none;
}

.miniapp-toast-host--native {
  position: fixed;
  top: max(3.75rem, calc(env(safe-area-inset-top) + 3.25rem));
  left: max(0.8571rem, env(safe-area-inset-left));
  right: max(0.8571rem, env(safe-area-inset-right));
}

.miniapp-toast-pill {
  pointer-events: auto;
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  max-width: min(23.5rem, 100%);
  padding: 0.5714rem 0.8571rem;
  border-radius: 0.8571rem;
  background: var(--bg-surface);
  border: 0.0714rem solid var(--border-color);
  box-shadow: var(--shadow-card);
  color: var(--text-primary);
  cursor: pointer;
}

.miniapp-toast--points {
  background: var(--brand-soft, var(--toast-points-bg));
  border-color: var(--brand-primary, var(--toast-points-border));
}

.miniapp-toast--success {
  background: var(--toast-success-bg);
  border-color: var(--toast-success-border);
}

.miniapp-toast--warning {
  background: var(--toast-warning-bg);
  border-color: var(--toast-warning-border);
}

.miniapp-toast--error {
  background: var(--toast-error-bg);
  border-color: var(--toast-error-border);
}

.miniapp-toast--info {
  background: var(--toast-info-bg);
  border-color: var(--toast-info-border);
}

.miniapp-toast-ico {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.miniapp-toast--points .miniapp-toast-ico {
  color: var(--brand-primary, var(--primary-600));
}

.miniapp-toast--success .miniapp-toast-ico {
  color: var(--emerald-700);
}

.miniapp-toast--warning .miniapp-toast-ico {
  color: var(--amber-725);
}

.miniapp-toast--error .miniapp-toast-ico {
  color: var(--rose-700);
}

.miniapp-toast--info .miniapp-toast-ico {
  color: var(--sky-700);
}

.miniapp-toast-text {
  font-size: 0.9286rem;
  font-weight: 600;
  line-height: 1.35;
  color: var(--text-primary);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
  overflow-wrap: anywhere;
}

.miniapp-toast-pts {
  font-size: 0.7857rem;
  font-weight: 800;
  padding: 0.1429rem 0.5rem;
  border-radius: var(--radius-full);
  background: var(--brand-primary, var(--primary-600));
  color: var(--color-white);
  white-space: nowrap;
  flex-shrink: 0;
}

.miniapp-toast-pop-enter-active,
.miniapp-toast-pop-leave-active {
  transition:
    opacity 180ms cubic-bezier(0.22, 1, 0.36, 1),
    transform 180ms cubic-bezier(0.22, 1, 0.36, 1);
}

.miniapp-toast-pop-enter-from,
.miniapp-toast-pop-leave-to {
  opacity: 0;
  transform: translateY(-0.5rem) scale(0.96);
}
</style>
