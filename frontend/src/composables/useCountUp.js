import { onBeforeUnmount, ref, watch } from 'vue'

export function useCountUp(targetGetter, durationMs = 450) {
  const initial = Number(targetGetter()) || 0
  const displayed = ref(initial)
  let rafId = null

  function animateTo(nextVal) {
    if (rafId !== null) {
      cancelAnimationFrame(rafId)
      rafId = null
    }
    const startVal = displayed.value
    const endVal = Number(nextVal) || 0
    const prefersReduced =
      typeof window !== 'undefined' &&
      typeof window.matchMedia === 'function' &&
      window.matchMedia('(prefers-reduced-motion: reduce)').matches
    if (startVal === endVal || prefersReduced || typeof requestAnimationFrame === 'undefined') {
      displayed.value = endVal
      return
    }
    const startTime = performance.now()
    const step = (now) => {
      const elapsed = now - startTime
      const progress = Math.min(1, elapsed / durationMs)
      const eased = 1 - Math.pow(1 - progress, 3)
      displayed.value = Math.round(startVal + (endVal - startVal) * eased)
      if (progress < 1) {
        rafId = requestAnimationFrame(step)
      } else {
        displayed.value = endVal
        rafId = null
      }
    }
    rafId = requestAnimationFrame(step)
  }

  watch(
    targetGetter,
    (val) => {
      animateTo(val)
    },
    { immediate: false }
  )

  onBeforeUnmount(() => {
    if (rafId !== null) {
      cancelAnimationFrame(rafId)
    }
  })

  return displayed
}
