<script setup>
import { computed, ref, watch } from 'vue'
import { Check, Copy, Gift, Star } from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BaseSkeleton from '@/components/base/BaseSkeleton.vue'
import { appApi } from '@/api'
import { formatNumber } from '@/composables/useFormat'
import { useDelayedLoading } from '@/composables/useDelayedLoading'
import { useI18n } from '@/i18n'
import { toPublicAssetUrl } from '@/utils/productMedia'
import { bumpSyncTick, workspaceStore } from '@/stores/workspace.store'
import { fetchAppHomeData } from '@/stores/platform.store'
import { pushNotification } from '@/stores/notification.store'
import { notify } from '@/services/miniappNotification.service'

const streakFlameUrl = toPublicAssetUrl('/images/missions/streak-flame.png')
const missionBagUrl = toPublicAssetUrl('/images/missions/mission-bag.png')
const missionIdUrl = toPublicAssetUrl('/images/missions/mission-id.png')
const missionGiftUrl = toPublicAssetUrl('/images/missions/mission-gift.png')
const cardWaveUrl = toPublicAssetUrl('/images/membership/card-wave.svg')
const sparkleGoldUrl = toPublicAssetUrl('/images/membership/sparkle-gold.svg')

function resolveMissionArt(mission) {
  const type = String(mission?.mission_type || '').toUpperCase()
  const code = String(mission?.code || '').toUpperCase()
  if (type === 'FIRST_REWARD_REDEEM' || code.includes('REDEEM') || code.includes('GIFT')) {
    return missionGiftUrl
  }
  if (type === 'PROFILE_COMPLETE' || code.includes('PROFILE')) {
    return missionIdUrl
  }
  return missionBagUrl
}

const emit = defineEmits(['go-tab'])
const { t } = useI18n()

const data = ref(null)
const loading = ref(false)
const showSkeleton = useDelayedLoading(loading)
const loadError = ref('')
const checkingIn = ref(false)
const claimingCode = ref('')
const referralInput = ref('')
const applyingReferral = ref(false)

async function loadMissions() {
  if (!workspaceStore.activeTenantId) return
  loading.value = true
  loadError.value = ''
  try {
    const res = await appApi.getMissions()
    data.value = res.data || null
  } catch (err) {
    loadError.value = err.message || t('app.missions.loadFailed')
  } finally {
    loading.value = false
  }
}

watch(
  [() => workspaceStore.activeTenantId, () => workspaceStore.syncTick],
  () => {
    loadMissions()
  },
  { immediate: true }
)

const streakDays = computed(() => Number(data.value?.checkin?.current_streak || 0))
const checkedInToday = computed(() => Boolean(data.value?.checkin?.checked_in_today))
const nextCheckinPts = computed(() => Number(data.value?.checkin?.next_reward_points || 15))

const sortedMissions = computed(() => {
  const list = [...(data.value?.missions || [])]
  return list.sort((a, b) => {
    const rank = (m) => (m?.can_claim ? 0 : m?.is_completed ? 2 : 1)
    return rank(a) - rank(b)
  })
})

const streakSlots = computed(() => {
  const activeCount = streakDays.value % 7 === 0 && streakDays.value > 0 ? 7 : streakDays.value % 7
  return Array.from({ length: 7 }, (_, i) => {
    const dayNum = i + 1
    const reward = 15 + Math.min(i, 5) * 2 + (dayNum === 7 ? 15 : 0)
    return {
      day: dayNum,
      reward,
      done: dayNum <= activeCount,
      isBonus: dayNum === 7,
    }
  })
})

async function handleDailyCheckIn() {
  if (checkingIn.value || checkedInToday.value) return
  checkingIn.value = true
  try {
    const res = await appApi.checkInDaily()
    const pts = Number(res.data?.points_awarded || 0)
    notify.points({
      title: t('app.missions.checkinToastTitle', { points: pts }),
      pointsDelta: pts,
      actionKey: 'mission:checkin',
    })
    pushNotification({
      type: 'points_earned',
      category: 'transaction',
      tone: 'fox',
      titleKey: 'notification.templates.missionClaimedTitle',
      messageKey: 'notification.templates.missionClaimedMsg',
      params: { points: `+${pts}`, mission: t('app.missions.dailyCheckinName') },
      area: 'portal',
      section: 'points_rules',
      refCode: 'CHECKIN',
      dedupKey: `checkin:${res.data?.checkin_date || ''}`,
    })
    await Promise.all([loadMissions(), fetchAppHomeData()])
    bumpSyncTick()
  } catch (err) {
    notify.error({
      title: t('app.missions.checkinFailed'),
      message: err.message,
      actionKey: 'mission:checkin',
    })
  } finally {
    checkingIn.value = false
  }
}

async function handleClaimMission(mission) {
  if (!mission?.can_claim || claimingCode.value) return
  claimingCode.value = mission.code
  try {
    const res = await appApi.claimMission(mission.code)
    const pts = Number(res.data?.points_awarded || mission.reward_points)
    notify.points({
      title: t('app.missions.missionClaimedTitle', { points: pts }),
      pointsDelta: pts,
      actionKey: `mission:claim:${mission.code}`,
    })
    await Promise.all([loadMissions(), fetchAppHomeData()])
    bumpSyncTick()
  } catch (err) {
    notify.error({
      title: t('app.missions.claimFailed'),
      message: err.message,
      actionKey: `mission:claim:${mission.code}`,
    })
  } finally {
    claimingCode.value = ''
  }
}

async function copyMyReferral() {
  const code = data.value?.referral?.my_code
  if (!code) return
  try {
    await navigator.clipboard.writeText(code)
    notify.info({
      title: t('app.missions.copiedRefTitle'),
      message: code,
      actionKey: 'referral:copy',
    })
  } catch {
    notify.info({
      title: t('app.missions.yourRefTitle'),
      message: code,
      actionKey: 'referral:copy',
    })
  }
}

async function submitReferral() {
  const code = referralInput.value.trim()
  if (!code || applyingReferral.value) return
  applyingReferral.value = true
  try {
    const res = await appApi.applyReferral(code)
    const pts = Number(res.data?.invitee_points || 20)
    notify.points({
      title: t('app.missions.refAppliedTitle', { points: pts }),
      pointsDelta: pts,
      actionKey: 'referral:apply',
    })
    referralInput.value = ''
    await Promise.all([loadMissions(), fetchAppHomeData()])
    bumpSyncTick()
  } catch (err) {
    notify.error({
      title: t('app.missions.refApplyFailed'),
      message: err.message,
      actionKey: 'referral:apply',
    })
  } finally {
    applyingReferral.value = false
  }
}
</script>

<template>
  <div class="missions-stack">
    <template v-if="loading && !data">
      <template v-if="showSkeleton">
        <BaseSkeleton variant="pass" />
        <BaseSkeleton variant="ticket" :count="3" />
      </template>
    </template>

    <AsyncStateBlock
      v-else-if="loadError && !data"
      compact
      :error="loadError"
      @retry="loadMissions()"
    />

    <template v-else-if="data">
      <!-- 7-Day Streak Check-In Hero Card -->
      <section class="streak-card">
        <img :src="cardWaveUrl" alt="" class="streak-wave" aria-hidden="true" />
        <div class="streak-top">
          <div class="streak-copy">
            <div class="streak-eyebrow">{{ t('app.missions.streakEyebrow') }}</div>
            <h4 class="streak-title">{{ t('app.missions.streakTitle', { days: streakDays }) }}</h4>
            <div class="streak-sub">{{ t('app.missions.day7Bonus') }}</div>
          </div>

          <div class="streak-art" aria-hidden="true">
            <img :src="streakFlameUrl" alt="" class="streak-flame-img" />
            <img :src="sparkleGoldUrl" alt="" class="streak-sparkle streak-sparkle--1" />
            <img :src="sparkleGoldUrl" alt="" class="streak-sparkle streak-sparkle--2" />
          </div>
        </div>

        <div class="streak-dots">
          <div
            v-for="slot in streakSlots"
            :key="slot.day"
            class="s-tile"
            :class="{ done: slot.done, bonus: slot.isBonus }"
          >
            <span class="s-day">{{ t('app.missions.dayShort', { day: slot.day }) }}</span>
            <span class="s-val tabular">
              <Check v-if="slot.done" :size="15" :stroke-width="2.6" />
              <span v-else>+{{ slot.reward }}</span>
            </span>
          </div>
        </div>

        <div v-if="checkedInToday" class="checkin-done-row">
          <Check :size="15" :stroke-width="2.5" />
          <span>{{ t('app.missions.checkedInToday') }}</span>
        </div>

        <button
          v-else
          type="button"
          class="checkin-cta"
          :disabled="checkingIn"
          @click="handleDailyCheckIn()"
        >
          <span v-if="checkingIn">{{ t('app.missions.checkingIn') }}</span>
          <span v-else>{{
            t('app.missions.checkinNow', { points: formatNumber(nextCheckinPts) })
          }}</span>
        </button>
      </section>

      <!-- Interactive Missions -->
      <section v-if="(data.missions || []).length > 0" class="m-sec">
        <div class="m-sec-head">
          <h4>{{ t('app.missions.missionsHeading') }}</h4>
          <span class="m-sec-meta">
            {{ t('app.missions.missionsCount', { count: (data.missions || []).length }) }}
          </span>
        </div>

        <div class="mission-list">
          <div
            v-for="m in sortedMissions"
            :key="m.id"
            class="mission-card"
            :class="{ 'is-claimable': m.can_claim, 'is-done': m.is_completed }"
          >
            <div class="ms-art-wrap" aria-hidden="true">
              <img :src="resolveMissionArt(m)" alt="" class="ms-art-img" />
            </div>

            <div class="ms-body">
              <div class="ms-title">{{ m.name }}</div>
              <p class="ms-desc">{{ m.description }}</p>

              <div v-if="!m.can_claim && !m.is_completed && m.target > 1" class="ms-prog-wrap">
                <div class="ms-bar">
                  <div
                    class="ms-bar-fill"
                    :style="{
                      width: `${Math.min(100, Math.round((m.progress / Math.max(1, m.target)) * 100))}%`,
                    }"
                  />
                </div>
                <span class="ms-prog-txt tabular">{{ m.progress }}/{{ m.target }}</span>
              </div>

              <div class="ms-foot">
                <span class="ms-pts tabular" :class="{ done: m.is_completed }">
                  <span class="ms-coin" aria-hidden="true">
                    <Star :size="9" fill="currentColor" />
                  </span>
                  <span>+{{ formatNumber(m.reward_points) }} {{ t('common.pointsShort') }}</span>
                </span>

                <button
                  v-if="m.can_claim"
                  type="button"
                  class="ms-btn claim"
                  :disabled="claimingCode === m.code"
                  @click="handleClaimMission(m)"
                >
                  {{
                    claimingCode === m.code
                      ? '...'
                      : m.progress < m.target
                        ? t('app.missions.doAndClaimBtn')
                        : t('app.missions.claimRewardBtn')
                  }}
                </button>
                <span v-else-if="m.is_completed" class="ms-done">
                  <Check :size="13" :stroke-width="2.4" /> {{ t('app.missions.claimedDone') }}
                </span>
                <button
                  v-else-if="m.mission_type === 'FIRST_REWARD_REDEEM'"
                  type="button"
                  class="ms-btn ghost"
                  @click="emit('go-tab', 'rewards')"
                >
                  <Gift :size="12" /> {{ t('app.missions.redeemAction') }}
                </button>
                <span v-else class="ms-pending">{{ t('app.missions.pendingStatus') }}</span>
              </div>
            </div>
          </div>
        </div>
      </section>

      <!-- Referral Program (LC-05) -->
      <section class="ref-card">
        <div class="ref-head">
          <h4>{{ t('app.missions.referralHeading') }}</h4>
          <p>
            {{ t('app.missions.referralYouGet') }}
            <strong>
              +{{ data.referral?.inviter_bonus || 40 }} {{ t('common.pointsShort') }}
            </strong>
            · {{ t('app.missions.referralFriendGets') }}
            <strong>
              +{{ data.referral?.invitee_bonus || 20 }} {{ t('common.pointsShort') }}
            </strong>
          </p>
        </div>

        <div class="my-code-box">
          <div class="my-code-copy">
            <div class="ref-lbl">
              {{ t('app.missions.myReferralCode', { count: data.referral?.total_referrals || 0 }) }}
            </div>
            <div class="mono ref-code">{{ data.referral?.my_code }}</div>
          </div>
          <button type="button" class="ref-copy-btn" @click="copyMyReferral()">
            <Copy :size="13" /> {{ t('app.missions.copyBtn') }}
          </button>
        </div>

        <div v-if="data.referral?.referred_by_code" class="ref-applied">
          <Check :size="14" />
          <span>
            {{ t('app.missions.appliedPrefix') }}
            <strong class="mono">{{ data.referral.referred_by_code }}</strong>
          </span>
        </div>

        <div v-else class="ref-form">
          <input
            v-model="referralInput"
            type="text"
            class="ref-input mono"
            :placeholder="t('app.missions.refInputPlaceholder')"
            @keydown.enter.prevent="submitReferral()"
          />
          <button
            type="button"
            class="ref-submit"
            :disabled="!referralInput.trim() || applyingReferral"
            @click="submitReferral()"
          >
            {{ applyingReferral ? '...' : t('app.missions.applyBtn') }}
          </button>
        </div>
      </section>
    </template>
  </div>
</template>

<style scoped>
.missions-stack {
  padding: 0 0.9286rem 1.1429rem;
  display: flex;
  flex-direction: column;
  gap: 1.0714rem;
}

.streak-card {
  position: relative;
  margin: 0 -0.9286rem;
  border-radius: 0 0 1.4286rem 1.4286rem;
  background: var(--brand-gradient);
  color: var(--color-white);
  padding: 1.2857rem 1.0714rem 1.1429rem;
  display: flex;
  flex-direction: column;
  gap: 1rem;
  overflow: hidden;
  box-shadow: var(--m-card-shadow);
}

.streak-wave {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  opacity: 0.28;
  pointer-events: none;
}

.streak-top {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
}

.streak-copy {
  min-width: 0;
}

.streak-eyebrow {
  font-size: 0.7857rem;
  font-weight: 700;
  letter-spacing: 0.04em;
  color: var(--color-white);
  opacity: 0.85;
}

.streak-title {
  margin: 0.1429rem 0 0;
  font-size: 1.4286rem;
  font-weight: 800;
  line-height: 1.2;
  letter-spacing: -0.02em;
  color: var(--color-white);
}

.streak-sub {
  margin-top: 0.2143rem;
  font-size: 0.8571rem;
  font-weight: 500;
  color: var(--color-white);
  opacity: 0.9;
}

.streak-art {
  position: relative;
  width: 4.7143rem;
  height: 4.7143rem;
  flex-shrink: 0;
  display: flex;
  align-items: center;
  justify-content: center;
}

.streak-flame-img {
  width: 3.8571rem;
  height: auto;
  filter: drop-shadow(0 0.4286rem 0.7143rem var(--alpha-black-35));
}

.streak-sparkle {
  position: absolute;
  pointer-events: none;
}

.streak-sparkle--1 {
  top: 0.2857rem;
  right: 0.1429rem;
  width: 0.8571rem;
  height: 0.8571rem;
}

.streak-sparkle--2 {
  top: 1.2857rem;
  right: -0.1429rem;
  width: 0.6429rem;
  height: 0.6429rem;
}

.streak-dots {
  position: relative;
  z-index: 1;
  display: grid;
  grid-template-columns: repeat(7, minmax(0, 1fr));
  gap: 0.3571rem;
}

.s-tile {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 0.2857rem;
  padding: 0.5rem 0.1429rem;
  border-radius: 0.7143rem;
  background: var(--alpha-white-10);
  border: 0.0714rem solid var(--alpha-white-18);
  color: var(--color-white);
}

.s-tile.done {
  background: linear-gradient(
    155deg,
    color-mix(in srgb, var(--brand-primary) 62%, var(--color-white)) 0%,
    var(--brand-primary) 100%
  );
  border-color: var(--alpha-white-36);
  box-shadow: inset 0 0.0714rem 0 var(--alpha-white-36);
  color: var(--color-white);
}

.s-tile.bonus:not(.done) {
  background: linear-gradient(145deg, var(--amber-150) 0%, var(--amber-400) 55%, var(--amber-600) 100%);
  border-color: var(--amber-200);
  color: var(--amber-900);
}

.s-day {
  font-size: 0.6429rem;
  font-weight: 600;
  opacity: 0.92;
}

.s-val {
  font-size: 0.8571rem;
  font-weight: 800;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 1.2143rem;
}

.checkin-done-row {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 0.3571rem;
  font-size: 0.8214rem;
  font-weight: 600;
  color: var(--color-white);
  opacity: 0.95;
  padding: 0.1429rem 0;
}

.checkin-cta {
  position: relative;
  z-index: 1;
  width: 100%;
  height: 2.7143rem;
  border-radius: var(--radius-full);
  border: none;
  background: var(--color-white);
  color: var(--brand-primary);
  font-size: 0.8929rem;
  font-weight: 700;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.3571rem;
  cursor: pointer;
  box-shadow: var(--m-card-shadow);
}

.checkin-cta:disabled {
  opacity: 0.7;
  cursor: not-allowed;
}

.m-sec {
  display: flex;
  flex-direction: column;
  gap: 0.7143rem;
}

.m-sec-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
}

.m-sec-head h4 {
  margin: 0;
  font-size: 1.0714rem;
  font-weight: 800;
  color: var(--text-primary);
}

.m-sec-meta {
  font-size: 0.8214rem;
  color: var(--text-muted);
  font-weight: 500;
}

.mission-list {
  display: flex;
  flex-direction: column;
  gap: 0.7143rem;
}

.mission-card {
  background: var(--bg-surface);
  border: 0.0714rem solid var(--m-card-border);
  border-radius: 1.0714rem;
  padding: 0.9286rem;
  display: flex;
  align-items: center;
  gap: 0.8571rem;
  box-shadow: var(--m-card-shadow), var(--m-neu-inset);
}

.mission-card.is-claimable {
  border-color: var(--brand-primary);
  background: linear-gradient(135deg, var(--bg-surface) 60%, var(--brand-soft) 100%);
}

.ms-art-wrap {
  width: 4.5714rem;
  height: 4.5714rem;
  flex-shrink: 0;
  border-radius: 0.8571rem;
  background: radial-gradient(circle, var(--brand-soft) 0%, transparent 72%);
  display: flex;
  align-items: center;
  justify-content: center;
}

.ms-art-img {
  max-width: 100%;
  max-height: 100%;
  width: auto;
  height: auto;
  object-fit: contain;
  filter: drop-shadow(0 0.3571rem 0.5rem var(--alpha-ink-12));
}

.ms-body {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 0.2857rem;
}

.ms-title {
  font-size: 1rem;
  font-weight: 700;
  color: var(--text-primary);
  line-height: 1.3;
}

.ms-desc {
  margin: 0;
  font-size: 0.8214rem;
  color: var(--text-secondary);
  line-height: 1.35;
}

.ms-prog-wrap {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  margin-top: 0.1429rem;
}

.ms-bar {
  flex: 1;
  height: 0.2857rem;
  border-radius: var(--radius-full);
  background: var(--bg-muted);
  overflow: hidden;
}

.ms-bar-fill {
  height: 100%;
  border-radius: var(--radius-full);
  background: var(--brand-primary);
}

.ms-prog-txt {
  font-size: 0.75rem;
  font-weight: 600;
  color: var(--text-muted);
}

.ms-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
  margin-top: 0.2857rem;
}

.ms-pts {
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
  font-size: 0.9286rem;
  font-weight: 700;
  color: var(--brand-primary);
  white-space: nowrap;
}

.ms-coin {
  width: 1.2857rem;
  height: 1.2857rem;
  border-radius: var(--radius-full);
  background: linear-gradient(145deg, var(--amber-300), var(--amber-500));
  border: 0.0714rem solid var(--amber-600);
  color: var(--amber-850);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.ms-btn {
  height: 2.3571rem;
  padding: 0 1.0714rem;
  border-radius: var(--radius-full);
  border: none;
  font-size: 0.8571rem;
  font-weight: 700;
  display: inline-flex;
  align-items: center;
  gap: 0.2857rem;
  cursor: pointer;
  flex-shrink: 0;
}

.ms-btn.claim {
  background: var(--brand-gradient);
  color: var(--color-white);
  box-shadow: var(--m-card-shadow);
}

.ms-btn.ghost {
  background: var(--brand-soft);
  border: 0.0714rem solid var(--brand-primary);
  color: var(--brand-primary);
}

.ms-done {
  display: inline-flex;
  align-items: center;
  gap: 0.2857rem;
  height: 2.2143rem;
  padding: 0 0.8571rem;
  border-radius: var(--radius-full);
  background: var(--brand-soft);
  border: 0.0714rem solid color-mix(in srgb, var(--brand-primary) 18%, transparent);
  font-size: 0.8214rem;
  font-weight: 600;
  color: var(--brand-primary);
}

.ms-pending {
  font-size: 0.7857rem;
  font-weight: 500;
  color: var(--text-muted);
}

.ref-card {
  background: var(--bg-surface);
  border: 0.0714rem solid var(--m-card-border);
  border-radius: var(--radius-mobile-card);
  padding: 0.9286rem;
  display: flex;
  flex-direction: column;
  gap: 0.7143rem;
  box-shadow: var(--m-card-shadow), var(--m-neu-inset);
}

.ref-head h4 {
  margin: 0;
  font-size: 0.9643rem;
  font-weight: 700;
  color: var(--text-primary);
}

.ref-head p {
  margin: 0.2143rem 0 0;
  font-size: 0.8214rem;
  color: var(--text-secondary);
}

.my-code-box {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
  padding: 0.6429rem 0.7857rem;
  border-radius: 0.5714rem;
  background: var(--bg-subtle);
  border: 0.0714rem solid var(--border-color);
}

.my-code-copy {
  min-width: 0;
}

.ref-lbl {
  font-size: 0.75rem;
  color: var(--text-secondary);
}

.ref-code {
  margin-top: 0.1429rem;
  font-size: 1rem;
  font-weight: 700;
  color: var(--text-primary);
  letter-spacing: 0.03em;
}

.ref-copy-btn {
  height: 2.1429rem;
  padding: 0 0.7143rem;
  border-radius: 0.5rem;
  border: 0.0714rem solid var(--border-color);
  background: var(--bg-surface);
  color: var(--text-primary);
  font-size: 0.8214rem;
  font-weight: 600;
  display: inline-flex;
  align-items: center;
  gap: 0.2857rem;
  cursor: pointer;
  flex-shrink: 0;
}

.ref-applied {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
  font-size: 0.8571rem;
  font-weight: 600;
  color: var(--emerald-650);
}

.ref-form {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.ref-input {
  flex: 1;
  min-width: 0;
  height: 2.5714rem;
  padding: 0 0.7857rem;
  border-radius: 0.5714rem;
  border: 0.0714rem solid var(--border-color);
  background: var(--bg-surface);
  color: var(--text-primary);
  font-size: 0.8571rem;
  text-transform: uppercase;
}

.ref-input:placeholder-shown {
  font-family: var(--font-sans);
  text-transform: none;
  font-weight: 400;
}

.ref-input:focus {
  outline: none;
  border-color: var(--brand-primary);
}

.ref-submit {
  height: 2.5714rem;
  padding: 0 0.9286rem;
  border-radius: 0.5714rem;
  border: none;
  background: var(--brand-primary);
  color: var(--color-white);
  font-size: 0.8571rem;
  font-weight: 600;
  cursor: pointer;
  flex-shrink: 0;
}

.ref-submit:disabled {
  background: var(--bg-muted);
  color: var(--text-muted);
  opacity: 1;
  cursor: not-allowed;
}
</style>
