<script setup>
import { computed, ref, watch } from 'vue'
import {
  Calendar,
  ChevronRight,
  Flame,
  Gift,
  QrCode,
  Receipt,
  ShoppingBag,
  Sparkles,
  Star,
  Wallet,
} from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BaseBadge from '@/components/base/BaseBadge.vue'
import DigitalMemberCard from '@/components/shared/DigitalMemberCard.vue'
import VoucherTicketCard from '@/components/shared/VoucherTicketCard.vue'
import { useSeasonalTheme } from '@/composables/useSeasonalTheme'
import { useI18n } from '@/i18n'

const { t } = useI18n()
const { isChristmasSeason, christmasPhase, daysToEve } = useSeasonalTheme()

const christmasTitle = computed(() => {
  if (christmasPhase.value === 'eve') return t('seasonal.christmas.eveTitle')
  if (christmasPhase.value === 'christmas') return t('seasonal.christmas.dayTitle')
  if (christmasPhase.value === 'holiday') return t('seasonal.christmas.holidayTitle')
  return t('seasonal.christmas.countdownTitle')
})

const christmasSub = computed(() => {
  if (christmasPhase.value === 'eve') return t('seasonal.christmas.eveSub')
  if (christmasPhase.value === 'christmas') return t('seasonal.christmas.daySub')
  if (christmasPhase.value === 'holiday') return t('seasonal.christmas.holidaySub')
  return t('seasonal.christmas.countdownSub', { eveDays: daysToEve.value })
})

const featuredChristmasVoucher = computed(() => {
  const rewards = props.homeData?.featured_rewards || []
  const voucher = rewards.find((r) => r?.reward_type === 'VOUCHER') || rewards[0]
  if (voucher?.name && voucher?.code) {
    return { name: voucher.name, code: voucher.code }
  }
  return null
})

const props = defineProps({
  homeData: { type: Object, required: true },
  visibleBlocks: { type: Array, default: () => [] },
  previewMode: { type: Boolean, default: false },
  enableOrdering: { type: Boolean, default: true },
  incomingClaimCode: { type: String, default: '' },
  claimingBill: { type: Boolean, default: false },
  tierUpKey: { type: Number, default: 0 },
})

const emit = defineEmits(['open-qr', 'go-tab', 'select-reward', 'claim-bill'])

const claimCodeInput = ref('')

watch(
  () => props.incomingClaimCode,
  (val) => {
    if (val) {
      claimCodeInput.value = val
    }
  },
  { immediate: true }
)

function submitClaim() {
  const code = claimCodeInput.value.trim()
  if (!code || props.previewMode || props.claimingBill) return
  emit('claim-bill', code)
  claimCodeInput.value = ''
}
</script>

<template>
  <div class="home-stack">
    <button
      v-if="isChristmasSeason"
      type="button"
      class="xmas-home-banner"
      @click="!previewMode && emit('go-tab', 'rewards')"
    >
      <!-- Right-side curved emerald wave, snowflake, sparkles, pine & 3D cream gift -->
      <span class="xmas-banner-art" aria-hidden="true">
        <svg class="xmas-wave-svg" viewBox="0 0 220 170" preserveAspectRatio="none">
          <defs>
            <linearGradient id="xmasWaveGrad" x1="0%" y1="0%" x2="100%" y2="100%">
              <stop offset="0%" stop-color="var(--xmas-emerald-wave-1)" />
              <stop offset="55%" stop-color="var(--xmas-emerald-wave-2)" />
              <stop offset="100%" stop-color="var(--xmas-emerald-wave-3)" />
            </linearGradient>
            <linearGradient id="xmasGiftTop" x1="0%" y1="0%" x2="100%" y2="100%">
              <stop offset="0%" stop-color="var(--xmas-gift-cream-1)" />
              <stop offset="100%" stop-color="var(--xmas-gift-cream-2)" />
            </linearGradient>
            <linearGradient id="xmasGiftSide" x1="0%" y1="0%" x2="0%" y2="100%">
              <stop offset="0%" stop-color="var(--xmas-gift-cream-2)" />
              <stop offset="100%" stop-color="var(--xmas-gift-cream-3)" />
            </linearGradient>
            <linearGradient id="xmasRibbonGrad" x1="0%" y1="0%" x2="100%" y2="100%">
              <stop offset="0%" stop-color="var(--xmas-ribbon-gold-1)" />
              <stop offset="55%" stop-color="var(--xmas-ribbon-gold-2)" />
              <stop offset="100%" stop-color="var(--xmas-ribbon-gold-3)" />
            </linearGradient>
          </defs>

          <!-- Soft outer mint-emerald curve -->
          <path
            d="M42,0 C18,38 58,92 14,170 L220,170 L220,0 Z"
            fill="var(--xmas-mint-pill)"
            opacity="0.72"
          />
          <!-- Main emerald wave -->
          <path
            d="M74,0 C44,44 82,98 34,170 L220,170 L220,0 Z"
            fill="url(#xmasWaveGrad)"
          />
          <!-- Bottom emerald hill -->
          <path
            d="M0,162 C68,144 128,112 220,136 L220,170 L0,170 Z"
            fill="var(--xmas-emerald-deep)"
            opacity="0.45"
          />

          <!-- Pine sprigs behind gift -->
          <g opacity="0.65" fill="var(--xmas-pine-600)">
            <ellipse cx="116" cy="112" rx="18" ry="5" transform="rotate(-28 116 112)" />
            <ellipse cx="122" cy="102" rx="16" ry="4.5" transform="rotate(-48 122 102)" />
            <ellipse cx="188" cy="108" rx="18" ry="5" transform="rotate(24 188 108)" />
            <ellipse cx="182" cy="96" rx="15" ry="4.5" transform="rotate(42 182 96)" />
          </g>

          <!-- Snowflake -->
          <g
            transform="translate(96, 36)"
            stroke="var(--xmas-snow-flake)"
            stroke-width="1.5"
            stroke-linecap="round"
            opacity="0.58"
          >
            <line x1="-9" y1="0" x2="9" y2="0" />
            <line x1="0" y1="-9" x2="0" y2="9" />
            <line x1="-6.5" y1="-6.5" x2="6.5" y2="6.5" />
            <line x1="-6.5" y1="6.5" x2="6.5" y2="-6.5" />
          </g>

          <!-- Golden 4-point sparkles -->
          <path
            d="M196 18 L199 26 L207 29 L199 32 L196 40 L193 32 L185 29 L193 26 Z"
            fill="var(--xmas-sparkle)"
          />
          <path
            d="M90 74 L92 79 L97 81 L92 83 L90 88 L88 83 L83 81 L88 79 Z"
            fill="var(--xmas-sparkle)"
            opacity="0.9"
          />

          <!-- 3D Cream Gift Box with Gold Ribbon -->
          <g transform="translate(116, 40) rotate(-6 36 42)">
            <!-- Box base front/left -->
            <rect x="8" y="34" width="32" height="36" rx="3" fill="url(#xmasGiftTop)" />
            <!-- Box base right -->
            <rect x="40" y="34" width="24" height="36" rx="3" fill="url(#xmasGiftSide)" />
            <!-- Vertical ribbons on base -->
            <rect x="20" y="34" width="8" height="36" fill="url(#xmasRibbonGrad)" />
            <rect x="48" y="34" width="7" height="36" fill="url(#xmasRibbonGrad)" />
            <!-- Lid -->
            <rect x="4" y="22" width="36" height="14" rx="4" fill="url(#xmasGiftTop)" />
            <rect x="38" y="22" width="30" height="14" rx="4" fill="url(#xmasGiftSide)" />
            <!-- Lid ribbons -->
            <rect x="19" y="22" width="9" height="14" fill="url(#xmasRibbonGrad)" />
            <rect x="48" y="22" width="7" height="14" fill="url(#xmasRibbonGrad)" />
            <!-- Gold bow loops -->
            <path
              d="M36 22 C24 6, 12 14, 24 22 Z"
              fill="url(#xmasRibbonGrad)"
            />
            <path
              d="M36 22 C48 6, 60 14, 48 22 Z"
              fill="url(#xmasRibbonGrad)"
            />
            <circle cx="36" cy="21" r="4.5" fill="var(--xmas-ribbon-gold-1)" />
          </g>
        </svg>
      </span>

      <span class="xmas-banner-main">
        <span class="xmas-banner-ico" aria-hidden="true">
          <svg width="26" height="26" viewBox="0 0 28 28" fill="none">
            <rect x="4" y="12" width="20" height="12" rx="2.5" fill="var(--xmas-pine-600)" />
            <rect x="3" y="8" width="22" height="5" rx="2" fill="var(--xmas-pine-700)" />
            <rect x="12.2" y="8" width="3.6" height="16" fill="var(--xmas-ribbon-gold-2)" />
            <path
              d="M14 8 C10 3, 6.5 6, 10.5 8 Z M14 8 C18 3, 21.5 6, 17.5 8 Z"
              fill="var(--xmas-ribbon-gold-2)"
            />
            <path
              d="M22 2 L22.8 4.2 L25 5 L22.8 5.8 L22 8 L21.2 5.8 L19 5 L21.2 4.2 Z"
              fill="var(--xmas-ribbon-gold-2)"
            />
          </svg>
        </span>

        <span class="xmas-banner-copy">
          <span class="xmas-banner-tag">{{ t('seasonal.christmas.bannerTag') }} 🎄</span>
          <strong>{{ christmasTitle }}</strong>
          <span class="xmas-banner-sub">
            <Calendar :size="12" class="xmas-sub-ico" />
            <span>{{ christmasSub }}</span>
          </span>
        </span>
      </span>

      <span class="xmas-banner-footer">
        <span v-if="featuredChristmasVoucher" class="xmas-banner-note">
          <span class="xmas-note-part">
            <span class="xmas-note-star" aria-hidden="true">
              <Star :size="10" fill="currentColor" />
            </span>
            <span>{{ t('seasonal.christmas.giftLabel') }}</span>
            <strong>{{ featuredChristmasVoucher.name }}</strong>
          </span>
          <span class="xmas-note-sep" aria-hidden="true" />
          <span class="xmas-note-part xmas-note-code">
            <Gift :size="12" class="xmas-note-gift" aria-hidden="true" />
            <span>{{ t('seasonal.christmas.codeLabel') }}</span>
            <strong class="mono">{{ featuredChristmasVoucher.code }}</strong>
          </span>
        </span>
        <span v-else class="xmas-banner-note">
          {{ t('seasonal.christmas.voucherFallbackNote') }}
        </span>

        <span class="xmas-banner-cta">
          <span>{{ t('seasonal.christmas.cta') }}</span>
          <ChevronRight :size="14" />
        </span>
      </span>
    </button>

    <template v-for="block in visibleBlocks" :key="block.key">
      <DigitalMemberCard
        v-if="block.key === 'hero_card' && homeData.member"
        :key="`${homeData.tenant?.id || homeData.tenant?.code || 'tenant'}:${homeData.member.id || homeData.member.member_code}`"
        :brand-name="homeData.tenant?.whitelabel_config?.brand_name || homeData.tenant?.name"
        :member-name="homeData.member.full_name"
        :member-code="homeData.member.member_code"
        :tier="homeData.member.tier"
        :tier-multiplier="homeData.tier_multiplier || 1"
        :available-points="homeData.member.available_points"
        :locked-points="homeData.member.locked_points"
        :tier-progress="homeData.tier_progress"
        :expiring-soon-points="homeData.expiring_soon_points || 0"
        :clickable="!previewMode"
        :tier-up-key="tierUpKey"
        @click="!previewMode && emit('open-qr')"
      />

      <div v-else-if="block.key === 'quick_actions'" class="quick-wrap">
        <div class="quick-panel" :class="{ 'is-five': enableOrdering }">
          <button type="button" class="qa-btn" @click="emit('open-qr')">
            <span class="qa-ico"><QrCode :size="18" /></span>
            <span class="qa-lbl">{{ t('app.home.qrCard') }}</span>
          </button>
          <button
            v-if="enableOrdering"
            type="button"
            class="qa-btn"
            @click="emit('go-tab', 'order')"
          >
            <span class="qa-ico"><ShoppingBag :size="18" /></span>
            <span class="qa-lbl">{{ t('app.home.orderNow') }}</span>
          </button>
          <button type="button" class="qa-btn" @click="emit('go-tab', 'missions')">
            <span class="qa-ico"><Flame :size="18" /></span>
            <span class="qa-lbl">{{ t('app.home.checkin') }}</span>
          </button>
          <button type="button" class="qa-btn" @click="emit('go-tab', 'rewards')">
            <span class="qa-ico"><Gift :size="18" /></span>
            <span class="qa-lbl">{{ t('app.home.redeem') }}</span>
          </button>
          <button type="button" class="qa-btn" @click="emit('go-tab', 'wallet')">
            <span class="qa-ico"><Wallet :size="18" /></span>
            <span class="qa-lbl">{{ t('app.home.wallet') }}</span>
          </button>
        </div>

        <button
          v-if="!previewMode"
          type="button"
          class="mission-banner-btn"
          @click="emit('go-tab', 'missions')"
        >
          <span class="mb-ico"><Flame :size="17" /></span>
          <span class="mb-copy">
            <strong>{{ t('app.home.missionBannerTitle') }}</strong>
            <span>{{ t('app.home.missionBannerSub') }}</span>
          </span>
          <ChevronRight :size="16" class="mb-chev" />
        </button>

        <div v-if="!previewMode" class="claim-bill-card">
          <div class="claim-head">
            <span class="claim-ico-box">
              <Receipt :size="16" />
            </span>
            <div class="claim-head-copy">
              <div class="claim-title">{{ t('app.home.claimBillTitle') }}</div>
              <div class="claim-sub">{{ t('app.home.claimBillSub') }}</div>
            </div>
          </div>
          <div class="claim-form">
            <input
              v-model="claimCodeInput"
              type="text"
              class="claim-input mono"
              :placeholder="t('app.home.claimBillPlaceholder')"
              @keydown.enter.prevent="submitClaim()"
            />
            <button
              type="button"
              class="claim-submit"
              :disabled="!claimCodeInput.trim() || claimingBill"
              @click="submitClaim()"
            >
              {{ claimingBill ? '...' : t('app.home.claimBillBtn') }}
            </button>
          </div>
        </div>
      </div>

      <section v-else-if="block.key === 'featured_rewards'" class="home-section">
        <div class="sec-head">
          <h4>{{ t('app.home.featuredTitle') }}</h4>
          <button type="button" class="sec-link" @click="emit('go-tab', 'rewards')">
            <span>{{ t('app.home.viewAll') }}</span>
            <ChevronRight :size="14" />
          </button>
        </div>

        <AsyncStateBlock
          v-if="(homeData.featured_rewards || []).length === 0"
          compact
          empty
          :empty-title="t('app.home.noFeaturedTitle')"
          :empty-description="t('app.home.noFeaturedDesc')"
        />

        <div v-else class="reward-list">
          <VoucherTicketCard
            v-for="r in (homeData.featured_rewards || []).slice(0, 3)"
            :key="r.id"
            :reward="r"
            :member-points="homeData.member?.available_points ?? 0"
            :can-redeem="!previewMode && (homeData.member?.available_points || 0) >= r.points_cost"
            @select="emit('select-reward', $event)"
          />
        </div>
      </section>

      <section v-else-if="block.key === 'active_campaigns'" class="home-section">
        <div class="sec-head">
          <h4>{{ t('app.home.activeCampaignsTitle') }}</h4>
        </div>

        <div v-if="(homeData.active_campaigns || []).length > 0" class="m-list-card camp-list-card">
          <div v-for="c in homeData.active_campaigns" :key="c.id" class="m-list-row camp-row">
            <span class="camp-ico-box">
              <Sparkles :size="15" />
            </span>
            <div class="camp-body">
              <div class="camp-top">
                <span class="camp-name">{{ c.name }}</span>
                <BaseBadge tone="success">{{ t('app.home.campaignOpenBadge') }}</BaseBadge>
              </div>
              <div class="camp-desc">{{ c.description }}</div>
            </div>
          </div>
        </div>
      </section>
    </template>
  </div>
</template>

<style scoped>
.home-stack {
  padding: 0.9286rem;
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.quick-wrap {
  display: flex;
  flex-direction: column;
  gap: 0.7143rem;
}

.quick-panel {
  background: var(--color-white);
  border: 0.0714rem solid var(--border-subtle);
  border-radius: 1.3571rem;
  padding: 0.8571rem 0.3571rem;
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 0.2857rem;
  box-shadow: var(--loyalty-card-shadow);
}

.quick-panel.is-five {
  grid-template-columns: repeat(5, minmax(0, 1fr));
  padding: 0.8571rem 0.2857rem;
  gap: 0.1429rem;
}

.quick-panel.is-five .qa-ico {
  width: 2.5rem;
  height: 2.5rem;
}

.quick-panel.is-five .qa-lbl {
  font-size: 0.75rem;
}

.qa-btn {
  background: transparent;
  border: none;
  padding: 0.2857rem 0.2143rem;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.4286rem;
  color: var(--loyalty-text-primary);
  cursor: pointer;
}

.qa-btn:active {
  opacity: 0.72;
}

.qa-lbl {
  font-size: 0.7857rem;
  font-weight: 600;
  color: var(--loyalty-text-primary);
  text-align: center;
  line-height: 1.25;
}

.qa-ico {
  width: 2.5rem;
  height: 2.5rem;
  border-radius: 0.8571rem;
  background: var(--brand-soft);
  color: var(--brand-primary);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.mission-banner-btn {
  display: flex;
  align-items: center;
  gap: 0.7857rem;
  width: 100%;
  padding: 0.9286rem 1rem;
  border-radius: 1.3571rem;
  border: 0.0714rem solid var(--border-subtle);
  background: var(--color-white);
  color: var(--loyalty-text-primary);
  text-align: left;
  cursor: pointer;
  box-shadow: var(--loyalty-card-shadow);
  transition: transform 180ms var(--spring-bounce);
}

.mission-banner-btn:active {
  transform: scale(0.98);
  background: var(--bg-subtle);
}

.mb-ico {
  width: 2.5714rem;
  height: 2.5714rem;
  border-radius: 0.8571rem;
  background: var(--brand-soft);
  color: var(--brand-primary);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.mb-copy {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 0.2143rem;
}

.mb-copy strong {
  font-size: 0.8929rem;
  font-weight: 700;
  color: var(--loyalty-text-primary);
  line-height: 1.3;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.mb-copy span {
  font-size: 0.7857rem;
  color: var(--loyalty-text-secondary);
  line-height: 1.35;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.mb-chev {
  color: var(--loyalty-text-secondary);
  flex-shrink: 0;
}

.claim-bill-card {
  background: var(--color-white);
  border: 0.0714rem solid var(--border-subtle);
  border-radius: 1.3571rem;
  padding: 0.9286rem 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.7143rem;
  box-shadow: var(--loyalty-card-shadow);
}

.claim-head {
  display: flex;
  align-items: flex-start;
  gap: 0.7143rem;
}

.claim-ico-box {
  width: 2.4286rem;
  height: 2.4286rem;
  border-radius: 0.7857rem;
  background: var(--brand-soft);
  color: var(--brand-primary);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.claim-head-copy {
  flex: 1;
  min-width: 0;
}

.claim-title {
  font-size: 0.9286rem;
  font-weight: 700;
  color: var(--loyalty-text-primary);
  line-height: 1.3;
}

.claim-sub {
  font-size: 0.7857rem;
  color: var(--loyalty-text-secondary);
  margin-top: 0.2143rem;
  line-height: 1.4;
}

.claim-form {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.claim-input {
  flex: 1;
  min-width: 0;
  height: 2.7143rem;
  padding: 0 0.8571rem;
  border-radius: 0.7857rem;
  border: 0.0714rem solid var(--border-subtle);
  background: var(--mobile-canvas);
  color: var(--loyalty-text-primary);
  font-size: 0.8571rem;
  text-transform: uppercase;
}

.claim-input:placeholder-shown {
  font-family: var(--font-sans);
  text-transform: none;
  font-weight: 400;
}

.claim-input:focus {
  outline: none;
  background: var(--color-white);
  border-color: var(--brand-primary);
}

.claim-submit {
  height: 2.7143rem;
  padding: 0 1rem;
  border-radius: 0.7857rem;
  border: none;
  background: var(--brand-primary);
  color: var(--color-white);
  font-size: 0.8571rem;
  font-weight: 600;
  cursor: pointer;
  flex-shrink: 0;
}

.claim-submit:disabled {
  background: var(--mobile-canvas);
  border: 0.0714rem solid var(--border-subtle);
  color: var(--loyalty-text-secondary);
  opacity: 1;
  cursor: not-allowed;
}

.home-section {
  display: flex;
  flex-direction: column;
  gap: 0.6429rem;
}

.sec-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
}

.sec-head h4 {
  margin: 0;
  font-size: 1rem;
  font-weight: 700;
  color: var(--loyalty-text-primary);
}

.sec-link {
  border: none;
  background: transparent;
  color: var(--brand-primary);
  font-size: 0.8571rem;
  font-weight: 600;
  padding: 0.1429rem 0;
  display: inline-flex;
  align-items: center;
  gap: 0.1429rem;
  cursor: pointer;
  flex-shrink: 0;
}

.reward-list {
  display: flex;
  flex-direction: column;
  gap: 0.6429rem;
}

.camp-list-card {
  background: var(--color-white);
  border: 0.0714rem solid var(--border-subtle);
  border-radius: 1.3571rem;
  box-shadow: var(--loyalty-card-shadow);
}

.camp-row {
  display: flex;
  align-items: flex-start;
  gap: 0.7143rem;
}

.camp-ico-box {
  width: 2.4286rem;
  height: 2.4286rem;
  border-radius: 0.8571rem;
  background: var(--brand-soft);
  color: var(--brand-primary);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.camp-body {
  flex: 1;
  min-width: 0;
}

.camp-top {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 0.5714rem;
}

.camp-name {
  font-size: 0.9286rem;
  font-weight: 700;
  color: var(--loyalty-text-primary);
  line-height: 1.35;
}

.camp-desc {
  margin-top: 0.2143rem;
  font-size: 0.8214rem;
  color: var(--loyalty-text-secondary);
  line-height: 1.4;
}

@media (max-width: 22.4375rem) {
  .quick-panel {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.xmas-home-banner {
  position: relative;
  overflow: hidden;
  width: 100%;
  border: 0.0714rem solid var(--xmas-card-border);
  border-radius: 1.2857rem;
  padding: 0.9286rem 0.9286rem 0.8571rem;
  background: var(--xmas-card-bg);
  color: var(--xmas-ink-strong);
  display: flex;
  flex-direction: column;
  gap: 0.7143rem;
  text-align: left;
  cursor: pointer;
  box-shadow: var(--xmas-card-shadow);
  transition:
    transform 160ms ease,
    box-shadow 160ms ease;
}

.xmas-home-banner:active {
  transform: scale(0.99);
}

.xmas-banner-art {
  position: absolute;
  top: 0;
  right: 0;
  bottom: 0;
  width: 52%;
  max-width: 14.5rem;
  pointer-events: none;
  z-index: 0;
}

.xmas-wave-svg {
  width: 100%;
  height: 100%;
  display: block;
}

.xmas-banner-main {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: flex-start;
  gap: 0.7143rem;
  padding-right: 5.5rem;
}

.xmas-banner-ico {
  width: 2.7143rem;
  height: 2.7143rem;
  border-radius: 0.8571rem;
  background: var(--xmas-mint-surface);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  margin-top: 0.1429rem;
}

.xmas-banner-copy {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
}

.xmas-banner-tag {
  display: inline-flex;
  align-self: flex-start;
  align-items: center;
  gap: 0.25rem;
  padding: 0.1786rem 0.5714rem;
  border-radius: var(--radius-full);
  background: var(--xmas-mint-pill);
  font-size: 0.6786rem;
  font-weight: 800;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--xmas-pine-700);
}

.xmas-banner-copy strong {
  font-size: 1.0714rem;
  font-weight: 800;
  line-height: 1.24;
  letter-spacing: -0.015em;
  color: var(--xmas-ink-strong);
}

.xmas-banner-sub {
  display: inline-flex;
  align-items: flex-start;
  gap: 0.3571rem;
  font-size: 0.75rem;
  line-height: 1.35;
  color: var(--xmas-ink-muted);
}

.xmas-sub-ico {
  flex-shrink: 0;
  margin-top: 0.1071rem;
  opacity: 0.85;
}

.xmas-banner-footer {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
}

.xmas-banner-note {
  display: inline-flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 0.4286rem;
  min-width: 0;
  padding: 0.3214rem 0.6429rem;
  border-radius: var(--radius-full);
  background: var(--xmas-mint-surface);
  color: var(--xmas-ink-strong);
  font-size: 0.75rem;
  font-weight: 500;
  line-height: 1.25;
}

.xmas-note-part {
  display: inline-flex;
  align-items: center;
  gap: 0.2857rem;
}

.xmas-note-part strong {
  font-weight: 800;
  color: var(--xmas-ink-strong);
}

.xmas-note-code strong {
  color: var(--xmas-pine-700);
}

.xmas-note-star {
  width: 1.1429rem;
  height: 1.1429rem;
  border-radius: var(--radius-full);
  background: var(--xmas-pine-700);
  color: var(--xmas-ribbon-gold-1);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.xmas-note-gift {
  color: var(--xmas-pine-700);
  flex-shrink: 0;
}

.xmas-note-sep {
  width: 0.0714rem;
  height: 0.8571rem;
  background: var(--xmas-card-border);
}

.xmas-banner-cta {
  display: inline-flex;
  align-items: center;
  gap: 0.2143rem;
  padding: 0.4643rem 0.8571rem;
  border-radius: var(--radius-full);
  background: var(--color-white);
  color: var(--xmas-ink-strong);
  font-size: 0.7857rem;
  font-weight: 800;
  flex-shrink: 0;
  box-shadow: var(--xmas-cta-shadow);
}

:global(html.dark) .xmas-home-banner {
  background: var(--xmas-banner-gradient);
  border-color: var(--alpha-white-22);
  color: var(--color-white);
}

:global(html.dark) .xmas-banner-copy strong,
:global(html.dark) .xmas-banner-note,
:global(html.dark) .xmas-note-part strong {
  color: var(--color-white);
}

:global(html.dark) .xmas-banner-sub {
  color: var(--alpha-white-88);
}

:global(html.dark) .xmas-banner-ico,
:global(html.dark) .xmas-banner-tag,
:global(html.dark) .xmas-banner-note {
  background: var(--alpha-white-22);
  color: var(--xmas-gold-100);
}

:global(html.dark) .xmas-note-code strong,
:global(html.dark) .xmas-note-gift {
  color: var(--xmas-gold-300);
}
</style>
