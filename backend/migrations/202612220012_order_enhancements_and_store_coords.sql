-- Migration: Order item notes/images, earned points, cancel reason, and default store coordinates

ALTER TABLE order_items
    ADD COLUMN IF NOT EXISTS note TEXT NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS image_url TEXT NOT NULL DEFAULT '';

ALTER TABLE orders
    ADD COLUMN IF NOT EXISTS points_earned BIGINT NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS cancel_reason TEXT;

UPDATE stores
SET latitude = 10.7756,
    longitude = 106.7019,
    open_hours = COALESCE(NULLIF(open_hours, ''), '08:00 - 22:00'),
    phone = COALESCE(NULLIF(phone, ''), '0909123456'),
    address = CASE
        WHEN address = '' OR address = 'Chưa cập nhật địa chỉ' THEN '68 Nguyễn Huệ, Quận 1, TP.HCM'
        ELSE address
    END
WHERE latitude IS NULL;
