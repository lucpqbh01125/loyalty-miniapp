<script setup>
import { computed, reactive, ref, watch } from 'vue'
import {
  EyeOff,
  Flame,
  Gift,
  Lock,
  Package,
  Pencil,
  Plus,
  Power,
  Search,
  Sparkles,
  Trophy,
} from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BaseModal from '@/components/base/BaseModal.vue'
import BasePagination from '@/components/base/BasePagination.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import { CCard, VButton, VInput, VSelect, VStatus } from '@/components/ui'
import { portalApi } from '@/api'
import {
  getCampaignTypeLabel,
  getMissionTypeLabel,
  getRewardTypeLabel,
  getTierLabel,
} from '@/constants'
import { useI18n } from '@/i18n'
import { formatCurrency, formatNumber } from '@/composables/useFormat'
import { bumpSyncTick, workspaceStore } from '@/stores/workspace.store'
import { pushToast } from '@/stores/toast.store'

const { t } = useI18n()

const rewardFilterOptions = computed(() => [
  { label: t('portal.rewards.filterAllTypes'), value: 'ALL' },
  { label: t('portal.rewards.filterVoucher'), value: 'VOUCHER' },
  { label: t('portal.rewards.filterGift'), value: 'GIFT' },
])

const rewardTypeOptions = computed(() => [
  { label: t('portal.rewards.filterVoucher'), value: 'VOUCHER' },
  { label: t('portal.rewards.filterGift'), value: 'GIFT' },
])

const minTierOptions = computed(() => [
  { label: t('constants.tiers.STANDARD'), value: 'STANDARD' },
  { label: t('constants.tiers.GOLD'), value: 'GOLD' },
  { label: t('constants.tiers.DIAMOND'), value: 'DIAMOND' },
])

const campTypeOptions = computed(() => [
  { label: t('portal.rewards.campMultiplier'), value: 'POINT_MULTIPLIER' },
  { label: t('portal.rewards.campWelcome'), value: 'WELCOME_BONUS' },
  { label: t('portal.rewards.campTargeted'), value: 'TARGETED_VOUCHER' },
])

const missionTypeOptions = computed(() => [
  { label: t('portal.rewards.missionCompleteProfile'), value: 'COMPLETE_PROFILE' },
  { label: t('portal.rewards.missionFirstPosBill'), value: 'FIRST_POS_BILL' },
  { label: t('portal.rewards.missionFirstRedeem'), value: 'FIRST_REWARD_REDEEM' },
  { label: t('portal.rewards.missionReferFriend'), value: 'REFER_FRIEND' },
  { label: t('portal.rewards.missionCustomAction'), value: 'CUSTOM_ACTION' },
])

const rewards = ref([])
const campaigns = ref([])
const missions = ref([])
const loading = ref(false)
const loadError = ref('')
const submitting = ref(false)
const rewardQuery = ref('')
const rewardTypeFilter = ref('ALL')
const rewardsPage = ref(1)
const campaignsPage = ref(1)
const PAGE_SIZE = 6

const showRewardModal = ref(false)
const editingRewardId = ref(null)
const showCampModal = ref(false)
const editingCampId = ref(null)
const showMissionModal = ref(false)
const editingMissionId = ref(null)

const missionForm = reactive({
  code: '',
  name: '',
  description: '',
  mission_type: 'CUSTOM_ACTION',
  reward_points: 20,
  max_claims_per_member: 1,
  is_active: true,
})

const rewardForm = reactive({
  code: '',
  name: '',
  description: '',
  reward_type: 'VOUCHER',
  discount_vnd: 50000,
  points_cost: 500,
  min_tier: 'STANDARD',
  stock_total: 25,
  is_active: true,
})

const campForm = reactive({
  code: '',
  name: '',
  description: '',
  campaign_type: 'POINT_MULTIPLIER',
  multiplier: 2.0,
  bonus_points: 0,
  is_active: true,
})

const hasRewardFilter = computed(
  () => Boolean(rewardQuery.value.trim()) || rewardTypeFilter.value !== 'ALL'
)

const summaryStats = computed(() => {
  const totalRewards = rewards.value.length
  const totalAvail = rewards.value.reduce((acc, r) => acc + Number(r.stock_available || 0), 0)
  const totalReserved = rewards.value.reduce((acc, r) => acc + Number(r.stock_reserved || 0), 0)
  const activeCamps = campaigns.value.filter((c) => c.is_active).length
  return { totalRewards, totalAvail, totalReserved, activeCamps }
})

function stockPercent(r) {
  const total = Number(r.stock_total || 0)
  if (total <= 0) return 0
  return Math.min(100, Math.max(0, Math.round((Number(r.stock_available || 0) / total) * 100)))
}

function resetRewardFilter() {
  rewardQuery.value = ''
  rewardTypeFilter.value = 'ALL'
}

async function loadData() {
  if (!workspaceStore.activeTenantId) return
  loading.value = true
  loadError.value = ''
  try {
    const [rRes, cRes, mRes] = await Promise.all([
      portalApi.getRewards(),
      portalApi.getCampaigns(),
      portalApi.getMissions().catch(() => ({ data: [] })),
    ])
    rewards.value = Array.isArray(rRes.data) ? rRes.data : []
    campaigns.value = Array.isArray(cRes.data) ? cRes.data : []
    missions.value = Array.isArray(mRes.data) ? mRes.data : []
  } catch (err) {
    loadError.value = err.message || t('portal.rewards.loadFailed')
  } finally {
    loading.value = false
  }
}

function openCreateMission() {
  editingMissionId.value = null
  missionForm.code = ''
  missionForm.name = ''
  missionForm.description = ''
  missionForm.mission_type = 'CUSTOM_ACTION'
  missionForm.reward_points = 20
  missionForm.max_claims_per_member = 1
  missionForm.is_active = true
  showMissionModal.value = true
}

function openEditMission(m) {
  editingMissionId.value = m.id
  missionForm.code = m.code
  missionForm.name = m.name
  missionForm.description = m.description || ''
  missionForm.mission_type = m.mission_type
  missionForm.reward_points = Number(m.reward_points || 15)
  missionForm.max_claims_per_member = Number(m.max_claims_per_member || 1)
  missionForm.is_active = Boolean(m.is_active)
  showMissionModal.value = true
}

function autoCode(prefix) {
  return `${prefix}-${Math.floor(1000 + Math.random() * 9000)}`
}

async function submitMission() {
  if (submitting.value) return
  submitting.value = true
  try {
    const code = editingMissionId.value
      ? missionForm.code
      : missionForm.code.trim() || autoCode('NV')
    const payload = {
      code,
      name: missionForm.name,
      description: missionForm.description,
      mission_type: missionForm.mission_type,
      reward_points: Math.max(1, Number(missionForm.reward_points) || 15),
      max_claims_per_member: Math.max(1, Number(missionForm.max_claims_per_member) || 1),
      is_active: Boolean(missionForm.is_active),
    }
    if (editingMissionId.value) {
      await portalApi.updateMission(editingMissionId.value, payload)
      pushToast({
        title: t('portal.rewards.missionUpdatedTitle'),
        message: missionForm.name,
        type: 'success',
      })
    } else {
      await portalApi.createMission(payload)
      pushToast({
        title: t('portal.rewards.missionCreatedTitle'),
        message: missionForm.name,
        type: 'success',
      })
    }
    showMissionModal.value = false
    await loadData()
    bumpSyncTick()
  } catch (err) {
    pushToast({
      title: t('portal.rewards.missionSaveFailed'),
      message: err.message,
      type: 'error',
    })
  } finally {
    submitting.value = false
  }
}

async function toggleMission(m) {
  if (submitting.value) return
  submitting.value = true
  try {
    await portalApi.toggleMission(m.id)
    pushToast({
      title: m.is_active
        ? t('portal.rewards.missionPausedTitle')
        : t('portal.rewards.missionEnabledTitle'),
      message: m.name,
      type: 'info',
    })
    await loadData()
    bumpSyncTick()
  } catch (err) {
    pushToast({ title: t('common.actionFailed'), message: err.message, type: 'error' })
  } finally {
    submitting.value = false
  }
}

watch(
  [() => workspaceStore.activeTenantId, () => workspaceStore.syncTick],
  () => {
    loadData()
  },
  { immediate: true }
)

const filteredRewards = computed(() => {
  const q = rewardQuery.value.trim().toLowerCase()
  return rewards.value.filter((r) => {
    const matchType = rewardTypeFilter.value === 'ALL' || r.reward_type === rewardTypeFilter.value
    const matchQ =
      !q ||
      r.name.toLowerCase().includes(q) ||
      r.code.toLowerCase().includes(q) ||
      (r.reward_type || '').toLowerCase().includes(q)
    return matchType && matchQ
  })
})

const rewardSuggestions = computed(() => {
  const q = rewardQuery.value.trim().toLowerCase()
  if (!q) return []
  return filteredRewards.value.slice(0, 7).map((r) => ({
    key: r.id,
    label: r.name,
    sub: t('portal.rewards.stockSub', {
      code: r.code,
      avail: r.stock_available,
      total: r.stock_total,
    }),
    meta: `${formatNumber(r.points_cost)} ${t('common.pointsShort')}`,
    value: r.name,
  }))
})

watch([rewardQuery, rewardTypeFilter], () => {
  rewardsPage.value = 1
})

watch(
  () => filteredRewards.value.length,
  (len) => {
    const maxPage = Math.max(1, Math.ceil(len / PAGE_SIZE))
    if (rewardsPage.value > maxPage) {
      rewardsPage.value = maxPage
    }
  }
)

const pagedRewards = computed(() => {
  const start = (rewardsPage.value - 1) * PAGE_SIZE
  return filteredRewards.value.slice(start, start + PAGE_SIZE)
})

const pagedCampaigns = computed(() => {
  const start = (campaignsPage.value - 1) * PAGE_SIZE
  return campaigns.value.slice(start, start + PAGE_SIZE)
})

function openCreateReward() {
  editingRewardId.value = null
  rewardForm.code = ''
  rewardForm.name = ''
  rewardForm.description = ''
  rewardForm.reward_type = 'VOUCHER'
  rewardForm.discount_vnd = 50000
  rewardForm.points_cost = 500
  rewardForm.min_tier = 'STANDARD'
  rewardForm.stock_total = 25
  rewardForm.is_active = true
  showRewardModal.value = true
}

function openEditReward(r) {
  editingRewardId.value = r.id
  rewardForm.code = r.code
  rewardForm.name = r.name
  rewardForm.description = r.description || ''
  rewardForm.reward_type = r.reward_type || 'VOUCHER'
  rewardForm.discount_vnd = Number(r.discount_vnd || 0)
  rewardForm.points_cost = Number(r.points_cost || 100)
  rewardForm.min_tier = r.min_tier || 'STANDARD'
  rewardForm.stock_total = Number(r.stock_total || 0)
  rewardForm.is_active = Boolean(r.is_active)
  showRewardModal.value = true
}

async function submitReward() {
  if (submitting.value) return
  submitting.value = true
  try {
    const code = editingRewardId.value
      ? rewardForm.code
      : rewardForm.code.trim() || autoCode('QUA')
    const payload = {
      ...rewardForm,
      code,
      discount_vnd: Number(rewardForm.discount_vnd) || 0,
      points_cost: Number(rewardForm.points_cost),
      stock_total: Number(rewardForm.stock_total),
      is_active: Boolean(rewardForm.is_active),
    }
    if (editingRewardId.value) {
      await portalApi.updateReward(editingRewardId.value, payload)
      pushToast({
        title: t('portal.rewards.rewardUpdatedTitle'),
        message: rewardForm.name,
        type: 'success',
      })
    } else {
      await portalApi.createReward(payload)
      pushToast({
        title: t('portal.rewards.rewardCreatedTitle'),
        message: rewardForm.name,
        type: 'success',
      })
    }
    showRewardModal.value = false
    await loadData()
    bumpSyncTick()
  } catch (err) {
    pushToast({
      title: t('portal.rewards.rewardSaveFailed'),
      message: err.message,
      type: 'error',
    })
  } finally {
    submitting.value = false
  }
}

async function toggleRewardActive(r) {
  if (submitting.value) return
  submitting.value = true
  try {
    await portalApi.updateReward(r.id, {
      code: r.code,
      name: r.name,
      description: r.description || '',
      reward_type: r.reward_type,
      discount_vnd: Number(r.discount_vnd || 0),
      points_cost: Number(r.points_cost),
      min_tier: r.min_tier,
      stock_total: Number(r.stock_total),
      is_active: !r.is_active,
    })
    pushToast({
      title: r.is_active
        ? t('portal.rewards.rewardHiddenTitle')
        : t('portal.rewards.rewardShownTitle'),
      message: r.name,
      type: 'info',
    })
    await loadData()
    bumpSyncTick()
  } catch (err) {
    pushToast({ title: t('common.updateFailed'), message: err.message, type: 'error' })
  } finally {
    submitting.value = false
  }
}

function openCreateCamp() {
  editingCampId.value = null
  campForm.code = ''
  campForm.name = ''
  campForm.description = ''
  campForm.campaign_type = 'POINT_MULTIPLIER'
  campForm.multiplier = 2.0
  campForm.bonus_points = 0
  campForm.is_active = true
  showCampModal.value = true
}

function openEditCamp(c) {
  editingCampId.value = c.id
  campForm.code = c.code
  campForm.name = c.name
  campForm.description = c.description || ''
  campForm.campaign_type = c.campaign_type || 'POINT_MULTIPLIER'
  campForm.multiplier = Number(c.multiplier || 1)
  campForm.bonus_points = Number(c.bonus_points || 0)
  campForm.is_active = Boolean(c.is_active)
  showCampModal.value = true
}

async function submitCampaign() {
  if (submitting.value) return
  submitting.value = true
  try {
    const code = editingCampId.value ? campForm.code : campForm.code.trim() || autoCode('KM')
    const payload = {
      ...campForm,
      code,
      multiplier: Number(campForm.multiplier) || 1,
      bonus_points: Number(campForm.bonus_points) || 0,
      is_active: Boolean(campForm.is_active),
    }
    if (editingCampId.value) {
      await portalApi.updateCampaign(editingCampId.value, payload)
      pushToast({
        title: t('portal.rewards.campUpdatedTitle'),
        message: campForm.name,
        type: 'success',
      })
    } else {
      await portalApi.createCampaign(payload)
      pushToast({
        title: t('portal.rewards.campCreatedTitle'),
        message: campForm.name,
        type: 'success',
      })
    }
    showCampModal.value = false
    await loadData()
    bumpSyncTick()
  } catch (err) {
    pushToast({
      title: t('portal.rewards.campSaveFailed'),
      message: err.message,
      type: 'error',
    })
  } finally {
    submitting.value = false
  }
}

async function toggleCamp(c) {
  if (submitting.value) return
  submitting.value = true
  try {
    await portalApi.toggleCampaign(c.id)
    pushToast({
      title: c.is_active
        ? t('portal.rewards.campPausedTitle')
        : t('portal.rewards.campEnabledTitle'),
      message: c.name,
      type: 'info',
    })
    await loadData()
    bumpSyncTick()
  } catch (err) {
    pushToast({ title: t('common.updateFailed'), message: err.message, type: 'error' })
  } finally {
    submitting.value = false
  }
}
</script>

<template>
  <div class="page-stack">
    <PageHeader :title="t('portal.rewardsTitle')">
      <template #actions>
        <VButton
          variant="secondary"
          size="sm"
          uppercase
          :icon="Sparkles"
          :label="t('portal.createCampBtn')"
          @click="openCreateCamp()"
        />
        <VButton
          variant="primary"
          size="sm"
          uppercase
          :icon="Plus"
          :label="t('portal.addRewardBtn')"
          @click="openCreateReward()"
        />
      </template>
    </PageHeader>

    <div class="fx-stat-grid">
      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--fox"><Gift :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('portal.rewards.statRewards') }}</p>
          <div class="fx-stat-value">{{ formatNumber(summaryStats.totalRewards) }}</div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--success"><Package :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('portal.rewards.statAvailableStock') }}</p>
          <div class="fx-stat-value">{{ formatNumber(summaryStats.totalAvail) }}</div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--warning"><Lock :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('portal.rewards.statReserved') }}</p>
          <div class="fx-stat-value">{{ formatNumber(summaryStats.totalReserved) }}</div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--violet"><Flame :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('portal.rewards.statActiveCamps') }}</p>
          <div class="fx-stat-value">{{ summaryStats.activeCamps }} / {{ campaigns.length }}</div>
        </div>
      </div>
    </div>

    <!-- Rewards Table Card -->
    <CCard :title="t('portal.rewards.catalogCardTitle')" :icon="Gift" tone="fox" padding="flush">
      <template #toolbar>
        <div class="search-col">
          <VInput
            v-model="rewardQuery"
            :prefix-icon="Search"
            clearable
            :suggestions="rewardSuggestions"
            :placeholder="t('portal.rewardsSearch')"
          />
        </div>

        <div class="type-col">
          <VSelect v-model="rewardTypeFilter" :options="rewardFilterOptions" />
        </div>

        <VButton
          v-if="hasRewardFilter"
          variant="ghost"
          size="sm"
          :label="t('common.resetFilter')"
          @click="resetRewardFilter()"
        />

        <span class="fx-filter-count">{{
          t('portal.rewards.rewardsCount', { count: filteredRewards.length })
        }}</span>
      </template>

      <AsyncStateBlock
        v-if="loading || loadError || filteredRewards.length === 0"
        :loading="loading"
        :error="loadError"
        :empty="filteredRewards.length === 0"
        :loading-text="t('portal.rewards.loadingRewards')"
        :empty-title="t('portal.rewards.emptyRewards')"
        @retry="loadData()"
      />

      <template v-else>
        <div class="data-table-wrap">
          <table class="data-table">
            <thead>
              <tr>
                <th class="col-idx">#</th>
                <th>{{ t('common.code') }}</th>
                <th>{{ t('portal.rewards.colRewardName') }}</th>
                <th>{{ t('common.type') }}</th>
                <th>{{ t('portal.rewards.colTier') }}</th>
                <th class="col-right">{{ t('portal.rewards.colPoints') }}</th>
                <th>{{ t('portal.rewards.colStock') }}</th>
                <th>{{ t('common.status') }}</th>
                <th class="col-right">{{ t('common.actions') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="(r, idx) in pagedRewards" :key="r.id">
                <td class="col-idx">{{ (rewardsPage - 1) * PAGE_SIZE + idx + 1 }}</td>
                <td class="mono cell-primary">{{ r.code }}</td>
                <td>
                  <div class="cell-primary">{{ r.name }}</div>
                  <div v-if="r.discount_vnd > 0" class="cell-sub">
                    {{
                      t('portal.rewards.discountSub', { amount: formatCurrency(r.discount_vnd) })
                    }}
                  </div>
                </td>
                <td>
                  <VStatus :tone="r.reward_type === 'VOUCHER' ? 'orange' : 'info'" size="xs">
                    {{ getRewardTypeLabel(r.reward_type) }}
                  </VStatus>
                </td>
                <td>
                  <VStatus tone="warning" size="xs">{{ getTierLabel(r.min_tier) }}</VStatus>
                </td>
                <td class="mono col-right cell-primary text-indigo">
                  {{ formatNumber(r.points_cost) }}
                </td>
                <td>
                  <div class="stock-cell">
                    <div class="mono stock-nums">
                      <strong>{{ r.stock_available }}</strong> / {{ r.stock_total }}
                      <span v-if="r.stock_reserved > 0" class="text-amber">
                        ({{ r.stock_reserved }})</span
                      >
                    </div>
                    <div class="stock-bar">
                      <div
                        class="stock-bar-fill"
                        :class="{ low: stockPercent(r) <= 25 }"
                        :style="{ width: `${stockPercent(r)}%` }"
                      />
                    </div>
                  </div>
                </td>
                <td>
                  <VStatus :tone="r.is_active ? 'success' : 'neutral'" size="xs" dot>
                    {{
                      r.is_active
                        ? t('portal.rewards.statusOpen')
                        : t('portal.rewards.statusHidden')
                    }}
                  </VStatus>
                </td>
                <td class="col-right">
                  <div class="action-row justify-end">
                    <VButton
                      variant="tertiary"
                      size="xs"
                      icon-only
                      :icon="Pencil"
                      :aria-label="t('portal.rewards.editRewardAria')"
                      @click="openEditReward(r)"
                    />
                    <VButton
                      :variant="r.is_active ? 'tertiary' : 'secondary'"
                      size="xs"
                      icon-only
                      :icon="r.is_active ? EyeOff : Power"
                      :aria-label="
                        r.is_active
                          ? t('portal.rewards.hideRewardAria')
                          : t('portal.rewards.showRewardAria')
                      "
                      @click="toggleRewardActive(r)"
                    />
                  </div>
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <BasePagination
          :page="rewardsPage"
          :total-items="filteredRewards.length"
          :page-size="PAGE_SIZE"
          @update:page="rewardsPage = $event"
        />
      </template>
    </CCard>

    <!-- Campaigns Table Card -->
    <CCard
      :title="t('portal.rewards.campaignsCardTitle')"
      :icon="Sparkles"
      tone="violet"
      padding="flush"
    >
      <template #actions>
        <VStatus tone="orange" size="xs">{{
          t('portal.rewards.campaignsCount', { count: campaigns.length })
        }}</VStatus>
      </template>

      <AsyncStateBlock
        v-if="loading || loadError || campaigns.length === 0"
        :loading="loading"
        :error="loadError"
        :empty="campaigns.length === 0"
        :loading-text="t('portal.rewards.loadingCampaigns')"
        :empty-title="t('portal.rewards.emptyCampaigns')"
        @retry="loadData()"
      />

      <template v-else>
        <div class="data-table-wrap">
          <table class="data-table">
            <thead>
              <tr>
                <th class="col-idx">#</th>
                <th>{{ t('common.code') }}</th>
                <th>{{ t('portal.rewards.colCampaign') }}</th>
                <th>{{ t('common.type') }}</th>
                <th class="col-right">{{ t('portal.rewards.colBenefit') }}</th>
                <th>{{ t('common.status') }}</th>
                <th class="col-right">{{ t('common.actions') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="(c, idx) in pagedCampaigns" :key="c.id">
                <td class="col-idx">{{ (campaignsPage - 1) * PAGE_SIZE + idx + 1 }}</td>
                <td class="mono cell-primary">{{ c.code }}</td>
                <td>
                  <div class="cell-primary">{{ c.name }}</div>
                </td>
                <td>
                  <VStatus tone="neutral" size="xs">{{
                    getCampaignTypeLabel(c.campaign_type)
                  }}</VStatus>
                </td>
                <td class="mono col-right cell-primary text-indigo">
                  {{
                    c.campaign_type === 'POINT_MULTIPLIER'
                      ? `×${c.multiplier}`
                      : `+${formatNumber(c.bonus_points)} ${t('common.pointsShort')}`
                  }}
                </td>
                <td>
                  <VStatus :tone="c.is_active ? 'success' : 'neutral'" size="xs" dot>
                    {{
                      c.is_active ? t('portal.rewards.statusRunning') : t('common.paused')
                    }}
                  </VStatus>
                </td>
                <td class="col-right">
                  <div class="action-row justify-end">
                    <VButton
                      variant="tertiary"
                      size="xs"
                      icon-only
                      :icon="Pencil"
                      :aria-label="t('portal.rewards.editCampAria')"
                      @click="openEditCamp(c)"
                    />
                    <VButton
                      :variant="c.is_active ? 'tertiary' : 'secondary'"
                      size="xs"
                      :icon="Power"
                      :label="
                        c.is_active
                          ? t('portal.rewards.pauseBtn')
                          : t('portal.rewards.enableNowBtn')
                      "
                      @click="toggleCamp(c)"
                    />
                  </div>
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <BasePagination
          :page="campaignsPage"
          :total-items="campaigns.length"
          :page-size="PAGE_SIZE"
          @update:page="campaignsPage = $event"
        />
      </template>
    </CCard>

    <!-- Missions Management Card -->
    <CCard :title="t('portal.missionsTab')" :icon="Trophy" tone="fox" padding="flush">
      <template #actions>
        <VStatus tone="orange" size="xs">{{
          t('portal.rewards.missionsCount', { count: missions.length })
        }}</VStatus>
        <VButton
          variant="secondary"
          size="xs"
          :icon="Plus"
          :label="t('portal.rewards.addMissionBtn')"
          @click="openCreateMission()"
        />
      </template>

      <AsyncStateBlock
        v-if="missions.length === 0"
        empty
        :empty-title="t('portal.rewards.emptyMissions')"
      />
      <div v-else class="data-table-wrap">
        <table class="data-table">
          <thead>
            <tr>
              <th>{{ t('common.code') }}</th>
              <th>{{ t('portal.rewards.colMissionName') }}</th>
              <th>{{ t('common.type') }}</th>
              <th class="col-right">{{ t('portal.rewards.colReward') }}</th>
              <th class="col-right">{{ t('portal.rewards.colMaxClaims') }}</th>
              <th>{{ t('common.status') }}</th>
              <th class="col-right">{{ t('common.actions') }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="m in missions" :key="m.id">
              <td class="mono cell-primary">{{ m.code }}</td>
              <td>
                <div class="cell-primary">{{ m.name }}</div>
                <div class="cell-sub">{{ m.description }}</div>
              </td>
              <td>
                <VStatus tone="info" size="xs">{{ getMissionTypeLabel(m.mission_type) }}</VStatus>
              </td>
              <td class="mono col-right cell-primary text-emerald">
                +{{ formatNumber(m.reward_points) }} {{ t('common.pointsShort') }}
              </td>
              <td class="mono col-right">{{ m.max_claims_per_member }}×</td>
              <td>
                <VStatus :tone="m.is_active ? 'success' : 'neutral'" size="xs" dot>
                  {{ m.is_active ? t('portal.rewards.statusOpen') : t('common.paused') }}
                </VStatus>
              </td>
              <td class="col-right">
                <div class="action-row justify-end">
                  <VButton
                    variant="tertiary"
                    size="xs"
                    icon-only
                    :icon="Pencil"
                    :aria-label="t('portal.rewards.editMissionAria')"
                    @click="openEditMission(m)"
                  />
                  <VButton
                    :variant="m.is_active ? 'tertiary' : 'secondary'"
                    size="xs"
                    :icon="Power"
                    :label="
                      m.is_active
                        ? t('portal.rewards.turnOffBtn')
                        : t('portal.rewards.turnOnBtn')
                    "
                    @click="toggleMission(m)"
                  />
                </div>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </CCard>

    <!-- Modal Add / Edit Mission -->
    <BaseModal
      :open="showMissionModal"
      :title="
        editingMissionId ? t('portal.rewards.missionModalEdit') : t('portal.rewards.missionModalAdd')
      "
      @close="showMissionModal = false"
    >
      <div class="form-grid-2">
        <div>
          <label class="field-label">{{ t('portal.rewards.missionCodeLabel') }}</label>
          <VInput
            v-model="missionForm.code"
            mono
            :disabled="Boolean(editingMissionId)"
            placeholder="FOLLOW_ZALO_OA"
          />
        </div>
        <div>
          <label class="field-label">{{ t('portal.rewards.missionTypeLabel') }}</label>
          <VSelect v-model="missionForm.mission_type" :options="missionTypeOptions" />
        </div>
        <div class="col-span-2">
          <label class="field-label">{{ t('portal.rewards.missionNameLabel') }}</label>
          <VInput
            v-model="missionForm.name"
            :placeholder="t('portal.rewards.missionNamePlaceholder')"
          />
        </div>
        <div class="col-span-2">
          <label class="field-label">{{ t('portal.rewards.missionDescLabel') }}</label>
          <VInput
            v-model="missionForm.description"
            :placeholder="t('portal.rewards.missionDescPlaceholder')"
          />
        </div>
        <div>
          <label class="field-label">{{ t('portal.rewards.missionPointsLabel') }}</label>
          <VInput v-model="missionForm.reward_points" type="number" :min="1" mono />
        </div>
        <div>
          <label class="field-label">{{ t('portal.rewards.missionMaxClaimsLabel') }}</label>
          <VInput v-model="missionForm.max_claims_per_member" type="number" :min="1" mono />
        </div>
      </div>
      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="showMissionModal = false"
        />
        <VButton
          variant="primary"
          size="sm"
          :loading="submitting"
          :label="t('portal.rewards.saveMissionBtn')"
          @click="submitMission()"
        />
      </template>
    </BaseModal>

    <!-- Modal Add / Edit Reward -->
    <BaseModal
      :open="showRewardModal"
      :title="
        editingRewardId ? t('portal.rewards.rewardModalEdit') : t('portal.rewards.rewardModalAdd')
      "
      @close="showRewardModal = false"
    >
      <div class="form-grid-2">
        <div>
          <label class="field-label">{{ t('portal.rewards.rewardCodeLabel') }}</label>
          <VInput
            v-model="rewardForm.code"
            mono
            :disabled="Boolean(editingRewardId)"
            placeholder="V100K"
          />
        </div>
        <div>
          <label class="field-label">{{ t('common.type') }}</label>
          <VSelect v-model="rewardForm.reward_type" :options="rewardTypeOptions" />
        </div>
        <div class="col-span-2">
          <label class="field-label">{{ t('portal.rewards.rewardDisplayNameLabel') }}</label>
          <VInput
            v-model="rewardForm.name"
            :placeholder="t('portal.rewards.rewardDisplayNamePlaceholder')"
          />
        </div>
        <div>
          <label class="field-label">{{ t('portal.rewards.rewardPointsCostLabel') }}</label>
          <VInput v-model="rewardForm.points_cost" type="number" mono />
        </div>
        <div>
          <label class="field-label">{{ t('portal.rewards.rewardStockLabel') }}</label>
          <VInput v-model="rewardForm.stock_total" type="number" mono />
        </div>
        <div>
          <label class="field-label">{{ t('portal.rewards.rewardDiscountLabel') }}</label>
          <VInput v-model="rewardForm.discount_vnd" type="number" mono />
        </div>
        <div>
          <label class="field-label">{{ t('portal.rewards.rewardMinTierLabel') }}</label>
          <VSelect v-model="rewardForm.min_tier" :options="minTierOptions" />
        </div>
      </div>
      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="showRewardModal = false"
        />
        <VButton
          variant="primary"
          size="sm"
          :loading="submitting"
          :label="t('portal.rewards.saveRewardBtn')"
          @click="submitReward()"
        />
      </template>
    </BaseModal>

    <!-- Modal Add / Edit Campaign -->
    <BaseModal
      :open="showCampModal"
      :title="editingCampId ? t('portal.rewards.campModalEdit') : t('portal.rewards.campModalAdd')"
      @close="showCampModal = false"
    >
      <div class="form-grid-2">
        <div>
          <label class="field-label">{{ t('portal.rewards.campCodeLabel') }}</label>
          <VInput
            v-model="campForm.code"
            mono
            :disabled="Boolean(editingCampId)"
            placeholder="WEEKEND_X3"
          />
        </div>
        <div>
          <label class="field-label">{{ t('common.type') }}</label>
          <VSelect v-model="campForm.campaign_type" :options="campTypeOptions" />
        </div>
        <div class="col-span-2">
          <label class="field-label">{{ t('portal.rewards.campNameLabel') }}</label>
          <VInput
            v-model="campForm.name"
            :placeholder="t('portal.rewards.campNamePlaceholder')"
          />
        </div>
        <div v-if="campForm.campaign_type === 'POINT_MULTIPLIER'">
          <label class="field-label">{{ t('portal.rewards.campMultiplierLabel') }}</label>
          <VInput v-model="campForm.multiplier" type="number" :step="0.5" mono />
        </div>
        <div v-else>
          <label class="field-label">{{ t('portal.rewards.campBonusPointsLabel') }}</label>
          <VInput v-model="campForm.bonus_points" type="number" mono />
        </div>
        <div class="col-span-2">
          <label class="field-label">{{ t('common.note') }}</label>
          <VInput v-model="campForm.description" />
        </div>
      </div>
      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="showCampModal = false"
        />
        <VButton
          variant="primary"
          size="sm"
          :loading="submitting"
          :label="t('portal.rewards.saveCampBtn')"
          @click="submitCampaign()"
        />
      </template>
    </BaseModal>
  </div>
</template>

<style scoped>
.search-col {
  flex: 1;
  min-width: 15.7143rem;
  max-width: 24.2857rem;
}

.type-col {
  width: 12.5rem;
}

.stock-cell {
  min-width: 8.5714rem;
}

.stock-nums {
  font-size: 0.8929rem;
}

.stock-bar {
  height: 0.4286rem;
  border-radius: 999rem;
  background: var(--bg-muted);
  margin-top: 0.3571rem;
  overflow: hidden;
}

.stock-bar-fill {
  height: 100%;
  border-radius: 999rem;
  background: var(--emerald-600);
  transition: width 220ms ease;
}

.stock-bar-fill.low {
  background: var(--primary-600);
}

.justify-end {
  justify-content: flex-end;
}

@media (max-width: 40rem) {
  .search-col,
  .type-col {
    width: 100%;
    max-width: 100%;
  }
}
</style>
