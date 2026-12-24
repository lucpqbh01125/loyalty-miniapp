/**
 * Single JS theme-token catalog mirroring src/styles/tokens.css.
 * Used strictly where browser APIs require resolved hex color strings
 * (HTML5 <input type="color"> pickers and HTML <canvas> 2D QR rendering).
 */

export const QR_CANVAS_COLORS = Object.freeze({
  dark: '#0F172A',
  light: '#FFFFFF',
})

export const DEFAULT_WHITELABEL_THEME = Object.freeze({
  primary_color: '#6F4E37',
  gradient_end: '#1E1B4B',
  gradient: 'linear-gradient(135deg, #5C3D2E 0%, #2C1A12 100%)',
  soft_bg: '#FDF8F5',
})

export const WHITELABEL_PRESET_THEMES = Object.freeze([
  {
    name: 'Espresso Coffee',
    primary_color: '#6F4E37',
    gradient: 'linear-gradient(135deg, #5C3D2E 0%, #2C1A12 100%)',
    soft_bg: '#FDF8F5',
  },
  {
    name: 'Green Mart Emerald',
    primary_color: '#0F6A43',
    gradient: 'linear-gradient(135deg, #136F48 0%, #083A24 100%)',
    soft_bg: '#ECFDF5',
  },
  {
    name: 'Garden Cobalt',
    primary_color: '#1D4ED8',
    gradient: 'linear-gradient(135deg, #2563EB 0%, #0F2557 100%)',
    soft_bg: '#EFF6FF',
  },
  {
    name: 'Primera Indigo',
    primary_color: '#4F46E5',
    gradient: 'linear-gradient(135deg, #4F46E5 0%, #1E1B4B 100%)',
    soft_bg: '#EEF2FF',
  },
  {
    name: 'Crimson Berry',
    primary_color: '#B91F26',
    gradient: 'linear-gradient(135deg, #B91F26 0%, #7F1D1D 100%)',
    soft_bg: '#FFF1F1',
  },
  {
    name: 'Noel 2026',
    primary_color: '#176B48',
    gradient: 'linear-gradient(135deg, #176B48 0%, #145A3A 56%, #263F35 100%)',
    soft_bg: '#E8F5EE',
  },
])
