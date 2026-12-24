# Cẩm Nang Toàn Diện: Cấu Hình Nền Tảng, Đấu Nối Đa POS & Luồng Chức Năng PrimeraLabs Loyalty SaaS

> **Tài liệu đầy đủ dành cho Quản trị Nền tảng (PrimeraLabs), Đội Triển khai B2B và Kỹ thuật Đối tác (HAI & Khách hàng SaaS)** — trình bày từ bức tranh tổng thể 4 vai trò, checklist 10 bước cấu hình từ con số 0, hướng dẫn đấu nối thực tế từng hãng POS (KiotViet, Sapo, Haravan, iPOS, ERP riêng), đặc tả đủ 8 đầu Open API v1 & Webhook, 6 luồng nghiệp vụ bảo mật và kịch bản demo thực chiến.

---

## Phần 1: Bức Tranh Tổng Thể — Mô Hình Kinh Doanh & 4 Vai Trò

### 1.1 Bản chất Nền tảng (Tại sao 1 nền tảng bán được cho cả HAI lẫn nhiều doanh nghiệp khác?)
- **PrimeraLabs Loyalty** không thay thế phần mềm bán hàng hiện có của doanh nghiệp (như Sapo, KiotViet, Haravan, iPOS...). Thay vào đó, PrimeraLabs đóng vai trò **Lõi Loyalty SaaS Trung tâm (Vendor-Agnostic)**:
  1. **Multi-Tenant White-label:** Mỗi doanh nghiệp (Tenant) có dữ liệu cô lập tuyệt đối (`tenant_id`), khóa kết nối `Master API Key` riêng, và Zalo Mini App mang nhận diện thương hiệu riêng.
  2. **Multi-POS Adapter (Độc lập nhà cung cấp POS):** Một doanh nghiệp có thể chạy song song nhiều POS khác nhau (VD: chi nhánh A dùng KiotViet, chi nhánh B dùng Sapo, kênh online dùng Haravan, kho/ERP nội bộ dùng Open API). Bộ chuyển đổi `POS Adapter` tự dịch JSON gốc của từng hãng về chung 1 chuẩn.
  3. **PrimeraLabs "Cầm Chốt" Toàn Nền tảng (`PLATFORM_ADMIN`):** Chủ nền tảng nắm toàn quyền cấp phát doanh nghiệp, nâng/hạ gói SaaS, giới hạn số chi nhánh, khóa nóng từ xa khi hết hạn hợp đồng, bật/tắt từng connector POS và đối soát sổ cái bất biến trên toàn hệ thống.

### 1.2 Phân Quyền 4 Vai Trò & 4 Đường Dẫn

| Phím | Vai trò & URL | Đại diện | Chức năng & Ranh giới quyền hạn |
| :---: | :--- | :--- | :--- |
| **`4`** | **Quản trị Nền tảng**<br>`/platform` (`PLATFORM_ADMIN`) | **PrimeraLabs**<br>*(Bên mình cầm chốt)* | Cấp phát doanh nghiệp mới (HAI & đối tác B2B); gán/nâng/hạ gói SaaS & quota chi nhánh riêng; khóa nóng/mở khóa tenant; bật/tắt cổng Open API; xoay vòng Master API Key; tạo/bật/ngắt từng kết nối Đa POS; xem Nhật ký Webhook & gói JSON gốc; đối soát sổ cái bất biến toàn hệ sinh thái. |
| **`3`** | **Chủ Doanh nghiệp**<br>`/portal` (`MERCHANT_ADMIN`) | **Khách hàng B2B**<br>*(VD: Quản trị HAI)* | Tự thiết kế thương hiệu Zalo Mini App (Logo, màu, bố cục + Live Preview iPhone) — **bị khóa quyền tự nâng gói SaaS**; quản lý chi nhánh (theo quota), nhân viên, sản phẩm SKU (+ điểm thưởng món), kho & nhà cung cấp; cấu hình Luật điểm có Version, Chiến dịch, Nhiệm vụ, Kho quà & CRM hội viên. |
| **`2`** | **Quầy Mini POS (`/pos`)**<br>*hoặc* **POS Ngoài (`Open API`)** | **Thu ngân / POS**<br>*(KiotViet, Sapo, hoặc quầy tích hợp)* | **POS Ngoài:** Bán bình thường trên Sapo/KiotViet → tự bắn Webhook/Open API sang tích điểm & hoàn đơn.<br>**Mini POS (`/pos`):** Mở/chốt ca kiểm két tiền mặt, bán hàng chọn món, Cashier Copilot gợi ý lên hạng & đổi quà hộ, in phiếu 80mm có QR tự tích điểm sau 48h, xác nhận mã đổi quà 1 lần, hoàn đơn & nhập kho. |
| **`1`** | **Khách mua hàng**<br>`/app` (`CUSTOMER` · Zalo App) | **Người mua cuối**<br>*(Hội viên của HAI)* | Đăng nhập Zalo / điền SĐT đồng ý PDPA nhận điểm mở thẻ (và tự khớp điểm đã tích trước đó tại POS!); thẻ số white-label + QR thành viên; quét QR hóa đơn 48h; điểm danh 7 ngày, nhiệm vụ, giới thiệu bạn bè; đổi quà giữ chỗ 15 phút; Ví quà & Sổ cái minh bạch. |

---

## Phần 2: Checklist 10 Bước Cấu Hình Nền Tảng Từ Con Số 0

### 2.1 So Sánh 3 Gói Thuê Bao SaaS (Do Quản trị Nền tảng cấp phát)

| Thông số quản trị | Gói `BASIC` (Cơ bản) | Gói `BUSINESS` (Kinh doanh) | Gói `ENTERPRISE` (Chuỗi lớn) |
| :--- | :---: | :---: | :---: |
| Số chi nhánh mặc định | Tối đa `2` | Tối đa `15` | Không giới hạn (`999`) |
| Tùy chỉnh Quota riêng (`max_stores_override`) | Theo hợp đồng | Theo hợp đồng | Theo hợp đồng |
| Zalo Mini App White-label & Mini POS (`/pos`) | Có | Có | Có |
| Cổng Đa POS Webhook & Open API v1 | **Bị chặn (`403`)** | **Mở (có công tắc bật/tắt)** | **Mở (có công tắc bật/tắt)** |
| Tự tạo sẵn 2 Connector (`KiotViet` + `Sapo`) | Không | Tự động khởi tạo | Tự động khởi tạo |

### 2.2 Checklist Cấu Hình 10 Bước (Ai làm bước nào?)

**Giai đoạn A — Bên PrimeraLabs cấu hình tại `/platform` (Phím `4`) — 5 Bước:**
1. **Bước 1 — Cấp phát Doanh nghiệp mới:** Vào *Doanh nghiệp & Gói SaaS* → bấm **Cấp phát Doanh nghiệp mới** → nhập Mã (`HAI`), Tên thương hiệu, chọn gói (`BUSINESS`/`ENTERPRISE`), hạn mức chi nhánh riêng (nếu có), email kỹ thuật, thời hạn hợp đồng (VD: `365` ngày) và ghi chú hợp đồng.
2. **Bước 2 — Lưu & Bàn giao `Master API Key`:** Ngay khi tạo xong (hoặc bấm biểu tượng **Chìa khóa** để xoay vòng), sao chép `Master API Key` (dạng `hai_live_...`). Hệ thống chỉ lưu bản băm `SHA-256` ở DB; xoay khóa mới sẽ thu hồi khóa cũ ngay lập tức.
3. **Bước 3 — Khai báo đầy đủ các luồng POS doanh nghiệp đang dùng:** Vào *Trung tâm Tích hợp Đa POS* → kiểm tra 2 luồng mặc định (`KIOTVIET`, `SAPO`) hoặc bấm **Thêm kết nối POS** để gắn thêm `HARAVAN`, `IPOS`, `POSAPP`, `CUKCUK`, `POS365`, `CUSTOM_API` ánh xạ theo chi nhánh hoặc toàn chuỗi.
4. **Bước 4 — Bật quyền đồng bộ từng luồng:** Trên mỗi connector chọn bật/tắt 3 cờ độc lập: `Hóa đơn (sync_bills)`, `Hoàn đơn (sync_refunds)` và `Hội viên (sync_members — tự động tạo thẻ tạm khi gặp SĐT mới)`.
5. **Bước 5 — Mở `Hướng dẫn Đấu nối & API` lấy Webhook URL:** Bấm nút biểu tượng sách (*Hướng dẫn Đấu nối & API*) trên dòng connector → copy sẵn **Webhook URL** và **Lệnh cURL** bàn giao cho đội kỹ thuật/admin của doanh nghiệp.

**Giai đoạn B — Bên Chủ Doanh nghiệp cấu hình tại `/portal` (Phím `3`) — 5 Bước:**
6. **Bước 6 — Thiết lập thương hiệu Zalo App White-label:** Vào *Cửa hàng & Giao diện App* → nhập Tên thương hiệu, Khẩu hiệu, chọn màu chủ đạo, bật/tắt & sắp xếp 4 khối trang chủ → xem Live Preview iPhone trực tiếp rồi bấm **Lưu & Áp dụng**.
7. **Bước 7 — Khai báo Chi nhánh & Tài khoản nhân viên:** Thêm các chi nhánh (trong hạn mức gói) và tạo tài khoản `STAFF_POS` (thu ngân theo từng chi nhánh) hoặc `MERCHANT_ADMIN` (quản lý toàn chuỗi).
8. **Bước 8 — Thiết lập Luật Tích điểm & Hạng thẻ (`Quy tắc & Lịch sử điểm`):**
   - Công thức chuẩn **Rule Engine 5 bước** (lưu phiên bản `version = 1, 2, 3...`, không ảnh hưởng giao dịch cũ):
     1. `base_points = floor(total_vnd / vnd_per_point)` *(VD: `350.000 / 10.000 = 35`)*
     2. `after_tier = base_points × hệ_số_hạng` *(VD: Hạng Vàng `x1.5` → `35 × 1.5 = 52.5`)*
     3. `after_campaign = after_tier × hệ_số_chiến_dịch_cao_nhất` *(VD: Thứ 6 Vàng `x2.0` → `105.0`)*
     4. Làm tròn theo cấu hình `FLOOR` / `ROUND` / `CEIL` và áp trần tối đa mỗi đơn (`max_points_per_bill`).
     5. Cộng thêm điểm thưởng riêng theo mặt hàng (`sku.bonus_points`, nếu bán qua Mini POS).
   - Toàn bộ các bước tính toán được lưu vết JSON vào `point_ledger_entries.calculation_trace` để đối soát minh bạch.
9. **Bước 9 — Tạo Chiến dịch, Nhiệm vụ & Kho Quà/Voucher:** Tạo chiến dịch `WELCOME_BONUS` (tặng điểm mở thẻ), `POINT_MULTIPLIER` (nhân điểm ngày vàng), tạo danh mục Quà hiện vật & Voucher giảm giá (có tồn kho & yêu cầu hạng tối thiểu).
10. **Bước 10 — (Tùy chọn nếu dùng Mini POS) Nhập Danh mục sản phẩm & Tồn kho:** Nếu doanh nghiệp bán bằng POS ngoài (Sapo/KiotViet) thì **có thể bỏ qua bước này**; nếu dùng Mini POS `/pos` thì tạo SKU, nhà cung cấp và nhập tồn kho đầu kỳ.

---

## Phần 3: Cẩm Nang Đấu Nối Thực Tế POS Đang Dùng Sang Nền Tảng

```mermaid
flowchart LR
    subgraph POS["Phần mềm POS khách đang dùng"]
        KV["KiotViet<br/>(invoice.update / refund)"]
        SP["Sapo / Haravan<br/>(orders/paid / refunded)"]
        FB["iPOS / CukCuk / PosApp<br/>(bill paid / cancelled)"]
        ERP["ERP / POS Tự viết<br/>(Open API v1 2 chiều)"]
    end

    KV -->|"POST /api/open/v1/webhooks/KIOTVIET/{code}"| AD["POS Adapter Normalizer<br/>(domain/pos_adapter.rs)"]
    SP -->|"POST /api/open/v1/webhooks/SAPO/{code}"| AD
    FB -->|"POST /api/open/v1/webhooks/IPOS/{code}"| AD
    ERP -->|"Header X-Api-Key + Idempotency-Key"| CORE

    AD -->|"Chuẩn hóa JSON + Auto-Enroll SĐT mới"| CORE["Open API Engine + Rule Engine<br/>+ Immutable Ledger + pos_webhook_logs"]
    CORE -->|"Realtime SSE"| ZALO["Zalo Mini App Khách hàng (/app)"]
```

### 3.1 Cách 1 — Đấu Nối Tự Động Qua Webhook (Cài 15 phút, KHÔNG sửa code POS)

**Địa chỉ Webhook chuẩn của từng kết nối:**
`POST https://<domain-của-bạn>/api/open/v1/webhooks/{VENDOR}/{CONNECTOR_CODE}?api_key={MASTER_API_KEY}`
*(Hỗ trợ truyền khóa qua query `?api_key=...` cho các POS không cho gắn custom header, hoặc truyền qua header `X-Api-Key`.)*

| Hãng POS đang dùng | Đường dẫn bấm menu cài đặt bên trang Quản trị POS | Sự kiện cần tick chọn |
| :--- | :--- | :--- |
| **KiotViet** | `Thiết lập cửa hàng` → `Thiết lập kết nối API / Webhook` → `Tạo Webhook mới` | `invoice.update` (Thanh toán) · `invoice.refund` (Hoàn trả) |
| **Sapo POS / Web** | `Cấu hình` → `Thông báo` → mục `Webhooks` → `Tạo Webhook` | `orders/paid` (Thanh toán) · `refunds/create` (Hoàn tiền) |
| **Haravan** | `Cấu hình` → `Thông báo` → `Thêm Webhook` (định dạng JSON) | `orders/paid` (Thanh toán) · `orders/cancelled` (Hủy/Hoàn) |
| **iPOS / PosApp / CukCuk / POS365** | `Thiết lập tích hợp` → `Đối tác API / Webhook thanh toán` | Sự kiện `Chốt hóa đơn (PAID)` & `Hủy/Hoàn hóa đơn (REFUNDED)` |

### 3.2 Bảng Ánh Xạ Trường Dữ Liệu Tự Động (Raw POS JSON → Chuẩn PrimeraLabs)

| Trường gốc KiotViet | Trường gốc Sapo / Haravan | Trường gốc iPOS / CukCuk | Trường chuẩn PrimeraLabs | Xử lý tự động của Adapter |
| :--- | :--- | :--- | :--- | :--- |
| `Notifications[0].Action` | `financial_status` | `status` | `action` | Phân loại `ORDER_PAID` (cộng điểm) hay `ORDER_REFUNDED` (thu hồi điểm) |
| `Data[0].Code` | `order_number` / `name` | `tran_id` / `bill_code` | `external_order_id` | Ghép thành `Idempotency-Key = wh:{vendor}:{action}:{order_id}` chống cộng trùng |
| `Data[0].TotalPayment` | `total_price` | `final_amount` | `amount_vnd` | Chuẩn hóa số nguyên VND đưa vào Rule Engine |
| `Data[0].ContactNumber` | `customer.phone` | `customer_phone` | `phone` | Chuẩn hóa `+84` → `0...`; tìm hội viên hoặc **Auto-Enroll mở thẻ tạm** |
| `Data[0].CustomerName` | `customer.first_name + last_name` | `customer_name` | `customer_name` | Lưu họ tên khách khi tự tạo hồ sơ tạm |

### 3.3 Giải Quyết Bài Toán Thực Tế: Khách Mua Tại POS Trước Khi Mở Zalo Mini App
1. Khách vãng lai đến cửa hàng dùng Sapo/KiotViet lần đầu, đọc SĐT `0988777666` và thanh toán `350.000 VND`.
2. Sapo/KiotViet bắn Webhook sang nền tảng → do `sync_members = true`, hệ thống **tự động tạo hồ sơ hội viên tạm (`MBR-XX-POS...`) theo SĐT `0988777666`** và cộng ngay `+35 điểm`.
3. Tối hôm đó, khách mở **Zalo Mini App của doanh nghiệp (`/app`)**, nhập Họ tên + SĐT `0988777666` và đồng ý điều khoản PDPA → Backend (`app_consent_service.rs`) **tự nhận diện SĐT đã có sẵn**, kích hoạt thẻ số và hiển thị ngay **`35 điểm` đã tích từ Sapo** (+ điểm Welcome Bonus nếu đang mở)!

### 3.4 Hai Cách Đổi Quà & Gạch Mã Voucher 1 Lần (`RDM-XXXXXX`) Tại Quầy POS
- **Cách A — Không sửa giao diện Sapo/KiotViet:** Khách đổi Voucher trên Zalo Mini App lấy mã `RDM-8K4P2X` (hiệu lực 15 phút) → Thu ngân mở tab `/pos` → mục *Trả quà & Mã ưu đãi* gõ mã bấm **Xác nhận** (gạch mã 1 lần chống dùng lại), rồi nhập số tiền giảm tương ứng trên Sapo/KiotViet.
- **Cách B — Tích hợp 2 chiều (POS riêng / ERP nội bộ):** Thu ngân gõ mã `RDM-8K4P2X` trực tiếp vào ô Voucher trên POS của họ → POS gọi `POST /api/open/v1/confirm` → Nền tảng gạch mã và trả về `discount_vnd` để POS tự trừ thẳng vào tổng hóa đơn!

### 3.5 Bảng Đặc Tả Đầy Đủ 8 Đầu Open API v1 & Webhook

| # | Method & Endpoint | Header bắt buộc | Công dụng & Phản hồi chính |
| :---: | :--- | :--- | :--- |
| 1 | `POST /api/open/v1/webhooks/{vendor}/{connector_code}` | `X-Api-Key` *(hoặc `?api_key=...`)* | Nhận gói JSON nguyên bản từ KiotViet/Sapo/Haravan/iPOS..., tự chuẩn hóa, tự tạo khách theo SĐT, ghi `pos_webhook_logs` (xem được cả Raw & Normalized JSON). |
| 2 | `POST /api/open/v1/members` | `X-Api-Key` | Đồng bộ hoặc đăng ký hồ sơ khách mới `{ full_name, phone }` từ POS sang nền tảng. |
| 3 | `GET /api/open/v1/balance?phone=...` | `X-Api-Key` | POS tra cứu `available_points`, `locked_points`, `tier` của khách ngay tại quầy. |
| 4 | `POST /api/open/v1/transactions` | `X-Api-Key`, `Idempotency-Key` | Đẩy hóa đơn chuẩn hóa `{ phone, external_order_id, amount_vnd, auto_enroll, pos_vendor }` để tính & cộng điểm. Trùng key + cùng payload trả `200 idempotent_replay: true`; khác payload trả `409 Conflict`. |
| 5 | `POST /api/open/v1/refund` | `X-Api-Key`, `Idempotency-Key` | Hoàn đơn & ghi bút toán bù trừ `REFUND_COMPENSATE` (không bao giờ làm âm số dư). |
| 6 | `GET /api/open/v1/rewards` | `X-Api-Key` | Lấy danh mục quà/voucher đang hoạt động để hiện trên màn hình POS ngoài. |
| 7 | `POST /api/open/v1/redemptions` | `X-Api-Key` | POS đổi quà giữ chỗ 15 phút hộ khách, trả mã `RDM-XXXXXX`. |
| 8 | `POST /api/open/v1/confirm` | `X-Api-Key` | Xác nhận & tiêu hủy mã 1 lần `RDM-XXXXXX`, trả về `discount_vnd` để trừ trên hóa đơn POS. |

---

## Phần 4: Chi Tiết 6 Luồng Nghiệp Vụ & Bảo Mật Lõi

1. **Luồng Cầm Chốt Nền tảng (`/platform`):** Cấp phát tenant, khóa quyền tự nâng gói tại `/portal`, kiểm soát quota chi nhánh, xoay vòng Master API Key, tạm khóa doanh nghiệp hoặc tạm ngắt từng connector POS (chặn ngay `403`).
2. **Luồng Webhook & Open API Đa POS:** 5 chốt kiểm tra (Tenant Active → Hạn HĐ → Gói khác Basic & `open_api_enabled` → Connector Active → `Idempotency-Key` SHA-256) → lưu vết đầy đủ vào `pos_webhook_logs` & `audit_logs`.
3. **Luồng Onboarding Zalo & Gamification (`/app`):** 4 kênh Zalo (`zmp-sdk`, OAuth v4 PKCE, Sandbox, Token), đồng ý PDPA liên kết tự động SĐT đã tích điểm ở POS, điểm danh chuỗi 7 ngày (`+15` đến `+40` điểm), nhiệm vụ & mời bạn bè (`+40`/`+20` điểm).
4. **Luồng Mini POS, Cashier Copilot & QR Hóa đơn 48h (`/pos` ↔ `/app`):** Mở/chốt ca kiểm két tiền mặt, giữ đơn tạm, Cashier Copilot gợi ý mua thêm lên hạng & đổi quà hộ, in phiếu 80mm kèm QR `PRIMERA_CLAIM` cho khách vãng lai tự quét nhận điểm bù trong 48h.
5. **Luồng Đổi Quà An Toàn 4 Trạng Thái (`RESERVED` → `CONFIRMED` / `CANCELLED` / `EXPIRED`):** Khóa điểm tạm 15 phút (`FOR UPDATE`), mã 1 lần `RDM-XXXXXX`, worker nền chạy mỗi 30 giây tự hủy mã quá hạn và hoàn 100% điểm + tồn kho.
6. **Luồng Hoàn đơn & Đối soát Sổ cái Bất biến Toàn Nền tảng:** Trigger PostgreSQL cấm tuyệt đối `UPDATE`/`DELETE` bảng `point_ledger_entries`; nút *Chạy Đối soát Toàn Nền tảng* tại `/platform` kiểm toán khớp `100%` mọi hội viên trên tất cả doanh nghiệp.

---

## Phần 5: Kịch Bản Demo Thực Chiến 5 Phút (`http://localhost:5173`)

1. **Phút 1 — Phím `4` (`/platform` → Doanh nghiệp & Gói SaaS):** Bấm *Cấp phát Doanh nghiệp mới* tạo thử **`HAI`** (`Enterprise`) → nhận ngay Master API Key + sẵn 2 luồng KiotViet & Sapo.
2. **Phút 2 — Phím `3` (`/portal`):** Bấm *Mở Portal* của HAI → đổi màu thương hiệu Zalo App xem Live Preview iPhone đổi tức thời, chỉ vào ô Gói SaaS đã bị khóa bởi Nền tảng.
3. **Phút 3 — Phím `4` (`Trung tâm Tích hợp Đa POS` → `Hướng dẫn Đấu nối & API`):** Bấm biểu tượng sách trên dòng **Sapo** → cho người xem thấy trọn bộ 4 tab: *Webhook URL*, *Ánh xạ JSON gốc Sapo → PrimeraLabs*, *8 đầu Open API + cURL*, rồi chuyển sang **Tab 4 (Bắn thử Webhook gốc)** nhập SĐT mới tinh `0988777666` và bấm **Bắn gói Webhook gốc thật vào Adapter** → Hệ thống tự tạo thẻ tạm + cộng điểm + hiện dòng log ngay trong bảng *Payload Inspector* (bấm *Xem JSON* để đối chiếu gói gốc Sapo vs gói đã chuẩn hóa!).
4. **Phút 4 — Phím `1` (`/app`):** Sang Zalo Mini App (chọn *Khách lần đầu ghé*) → nhập đúng SĐT `0988777666` + tick đồng ý điều khoản → **Toàn bộ số điểm vừa tích từ Sapo hiện ngay lên thẻ thành viên!**
5. **Phút 5 — `Split-View` & Đối soát Toàn Nền tảng:** Bật *Xem song song Khách & Quầy* trình diễn đổi Voucher 15 phút Realtime SSE → về phím `4` → *Đối soát & Nhật ký Toàn hệ thống* bấm **Chạy Đối soát Toàn Nền tảng** chốt màn hình `Toàn vẹn 100% (0 sai lệch)`.
