import { computed } from 'vue'
import { DEFAULT_HOME_BLOCKS } from '@/constants'
import { DEFAULT_WHITELABEL_THEME } from '@/styles/themeTokens'

export function resolveWhiteLabelStyle(config) {
  const primary = config?.primary_color || DEFAULT_WHITELABEL_THEME.primary_color
  const gradient =
    config?.gradient ||
    `linear-gradient(135deg, ${primary} 0%, ${DEFAULT_WHITELABEL_THEME.gradient_end} 100%)`
  const softBg = config?.soft_bg || DEFAULT_WHITELABEL_THEME.soft_bg
  return {
    '--brand-primary': primary,
    '--brand-gradient': gradient,
    '--brand-soft': softBg,
    '--xmas-banner-gradient': gradient,
    '--xmas-card-bg': `linear-gradient(125deg, var(--color-white) 0%, ${softBg} 58%, color-mix(in srgb, ${primary} 14%, var(--color-white)) 100%)`,
    '--xmas-card-border': `color-mix(in srgb, ${primary} 18%, transparent)`,
    '--xmas-card-shadow': `0 0.5714rem 1.4286rem -0.3571rem color-mix(in srgb, ${primary} 16%, transparent), 0 0.1429rem 0.4286rem color-mix(in srgb, ${primary} 8%, transparent)`,
    '--xmas-ink-strong': `color-mix(in srgb, ${primary} 72%, var(--ink-950))`,
    '--xmas-ink-muted': `color-mix(in srgb, ${primary} 48%, var(--text-secondary))`,
    '--xmas-mint-surface': `color-mix(in srgb, ${primary} 11%, var(--color-white))`,
    '--xmas-mint-pill': `color-mix(in srgb, ${primary} 15%, var(--color-white))`,
    '--xmas-emerald-wave-1': `color-mix(in srgb, ${primary} 82%, var(--color-white))`,
    '--xmas-emerald-wave-2': primary,
    '--xmas-emerald-wave-3': `color-mix(in srgb, ${primary} 68%, var(--ink-950))`,
    '--xmas-emerald-deep': `color-mix(in srgb, ${primary} 56%, var(--ink-950))`,
    '--xmas-pine-700': `color-mix(in srgb, ${primary} 78%, var(--ink-950))`,
    '--xmas-pine-600': primary,
    '--xmas-cta-shadow': `0 0.2857rem 0.8571rem color-mix(in srgb, ${primary} 28%, transparent)`,
  }
}

export function resolveSortedHomeBlocks(config) {
  const raw =
    Array.isArray(config?.home_blocks) && config.home_blocks.length > 0
      ? config.home_blocks
      : DEFAULT_HOME_BLOCKS
  return [...raw]
    .filter((b) => b && b.enabled !== false)
    .sort((a, b) => (Number(a.order) || 0) - (Number(b.order) || 0))
}

export function useWhiteLabel(configGetter) {
  const brandStyle = computed(() => resolveWhiteLabelStyle(configGetter()))
  const visibleBlocks = computed(() => resolveSortedHomeBlocks(configGetter()))
  return {
    brandStyle,
    visibleBlocks,
  }
}
