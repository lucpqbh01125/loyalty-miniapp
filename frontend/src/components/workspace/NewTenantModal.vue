<script setup>
import { computed, reactive, ref, watch } from 'vue'
import BaseModal from '@/components/base/BaseModal.vue'
import { VButton, VInput, VSelect } from '@/components/ui'
import { PRESET_THEMES, SAAS_PLANS } from '@/constants'
import { useI18n } from '@/i18n'
import { DEFAULT_WHITELABEL_THEME } from '@/styles/themeTokens'
import { workspaceApi } from '@/api'
import { bootstrapWorkspace } from '@/stores/workspace.store'
import { pushToast } from '@/stores/toast.store'

const props = defineProps({
  open: { type: Boolean, default: false },
})

const emit = defineEmits(['close'])
const { t } = useI18n()
const submitting = ref(false)
const form = reactive({
  code: '',
  name: '',
  saas_plan: 'BUSINESS',
  primary_color: PRESET_THEMES[3]?.primary_color || DEFAULT_WHITELABEL_THEME.primary_color,
  tagline: '',
})

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen && !form.tagline) {
      form.tagline = t('workspace.newTenant.defaultTagline')
    }
  }
)

const saasOptions = computed(() =>
  SAAS_PLANS.map((p) => ({
    label: p.label,
    sub: p.summary,
    value: p.code,
  }))
)

async function handleSubmit() {
  if (!form.code.trim() || !form.name.trim()) {
    pushToast({
      title: t('common.missingInfo'),
      message: t('workspace.newTenant.missingMsg'),
      type: 'warning',
    })
    return
  }
  submitting.value = true
  try {
    const res = await workspaceApi.createTenant({
      code: form.code.trim().toUpperCase(),
      name: form.name.trim(),
      saas_plan: form.saas_plan,
      primary_color: form.primary_color,
      tagline: form.tagline.trim() || t('workspace.newTenant.defaultTagline'),
    })
    const createdId = res.data?.id
    const createdName = form.name.trim()
    await bootstrapWorkspace({ preferredTenantId: createdId })
    pushToast({
      title: t('workspace.newTenant.successTitle'),
      message: t('workspace.newTenant.successMsg', { name: createdName }),
      type: 'success',
    })
    form.code = ''
    form.name = ''
    form.tagline = ''
    emit('close')
  } catch (err) {
    pushToast({ title: t('workspace.newTenant.failedTitle'), message: err.message, type: 'error' })
  } finally {
    submitting.value = false
  }
}
</script>

<template>
  <BaseModal :open="open" :title="t('workspace.newTenant.modalTitle')" @close="emit('close')">
    <div class="form-grid">
      <div>
        <label class="field-label">{{ t('workspace.newTenant.codeLabel') }}</label>
        <VInput v-model="form.code" mono :placeholder="t('workspace.newTenant.codePlaceholder')" />
      </div>
      <div>
        <label class="field-label">{{ t('workspace.newTenant.nameLabel') }}</label>
        <VInput v-model="form.name" :placeholder="t('workspace.newTenant.namePlaceholder')" />
      </div>
      <div>
        <label class="field-label">{{ t('workspace.newTenant.planLabel') }}</label>
        <VSelect v-model="form.saas_plan" :options="saasOptions" />
      </div>
      <div>
        <label class="field-label">{{ t('workspace.newTenant.colorLabel') }}</label>
        <div class="color-row">
          <input v-model="form.primary_color" type="color" class="color-picker" />
          <div class="preset-dots">
            <button
              v-for="preset in PRESET_THEMES"
              :key="preset.name"
              type="button"
              class="preset-dot"
              :style="{ background: preset.primary_color }"
              :title="preset.name"
              @click="form.primary_color = preset.primary_color"
            />
          </div>
        </div>
      </div>
      <div>
        <label class="field-label">{{ t('workspace.newTenant.taglineLabel') }}</label>
        <VInput v-model="form.tagline" :placeholder="t('workspace.newTenant.defaultTagline')" />
      </div>
    </div>

    <template #footer>
      <VButton variant="tertiary" size="sm" :label="t('common.cancel')" @click="emit('close')" />
      <VButton
        variant="primary"
        size="sm"
        :loading="submitting"
        :label="submitting ? t('workspace.newTenant.creating') : t('workspace.newTenant.createBtn')"
        @click="handleSubmit()"
      />
    </template>
  </BaseModal>
</template>

<style scoped>
.form-grid {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}
.color-row {
  display: flex;
  align-items: center;
  gap: 0.8571rem;
}
.color-picker {
  width: 3.1429rem;
  height: 2.5714rem;
  border: 0.0714rem solid var(--border-color);
  border-radius: 0.5714rem;
  cursor: pointer;
}
.preset-dots {
  display: flex;
  gap: 0.5714rem;
}
.preset-dot {
  width: 1.7143rem;
  height: 1.7143rem;
  border-radius: 50%;
  border: 0.1429rem solid var(--color-white);
  box-shadow: 0 0 0 0.0714rem var(--border-strong);
  cursor: pointer;
}
</style>
