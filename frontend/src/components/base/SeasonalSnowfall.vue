<script setup>
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useSeasonalTheme } from '@/composables/useSeasonalTheme'

defineProps({
  scope: {
    type: String,
    default: 'web',
    validator: (v) => ['web', 'mobile'].includes(v),
  },
})

const { isSnowActive } = useSeasonalTheme()

const FLAKES = [
  { id: 1, left: '5%', delay: '0s', duration: '9s', size: 'sm' },
  { id: 2, left: '12%', delay: '2.2s', duration: '11s', size: 'md' },
  { id: 3, left: '20%', delay: '1.1s', duration: '8.5s', size: 'sm' },
  { id: 4, left: '28%', delay: '3.6s', duration: '12s', size: 'lg' },
  { id: 5, left: '37%', delay: '0.6s', duration: '10s', size: 'sm' },
  { id: 6, left: '45%', delay: '4.1s', duration: '9.5s', size: 'md' },
  { id: 7, left: '54%', delay: '1.8s', duration: '11.5s', size: 'sm' },
  { id: 8, left: '62%', delay: '2.9s', duration: '8.8s', size: 'md' },
  { id: 9, left: '70%', delay: '0.4s', duration: '10.5s', size: 'sm' },
  { id: 10, left: '78%', delay: '3.2s', duration: '9.2s', size: 'lg' },
  { id: 11, left: '85%', delay: '1.5s', duration: '10.8s', size: 'sm' },
  { id: 12, left: '92%', delay: '2.6s', duration: '9.6s', size: 'md' },
  { id: 13, left: '49%', delay: '5.1s', duration: '11.2s', size: 'lg' },
  { id: 14, left: '16%', delay: '4.7s', duration: '9.8s', size: 'sm' },
]

// Gradually builds up a soft snowdrift at the bottom while snow falls
const accumulation = ref(0.12)
let driftTimer = null

function startDrift() {
  if (driftTimer) return
  driftTimer = setInterval(() => {
    if (accumulation.value >= 1) {
      clearInterval(driftTimer)
      driftTimer = null
      return
    }
    accumulation.value = Math.min(1, Number((accumulation.value + 0.04).toFixed(3)))
  }, 1200)
}

function stopDrift() {
  if (driftTimer) {
    clearInterval(driftTimer)
    driftTimer = null
  }
}

watch(
  isSnowActive,
  (active) => {
    if (active) {
      startDrift()
    } else {
      stopDrift()
      accumulation.value = 0.12
    }
  },
  { immediate: true }
)

onMounted(() => {
  if (isSnowActive.value) startDrift()
})

onBeforeUnmount(() => {
  stopDrift()
})

const driftStyle = computed(() => ({
  transform: `scaleY(${accumulation.value})`,
  opacity: Math.min(0.92, 0.35 + accumulation.value * 0.57),
}))
</script>

<template>
  <div v-if="isSnowActive" class="xmas-snow-layer" :class="`scope-${scope}`" aria-hidden="true">
    <span
      v-for="flake in FLAKES"
      :key="flake.id"
      class="xmas-flake"
      :class="`flake-${flake.size}`"
      :style="{
        left: flake.left,
        animationDelay: flake.delay,
        animationDuration: flake.duration,
      }"
    />

    <div class="xmas-snow-drift" :style="driftStyle">
      <svg viewBox="0 0 360 36" preserveAspectRatio="none" class="xmas-drift-svg">
        <path
          d="M0,26 C42,14 84,22 132,16 C182,10 224,24 274,15 C312,9 340,18 360,22 L360,36 L0,36 Z"
          fill="var(--xmas-snow-soft)"
        />
        <path
          d="M0,30 C54,20 108,28 168,22 C226,16 276,27 360,24 L360,36 L0,36 Z"
          fill="var(--xmas-snow-flake)"
        />
      </svg>
    </div>
  </div>
</template>

<style scoped>
.xmas-snow-layer {
  position: absolute;
  inset: 0;
  overflow: hidden;
  pointer-events: none;
  z-index: 5;
}

.xmas-snow-layer.scope-web {
  position: fixed;
  z-index: 40;
}

.xmas-flake {
  position: absolute;
  top: -1rem;
  border-radius: 50%;
  background: var(--xmas-snow-flake);
  box-shadow: 0 0 0.3571rem var(--xmas-snow-soft);
  opacity: 0;
  animation-name: xmas-fall;
  animation-timing-function: linear;
  animation-iteration-count: infinite;
}

.scope-web .xmas-flake {
  background: var(--xmas-snow-soft);
}

.flake-sm {
  width: 0.2857rem;
  height: 0.2857rem;
}

.flake-md {
  width: 0.4286rem;
  height: 0.4286rem;
}

.flake-lg {
  width: 0.5rem;
  height: 0.5rem;
}

@keyframes xmas-fall {
  0% {
    transform: translate3d(0, -0.5rem, 0);
    opacity: 0;
  }
  12% {
    opacity: 0.72;
  }
  45% {
    transform: translate3d(0.75rem, 45vh, 0);
  }
  75% {
    transform: translate3d(-0.45rem, 78vh, 0);
    opacity: 0.58;
  }
  100% {
    transform: translate3d(0.6rem, 100vh, 0);
    opacity: 0;
  }
}

.scope-mobile .xmas-flake {
  animation-name: xmas-fall-mobile;
}

@keyframes xmas-fall-mobile {
  0% {
    transform: translate3d(0, -0.5rem, 0);
    opacity: 0;
  }
  12% {
    opacity: 0.78;
  }
  45% {
    transform: translate3d(0.65rem, 16rem, 0);
  }
  75% {
    transform: translate3d(-0.35rem, 29rem, 0);
    opacity: 0.52;
  }
  100% {
    transform: translate3d(0.45rem, 44rem, 0);
    opacity: 0;
  }
}

.xmas-snow-drift {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  height: 2.2857rem;
  transform-origin: bottom center;
  transition:
    transform 1.2s ease-out,
    opacity 1.2s ease-out;
  pointer-events: none;
}

.scope-web .xmas-snow-drift {
  height: 2.8571rem;
}

.xmas-drift-svg {
  display: block;
  width: 100%;
  height: 100%;
}

@media (prefers-reduced-motion: reduce) {
  .xmas-snow-layer {
    display: none;
  }
}
</style>
