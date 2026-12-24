<script setup>
import { toPublicAssetUrl } from '@/utils/productMedia'

const cardWaveUrl = toPublicAssetUrl('/images/membership/card-wave.svg')
const giftCrystalUrl = toPublicAssetUrl('/images/membership/gift-crystal-gold.png')
const logoPrUrl = toPublicAssetUrl('/images/membership/logo-pr.svg')
const sparkleGoldUrl = toPublicAssetUrl('/images/membership/sparkle-gold.svg')

defineProps({
  brandName: { type: String, default: 'PrimeraLabs' },
  logoText: { type: String, default: 'PR' },
  cardTitle: { type: String, default: '' },
})
</script>

<template>
  <section class="mh-hero" aria-hidden="true">
    <div class="mh-bg" />
    <div class="mh-ground-shadow" />

    <!-- Tilted Metallic Satin Membership Card -->
    <div class="mh-card-wrap">
      <div class="mh-card">
        <div class="mh-card-texture" />
        <div class="mh-card-grain" />
        <div class="mh-card-shimmer" />
        <img :src="cardWaveUrl" alt="" class="mh-card-wave" />

        <div class="mh-card-content">
          <div class="mh-brand-row">
            <img
              v-if="!logoText || logoText.toUpperCase() === 'PR'"
              :src="logoPrUrl"
              alt=""
              class="mh-logo-img"
            />
            <span v-else class="mh-logo-text">{{ logoText }}</span>
            <span class="mh-brand-sep" />
            <span class="mh-brand-name">{{ brandName }}</span>
          </div>

          <div class="mh-card-title">{{ cardTitle }}</div>
        </div>
      </div>
    </div>

    <!-- 3D Crystal Mint Gift Box with Champagne Gold Bow -->
    <div class="mh-gift-shadow" />
    <img :src="giftCrystalUrl" alt="" class="mh-gift-3d" />

    <!-- 2 Metallic Gold 4-Point Sparkles -->
    <img :src="sparkleGoldUrl" alt="" class="mh-sparkle mh-sparkle--top" />
    <img :src="sparkleGoldUrl" alt="" class="mh-sparkle mh-sparkle--bottom" />
  </section>
</template>

<style scoped>
.mh-hero {
  position: relative;
  width: 100%;
  aspect-ratio: 1.46;
  overflow: hidden;
  user-select: none;
  pointer-events: none;
}

.mh-bg {
  position: absolute;
  inset: 0;
  background: radial-gradient(
    ellipse at 48% 40%,
    var(--color-white) 0%,
    color-mix(in srgb, var(--brand-primary) 9%, var(--color-white)) 45%,
    color-mix(in srgb, var(--brand-primary) 17%, var(--color-white)) 100%
  );
}

.mh-ground-shadow {
  position: absolute;
  left: 14%;
  bottom: 11%;
  width: 66%;
  height: 9%;
  border-radius: var(--radius-full);
  background: color-mix(in srgb, var(--brand-primary) 65%, var(--ink-950));
  opacity: 0.22;
  filter: blur(0.8571rem);
  transform: rotate(-3deg);
  z-index: 1;
}

.mh-card-wrap {
  position: absolute;
  left: 8%;
  top: 19%;
  width: 74%;
  aspect-ratio: 1.65;
  z-index: 2;
  animation: mh-card-float 5s ease-in-out infinite;
}

.mh-card {
  position: relative;
  width: 100%;
  height: 100%;
  border-radius: 1.0714rem;
  transform: rotate(-5deg);
  background: var(--brand-gradient);
  border: 0.0714rem solid var(--alpha-white-24);
  filter: drop-shadow(0 1rem 0.8571rem var(--alpha-ink-22));
  overflow: hidden;
}

.mh-card-texture {
  position: absolute;
  inset: 0;
  background:
    radial-gradient(ellipse at 22% 24%, var(--alpha-white-28) 0%, transparent 48%),
    radial-gradient(ellipse at 72% 76%, var(--alpha-black-35) 0%, transparent 56%),
    linear-gradient(
      125deg,
      var(--alpha-white-14) 0%,
      transparent 34%,
      var(--alpha-black-6) 62%,
      var(--alpha-white-18) 100%
    );
}

.mh-card-grain {
  position: absolute;
  inset: 0;
  opacity: 0.06;
  background-image: repeating-radial-gradient(
    circle at 0 0,
    transparent 0,
    var(--alpha-white-10) 0.0714rem,
    transparent 0.1429rem
  );
  mix-blend-mode: overlay;
}

.mh-card-shimmer {
  position: absolute;
  inset: -20%;
  background: linear-gradient(
    110deg,
    transparent 38%,
    var(--alpha-white-16) 50%,
    transparent 62%
  );
  transform: translateX(-100%);
  animation: mh-shimmer 8s ease-in-out infinite;
}

.mh-card-wave {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  pointer-events: none;
}

.mh-card-content {
  position: relative;
  z-index: 2;
  width: 100%;
  height: 100%;
  padding: 9% 8.5%;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  color: var(--color-white);
}

.mh-brand-row {
  display: flex;
  align-items: center;
  gap: 0.6429rem;
}

.mh-logo-img {
  height: 1.5rem;
  width: auto;
  display: block;
  flex-shrink: 0;
}

.mh-logo-text {
  font-size: 1.3571rem;
  font-weight: 800;
  letter-spacing: -0.02em;
  line-height: 1;
  color: var(--color-white);
}

.mh-brand-sep {
  width: 0.0714rem;
  height: 1.1429rem;
  background: var(--alpha-white-36);
  flex-shrink: 0;
}

.mh-brand-name {
  font-size: 1.0714rem;
  font-weight: 600;
  color: var(--color-white);
  letter-spacing: -0.01em;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.mh-card-title {
  font-size: 1rem;
  font-weight: 600;
  letter-spacing: 0.0357rem;
  color: var(--color-white);
  opacity: 0.96;
}

.mh-gift-shadow {
  position: absolute;
  right: 9%;
  bottom: 11%;
  width: 26%;
  height: 5.5%;
  border-radius: var(--radius-full);
  background: color-mix(in srgb, var(--brand-primary) 65%, var(--ink-950));
  opacity: 0.2;
  filter: blur(0.7143rem);
  z-index: 3;
}

.mh-gift-3d {
  position: absolute;
  right: 4%;
  bottom: 14%;
  width: 36%;
  height: auto;
  z-index: 4;
  filter: drop-shadow(0 0.8571rem 0.7143rem var(--alpha-ink-20));
  animation: mh-gift-float 4s ease-in-out infinite;
}

.mh-sparkle {
  position: absolute;
  z-index: 5;
  animation: mh-sparkle-twinkle 3s ease-in-out infinite;
}

.mh-sparkle--top {
  top: 13%;
  right: 8.5%;
  width: 1.0714rem;
  height: 1.0714rem;
}

.mh-sparkle--bottom {
  bottom: 11.5%;
  right: 36.5%;
  width: 0.8571rem;
  height: 0.8571rem;
  animation-delay: 1.4s;
}

@keyframes mh-card-float {
  0%,
  100% {
    transform: translateY(0);
  }
  50% {
    transform: translateY(-0.2143rem);
  }
}

@keyframes mh-gift-float {
  0%,
  100% {
    transform: translateY(0);
  }
  50% {
    transform: translateY(-0.2857rem);
  }
}

@keyframes mh-sparkle-twinkle {
  0%,
  100% {
    opacity: 0.92;
    transform: scale(1);
  }
  50% {
    opacity: 0.58;
    transform: scale(0.84);
  }
}

@keyframes mh-shimmer {
  0%,
  70% {
    transform: translateX(-110%);
  }
  100% {
    transform: translateX(120%);
  }
}

@media (prefers-reduced-motion: reduce) {
  .mh-card-wrap,
  .mh-gift-3d,
  .mh-sparkle,
  .mh-card-shimmer {
    animation: none;
  }
}
</style>
