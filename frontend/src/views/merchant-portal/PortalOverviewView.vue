<script setup>
import { computed, ref, watch } from 'vue'
import {
  AlertTriangle,
  ArrowRight,
  BarChart3,
  Bell,
  BookOpenCheck,
  Clock,
  Code2,
  Coins,
  Gift,
  Package,
  Palette,
  RefreshCw,
  Store,
  TrendingUp,
  Users,
} from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import WorkspaceHeroBanner from '@/components/base/WorkspaceHeroBanner.vue'
import LedgerTable from '@/components/shared/LedgerTable.vue'
import { CCard, VButton, VStatus } from '@/components/ui'
import { portalApi } from '@/api'
import { useI18n } from '@/i18n'
import { formatCurrency, formatNumber } from '@/composables/useFormat'
import { workspaceStore } from '@/stores/workspace.store'

const { locale, t } = useI18n()

const overview = ref(null)
const loading = ref(false)
const loadError = ref('')
const chartMode = ref('bar')
const hoveredIdx = ref(-1)

const todayLabel = computed(() => {
  try {
    return new Intl.DateTimeFormat(locale.value === 'en' ? 'en-US' : 'vi-VN', {
      day: '2-digit',
      month: '2-digit',
      year: 'numeric',
    }).format(new Date())
  } catch {
    return ''
  }
})

const quickLinks = computed(() => [
  { key: 'members', label: t('nav.members'), icon: Users, tone: 'fox', section: 'members' },
  {
    key: 'catalog',
    label: t('nav.catalogInventory'),
    icon: Package,
    tone: 'info',
    section: 'catalog_inventory',
  },
  {
    key: 'rewards',
    label: t('nav.rewardsCampaigns'),
    icon: Gift,
    tone: 'warning',
    section: 'rewards_campaigns',
  },
  {
    key: 'rules',
    label: t('nav.pointsRules'),
    icon: BookOpenCheck,
    tone: 'violet',
    section: 'points_rules',
  },
  {
    key: 'whitelabel',
    label: t('nav.whitelabel'),
    icon: Palette,
    tone: 'success',
    section: 'whitelabel',
  },
  {
    key: 'openapi',
    label: t('nav.apiAudit'),
    icon: Code2,
    tone: 'primary',
    section: 'api_audit',
  },
])

function navigateSection(section) {
  workspaceStore.portalSection = section
}

async function loadOverview() {
  if (!workspaceStore.activeTenantId) return
  loading.value = true
  loadError.value = ''
  try {
    const res = await portalApi.getOverview()
    overview.value = res.data || null
  } catch (err) {
    loadError.value = err.message || t('portal.overview.loadFailed')
  } finally {
    loading.value = false
  }
}

watch(
  [() => workspaceStore.activeTenantId, () => workspaceStore.syncTick],
  () => {
    loadOverview()
  },
  { immediate: true }
)

const dailyChart = computed(() => overview.value?.daily_chart || [])

const totalEarned7d = computed(() =>
  dailyChart.value.reduce((acc, row) => acc + Number(row.points_earned || 0), 0)
)

const totalRedeemed7d = computed(() =>
  dailyChart.value.reduce((acc, row) => acc + Number(row.points_redeemed || 0), 0)
)

const netPoints7d = computed(() => totalEarned7d.value - totalRedeemed7d.value)

const peakDay = computed(() => {
  let best = null
  for (const row of dailyChart.value) {
    const val = Number(row.points_earned || 0)
    if (!best || val > Number(best.points_earned || 0)) {
      best = row
    }
  }
  return best && Number(best.points_earned || 0) > 0 ? best : null
})

const maxChartVal = computed(() => {
  const max = dailyChart.value.reduce(
    (m, r) => Math.max(m, Number(r.points_earned || 0), Number(r.points_redeemed || 0)),
    10
  )
  return max || 10
})

const niceMaxVal = computed(() => {
  const raw = maxChartVal.value
  if (raw <= 10) return 10
  const mag = 10 ** Math.floor(Math.log10(raw))
  const norm = raw / mag
  const step = norm <= 1.2 ? 1.2 : norm <= 2 ? 2 : norm <= 2.5 ? 2.5 : norm <= 5 ? 5 : 10
  return Math.ceil((step * mag) / 10) * 10
})

const yTicks = computed(() => [
  niceMaxVal.value,
  Math.round(niceMaxVal.value * 0.66),
  Math.round(niceMaxVal.value * 0.33),
  0,
])

function barHeightPct(val) {
  const n = Number(val || 0)
  if (n <= 0) return '0.4286rem'
  const pct = Math.max(8, Math.min(86, Math.round((n / niceMaxVal.value) * 86)))
  return `${pct}%`
}

const SVG_W = 700
const SVG_H = 220
const PAD_L = 52
const PAD_R = 26
const PAD_T = 26
const PAD_B = 18
const PLOT_W = SVG_W - PAD_L - PAD_R
const PLOT_H = SVG_H - PAD_T - PAD_B
const BASE_Y = PAD_T + PLOT_H

function pointX(idx, len) {
  if (len <= 1) return PAD_L + PLOT_W / 2
  return Number((PAD_L + (idx / (len - 1)) * PLOT_W).toFixed(2))
}

function pointY(val) {
  const ratio = Math.max(0, Math.min(1, Number(val || 0) / niceMaxVal.value))
  return Number((BASE_Y - ratio * PLOT_H).toFixed(2))
}

const linePoints = computed(() => {
  const rows = dailyChart.value
  const len = rows.length
  return rows.map((row, idx) => ({
    day: row.day,
    earned: Number(row.points_earned || 0),
    redeemed: Number(row.points_redeemed || 0),
    x: pointX(idx, len),
    yEarn: pointY(row.points_earned),
    yRedeem: pointY(row.points_redeemed),
  }))
})

function buildMonotoneLinePath(coords) {
  if (coords.length === 0) return ''
  if (coords.length === 1) return `M ${coords[0].x} ${coords[0].y}`
  const n = coords.length
  const dxs = []
  const slopes = []
  for (let i = 0; i < n - 1; i++) {
    const dx = coords[i + 1].x - coords[i].x
    dxs.push(dx)
    slopes.push(dx === 0 ? 0 : (coords[i + 1].y - coords[i].y) / dx)
  }
  const tangents = new Array(n).fill(0)
  tangents[0] = slopes[0]
  tangents[n - 1] = slopes[n - 2]
  for (let i = 1; i < n - 1; i++) {
    if (slopes[i - 1] * slopes[i] <= 0) {
      tangents[i] = 0
    } else {
      tangents[i] = (slopes[i - 1] + slopes[i]) / 2
    }
  }
  let d = `M ${coords[0].x} ${coords[0].y}`
  for (let i = 0; i < n - 1; i++) {
    const dx = dxs[i]
    const c1x = Number((coords[i].x + dx / 3).toFixed(2))
    const c1y = Number(
      Math.max(PAD_T, Math.min(BASE_Y, coords[i].y + (tangents[i] * dx) / 3)).toFixed(2)
    )
    const c2x = Number((coords[i + 1].x - dx / 3).toFixed(2))
    const c2y = Number(
      Math.max(PAD_T, Math.min(BASE_Y, coords[i + 1].y - (tangents[i + 1] * dx) / 3)).toFixed(2)
    )
    d += ` C ${c1x} ${c1y}, ${c2x} ${c2y}, ${coords[i + 1].x} ${coords[i + 1].y}`
  }
  return d
}

const earnLinePath = computed(() =>
  buildMonotoneLinePath(linePoints.value.map((p) => ({ x: p.x, y: p.yEarn })))
)

const redeemLinePath = computed(() =>
  buildMonotoneLinePath(linePoints.value.map((p) => ({ x: p.x, y: p.yRedeem })))
)

const earnAreaPath = computed(() => {
  const pts = linePoints.value
  if (pts.length === 0) return ''
  return `${earnLinePath.value} L ${pts[pts.length - 1].x} ${BASE_Y} L ${pts[0].x} ${BASE_Y} Z`
})

const redeemAreaPath = computed(() => {
  const pts = linePoints.value
  if (pts.length === 0) return ''
  return `${redeemLinePath.value} L ${pts[pts.length - 1].x} ${BASE_Y} L ${pts[0].x} ${BASE_Y} Z`
})

const hoveredPoint = computed(() =>
  hoveredIdx.value >= 0 ? linePoints.value[hoveredIdx.value] || null : null
)
</script>

<template>
  <div class="page-stack">
    <PageHeader :title="t('portal.overviewTitle')">
      <template #badge>
        <VStatus v-if="todayLabel" tone="orange" size="sm">{{ todayLabel }}</VStatus>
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
      </template>
    </PageHeader>

    <WorkspaceHeroBanner
      :title="t('portal.heroTitle')"
      :subtitle="t('portal.heroSubtitle')"
      :secondary-action-label="t('portal.heroRulesBtn')"
      :secondary-action-icon="BookOpenCheck"
      :primary-action-label="t('portal.heroRewardsBtn')"
      :primary-action-icon="Gift"
      @secondary="navigateSection('points_rules')"
      @primary="navigateSection('rewards_campaigns')"
    />

    <AsyncStateBlock
      v-if="(loading && !overview) || (loadError && !overview)"
      :loading="loading"
      :error="loadError"
      skeleton-variant="saas-overview"
      :loading-text="t('portal.overview.loading')"
      @retry="loadOverview()"
    />

    <template v-else-if="overview">
      <!-- 4 Stat Cards -->
      <div class="fx-stat-grid">
        <button
          type="button"
          class="fx-stat-card fx-stat-card--clickable"
          @click="navigateSection('members')"
        >
          <span class="fx-stat-icon tone--fox">
            <Users :size="20" />
          </span>
          <div class="fx-stat-body">
            <p class="fx-stat-label">{{ t('portal.statMembers') }}</p>
            <div class="fx-stat-value">{{ formatNumber(overview.kpis?.total_members) }}</div>
          </div>
        </button>

        <button
          type="button"
          class="fx-stat-card fx-stat-card--clickable"
          @click="navigateSection('points_rules')"
        >
          <span class="fx-stat-icon tone--warning">
            <Coins :size="20" />
          </span>
          <div class="fx-stat-body">
            <p class="fx-stat-label">{{ t('portal.statCirculating') }}</p>
            <div class="fx-stat-value">{{ formatNumber(overview.kpis?.circulating_points) }}</div>
            <div class="fx-stat-sub">
              {{
                t('portal.overview.lockedSub', {
                  points: formatNumber(overview.kpis?.locked_points),
                })
              }}
            </div>
          </div>
        </button>

        <button
          type="button"
          class="fx-stat-card fx-stat-card--clickable"
          @click="navigateSection('rewards_campaigns')"
        >
          <span class="fx-stat-icon tone--success">
            <Gift :size="20" />
          </span>
          <div class="fx-stat-body">
            <p class="fx-stat-label">{{ t('portal.statRedeemed') }}</p>
            <div class="fx-stat-value">
              {{ formatNumber(overview.kpis?.confirmed_redemptions) }}
            </div>
          </div>
        </button>

        <div class="fx-stat-card">
          <span class="fx-stat-icon tone--info">
            <TrendingUp :size="20" />
          </span>
          <div class="fx-stat-body">
            <p class="fx-stat-label">{{ t('portal.statRevenue') }}</p>
            <div class="fx-stat-value">{{ formatCurrency(overview.kpis?.total_revenue_vnd) }}</div>
            <div class="fx-stat-sub">
              {{
                t('portal.overview.billsSub', {
                  count: formatNumber(overview.kpis?.completed_bills),
                })
              }}
            </div>
          </div>
        </div>
      </div>

      <!-- Compact 1-Line Quick Access Tiles -->
      <div class="fx-quick-grid">
        <button
          v-for="item in quickLinks"
          :key="item.key"
          type="button"
          class="fx-quick-card"
          @click="navigateSection(item.section)"
        >
          <span class="fx-quick-icon" :class="`tone--${item.tone}`">
            <component :is="item.icon" :size="17" />
          </span>
          <span class="fx-quick-title">{{ item.label }}</span>
        </button>
      </div>

      <!-- Chart + Stock Alerts -->
      <div class="mid-grid">
        <CCard
          :title="t('portal.chart7d')"
          :icon="chartMode === 'line' ? TrendingUp : BarChart3"
          tone="fox"
          class="chart-card"
        >
          <template #actions>
            <div class="chart-head-right">
              <div class="chart-legend">
                <span class="leg-item">
                  <span class="leg-dot earn" />
                  <strong class="mono">+{{ formatNumber(totalEarned7d) }}</strong>
                </span>
                <span class="leg-item">
                  <span class="leg-dot redeem" />
                  <strong class="mono">-{{ formatNumber(totalRedeemed7d) }}</strong>
                </span>
              </div>

              <div
                class="chart-mode-toggle"
                role="tablist"
                :aria-label="t('portal.overview.chartModeAria')"
              >
                <button
                  type="button"
                  role="tab"
                  class="mode-btn"
                  :class="{ active: chartMode === 'bar' }"
                  :aria-selected="chartMode === 'bar'"
                  @click="chartMode = 'bar'"
                >
                  <BarChart3 :size="14" />
                  <span>{{ t('portal.overview.chartModeBar') }}</span>
                </button>
                <button
                  type="button"
                  role="tab"
                  class="mode-btn"
                  :class="{ active: chartMode === 'line' }"
                  :aria-selected="chartMode === 'line'"
                  @click="chartMode = 'line'"
                >
                  <TrendingUp :size="14" />
                  <span>{{ t('portal.overview.chartModeLine') }}</span>
                </button>
              </div>
            </div>
          </template>

          <div class="chart-body-wrap">
            <!-- Mode 1: Full-Height Proportional Bar Chart -->
            <div v-if="chartMode === 'bar'" class="chart-canvas bar-chart-wrap">
              <div class="chart-yaxis mono" aria-hidden="true">
                <span v-for="(tick, tIdx) in yTicks" :key="tIdx">{{ formatNumber(tick) }}</span>
              </div>

              <div class="bar-chart">
                <div
                  v-for="(d, idx) in dailyChart"
                  :key="d.day"
                  class="bar-col"
                  :class="{ 'is-hovered': hoveredIdx === idx }"
                  @mouseenter="hoveredIdx = idx"
                  @mouseleave="hoveredIdx = -1"
                >
                  <div class="bar-pair">
                    <div class="bar-wrap">
                      <span v-if="Number(d.points_earned) > 0" class="bar-val mono">
                        {{ formatNumber(d.points_earned) }}
                      </span>
                      <div
                        class="bar earn"
                        :style="{ height: barHeightPct(d.points_earned) }"
                        :title="
                          t('portal.overview.tooltipEarn', {
                            points: formatNumber(d.points_earned),
                          })
                        "
                      />
                    </div>
                    <div class="bar-wrap">
                      <span v-if="Number(d.points_redeemed) > 0" class="bar-val mono">
                        {{ formatNumber(d.points_redeemed) }}
                      </span>
                      <div
                        class="bar redeem"
                        :style="{ height: barHeightPct(d.points_redeemed) }"
                        :title="
                          t('portal.overview.tooltipRedeem', {
                            points: formatNumber(d.points_redeemed),
                          })
                        "
                      />
                    </div>
                  </div>
                  <div class="bar-day mono">{{ d.day }}</div>
                </div>
              </div>
            </div>

            <!-- Mode 2: Smooth Area + Line Chart -->
            <div v-else class="chart-canvas line-chart-wrap">
              <div class="line-status-bar">
                <span v-if="hoveredPoint" class="line-hover-pill mono">
                  <strong>{{ hoveredPoint.day }}</strong>
                  <span class="text-fox">+{{ formatNumber(hoveredPoint.earned) }}</span>
                  <span>/</span>
                  <span class="text-sky">-{{ formatNumber(hoveredPoint.redeemed) }}</span>
                </span>
                <span v-else class="line-hover-hint">
                  <span class="leg-dot earn" />
                  <span>{{ t('portal.overview.legendEarned') }}</span>
                  <span class="leg-dot redeem" />
                  <span>{{ t('portal.overview.legendRedeemed') }}</span>
                </span>
              </div>

              <svg
                class="line-svg"
                :viewBox="`0 0 ${SVG_W} ${SVG_H}`"
                preserveAspectRatio="xMidYMid meet"
                role="img"
                :aria-label="t('portal.chart7d')"
              >
                <defs>
                  <linearGradient id="ovEarnAreaGrad" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0%" stop-color="var(--primary-500)" stop-opacity="0.3" />
                    <stop offset="100%" stop-color="var(--primary-500)" stop-opacity="0.02" />
                  </linearGradient>
                  <linearGradient id="ovRedeemAreaGrad" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0%" stop-color="var(--sky-500)" stop-opacity="0.24" />
                    <stop offset="100%" stop-color="var(--sky-500)" stop-opacity="0.02" />
                  </linearGradient>
                </defs>

                <!-- Horizontal gridlines & Y ticks -->
                <g v-for="(tick, tIdx) in yTicks" :key="`grid-${tIdx}`">
                  <line
                    :x1="PAD_L"
                    :x2="SVG_W - PAD_R"
                    :y1="pointY(tick)"
                    :y2="pointY(tick)"
                    stroke="var(--border-color)"
                    stroke-width="1"
                    :stroke-dasharray="tick === 0 ? undefined : '4 4'"
                  />
                  <text
                    :x="PAD_L - 8"
                    :y="pointY(tick) + 4"
                    text-anchor="end"
                    fill="var(--text-muted)"
                    font-size="11"
                    font-weight="700"
                  >
                    {{ formatNumber(tick) }}
                  </text>
                </g>

                <!-- Vertical hover guide -->
                <line
                  v-if="hoveredPoint"
                  :x1="hoveredPoint.x"
                  :x2="hoveredPoint.x"
                  :y1="PAD_T"
                  :y2="BASE_Y"
                  stroke="var(--primary-300)"
                  stroke-width="1.5"
                  stroke-dasharray="3 3"
                />

                <!-- Area fills -->
                <path v-if="earnAreaPath" :d="earnAreaPath" fill="url(#ovEarnAreaGrad)" />
                <path v-if="redeemAreaPath" :d="redeemAreaPath" fill="url(#ovRedeemAreaGrad)" />

                <!-- Smooth curves -->
                <path
                  v-if="earnLinePath"
                  :d="earnLinePath"
                  fill="none"
                  stroke="var(--primary-600)"
                  stroke-width="3"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                />
                <path
                  v-if="redeemLinePath"
                  :d="redeemLinePath"
                  fill="none"
                  stroke="var(--sky-600)"
                  stroke-width="3"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                />

                <!-- Data points & value labels -->
                <g v-for="(pt, idx) in linePoints" :key="pt.day">
                  <circle
                    :cx="pt.x"
                    :cy="pt.yEarn"
                    :r="hoveredIdx === idx ? 6 : 4.5"
                    fill="var(--bg-surface)"
                    stroke="var(--primary-600)"
                    stroke-width="2.5"
                  />
                  <text
                    v-if="pt.earned > 0"
                    :x="pt.x"
                    :y="Math.max(14, pt.yEarn - 10)"
                    text-anchor="middle"
                    fill="var(--primary-700)"
                    font-size="11"
                    font-weight="800"
                  >
                    {{ formatNumber(pt.earned) }}
                  </text>

                  <circle
                    :cx="pt.x"
                    :cy="pt.yRedeem"
                    :r="hoveredIdx === idx ? 6 : 4.5"
                    fill="var(--bg-surface)"
                    stroke="var(--sky-600)"
                    stroke-width="2.5"
                  />
                  <text
                    v-if="pt.redeemed > 0"
                    :x="pt.x"
                    :y="
                      Math.abs(pt.yRedeem - pt.yEarn) < 18
                        ? Math.min(BASE_Y - 4, pt.yRedeem + 16)
                        : Math.max(14, pt.yRedeem - 10)
                    "
                    text-anchor="middle"
                    fill="var(--sky-700)"
                    font-size="11"
                    font-weight="800"
                  >
                    {{ formatNumber(pt.redeemed) }}
                  </text>

                  <!-- Wide interactive column hit area -->
                  <rect
                    :x="pt.x - PLOT_W / Math.max(2, linePoints.length * 2)"
                    :y="PAD_T"
                    :width="PLOT_W / Math.max(1, linePoints.length)"
                    :height="PLOT_H"
                    fill="transparent"
                    class="line-hit"
                    @mouseenter="hoveredIdx = idx"
                    @mouseleave="hoveredIdx = -1"
                  />
                </g>
              </svg>

              <div class="line-xaxis mono">
                <span
                  v-for="(pt, idx) in linePoints"
                  :key="`x-${pt.day}`"
                  class="line-xday"
                  :class="{ active: hoveredIdx === idx }"
                  @mouseenter="hoveredIdx = idx"
                  @mouseleave="hoveredIdx = -1"
                >
                  {{ pt.day }}
                </span>
              </div>
            </div>

            <!-- Compact 7-day Summary Footer Strip -->
            <div class="chart-summary-strip">
              <div class="summary-chip">
                <span class="leg-dot earn" />
                <span class="summary-lbl">{{ t('portal.overview.legendEarned') }}</span>
                <strong class="mono text-fox">
                  +{{ formatNumber(totalEarned7d) }} {{ t('common.pointsShort') }}
                </strong>
              </div>
              <div class="summary-chip">
                <span class="leg-dot redeem" />
                <span class="summary-lbl">{{ t('portal.overview.legendRedeemed') }}</span>
                <strong class="mono text-sky">
                  -{{ formatNumber(totalRedeemed7d) }} {{ t('common.pointsShort') }}
                </strong>
              </div>
              <div class="summary-chip summary-chip--accent">
                <span v-if="peakDay" class="mono">
                  {{
                    t('portal.overview.peakDayLabel', {
                      day: peakDay.day,
                      points: formatNumber(peakDay.points_earned),
                    })
                  }}
                </span>
                <span v-else class="mono">
                  {{ t('portal.overview.netPoints7d') }}:
                  {{ netPoints7d >= 0 ? '+' : '' }}{{ formatNumber(netPoints7d) }}
                </span>
              </div>
            </div>
          </div>
        </CCard>

        <CCard :title="t('portal.lowStockTitle')" :icon="Bell" tone="warning" padding="sm">
          <template #actions>
            <VStatus
              :tone="(overview.low_stock_alerts || []).length > 0 ? 'danger' : 'success'"
              size="xs"
            >
              {{
                t('portal.overview.alertItemsCount', {
                  count: (overview.low_stock_alerts || []).length,
                })
              }}
            </VStatus>
          </template>

          <AsyncStateBlock
            v-if="(overview.low_stock_alerts || []).length === 0"
            empty
            :empty-title="t('portal.overview.stockHealthy')"
          />
          <div v-else class="alert-list">
            <div
              v-for="al in overview.low_stock_alerts"
              :key="`${al.kind}-${al.code}`"
              class="alert-row"
              :class="{ 'is-critical': al.remaining <= 5 }"
            >
              <span class="alert-ico" :class="al.remaining <= 5 ? 'tone--danger' : 'tone--warning'">
                <AlertTriangle :size="14" />
              </span>
              <div class="alert-copy">
                <div class="cell-primary alert-name">{{ al.name }}</div>
                <div class="mono cell-sub">{{ al.code }}</div>
              </div>
              <VStatus :tone="al.remaining <= 5 ? 'danger' : 'warning'" size="xs">
                {{ t('portal.overview.remainingBadge', { count: al.remaining }) }}
              </VStatus>
            </div>
          </div>
        </CCard>
      </div>

      <!-- Branch Revenue & Loyalty Breakdown -->
      <CCard
        v-if="(overview.store_breakdown || []).length > 0"
        :title="t('portal.branchPerfTitle')"
        :icon="Store"
        tone="success"
        padding="flush"
      >
        <template #actions>
          <VStatus tone="success" size="xs">
            {{
              t('portal.overview.openShiftsBadge', {
                count: formatNumber(overview.kpis?.open_shifts_count || 0),
              })
            }}
          </VStatus>
        </template>

        <div class="data-table-wrap">
          <table class="data-table">
            <thead>
              <tr>
                <th>{{ t('portal.overview.colBranchCode') }}</th>
                <th>{{ t('portal.overview.colBranchName') }}</th>
                <th class="col-right">{{ t('portal.overview.colBills') }}</th>
                <th class="col-right">{{ t('portal.overview.colPosRevenue') }}</th>
                <th class="col-right">{{ t('portal.overview.colPointsIssued') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="st in overview.store_breakdown" :key="st.store_id">
                <td class="mono cell-primary text-indigo">{{ st.store_code }}</td>
                <td class="cell-primary">{{ st.store_name }}</td>
                <td class="mono col-right">{{ formatNumber(st.completed_bills) }}</td>
                <td class="mono col-right cell-primary text-emerald">
                  {{ formatCurrency(st.revenue_vnd) }}
                </td>
                <td class="mono col-right">
                  +{{ formatNumber(st.points_earned) }} {{ t('common.pointsShort') }}
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </CCard>

      <!-- Recent Ledger -->
      <CCard :title="t('portal.recentLedgerTitle')" :icon="Clock" tone="info" padding="flush">
        <template #actions>
          <VButton
            variant="ghost"
            size="xs"
            :label="t('portal.viewAll')"
            :icon="ArrowRight"
            icon-position="right"
            @click="navigateSection('points_rules')"
          />
        </template>
        <LedgerTable :entries="overview.recent_ledger || []" :page-size="6" />
      </CCard>
    </template>
  </div>
</template>

<style scoped>
.mid-grid {
  display: grid;
  grid-template-columns: minmax(0, 1.65fr) minmax(21.4286rem, 1fr);
  gap: var(--space-4);
  align-items: stretch;
}

.chart-card {
  display: flex;
  flex-direction: column;
  height: 100%;
}

.chart-card :deep(.c-card__body) {
  flex: 1;
  display: flex;
  flex-direction: column;
}

.chart-head-right {
  display: flex;
  align-items: center;
  gap: 0.8571rem;
  flex-wrap: wrap;
}

.chart-legend {
  display: flex;
  align-items: center;
  gap: 0.7143rem;
  font-size: 0.8571rem;
  color: var(--text-secondary);
}

.chart-mode-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.2143rem;
  padding: 0.2143rem;
  border-radius: 0.7143rem;
  background: var(--bg-canvas);
  border: 0.1071rem solid var(--border-color);
}

.mode-btn {
  border: none;
  background: transparent;
  color: var(--text-secondary);
  border-radius: 0.5rem;
  height: 2rem;
  padding: 0 0.6429rem;
  font-size: 0.8214rem;
  font-weight: 700;
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
  cursor: pointer;
  transition:
    background-color 140ms ease,
    color 140ms ease,
    box-shadow 140ms ease;
}

.mode-btn:hover:not(.active) {
  color: var(--text-primary);
}

.mode-btn.active {
  background: var(--bg-surface);
  color: var(--primary-700);
  box-shadow: var(--shadow-xs);
}

.leg-item {
  display: inline-flex;
  align-items: center;
  gap: 0.3571rem;
}

.leg-dot {
  width: 0.6429rem;
  height: 0.6429rem;
  border-radius: 0.2143rem;
  flex-shrink: 0;
}

.leg-dot.earn {
  background: var(--primary-600);
}

.leg-dot.redeem {
  background: var(--sky-600);
}

.chart-body-wrap {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 0.8571rem;
  min-height: 0;
}

.chart-canvas {
  flex: 1;
  min-height: 16.5rem;
  background: var(--bg-canvas);
  border-radius: 0.8571rem;
  border: 0.1429rem solid var(--border-subtle);
}

.bar-chart-wrap {
  display: grid;
  grid-template-columns: 3.1429rem minmax(0, 1fr);
  gap: 0.5714rem;
  padding: 1.1429rem 0.9286rem 0.7143rem 0.6429rem;
}

.chart-yaxis {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  align-items: flex-end;
  padding-bottom: 1.7143rem;
  font-size: 0.7143rem;
  font-weight: 700;
  color: var(--text-muted);
}

.bar-chart {
  display: grid;
  grid-template-columns: repeat(7, minmax(0, 1fr));
  gap: 0.7143rem;
  height: 100%;
  background: repeating-linear-gradient(
    to top,
    transparent 0,
    transparent calc(33.333% - 0.0714rem),
    var(--border-subtle) calc(33.333% - 0.0714rem),
    var(--border-subtle) 33.333%
  );
  background-position: 0 -1.7143rem;
}

.bar-col {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.5rem;
  height: 100%;
  border-radius: 0.6429rem;
  padding: 0.1429rem 0.2143rem;
  transition: background-color 140ms ease;
}

.bar-col.is-hovered {
  background: var(--alpha-ink-4);
}

.bar-pair {
  flex: 1;
  width: 100%;
  display: flex;
  align-items: flex-end;
  justify-content: center;
  gap: 0.3571rem;
  min-height: 12rem;
}

.bar-wrap {
  height: 100%;
  display: flex;
  flex-direction: column;
  justify-content: flex-end;
  align-items: center;
  gap: 0.2857rem;
}

.bar-val {
  font-size: 0.6786rem;
  font-weight: 700;
  color: var(--text-muted);
  line-height: 1;
}

.bar {
  width: 1.3571rem;
  min-height: 0.4286rem;
  border-radius: 0.4286rem 0.4286rem 0.1429rem 0.1429rem;
  transition: height 220ms var(--ease-standard);
}

.bar.earn {
  background: linear-gradient(180deg, var(--primary-500) 0%, var(--primary-600) 100%);
  box-shadow: 0 0.2143rem 0.5714rem var(--glow-primary-mid);
}

.bar.redeem {
  background: linear-gradient(180deg, var(--sky-500) 0%, var(--sky-600) 100%);
  box-shadow: 0 0.2143rem 0.5714rem var(--glow-sky-mid);
}

.bar-day {
  font-size: 0.7857rem;
  font-weight: 700;
  color: var(--text-muted);
}

.line-chart-wrap {
  display: flex;
  flex-direction: column;
  padding: 0.7857rem 0.9286rem 0.7143rem;
  gap: 0.3571rem;
}

.line-status-bar {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  min-height: 1.5714rem;
  font-size: 0.7857rem;
}

.line-hover-pill {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
  padding: 0.1429rem 0.6429rem;
  border-radius: 999rem;
  background: var(--bg-surface);
  border: 0.0714rem solid var(--border-color);
  color: var(--text-primary);
}

.line-hover-hint {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
  color: var(--text-muted);
  font-weight: 600;
}

.line-svg {
  flex: 1;
  width: 100%;
  min-height: 12.5rem;
  overflow: visible;
}

.line-hit {
  cursor: pointer;
}

.line-xaxis {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding-left: 3.7143rem;
  padding-right: 1.2857rem;
}

.line-xday {
  font-size: 0.7857rem;
  font-weight: 700;
  color: var(--text-muted);
  cursor: pointer;
  padding: 0.1429rem 0.3571rem;
  border-radius: 0.3571rem;
  transition: color 140ms ease, background-color 140ms ease;
}

.line-xday.active {
  color: var(--primary-700);
  background: var(--primary-50);
}

.chart-summary-strip {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.6429rem;
  flex-wrap: wrap;
  padding: 0.6429rem 0.8571rem;
  border-radius: 0.7857rem;
  background: var(--bg-subtle);
  border: 0.1071rem solid var(--border-subtle);
}

.summary-chip {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
  font-size: 0.8214rem;
}

.summary-lbl {
  color: var(--text-secondary);
  font-weight: 600;
}

.summary-chip--accent {
  padding: 0.2143rem 0.6429rem;
  border-radius: 999rem;
  background: var(--primary-50);
  border: 0.0714rem solid var(--primary-200);
  color: var(--primary-800);
  font-weight: 700;
}

.text-fox {
  color: var(--primary-700);
}

.text-sky {
  color: var(--sky-700);
}

.alert-list {
  display: flex;
  flex-direction: column;
  gap: 0.5714rem;
}

.alert-row {
  display: flex;
  align-items: center;
  gap: 0.7143rem;
  padding: 0.6429rem 0.7857rem;
  border: 0.1429rem solid var(--border-subtle);
  border-radius: 0.8571rem;
  background: var(--bg-canvas);
}

.alert-row.is-critical {
  border-color: var(--rose-border);
  background: var(--rose-50);
}

.alert-ico {
  width: 2.1429rem;
  height: 2.1429rem;
  border-radius: 0.6429rem;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.alert-copy {
  min-width: 0;
  flex: 1;
}

.alert-name {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

@media (max-width: 60rem) {
  .mid-grid {
    grid-template-columns: 1fr;
  }
}

@media (max-width: 33.75rem) {
  .bar-chart {
    gap: 0.4286rem;
    padding: 0.8571rem 0.4286rem 0.4286rem;
  }
  .bar {
    width: 0.7857rem;
  }
  .bar-val {
    display: none;
  }
  .bar-day {
    font-size: 0.6786rem;
  }
}
</style>
