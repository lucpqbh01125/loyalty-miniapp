<script setup>
import { useQrCode } from '@/composables/useQrCode'
import { useI18n } from '@/i18n'

const { t } = useI18n()

const props = defineProps({
  value: { type: String, default: '' },
  size: { type: Number, default: 200 },
  caption: { type: String, default: '' },
})

const { qrDataUrl, qrError } = useQrCode(() => props.value, props.size)
</script>

<template>
  <div class="qr-box">
    <div v-if="qrDataUrl" class="qr-frame">
      <img :src="qrDataUrl" :width="size" :height="size" alt="QR Code" class="qr-img" />
    </div>
    <div v-else class="qr-placeholder">{{ qrError || t('common.generatingQr') }}</div>
    <div v-if="caption" class="qr-caption mono">{{ caption }}</div>
  </div>
</template>

<style scoped>
.qr-box {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.7143rem;
}
.qr-frame {
  background: var(--color-white);
  padding: 0.8571rem;
  border-radius: 0.8571rem;
  border: 0.0714rem solid var(--border-color);
}
.qr-img {
  display: block;
  border-radius: 0.2857rem;
}
.qr-placeholder {
  width: 12.8571rem;
  height: 12.8571rem;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--bg-subtle);
  border-radius: 0.8571rem;
  font-size: 0.8929rem;
  color: var(--text-muted);
}
.qr-caption {
  font-size: 0.8929rem;
  font-weight: 700;
  letter-spacing: 0.04em;
  color: var(--text-primary);
  background: var(--bg-subtle);
  padding: 0.2857rem 0.7857rem;
  border-radius: 0.4286rem;
}
</style>
