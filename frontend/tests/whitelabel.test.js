import { describe, expect, it } from 'vitest'
import { resolveSortedHomeBlocks, resolveWhiteLabelStyle } from '@/composables/useWhiteLabel'

describe('useWhiteLabel helpers', () => {
  it('resolves CSS brand variables from tenant whitelabel config', () => {
    const style = resolveWhiteLabelStyle({
      primary_color: '#0F6A43',
      gradient: 'linear-gradient(135deg, #136F48 0%, #083A24 100%)',
      soft_bg: '#ECFDF5',
    })
    expect(style['--brand-primary']).toBe('#0F6A43')
    expect(style['--brand-soft']).toBe('#ECFDF5')
    expect(style['--brand-gradient']).toContain('#136F48')
  })

  it('filters disabled home blocks and sorts by order ascending', () => {
    const blocks = resolveSortedHomeBlocks({
      home_blocks: [
        { key: 'active_campaigns', enabled: true, order: 4 },
        { key: 'quick_actions', enabled: false, order: 2 },
        { key: 'hero_card', enabled: true, order: 1 },
      ],
    })
    expect(blocks.map((b) => b.key)).toEqual(['hero_card', 'active_campaigns'])
  })
})
