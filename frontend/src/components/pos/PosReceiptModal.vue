<script setup>
import { computed, ref, watch } from 'vue'
import { CheckCircle2, Printer, QrCode, Smartphone, Sparkles, UserCheck } from 'lucide-vue-next'
import BaseModal from '@/components/base/BaseModal.vue'
import BaseQrView from '@/components/base/BaseQrView.vue'
import { VButton, VInput, VStatus } from '@/components/ui'
import { posApi } from '@/api'
import { useI18n } from '@/i18n'
import { formatCurrency, formatDateTime, formatNumber } from '@/composables/useFormat'
import {
  activeStores,
  activeTenant,
  bridgeClaimCodeToApp,
  bumpSyncTick,
  workspaceStore,
} from '@/stores/workspace.store'
import { isNativeZaloMiniAppMode } from '@/services/zalo.bridge'
import { fetchAppHomeData } from '@/stores/platform.store'
import { pushNotification } from '@/stores/notification.store'
import { pushToast } from '@/stores/toast.store'

const props = defineProps({
  open: { type: Boolean, default: false },
  bill: { type: Object, default: null },
})

const emit = defineEmits(['close', 'claimed'])
const { t } = useI18n()

const attachQuery = ref('')
const attaching = ref(false)
const localClaimed = ref(null)
const nativeZalo = isNativeZaloMiniAppMode()
const showPassToCustomerBtn = computed(() => workspaceStore.isSplitView && !nativeZalo)

watch(
  () => props.bill?.id || props.bill?.bill_id,
  () => {
    attachQuery.value = ''
    localClaimed.value = null
  }
)

const storeInfo = computed(() => {
  if (!props.bill?.store_id) return activeStores.value[0] || null
  return (
    activeStores.value.find((s) => s.id === props.bill.store_id) || activeStores.value[0] || null
  )
})

const effectiveMemberName = computed(
  () => localClaimed.value?.member_name || props.bill?.member_name || ''
)
const effectiveMemberCode = computed(
  () => localClaimed.value?.member_code || props.bill?.member_code || ''
)
const effectivePointsEarned = computed(() =>
  Number(localClaimed.value?.points_earned ?? props.bill?.points_earned ?? 0)
)
const hasUnclaimedQr = computed(() => {
  if (!props.bill || localClaimed.value) return false
  return Boolean(
    props.bill.claim_code &&
    !props.bill.claimed_at &&
    !props.bill.member_id &&
    props.bill.status !== 'REFUNDED' &&
    Number(props.bill.claimable_points || 0) > 0
  )
})

const claimQrPayload = computed(() => {
  if (!props.bill?.claim_code) return ''
  const code = activeTenant.value?.code || 'PRIMERA'
  return `PRIMERA_CLAIM|${code}|${props.bill.claim_code}`
})

function handlePrint() {
  if (typeof window !== 'undefined' && typeof window.print === 'function') {
    window.print()
  }
}

function handleBridgeToApp() {
  if (!props.bill?.claim_code) return
  bridgeClaimCodeToApp(props.bill.claim_code)
  emit('close')
}

async function claimAtCounter() {
  const q = attachQuery.value.trim()
  if (!q || !props.bill?.claim_code) return
  attaching.value = true
  try {
    const lookupRes = await posApi.lookupMember(q)
    const member = lookupRes.data?.member
    if (!member?.id) {
      pushToast({ title: t('pos.checkout.memberNotFoundTitle'), message: q, type: 'warning' })
      return
    }
    const claimRes = await posApi.claimBillForMember(props.bill.claim_code, member.id)
    localClaimed.value = claimRes.data || {
      member_name: member.full_name,
      member_code: member.member_code,
      points_earned: Number(props.bill.claimable_points || 0),
    }
    pushToast({
      title: t('notification.templates.billClaimedTitle'),
      message: t('pos.receipt.claimSuccessMsg', {
        points: formatNumber(localClaimed.value.points_earned || 0),
        name: localClaimed.value.member_name || member.full_name,
      }),
      type: 'points',
      pointsDelta: Number(localClaimed.value.points_earned || 0),
    })
    pushNotification({
      type: 'points_earned',
      category: 'transaction',
      tone: 'fox',
      titleKey: 'notification.templates.billClaimedTitle',
      messageKey: 'notification.templates.billClaimedMsg',
      params: {
        bill: props.bill.bill_number,
        code: props.bill.claim_code,
        points: `+${localClaimed.value.points_earned}`,
      },
      area: 'pos',
      section: 'bills',
      refCode: props.bill.bill_number,
      dedupKey: props.bill?.bill_number ? `bill:${props.bill.bill_number}` : '',
    })
    attachQuery.value = ''
    emit('claimed', localClaimed.value)
    await fetchAppHomeData()
    bumpSyncTick()
  } catch (err) {
    pushToast({ title: t('pos.receipt.claimFailedTitle'), message: err.message, type: 'error' })
  } finally {
    attaching.value = false
  }
}
</script>

<template>
  <BaseModal
    :open="open && Boolean(bill)"
    :title="t('pos.receipt.modalTitle', { bill: bill?.bill_number || '' })"
    width="31.4286rem"
    @close="emit('close')"
  >
    <div v-if="bill" class="receipt-wrap">
      <div class="receipt-paper">
        <div class="rcp-head">
          <div class="rcp-brand">
            {{ activeTenant?.whitelabel_config?.brand_name || activeTenant?.name || 'Primera POS' }}
          </div>
          <div v-if="storeInfo" class="rcp-store">{{ storeInfo.name }}</div>
          <div v-if="storeInfo?.address" class="rcp-addr">{{ storeInfo.address }}</div>
          <div class="rcp-title">{{ t('pos.receipt.headerTitle') }}</div>
        </div>

        <div class="rcp-meta">
          <div class="rcp-row">
            <span>{{ t('pos.receipt.billNumberLabel') }}</span>
            <strong class="mono">{{ bill.bill_number }}</strong>
          </div>
          <div class="rcp-row">
            <span>{{ t('pos.receipt.timeLabel') }}</span>
            <span class="mono">{{ formatDateTime(bill.created_at) }}</span>
          </div>
          <div class="rcp-row">
            <span>{{ t('pos.receipt.customerLabel') }}</span>
            <span v-if="effectiveMemberName">
              <strong>{{ effectiveMemberName }}</strong>
              <span class="mono"> ({{ effectiveMemberCode }})</span>
            </span>
            <span v-else>{{ t('common.walkInGuest') }}</span>
          </div>
          <div v-if="bill.note" class="rcp-row">
            <span>{{ t('pos.receipt.noteLabel') }}</span>
            <strong>{{ bill.note }}</strong>
          </div>
        </div>

        <div class="rcp-divider" />

        <div class="rcp-items">
          <div
            v-for="(item, idx) in bill.items || []"
            :key="`${item.sku_name}-${idx}`"
            class="rcp-item"
          >
            <div class="rcp-item-top">
              <span class="rcp-item-name">
                {{ item.sku_name }} <span class="mono">×{{ item.quantity }}</span>
              </span>
              <span class="mono">{{ formatCurrency(item.line_total_vnd) }}</span>
            </div>
            <div v-if="item.note" class="rcp-item-note">↳ {{ item.note }}</div>
          </div>
        </div>

        <div class="rcp-divider" />

        <div class="rcp-totals">
          <div class="rcp-row">
            <span>{{ t('pos.receipt.subtotal') }}</span>
            <span class="mono">{{ formatCurrency(bill.subtotal_vnd) }}</span>
          </div>
          <div v-if="Number(bill.discount_vnd || 0) > 0" class="rcp-row">
            <span>{{ t('pos.receipt.discountVoucher') }}</span>
            <span class="mono">-{{ formatCurrency(bill.discount_vnd) }}</span>
          </div>
          <div class="rcp-row rcp-grand">
            <span>{{ t('pos.receipt.grandTotal') }}</span>
            <strong class="mono">{{ formatCurrency(bill.total_vnd) }}</strong>
          </div>
          <div class="rcp-row">
            <span>{{ t('pos.receipt.paymentMethod') }}</span>
            <span class="mono">
              {{
                bill.payment_method === 'CASH'
                  ? t('pos.receipt.cashMethod')
                  : t('pos.receipt.qrMethod')
              }}
            </span>
          </div>
          <div v-if="bill.cash_received_vnd" class="rcp-row">
            <span>{{ t('pos.receipt.cashAndChange') }}</span>
            <span class="mono">
              {{ formatCurrency(bill.cash_received_vnd) }} /
              {{ formatCurrency(bill.change_due_vnd || 0) }}
            </span>
          </div>
        </div>

        <div class="rcp-divider" />

        <!-- Attached Member Loyalty Footer -->
        <div v-if="effectivePointsEarned > 0" class="rcp-loyalty-ok">
          <CheckCircle2 :size="16" />
          <div>
            <div class="rcp-loy-title">
              {{ t('pos.receipt.earnedTitle', { points: formatNumber(effectivePointsEarned) }) }}
            </div>
            <div v-if="bill.member_balance_after != null" class="rcp-loy-sub mono">
              {{ t('pos.receipt.newBalance', { points: formatNumber(bill.member_balance_after) }) }}
            </div>
          </div>
        </div>

        <!-- Unclaimed Guest Bill: Post-Bill Claim QR -->
        <div v-else-if="hasUnclaimedQr" class="rcp-claim-box">
          <div class="rcp-claim-head">
            <Sparkles :size="14" />
            <span>{{ t('pos.receipt.claimQrTitle') }}</span>
            <VStatus tone="orange" size="xs">
              +{{ formatNumber(bill.claimable_points) }} {{ t('common.pointsShort') }}
            </VStatus>
          </div>
          <p class="rcp-claim-hint">
            {{ t('pos.receipt.claimQrHintBefore') }}
            <strong>
              +{{ formatNumber(bill.claimable_points) }} {{ t('common.pointsUnit') }}
            </strong>
            {{ t('pos.receipt.claimQrHintAfter') }}
          </p>
          <BaseQrView :value="claimQrPayload" :size="136" :caption="bill.claim_code" />
        </div>

        <div v-else class="rcp-thanks">{{ t('pos.receipt.thanksFooter') }}</div>
      </div>

      <!-- Counter Interactive Actions for Unclaimed Guest QR -->
      <div v-if="hasUnclaimedQr" class="rcp-actions-card">
        <VButton
          v-if="showPassToCustomerBtn"
          variant="primary"
          size="sm"
          fluid
          uppercase
          :icon="Smartphone"
          :label="t('pos.receipt.testOnMiniAppBtn')"
          @click="handleBridgeToApp()"
        />

        <div class="rcp-counter-claim">
          <div class="rcp-counter-lbl">
            <QrCode :size="13" />
            <span>{{ t('pos.receipt.counterAttachLabel') }}</span>
          </div>
          <div class="rcp-counter-row">
            <div class="rcp-counter-input">
              <VInput
                v-model="attachQuery"
                size="sm"
                :placeholder="t('pos.receipt.counterAttachPlaceholder')"
                @enter="claimAtCounter()"
              />
            </div>
            <VButton
              variant="secondary"
              size="sm"
              :icon="UserCheck"
              :loading="attaching"
              :label="t('pos.receipt.earnPointsBtn')"
              @click="claimAtCounter()"
            />
          </div>
        </div>
      </div>
    </div>

    <template #footer>
      <VButton variant="tertiary" size="sm" :label="t('common.close')" @click="emit('close')" />
      <VButton
        variant="secondary"
        size="sm"
        :icon="Printer"
        :label="t('pos.receipt.printBtn')"
        @click="handlePrint()"
      />
    </template>
  </BaseModal>
</template>

<style scoped>
.receipt-wrap {
  display: flex;
  flex-direction: column;
  gap: 0.8571rem;
}

.receipt-paper {
  background: var(--color-white);
  color: var(--zinc-900);
  border: 0.1429rem dashed var(--border-color);
  border-radius: 1rem;
  padding: 1.1429rem;
  font-size: 0.8929rem;
  line-height: 1.45;
}

.rcp-head {
  text-align: center;
  margin-bottom: 0.7143rem;
}

.rcp-brand {
  font-size: 1.0714rem;
  font-weight: 800;
  text-transform: uppercase;
  letter-spacing: 0.02em;
}

.rcp-store {
  font-size: 0.8571rem;
  font-weight: 700;
  color: var(--zinc-700);
  margin-top: 0.1429rem;
}

.rcp-addr {
  font-size: 0.7857rem;
  color: var(--zinc-500);
}

.rcp-title {
  margin-top: 0.5714rem;
  font-size: 0.8571rem;
  font-weight: 800;
  letter-spacing: 0.06em;
  color: var(--zinc-900);
}

.rcp-meta,
.rcp-totals,
.rcp-items {
  display: flex;
  flex-direction: column;
  gap: 0.2857rem;
}

.rcp-row {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 0.5714rem;
}

.rcp-divider {
  border-top: 0.1071rem dashed var(--zinc-300);
  margin: 0.7143rem 0;
}

.rcp-item-top {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 0.5714rem;
}

.rcp-item-name {
  font-weight: 600;
}

.rcp-item-note {
  font-size: 0.7857rem;
  color: var(--zinc-500);
  padding-left: 0.5714rem;
}

.rcp-grand {
  font-size: 1rem;
  padding-top: 0.2857rem;
  color: var(--slate-900);
}

.rcp-loyalty-ok {
  display: flex;
  align-items: center;
  gap: 0.7143rem;
  padding: 0.7143rem 0.8571rem;
  border-radius: 0.7143rem;
  background: var(--emerald-75);
  color: var(--emerald-800);
  border: 0.1071rem solid var(--emerald-150);
}

.rcp-loy-title {
  font-weight: 800;
  font-size: 0.8929rem;
}

.rcp-loy-sub {
  font-size: 0.8214rem;
  opacity: 0.85;
}

.rcp-claim-box {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.4286rem;
  padding: 0.7143rem;
  border-radius: 0.8571rem;
  background: var(--primary-50);
  border: 0.1071rem solid var(--primary-200);
  text-align: center;
}

.rcp-claim-head {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
  font-size: 0.8571rem;
  font-weight: 800;
  color: var(--amber-750);
}

.rcp-claim-hint {
  margin: 0;
  font-size: 0.8214rem;
  color: var(--amber-900);
}

.rcp-thanks {
  text-align: center;
  font-weight: 600;
  color: var(--zinc-600);
  padding-top: 0.2857rem;
}

.rcp-actions-card {
  display: flex;
  flex-direction: column;
  gap: 0.7143rem;
  padding: 0.8571rem;
  border-radius: 1rem;
  background: var(--bg-canvas);
  border: 0.1429rem solid var(--border-subtle);
}

.rcp-counter-claim {
  display: flex;
  flex-direction: column;
  gap: 0.4286rem;
}

.rcp-counter-lbl {
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
  font-size: 0.8571rem;
  font-weight: 700;
  color: var(--text-secondary);
}

.rcp-counter-row {
  display: flex;
  align-items: center;
  gap: 0.5714rem;
}

.rcp-counter-input {
  flex: 1;
  min-width: 0;
}
</style>
