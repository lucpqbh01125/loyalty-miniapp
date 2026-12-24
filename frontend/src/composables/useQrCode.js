import { computed, ref, watch } from 'vue'
import QRCode from 'qrcode'
import { t } from '@/i18n'
import { QR_CANVAS_COLORS } from '@/styles/themeTokens'

export function useQrCode(textGetter, size = 210) {
  const qrDataUrl = ref('')
  const qrFailed = ref(false)
  const qrError = computed(() => (qrFailed.value ? t('common.qrGenerateError') : ''))

  async function render(text) {
    const value = String(text || '').trim()
    if (!value) {
      qrDataUrl.value = ''
      qrFailed.value = false
      return
    }
    try {
      qrFailed.value = false
      qrDataUrl.value = await QRCode.toDataURL(value, {
        width: size,
        margin: 1,
        errorCorrectionLevel: 'M',
        color: {
          dark: QR_CANVAS_COLORS.dark,
          light: QR_CANVAS_COLORS.light,
        },
      })
    } catch {
      qrFailed.value = true
    }
  }

  watch(
    textGetter,
    (val) => {
      render(val)
    },
    { immediate: true }
  )

  return { qrDataUrl, qrError }
}
