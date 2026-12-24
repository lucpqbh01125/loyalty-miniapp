function normalizeAscii(str = '') {
  return String(str)
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/\u0111/gi, 'd')
    .toLowerCase()
}

function withBasePath(relPath) {
  const base = import.meta.env.BASE_URL || '/'
  const cleanRel = String(relPath || '').replace(/^\/+/, '')
  if (base.endsWith('/')) {
    return `${base}${cleanRel}`
  }
  return `${base}/${cleanRel}`
}

export const PRODUCT_IMAGE_PRESETS = [
  { key: 'cf-arabica', label: 'Arabica Coffee', path: '/images/products/cf-arabica.jpg' },
  { key: 'cf-croissant', label: 'Butter Croissant', path: '/images/products/cf-croissant.jpg' },
  { key: 'cf-matcha', label: 'Matcha Latte', path: '/images/products/cf-matcha.jpg' },
  { key: 'cf-coldbrew', label: 'Cold Brew', path: '/images/products/cf-coldbrew.jpg' },
  { key: 'cf-peachtea', label: 'Peach Tea', path: '/images/products/cf-peachtea.jpg' },
  { key: 'cf-beans', label: 'Coffee Beans', path: '/images/products/cf-beans.jpg' },
  { key: 'gm-organic', label: 'Organic Produce', path: '/images/products/gm-organic.jpg' },
  { key: 'gd-plant', label: 'Indoor Plant', path: '/images/products/gd-plant.jpg' },
]

export function toPublicAssetUrl(rawPath) {
  const val = String(rawPath || '').trim()
  if (!val) return ''
  if (/^(https?:|data:|blob:)/i.test(val)) return val
  return withBasePath(val)
}

export function resolveSkuImageUrl(sku) {
  const explicit = String(sku?.image_url || '').trim()
  if (explicit) return toPublicAssetUrl(explicit)

  const haystack = `${normalizeAscii(sku?.name)} ${normalizeAscii(sku?.category)}`
  if (haystack.includes('matcha')) return toPublicAssetUrl('/images/products/cf-matcha.jpg')
  if (haystack.includes('cold brew') || haystack.includes('coldbrew')) {
    return toPublicAssetUrl('/images/products/cf-coldbrew.jpg')
  }
  if (haystack.includes('dao') || haystack.includes('tra') || haystack.includes('tea')) {
    return toPublicAssetUrl('/images/products/cf-peachtea.jpg')
  }
  if (haystack.includes('hat') || haystack.includes('bean') || haystack.includes('rang')) {
    return toPublicAssetUrl('/images/products/cf-beans.jpg')
  }
  if (
    haystack.includes('banh') ||
    haystack.includes('croissant') ||
    haystack.includes('bakery') ||
    haystack.includes('cake')
  ) {
    return toPublicAssetUrl('/images/products/cf-croissant.jpg')
  }
  if (
    haystack.includes('rau') ||
    haystack.includes('trai') ||
    haystack.includes('sua') ||
    haystack.includes('trung') ||
    haystack.includes('gao') ||
    haystack.includes('gia vi') ||
    haystack.includes('luong') ||
    haystack.includes('organic')
  ) {
    return toPublicAssetUrl('/images/products/gm-organic.jpg')
  }
  if (
    haystack.includes('cay') ||
    haystack.includes('chau') ||
    haystack.includes('vat tu') ||
    haystack.includes('sen da') ||
    haystack.includes('plant')
  ) {
    return toPublicAssetUrl('/images/products/gd-plant.jpg')
  }
  return toPublicAssetUrl('/images/products/cf-arabica.jpg')
}
