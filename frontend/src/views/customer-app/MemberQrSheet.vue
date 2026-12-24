<script setup>
import { ref, watch } from 'vue'
import { Send } from 'lucide-vue-next'
import AsyncStateBlock from '@/components/base/AsyncStateBlock.vue'
import BaseBottomSheet from '@/components/base/BaseBottomSheet.vue'
import BaseQrView from '@/components/base/BaseQrView.vue'
import BaseSkeleton from '@/components/base/BaseSkeleton.vue'
import { appApi } from '@/api'
import { getTierLabel } from '@/constants'
import { useI18n } from '@/i18n'
import { isNativeZaloMiniAppMode } from '@/services/zalo.bridge'
import { bridgeMemberQrToPos, workspaceStore } from '@/stores/workspace.store'

const props = defineProps({
  open: { type: Boolean, default: false },
})

const emit = defineEmits(['close'])
const { t } = useI18n()
const nativeZalo = isNativeZaloMiniAppMode()
const qrInfo = ref(null)
const loading = ref(false)
const qrError = ref('')

async function loadQr() {
  if (!qrInfo.value) {
    loading.value = true
  }
  qrError.value = ''
  try {
    const res = await appApi.getQr()
    qrInfo.value = res.data || null
  } catch (err) {
    if (!qrInfo.value) {
      qrError.value = err.message || t('app.qrSheet.loadFailed')
    }
  } finally {
    loading.value = false
  }
}

watch(
  () => workspaceStore.activeMemberId,
  () => {
    qrInfo.value = null
  }
)

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      loadQr()
    }
  }
)

function sendToPos() {
  if (!qrInfo.value?.qr_payload) return
  bridgeMemberQrToPos(qrInfo.value.qr_payload)
  emit('close')
}
</script>

<template>
  <BaseBottomSheet :open="open" :title="t('app.qrSheet.title')" @close="emit('close')">
    <div class="qr-sheet-stage">
      <BaseSkeleton v-if="loading" variant="qr" />
      <AsyncStateBlock v-else-if="qrError" compact :error="qrError" @retry="loadQr()" />
      <Transition name="qr-fade">
        <div v-if="!loading && !qrError && qrInfo" class="qr-sheet-body">
          <div class="qr-member-pill">
            <strong class="qr-member-name">{{ qrInfo.full_name }}</strong>
            <span class="qr-tier-sub">
              {{
                t('app.qrSheet.tierBadge', {
                  tier: getTierLabel(qrInfo.tier),
                  mult: qrInfo.tier_multiplier,
                })
              }}
            </span>
          </div>

          <BaseQrView :value="qrInfo.qr_payload" :size="196" :caption="qrInfo.member_code" />

          <p class="qr-hint">{{ t('app.qrSheet.hint') }}</p>

          <button
            v-if="workspaceStore.isSplitView && !nativeZalo"
            type="button"
            class="btn btn-primary btn-touch pressable"
            style="width: 100%"
            @click="sendToPos()"
          >
            <Send :size="15" />
            <span>{{ t('app.qrSheet.sendToPosDemo') }}</span>
          </button>
        </div>
      </Transition>
    </div>
  </BaseBottomSheet>
</template>

<style scoped>
.qr-sheet-stage {
  min-height: 19.5rem;
  display: flex;
  flex-direction: column;
  justify-content: center;
}

.qr-sheet-body {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.8571rem;
}

.qr-member-pill {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.2143rem;
}

.qr-member-name {
  font-size: 1.0714rem;
  font-weight: 700;
  color: var(--text-primary);
}

.qr-tier-sub {
  font-size: 0.8214rem;
  color: var(--text-secondary);
}

.qr-hint {
  margin: 0;
  font-size: 0.8214rem;
  color: var(--text-secondary);
  text-align: center;
  line-height: 1.45;
}

.qr-fade-enter-active,
.qr-fade-leave-active {
  transition: opacity 120ms ease-out;
}

.qr-fade-enter-from,
.qr-fade-leave-to {
  opacity: 0;
}

@media (prefers-reduced-motion: reduce) {
  .qr-fade-enter-active,
  .qr-fade-leave-active {
    transition: none;
  }
}
</style>
