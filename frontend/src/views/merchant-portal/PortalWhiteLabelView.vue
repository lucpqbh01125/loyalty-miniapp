<script setup>
import { computed, reactive, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import {
  ArrowDown,
  ArrowUp,
  Check,
  Palette,
  Pencil,
  Plus,
  Power,
  Save,
  ShieldCheck,
  SlidersHorizontal,
  Smartphone,
  Store,
  Users,
} from 'lucide-vue-next'
import BaseModal from '@/components/base/BaseModal.vue'
import NewTenantModal from '@/components/workspace/NewTenantModal.vue'
import PageHeader from '@/components/base/PageHeader.vue'
import CustomerAppShell from '@/views/customer-app/CustomerAppShell.vue'
import PortalAppConfigView from './PortalAppConfigView.vue'
import { CCard, VButton, VInput, VSelect, VStatus } from '@/components/ui'
import { portalApi } from '@/api'
import { useI18n } from '@/i18n'
import {
  DEFAULT_HOME_BLOCKS,
  PRESET_THEMES,
  ROLES,
  SAAS_PLANS,
  getHomeBlockLabel,
  getPlanLabel,
} from '@/constants'
import { DEFAULT_WHITELABEL_THEME } from '@/styles/themeTokens'
import {
  activeStores,
  activeTenant,
  bootstrapWorkspace,
  updateActiveTenantWhitelabelLocally,
  workspaceStore,
} from '@/stores/workspace.store'
import { pushNotification } from '@/stores/notification.store'
import { pushToast } from '@/stores/toast.store'

const props = defineProps({
  initialSubTab: { type: String, default: 'stores_staff' },
})

const router = useRouter()
const { t } = useI18n()

const subTab = ref(props.initialSubTab || 'stores_staff')
watch(
  () => props.initialSubTab,
  (val) => {
    if (val) subTab.value = val
  }
)
const showNewTenantModal = ref(false)
const previewAsGuest = ref(false)
const saving = ref(false)
const addingStore = ref(false)
const allStores = ref([])
const staffList = ref([])
const showStaffModal = ref(false)
const editingStaffId = ref(null)
const savingStaff = ref(false)
const staffForm = reactive({
  username: '',
  full_name: '',
  role: 'STAFF_POS',
  store_id: '',
  is_active: true,
})

const staffRoleOptions = computed(() => [
  { label: t('portal.whitelabel.roleStaffOpt'), value: 'STAFF_POS' },
  { label: t('portal.whitelabel.roleAdminOpt'), value: 'MERCHANT_ADMIN' },
])
const editingStore = ref(null)
const editStoreForm = reactive({
  code: '',
  name: '',
  address: '',
  is_active: true,
})

const draft = reactive({
  brand_name: '',
  tagline: '',
  primary_color: DEFAULT_WHITELABEL_THEME.primary_color,
  gradient: DEFAULT_WHITELABEL_THEME.gradient,
  soft_bg: DEFAULT_WHITELABEL_THEME.soft_bg,
  logo_text: 'PR',
  saas_plan: 'BUSINESS',
  home_blocks: [],
})

const storeForm = reactive({
  code: '',
  name: '',
  address: '',
})

const effectiveStoreQuota = computed(() => {
  const custom = activeTenant.value?.max_stores_override
  if (custom && Number(custom) > 0) return Number(custom)
  const planObj = SAAS_PLANS.find((p) => p.code === draft.saas_plan)
  return planObj?.maxStores || 15
})

function openPlatformGovernance() {
  workspaceStore.isSplitView = false
  workspaceStore.activeRole = ROLES.PLATFORM_ADMIN
  workspaceStore.platformSection = 'tenants'
  router.push('/platform')
}

function syncFromTenant() {
  const tenant = activeTenant.value
  if (!tenant) return
  const cfg = tenant.whitelabel_config || {}
  draft.brand_name = cfg.brand_name || tenant.name || ''
  draft.tagline = cfg.tagline || ''
  draft.primary_color = cfg.primary_color || DEFAULT_WHITELABEL_THEME.primary_color
  draft.gradient =
    cfg.gradient ||
    `linear-gradient(135deg, ${draft.primary_color} 0%, ${DEFAULT_WHITELABEL_THEME.gradient_end} 100%)`
  draft.soft_bg = cfg.soft_bg || DEFAULT_WHITELABEL_THEME.soft_bg
  draft.logo_text = cfg.logo_text || tenant.code?.slice(0, 2) || 'PR'
  draft.saas_plan = tenant.saas_plan || 'BUSINESS'
  const blocks =
    Array.isArray(cfg.home_blocks) && cfg.home_blocks.length > 0
      ? cfg.home_blocks
      : DEFAULT_HOME_BLOCKS
  draft.home_blocks = blocks.map((b, idx) => ({ ...b, order: idx + 1 }))
}

async function loadPortalStores() {
  if (!activeTenant.value?.id) return
  try {
    const [res, staffRes] = await Promise.all([
      portalApi.getStores(),
      portalApi.getStaff().catch(() => ({ data: [] })),
    ])
    allStores.value = Array.isArray(res.data) ? res.data : activeStores.value
    staffList.value = Array.isArray(staffRes.data) ? staffRes.data : []
  } catch {
    allStores.value = activeStores.value
  }
}

const staffStoreOptions = computed(() => [
  { label: t('portal.whitelabel.allChainAdminOpt'), value: '' },
  ...displayStores.value.map((s) => ({ label: `${s.name} (${s.code})`, value: s.id })),
])

function openCreateStaff() {
  editingStaffId.value = null
  staffForm.username = ''
  staffForm.full_name = ''
  staffForm.role = 'STAFF_POS'
  staffForm.store_id = displayStores.value[0]?.id || ''
  staffForm.is_active = true
  showStaffModal.value = true
}

function openEditStaff(st) {
  editingStaffId.value = st.id
  staffForm.username = st.username
  staffForm.full_name = st.full_name
  staffForm.role = st.role
  staffForm.store_id = st.store_id || ''
  staffForm.is_active = Boolean(st.is_active)
  showStaffModal.value = true
}

async function submitStaff() {
  if (savingStaff.value) return
  savingStaff.value = true
  try {
    const payload = {
      username: staffForm.username,
      full_name: staffForm.full_name,
      role: staffForm.role,
      store_id: staffForm.store_id || null,
      is_active: staffForm.is_active,
    }
    if (editingStaffId.value) {
      await portalApi.updateStaff(editingStaffId.value, payload)
      pushToast({
        title: t('portal.whitelabel.staffUpdatedTitle'),
        message: staffForm.full_name,
        type: 'success',
      })
    } else {
      await portalApi.createStaff(payload)
      pushToast({
        title: t('portal.whitelabel.staffCreatedTitle'),
        message: staffForm.full_name,
        type: 'success',
      })
    }
    showStaffModal.value = false
    await loadPortalStores()
  } catch (err) {
    pushToast({
      title: t('portal.whitelabel.staffSaveFailed'),
      message: err.message,
      type: 'error',
    })
  } finally {
    savingStaff.value = false
  }
}

async function toggleStaff(st) {
  if (savingStaff.value) return
  savingStaff.value = true
  try {
    await portalApi.toggleStaff(st.id)
    pushToast({
      title: st.is_active
        ? t('portal.whitelabel.staffLockedTitle')
        : t('portal.whitelabel.staffEnabledTitle'),
      message: st.full_name,
      type: 'info',
    })
    await loadPortalStores()
  } catch (err) {
    pushToast({ title: t('common.updateFailed'), message: err.message, type: 'error' })
  } finally {
    savingStaff.value = false
  }
}

watch(
  () => activeTenant.value?.id,
  () => {
    syncFromTenant()
    loadPortalStores()
  },
  { immediate: true }
)

const displayStores = computed(() =>
  allStores.value.length > 0 ? allStores.value : activeStores.value
)

function openEditStore(store) {
  editingStore.value = store
  editStoreForm.code = store.code || ''
  editStoreForm.name = store.name || ''
  editStoreForm.address = store.address || ''
  editStoreForm.is_active = store.is_active !== false
}

async function submitEditStore() {
  if (!editingStore.value) return
  addingStore.value = true
  try {
    await portalApi.updateStore(editingStore.value.id, {
      code: editStoreForm.code,
      name: editStoreForm.name,
      address: editStoreForm.address,
      is_active: editStoreForm.is_active,
    })
    pushToast({
      title: t('portal.whitelabel.storeUpdatedTitle'),
      message: editStoreForm.name,
      type: 'success',
    })
    editingStore.value = null
    await bootstrapWorkspace({ preferredTenantId: activeTenant.value?.id })
    await loadPortalStores()
  } catch (err) {
    pushToast({
      title: t('portal.whitelabel.storeUpdateFailed'),
      message: err.message,
      type: 'error',
    })
  } finally {
    addingStore.value = false
  }
}

function applyPreset(preset) {
  draft.primary_color = preset.primary_color
  draft.gradient = preset.gradient
  draft.soft_bg = preset.soft_bg
}

function isPresetActive(preset) {
  return (
    String(draft.primary_color || '').toLowerCase() ===
    String(preset.primary_color || '').toLowerCase()
  )
}

function onCustomColorChange(e) {
  const hex = e.target.value
  draft.primary_color = hex
  draft.gradient = `linear-gradient(135deg, ${hex} 0%, ${DEFAULT_WHITELABEL_THEME.gradient_end} 100%)`
}

function moveBlock(idx, dir) {
  const target = idx + dir
  if (target < 0 || target >= draft.home_blocks.length) return
  const [moved] = draft.home_blocks.splice(idx, 1)
  draft.home_blocks.splice(target, 0, moved)
  draft.home_blocks.forEach((b, i) => {
    b.order = i + 1
  })
}

async function saveWhitelabel() {
  saving.value = true
  try {
    const configPayload = {
      brand_name: draft.brand_name.trim(),
      tagline: draft.tagline.trim(),
      primary_color: draft.primary_color,
      gradient: draft.gradient,
      soft_bg: draft.soft_bg,
      logo_text: draft.logo_text.trim() || 'PR',
      home_blocks: draft.home_blocks.map((b, i) => ({ ...b, order: i + 1 })),
    }
    await portalApi.updateWhitelabel({
      whitelabel_config: configPayload,
    })
    updateActiveTenantWhitelabelLocally(configPayload)
    pushToast({
      title: t('notification.templates.whitelabelUpdatedTitle'),
      message: t('portal.whitelabel.whitelabelSavedMsg', { plan: getPlanLabel(draft.saas_plan) }),
      type: 'success',
    })
    pushNotification({
      type: 'system_announcement',
      category: 'system',
      tone: 'info',
      titleKey: 'notification.templates.whitelabelUpdatedTitle',
      messageKey: 'notification.templates.whitelabelUpdatedMsg',
      params: { plan: getPlanLabel(draft.saas_plan) },
      area: 'portal',
      section: 'whitelabel',
      refCode: draft.saas_plan,
      dedupKey: `wl:${draft.saas_plan}`,
    })
  } catch (err) {
    pushToast({ title: t('common.saveFailed'), message: err.message, type: 'error' })
  } finally {
    saving.value = false
  }
}

async function addStore() {
  if (!storeForm.code.trim() || !storeForm.name.trim()) return
  addingStore.value = true
  try {
    await portalApi.createStore({
      code: storeForm.code.trim().toUpperCase(),
      name: storeForm.name.trim(),
      address: storeForm.address.trim(),
    })
    pushToast({
      title: t('portal.whitelabel.storeAddedTitle'),
      message: storeForm.name,
      type: 'success',
    })
    storeForm.code = ''
    storeForm.name = ''
    storeForm.address = ''
    await bootstrapWorkspace({ preferredTenantId: activeTenant.value?.id })
    await loadPortalStores()
  } catch (err) {
    pushToast({
      title: t('portal.whitelabel.storeAddFailed'),
      message: err.message,
      type: 'error',
    })
  } finally {
    addingStore.value = false
  }
}
</script>

<template>
  <div class="page-stack">
    <PageHeader :title="t('portal.whitelabelTitle')">
      <template #badge>
        <VStatus tone="orange" size="sm">{{ getPlanLabel(draft.saas_plan) }}</VStatus>
      </template>
      <template #actions>
        <VButton
          variant="tertiary"
          size="sm"
          :icon="Plus"
          :label="t('workspace.gate.openRequestBtn')"
          @click="showNewTenantModal = true"
        />
        <VButton
          v-if="subTab === 'app_design'"
          variant="primary"
          size="sm"
          uppercase
          :icon="Save"
          :loading="saving"
          :label="t('portal.savePublishBtn')"
          @click="saveWhitelabel()"
        />
      </template>
    </PageHeader>

    <div class="subtab-bar">
      <VButton
        variant="select"
        size="sm"
        :icon="Store"
        :active="subTab === 'stores_staff'"
        :label="t('portal.whitelabel.tabStoresStaff')"
        @click="subTab = 'stores_staff'"
      />
      <VButton
        variant="select"
        size="sm"
        :icon="Palette"
        :active="subTab === 'app_design'"
        :label="t('portal.whitelabel.tabAppDesign')"
        @click="subTab = 'app_design'"
      />
      <VButton
        variant="select"
        size="sm"
        :icon="SlidersHorizontal"
        :active="subTab === 'order_config'"
        :label="t('portal.whitelabel.tabOrderConfig')"
        @click="subTab = 'order_config'"
      />
    </div>

    <!-- Sub-tab 1: Stores & Staff Management -->
    <div v-if="subTab === 'stores_staff'" class="page-stack">
      <CCard
        :title="t('portal.whitelabel.branchesCardTitle')"
        :icon="Store"
        tone="success"
        padding="flush"
      >
        <template #actions>
          <VStatus tone="success" size="xs">{{
            t('portal.whitelabel.branchesCount', { count: displayStores.length })
          }}</VStatus>
        </template>

        <div class="data-table-wrap">
          <table class="data-table">
            <thead>
              <tr>
                <th class="col-idx">#</th>
                <th>{{ t('common.code') }}</th>
                <th>{{ t('portal.whitelabel.colBranchName') }}</th>
                <th>{{ t('portal.whitelabel.colAddress') }}</th>
                <th>{{ t('common.status') }}</th>
                <th class="col-right">{{ t('common.edit') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="(s, idx) in displayStores" :key="s.id">
                <td class="col-idx">{{ idx + 1 }}</td>
                <td class="mono cell-primary text-indigo">{{ s.code }}</td>
                <td class="cell-primary">{{ s.name }}</td>
                <td class="muted">{{ s.address || '—' }}</td>
                <td>
                  <VStatus :tone="s.is_active === false ? 'neutral' : 'success'" size="xs" dot>
                    {{ s.is_active === false ? t('common.closed') : t('common.active') }}
                  </VStatus>
                </td>
                <td class="col-right">
                  <VButton
                    variant="tertiary"
                    size="xs"
                    icon-only
                    :icon="Pencil"
                    :aria-label="t('portal.whitelabel.editBranchAria')"
                    @click="openEditStore(s)"
                  />
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <template #footer>
          <div class="add-store-row">
            <div class="code-col">
              <VInput
                v-model="storeForm.code"
                mono
                :placeholder="t('portal.whitelabel.newBranchCodePlaceholder')"
              />
            </div>
            <div class="name-col">
              <VInput
                v-model="storeForm.name"
                :placeholder="t('portal.whitelabel.newBranchNamePlaceholder')"
                @enter="addStore()"
              />
            </div>
            <VButton
              variant="primary"
              size="md"
              uppercase
              :icon="Plus"
              :loading="addingStore"
              :label="t('common.add')"
              @click="addStore()"
            />
          </div>
        </template>
      </CCard>

      <!-- Staff Management Card -->
      <CCard :title="t('portal.staffTitle')" :icon="Users" tone="info" padding="flush">
        <template #actions>
          <VStatus tone="info" size="xs">{{
            t('portal.whitelabel.staffAccountsCount', { count: staffList.length })
          }}</VStatus>
          <VButton
            variant="secondary"
            size="xs"
            :icon="Plus"
            :label="t('portal.whitelabel.addStaffBtn')"
            @click="openCreateStaff()"
          />
        </template>

        <div class="data-table-wrap">
          <table class="data-table">
            <thead>
              <tr>
                <th>{{ t('portal.whitelabel.colUsername') }}</th>
                <th>{{ t('portal.whitelabel.colFullName') }}</th>
                <th>{{ t('portal.whitelabel.colRole') }}</th>
                <th>{{ t('portal.whitelabel.colBranch') }}</th>
                <th>{{ t('common.status') }}</th>
                <th class="col-right">{{ t('common.actions') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="st in staffList" :key="st.id">
                <td class="mono cell-primary">{{ st.username }}</td>
                <td class="cell-primary">{{ st.full_name }}</td>
                <td>
                  <VStatus :tone="st.role === 'MERCHANT_ADMIN' ? 'orange' : 'info'" size="xs">
                    {{
                      st.role === 'MERCHANT_ADMIN'
                        ? t('portal.whitelabel.roleBadgeAdmin')
                        : t('portal.whitelabel.roleBadgeCashier')
                    }}
                  </VStatus>
                </td>
                <td class="muted">
                  {{ st.store_name || t('portal.whitelabel.allChainLabel') }}
                </td>
                <td>
                  <VStatus :tone="st.is_active ? 'success' : 'neutral'" size="xs" dot>
                    {{ st.is_active ? t('common.active') : t('common.locked') }}
                  </VStatus>
                </td>
                <td class="col-right">
                  <div class="action-row justify-end">
                    <VButton
                      variant="tertiary"
                      size="xs"
                      icon-only
                      :icon="Pencil"
                      :aria-label="t('portal.whitelabel.editStaffAria')"
                      @click="openEditStaff(st)"
                    />
                    <VButton
                      :variant="st.is_active ? 'tertiary' : 'secondary'"
                      size="xs"
                      icon-only
                      :icon="Power"
                      :aria-label="t('portal.whitelabel.toggleStaffAria')"
                      @click="toggleStaff(st)"
                    />
                  </div>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </CCard>
    </div>

    <!-- Sub-tab 2: Ordering & Delivery Business Config -->
    <PortalAppConfigView v-else-if="subTab === 'order_config'" embedded />

    <!-- Sub-tab 3: Customer App Design + Live Preview -->
    <div v-else class="wl-split">
      <div class="page-stack">
        <CCard :title="t('portal.whitelabel.appearanceCardTitle')" :icon="Palette" tone="fox">
          <div class="form-stack">
            <div class="wl-grid">
              <div>
                <label class="field-label">{{ t('portal.whitelabel.brandNameLabel') }}</label>
                <VInput v-model="draft.brand_name" />
              </div>
              <div>
                <label class="field-label">{{ t('portal.whitelabel.logoLabel') }}</label>
                <VInput v-model="draft.logo_text" :maxlength="4" mono />
              </div>
              <div class="col-span-2">
                <label class="field-label">{{ t('portal.whitelabel.taglineLabel') }}</label>
                <VInput v-model="draft.tagline" />
              </div>
            </div>

            <div>
              <label class="field-label">{{ t('portal.whitelabel.primaryColorLabel') }}</label>
              <div class="theme-row">
                <input
                  :value="draft.primary_color"
                  type="color"
                  class="color-box"
                  @input="onCustomColorChange"
                />
                <button
                  v-for="p in PRESET_THEMES"
                  :key="p.name"
                  type="button"
                  class="preset-pill"
                  :class="{ active: isPresetActive(p) }"
                  @click="applyPreset(p)"
                >
                  <span class="swatch" :style="{ background: p.primary_color }" />
                  <span>{{ p.name }}</span>
                  <Check v-if="isPresetActive(p)" :size="12" class="text-indigo" />
                </button>
              </div>
            </div>

            <div>
              <label class="field-label">{{ t('portal.whitelabel.homeBlocksOrderLabel') }}</label>
              <div class="block-list">
                <div v-for="(blk, idx) in draft.home_blocks" :key="blk.key" class="block-row">
                  <label class="block-check">
                    <input v-model="blk.enabled" type="checkbox" class="switch-toggle" />
                    <span class="mono block-order">#{{ idx + 1 }}</span>
                    <span>{{ getHomeBlockLabel(blk.key, blk.label) }}</span>
                  </label>
                  <div class="action-row">
                    <VButton
                      variant="tertiary"
                      size="xs"
                      icon-only
                      :icon="ArrowUp"
                      :disabled="idx === 0"
                      :aria-label="t('portal.whitelabel.moveUpAria')"
                      @click="moveBlock(idx, -1)"
                    />
                    <VButton
                      variant="tertiary"
                      size="xs"
                      icon-only
                      :icon="ArrowDown"
                      :disabled="idx === draft.home_blocks.length - 1"
                      :aria-label="t('portal.whitelabel.moveDownAria')"
                      @click="moveBlock(idx, 1)"
                    />
                  </div>
                </div>
              </div>
            </div>

            <div class="platform-governed-box">
              <div class="platform-gov-head">
                <div class="platform-gov-title">
                  <ShieldCheck :size="15" />
                  <span>{{ t('portal.whitelabel.saasPlanLabel') }}</span>
                </div>
                <VStatus tone="orange" size="xs">{{ getPlanLabel(draft.saas_plan) }}</VStatus>
              </div>
              <p class="platform-gov-hint">
                {{
                  t('portal.whitelabel.managedByPlatformHint', {
                    used: displayStores.length,
                    max: effectiveStoreQuota,
                  })
                }}
              </p>
              <VButton
                v-if="workspaceStore.demoMode"
                variant="secondary"
                size="xs"
                :icon="ShieldCheck"
                :label="t('portal.whitelabel.openPlatformBtn')"
                @click="openPlatformGovernance()"
              />
            </div>
          </div>
        </CCard>
      </div>

      <!-- Right Column: Live iPhone Preview -->
      <div class="preview-col">
        <CCard padding="sm" class="preview-bar-card">
          <div class="preview-switch">
            <div class="preview-title">
              <span class="c-mini-ico tone--info"><Smartphone :size="14" /></span>
              <span class="preview-lbl">{{ t('portal.whitelabel.previewLabel') }}</span>
            </div>
            <div class="preview-btns">
              <VButton
                variant="select"
                size="xs"
                :active="!previewAsGuest"
                :label="t('portal.whitelabel.previewMemberBtn')"
                @click="previewAsGuest = false"
              />
              <VButton
                variant="select"
                size="xs"
                :active="previewAsGuest"
                :label="t('portal.whitelabel.previewGuestBtn')"
                @click="previewAsGuest = true"
              />
            </div>
          </div>
        </CCard>

        <CustomerAppShell preview-mode :preview-config="draft" :preview-as-guest="previewAsGuest" />
      </div>
    </div>

    <BaseModal
      :open="showStaffModal"
      :title="
        editingStaffId
          ? t('portal.whitelabel.staffModalEdit')
          : t('portal.whitelabel.staffModalAdd')
      "
      width="31.4286rem"
      @close="showStaffModal = false"
    >
      <div class="form-stack">
        <div>
          <label class="field-label">{{ t('portal.whitelabel.usernameLabel') }}</label>
          <VInput
            v-model="staffForm.username"
            mono
            :disabled="Boolean(editingStaffId)"
            placeholder="cashier02"
          />
        </div>
        <div>
          <label class="field-label">{{ t('portal.whitelabel.staffFullNameLabel') }}</label>
          <VInput
            v-model="staffForm.full_name"
            :placeholder="t('portal.whitelabel.staffFullNamePlaceholder')"
          />
        </div>
        <div>
          <label class="field-label">{{ t('portal.whitelabel.staffRoleLabel') }}</label>
          <VSelect v-model="staffForm.role" :options="staffRoleOptions" />
        </div>
        <div>
          <label class="field-label">{{ t('portal.whitelabel.staffBranchLabel') }}</label>
          <VSelect v-model="staffForm.store_id" :options="staffStoreOptions" />
        </div>
      </div>
      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="showStaffModal = false"
        />
        <VButton
          variant="primary"
          size="sm"
          :loading="savingStaff"
          :label="t('portal.whitelabel.saveStaffBtn')"
          @click="submitStaff()"
        />
      </template>
    </BaseModal>

    <BaseModal
      :open="Boolean(editingStore)"
      :title="t('portal.whitelabel.editStoreModalTitle', { code: editingStore?.code || '' })"
      width="31.4286rem"
      @close="editingStore = null"
    >
      <div class="form-stack">
        <div class="form-grid-2">
          <div>
            <label class="field-label">{{ t('portal.whitelabel.storeCodeLabel') }}</label>
            <VInput v-model="editStoreForm.code" mono />
          </div>
          <div>
            <label class="field-label">{{ t('common.status') }}</label>
            <label class="block-check" style="margin-top: 0.5714rem">
              <input v-model="editStoreForm.is_active" type="checkbox" class="switch-toggle" />
              <span>{{
                editStoreForm.is_active
                  ? t('portal.whitelabel.storeActiveLabel')
                  : t('common.closed')
              }}</span>
            </label>
          </div>
        </div>
        <div>
          <label class="field-label">{{ t('portal.whitelabel.storeNameLabel') }}</label>
          <VInput v-model="editStoreForm.name" />
        </div>
        <div>
          <label class="field-label">{{ t('common.address') }}</label>
          <VInput v-model="editStoreForm.address" />
        </div>
      </div>
      <template #footer>
        <VButton
          variant="tertiary"
          size="sm"
          :label="t('common.cancel')"
          @click="editingStore = null"
        />
        <VButton
          variant="primary"
          size="sm"
          :loading="addingStore"
          :label="t('common.saveChanges')"
          @click="submitEditStore()"
        />
      </template>
    </BaseModal>

    <NewTenantModal :open="showNewTenantModal" @close="showNewTenantModal = false" />
  </div>
</template>

<style scoped>
.subtab-bar {
  display: flex;
  align-items: center;
  gap: 0.5714rem;
  flex-wrap: wrap;
}

.wl-split {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 27.8571rem;
  gap: var(--space-4);
  align-items: start;
}

.wl-grid {
  display: grid;
  grid-template-columns: 1fr 10.7143rem;
  gap: 0.8571rem;
}

.theme-row {
  display: flex;
  align-items: center;
  gap: 0.5714rem;
  flex-wrap: wrap;
}

.color-box {
  width: 2.7143rem;
  height: 2.7143rem;
  border: 0.1429rem solid var(--border-color);
  border-radius: 0.7143rem;
  cursor: pointer;
  padding: 0.1429rem;
  background: var(--bg-surface);
}

.preset-pill {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
  height: 2.4286rem;
  padding: 0 0.7857rem;
  border-radius: 0.7143rem;
  border: 0.1429rem solid var(--border-color);
  background: var(--bg-surface);
  font-size: 0.8571rem;
  font-weight: 700;
  color: var(--text-primary);
  box-shadow: 0 0.1429rem 0 0 var(--border-subtle);
  cursor: pointer;
  transition: all 140ms ease;
}

.preset-pill:hover {
  border-color: var(--primary-200);
}

.preset-pill.active {
  border-color: var(--primary-500);
  background: var(--primary-50);
  box-shadow: 0 0.1429rem 0 0 var(--primary-500);
}

.swatch {
  width: 0.8571rem;
  height: 0.8571rem;
  border-radius: 999rem;
}

.block-list {
  display: flex;
  flex-direction: column;
  gap: 0.5714rem;
}

.block-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0.6429rem 0.8571rem;
  border: 0.1429rem solid var(--border-subtle);
  border-radius: 0.8571rem;
  background: var(--bg-canvas);
}

.block-check {
  display: inline-flex;
  align-items: center;
  gap: 0.5714rem;
  font-size: 0.9286rem;
  font-weight: 600;
  color: var(--text-primary);
  cursor: pointer;
}

.block-order {
  font-size: 0.7857rem;
  color: var(--text-muted);
}

.add-store-row {
  display: flex;
  gap: 0.5714rem;
  flex-wrap: wrap;
}

.code-col {
  width: 8.2857rem;
}

.name-col {
  flex: 1;
  min-width: 12.8571rem;
}

.preview-col {
  width: 100%;
  min-width: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.8571rem;
  position: sticky;
  top: calc(var(--sysbar-height) + var(--header-height) + var(--tags-height) + 1rem);
}

.preview-bar-card {
  width: 100%;
}

.preview-switch {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
}

.preview-title {
  display: inline-flex;
  align-items: center;
  gap: 0.5714rem;
}

.c-mini-ico {
  width: 2rem;
  height: 2rem;
  border-radius: 0.5714rem;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.preview-lbl {
  font-size: 0.9286rem;
  font-weight: 800;
  color: var(--text-primary);
}

.preview-btns {
  display: inline-flex;
  gap: 0.4286rem;
}

.platform-governed-box {
  padding: 0.8571rem 1rem;
  border-radius: var(--radius-lg);
  border: 0.1429rem solid var(--primary-border);
  background: var(--primary-50);
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 0.5714rem;
}

.platform-gov-head {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5714rem;
}

.platform-gov-title {
  display: inline-flex;
  align-items: center;
  gap: 0.4286rem;
  font-size: 0.8929rem;
  font-weight: 800;
  color: var(--primary-800);
}

.platform-gov-hint {
  margin: 0;
  font-size: 0.8571rem;
  line-height: 1.45;
  color: var(--text-secondary);
}

@media (max-width: 70rem) {
  .wl-split {
    grid-template-columns: minmax(0, 1fr);
  }
  .wl-split > * {
    min-width: 0;
  }
  .preview-col {
    position: static;
  }
}

@media (max-width: 40rem) {
  .wl-grid {
    grid-template-columns: 1fr;
  }
  .code-col,
  .name-col {
    width: 100%;
    min-width: 0;
  }
}
</style>
