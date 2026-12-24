<script setup>
import { computed } from 'vue'
import { Gift, Ticket } from 'lucide-vue-next'
import { getTierLabel } from '@/constants'
import { formatCurrency, formatNumber } from '@/composables/useFormat'
import { useI18n } from '@/i18n'

const { t } = useI18n()

const props = defineProps({
  reward: { type: Object, required: true },
  canRedeem: { type: Boolean, default: true },
  memberPoints: { type: Number, default: null },
  actionLabel: { type: String, default: '' },
})

const emit = defineEmits(['select'])

const resolvedActionLabel = computed(() => props.actionLabel || t('app.voucherCard.redeemBtn'))

const isVoucher = computed(() => props.reward.reward_type === 'VOUCHER')

const displayRewardName = computed(() => {
  const raw = String(props.reward?.name || '').trim()
  if (/^\d{4,}$/.test(raw)) {
    return t('app.voucherCard.numericVoucherTitle', { amount: formatCurrency(Number(raw)) })
  }
  return raw
})

const shortfall = computed(() => {
  if (props.memberPoints === null) return 0
  return Math.max(0, Number(props.reward.points_cost || 0) - Number(props.memberPoints || 0))
})
</script>

<template>
  <article
    class="m-ticket rw-card"
    :class="{ out: reward.stock_available <= 0 }"
    @click="emit('select', reward)"
  >
    <div class="m-ticket-top rw-top">
      <div class="rw-ico">
        <Ticket v-if="isVoucher" :size="18" />
        <Gift v-else :size="18" />
      </div>

      <div class="rw-copy">
        <h5 class="rw-name">{{ displayRewardName }}</h5>
        <p class="rw-desc">
          {{
            reward.description ||
            (reward.discount_vnd > 0
              ? t('app.voucherCard.directDiscount', { amount: formatCurrency(reward.discount_vnd) })
              : t('app.voucherCard.inStoreGift'))
          }}
        </p>
      </div>
    </div>

    <div class="m-ticket-perf" aria-hidden="true" />

    <div class="m-ticket-foot rw-foot">
      <div class="rw-meta">
        <span class="rw-pts tabular">
          {{ t('app.voucherCard.pointsCost', { points: formatNumber(reward.points_cost) }) }}
        </span>
        <span class="rw-stock tabular">
          · {{ t('app.voucherCard.stockRemaining', { count: formatNumber(reward.stock_available) }) }}
          <template v-if="reward.min_tier && reward.min_tier !== 'STANDARD'">
            · {{ getTierLabel(reward.min_tier) }}+
          </template>
        </span>
      </div>

      <button
        type="button"
        class="btn m-btn-sm rw-cta pressable"
        :class="canRedeem && reward.stock_available > 0 ? 'btn-brand' : 'btn-secondary'"
        :disabled="!canRedeem || reward.stock_available <= 0"
        @click.stop="emit('select', reward)"
      >
        {{
          reward.stock_available <= 0
            ? t('app.voucherCard.outOfStock')
            : shortfall > 0
              ? t('app.voucherCard.shortfall', { points: formatNumber(shortfall) })
              : resolvedActionLabel
        }}
      </button>
    </div>
  </article>
</template>

<style scoped>
.rw-card {
  background: var(--color-white);
  border: 0.0714rem solid var(--border-subtle);
  border-radius: 1.3571rem;
  box-shadow: var(--loyalty-card-shadow);
  overflow: hidden;
  cursor: pointer;
}

.rw-card .m-ticket-top {
  padding: 0.9286rem 1rem 0.7857rem;
}

.rw-card .m-ticket-perf {
  margin: 0 1rem;
  border-top: 0.0714rem dashed var(--border-subtle);
}

.rw-card .m-ticket-perf::before,
.rw-card .m-ticket-perf::after {
  display: none;
}

.rw-card .m-ticket-foot {
  padding: 0.7143rem 1rem 0.8571rem;
}

.rw-card.out {
  opacity: 0.6;
}

.rw-top {
  display: flex;
  align-items: flex-start;
  gap: 0.7143rem;
}

.rw-ico {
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

.rw-copy {
  flex: 1;
  min-width: 0;
}

.rw-name {
  margin: 0;
  font-size: 0.9286rem;
  font-weight: 700;
  color: var(--loyalty-text-primary);
  line-height: 1.35;
}

.rw-desc {
  margin: 0.2143rem 0 0;
  font-size: 0.7857rem;
  color: var(--loyalty-text-secondary);
  line-height: 1.4;
}

.rw-meta {
  display: flex;
  align-items: baseline;
  gap: 0.2857rem;
  flex-wrap: wrap;
  min-width: 0;
}

.rw-pts {
  font-size: 0.9286rem;
  font-weight: 700;
  color: var(--brand-primary);
}

.rw-stock {
  font-size: 0.7857rem;
  color: var(--loyalty-text-secondary);
}

.rw-cta {
  height: 2.2857rem;
  min-height: 2.2857rem;
  border-radius: 0.7143rem;
  padding: 0 0.9286rem;
  font-weight: 600;
  box-shadow: none;
  flex-shrink: 0;
}

.rw-cta.btn-brand {
  background: var(--brand-primary);
  border-color: var(--brand-primary);
}
</style>
