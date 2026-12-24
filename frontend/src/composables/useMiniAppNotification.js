import { computed } from 'vue'
import {
  clearMiniAppToasts,
  dismissMiniAppToast,
  miniAppNotifyStore,
  notify,
  resolveMiniAppToast,
} from '@/services/miniappNotification.service'

export function useMiniAppNotification() {
  const currentToast = computed(() => miniAppNotifyStore.current)
  const currentText = computed(() => resolveMiniAppToast(miniAppNotifyStore.current).text)

  return {
    notify,
    currentToast,
    currentText,
    dismiss: dismissMiniAppToast,
    clear: clearMiniAppToasts,
  }
}
