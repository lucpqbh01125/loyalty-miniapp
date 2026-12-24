import { onBeforeUnmount, ref, watch } from 'vue'

/**
 * Delays showing a skeleton loader briefly (default 200ms) so fast API
 * responses never cause a loading flash, while slow responses smoothly show
 * the skeleton until loading finishes.
 */
export function useDelayedLoading(loadingSource, delayMs = 200) {
  const showSkeleton = ref(false)
  let timer = null

  function clearTimer() {
    if (timer !== null) {
      clearTimeout(timer)
      timer = null
    }
  }

  watch(
    loadingSource,
    (isLoading) => {
      clearTimer()
      if (!isLoading) {
        showSkeleton.value = false
        return
      }
      timer = setTimeout(() => {
        showSkeleton.value = true
        timer = null
      }, delayMs)
    },
    { immediate: true }
  )

  onBeforeUnmount(() => {
    clearTimer()
  })

  return showSkeleton
}
