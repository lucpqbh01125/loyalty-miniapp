<script setup>
import { computed, ref, watch } from 'vue'
import {
  AlertCircle,
  CheckCircle2,
  QrCode,
  RefreshCw,
  ShieldCheck,
  TicketCheck,
} from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BasePagination from '@/components/base/BasePagination.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import { CCard, VButton, VInput, VStatus } from '@/components/ui'
import { posApi } from '@/api'
import { useI18n } from '@/i18n'
import { formatDateTime, formatNumber } from '@/composables/useFormat'
import { bumpSyncTick, workspaceStore } from '@/stores/workspace.store'
import { fetchAppHomeData } from '@/stores/platform.store'
import { pushNotification } from '@/stores/notification.store'
import { pushToast } from '@/stores/toast.store'

const { t } = useI18n()

const codeInput = ref('')
const pendingList = ref([])
const loading = ref(false)
const loadError = ref('')
const confirming = ref(false)
const lastResult = ref(null)
const lastError = ref('')
const pendingPage = ref(1)
const PAGE_SIZE = 6

const otpSuggestions = computed(() => {
  const q = codeInput.value.trim().toLowerCase()
  return pendingList.value
    .filter(
      (item) =>
        !q ||
        (item.one_time_code || '').toLowerCase().includes(q) ||
        (item.member_name || '').toLowerCase().includes(q) ||
        (item.reward_name || '').toLowerCase().includes(q)
    )
    .slice(0, 6)
    .map((item) => ({
      key: item.id,
      label: item.one_time_code,
      sub: `${item.reward_name} · ${item.member_name}`,
      meta: `${formatNumber(item.points_locked)} ${t('common.pointsShort')}`,
      value: item.one_time_code,
    }))
})

function memberInitials(name = '') {
  const parts = String(name).trim().split(/\s+/).filter(Boolean)
  if (parts.length === 0) return 'HV'
  if (parts.length === 1) return parts[0].slice(0, 2).toUpperCase()
  return `${parts[0][0]}${parts[parts.length - 1][0]}`.toUpperCase()
}

async function loadPending() {
  if (!workspaceStore.activeTenantId) return
  loading.value = true
  loadError.value = ''
  try {
    const res = await posApi.getPendingRedemptions()
    pendingList.value = Array.isArray(res.data) ? res.data : []
    pendingPage.value = 1
  } catch (err) {
    loadError.value = err.message || t('pos.redeem.loadPendingFailed')
  } finally {
    loading.value = false
  }
}

watch(
  [() => workspaceStore.activeTenantId, () => workspaceStore.syncTick],
  () => {
    loadPending()
  },
  { immediate: true }
)

watch(
  () => workspaceStore.posIncomingRedemptionCode,
  (code) => {
    if (code) {
      codeInput.value = code
      workspaceStore.posIncomingRedemptionCode = ''
    }
  },
  { immediate: true }
)

const pagedPending = computed(() => {
  const start = (pendingPage.value - 1) * PAGE_SIZE
  return pendingList.value.slice(start, start + PAGE_SIZE)
})

async function confirmCode(overrideCode = null) {
  const code = String(overrideCode ?? codeInput.value)
    .trim()
    .toUpperCase()
  if (!code) return
  confirming.value = true
  lastError.value = ''
  try {
    const res = await posApi.confirmRedemption(code)
    lastResult.value = res.data || null
    codeInput.value = code
    pushToast({
      title: t('notification.templates.redemptionConfirmedTitle'),
      message: `${res.data?.reward_name} (${code})`,
      type: 'success',
    })
    pushNotification({
      type: 'redemption_confirmed',
      category: 'transaction',
      tone: 'success',
      titleKey: 'notification.templates.redemptionConfirmedTitle',
      messageKey: 'notification.templates.redemptionConfirmedMsg',
      params: { reward: res.data?.reward_name || 'Reward', code },
      area: 'pos',
      section: 'redeem',
      refCode: code,
      dedupKey: `rdm:${code}`,
    })
    await Promise.all([loadPending(), fetchAppHomeData()])
    bumpSyncTick()
  } catch (err) {
    lastError.value = err.message
    pushToast({ title: t('pos.redeem.rejectedTitle'), message: err.message, type: 'error' })
  } finally {
    confirming.value = false
  }
}
</script>

<template>
  <div class="page-stack">
    <PageHeader :title="t('pos.redeemTitle')">
      <template #actions>
        <VButton
          variant="tertiary"
          size="sm"
          :icon="RefreshCw"
          :loading="loading"
          :label="t('common.refresh')"
          @click="loadPending()"
        />
      </template>
    </PageHeader>

    <!-- Reward Code Verification Card -->
    <CCard :title="t('pos.redeem.scanCardTitle')" :icon="QrCode" tone="fox">
      <div class="form-stack">
        <p class="verify-hint">{{ t('pos.redeem.scanCardHint') }}</p>
        <div class="verify-row">
          <div class="verify-input-wrap">
            <VInput
              v-model="codeInput"
              size="md"
              mono
              clearable
              show-suggestions-on-focus
              :prefix-icon="QrCode"
              :suggestions="otpSuggestions"
              :placeholder="t('pos.otpPlaceholder')"
              @enter="confirmCode()"
            />
          </div>
          <VButton
            variant="primary"
            size="md"
            uppercase
            :icon="ShieldCheck"
            :loading="confirming"
            :disabled="!codeInput.trim()"
            :label="t('pos.confirmDeliverBtn')"
            @click="confirmCode()"
          />
        </div>

        <div v-if="lastResult" class="status-banner success">
          <CheckCircle2 :size="18" class="banner-ico" />
          <div class="banner-body">
            <strong>{{ t('pos.redeem.deliveredPrefix') }} {{ lastResult.reward_name }}</strong>
            <div class="banner-meta">
              {{ lastResult.member_name }} ·
              <span class="mono">{{ lastResult.one_time_code }}</span> ·
              <span class="mono">
                -{{ formatNumber(lastResult.points_committed) }} {{ t('common.pointsShort') }}
              </span>
            </div>
          </div>
        </div>

        <div v-if="lastError" class="status-banner error">
          <AlertCircle :size="18" class="banner-ico" />
          <div class="banner-body">
            <strong>{{ t('pos.redeem.conflictTitle') }}</strong>
            <div class="banner-meta">{{ lastError }}</div>
          </div>
        </div>
      </div>
    </CCard>

    <!-- Pending Redemptions Table Card -->
    <CCard :title="t('pos.redeem.pendingCardTitle')" :icon="TicketCheck" tone="warning" padding="flush">
      <template #actions>
        <VStatus tone="warning" size="xs">
          {{ t('pos.redeem.pendingCountBadge', { count: pendingList.length }) }}
        </VStatus>
      </template>

      <AsyncStateBlock
        v-if="loading || loadError || pendingList.length === 0"
        :loading="loading"
        :error="loadError"
        :empty="pendingList.length === 0"
        :loading-text="t('pos.redeem.loadingPending')"
        :empty-title="t('pos.redeem.emptyPending')"
        @retry="loadPending()"
      />

      <template v-else>
        <div class="data-table-wrap">
          <table class="data-table">
            <thead>
              <tr>
                <th class="col-idx">#</th>
                <th>{{ t('pos.redeem.colOtpCode') }}</th>
                <th>{{ t('pos.redeem.colReward') }}</th>
                <th>{{ t('pos.redeem.colMember') }}</th>
                <th class="col-right">{{ t('pos.redeem.colLockedPoints') }}</th>
                <th>{{ t('pos.redeem.colExpiresAt') }}</th>
                <th class="col-right">{{ t('common.actions') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="(item, idx) in pagedPending" :key="item.id">
                <td class="col-idx">{{ (pendingPage - 1) * PAGE_SIZE + idx + 1 }}</td>
                <td class="mono cell-primary text-indigo">{{ item.one_time_code }}</td>
                <td class="cell-primary">{{ item.reward_name }}</td>
                <td>
                  <div class="fx-user-cell">
                    <span class="fx-avatar fx-avatar--sm tone--fox">
                      {{ memberInitials(item.member_name) }}
                    </span>
                    <div>
                      <div class="cell-primary">{{ item.member_name }}</div>
                      <div class="mono cell-sub">{{ item.member_code }}</div>
                    </div>
                  </div>
                </td>
                <td class="mono col-right">
                  <VStatus tone="warning" size="xs">
                    {{ formatNumber(item.points_locked) }} {{ t('common.pointsShort') }}
                  </VStatus>
                </td>
                <td class="mono muted">{{ formatDateTime(item.expires_at) }}</td>
                <td class="col-right">
                  <VButton
                    variant="success"
                    size="xs"
                    :disabled="confirming"
                    :label="t('pos.redeem.deliverBtn')"
                    @click="confirmCode(item.one_time_code)"
                  />
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <BasePagination
          :page="pendingPage"
          :total-items="pendingList.length"
          :page-size="PAGE_SIZE"
          @update:page="pendingPage = $event"
        />
      </template>
    </CCard>
  </div>
</template>

<style scoped>
.verify-hint {
  margin: 0;
  font-size: 0.8929rem;
  color: var(--text-secondary);
}

.verify-row {
  display: flex;
  gap: 0.7143rem;
  flex-wrap: wrap;
  align-items: center;
}

.verify-input-wrap {
  flex: 1;
  min-width: 17.1429rem;
  max-width: 34.2857rem;
}

.banner-ico {
  flex-shrink: 0;
  margin-top: 0.0714rem;
}

.banner-body {
  flex: 1;
  min-width: 0;
}

.banner-meta {
  font-size: 0.8929rem;
  margin-top: 0.1429rem;
}

@media (max-width: 40rem) {
  .verify-input-wrap {
    min-width: 0;
    max-width: 100%;
    width: 100%;
  }
}
</style>
