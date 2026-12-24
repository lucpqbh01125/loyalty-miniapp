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
  ShieldCheck,
  TicketCheck,
} from 'lucide-vue-next'
import { ROLES } from '@/constants'
import { useI18n } from '@/i18n'
import {
  formatNotifTime,
  markAllNotificationsRead,
  markNotificationAsRead,
  notificationStore,
  openNotificationCenter,
  resolveNotification,
  unreadNotificationCount,
} from '@/stores/notification.store'
import { workspaceStore } from '@/stores/workspace.store'
import { VButton, VStatus } from '@/components/ui'

const emit = defineEmits(['close'])
const router = useRouter()
const { t } = useI18n()

const filterTab = ref('all')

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

const filteredList = computed(() => {
  const base =
    filterTab.value === 'unread'
      ? notificationStore.items.filter((item) => !item.isRead)
      : notificationStore.items
  return base.slice(0, 8)
})

function onItemClick(item) {
  markNotificationAsRead(item.id)
  emit('close')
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

function handleOpenCenter() {
  emit('close')
  openNotificationCenter()
}
</script>

<template>
  <div class="bell-panel" role="dialog" :aria-label="t('notification.title')">
    <!-- Header -->
    <div class="bell-head">
      <div class="bell-head-left">
        <span class="bell-title">{{ t('notification.title') }}</span>
        <VStatus v-if="unreadNotificationCount > 0" tone="danger" size="xs">
          {{ t('notification.unreadCount', { count: unreadNotificationCount }) }}
        </VStatus>
      </div>
      <button
        v-if="unreadNotificationCount > 0"
        type="button"
        class="bell-mark-btn"
        @click="markAllNotificationsRead()"
      >
        <CheckCheck :size="13" />
        <span>{{ t('notification.markAllRead') }}</span>
      </button>
    </div>

    <!-- Quick Filter Bar -->
    <div class="bell-tabs">
      <VButton variant="select" size="xs" :active="filterTab === 'all'" @click="filterTab = 'all'">
        {{ t('notification.tabAll') }} ({{ notificationStore.items.length }})
      </VButton>
      <VButton
        variant="select"
        size="xs"
        :active="filterTab === 'unread'"
        @click="filterTab = 'unread'"
      >
        {{ t('notification.tabUnread') }} ({{ unreadNotificationCount }})
      </VButton>
    </div>

    <!-- Empty State -->
    <div v-if="filteredList.length === 0" class="bell-empty">
      <BellOff :size="24" class="bell-empty-ico" />
      <p class="bell-empty-text">{{ t('notification.empty') }}</p>
    </div>

    <!-- Activity List (Foxgo RecentActivity style) -->
    <div v-else class="bell-list">
      <button
        v-for="item in filteredList"
        :key="item.id"
        type="button"
        class="act-item"
        :class="{ unread: !item.isRead }"
        @click="onItemClick(item)"
      >
        <span class="act-avatar" :class="avatarTone(item.tone)">
          <component :is="iconFor(item.type)" :size="16" />
        </span>

        <div class="act-content">
          <div class="act-title-row">
            <span class="act-title">{{ resolveNotification(item).title }}</span>
            <span v-if="!item.isRead" class="act-dot" aria-hidden="true" />
          </div>
          <p class="act-desc">{{ resolveNotification(item).message }}</p>
          <div class="act-meta">
            <span class="act-time">{{ formatNotifTime(item.createdAt) }}</span>
            <span v-if="item.refCode" class="act-ref mono">{{ item.refCode }}</span>
          </div>
        </div>
      </button>
    </div>

    <!-- Footer -->
    <div class="bell-foot">
      <VButton
        variant="secondary"
        size="xs"
        fluid
        :icon="ArrowRight"
        icon-position="right"
        :label="t('notification.viewAll', { count: notificationStore.items.length })"
        @click="handleOpenCenter()"
      />
    </div>
  </div>
</template>

<style scoped>
.bell-panel {
  position: absolute;
  top: calc(100% + 0.6429rem);
  right: 0;
  width: 26.2857rem;
  max-height: 35rem;
  background: var(--bg-surface);
  border: 0.1429rem solid var(--border-color);
  border-radius: 1.1429rem;
  box-shadow:
    0 1.1429rem 2.5714rem var(--glow-dark-strong),
    0 0.2143rem 0 0 var(--border-subtle);
  z-index: var(--z-dropdown);
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.bell-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
  padding: 0.9286rem 1.0714rem 0.7143rem;
  border-bottom: 0.1429rem solid var(--border-subtle);
}

.bell-head-left {
  display: inline-flex;
  align-items: center;
  gap: 0.5714rem;
}

.bell-title {
  font-size: 1.0357rem;
  font-weight: 800;
  color: var(--text-primary);
}

.bell-mark-btn {
  border: none;
  background: transparent;
  color: var(--primary-600);
  font-family: inherit;
  font-size: 0.8214rem;
  font-weight: 700;
  display: inline-flex;
  align-items: center;
  gap: 0.2857rem;
  padding: 0.2857rem 0.4286rem;
  border-radius: 0.5rem;
  cursor: pointer;
}

.bell-mark-btn:hover {
  background: var(--primary-50);
}

.bell-tabs {
  display: flex;
  align-items: center;
  gap: 0.4286rem;
  padding: 0.6429rem 1.0714rem;
  border-bottom: 0.1071rem solid var(--border-subtle);
}

.bell-empty {
  padding: 2.4286rem 1.1429rem;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 0.5714rem;
  color: var(--text-muted);
}

.bell-empty-ico {
  opacity: 0.55;
}

.bell-empty-text {
  margin: 0;
  font-size: 0.9286rem;
  font-weight: 600;
}

.bell-list {
  flex: 1;
  overflow-y: auto;
  min-height: 0;
}

.act-item {
  width: 100%;
  display: flex;
  align-items: flex-start;
  gap: 0.7857rem;
  padding: 0.7857rem 1.0714rem;
  border: none;
  border-bottom: 0.0714rem solid var(--border-subtle);
  background: transparent;
  text-align: left;
  font-family: inherit;
  cursor: pointer;
  transition: background-color 120ms ease;
}

.act-item:last-child {
  border-bottom: none;
}

.act-item:hover {
  background: var(--bg-subtle);
}

.act-item.unread {
  background: var(--primary-25);
}

:global(html.dark) .act-item.unread {
  background: var(--glow-primary-soft);
}

.act-avatar {
  width: 2.4286rem;
  height: 2.4286rem;
  border-radius: 50%;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: var(--color-white);
  flex-shrink: 0;
  margin-top: 0.1429rem;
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

.act-content {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 0.2143rem;
}

.act-title-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.4286rem;
}

.act-title {
  font-size: 0.8929rem;
  font-weight: 700;
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.act-dot {
  width: 0.5rem;
  height: 0.5rem;
  border-radius: 50%;
  background: var(--rose-700);
  flex-shrink: 0;
}

.act-desc {
  margin: 0;
  font-size: 0.8571rem;
  line-height: 1.4;
  color: var(--text-secondary);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.act-meta {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  margin-top: 0.1429rem;
}

.act-time {
  font-size: 0.7857rem;
  color: var(--text-muted);
}

.act-ref {
  font-size: 0.75rem;
  font-weight: 700;
  padding: 0.0714rem 0.4286rem;
  border-radius: 0.4286rem;
  background: var(--primary-50);
  color: var(--primary-750);
  border: 0.0714rem solid var(--primary-border);
}

.bell-foot {
  padding: 0.7143rem 1rem;
  border-top: 0.1429rem solid var(--border-subtle);
  background: var(--bg-canvas);
}

@media (max-width: 40rem) {
  .bell-panel {
    position: fixed;
    top: calc(var(--sysbar-height) + var(--header-height) + 0.4286rem);
    left: 0.7143rem;
    right: 0.7143rem;
    width: auto;
    max-height: 72dvh;
  }
}
</style>
