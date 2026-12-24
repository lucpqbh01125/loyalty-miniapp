# Tài liệu Thuyết trình & Hướng dẫn Vận hành Toàn bộ Hệ thống (PrimeraLabs Loyalty)

Tài liệu này tổng hợp **tất cả các trang (pages)**, **chức năng từng nút bấm** và **luồng chạy thực tế** của hệ thống để dùng làm tài liệu thuyết trình và demo trực tiếp trên Web.

---

## 1. Tổng quan Kiến trúc & 4 Phân hệ Chính

Hệ thống được thiết kế theo mô hình **Multi-Tenant SaaS Loyalty**, gồm 4 phân hệ:

1. **Zalo Mini App (Khách hàng):** Nơi khách hàng xem thẻ thành viên, tích điểm, làm nhiệm vụ, đổi Voucher/Quà tặng.
2. **Mini POS (Thu ngân tại quầy):** Nơi thu ngân tạo đơn bán hàng, cộng điểm theo SĐT khách và xác nhận trả quà/gạch mã Voucher.
3. **Merchant Portal (Quản lý Cửa hàng / Chuỗi):** Nơi chủ doanh nghiệp cấu hình thương hiệu, chi nhánh, nhân sự, sản phẩm, kho hàng, quy tắc tích điểm và ưu đãi.
4. **Platform Admin (Quản trị Nền tảng):** Nơi đơn vị vận hành SaaS cấp phát doanh nghiệp mới (Tenant), quản lý gói cước và kết nối đa POS (KiotViet, Sapo, iPOS...).

> **Mẹo khi thuyết trình:** Dùng nút **"Xem song song Khách & Quầy"** trên thanh công cụ để hiển thị đồng thời **Zalo Mini App** và **Mini POS**, giúp người xem thấy dữ liệu đồng bộ **Real-time** ngay lập tức.

---

## 2. Chi tiết từng Page & Chức năng các nút bấm

### A. Zalo Mini App — Giao diện Khách hàng (`/`)
| Tab / Màn hình | Chức năng & Nút bấm | Kết quả khi thao tác |
| :--- | :--- | :--- |
| **Trang chủ (`HomeTab`)** | Đăng nhập bằng **SĐT** | Định danh hồ sơ thành viên theo SĐT (nếu khách đã từng mua tại quầy trước đó, điểm tự động hiện lên). |
| | Thẻ thành viên & Hạng | Hiển thị số điểm hiện tại, hạng thành viên (Bạc/Vàng/Kim Cương) và màu sắc theo thương hiệu của doanh nghiệp. |
| **Đổi quà (`RewardsTab`)** | Bấm **Đổi ngay** trên Voucher/Quà | Trừ điểm tương ứng của khách và sinh ra mã đổi quà `RDM-XXXXXX` lưu vào Ví. |
| **Ví của tôi (`WalletTab`)** | Xem danh sách Voucher/Quà đã đổi | Hiển thị mã QR / mã `RDM-XXXXXX` để đưa cho thu ngân quét hoặc nhập tại quầy. |
| **Nhiệm vụ (`MissionsTab`)** | Xem & thực hiện nhiệm vụ | Theo dõi tiến độ nhiệm vụ (ví dụ: check-in, mua đủ số đơn) để nhận điểm thưởng thêm. |
| **Lịch sử & Hạng (`HistoryTierTab`)** | Xem biến động điểm | Hiển thị chi tiết từng giao dịch cộng điểm (từ POS/Mini App) và trừ điểm (đổi quà). |

---

### B. Mini POS — Giao diện Thu ngân tại quầy (`/pos`)
| Tab / Màn hình | Chức năng & Nút bấm | Kết quả khi thao tác |
| :--- | :--- | :--- |
| **Bán hàng (`PosCheckoutView`)** | Chọn món + Nhập **SĐT khách** → Bấm **Thanh toán** | Tạo hóa đơn, trừ tồn kho sản phẩm và **cộng điểm Real-time** vào đúng tài khoản SĐT của khách trên Mini App. |
| **Xác nhận trả quà (`PosRedeemVerifyView`)** | Nhập/quét mã `RDM-XXXXXX` → Bấm **Xác nhận** | Kiểm tra tính hợp lệ của Voucher/Quà và đánh dấu đã sử dụng (gạch mã 1 lần, chống dùng lại). |
| **Hóa đơn & Hoàn đơn (`PosBillsRefundView`)** | Chọn hóa đơn → Bấm **Hoàn đơn** | Hủy/hoàn tiền hóa đơn và tự động thu hồi (trừ lại) số điểm đã cộng cho đơn đó. |
| **Tồn kho tại quầy (`PosInventoryView`)** | Xem số lượng tồn | Kiểm tra nhanh số lượng hàng còn lại tại chi nhánh đang trực. |
| **Ca làm việc (`PosShiftsView`)** | **Mở ca / Đóng ca** | Ghi nhận doanh thu và số lượng giao dịch trong ca của thu ngân. |

---

### C. Merchant Portal — Quản lý Cửa hàng (`/portal`)
*(Lưu ý: Mục Quy trình tự động đã được ẩn khỏi menu điều hướng.)*

| Tab / Màn hình | Chức năng & Nút bấm | Kết quả khi thao tác |
| :--- | :--- | :--- |
| **Tổng quan (`PortalOverviewView`)** | Xem KPI & Biểu đồ | Thống kê doanh thu, số đơn hàng, hội viên mới và lượt đổi quà toàn chuỗi. |
| **Hội viên (`PortalMembersView`)** | Tìm kiếm / Xem chi tiết khách | Xem danh sách hội viên, SĐT, hạng thẻ, tổng điểm và lịch sử mua hàng. |
| **Quy tắc tích điểm (`PortalPointsRulesView`)** | Chỉnh tỷ lệ quy đổi & Hạng thẻ | Cấu hình bao nhiêu tiền = 1 điểm (VD: `5.000đ = 1 điểm`) và ngưỡng điểm lên hạng. |
| **Quà đổi điểm & Khuyến mãi (`PortalRewardsCampaignsView`)** | Bấm **+ Thêm Quà / Voucher** | Tạo mới **Voucher** (VD: `V30K`) hoặc **Quà hiện vật** (VD: `TOTE_CANVAS`), thiết lập điểm đổi và tồn kho → hiển thị ngay trên Mini App. |
| | Bấm **Bật / Tắt** hoặc **Sửa** | Ẩn/hiện hoặc cập nhật giá trị, số lượng quà tặng. |
| **Sản phẩm & Kho hàng (`PortalCatalogInventoryView`)** | **+ Thêm Nhà cung cấp** | Lưu thông tin đối tác cung ứng (mã NCC, SĐT, địa chỉ) để dùng khi nhập hàng. |
| | **+ Thêm Sản phẩm** | Tạo món mới (mã, tên, giá bán, giá vốn, tồn ban đầu) để đồng bộ xuống quầy POS. |
| | **Tạo Phiếu nhập hàng** | Chọn nhà cung cấp + sản phẩm → cộng thêm số lượng vào kho chi nhánh. |
| **Cửa hàng & Giao diện App (`PortalWhiteLabelView`)** | Tab **Chi nhánh & Nhân sự** | Tạo/sửa chi nhánh cửa hàng và cấp tài khoản nhân viên (`STAFF_POS` / `MERCHANT_ADMIN`). |
| | Tab **White-label** | Đổi tên thương hiệu, tagline, màu chủ đạo (`#C2410C`), sắp xếp khối hiển thị → cập nhật giao diện Mini App ngay lập tức. |
| **API & Nhật ký (`PortalApiAuditView`)** | Xem Webhook & Audit Log | Kiểm tra API Key của doanh nghiệp và nhật ký thao tác hệ thống. |

---

### D. Platform Admin — Quản trị Nền tảng (`/platform`)
| Tab / Màn hình | Chức năng & Nút bấm | Kết quả khi thao tác |
| :--- | :--- | :--- |
| **Tổng quan (`PlatformOverviewView`)** | Xem chỉ số toàn nền tảng | Tổng số doanh nghiệp (Tenants), tổng hội viên, tổng đơn đồng bộ đa POS. |
| **Doanh nghiệp & Gói SaaS (`PlatformTenantsView`)** | **+ Cấp phát Doanh nghiệp mới** | Tạo Tenant độc lập (mã, tên, gói SaaS, màu chủ đạo, hạn mức chi nhánh, Open API) và sinh **Master API Key**. |
| | **Cấu hình Doanh nghiệp ngay** | Chuyển thẳng vào `/portal` (tab White-label) của doanh nghiệp vừa tạo để thiết lập chi tiết. |
| | **Sửa / Governance** | Nâng/hạ gói SaaS, ghi đè số chi nhánh tối đa, bật/tắt Open API, gia hạn hợp đồng. |
| | **Tạm ngưng / Kích hoạt** | Khóa hoặc mở lại quyền hoạt động của doanh nghiệp. |
| **Trung tâm Tích hợp Đa POS (`PlatformPosHubView`)** | **+ Thêm kết nối POS** | Tạo luồng kết nối giữa 1 doanh nghiệp với 1 hãng POS (KiotViet, Sapo, Haravan, iPOS.vn, PosApp, CukCuk, POS365, ERP riêng). |
| | **Hướng dẫn Đấu nối & API** (📖) | Mở popup chứa **Webhook URL** (kèm `api_key`) và hướng dẫn 4 bước gắn vào phần mềm POS có sẵn. |
| | **Live Adapter Test (Bắn thử)** | Giả lập 1 đơn hàng từ POS bên ngoài (VD: Sapo/KiotViet) bắn về Open API → cộng điểm Real-time và tăng cột *Đơn đã đồng bộ*. |
| **Kiểm toán & Sức khỏe (`PlatformAuditHealthView`)** | Xem trạng thái hệ thống | Theo dõi tình trạng API, độ trễ và nhật ký bảo mật toàn nền tảng. |

---

## 3. Kịch bản Demo Thuyết trình Chuẩn (~5 phút)
1. **Mở đầu (30s):** Mở **Zalo Mini App** (hoặc bật sẵn **Xem song song Khách & Quầy**) → giới thiệu kết quả cuối cùng khách hàng nhận được.
2. **Tương tác Real-time (1.5m):** Thu ngân tạo đơn trên **Mini POS** theo SĐT khách → điểm nhảy ngay bên **Mini App** → khách đổi **Voucher** → thu ngân xác nhận mã.
3. **Hậu trường Chủ quán (1.5m):** Sang **`/portal`** → lướt qua **Cửa hàng & Giao diện**, **Sản phẩm & Kho hàng**, **Quà đổi điểm & Khuyến mãi**.
4. **Nền tảng SaaS & Đa POS (1.5m):** Sang **`/platform`** → chỉ vào doanh nghiệp đã cấp phát (**Lá & Rang**) → sang **Trung tâm Đa POS** giải thích cách gắn Webhook với POS có sẵn (KiotViet/Sapo) và bấm **Live Adapter Test** minh họa.
