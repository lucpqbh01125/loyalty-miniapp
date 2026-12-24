<script setup>
import { computed, ref, watch } from 'vue'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BasePagination from '@/components/base/BasePagination.vue'
import { VStatus } from '@/components/ui'
import { LEDGER_TYPE_META } from '@/constants'
import { useI18n } from '@/i18n'
import { formatDateTime, formatNumber, formatPointsDelta } from '@/composables/useFormat'

const { t, te } = useI18n()

const props = defineProps({
  entries: { type: Array, default: () => [] },
  showMember: { type: Boolean, default: true },
  loading: { type: Boolean, default: false },
  error: { type: String, default: '' },
  pageSize: { type: Number, default: 10 },
})

const emit = defineEmits(['retry'])

const currentPage = ref(1)

const safeEntries = computed(() => (Array.isArray(props.entries) ? props.entries : []))

watch(
  () => safeEntries.value.length,
  () => {
    const maxPage = Math.max(1, Math.ceil(safeEntries.value.length / props.pageSize))
    if (currentPage.value > maxPage) {
      currentPage.value = 1
    }
  }
)

const pagedEntries = computed(() => {
  const start = (currentPage.value - 1) * props.pageSize
  return safeEntries.value.slice(start, start + props.pageSize)
})

function metaFor(type) {
  const meta = LEDGER_TYPE_META[type] || { label: type || t('common.other'), tone: 'neutral' }
  const toneMap = {
    emerald: 'success',
    rose: 'danger',
    amber: 'warning',
    sky: 'info',
    indigo: 'orange',
    primary: 'orange',
    success: 'success',
    danger: 'danger',
    warning: 'warning',
    info: 'info',
    neutral: 'neutral',
  }
  return { label: meta.label, tone: toneMap[meta.tone] || 'neutral' }
}
function formatRefLabel(refId) {
  const key = String(refId || '').trim()
  if (!key) return '—'
  const i18nKey = `ledger.refs.${key}`
  return te(i18nKey) ? t(i18nKey) : key
}

function isNamedRef(refId) {
  const key = String(refId || '').trim()
  return Boolean(key) && te(`ledger.refs.${key}`)
}
</script>

<template>
  <AsyncStateBlock
    v-if="loading || error || safeEntries.length === 0"
    :loading="loading"
    :error="error"
    :empty="safeEntries.length === 0"
    :loading-text="t('ledger.loading')"
    :empty-title="t('ledger.empty')"
    @retry="emit('retry')"
  />

  <div v-else>
    <div class="data-table-wrap">
      <table class="data-table">
        <thead>
          <tr>
            <th>{{ t('ledger.colTime') }}</th>
            <th v-if="showMember">{{ t('ledger.colMember') }}</th>
            <th>{{ t('ledger.colType') }}</th>
            <th>{{ t('ledger.colRef') }}</th>
            <th class="col-right">{{ t('ledger.colDelta') }}</th>
            <th class="col-right">{{ t('ledger.colBalance') }}</th>
            <th>{{ t('ledger.colNote') }}</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="entry in pagedEntries" :key="entry.id">
            <td class="mono time-cell">
              {{ formatDateTime(entry.created_at) }}
            </td>
            <td v-if="showMember" class="member-cell">
              <div class="cell-primary">{{ entry.member_name }}</div>
              <div class="mono cell-sub">{{ entry.member_code }}</div>
            </td>
            <td>
              <VStatus :tone="metaFor(entry.entry_type).tone" size="xs">
                {{ metaFor(entry.entry_type).label }}
              </VStatus>
            </td>
            <td class="ref-cell" :class="{ mono: !isNamedRef(entry.ref_id) }">
              {{ formatRefLabel(entry.ref_id) }}
            </td>
            <td
              class="mono col-right delta-cell"
              :class="
                entry.points_delta > 0
                  ? 'text-emerald'
                  : entry.points_delta < 0
                    ? 'text-rose'
                    : 'text-indigo'
              "
            >
              {{
                entry.points_delta !== 0
                  ? formatPointsDelta(entry.points_delta)
                  : t('ledger.committedDelta', { points: formatNumber(Math.abs(entry.locked_delta)) })
              }}
            </td>
            <td class="mono col-right balance-cell">
              {{ formatNumber(entry.balance_after) }}
            </td>
            <td class="reason-cell">{{ entry.reason || '—' }}</td>
          </tr>
        </tbody>
      </table>
    </div>

    <BasePagination
      :page="currentPage"
      :total-items="safeEntries.length"
      :page-size="pageSize"
      @update:page="currentPage = $event"
    />
  </div>
</template>

<style scoped>
.time-cell,
.ref-cell {
  font-size: 0.8571rem;
  white-space: nowrap;
}
.delta-cell {
  font-weight: 700;
  white-space: nowrap;
}
.balance-cell {
  font-weight: 700;
  white-space: nowrap;
}
.member-cell {
  min-width: 10.3571rem;
  white-space: nowrap;
}
.reason-cell {
  min-width: 11.4286rem;
  font-size: 0.8929rem;
  color: var(--text-secondary);
}
</style>
