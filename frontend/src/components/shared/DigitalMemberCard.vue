<script setup>
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { Crown, QrCode, Snowflake } from 'lucide-vue-next'
import { getTierLabel } from '@/constants'
import { useCountUp } from '@/composables/useCountUp'
import { formatNumber } from '@/composables/useFormat'
import { useSeasonalTheme } from '@/composables/useSeasonalTheme'
import { useI18n } from '@/i18n'

const { t } = useI18n()
const { isChristmasSeason } = useSeasonalTheme()

const props = defineProps({
  brandName: { type: String, default: 'Primera Loyalty' },
  memberName: { type: String, default: '' },
  memberCode: { type: String, default: 'MBR-0000' },
  tier: { type: String, default: 'STANDARD' },
  tierMultiplier: { type: [Number, String], default: 1 },
  availablePoints: { type: Number, default: 0 },
  lockedPoints: { type: Number, default: 0 },
  tierProgress: { type: Object, default: null },
  expiringSoonPoints: { type: Number, default: 0 },
  clickable: { type: Boolean, default: false },
  tierUpKey: { type: Number, default: 0 },
})

const resolvedMemberName = computed(() => props.memberName || t('common.member'))
const animatedPoints = useCountUp(() => props.availablePoints, 450)
const tierCelebrating = ref(false)
let tierTimer = null

watch(
  () => props.tierUpKey,
  (nextKey, prevKey) => {
    if (!nextKey || nextKey === prevKey) return
    const prefersReduced =
      typeof window !== 'undefined' &&
      typeof window.matchMedia === 'function' &&
      window.matchMedia('(prefers-reduced-motion: reduce)').matches
    if (prefersReduced) return
    if (tierTimer) clearTimeout(tierTimer)
    tierCelebrating.value = true
    tierTimer = setTimeout(() => {
      tierCelebrating.value = false
      tierTimer = null
    }, 700)
  }
)

onBeforeUnmount(() => {
  if (tierTimer) clearTimeout(tierTimer)
})

const progressPct = computed(() => {
  return Math.min(100, Math.max(0, Number(props.tierProgress?.progress_percent ?? 0)))
})

const ringCircumference = 2 * Math.PI * 22
const ringOffset = computed(() => ringCircumference * (1 - progressPct.value / 100))

const nextTierHint = computed(() => {
  if (!props.tierProgress?.next_tier) {
    return t('app.memberCard.maxTierHint')
  }
  return t('app.memberCard.nextTierHint', {
    points: formatNumber(props.tierProgress.points_to_next_tier),
    tier: getTierLabel(props.tierProgress.next_tier),
  })
})
</script>

<template>
  <section class="member-pass" :class="{ clickable, 'is-xmas': isChristmasSeason }">
    <span class="mp-orb mp-orb-a" aria-hidden="true" />
    <span class="mp-orb mp-orb-b" aria-hidden="true" />
    <span v-if="isChristmasSeason" class="mp-xmas-flake" aria-hidden="true">
      <Snowflake :size="44" />
    </span>

    <div class="mp-top">
      <span class="mp-brand">
        <span>{{ brandName }}</span>
        <span v-if="isChristmasSeason" class="mp-xmas-chip">
          <Snowflake :size="10" />
          <span>{{ t('seasonal.christmas.badgeShort') }}</span>
        </span>
      </span>
      <span class="mp-tier-wrap">
        <span class="mp-tier" :class="{ 'is-tier-up': tierCelebrating }">
          <Crown :size="12" />
          <span>{{ getTierLabel(tier) }} · ×{{ tierMultiplier }}</span>
        </span>
        <span v-if="tierCelebrating" class="mp-sparks" aria-hidden="true">
          <span class="mp-spark mp-spark-1" />
          <span class="mp-spark mp-spark-2" />
          <span class="mp-spark mp-spark-3" />
          <span class="mp-spark mp-spark-4" />
          <span class="mp-spark mp-spark-5" />
        </span>
      </span>
    </div>

    <div class="mp-mid">
      <div class="mp-bal-block">
        <div class="mp-label">{{ t('app.memberCard.availablePoints') }}</div>
        <div class="mp-points-row" aria-hidden="true">
          <span class="mp-points tabular">{{ formatNumber(animatedPoints) }}</span>
          <span class="mp-unit">{{ t('common.pointsUnit') }}</span>
        </div>
        <span class="sr-only" role="status">
          {{ formatNumber(availablePoints) }} {{ t('common.pointsUnit') }}
        </span>
        <div v-if="lockedPoints > 0" class="mp-locked tabular">
          {{ t('app.memberCard.lockedPrefix', { points: formatNumber(lockedPoints) }) }}
        </div>
      </div>

      <div class="mp-right-group">
        <div class="mp-ring-wrap" :aria-label="`${progressPct}%`">
          <svg class="mp-ring-svg" viewBox="0 0 56 56" aria-hidden="true">
            <circle cx="28" cy="28" r="22" class="mp-ring-track" />
            <circle
              cx="28"
              cy="28"
              r="22"
              class="mp-ring-arc"
              :stroke-dasharray="ringCircumference"
              :stroke-dashoffset="ringOffset"
            />
          </svg>
          <span class="mp-ring-val tabular">{{ progressPct }}%</span>
        </div>

        <span v-if="clickable" class="mp-qr-chip" aria-hidden="true">
          <QrCode :size="17" />
        </span>
      </div>
    </div>

    <div class="mp-progress">
      <div class="mp-bar" aria-hidden="true">
        <span
          class="mp-bar-fill"
          :style="{ transform: `scaleX(${progressPct / 100})` }"
        />
      </div>
      <div class="mp-sub-row">
        <span>{{ nextTierHint }}</span>
        <span class="tabular">{{ progressPct }}%</span>
      </div>
    </div>

    <div class="mp-foot">
      <span class="mp-holder">
        <span class="mp-name">{{ resolvedMemberName }}</span>
        <span class="mono mp-code">{{ memberCode }}</span>
      </span>
      <span v-if="expiringSoonPoints > 0" class="mp-exp tabular">
        {{ t('app.memberCard.expiringSoon', { points: formatNumber(expiringSoonPoints) }) }}
      </span>
    </div>
  </section>
</template>

<style scoped>
.member-pass {
  position: relative;
  overflow: hidden;
  border-radius: 1.5714rem;
  background: var(--brand-gradient);
  color: var(--color-white);
  padding: 1.1429rem;
  display: flex;
  flex-direction: column;
  gap: 0.8571rem;
  border: 0.0714rem solid var(--alpha-white-22);
  box-shadow: var(--shadow-hero);
  transition: transform 180ms var(--spring-bounce);
}

.mp-orb {
  position: absolute;
  border-radius: 50%;
  filter: blur(1.5714rem);
  pointer-events: none;
}

.mp-orb-a {
  width: 7.5rem;
  height: 7.5rem;
  right: -1.7857rem;
  top: -2.2857rem;
  background: var(--m-orb-gold);
}

.mp-orb-b {
  width: 6rem;
  height: 6rem;
  left: -1.7857rem;
  bottom: -1.7857rem;
  background: var(--m-orb-sky);
}

.member-pass.is-xmas {
  box-shadow:
    var(--shadow-hero),
    inset 0 0 0 0.0714rem var(--alpha-white-28);
}

.mp-xmas-flake {
  position: absolute;
  right: 0.7143rem;
  bottom: 2.2rem;
  color: var(--alpha-white-22);
  opacity: 0.55;
  pointer-events: none;
  transform: rotate(14deg);
}

.mp-brand {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
}

.mp-xmas-chip {
  display: inline-flex;
  align-items: center;
  gap: 0.2143rem;
  padding: 0.1429rem 0.4286rem;
  border-radius: var(--radius-full);
  background: var(--loyalty-gold-champagne-soft);
  border: 0.0714rem solid var(--loyalty-gold-champagne-border);
  color: var(--loyalty-gold-champagne);
  font-size: 0.6786rem;
  font-weight: 700;
  letter-spacing: 0.02em;
}

.mp-top,
.mp-mid,
.mp-progress,
.mp-foot {
  position: relative;
  z-index: 2;
}

.member-pass.clickable {
  cursor: pointer;
}

.member-pass.clickable:active {
  transform: scale(0.985);
}

.mp-right-group {
  display: flex;
  align-items: center;
  gap: 0.5714rem;
  flex-shrink: 0;
}

.mp-ring-wrap {
  position: relative;
  width: 3.4286rem;
  height: 3.4286rem;
  flex-shrink: 0;
}

.mp-ring-svg {
  display: block;
  width: 100%;
  height: 100%;
  transform: rotate(-90deg);
}

.mp-ring-track {
  fill: none;
  stroke: var(--alpha-white-18);
  stroke-width: 4.5;
}

.mp-ring-arc {
  fill: none;
  stroke: var(--color-white);
  stroke-width: 4.5;
  stroke-linecap: round;
  transition: stroke-dashoffset 320ms var(--spring);
}

.mp-ring-val {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 0.7143rem;
  font-weight: 700;
  line-height: 1;
  color: var(--color-white);
}

.mp-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
}

.mp-brand {
  font-size: 0.8571rem;
  font-weight: 600;
  opacity: 0.92;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.mp-tier-wrap {
  position: relative;
  display: inline-flex;
  align-items: center;
  flex-shrink: 0;
}

.mp-tier {
  display: inline-flex;
  align-items: center;
  gap: 0.2857rem;
  padding: 0.2143rem 0.5714rem;
  border-radius: var(--radius-full);
  background: var(--loyalty-gold-champagne-soft);
  border: 0.0714rem solid var(--loyalty-gold-champagne-border);
  color: var(--loyalty-gold-champagne);
  font-size: 0.7857rem;
  font-weight: 600;
  flex-shrink: 0;
}

.mp-tier.is-tier-up {
  animation: tier-badge-bloom 300ms cubic-bezier(0.22, 1, 0.36, 1) forwards;
}

@keyframes tier-badge-bloom {
  0% {
    transform: scale(0.92);
  }
  100% {
    transform: scale(1);
  }
}

.mp-sparks {
  position: absolute;
  inset: 0;
  pointer-events: none;
}

.mp-spark {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 0.3571rem;
  height: 0.3571rem;
  border-radius: 50%;
  background: var(--loyalty-gold-champagne);
  opacity: 0;
  animation: tier-spark-burst 680ms cubic-bezier(0.22, 1, 0.36, 1) forwards;
}

.mp-spark-1 {
  --sx: -1.75rem;
  --sy: -1.1rem;
}
.mp-spark-2 {
  --sx: 1.75rem;
  --sy: -1rem;
}
.mp-spark-3 {
  --sx: -1.4rem;
  --sy: 1.15rem;
}
.mp-spark-4 {
  --sx: 1.5rem;
  --sy: 1.1rem;
}
.mp-spark-5 {
  --sx: 0rem;
  --sy: -1.55rem;
}

@keyframes tier-spark-burst {
  0% {
    opacity: 0;
    transform: translate(-50%, -50%) scale(0.4);
  }
  25% {
    opacity: 1;
  }
  100% {
    opacity: 0;
    transform: translate(calc(-50% + var(--sx)), calc(-50% + var(--sy))) scale(1);
  }
}

.sr-only {
  position: absolute;
  width: 0.0714rem;
  height: 0.0714rem;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
}

.mp-mid {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.7143rem;
}

.mp-bal-block {
  min-width: 0;
}

.mp-label {
  font-size: 0.7857rem;
  opacity: 0.82;
}

.mp-points-row {
  display: flex;
  align-items: baseline;
  gap: 0.3571rem;
  margin-top: 0.1429rem;
  flex-wrap: wrap;
}

.mp-points {
  font-size: 1.9286rem;
  font-weight: 700;
  line-height: 1.1;
  letter-spacing: -0.02em;
}

.mp-unit {
  font-size: 0.9286rem;
  font-weight: 500;
  opacity: 0.88;
}

.mp-locked {
  margin-top: 0.2143rem;
  font-size: 0.7857rem;
  opacity: 0.88;
}

.mp-qr-chip {
  width: 2.5714rem;
  height: 2.5714rem;
  border-radius: 0.5714rem;
  background: var(--alpha-white-16);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.mp-progress {
  display: flex;
  flex-direction: column;
  gap: 0.3571rem;
}

.mp-bar {
  height: 0.2857rem;
  border-radius: var(--radius-full);
  background: var(--alpha-white-22);
  overflow: hidden;
}

.mp-bar-fill {
  display: block;
  width: 100%;
  height: 100%;
  border-radius: var(--radius-full);
  background: var(--color-white);
  transform-origin: left center;
  transition: transform 350ms cubic-bezier(0.22, 1, 0.36, 1);
}

@media (prefers-reduced-motion: reduce) {
  .mp-bar-fill,
  .mp-ring-arc {
    transition: none;
  }

  .mp-tier.is-tier-up,
  .mp-spark {
    animation: none;
  }
}

.mp-sub-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
  font-size: 0.7857rem;
  opacity: 0.88;
}

.mp-foot {
  padding-top: 0.6429rem;
  border-top: 0.0714rem solid var(--alpha-white-16);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
  font-size: 0.7857rem;
}

.mp-holder {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
  min-width: 0;
}

.mp-name {
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.mp-code {
  opacity: 0.82;
  flex-shrink: 0;
}

.mp-exp {
  font-weight: 600;
  color: var(--loyalty-gold-champagne);
  text-align: right;
  flex-shrink: 0;
}
</style>
