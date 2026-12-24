-- Add product short description for richer POS menu cards and catalog management
ALTER TABLE skus
    ADD COLUMN IF NOT EXISTS description TEXT NOT NULL DEFAULT '';

-- Backfill appetizing descriptions for existing seeded demo products
UPDATE skus
SET description = CASE sku_code
    WHEN 'CF-001' THEN '100% hạt Arabica Cầu Đất rang vừa, hậu vị ngọt thanh, thơm hương hoa quả'
    WHEN 'CF-002' THEN 'Bánh sừng bò ngàn lớp nướng mới mỗi sáng, vỏ giòn rụm thơm bơ lạt Pháp'
    WHEN 'CF-003' THEN 'Bột trà xanh Uji Kyoto đánh mịn cùng sữa tươi thanh trùng ít đường'
    WHEN 'CF-004' THEN 'Ủ lạnh 16 giờ êm mượt kết hợp cam vàng tươi và sả cây thanh mát'
    WHEN 'CF-005' THEN 'Hồng trà ủ lạnh đậm vị, đào miếng giòn ngọt cùng cam vàng và sả tươi'
    WHEN 'CF-006' THEN 'Hạt Arabica sơ chế ướt rang mộc nguyên chất, dùng pha máy hoặc pour-over'
    WHEN 'GM-001' THEN 'Thu hoạch trong ngày tại nông trại Đà Lạt chuẩn hữu cơ, lá giòn ngọt'
    WHEN 'GM-002' THEN 'Sữa bò tươi thanh trùng 100% organic, không đường, giàu canxi tự nhiên'
    WHEN 'GM-003' THEN 'Gà thả vườn ăn ngũ cốc thảo mộc, lòng đỏ đậm thơm béo, giàu dinh dưỡng'
    WHEN 'GM-004' THEN 'Gạo đặc sản Sóc Trăng hạt dài dẻo thơm hương lá dứa tự nhiên'
    WHEN 'GM-005' THEN 'Táo nhập khẩu trực tiếp size lớn, thịt chắc giòn tan và độ ngọt cao'
    WHEN 'GM-006' THEN 'Extra Virgin ép lạnh lần đầu nguyên chất, tốt cho tim mạch và trộn salad'
    WHEN 'GD-001' THEN 'Cây lá xẻ khỏe đẹp đã thuần dưỡng trong nhà, thanh lọc không khí tốt'
    WHEN 'GD-002' THEN 'Gốm Bát Tràng tráng men mờ tối giản, có lỗ thoát nước và đĩa lót đồng bộ'
    WHEN 'GD-003' THEN 'Công thức thoáng khí chống úng rễ gồm đá Perlite, vỏ thông và phân trùn quế'
    WHEN 'GD-004' THEN 'Tan chậm không mùi, bổ sung vi sinh giúp cây ra lá mới xanh bóng'
    WHEN 'GD-005' THEN 'Tiểu cảnh 3 loại sen đá phối sỏi trắng để bàn làm việc, dễ chăm sóc'
    WHEN 'GD-006' THEN 'Bình kim loại mạ đồng cổ điển, tia sương mịn chuyên tưới lá cây nội thất'
    ELSE description
END
WHERE description = '';
