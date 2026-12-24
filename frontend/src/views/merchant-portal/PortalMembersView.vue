<script setup>
import { computed, onBeforeUnmount, reactive, ref, watch } from 'vue'
import {
  Coins,
  Crown,
  Download,
  Eye,
  GitMerge,
  Pencil,
  Search,
  ShieldCheck,
  Sparkles,
  UserPlus,
  Users,
} from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BaseModal from '@/components/base/BaseModal.vue'
import BasePagination from '@/components/base/BasePagination.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import LedgerTable from '@/components/shared/LedgerTable.vue'
import { CCard, VButton, VInput, VSelect, VStatus, VTextarea } from '@/components/ui'
import { portalApi } from '@/api'
import { getTierLabel } from '@/constants'
import { useI18n } from '@/i18n'
import { formatCurrency, formatDateTime, formatNumber } from '@/composables/useFormat'
import { exportRowsToCsv } from '@/utils/exportCsv'
import {
  bumpSyncTick,
  refreshTenantSampleMembers,
  workspaceStore,
} from '@/stores/workspace.store'
import { pushNotification } from '@/stores/notification.store'
import { pushToast } from '@/stores/toast.store'

const { t } = useI18n()

const TIER_OPTIONS = computed(() => [
  { label: t('portal.members.allTiers'), value: 'ALL' },
  { label: t('constants.tiers.STANDARD'), value: 'STANDARD' },
  { label: t('constants.tiers.GOLD'), value: 'GOLD' },
  { label: t('constants.tiers.DIAMOND'), value: 'DIAMOND' },
])

const TIER_TONE = {
  STANDARD: 'neutral',
  GOLD: 'warning',
  DIAMOND: 'violet',
}

const MEMBER_TIER_EDIT_OPTIONS = computed(() => [
  { label: t('constants.tiers.STANDARD'), value: 'STANDARD' },
  { label: t('constants.tiers.GOLD'), value: 'GOLD' },
  { label: t('constants.tiers.DIAMOND'), value: 'DIAMOND' },
])

const SEGMENT_PILLS = computed(() => [
  { key: 'ALL', label: t('portal.members.segAll') },
  { key: 'VIP', label: t('portal.members.segVip') },
  { key: 'NEAR_UPGRADE', label: t('portal.members.segNearUpgrade') },
  { key: 'NO_CONSENT', label: t('portal.members.segNoConsent') },
  { key: 'NO_PURCHASE', label: t('portal.members.segNoPurchase') },
])

const SEGMENT_BONUS_OPTIONS = computed(() => [
  { label: t('portal.members.bonusVip'), value: 'VIP' },
  { label: t('portal.members.bonusNearUpgrade'), value: 'NEAR_UPGRADE' },
  { label: t('portal.members.bonusNoConsent'), value: 'NO_CONSENT' },
  { label: t('portal.members.bonusNoPurchase'), value: 'NO_PURCHASE' },
  { label: t('portal.members.bonusAll'), value: 'ALL' },
])

const members = ref([])
const allMembersCache = ref([])
const loading = ref(false)
const loadError = ref('')
const q = ref('')
const tier = ref('ALL')
const segmentFilter = ref('ALL')
const page = ref(1)
const PAGE_SIZE = 8
const submittingAction = ref(false)

const detailModalOpen = ref(false)
const memberDetail = ref(null)
const loadingDetail = ref(false)
const detailError = ref('')

// Create / Edit Member Modal
const memberModalOpen = ref(false)
const editingMemberId = ref(null)
const memberForm = reactive({
  full_name: '',
  phone: '',
  tier: 'STANDARD',
  grant_welcome_bonus: true,
})

// Targeted Segment Bonus Modal
const segmentBonusOpen = ref(false)
const segmentBonusForm = reactive({
  segment: 'VIP',
  bonus_points: 100,
  reason: '',
})

const mergeModalOpen = ref(false)
const mergeForm = reactive({
  source_member_id: '',
  target_member_id: '',
  reason: '',
})

function openMergeModal() {
  mergeForm.reason = t('portal.members.defaultMergeReason')
  mergeModalOpen.value = true
}

let searchTimer = null
let requestId = 0

const hasFilter = computed(
  () => Boolean(q.value.trim()) || tier.value !== 'ALL' || segmentFilter.value !== 'ALL'
)

function matchesSegment(m, seg) {
  if (seg === 'VIP') return m.tier === 'GOLD' || m.tier === 'DIAMOND'
  if (seg === 'NEAR_UPGRADE') {
    const lt = Number(m.lifetime_points || 0)
    if (m.tier === 'STANDARD') return lt >= 650 && lt < 1000
    if (m.tier === 'GOLD') return lt >= 2650 && lt < 3000
    return false
  }
  if (seg === 'NO_CONSENT') return !m.consent_accepted_at
  if (seg === 'NO_PURCHASE') return Number(m.total_spent_vnd || 0) === 0
  return true
}

const filteredMembers = computed(() =>
  members.value.filter((m) => matchesSegment(m, segmentFilter.value))
)

const memberStats = computed(() => {
  const list = members.value
  let consented = 0
  let vipCount = 0
  let totalPoints = 0
  for (const m of list) {
    if (m.consent_accepted_at) consented += 1
    if (m.tier === 'GOLD' || m.tier === 'DIAMOND') vipCount += 1
    totalPoints += Number(m.available_points || 0)
  }
  return { total: list.length, consented, vipCount, totalPoints }
})

const memberSuggestions = computed(() => {
  const needle = q.value.trim().toLowerCase()
  const pool = allMembersCache.value.length ? allMembersCache.value : members.value
  const matched = needle
    ? pool.filter(
        (m) =>
          (m.full_name || '').toLowerCase().includes(needle) ||
          (m.phone || '').toLowerCase().includes(needle) ||
          (m.member_code || '').toLowerCase().includes(needle)
      )
    : pool
  return matched.slice(0, 7).map((m) => ({
    key: m.id,
    label: m.full_name,
    sub: `${m.member_code} · ${m.phone || t('portal.members.noPhone')}`,
    meta: `${formatNumber(m.available_points)} ${t('common.pointsShort')}`,
    value: m.full_name,
    raw: m,
  }))
})

const mergeMemberOptions = computed(() =>
  (allMembersCache.value.length ? allMembersCache.value : members.value).map((m) => ({
    label: m.full_name,
    sub: `${m.member_code} · ${formatNumber(m.available_points)} ${t('common.pointsShort')}`,
    value: m.id,
  }))
)

function memberInitials(name = '') {
  const parts = String(name).trim().split(/\s+/).filter(Boolean)
  if (parts.length === 0) return 'HV'
  if (parts.length === 1) return parts[0].slice(0, 2).toUpperCase()
  return `${parts[0][0]}${parts[parts.length - 1][0]}`.toUpperCase()
}

function avatarToneClass(memberTier) {
  if (memberTier === 'DIAMOND') return 'tone--violet'
  if (memberTier === 'GOLD') return 'tone--fox'
  return 'tone--info'
}

async function loadMembers() {
  if (!workspaceStore.activeTenantId) return
  const currentReq = ++requestId
  loading.value = true
  loadError.value = ''
  try {
    const query = q.value.trim()
    const res = await portalApi.getMembers({ q: query || undefined, tier: tier.value })
    if (currentReq !== requestId) return
    const list = Array.isArray(res.data) ? res.data : []
    members.value = list
    if (!query && tier.value === 'ALL') {
      allMembersCache.value = list
    }
    page.value = 1
  } catch (err) {
    if (currentReq !== requestId) return
    loadError.value = err.message || t('portal.members.loadFailed')
  } finally {
    if (currentReq === requestId) {
      loading.value = false
    }
  }
}

function resetFilter() {
  q.value = ''
  tier.value = 'ALL'
  segmentFilter.value = 'ALL'
}

watch(
  [() => workspaceStore.activeTenantId, () => workspaceStore.syncTick, tier],
  () => {
    loadMembers()
  },
  { immediate: true }
)

watch(q, () => {
  if (searchTimer) clearTimeout(searchTimer)
  searchTimer = setTimeout(() => {
    loadMembers()
  }, 200)
})

onBeforeUnmount(() => {
  if (searchTimer) clearTimeout(searchTimer)
})

watch(segmentFilter, () => {
  page.value = 1
})

watch(
  () => filteredMembers.value.length,
  (len) => {
    const maxPage = Math.max(1, Math.ceil(len / PAGE_SIZE))
    if (page.value > maxPage) {
      page.value = maxPage
    }
  }
)

const pagedMembers = computed(() => {
  const start = (page.value - 1) * PAGE_SIZE
  return filteredMembers.value.slice(start, start + PAGE_SIZE)
})

function openCreateMember() {
  editingMemberId.value = null
  memberForm.full_name = ''
  memberForm.phone = ''
  memberForm.tier = 'STANDARD'
  memberForm.grant_welcome_bonus = true
  memberModalOpen.value = true
}

function openEditMember(m) {
  editingMemberId.value = m.id
  memberForm.full_name = m.full_name || ''
  memberForm.phone = m.phone || ''
  memberForm.tier = m.tier || 'STANDARD'
  memberModalOpen.value = true
}

async function submitMemberForm() {
  if (submittingAction.value) return
  submittingAction.value = true
  try {
    if (editingMemberId.value) {
      await portalApi.updateMember(editingMemberId.value, {
        full_name: memberForm.full_name,
        phone: memberForm.phone,
        tier: memberForm.tier,
      })
      pushToast({
        title: t('portal.members.updatedTitle'),
        message: memberForm.full_name,
        type: 'success',
      })
    } else {
      await portalApi.createMember({
        full_name: memberForm.full_name,
        phone: memberForm.phone,
        tier: memberForm.tier,
        grant_welcome_bonus: memberForm.grant_welcome_bonus,
      })
      pushToast({
        title: t('portal.members.createdTitle'),
        message: t('portal.members.createdMsg'),
        type: 'success',
      })
    }
    memberModalOpen.value = false
    await loadMembers()
    await refreshTenantSampleMembers({ autoSelectIfGuest: true })
    bumpSyncTick()
  } catch (err) {
    pushToast({ title: t('portal.members.saveFailedTitle'), message: err.message, type: 'error' })
  } finally {
    submittingAction.value = false
  }
}

function openSegmentBonus() {
  segmentBonusForm.segment = segmentFilter.value !== 'ALL' ? segmentFilter.value : 'VIP'
  segmentBonusForm.bonus_points = 100
  segmentBonusForm.reason = t('portal.members.defaultSegmentReason')
  segmentBonusOpen.value = true
}

async function submitSegmentBonus() {
  if (submittingAction.value) return
  submittingAction.value = true
  try {
    const res = await portalApi.grantSegmentBonus({
      segment: segmentBonusForm.segment,
      bonus_points: Number(segmentBonusForm.bonus_points),
      reason: segmentBonusForm.reason,
    })
    const count = Number(res.data?.affected_count || 0)
    pushToast({
      title: t('notification.templates.segmentBonusTitle'),
      message: t('portal.members.segmentBonusMsg', { count }),
      type: 'points',
      pointsDelta: Number(segmentBonusForm.bonus_points),
    })
    pushNotification({
      type: 'points_earned',
      category: 'transaction',
      tone: 'fox',
      titleKey: 'notification.templates.segmentBonusTitle',
      messageKey: 'notification.templates.segmentBonusMsg',
      params: {
        points: Number(segmentBonusForm.bonus_points),
        count,
        segment: segmentBonusForm.segment,
      },
      area: 'portal',
      section: 'members',
      refCode: res.data?.batch_ref || 'SEG',
    })
    segmentBonusOpen.value = false
    await loadMembers()
    bumpSyncTick()
  } catch (err) {
    pushToast({
      title: t('portal.members.segmentBonusFailedTitle'),
      message: err.message,
      type: 'error',
    })
  } finally {
    submittingAction.value = false
  }
}

function onPickSuggestion(item) {
  if (item?.raw) {
    openDetail(item.raw)
  }
}

async function openDetail(member) {
  detailModalOpen.value = true
  loadingDetail.value = true
  detailError.value = ''
  memberDetail.value = null
  try {
    const res = await portalApi.getMemberDetail(member.id)
    memberDetail.value = res.data || null
  } catch (err) {
    detailError.value = err.message || t('portal.members.detailLoadFailed')
  } finally {
    loadingDetail.value = false
  }
}

async function submitMerge() {
  if (submittingAction.value) return
  submittingAction.value = true
  try {
    await portalApi.mergeMembers({ ...mergeForm })
    pushToast({
      title: t('notification.templates.membersMergedTitle'),
      message: t('portal.members.mergeSuccessMsg'),
      type: 'success',
    })
    pushNotification({
      type: 'system_announcement',
      category: 'system',
      tone: 'success',
      titleKey: 'notification.templates.membersMergedTitle',
      messageKey: 'notification.templates.membersMergedMsg',
      area: 'portal',
      section: 'members',
      refCode: 'MERGE',
    })
    mergeModalOpen.value = false
    await loadMembers()
    bumpSyncTick()
  } catch (err) {
    pushToast({ title: t('portal.members.mergeFailedTitle'), message: err.message, type: 'error' })
  } finally {
    submittingAction.value = false
  }
}

function exportMembersCsv() {
  exportRowsToCsv(
    'primera-members.csv',
    [
      { label: t('portal.members.csvCode'), key: 'member_code' },
      { label: t('portal.members.csvFullName'), key: 'full_name' },
      { label: t('portal.members.csvPhone'), key: 'phone' },
      { label: t('portal.members.csvTier'), key: 'tier' },
      { label: t('portal.members.csvAvailable'), key: 'available_points' },
      { label: t('portal.members.csvLocked'), key: 'locked_points' },
      { label: t('portal.members.csvSpent'), key: 'total_spent_vnd' },
    ],
    filteredMembers.value
  )
  pushToast({
    title: t('portal.members.csvExportedTitle'),
    message: t('portal.members.csvExportedMsg', { count: filteredMembers.value.length }),
    type: 'info',
  })
}
</script>

<template>
  <div class="page-stack">
    <PageHeader :title="t('portal.membersTitle')">
      <template #actions>
        <VButton
          variant="tertiary"
          size="sm"
          :icon="Download"
          :disabled="filteredMembers.length === 0"
          :label="t('common.exportCsv')"
          @click="exportMembersCsv()"
        />
        <VButton
          variant="secondary"
          size="sm"
          :icon="Sparkles"
          :label="t('portal.segmentBonusBtn')"
          @click="openSegmentBonus()"
        />
        <VButton
          variant="tertiary"
          size="sm"
          :icon="GitMerge"
          :label="t('portal.mergeBtn')"
          @click="openMergeModal()"
        />
        <VButton
          variant="primary"
          size="sm"
          uppercase
          :icon="UserPlus"
          :label="t('portal.addMemberBtn')"
          @click="openCreateMember()"
        />
      </template>
    </PageHeader>

    <!-- 4 Stat Cards -->
    <div class="fx-stat-grid">
      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--fox"><Users :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('portal.members.statMembers') }}</p>
          <div class="fx-stat-value">{{ formatNumber(memberStats.total) }}</div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--success"><ShieldCheck :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('portal.members.statConsented') }}</p>
          <div class="fx-stat-value">{{ formatNumber(memberStats.consented) }}</div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--warning"><Crown :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('portal.members.statVip') }}</p>
          <div class="fx-stat-value">{{ formatNumber(memberStats.vipCount) }}</div>
        </div>
      </div>

      <div class="fx-stat-card">
        <span class="fx-stat-icon tone--violet"><Coins :size="19" /></span>
        <div class="fx-stat-body">
          <p class="fx-stat-label">{{ t('portal.members.statAvailablePoints') }}</p>
          <div class="fx-stat-value">{{ formatNumber(memberStats.totalPoints) }}</div>
        </div>
      </div>
    </div>

    <CCard padding="flush">
      <template #toolbar>
        <div class="search-col">
          <VInput
            v-model="q"
            :prefix-icon="Search"
            clearable
            :loading="loading && Boolean(q.trim())"
            :suggestions="memberSuggestions"
            :placeholder="t('portal.membersSearch')"
            @select="onPickSuggestion"
          />
        </div>

        <div class="tier-col">
          <VSelect v-model="tier" :options="TIER_OPTIONS" />
        </div>

        <VButton
          v-if="hasFilter"
          variant="ghost"
          size="sm"
          :label="t('common.resetFilter')"
          @click="resetFilter()"
        />

        <div class="seg-pills">
          <VButton
            v-for="sp in SEGMENT_PILLS"
            :key="sp.key"
            variant="select"
            size="xs"
            :active="segmentFilter === sp.key"
            :label="sp.label"
            @click="segmentFilter = sp.key"
          />
        </div>

        <span class="fx-filter-count">
          {{ t('portal.members.countLabel', { count: filteredMembers.length }) }}
        </span>
      </template>

      <AsyncStateBlock
        v-if="loading || loadError || filteredMembers.length === 0"
        :loading="loading"
        :error="loadError"
        :empty="filteredMembers.length === 0"
        skeleton-variant="saas-table"
        :skeleton-count="5"
        :loading-text="t('portal.members.loading')"
        :empty-title="t('portal.members.empty')"
        @retry="loadMembers()"
      />

      <template v-else>
        <div class="data-table-wrap">
          <table class="data-table">
            <thead>
              <tr>
                <th class="col-idx">#</th>
                <th>{{ t('portal.members.colMember') }}</th>
                <th>{{ t('portal.members.colPhoneZalo') }}</th>
                <th>{{ t('portal.members.colTier') }}</th>
                <th class="col-right">{{ t('portal.members.colAvailable') }}</th>
                <th class="col-right">{{ t('portal.members.colLocked') }}</th>
                <th class="col-right">{{ t('portal.members.colSpent') }}</th>
                <th>{{ t('portal.members.colConsent') }}</th>
                <th class="col-right">{{ t('portal.members.colDetail') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="(m, idx) in pagedMembers" :key="m.id">
                <td class="col-idx">{{ (page - 1) * PAGE_SIZE + idx + 1 }}</td>
                <td>
                  <div class="fx-user-cell">
                    <span class="fx-avatar" :class="avatarToneClass(m.tier)">
                      {{ memberInitials(m.full_name) }}
                    </span>
                    <div>
                      <div class="cell-primary">{{ m.full_name }}</div>
                      <div class="mono cell-sub">{{ m.member_code }}</div>
                    </div>
                  </div>
                </td>
                <td>
                  <div class="mono">{{ m.phone || '—' }}</div>
                  <div v-if="m.zalo_user_id" class="cell-sub text-indigo">
                    {{ t('portal.members.zaloLinkedBadge') }}
                  </div>
                </td>
                <td>
                  <VStatus :tone="TIER_TONE[m.tier] || 'neutral'" size="xs">{{
                    getTierLabel(m.tier)
                  }}</VStatus>
                </td>
                <td class="mono col-right cell-primary">{{ formatNumber(m.available_points) }}</td>
                <td class="mono col-right text-amber">{{ formatNumber(m.locked_points) }}</td>
                <td class="mono col-right">{{ formatCurrency(m.total_spent_vnd) }}</td>
                <td>
                  <VStatus :tone="m.consent_accepted_at ? 'success' : 'warning'" size="xs" dot>
                    {{
                      m.consent_accepted_at
                        ? t('portal.members.consentYes')
                        : t('portal.members.consentNo')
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
                      :aria-label="t('portal.members.editAria')"
                      @click="openEditMember(m)"
                    />
                    <VButton
                      variant="secondary"
                      size="xs"
                      :icon="Eye"
                      :label="t('portal.members.viewProfileBtn')"
                      @click="openDetail(m)"
                    />
                  </div>
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <BasePagination
          :page="page"
          :total-items="filteredMembers.length"
          :page-size="PAGE_SIZE"
          @update:page="page = $event"
        />
      </template>
    </CCard>

    <!-- 360 Profile Modal -->
    <BaseModal
      :open="detailModalOpen"
      :title="t('portal.members.profileTitle', { name: memberDetail?.member?.full_name || '' })"
      width="61.4286rem"
      @close="detailModalOpen = false"
    >
      <AsyncStateBlock
        v-if="loadingDetail || detailError"
        :loading="loadingDetail"
        :error="detailError"
        :loading-text="t('portal.members.loadingProfile')"
        @retry="detailModalOpen = false"
      />
      <div v-else-if="memberDetail" class="form-stack">
        <div class="profile-hero">
          <span class="fx-avatar fx-avatar--lg" :class="avatarToneClass(memberDetail.member.tier)">
            {{ memberInitials(memberDetail.member.full_name) }}
          </span>
          <div class="profile-hero-copy">
            <div class="profile-hero-name">{{ memberDetail.member.full_name }}</div>
            <div class="profile-hero-meta mono">
              <span>{{ memberDetail.member.member_code }}</span>
              <span>·</span>
              <span>{{ memberDetail.member.phone || '—' }}</span>
              <span v-if="memberDetail.member.zalo_user_id"
                >· {{ t('portal.members.zaloLinkedBadge') }}</span
              >
            </div>
          </div>
          <VStatus :tone="TIER_TONE[memberDetail.member.tier] || 'neutral'" size="md">
            {{ getTierLabel(memberDetail.member.tier) }}
          </VStatus>
        </div>

        <div class="prof-grid">
          <div class="prof-box">
            <div class="cell-sub">{{ t('portal.members.boxAvailable') }}</div>
            <div class="mono prof-val text-emerald">
              {{ formatNumber(memberDetail.member.available_points) }}
            </div>
          </div>
          <div class="prof-box">
            <div class="cell-sub">{{ t('portal.members.boxLocked') }}</div>
            <div class="mono prof-val text-amber">
              {{ formatNumber(memberDetail.member.locked_points) }}
            </div>
          </div>
          <div class="prof-box">
            <div class="cell-sub">{{ t('portal.members.boxSpent') }}</div>
            <div class="mono prof-val text-indigo">
              {{ formatCurrency(memberDetail.member.total_spent_vnd) }}
            </div>
          </div>
          <div class="prof-box">
            <div class="cell-sub">{{ t('portal.members.boxConsent') }}</div>
            <div class="mono prof-val">
              {{ formatDateTime(memberDetail.member.consent_accepted_at) }}
            </div>
          </div>
        </div>

        <CCard :title="t('portal.members.pointsHistoryCard')" padding="flush">
          <LedgerTable :entries="memberDetail.ledger || []" :show-member="false" :page-size="6" />
        </CCard>
      </div>
    </BaseModal>

    <!-- Merge Duplicate Members Modal -->
    <BaseModal
      :open="mergeModalOpen"
      :title="t('portal.members.mergeModalTitle')"
      @close="mergeModalOpen = false"
    >
      <div class="form-stack">
        <div>
          <label class="field-label">{{ t('portal.members.mergeSourceLabel') }}</label>
          <VSelect
            v-model="mergeForm.source_member_id"
            :options="mergeMemberOptions"
            searchable
            :placeholder="t('portal.members.mergeSourcePlaceholder')"
          />
        </div>
        <div>
          <label class="field-label">{{ t('portal.members.mergeTargetLabel') }}</label>
          <VSelect
            v-model="mergeForm.target_member_id"
            :options="mergeMemberOptions"
            searchable
            :placeholder="t('portal.members.mergeTargetPlaceholder')"
          />
        </div>
        <div>
          <label class="field-label">{{ t('common.reason') }}</label>
          <VTextarea v-model="mergeForm.reason" :rows="2" />
        </div>
      </div>
      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="mergeModalOpen = false"
        />
        <VButton
          variant="primary"
          size="sm"
          :loading="submittingAction"
          :label="t('portal.members.mergeConfirmBtn')"
          @click="submitMerge()"
        />
      </template>
    </BaseModal>

    <!-- Create / Edit Member Modal -->
    <BaseModal
      :open="memberModalOpen"
      :title="
        editingMemberId ? t('portal.members.editModalTitle') : t('portal.members.addModalTitle')
      "
      width="31.4286rem"
      @close="memberModalOpen = false"
    >
      <div class="form-stack">
        <div>
          <label class="field-label">{{ t('portal.members.fullNameLabel') }}</label>
          <VInput
            v-model="memberForm.full_name"
            :placeholder="t('portal.members.fullNamePlaceholder')"
          />
        </div>
        <div>
          <label class="field-label">{{ t('common.phone') }}</label>
          <VInput v-model="memberForm.phone" mono placeholder="0909..." />
        </div>
        <div>
          <label class="field-label">{{ t('portal.members.tierLabel') }}</label>
          <VSelect v-model="memberForm.tier" :options="MEMBER_TIER_EDIT_OPTIONS" />
        </div>
      </div>
      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="memberModalOpen = false"
        />
        <VButton
          variant="primary"
          size="sm"
          :loading="submittingAction"
          :label="t('portal.members.saveMemberBtn')"
          @click="submitMemberForm()"
        />
      </template>
    </BaseModal>

    <!-- Targeted Segment Bonus Modal -->
    <BaseModal
      :open="segmentBonusOpen"
      :title="t('portal.members.segmentModalTitle')"
      width="32.8571rem"
      @close="segmentBonusOpen = false"
    >
      <div class="form-stack">
        <div>
          <label class="field-label">{{ t('portal.members.segmentTargetLabel') }}</label>
          <VSelect v-model="segmentBonusForm.segment" :options="SEGMENT_BONUS_OPTIONS" />
        </div>
        <div>
          <label class="field-label">{{ t('portal.members.segmentPointsLabel') }}</label>
          <VInput v-model="segmentBonusForm.bonus_points" type="number" :min="1" :step="50" mono />
        </div>
        <div>
          <label class="field-label">{{ t('portal.members.segmentReasonLabel') }}</label>
          <VTextarea v-model="segmentBonusForm.reason" :rows="2" />
        </div>
      </div>
      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="segmentBonusOpen = false"
        />
        <VButton
          variant="primary"
          size="sm"
          uppercase
          :icon="Sparkles"
          :loading="submittingAction"
          :label="t('portal.members.grantNowBtn')"
          @click="submitSegmentBonus()"
        />
      </template>
    </BaseModal>
  </div>
</template>

<style scoped>
.search-col {
  flex: 1;
  min-width: 15.7143rem;
  max-width: 25.7143rem;
}

.tier-col {
  width: 12.1429rem;
}

.seg-pills {
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
  flex-wrap: wrap;
}

.justify-end {
  justify-content: flex-end;
}

.profile-hero {
  display: flex;
  align-items: center;
  gap: 1rem;
  padding: 1rem 1.1429rem;
  border-radius: 1rem;
  background: var(--bg-canvas);
  border: 0.1429rem solid var(--border-subtle);
  flex-wrap: wrap;
}

.profile-hero-copy {
  flex: 1;
  min-width: 0;
}

.profile-hero-name {
  font-size: 1.1429rem;
  font-weight: 800;
  color: var(--text-primary);
}

.profile-hero-meta {
  display: flex;
  align-items: center;
  gap: 0.4286rem;
  flex-wrap: wrap;
  font-size: 0.8571rem;
  color: var(--text-muted);
  margin-top: 0.2143rem;
}

.prof-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(11.7857rem, 1fr));
  gap: 0.7143rem;
}

.prof-box {
  background: var(--bg-canvas);
  border: 0.1429rem solid var(--border-subtle);
  border-radius: 0.8571rem;
  padding: 0.7857rem 1rem;
}

.prof-val {
  font-size: 1.0357rem;
  font-weight: 800;
  margin-top: 0.2857rem;
}

@media (max-width: 40rem) {
  .search-col,
  .tier-col {
    width: 100%;
    max-width: 100%;
  }
}
</style>
