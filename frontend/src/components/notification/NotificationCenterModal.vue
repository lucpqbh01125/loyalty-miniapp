<script setup>
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import {
  ArrowRight,
  Bell,
  BellOff,
  CheckCheck,
  Coins,
  Gift,
  Package,
  RotateCcw,
  Search,
  ShieldCheck,
  TicketCheck,
  Trash2,
} from 'lucide-vue-next'
import BaseModal from '@/components/base/BaseModal.vue'
import { VButton, VInput, VStatus } from '@/components/ui'
import { ROLES } from '@/constants'
import { useI18n } from '@/i18n'
import {
  clearReadNotifications,
  closeNotificationCenter,
  closeNotificationDetail,
  formatNotifTime,
  markAllNotificationsRead,
  markNotificationAsRead,
  notificationStore,
  openNotificationDetail,
  removeNotification,
  resolveNotification,
  unreadNotificationCount,
} from '@/stores/notification.store'
import { workspaceStore } from '@/stores/workspace.store'

const router = useRouter()
const { t } = useI18n()

const activeCategory = ref('all')
const query = ref('')

const ICON_MAP = {
  points_earned: Coins,
  points_adjusted: Coins,
  redemption_reserved: TicketCheck,
  redemption_confirmed: Gift,
  redemption_released: TicketCheck,
  bill_refunded: RotateCcw,
  inventory_updated: Package,
  openapi_tx: ShieldCheck,
  system_announcement: Bell,
}

function iconFor(type) {
  return ICON_MAP[type] || Bell
}

function avatarTone(tone) {
  if (tone === 'success') return 'avatar--success'
  if (tone === 'warning') return 'avatar--warning'
  if (tone === 'danger') return 'avatar--danger'
  if (tone === 'info') return 'avatar--info'
  return 'avatar--fox'
}

const txCount = computed(
  () => notificationStore.items.filter((i) => i.category === 'transaction').length
)
const sysCount = computed(
  () => notificationStore.items.filter((i) => i.category === 'system').length
)
const hasReadItems = computed(() => notificationStore.items.some((i) => i.isRead))

const filteredItems = computed(() => {
  const q = query.value.trim().toLowerCase()
  return notificationStore.items.filter((item) => {
    if (activeCategory.value === 'unread' && item.isRead) return false
    if (activeCategory.value === 'transaction' && item.category !== 'transaction') return false
    if (activeCategory.value === 'system' && item.category !== 'system') return false
    if (!q) return true
    const text = resolveNotification(item)
    return (
      text.title.toLowerCase().includes(q) ||
      text.message.toLowerCase().includes(q) ||
      (item.refCode || '').toLowerCase().includes(q)
    )
  })
})

const searchSuggestions = computed(() => {
  const q = query.value.trim().toLowerCase()
  return notificationStore.items
    .filter((item) => {
      if (!q) return true
      const text = resolveNotification(item)
      return (
        text.title.toLowerCase().includes(q) ||
        text.message.toLowerCase().includes(q) ||
        (item.refCode || '').toLowerCase().includes(q)
      )
    })
    .slice(0, 6)
    .map((item) => {
      const text = resolveNotification(item)
      return {
        key: item.id,
        label: text.title,
        sub: text.message,
        meta: item.refCode || formatNotifTime(item.createdAt),
        value: text.title,
        raw: item,
      }
    })
})

function onPickSuggestion(sug) {
  if (sug?.raw) {
    openNotificationDetail(sug.raw)
  }
}

function navigateToItem(item) {
  markNotificationAsRead(item.id)
  closeNotificationDetail()
  closeNotificationCenter()
  if (item.area === 'portal') {
    workspaceStore.isSplitView = false
    workspaceStore.activeRole = ROLES.MERCHANT_ADMIN
    workspaceStore.portalSection = item.section || 'overview'
    router.push('/portal')
  } else if (item.area === 'pos') {
    workspaceStore.isSplitView = false
    workspaceStore.activeRole = ROLES.STAFF_POS
    workspaceStore.posSubTab = item.section || 'checkout'
    router.push('/pos')
  }
}
</script>

<template>
  <BaseModal
    :open="notificationStore.centerOpen"
    :title="t('notification.centerTitle')"
    width="54.2857rem"
    @close="closeNotificationCenter()"
  >
    <div class="nc-stack">
      <!-- Filter Tabs & Actions -->
      <div class="nc-top-bar">
        <div class="nc-tabs">
          <VButton
            variant="select"
            size="xs"
            :active="activeCategory === 'all'"
            @click="activeCategory = 'all'"
          >
            {{ t('notification.tabAll') }} ({{ notificationStore.items.length }})
          </VButton>
          <VButton
            variant="select"
            size="xs"
            :active="activeCategory === 'unread'"
            @click="activeCategory = 'unread'"
          >
            {{ t('notification.tabUnread') }} ({{ unreadNotificationCount }})
          </VButton>
          <VButton
            variant="select"
            size="xs"
            :active="activeCategory === 'transaction'"
            @click="activeCategory = 'transaction'"
          >
            {{ t('notification.tabTransactions') }} ({{ txCount }})
          </VButton>
          <VButton
            variant="select"
            size="xs"
            :active="activeCategory === 'system'"
            @click="activeCategory = 'system'"
          >
            {{ t('notification.tabSystem') }} ({{ sysCount }})
          </VButton>
        </div>

        <div class="nc-actions">
          <VButton
            v-if="unreadNotificationCount > 0"
            variant="secondary"
            size="xs"
            :icon="CheckCheck"
            :label="t('notification.markAllRead')"
            @click="markAllNotificationsRead()"
          />
          <VButton
            v-if="hasReadItems"
            variant="tertiary"
            size="xs"
            :icon="Trash2"
            :label="t('notification.clearRead')"
            @click="clearReadNotifications()"
          />
        </div>
      </div>

      <!-- 2-in-1 Search + Dropdown -->
      <VInput
        v-model="query"
        :prefix-icon="Search"
        clearable
        show-suggestions-on-focus
        :suggestions="searchSuggestions"
        :placeholder="t('notification.searchPlaceholder')"
        @select="onPickSuggestion"
      />

      <!-- Empty -->
      <div v-if="filteredItems.length === 0" class="nc-empty">
        <BellOff :size="28" class="nc-empty-ico" />
        <p class="nc-empty-text">
          {{ query ? t('notification.emptyFiltered') : t('notification.empty') }}
        </p>
      </div>

      <!-- Notification Feed -->
      <div v-else class="nc-list">
        <div
          v-for="item in filteredItems"
          :key="item.id"
          class="nc-row"
          :class="{ unread: !item.isRead }"
          @click="openNotificationDetail(item)"
        >
          <span class="nc-avatar" :class="avatarTone(item.tone)">
            <component :is="iconFor(item.type)" :size="17" />
          </span>

          <div class="nc-copy">
            <div class="nc-row-head">
              <span class="nc-row-title">{{ resolveNotification(item).title }}</span>
              <VStatus v-if="item.refCode" tone="orange" size="xs">{{ item.refCode }}</VStatus>
              <span v-if="!item.isRead" class="nc-dot" aria-hidden="true" />
            </div>
            <p class="nc-row-msg">{{ resolveNotification(item).message }}</p>
            <div class="nc-row-foot">
              <span class="nc-time">{{ formatNotifTime(item.createdAt) }}</span>
              <div class="nc-row-btns" @click.stop>
                <VButton
                  variant="ghost"
                  size="xs"
                  :icon="ArrowRight"
                  icon-position="right"
                  :label="t('notification.openScreen')"
                  @click="navigateToItem(item)"
                />
                <VButton
                  variant="ghost"
                  size="xs"
                  icon-only
                  :icon="Trash2"
                  :aria-label="t('common.delete')"
                  @click="removeNotification(item.id)"
                />
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </BaseModal>

  <!-- Foxgo Announcement / Notification Detail Modal -->
  <BaseModal
    :open="Boolean(notificationStore.detailItem)"
    :title="t('notification.detailTitle')"
    width="32.8571rem"
    @close="closeNotificationDetail()"
  >
    <div v-if="notificationStore.detailItem" class="detail-box">
      <span class="detail-avatar" :class="avatarTone(notificationStore.detailItem.tone)">
        <component :is="iconFor(notificationStore.detailItem.type)" :size="22" />
      </span>
      <h4 class="detail-title">{{ resolveNotification(notificationStore.detailItem).title }}</h4>
      <p class="detail-msg">{{ resolveNotification(notificationStore.detailItem).message }}</p>
      <div class="detail-meta">
        <VStatus v-if="notificationStore.detailItem.refCode" tone="orange" size="sm">
          {{ notificationStore.detailItem.refCode }}
        </VStatus>
        <span class="nc-time">{{ formatNotifTime(notificationStore.detailItem.createdAt) }}</span>
      </div>
    </div>
    <template #footer>
      <VButton
        variant="tertiary"
        size="sm"
        :label="t('common.close')"
        @click="closeNotificationDetail()"
      />
      <VButton
        v-if="notificationStore.detailItem"
        variant="primary"
        size="sm"
        uppercase
        :icon="ArrowRight"
        icon-position="right"
        :label="t('notification.openScreen')"
        @click="navigateToItem(notificationStore.detailItem)"
      />
    </template>
  </BaseModal>
</template>

<style scoped>
.nc-stack {
  display: flex;
  flex-direction: column;
  gap: 0.8571rem;
}

.nc-top-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.7143rem;
  flex-wrap: wrap;
}

.nc-tabs,
.nc-actions {
  display: flex;
  align-items: center;
  gap: 0.4286rem;
  flex-wrap: wrap;
}

.nc-empty {
  padding: 2.8571rem 1.1429rem;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.5714rem;
  color: var(--text-muted);
}

.nc-empty-ico {
  opacity: 0.5;
}

.nc-empty-text {
  margin: 0;
  font-size: 0.9286rem;
  font-weight: 600;
}

.nc-list {
  display: flex;
  flex-direction: column;
  gap: 0.5714rem;
  max-height: 52vh;
  overflow-y: auto;
  padding-right: 0.1429rem;
}

.nc-row {
  display: flex;
  align-items: flex-start;
  gap: 0.8571rem;
  padding: 0.8571rem 1rem;
  border-radius: 1rem;
  border: 0.1429rem solid var(--border-subtle);
  background: var(--bg-surface);
  cursor: pointer;
  transition:
    border-color 140ms ease,
    background-color 140ms ease;
}

.nc-row:hover {
  border-color: var(--primary-200);
}

.nc-row.unread {
  background: var(--primary-25);
  border-color: var(--primary-border);
}

:global(html.dark) .nc-row.unread {
  background: var(--glow-primary-soft);
}

.nc-avatar {
  width: 2.7143rem;
  height: 2.7143rem;
  border-radius: 50%;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: var(--color-white);
  flex-shrink: 0;
}

.avatar--fox {
  background: var(--brand-primary, var(--primary-600));
}
.avatar--success {
  background: var(--emerald-600);
}
.avatar--warning {
  background: var(--amber-700);
}
.avatar--danger {
  background: var(--rose-600);
}
.avatar--info {
  background: var(--sky-600);
}

.nc-copy {
  flex: 1;
  min-width: 0;
}

.nc-row-head {
  display: flex;
  align-items: center;
  gap: 0.5714rem;
  flex-wrap: wrap;
}

.nc-row-title {
  font-size: 0.9643rem;
  font-weight: 800;
  color: var(--text-primary);
}

.nc-dot {
  width: 0.5rem;
  height: 0.5rem;
  border-radius: 50%;
  background: var(--rose-700);
  margin-left: auto;
  flex-shrink: 0;
}

.nc-row-msg {
  margin: 0.2857rem 0 0;
  font-size: 0.8929rem;
  line-height: 1.45;
  color: var(--text-secondary);
}

.nc-row-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
  margin-top: 0.5714rem;
  flex-wrap: wrap;
}

.nc-time {
  font-size: 0.8214rem;
  color: var(--text-muted);
}

.nc-row-btns {
  display: inline-flex;
  align-items: center;
  gap: 0.2857rem;
}

.detail-box {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  gap: 0.7143rem;
  padding: 0.5714rem 0.2857rem;
}

.detail-avatar {
  width: 3.7143rem;
  height: 3.7143rem;
  border-radius: 1.1429rem;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: var(--color-white);
}

.detail-title {
  margin: 0;
  font-size: 1.1429rem;
  font-weight: 800;
  color: var(--text-primary);
}

.detail-msg {
  margin: 0;
  font-size: 0.9643rem;
  line-height: 1.55;
  color: var(--text-secondary);
}

.detail-meta {
  display: flex;
  align-items: center;
  gap: 0.7143rem;
  margin-top: 0.2857rem;
}
</style>
