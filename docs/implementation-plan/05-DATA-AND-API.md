# 05 — Historical Data/API Design Baseline (legacy inventory; see migration-docs)

> Tài liệu này mô tả snapshot cũ. Kiểm kê source ngày 2026-12-23 cho thấy 143 method/path API entries và 29 bảng live sau 13 SQL migrations. Mục endpoint cũ bên dưới mới liệt kê 95 entries; xem [`../../migration-docs/03-API-INVENTORY.md`](../../migration-docs/03-API-INVENTORY.md) và [`../../migration-docs/04-DATABASE-MAPPING.md`](../../migration-docs/04-DATABASE-MAPPING.md) để biết inventory mới.

> Toàn bộ schema, **21 SeaORM Entities** (`backend/src/models/entities/`), **17 View Models** (`sea_orm::FromQueryResult`), **19 file DTO** (`backend/src/services/<module>_service/dtos/`), **11 module router Rust** và `frontend/src/api/*`, `frontend/src/stores/*` dưới đây được xác minh 100% từ source code `[VERIFIED]`.

---

## 1. Kiến trúc Cơ sở dữ liệu PostgreSQL 16 (21 Bảng Sống + 1 Trigger) `[VERIFIED]`

### 1.1 Lịch sử 7 SQLx Migrations (`backend/migrations/`)
| File Migration | Nội dung thay đổi |
| :--- | :--- |
| `202612160001_init_core_schema.sql` | Tạo extension `pgcrypto` và 17 bảng lõi (`tenants`, `stores`, `staff_users`, `members`, `loyalty_rules`, `campaigns`, `point_ledger_entries`, `rewards`, `redemptions`, `suppliers`, `skus`, `store_inventories`, `stock_in_receipts`, `pos_bills`, `pos_bill_items`, `idempotency_records`, `audit_logs`). |
| `202612160002_ledger_immutability.sql` | Tạo hàm `prevent_ledger_mutation()` và trigger `trg_prevent_ledger_mutation` (`BEFORE UPDATE OR DELETE ON point_ledger_entries`) chặn mọi sửa/xóa trừ khi `current_setting('primera.allow_demo_reset', true) = 'true'`. |
| `202612160003_pos_admin_loyalty_expansion.sql` | Bổ sung `pos_bill_items.note`; bổ sung `pos_bills.{note, cash_received_vnd, change_due_vnd, claim_code, claimable_points, claim_expires_at, claimed_at}` và unique index `uq_pos_bills_claim_code`. |
| `202612160004_sepay_missions_shifts_staff.sql` | Mở rộng `CHECK` của `point_ledger_entries.entry_type` thêm `MISSION_REWARD`, `REFERRAL_BONUS`; thêm `skus.bonus_points`, `members.referred_by_member_id`; tạo `loyalty_missions`, `member_checkins`, `member_mission_claims`, `pos_shifts` (và 3 bảng SePay). |
| `202612160005_drop_sepay_tables.sql` | Xóa 3 bảng SePay không còn sử dụng (`sepay_webhook_logs`, `payment_checkouts`, `tenant_payment_configs`). |
| `202612160006_add_sku_description.sql` | Thêm cột `skus.description TEXT NOT NULL DEFAULT ''` và backfill mô tả cho 18 SKU demo. |
| `202612160007_add_sku_image_url.sql` | Thêm cột `skus.image_url TEXT NOT NULL DEFAULT ''` và backfill đường dẫn ảnh `/images/products/*.jpg`. |

### 1.2 Sơ đồ Quan hệ Thực thể Cốt lõi (ER Diagram)
```mermaid
erDiagram
    tenants ||--o{ stores : owns
    tenants ||--o{ staff_users : employs
    stores ||--o{ staff_users : assigns
    tenants ||--o{ members : enrolls
    members ||--o{ members : "referred_by / merged_into"
    tenants ||--o{ loyalty_rules : configures
    tenants ||--o{ campaigns : runs
    members ||--o{ point_ledger_entries : records
    tenants ||--o{ rewards : offers
    members ||--o{ redemptions : reserves
    rewards ||--o{ redemptions : redeems
    tenants ||--o{ suppliers : sources
    tenants ||--o{ skus : catalogs
    stores ||--o{ store_inventories : stocks
    skus ||--o{ store_inventories : tracked_in
    suppliers ||--o{ stock_in_receipts : supplies
    stores ||--o{ pos_bills : issues
    pos_bills ||--o{ pos_bill_items : contains
    members ||--o{ pos_bills : purchases
    redemptions ||--o| pos_bills : applied_to
    stores ||--o{ pos_shifts : opens
    tenants ||--o{ loyalty_missions : defines
    members ||--o{ member_checkins : logs
    loyalty_missions ||--o{ member_mission_claims : claimed_by
    tenants ||--o{ idempotency_records : guards
    tenants ||--o{ audit_logs : audits
```

### 1.3 Bảng Tóm tắt 21 Bảng Sống & Ràng buộc Quan trọng
| # | Bảng | Khóa & Ràng buộc nổi bật |
| :-: | :--- | :--- |
| 1 | `tenants` | `code` UNIQUE, `saas_plan IN ('BASIC','BUSINESS','ENTERPRISE')`, `whitelabel_config JSONB`, `api_key_hash` SHA-256. |
| 2 | `stores` | `UNIQUE(tenant_id, code)`. |
| 3 | `staff_users` | `UNIQUE(tenant_id, username)`, `role IN ('STAFF_POS','MERCHANT_ADMIN')`. *(Không có cột mật khẩu).* |
| 4 | `members` | `UNIQUE(tenant_id, member_code)`, partial unique `(tenant_id, phone)` & `(tenant_id, zalo_user_id)` khi `merged_into_member_id IS NULL`; `tier IN ('STANDARD','GOLD','DIAMOND')`; `available_points/locked_points/lifetime_points/total_spent_vnd >= 0`. |
| 5 | `loyalty_rules` | `UNIQUE(tenant_id, version)`, `vnd_per_point > 0`, `rounding_mode IN ('FLOOR','ROUND','CEIL')`, `point_expiry_days > 0`. |
| 6 | `campaigns` | `UNIQUE(tenant_id, code)`, `campaign_type IN ('WELCOME_BONUS','POINT_MULTIPLIER','TARGETED_VOUCHER')`, `multiplier NUMERIC(6,2)`. |
| 7 | `point_ledger_entries` | **Trigger chặn `UPDATE`/`DELETE`**; 10 `entry_type`: `EARN_BILL`, `WELCOME_BONUS`, `MISSION_REWARD`, `REFERRAL_BONUS`, `REDEEM_LOCK`, `REDEEM_COMMIT`, `REDEEM_RELEASE`, `REFUND_COMPENSATE`, `MANUAL_ADJUST`, `EXPIRE`; partial unique `(tenant_id, idempotency_key)`. |
| 8 | `rewards` | `UNIQUE(tenant_id, code)`, `reward_type IN ('VOUCHER','GIFT')`, `points_cost > 0`, `0 <= stock_reserved <= stock_total`. |
| 9 | `redemptions` | `one_time_code` UNIQUE (`RDM-XXXXXX`), `status IN ('RESERVED','CONFIRMED','CANCELLED','EXPIRED')`. |
| 10 | `suppliers` | `UNIQUE(tenant_id, code)`. |
| 11 | `skus` | `UNIQUE(tenant_id, sku_code)`, có `description`, `image_url`, `bonus_points >= 0`, `sale_price_vnd >= 0`. |
| 12 | `store_inventories` | `UNIQUE(store_id, sku_id)`, `quantity >= 0`, `low_stock_threshold >= 0`. |
| 13 | `stock_in_receipts` | `quantity > 0`, `unit_cost_vnd >= 0`, `supplier_id`/`sku_id` `ON DELETE RESTRICT`. |
| 14 | `pos_bills` | `UNIQUE(tenant_id, bill_number)`, `status IN ('COMPLETED','REFUNDED')`, partial unique `(tenant_id, claim_code)`, hỗ trợ `cash_received_vnd`, `change_due_vnd`, `claim_expires_at` (48h). |
| 15 | `pos_bill_items` | `bill_id ON DELETE CASCADE`, `quantity > 0`, `note`. |
| 16 | `idempotency_records` | `UNIQUE(tenant_id, idempotency_key)`, lưu `request_hash`, `status_code`, `response_body JSONB`. |
| 17 | `audit_logs` | `before_json JSONB`, `after_json JSONB`, index `(tenant_id, created_at DESC)`. |
| 18 | `loyalty_missions` | `UNIQUE(tenant_id, code)`, 6 `mission_type`, `reward_points > 0`. |
| 19 | `member_checkins` | `UNIQUE(tenant_id, member_id, checkin_date)` (theo ngày UTC+7 Việt Nam). |
| 20 | `member_mission_claims` | `UNIQUE(tenant_id, member_id, claim_key)`. |
| 21 | `pos_shifts` | `UNIQUE(tenant_id, shift_code)`, partial unique `uq_pos_shifts_one_open_per_store` đảm bảo **mỗi chi nhánh tối đa 1 ca `OPEN`**. |

---

## 2. Chuẩn Giao tiếp API Envelope & Mã lỗi (`backend/src/common/`) `[VERIFIED]`

### 2.1 Response Envelope (`response.rs`)
```json
{
  "success": true,
  "message": "OK",
  "data": { },
  "meta": { "page": 1, "per_page": 20, "total": 42, "total_pages": 3 }
}
```
*(Trường `meta` chỉ xuất hiện ở các endpoint có phân trang server-side).*

### 2.2 Error Envelope (`error.rs`)
```json
{
  "success": false,
  "message": "Mô tả lỗi đã bản địa hóa theo Accept-Language",
  "error_code": "BAD_REQUEST | UNAUTHORIZED | FORBIDDEN | NOT_FOUND | CONFLICT | VALIDATION_ERROR | EXTERNAL_API_ERROR | INTERNAL_SERVER_ERROR",
  "errors": [{ "field": "name", "message": "..." }]
}
```
- Ánh xạ HTTP Status: `400`, `401`, `403`, `404`, `409`, `422` (`Validation` / `ValidationFields`), `502` (`External`), `500` (`Internal`).
- Ánh xạ PostgreSQL SQLSTATE: `23505` -> `409 CONFLICT`, `23514` -> `409 CONFLICT`, `23503` -> `400 BAD_REQUEST`.
- Header bắt buộc phản hồi: `x-request-id` (được `request_id_middleware` chuẩn hóa hoặc sinh UUID v4).

---

## 3. Danh mục lịch sử 95 HTTP Endpoints (`backend/src/router/`) `[STALE: source hiện có 143 entries]`

### 3.1 `tenant_routes.rs` (9 endpoints)
| Method | Path | Auth Guard | Mô tả |
| :--- | :--- | :--- | :--- |
| `GET` | `/api/v1/health` | Public | Health check dịch vụ & DB |
| `GET` | `/api/v1/workspace/bootstrap` | Public | Nạp danh sách tenant, stores, sample_members, config Zalo |
| `POST` | `/api/v1/tenants` | Public (Demo) | Tạo tenant mới (`CreateTenantRequest`) + seed mặc định |
| `POST` | `/api/v1/demo/reset` | Public (Demo) | Xóa & seed lại 3 tenant chuẩn (dùng `primera.allow_demo_reset`) |
| `GET` | `/api/v1/events/stream` | Query `tenant_id` | Luồng **SSE** phát 9 sự kiện realtime |
| `GET` | `/api/v1/portal/stores` | `MERCHANT_ADMIN` | Danh sách chi nhánh của tenant |
| `POST` | `/api/v1/portal/stores` | `MERCHANT_ADMIN` | Tạo chi nhánh mới (`CreateStoreRequest`) |
| `PUT` | `/api/v1/portal/stores/{id}` | `MERCHANT_ADMIN` | Cập nhật chi nhánh (`UpdateStoreRequest`) |
| `PUT` | `/api/v1/portal/whitelabel` | `MERCHANT_ADMIN` | Cập nhật `whitelabel_config` & `saas_plan` + phát `whitelabel.updated` |

### 3.2 `auth_routes.rs` (8 endpoints)
| Method | Path | Auth Guard | Mô tả |
| :--- | :--- | :--- | :--- |
| `POST` | `/api/v1/demo/switch-context` | Public (`DEMO_MODE=true`) | Cấp JWT HS256 cho role `CUSTOMER`/`STAFF_POS`/`MERCHANT_ADMIN` |
| `GET` | `/api/v1/auth/zalo/status` | Public | Trạng thái cấu hình Zalo App ID, Secret, Domain Verifier |
| `GET` | `/api/v1/auth/zalo/login-url` | Public | Sinh URL Zalo OAuth v4 + lưu PKCE `code_verifier` (TTL 15m) |
| `POST` | `/api/v1/auth/zalo/exchange` | Public | Đổi OAuth `code`+`state` HOẶC xác thực `zalo_access_token` trực tiếp qua Graph API |
| `POST` | `/api/v1/auth/zalo/sandbox-login` | Public (Demo) | Đăng nhập Zalo giả lập 1-click (hỗ trợ `force_new_consent`) |
| `POST` | `/api/v1/auth/zalo/domain-verifier` | Public | Lưu mã xác minh domain Zalo vào `AppState` |
| `GET` | `/api/v1/auth/zalo/verifier-html` | Public | Phục vụ HTML xác minh domain (Nginx rewrite `/zalo_verifier*.html`) |
| `GET` | `/api/v1/auth/me` | JWT bất kỳ | Trả thông tin `JwtClaims` & tóm tắt member hiện tại |

### 3.3 `member_routes.rs` (12 endpoints)
| Method | Path | Auth Guard | Mô tả |
| :--- | :--- | :--- | :--- |
| `GET` | `/api/v1/app/home` | `CUSTOMER` | Dữ liệu trang chủ Mini App (tenant, member, tier_progress, featured_rewards, active_campaigns) |
| `POST` | `/api/v1/app/consent` | `CUSTOMER` | Xác nhận PDPA Consent, tạo/cập nhật member, cộng Welcome Bonus, cấp JWT mới |
| `GET` | `/api/v1/app/qr` | `CUSTOMER` (member) | Lấy payload QR định danh hội viên (`PRIMERA_MBR|...`) |
| `GET` | `/api/v1/pos/members/lookup` | `STAFF_POS` / `ADMIN` | Tra cứu khách theo SĐT / mã thẻ / QR kèm gợi ý Copilot & voucher |
| `POST` | `/api/v1/pos/members` | `STAFF_POS` / `ADMIN` | Mở thẻ nhanh cho khách lẻ tại quầy (`CreateMemberRequest`) |
| `POST` | `/api/v1/pos/members/{id}/reserve-reward` | `STAFF_POS` / `ADMIN` | Thu ngân giữ chỗ đổi quà hộ khách ngay trên màn hình thanh toán |
| `GET` | `/api/v1/portal/members` | `MERCHANT_ADMIN` | Danh sách hội viên lọc theo `q`, `tier` |
| `POST` | `/api/v1/portal/members` | `MERCHANT_ADMIN` | Tạo hội viên mới từ Admin Portal |
| `POST` | `/api/v1/portal/members/segment-bonus` | `MERCHANT_ADMIN` | Tặng điểm hàng loạt theo phân khúc (`VIP`, `NEAR_UPGRADE`, `NO_CONSENT`, `NO_PURCHASE`, `ALL`) |
| `POST` | `/api/v1/portal/members/merge` | `MERCHANT_ADMIN` | Gộp 2 hồ sơ hội viên trùng lặp + ghi audit log |
| `GET` | `/api/v1/portal/members/{id}` | `MERCHANT_ADMIN` | Chi tiết hội viên kèm sổ cái điểm cá nhân |
| `PUT` | `/api/v1/portal/members/{id}` | `MERCHANT_ADMIN` | Cập nhật họ tên, SĐT, hạng thẻ (`UpdateMemberRequest`) |

### 3.4 `loyalty_routes.rs` (7 endpoints)
| Method | Path | Auth Guard | Mô tả |
| :--- | :--- | :--- | :--- |
| `GET` | `/api/v1/app/ledger` | `CUSTOMER` (member) | Sổ cái điểm cá nhân (lọc `category`), quyền lợi hạng thẻ, danh sách chi nhánh |
| `GET` | `/api/v1/portal/ledger` | `MERCHANT_ADMIN` | Sổ cái toàn tenant (hỗ trợ phân trang server-side `page`, `per_page`, lọc `member_id`, `entry_type`, `q`) |
| `GET` | `/api/v1/portal/ledger/reconcile` | `MERCHANT_ADMIN` | Đối soát toán học toàn bộ sổ cái so với số dư trên bảng `members` |
| `POST` | `/api/v1/portal/ledger/adjust` | `MERCHANT_ADMIN` | Điều chỉnh điểm thủ công (`ManualAdjustRequest`) kèm lý do bắt buộc |
| `GET` | `/api/v1/portal/rules` | `MERCHANT_ADMIN` | Lấy bộ luật tích điểm đang hiệu lực & lịch sử các phiên bản |
| `PUT` | `/api/v1/portal/rules` | `MERCHANT_ADMIN` | Ban hành phiên bản luật tích điểm mới (`version + 1`) |
| `POST` | `/api/v1/portal/rules/simulate` | `MERCHANT_ADMIN` | Mô phỏng tính điểm theo tham số giả định (`SimulateRuleRequest`) |

### 3.5 `reward_routes.rs` (10 endpoints)
| Method | Path | Auth Guard | Mô tả |
| :--- | :--- | :--- | :--- |
| `GET` | `/api/v1/app/rewards` | `CUSTOMER` (member) | Kho quà đổi điểm lọc `all`/`affordable`/`voucher`/`gift` |
| `POST` | `/api/v1/app/redemptions/reserve` | `CUSTOMER` (member) | Bước 1 đổi quà: khóa điểm + giữ kho + sinh mã `RDM-XXXXXX` (TTL 15m) |
| `GET` | `/api/v1/app/wallet` | `CUSTOMER` (member) | Danh sách voucher/quà trong ví khách hàng |
| `POST` | `/api/v1/app/redemptions/{id}/cancel` | `CUSTOMER` (member) | Hủy mã `RESERVED`, mở khóa điểm & tồn kho ngay |
| `GET` | `/api/v1/pos/redemptions/pending` | `STAFF_POS` / `ADMIN` | Danh sách mã `RESERVED` đang chờ giao tại quầy |
| `POST` | `/api/v1/pos/redemptions/confirm` | `STAFF_POS` / `ADMIN` | Xác nhận giao quà 1 lần (`RESERVED -> CONFIRMED`, trừ hẳn `locked_points` & `stock_total`) |
| `GET` | `/api/v1/portal/rewards` | `MERCHANT_ADMIN` | Quản trị danh sách quà tặng |
| `POST` | `/api/v1/portal/rewards` | `MERCHANT_ADMIN` | Tạo quà tặng/voucher mới (`UpsertRewardRequest`) |
| `PUT` | `/api/v1/portal/rewards/{id}` | `MERCHANT_ADMIN` | Cập nhật quà tặng |
| `DELETE` | `/api/v1/portal/rewards/{id}` | `MERCHANT_ADMIN` | Tạm ngưng / xóa mềm quà tặng |

### 3.6 `campaign_routes.rs` (5 endpoints)
| Method | Path | Auth Guard | Mô tả |
| :--- | :--- | :--- | :--- |
| `GET` | `/api/v1/portal/overview` | `MERCHANT_ADMIN` | Dashboard KPIs, biểu đồ 7 ngày, `store_breakdown`, giao dịch gần nhất |
| `GET` | `/api/v1/portal/campaigns` | `MERCHANT_ADMIN` | Danh sách chiến dịch |
| `POST` | `/api/v1/portal/campaigns` | `MERCHANT_ADMIN` | Tạo chiến dịch (`UpsertCampaignRequest`) |
| `PUT` | `/api/v1/portal/campaigns/{id}` | `MERCHANT_ADMIN` | Cập nhật chiến dịch |
| `PATCH` | `/api/v1/portal/campaigns/{id}/toggle` | `MERCHANT_ADMIN` | Bật/tắt trạng thái `is_active` |

### 3.7 `mission_routes.rs` (8 endpoints)
| Method | Path | Auth Guard | Mô tả |
| :--- | :--- | :--- | :--- |
| `GET` | `/api/v1/app/missions` | `CUSTOMER` (member) | Trạng thái điểm danh chuỗi 7 ngày, danh sách nhiệm vụ + tiến độ, thông tin giới thiệu |
| `POST` | `/api/v1/app/missions/check-in` | `CUSTOMER` (member) | Điểm danh hằng ngày theo ngày UTC+7 |
| `POST` | `/api/v1/app/missions/{code}/claim` | `CUSTOMER` (member) | Nhận điểm thưởng nhiệm vụ hoàn thành |
| `POST` | `/api/v1/app/referrals/apply` | `CUSTOMER` (member) | Nhập mã giới thiệu (`+40` người mời, `+20` người được mời) |
| `GET` | `/api/v1/portal/missions` | `MERCHANT_ADMIN` | Danh sách nhiệm vụ |
| `POST` | `/api/v1/portal/missions` | `MERCHANT_ADMIN` | Tạo nhiệm vụ mới (`UpsertMissionRequest`) |
| `PUT` | `/api/v1/portal/missions/{id}` | `MERCHANT_ADMIN` | Cập nhật nhiệm vụ |
| `PATCH` | `/api/v1/portal/missions/{id}/toggle` | `MERCHANT_ADMIN` | Bật/tắt nhiệm vụ |

### 3.8 `pos_bill_routes.rs` (6 endpoints)
| Method | Path | Auth Guard | Mô tả |
| :--- | :--- | :--- | :--- |
| `POST` | `/api/v1/app/bills/claim` | `CUSTOMER` (member) | Khách tự nhập/quét mã QR hóa đơn nhận điểm sau (trong 48h) |
| `POST` | `/api/v1/pos/bills/preview-points` | `STAFF_POS` / `ADMIN` | Tính nháp điểm sẽ cộng cho giỏ hàng hiện tại |
| `POST` | `/api/v1/pos/bills/claim` | `STAFF_POS` / `ADMIN` | Thu ngân gắn hội viên và cộng điểm sau cho hóa đơn khách lẻ |
| `GET` | `/api/v1/pos/bills` | `STAFF_POS` / `ADMIN` | Lịch sử hóa đơn kèm dòng hàng `items` |
| `POST` | `/api/v1/pos/bills` | `STAFF_POS` / `ADMIN` | Thanh toán POS nguyên tử: trừ kho, confirm voucher, cộng điểm hoặc sinh `claim_code`, cập nhật ca |
| `POST` | `/api/v1/pos/bills/{id}/refund` | `STAFF_POS` / `ADMIN` | Hoàn trả hóa đơn, hoàn kho, bù trừ thu hồi điểm (`REFUND_COMPENSATE`) |

### 3.9 `inventory_routes.rs` (14 endpoints)
| Method | Path | Auth Guard | Mô tả |
| :--- | :--- | :--- | :--- |
| `GET` | `/api/v1/pos/catalog` | `STAFF_POS` / `ADMIN` | Danh mục SKU đang bán + tồn kho chi nhánh |
| `GET` | `/api/v1/pos/inventory/stock-in` | `STAFF_POS` / `ADMIN` | Danh sách phiếu nhập kho |
| `POST` | `/api/v1/pos/inventory/stock-in` | `STAFF_POS` / `ADMIN` | Lập phiếu nhập kho (`CreateStockInRequest`) & tăng tồn kho chi nhánh |
| `POST` | `/api/v1/pos/skus` | `STAFF_POS` / `ADMIN` | Endpoint tạo SKU (backend còn giữ; UI Staff POS đã ẩn theo phân quyền role) |
| `GET` | `/api/v1/pos/suppliers` | `STAFF_POS` / `ADMIN` | Danh sách nhà cung cấp cho phiếu nhập |
| `POST` | `/api/v1/pos/suppliers` | `STAFF_POS` / `ADMIN` | Tạo nhà cung cấp (UI Staff POS đã ẩn, Admin quản lý) |
| `GET` | `/api/v1/portal/skus` | `MERCHANT_ADMIN` | Toàn bộ SKU (cả active & paused) + tồn kho chi nhánh chọn |
| `POST` | `/api/v1/portal/skus` | `MERCHANT_ADMIN` | Tạo SKU master (`UpsertPortalSkuRequest` gồm `description`, `image_url`, `bonus_points`) |
| `PUT` | `/api/v1/portal/skus/{id}` | `MERCHANT_ADMIN` | Cập nhật SKU master |
| `PATCH` | `/api/v1/portal/skus/{id}/toggle` | `MERCHANT_ADMIN` | Tạm ngưng / mở bán lại SKU |
| `POST` | `/api/v1/portal/inventory/adjust` | `MERCHANT_ADMIN` | Kiểm kê & điều chỉnh số lượng tồn kho thực tế (`AdjustInventoryRequest`) |
| `GET` | `/api/v1/portal/suppliers` | `MERCHANT_ADMIN` | Danh sách nhà cung cấp |
| `POST` | `/api/v1/portal/suppliers` | `MERCHANT_ADMIN` | Tạo nhà cung cấp |
| `PUT` | `/api/v1/portal/suppliers/{id}` | `MERCHANT_ADMIN` | Cập nhật nhà cung cấp |

### 3.10 `shift_staff_routes.rs` (8 endpoints)
| Method | Path | Auth Guard | Mô tả |
| :--- | :--- | :--- | :--- |
| `GET` | `/api/v1/pos/shifts/current` | `STAFF_POS` / `ADMIN` | Lấy ca đang mở của chi nhánh kèm doanh số live & `expected_cash_vnd` |
| `POST` | `/api/v1/pos/shifts/open` | `STAFF_POS` / `ADMIN` | Mở ca thu ngân mới (`OpenShiftRequest`) |
| `POST` | `/api/v1/pos/shifts/{id}/close` | `STAFF_POS` / `ADMIN` | Đóng ca, chốt tiền kiểm đếm và tính lệch `cash_discrepancy_vnd` |
| `GET` | `/api/v1/pos/shifts` | `STAFF_POS` / `ADMIN` | Lịch sử các ca làm việc |
| `GET` | `/api/v1/portal/staff` | `MERCHANT_ADMIN` | Danh sách nhân sự |
| `POST` | `/api/v1/portal/staff` | `MERCHANT_ADMIN` | Tạo nhân sự (`UpsertStaffRequest`) |
| `PUT` | `/api/v1/portal/staff/{id}` | `MERCHANT_ADMIN` | Cập nhật nhân sự |
| `PATCH` | `/api/v1/portal/staff/{id}/toggle` | `MERCHANT_ADMIN` | Khóa / mở tài khoản nhân sự |

### 3.11 `open_api_routes.rs` (8 endpoints)
| Method | Path | Auth Guard | Mô tả |
| :--- | :--- | :--- | :--- |
| `GET` | `/api/v1/portal/audit-logs` | `MERCHANT_ADMIN` | Nhật ký kiểm toán (lọc `action`, `actor_role`) |
| `POST` | `/api/open/v1/members` | `OpenApiTenant` (`X-Api-Key`) | Đồng bộ/tạo hội viên từ POS bên thứ ba |
| `GET` | `/api/open/v1/balance` | `OpenApiTenant` | Tra cứu điểm khả dụng & hạng thẻ theo `member_code` hoặc `phone` |
| `POST` | `/api/open/v1/transactions` | `OpenApiTenant` + `Idempotency-Key` | Cộng điểm hóa đơn POS ngoài (chống trùng tuyệt đối) |
| `POST` | `/api/open/v1/refund` | `OpenApiTenant` + `Idempotency-Key` | Hoàn trả & thu hồi điểm POS ngoài (chống trùng) |
| `GET` | `/api/open/v1/rewards` | `OpenApiTenant` | Lấy danh sách quà đang mở đổi |
| `POST` | `/api/open/v1/redemptions` | `OpenApiTenant` | Giữ chỗ mã đổi quà cho khách |
| `POST` | `/api/open/v1/confirm` | `OpenApiTenant` | Xác nhận giao quà 1 lần |

### 3.12 Danh sách 9 Sự kiện SSE Realtime (`backend/src/constants/events.rs`) `[VERIFIED]`
`points.earned` · `redemption.reserved` · `redemption.confirmed` · `redemption.released` · `bill.refunded` · `whitelabel.updated` · `inventory.updated` · `shift.updated` · `demo.reset`.

---

## 4. Frontend Data Layer & 4 Reactive Stores `[VERIFIED]`

### 4.1 HTTP Client (`frontend/src/api/http.client.js`)
- `API_BASE = import.meta.env.VITE_API_BASE_URL || '/api'`, `REQUEST_TIMEOUT_MS = 12000`.
- `registerApiContextProvider(fn)` được `workspace.store.js` đăng ký để tự bơm:
  - `Accept-Language`: `'vi'` hoặc `'en'`
  - `Authorization`: `Bearer ${ctx.roleTokens[role]}`
  - `X-Tenant-Id`: `ctx.tenantId` (khi request có `role`)
- Hỗ trợ `AbortController` (`ERR_CANCELED`), timeout (`408 REQUEST_TIMEOUT`), lỗi mạng (`NETWORK_ERROR`), sai cấu trúc JSON (`ERR_INVALID_RESPONSE`), và gắn `x-request-id` vào `ApiClientError`.

### 4.2 Bốn Reactive Singleton Stores (`frontend/src/stores/`)
| Store | State chính | Actions & Cơ chế đặc biệt |
| :--- | :--- | :--- |
| **`workspace.store.js`** | `initialized`, `loading`, `bootError`, `demoMode`, `theme: 'light'`, `tenants`, `activeTenantId`, `activeStoreId`, `activeMemberId`, `isGuestMode`, `zaloProfile`, `activeRole`, `isSplitView`, `showZaloModal`, `posSubTab`, `portalSection`, `visitedTabs`, `sidebarCollapsed`, `mobileSidebarOpen`, `roleTokens`, `posIncomingMemberQuery`, `posIncomingRedemptionCode`, `appIncomingClaimCode`, `syncTick`. | `bootstrapWorkspace`, `acquireRoleTokensForTenant`, `selectTenant`, `selectStore`, `selectCustomerPersona`, `saveZaloCustomerSession` (`sessionStorage`), `bridgeMemberQrToPos`, `bridgeRedemptionCodeToPos`, `bridgeClaimCodeToApp`, `bumpSyncTick`, `resetAllDemoData`. |
| **`platform.store.js`** | `appHome`, `appHomeLoading`, `appHomeError`, `reservedCount`. | `fetchAppHomeData()`, `refreshReservedCount()`, `setReservedCount()`. |
| **`notification.store.js`** | `items` (max 50), `bellPulse`, `centerOpen`, `detailItem`, `nowTick` (cập nhật mỗi 60s + `visibilitychange`). | Đồng bộ đa tab qua `BroadcastChannel('primera_foxgo_noti_v1')`, chống trùng `dedupKey` trong 2.5s, tự cập nhật `document.title` dạng `(N) PrimeraLabs Loyalty`, dịch lại theo locale khi đổi ngôn ngữ (`resolveNotification`). |
| **`toast.store.js`** | `items` (max 4). | `pushToast` (hỗ trợ `titleKey`/`messageKey` để dịch phản ứng, chống trùng 500ms, tự dismiss sau `durationMs = 4200`), `dismissToast`, `resolveToast`. |

### 4.3 Danh mục Đầy đủ 6 API Namespaces (`frontend/src/api/index.js`) `[VERIFIED]`

Tất cả lời gọi HTTP phía Vue đều đi qua `apiRequest(path, { method, query, body, role, headers })` trong `src/api/index.js`:

| Namespace | Role JWT tự gắn | Toàn bộ Methods & Endpoints |
| :--- | :---: | :--- |
| **`workspaceApi`** | Public | `bootstrap()` `GET /v1/workspace/bootstrap` · `switchContext(payload)` `POST /v1/demo/switch-context` · `createTenant(payload)` `POST /v1/tenants` · `resetDemo()` `POST /v1/demo/reset` |
| **`authApi`** | Public / tùy chọn | `getZaloStatus()` `GET /v1/auth/zalo/status` · `getZaloLoginUrl(tenantId, redirectUri)` `GET /v1/auth/zalo/login-url` · `exchangeZalo(payload)` `POST /v1/auth/zalo/exchange` · `sandboxZaloLogin(payload)` `POST /v1/auth/zalo/sandbox-login` · `setZaloDomainVerifier(code)` `POST /v1/auth/zalo/domain-verifier` · `getMe(role = CUSTOMER)` `GET /v1/auth/me` |
| **`appApi`** | `ROLES.CUSTOMER` | `getHome()` · `submitConsent(payload)` · `getQr()` · `getRewards(filter='all')` · `reserveRedemption(rewardId)` `POST /v1/app/redemptions/reserve` · `getWallet()` · `cancelRedemption(id)` · `getLedger(category='all')` · `claimBillPoints(claimCode)` `POST /v1/app/bills/claim` · `getMissions()` · `checkInDaily()` · `claimMission(code)` · `applyReferral(referralCode)` |
| **`posApi`** | `ROLES.STAFF_POS` | `getCatalog(params)` · `lookupMember(q)` · `createMember(payload)` · `assistReserveReward(memberId, rewardId)` · `claimBillForMember(claimCode, memberId)` · `previewPoints(payload)` · `createBill(payload)` · `getBills()` · `refundBill(billId, reason)` · `getPendingRedemptions()` · `confirmRedemption(oneTimeCode)` · `getStockInReceipts()` · `createStockIn(payload)` · `createSku(payload)` *(ẩn trên UI POS)* · `getSuppliers()` · `createSupplier(payload)` *(ẩn trên UI POS)* · `getCurrentShift(storeId)` · `openShift(payload)` · `closeShift(id, payload)` · `getShifts(storeId)` |
| **`portalApi`** | `ROLES.MERCHANT_ADMIN` | `getOverview()` · `getStores()` · `createStore(payload)` · `updateStore(id, payload)` · `getMembers(params)` · `createMember(payload)` · `updateMember(id, payload)` · `grantSegmentBonus(payload)` · `getMemberDetail(memberId)` · `mergeMembers(payload)` · `getSkus(params)` · `createSku(payload)` · `updateSku(id, payload)` · `toggleSku(id)` · `adjustInventory(payload)` · `getSuppliers()` · `createSupplier(payload)` · `updateSupplier(id, payload)` · `getStockInReceipts()` *(gọi `/v1/pos/inventory/stock-in` với role Admin)* · `createStockIn(payload)` · `getLedger(params)` · `reconcileLedger()` · `adjustPoints(payload)` · `getRules()` · `updateRules(payload)` · `simulateRules(payload)` · `getRewards()` · `createReward(payload)` · `updateReward(id, payload)` · `deleteReward(id)` · `getCampaigns()` · `createCampaign(payload)` · `updateCampaign(id, payload)` · `toggleCampaign(id)` · `updateWhitelabel(payload)` · `getAuditLogs(params)` · `getMissions()` · `createMission(payload)` · `updateMission(id, payload)` · `toggleMission(id)` · `getStaff()` · `createStaff(payload)` · `updateStaff(id, payload)` · `toggleStaff(id)` |
| **`openApi`** | `X-Api-Key` | `sendTransaction(apiKey, idempotencyKey, payload)` `POST /open/v1/transactions` (headers `X-Api-Key`, `Idempotency-Key`) · `getBalance(apiKey, params)` `GET /open/v1/balance` |

### 4.4 Shared Frontend Constants (`src/constants/index.js`) & Studio Media (`src/utils/productMedia.js`) `[VERIFIED]`

- **`src/constants/index.js`:** Export `ROLES` (`CUSTOMER`, `STAFF_POS`, `MERCHANT_ADMIN`), `ROLE_TABS` (3 tab kèm shortcut `1`/`2`/`3` và reactive `get label()`), `TIERS` (`STANDARD`, `GOLD`, `DIAMOND`), `TIER_META` (màu/tone dùng 100% `var(--...)`), `SAAS_PLANS` (`BASIC` max 2 chi nhánh & `openApi: false`, `BUSINESS` max 15, `ENTERPRISE` max 999), `LEDGER_TYPE_META` (10 loại bút toán), `REDEMPTION_STATUS_META` (4 trạng thái `RESERVED`/`CONFIRMED`/`CANCELLED`/`EXPIRED`), `REALTIME_EVENTS` (9 sự kiện SSE), `DEFAULT_HOME_BLOCKS` (`hero_card`, `quick_actions`, `featured_rewards`, `active_campaigns`), `PRESET_THEMES` (alias `WHITELABEL_PRESET_THEMES`), và 9 helper dịch nhãn (`getHomeBlockLabel`, `getTierLabel`, `getPlanLabel`, `getRewardTypeLabel`, `getCampaignTypeLabel`, `getMissionTypeLabel`, `getActorRoleLabel`, `getAuditActionLabel`, `getAuditEntityLabel`).
- **`src/utils/productMedia.js`:**
  - `PRODUCT_IMAGE_PRESETS` (8 ảnh studio tại `frontend/public/images/products/`): `cf-arabica`, `cf-croissant`, `cf-matcha`, `cf-coldbrew`, `cf-peachtea`, `cf-beans`, `gm-organic`, `gd-plant`.
  - `toPublicAssetUrl(rawPath)`: ghép `import.meta.env.BASE_URL` cho ảnh tương đối (tương thích cả Web `/` lẫn Zalo Mini App `base: ''`).
  - `resolveSkuImageUrl(sku)`: ưu tiên `sku.image_url`; nếu trống sẽ chuẩn hóa ASCII tên + danh mục SKU để map tự động về đúng 1 trong 8 ảnh studio (matcha → `cf-matcha`, cold brew → `cf-coldbrew`, trà/đào/tea → `cf-peachtea`, hạt/bean → `cf-beans`, bánh/croissant → `cf-croissant`, rau/sữa/trứng/gạo/organic → `gm-organic`, cây/chậu/sen đá/plant → `gd-plant`, mặc định `cf-arabica`).

---

## 5. Hợp đồng JSON Request / Response & Payload SSE Trọng yếu `[VERIFIED]`

Các cấu trúc trường JSON chính xác dưới đây được các màn hình Vue đọc trực tiếp (đặt bên trong trường `data` của `ApiResponse<T>`):

### 5.1 Workspace, Customer App & POS Payloads
- **`GET /api/v1/workspace/bootstrap`:**
  `{ demo_mode, zalo_config: { app_id, has_app_secret, redirect_uri, mini_app_id }, tenants: [{ id, code, name, saas_plan, api_key_preview, demo_api_key, whitelabel_config }], stores: [{ id, tenant_id, code, name, address, is_active }], sample_members: [{ id, tenant_id, member_code, full_name, phone, tier, available_points, locked_points, consent_accepted_at }] }`
- **`GET /api/v1/app/home`:**
  `{ tenant, member: { id, member_code, full_name, phone, tier, available_points, locked_points, lifetime_points, total_spent_vnd, consent_accepted_at }, tier_multiplier, tier_progress: { current_tier, next_tier, lifetime_points, current_threshold, next_threshold, progress_percent, points_to_next_tier }, expiring_soon_points, reserved_redemptions_count, featured_rewards: [...], active_campaigns: [...], welcome_bonus_points }`
- **`GET /api/v1/app/missions`:**
  `{ checkin: { current_streak, checked_in_today, today_reward_points, milestones: [{ day, points, claimed, is_today }] }, missions: [{ id, code, name, description, mission_type, reward_points, max_claims_per_member, claims_used, progress_current, progress_target, can_claim, claimed }], referral: { member_code, referred_by_code, referrals_count, max_referrals, inviter_reward_points, invitee_reward_points } }`
- **`POST /api/v1/pos/bills` (Request & Response):**
  - Request: `{ store_id, member_id?, items: [{ sku_id, quantity, note? }], manual_discount_vnd?, voucher_code?, payment_method: "CASH"|"BANK_QR"|"CARD", cash_received_vnd?, note? }`
  - Response: `{ id, bill_number, store_id, member_id, member_name, member_code, status, subtotal_vnd, manual_discount_vnd, voucher_discount_vnd, total_vnd, cash_received_vnd, change_due_vnd, payment_method, points_earned, sku_bonus_points, claim_code, claimable_points, claim_expires_at, claimed_at, note, created_at, items: [{ sku_id, sku_code, sku_name, quantity, unit_price_vnd, line_total_vnd, note }] }`
- **`GET /api/v1/pos/members/lookup?q=...`:**
  `{ member, tier_multiplier, tier_progress, vnd_to_next_tier, active_vouchers: [{ redemption_id, one_time_code, reward_name, discount_vnd, expires_at }], affordable_rewards: [{ id, code, name, reward_type, points_cost, discount_vnd, stock_available }] }`
- **`GET /api/v1/portal/overview` (`PortalOverviewResponseDto`):**
  ```json
  {
    "kpis": {
      "total_members": 3,
      "circulating_points": 5240,
      "locked_points": 0,
      "confirmed_redemptions": 1,
      "total_revenue_vnd": 350000,
      "completed_bills": 1,
      "open_shifts_count": 0
    },
    "daily_chart": [{ "day": "2026-12-16", "points_earned": 120, "points_redeemed": 0 }],
    "low_stock_alerts": [{ "kind": "SKU", "code": "CF-006", "name": "...", "remaining": 8 }],
    "store_breakdown": [{ "store_id": "uuid", "store_code": "CF-Q1", "store_name": "...", "completed_bills": 1, "revenue_vnd": 350000, "points_earned": 105 }],
    "recent_ledger": []
  }
  ```
- **`POST /api/open/v1/transactions`:**
  - Request: `{ member_code, external_order_id, amount_vnd }` (kèm header `X-Api-Key` & `Idempotency-Key`).
  - Response: `{ transaction_id, external_order_id, member_code, points_earned, available_points, tier, idempotent_replay }` (`true` khi phát lại cùng key + cùng payload; `409 CONFLICT` khi trùng key khác payload).

### 5.2 Payload 9 Sự kiện SSE Realtime (`useRealtimeSync.js`) `[VERIFIED]`
Mỗi frame SSE có dạng `event: <eventName>\ndata: {"event":"<eventName>","tenant_id":"...","payload":{...}}\n\n`:

| Sự kiện (`eventName`) | Các trường `payload` Frontend đọc | Phản ứng của `useRealtimeSync.js` |
| :--- | :--- | :--- |
| `points.earned` | `points_delta`, `bill_number?`, `external_order_id?`, `reason?` | `pushToast(points/warning)` + `pushNotification` + `fetchAppHomeData()` + `bumpSyncTick()` |
| `redemption.reserved` | `one_time_code`, `reward_name` | `pushNotification(warning)` (area `pos`/`redeem`) + `fetchAppHomeData()` + `bumpSyncTick()` |
| `redemption.confirmed` | `one_time_code`, `reward_name` | `pushToast(success)` + `pushNotification(success)` + `fetchAppHomeData()` + `bumpSyncTick()` |
| `redemption.released` | `one_time_code`, `points_released` | `pushToast(info)` + `pushNotification(info)` + `fetchAppHomeData()` + `bumpSyncTick()` |
| `bill.refunded` | `bill_number`, `points_delta` | `pushToast(warning)` + `pushNotification(warning)` + `fetchAppHomeData()` + `bumpSyncTick()` |
| `whitelabel.updated` | `whitelabel_config`, `saas_plan` | `updateActiveTenantWhitelabelLocally()` + `pushNotification` + `fetchAppHomeData()` + `bumpSyncTick()` |
| `shift.updated` | `shift_id`, `status` | `bumpSyncTick()` |
| `inventory.updated` | `store_id`, `sku_id` | `bumpSyncTick()` |
| `demo.reset` | `{}` | `resetNotifications()` + `bootstrapWorkspace()` |

---

## 6. Đặc tả Dữ liệu Auto-Seed 3 Thương hiệu Demo (`backend/src/seed/`) `[VERIFIED]`

Khi bảng `tenants` rỗng lúc boot (hoặc sau `POST /api/v1/demo/reset`), `seed/runner.rs` nạp đủ 3 tenant sau với 3 hội viên mẫu mỗi tenant (`GOLD`, `DIAMOND`, `STANDARD`), 1 rule `version=1` (`vnd_per_point = 10.000`, `STANDARD ×1.0`, `GOLD ×1.5 >= 1.000`, `DIAMOND ×2.0 >= 3.000`, `FLOOR`, `point_expiry_days = 365`), 2 chiến dịch mẫu (`WELCOME_BONUS +50`, `POINT_MULTIPLIER ×2`), 5 nhiệm vụ gamification, 2 NCC, 6 SKU (có `description`, `image_url`, và `bonus_points = 5` trên các SKU đặc trưng), và 3–4 quà tặng:

| Tenant `code` | Tên & Tagline | Gói SaaS & Demo `X-Api-Key` | White-label (`primary` / `soft`) | Chi nhánh (`stores`) | 6 SKUs (`image_url`) | Quà tặng (`rewards`) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`COFFEE`** | **Primera Specialty Coffee**<br>*Cà phê đặc sản & Tích điểm mỗi ly* | `BUSINESS`<br>`cf_live_demo_key_2026` (`cf_live_••••_2026`) | `#6F4E37` / `#FDF8F5`<br>grad `#5C3D2E → #2C1A12` | `CF-Q1` (Q1 Flagship)<br>`CF-TD` (Thảo Điền) | `CF-001..006` (`cf-arabica`, `cf-croissant`, `cf-matcha`, `cf-coldbrew`, `cf-peachtea`, `cf-beans`) · `bonus_points=5` trên `CF-004`, `CF-006` | `CF-V50K` (500đ), `CF-UPSIZE` (200đ), `CF-TUMBLER` (1.200đ GOLD), `CF-DRIP` (2.500đ DIAMOND) |
| **`GREEN_MART`** | **Green Mart Organic**<br>*Siêu thị xanh — Tích điểm mỗi giỏ hàng* | `BUSINESS`<br>`gm_live_demo_key_2026` (`gm_live_••••_2026`) | `#0F6A43` / `#ECFDF5`<br>grad `#136F48 → #083A24` | `GM-PMH` (Phú Mỹ Hưng)<br>`GM-BT` (Bình Thạnh) | `GM-001..006` (`/images/products/gm-organic.jpg`) · `bonus_points=5` trên `GM-001`, `GM-004` | `GM-V50K` (500đ), `GM-V100K` (950đ GOLD), `GM-TOTE` (300đ), `GM-BOX` (2.200đ DIAMOND) |
| **`GARDEN`** | **Primera Urban Garden**<br>*Nhà vườn đô thị — Chăm cây tích điểm* | **`BASIC`** *(test khóa Open API 403)*<br>`gd_live_demo_key_2026` (`gd_live_••••_2026`) | `#1D4ED8` / `#EFF6FF`<br>grad `#2563EB → #0F2557` | `GD-Q2` (An Phú)<br>`GD-GV` (Gò Vấp) | `GD-001..006` (`/images/products/gd-plant.jpg`) · `bonus_points=5` trên `GD-001`, `GD-003` | `GD-V50K` (500đ), `GD-SOIL` (250đ), `GD-POT` (1.000đ GOLD) |
