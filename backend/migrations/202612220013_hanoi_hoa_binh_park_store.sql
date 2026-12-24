-- Set default/existing demo branch location to Công viên Hòa Bình, Hà Nội
UPDATE stores
SET address = 'Công viên Hòa Bình, Đường Phạm Văn Đồng, Xuân Đỉnh, Bắc Từ Liêm, Hà Nội',
    latitude = 21.0645,
    longitude = 105.7875,
    open_hours = '07:30 - 22:30',
    phone = COALESCE(NULLIF(phone, ''), '0909123456')
WHERE address = ''
   OR address = 'Chưa cập nhật địa chỉ'
   OR address = '68 Nguyễn Huệ, Quận 1, TP.HCM';
