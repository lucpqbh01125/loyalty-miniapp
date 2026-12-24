<script setup>
import { computed, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import {
  ArrowUpRight,
  BarChart3,
  Building2,
  Coins,
  Layers,
  PlugZap,
  RefreshCw,
  ShieldCheck,
  TrendingUp,
  Users,
} from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import WorkspaceHeroBanner from '@/components/base/WorkspaceHeroBanner.vue'
import { CCard, VButton, VStatus } from '@/components/ui'
import { platformApi } from '@/api'
import { POS_VENDORS, getPlanLabel, getPosVendorLabel } from '@/constants'
import { useI18n } from '@/i18n'
import { formatCurrency, formatNumber } from '@/composables/useFormat'
import { inspectTenantWorkspace, workspaceStore } from '@/stores/workspace.store'
import { pendingEnterpriseRequests } from '@/stores/enterpriseRequest.store'
import { pushToast } from '@/stores/toast.store'

const router = useRouter()
const { t } = useI18n()

const overview = ref(null)
const loading = ref(false)
const loadError = ref('')

async function loadOverview() {
  loading.value = true
  loadError.value = ''
  try {
    const res = await platformApi.getOverview()
    overview.value = res.data || null
  } catch (err) {
    loadError.value = err.message || t('platform.overview.loadFailed')
  } finally {
    loading.value = false
  }
}

watch(
  () => workspaceStore.syncTick,
  () => {
    loadOverview()
  },
  { immediate: true }
)

const kpis = computed(() => overview.value?.kpis || {})
const tenants = computed(() => overview.value?.tenants || [])
const planDistribution = computed(() => overview.value?.plan_distribution || [])
const dailyChart = computed(() => overview.value?.daily_chart || [])

const vendorStatsMap = computed(() => {
  const map = new Map()
  for (const row of overview.value?.vendor_breakdown || []) {
    map.set(row.vendor, row)
  }
  return map
})

const maxChartVal = computed(() => {
  const max = dailyChart.value.reduce(
    (m, r) => Math.max(m, Number(r.points_earned || 0), Number(r.points_redeemed || 0)),
    10
  )
  return max || 10
})

function barHeightPct(val) {
  const n = Number(val || 0)
  if (n <= 0) return '0.4286rem'
  const pct = Math.max(8, Math.min(92, Math.round((n / maxChartVal.value) * 92)))
  return `${pct}%`
}

function goSection(sec) {
  workspaceStore.platformSection = sec
}

async function openTenantPortal(tenant) {
  if (!tenant.is_active) {
    pushToast({
      title: t('platform.tenants.suspendedHintTitle'),
      message: t('platform.tenants.suspendedHintMsg'),
      type: 'warning',
    })
    return
  }
  const ok = await inspectTenantWorkspace(tenant.id, 'overview')
  if (ok) {
    router.push('/portal')
  }
}
</script>

<template>
  <div class="page-stack">
    <PageHeader :title="t('platform.overview.title')" :subtitle="t('platform.overview.subtitle')">
      <template #badge>
        <VStatus tone="indigo" size="sm" dot>{{ t('platform.masterControlBadge') }}</VStatus>
      </template>
      <template #actions>
        <VButton
          variant="tertiary"
          size="sm"
          :icon="RefreshCw"
          :loading="loading"
          :label="t('common.refresh')"
          @click="loadOverview()"
        />
        <VButton
          variant="primary"
          size="sm"
          :icon="Building2"
          :label="t('platform.overview.manageTenantsBtn')"
          @click="goSection('tenants')"
        />
      </template>
    </PageHeader>

    <WorkspaceHeroBanner
      :title="t('platform.overview.heroTitle')"
      :subtitle="t('platform.overview.heroSubtitle')"
      :secondary-action-label="t('platform.overview.heroPosHubBtn')"
      :secondary-action-icon="PlugZap"
      :primary-action-label="t('platform.overview.heroTenantsBtn')"
      :primary-action-icon="Building2"
      @secondary="goSection('pos_hub')"
      @primary="goSection('tenants')"
    />

    <CCard
      v-if="pendingEnterpriseRequests.length > 0"
      tone="fox"
      padding="sm"
    >
      <div class="pending-banner-row">
        <div class="pending-banner-copy">
          <VStatus tone="orange" size="xs" dot>
            {{
              t('platform.tenants.pendingRequestsBadge', {
                count: pendingEnterpriseRequests.length,
              })
            }}
          </VStatus>
          <span class="pending-banner-text">
            {{
              t('platform.tenants.pendingBannerDesc', {
                count: pendingEnterpriseRequests.length,
              })
            }}
          </span>
        </div>
        <VButton
          variant="primary"
          size="xs"
          :icon="Building2"
          :label="t('platform.tenants.reviewQueueBtn')"
          @click="goSection('tenants')"
        />
      </div>
    </CCard>

    <AsyncStateBlock
      v-if="(loading && !overview) || (loadError && !overview)"
      :loading="loading"
      :error="loadError"
      skeleton-variant="saas-overview"
      :loading-text="t('platform.overview.loading')"
      @retry="loadOverview()"
    />

    <template v-else-if="overview">
      <!-- 4 Global Ecosystem KPIs -->
      <div class="fx-stat-grid">
        <button
          type="button"
          class="fx-stat-card fx-stat-card--clickable"
          @click="goSection('tenants')"
        >
          <span class="fx-stat-icon tone--violet"><Building2 :size="20" /></span>
          <div class="fx-stat-body">
            <p class="fx-stat-label">{{ t('platform.overview.kpiTenants') }}</p>
            <div class="fx-stat-value">{{ formatNumber(kpis.total_tenants) }}</div>
            <div class="fx-stat-sub">
              {{
                t('platform.overview.kpiTenantsSub', {
                  active: formatNumber(kpis.active_tenants),
                  suspended: formatNumber(kpis.suspended_tenants),
                })
              }}
            </div>
          </div>
        </button>

        <button
          type="button"
          class="fx-stat-card fx-stat-card--clickable"
          @click="goSection('pos_hub')"
        >
          <span class="fx-stat-icon tone--success"><PlugZap :size="20" /></span>
          <div class="fx-stat-body">
            <p class="fx-stat-label">{{ t('platform.overview.kpiPosConnectors') }}</p>
            <div class="fx-stat-value">{{ formatNumber(kpis.active_pos_connectors) }}</div>
            <div class="fx-stat-sub">
              {{
                t('platform.overview.kpiPosSub', {
                  orders: formatNumber(kpis.total_synced_pos_orders),
                })
              }}
            </div>
          </div>
        </button>

        <div class="fx-stat-card">
          <span class="fx-stat-icon tone--fox"><Users :size="20" /></span>
          <div class="fx-stat-body">
            <p class="fx-stat-label">{{ t('platform.overview.kpiMembers') }}</p>
            <div class="fx-stat-value">{{ formatNumber(kpis.total_members) }}</div>
            <div class="fx-stat-sub">
              {{
                t('platform.overview.kpiBranchesSub', {
                  stores: formatNumber(kpis.active_stores),
                })
              }}
            </div>
          </div>
        </div>

        <div class="fx-stat-card">
          <span class="fx-stat-icon tone--info"><TrendingUp :size="20" /></span>
          <div class="fx-stat-body">
            <p class="fx-stat-label">{{ t('platform.overview.kpiGmv') }}</p>
            <div class="fx-stat-value">{{ formatCurrency(kpis.total_revenue_vnd) }}</div>
            <div class="fx-stat-sub">
              {{
                t('platform.overview.kpiPointsSub', {
                  points: formatNumber(kpis.total_circulating_points),
                })
              }}
            </div>
          </div>
        </div>
      </div>

      <!-- Mid Row: 7-Day Cross-Tenant Chart + Plan & Multi-POS Breakdown -->
      <div class="platform-mid-grid">
        <CCard :title="t('platform.overview.chart7dTitle')" :icon="BarChart3" tone="fox">
          <div class="chart-legend">
            <span class="leg-item">
              <span class="leg-dot leg-earn" />
              <span>{{ t('portal.overview.legendEarned') }}</span>
            </span>
            <span class="leg-item">
              <span class="leg-dot leg-redeem" />
              <span>{{ t('portal.overview.legendRedeemed') }}</span>
            </span>
          </div>

          <div class="bar-chart">
            <div v-for="d in dailyChart" :key="d.day" class="bar-col">
              <div class="bar-pair">
                <div class="bar-wrap">
                  <span v-if="Number(d.points_earned) > 0" class="bar-val mono">
                    {{ formatNumber(d.points_earned) }}
                  </span>
                  <div class="bar earn" :style="{ height: barHeightPct(d.points_earned) }" />
                </div>
                <div class="bar-wrap">
                  <span v-if="Number(d.points_redeemed) > 0" class="bar-val mono">
                    {{ formatNumber(d.points_redeemed) }}
                  </span>
                  <div class="bar redeem" :style="{ height: barHeightPct(d.points_redeemed) }" />
                </div>
              </div>
              <div class="bar-day mono">{{ d.day }}</div>
            </div>
          </div>
        </CCard>

        <CCard :title="t('platform.overview.planAndPosTitle')" :icon="Layers" tone="violet">
          <div class="side-stack">
            <div class="plan-dist-grid">
              <div v-for="item in planDistribution" :key="item.plan" class="plan-pill-card">
                <VStatus
                  :tone="
                    item.plan === 'ENTERPRISE'
                      ? 'indigo'
                      : item.plan === 'BUSINESS'
                        ? 'orange'
                        : 'neutral'
                  "
                  size="xs"
                >
                  {{ getPlanLabel(item.plan) }}
                </VStatus>
                <div class="plan-pill-count mono">{{ formatNumber(item.count) }}</div>
              </div>
            </div>

            <div class="vendor-mini-title">{{ t('platform.overview.multiPosEcosystemLabel') }}</div>
            <div class="vendor-chip-grid">
              <div v-for="vendor in POS_VENDORS" :key="vendor.code" class="vendor-chip">
                <span class="vendor-chip-name">{{ getPosVendorLabel(vendor.code) }}</span>
                <span class="vendor-chip-count mono">
                  {{ formatNumber(vendorStatsMap.get(vendor.code)?.active_count || 0) }}
                </span>
              </div>
            </div>

            <VButton
              variant="secondary"
              size="sm"
              :icon="PlugZap"
              :label="t('platform.overview.openPosHubBtn')"
              @click="goSection('pos_hub')"
            />
          </div>
        </CCard>
      </div>

      <!-- Tenant Leaderboard Table -->
      <CCard
        :title="t('platform.overview.leaderboardTitle')"
        :icon="ShieldCheck"
        tone="info"
        padding="flush"
      >
        <template #actions>
          <VStatus tone="info" size="xs">
            {{ t('platform.overview.tenantsCountBadge', { count: tenants.length }) }}
          </VStatus>
        </template>

        <AsyncStateBlock
          v-if="tenants.length === 0"
          empty
          :empty-title="t('platform.tenants.emptyTitle')"
        />

        <div v-else class="data-table-wrap">
          <table class="data-table">
            <thead>
              <tr>
                <th>{{ t('platform.tenants.colTenant') }}</th>
                <th>{{ t('platform.tenants.colPlan') }}</th>
                <th class="col-right">{{ t('platform.tenants.colBranches') }}</th>
                <th class="col-right">{{ t('platform.tenants.colPosConnectors') }}</th>
                <th class="col-right">{{ t('platform.tenants.colMembers') }}</th>
                <th class="col-right">{{ t('platform.tenants.colRevenue') }}</th>
                <th class="col-right">{{ t('platform.tenants.colPoints') }}</th>
                <th>{{ t('common.status') }}</th>
                <th class="col-right">{{ t('common.actions') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="tn in tenants" :key="tn.id">
                <td>
                  <div class="tenant-cell">
                    <span
                      class="tenant-swatch"
                      :style="{
                        background: tn.whitelabel_config?.primary_color || 'var(--primary-600)',
                      }"
                    />
                    <div>
                      <div class="cell-primary">{{ tn.name }}</div>
                      <div class="cell-sub mono">{{ tn.code }}</div>
                    </div>
                  </div>
                </td>
                <td>
                  <VStatus
                    :tone="
                      tn.saas_plan === 'ENTERPRISE'
                        ? 'indigo'
                        : tn.saas_plan === 'BUSINESS'
                          ? 'orange'
                          : 'neutral'
                    "
                    size="xs"
                  >
                    {{ getPlanLabel(tn.saas_plan) }}
                  </VStatus>
                </td>
                <td class="mono col-right">
                  {{ formatNumber(tn.active_stores_count) }} /
                  {{ formatNumber(tn.effective_max_stores) }}
                </td>
                <td class="mono col-right">
                  {{ formatNumber(tn.pos_connectors_count) }}
                </td>
                <td class="mono col-right">{{ formatNumber(tn.members_count) }}</td>
                <td class="mono col-right cell-primary text-emerald">
                  {{ formatCurrency(tn.revenue_vnd) }}
                </td>
                <td class="mono col-right">
                  <span class="pts-inline">
                    <Coins :size="12" />
                    {{ formatNumber(tn.circulating_points) }}
                  </span>
                </td>
                <td>
                  <VStatus :tone="tn.is_active ? 'success' : 'danger'" size="xs" dot>
                    {{
                      tn.is_active ? t('common.active') : t('platform.tenants.statusSuspended')
                    }}
                  </VStatus>
                </td>
                <td class="col-right">
                  <VButton
                    variant="tertiary"
                    size="xs"
                    :disabled="!tn.is_active"
                    :icon="ArrowUpRight"
                    icon-position="right"
                    :label="t('platform.tenants.inspectBtn')"
                    @click="openTenantPortal(tn)"
                  />
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </CCard>
    </template>
  </div>
</template>

<style scoped>
.platform-mid-grid {
  display: grid;
  grid-template-columns: minmax(0, 1.45fr) minmax(20rem, 1fr);
  gap: var(--space-4);
  align-items: stretch;
}

.chart-legend {
  display: flex;
  align-items: center;
  gap: 1rem;
  margin-bottom: 0.8571rem;
  font-size: 0.8571rem;
  color: var(--text-secondary);
}

.leg-item {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
}

.leg-dot {
  width: 0.6429rem;
  height: 0.6429rem;
  border-radius: 999rem;
}

.leg-earn {
  background: var(--primary-500);
}

.leg-redeem {
  background: var(--sky-500);
}

.bar-chart {
  display: grid;
  grid-template-columns: repeat(7, minmax(0, 1fr));
  gap: 0.5714rem;
  height: 14.2857rem;
  align-items: end;
  padding-top: 1rem;
}

.bar-col {
  height: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: flex-end;
  gap: 0.4286rem;
}

.bar-pair {
  flex: 1;
  width: 100%;
  display: flex;
  align-items: flex-end;
  justify-content: center;
  gap: 0.2857rem;
}

.bar-wrap {
  height: 100%;
  width: 1.2857rem;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: flex-end;
  gap: 0.2143rem;
}

.bar-val {
  font-size: 0.7143rem;
  font-weight: 700;
  color: var(--text-muted);
}

.bar {
  width: 100%;
  border-radius: 0.3571rem 0.3571rem 0.1429rem 0.1429rem;
  min-height: 0.4286rem;
}

.bar.earn {
  background: var(--primary-500);
}

.bar.redeem {
  background: var(--sky-500);
}

.bar-day {
  font-size: 0.7857rem;
  color: var(--text-muted);
}

.side-stack {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.plan-dist-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.5714rem;
}

.plan-pill-card {
  padding: 0.7143rem;
  border-radius: var(--radius-md);
  border: 0.1071rem solid var(--border-subtle);
  background: var(--bg-canvas);
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.4286rem;
}

.plan-pill-count {
  font-size: 1.4286rem;
  font-weight: 800;
  color: var(--text-primary);
}

.vendor-mini-title {
  font-size: 0.8571rem;
  font-weight: 700;
  color: var(--text-secondary);
}

.vendor-chip-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.4286rem;
}

.vendor-chip {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0.4286rem 0.6429rem;
  border-radius: var(--radius-sm);
  border: 0.0714rem solid var(--border-color);
  background: var(--bg-canvas);
  font-size: 0.8214rem;
}

.vendor-chip-name {
  font-weight: 600;
  color: var(--text-primary);
}

.vendor-chip-count {
  font-weight: 800;
  color: var(--primary-600);
}

.tenant-cell {
  display: inline-flex;
  align-items: center;
  gap: 0.6429rem;
}

.tenant-swatch {
  width: 0.8571rem;
  height: 0.8571rem;
  border-radius: 999rem;
  flex-shrink: 0;
}

.pts-inline {
  display: inline-flex;
  align-items: center;
  gap: 0.2857rem;
}

.pending-banner-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
  flex-wrap: wrap;
}

.pending-banner-copy {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  flex-wrap: wrap;
  min-width: 0;
}

.pending-banner-text {
  font-size: var(--text-sm);
  font-weight: 600;
  color: var(--text-primary);
}

@media (max-width: 72rem) {
  .platform-mid-grid {
    grid-template-columns: 1fr;
  }
}
</style>
