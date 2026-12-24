-- Add product image_url for rich visual POS menu cards and catalog thumbnails
ALTER TABLE skus
    ADD COLUMN IF NOT EXISTS image_url TEXT NOT NULL DEFAULT '';

-- Backfill local studio product photos for existing seeded demo SKUs
UPDATE skus
SET image_url = CASE sku_code
    WHEN 'CF-001' THEN '/images/products/cf-arabica.jpg'
    WHEN 'CF-002' THEN '/images/products/cf-croissant.jpg'
    WHEN 'CF-003' THEN '/images/products/cf-matcha.jpg'
    WHEN 'CF-004' THEN '/images/products/cf-coldbrew.jpg'
    WHEN 'CF-005' THEN '/images/products/cf-peachtea.jpg'
    WHEN 'CF-006' THEN '/images/products/cf-beans.jpg'
    WHEN 'GM-001' THEN '/images/products/gm-organic.jpg'
    WHEN 'GM-002' THEN '/images/products/gm-organic.jpg'
    WHEN 'GM-003' THEN '/images/products/gm-organic.jpg'
    WHEN 'GM-004' THEN '/images/products/gm-organic.jpg'
    WHEN 'GM-005' THEN '/images/products/gm-organic.jpg'
    WHEN 'GM-006' THEN '/images/products/gm-organic.jpg'
    WHEN 'GD-001' THEN '/images/products/gd-plant.jpg'
    WHEN 'GD-002' THEN '/images/products/gd-plant.jpg'
    WHEN 'GD-003' THEN '/images/products/gd-plant.jpg'
    WHEN 'GD-004' THEN '/images/products/gd-plant.jpg'
    WHEN 'GD-005' THEN '/images/products/gd-plant.jpg'
    WHEN 'GD-006' THEN '/images/products/gd-plant.jpg'
    ELSE image_url
END
WHERE image_url = '';
