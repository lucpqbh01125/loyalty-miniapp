# 09 — TESTING & VALIDATION STRATEGY

> **Tài liệu chiến lược kiểm thử tự động, ma trận nghiệm thu chức năng và tiêu chí chất lượng cho PrimeraLabs Loyalty (`Miniapp-demo`).**
> Toàn bộ lệnh chạy, danh sách file test và assertion bên dưới đã được xác minh trực tiếp từ source code.
>
> **Quy ước gắn nhãn bằng chứng:** `[VERIFIED]` = xác minh từ source/test thực tế · `[INFERRED]` = suy luận từ nghiệp vụ đã triển khai · `[UNKNOWN / NEED VERIFICATION]` = chưa có trong repo.

---

## 1. Tổng quan Kim tự tháp Kiểm thử (Testing Pyramid) `[VERIFIED]`

| Tầng kiểm thử | Công cụ | Phạm vi thực tế trong repo | Lệnh thực thi |
|---|---|---|---|
| **Backend Unit Tests** | `cargo test --lib` | Pure domain logic (`rule_engine`, `tier`, `ledger`, `redemption`), JWT/HMAC (`common/auth`) & `try_catch` panic boundaries (`15` tests) | `cd backend && cargo test --lib` |
| **Backend Architecture & Utility Guard Tests** | `cargo test --test architecture_guard` | **10 bài test tích hợp** bảo vệ cấu trúc 9 tầng FoxGo, folder-per-service + `dtos/`, folder-per-repository, ranh giới SeaORM/Axum, giới hạn 250 dòng, phân trang, đối xứng i18n VI/EN (`>= 120` keys), **0 tiếng Việt hardcode**, **100% `try_controller`/`try_service`**, UTC+7, validation | `cd backend && cargo test --test architecture_guard` |
| **Backend Static Analysis** | `cargo clippy` | Cảnh báo biên dịch, anti-pattern Rust | `cd backend && cargo clippy --all-targets` |
| **Frontend Static Lint** | ESLint 10 Flat Config | Toàn bộ `frontend/src/**/*.{js,vue}` và `frontend/tests/**/*.js` | `cd frontend && pnpm run lint` |
| **Frontend Unit & Guardrail Tests** | Vitest 5 (`vitest run`) | **9 file test / 45 test cases** kiểm tra Design System, i18n 100%, Phân quyền Role, Ecosystem/CSV, Format, HTTP Client, White-label, Zalo Bridge | `cd frontend && pnpm test` |
| **Frontend Production & Mini App Builds** | Vite 6 (`vite build`) | Xác minh bundle Web SPA (`dist/`) và Zalo Mini App (`www/` + `app-config.json`) | `pnpm run build` · `pnpm run build:zalo` |
| **E2E Browser Automation (Playwright/Cypress)** | *(Chưa cấu hình)* `[UNKNOWN / NEED VERIFICATION]` | Hiện xác minh bằng quy trình kiểm thử E2E thủ công theo Ma trận Mục 4 | Thủ công trên `Split-View` & HTTP client |

> **Lưu ý Windows PowerShell (`[VERIFIED]`):** Nếu PowerShell chặn `pnpm.ps1` do ExecutionPolicy, hãy thay `pnpm` bằng `pnpm.cmd` (ví dụ: `pnpm.cmd run check`).

---

## 2. Chi tiết Bộ Kiểm thử Backend (`backend/`) `[VERIFIED]`

### 2.1. Integration & Architecture Guard Tests (`backend/tests/architecture_guard.rs` — 10 tests)

| # | Tên hàm test | Nội dung xác minh chính xác |
|---|---|---|
| 1 | `enforces_foxgo_layered_directory_structure` | Xác nhận đủ 9 thư mục tầng + `mod.rs` (`constants`, `common`, `domain`, `models`, `repositories`, `services`, `controllers`, `router`, `seed`), đồng thời cấm `src/modules/`, `src/router.rs` và `src/dtos/` rời. |
| 2 | `enforces_foxgo_service_dto_and_repository_folder_conventions` | Quét `src/services/`, `src/repositories/` và `src/models/entities/`: mọi service là folder `<module>_service/` kèm `dtos/` (`>= 14`); mọi repository là folder `<module>_repository/` gồm `base_repository/` + 21 domain repos (`>= 22`); đủ `>= 21` SeaORM entities trong `src/models/entities/`. |
| 3 | `enforces_strict_layer_isolation_zero_sql_outside_repositories_and_zero_axum_in_data_layers` | Quét đệ quy mọi `.rs` trong `src/`: cấm tuyệt đối `sqlx::query` trên toàn `src/`; cấm gọi SeaORM query/statement (`EntityTrait`, `ActiveModelTrait`, `Statement::from_`) ngoài `repositories/` & `models/`; cấm `use axum::` trong `repositories/`, `models/`, `domain/`, `constants/`, và `*/dtos/`. |
| 4 | `enforces_small_readable_files_max_250_lines` | Quét đệ quy mọi `.rs` trong `src/`: báo fail liệt kê tên file + số dòng nếu bất kỳ file nào vượt quá `250` dòng. |
| 5 | `pagination_and_sort_primitives_clamp_safely` | Kiểm tra `PaginationParams` kẹp `page=0 -> 1`, `per_page=500 -> 100`, tính `offset = (page-1)*per_page`, và `normalize_sort_direction` chặn SQL injection (`"DROP TABLE;"` → fallback default). |
| 6 | `i18n_locale_parsing_and_vi_en_parity` | Kiểm tra `Locale::from_accept_language`, `REQUEST_LOCALE.scope`, và duyệt toàn bộ `all_message_keys()` (`>= 120` keys, không trùng) đảm bảo `vi` & `en` khác rỗng, khác fallback, khác nhau và khớp placeholder `{0}`..`{4}`. |
| 7 | `enforces_zero_hardcoded_vietnamese_outside_i18n_and_seed` | Quét đệ quy `common/` (trừ `common/i18n/`), `domain/`, `controllers/`, `services/`, `repositories/` (trừ `seed_repository/` và `tenant_provisioning_repo.rs`) đảm bảo **0 ký tự tiếng Việt có dấu hardcode**. |
| 8 | `enforces_try_catch_boundaries_on_all_controllers_and_services` | Quét toàn bộ `src/controllers/*.rs` và `src/services/*/*.rs` (trừ `mod.rs` và `dtos/`): đảm bảo 100% `pub async fn` gọi `try_controller(` / `try_service(` và không có `pub fn` trần không bọc. |
| 9 | `vietnam_utc_plus_7_day_bounds_and_request_id_sanitization` | Kiểm tra `18:30 UTC` chuyển thành ngày hôm sau (`01:30 UTC+7`), `vn_day_utc_bounds` trả `[17:00 UTC hôm trước, 17:00 UTC cùng ngày)`, và `sanitize_or_generate_request_id` giữ ID hợp lệ / sinh UUID 36 ký tự khi phát hiện `\r\n`. |
| 10 | `validate_request_trait_works` | Xác minh `ValidateRequest` trim chuỗi hợp lệ và trả `Vec<FieldError>` khi chuỗi rỗng. |

### 2.2. Inline Unit Tests (`backend/src/**`)

| File nguồn | Nhóm nghiệp vụ được test |
|---|---|
| `src/domain/rule_engine.rs` | Công thức tích điểm cơ bản (`floor(net_amount_vnd / vnd_per_point)`), nhân hệ số hạng (`tier_multiplier`), nhân hệ số 1 chiến dịch `POINT_MULTIPLIER` cao nhất (`campaign_multiplier`), làm tròn (`FLOOR`/`ROUND`/`CEIL`), và giới hạn trần điểm/đơn (`max_points_per_bill`). |
| `src/domain/tier.rs` | Xếp hạng thành viên theo `lifetime_points` qua **3 hạng (`STANDARD` → `GOLD` >= 1.000 → `DIAMOND` >= 3.000)**, tiến độ `%` lên hạng kế tiếp và số điểm còn thiếu. |
| `src/domain/ledger.rs` | Kiểm tra bất biến cộng/trừ điểm không âm, tính bù trừ hoàn trả `compute_refund_compensation` (có ghi nhận `shortfall`), và đối soát sổ cái từ `0/0` (`reconcile_member_ledger`). |
| `src/domain/redemption.rs` | Sinh mã đổi quà một lần (`RDM-XXXXXX` bỏ `0/O/1/I`), kiểm tra hết hạn (`expires_at`) và chuyển trạng thái (`RESERVED` → `CONFIRMED` / `CANCELLED` / `EXPIRED`). |
| `src/common/auth.rs` | Tạo & giải mã JWT (`HS256`), kiểm tra claim `role`/`tenant_id`/`sub`, từ chối token sai chữ ký hoặc hết hạn. |
| `src/common/try_catch.rs` | Xác minh `try_service` & `try_controller` bắt panic bất ngờ thành `AppError::Internal` (500 an toàn) và giữ nguyên lỗi nghiệp vụ `4xx`. |

### 2.3. Lệnh kiểm thử toàn diện Backend

```bash
cd backend
cargo fmt --check
cargo clippy --all-targets
cargo test
```

---

## 3. Chi tiết Bộ Kiểm thử Frontend (`frontend/tests/` — 9 files · 45 tests) `[VERIFIED]`

Toàn bộ lệnh hợp nhất 1 bước:

```bash
cd frontend
pnpm run check
# Tương đương: pnpm run lint && pnpm run test && pnpm run build
```

Bảng chi tiết **9 file test Vitest**:

| # | File test | Trọng tâm xác minh (`[VERIFIED]`) |
|---|---|---|
| 1 | `tests/designSystem.test.js` | • `main.css` chứa đúng 1 khai báo `html { font-size: 14px; }`, **0 đơn vị `px`** ở `tokens.css` và bất kỳ file nào khác trong `src/`.<br>• **0 màu thô** (`#hex`, `rgb()`, `hsl()`) ngoài `tokens.css` & `themeTokens.js`.<br>• `VButton` dùng `calc(var(--btn-h) - var(--btn-lip))`; `CCard` giữ `overflow: visible`.<br>• Admin & POS dùng chung `WorkspaceLayout`; tất cả view Admin & POS đều sử dụng `PageHeader`, `CCard`, `VButton`.<br>• `tokens.css` giữ nguyên các block `html.dark` và `html.dark .iphone-screen`. |
| 2 | `tests/fullI18nCoverage.test.js` | • So sánh đệ quy 100% key giữa `src/i18n/locales/vi.js` và `en.js`.<br>• Khớp 100% tập `{placeholder}` giữa `vi` và `en` cho mọi key.<br>• Quét toàn bộ `src/` đảm bảo mọi key tĩnh gọi qua `t()`, `$t()`, `titleKey`, `messageKey` đều tồn tại ở cả 2 locale.<br>• Cấm hardcode ký tự tiếng Việt có dấu ngoài `vi.js` và `VLanguage.vue`.<br>• Xác nhận `http.client.js` gắn `Accept-Language` động theo ngôn ngữ hiện tại. |
| 3 | `tests/roleFeatures.test.js` | • Phân quyền POS vs Admin: `PosInventoryView.vue` không gọi `posApi.createSku` hay `posApi.createSupplier`.<br>• Xác minh các tính năng POS trọng yếu: Quick Member, Parked Bills, Cashier Copilot, in hóa đơn 80mm kèm Claim QR (`PRIMERA_CLAIM\|`).<br>• Cấm hoàn toàn `v-html` và cấm ký tự `₫` trong toàn bộ `src/`. |
| 4 | `tests/ecosystemExpansion.test.js` | • Kiểm tra `exportCsv.js`: UTF-8 BOM `\uFEFF`, quote ký tự đặc biệt, thoát công thức (`=`, `+`, `-`, `@`, `\t`, `\r` → thêm `'`).<br>• Xác minh **`PosCheckoutView.vue` hiển thị `sku.bonus_points`** và **`PortalCatalogInventoryView.vue` có `skuForm.bonus_points`**; đồng thời xác minh đã xóa hoàn toàn `PosVietQrModal.vue` / SePay (`sepay`, `vietqr`, `createSePayCheckout`).<br>• Xác minh sự hiện diện của các tính năng mở rộng: Missions, Streak Check-in, Referrals, POS Shifts, Admin Staff CRUD, Overview `store_breakdown`, CSV export. |
| 5 | `tests/format.test.js` | • Kiểm tra `useFormat`: `formatCurrency` trả về định dạng `VND` không có `₫`, xử lý số `0`/âm/`null`/`NaN`, `formatNumber`, `formatDateTime`. |
| 6 | `tests/httpClient.test.js` | • Kiểm tra `http.client.js`: gắn đúng JWT theo `role` (`CUSTOMER`, `STAFF_POS`, `MERCHANT_ADMIN`), gắn `X-Tenant-Id` + `Accept-Language`, hỗ trợ `X-Api-Key` + `Idempotency-Key` cho Open API, `AbortController` (`ERR_CANCELED`), timeout `408 REQUEST_TIMEOUT`, và parse `ApiClientError` cho lỗi `4xx/5xx`. |
| 7 | `tests/notificationI18n.test.js` | • Kiểm tra `notification.store.js`: lưu thông báo theo `titleKey`/`messageKey`/`params` (không đóng cứng chuỗi đã dịch) để khi người dùng chuyển `VI <-> EN`, toàn bộ lịch sử thông báo dịch động ngay lập tức. |
| 8 | `tests/whitelabel.test.js` | • Kiểm tra `useWhiteLabel` và `themeTokens.js`: áp dụng biến CSS `--brand-primary`, `--brand-soft`, `--brand-gradient` khi đổi Tenant (`COFFEE`, `GREEN_MART`, `GARDEN`), kiểm tra `resolveSortedHomeBlocks` (`hero_card`, `quick_actions`, `featured_rewards`, `active_campaigns`) và fallback an toàn. |
| 9 | `tests/zaloBridge.test.js` | • Kiểm tra `src/services/zalo.bridge.js` phát hiện môi trường Zalo Native (`?native=1` / `zmp-sdk`), fallback trình duyệt Web, kiểm tra `app-config.json` (`title: "Primera Loyalty"`) và `zmp-cli.json` (`appId: "354838590194035512"`, `name: "PrimeraLoyalty"`). |

---

## 4. Ma trận Nghiệm thu Chức năng E2E (Functional Acceptance Matrix) `[VERIFIED]`

Sau khi khởi chạy toàn bộ stack (PostgreSQL + Rust Backend `:8080` + Vue Frontend `:5173`), kiểm thử nghiệm thu phải đi qua đầy đủ 10 kịch bản sau:

| # | Kịch bản kiểm thử | Đường dẫn / Endpoint | Kết quả kỳ vọng (Acceptance Criteria) |
|---|---|---|---|
| **E2E-01** | **Health & Auto-Seed 3 Tenants** | `GET /api/v1/health` · `GET /api/v1/workspace/bootstrap` | Trả `200 OK`; có đủ 3 thương hiệu mẫu (`COFFEE`, `GREEN_MART`, `GARDEN`) với màu sắc white-label, sản phẩm, quà tặng, thành viên riêng biệt. |
| **E2E-02** | **Chuyển Tenant & Cô lập dữ liệu** | Thanh `UnifiedWorkspaceBar` | Chuyển từ `COFFEE` sang `GREEN_MART`: màu `--brand-primary` đổi lập tức; danh sách sản phẩm POS, thành viên, quà tặng, sổ điểm chỉ hiển thị đúng dữ liệu của Tenant được chọn. |
| **E2E-03** | **Split-View Realtime SSE (POS ↔ Customer)** | Mở `Split-View` (`/pos` + `/app`) | Thu ngân thanh toán đơn hàng cho thành viên ở bên phải → `available_points` trên màn hình iPhone bên trái tự nhảy số (`useCountUp`) qua sự kiện SSE `points.earned` và hiện toast/thông báo trong `< 2 giây` không cần reload trang. |
| **E2E-04** | **Hóa đơn khách vãng lai & Claim QR 48h** | `POST /api/v1/pos/bills` (không gắn member) → `POST /api/v1/app/bills/claim` | Hóa đơn 80mm in ra mã QR định dạng `PRIMERA_CLAIM\|<TENANT_CODE>\|<CLAIM_CODE>`. Khách nhập/quét mã → nhận điểm 1 lần duy nhất; quét lại lần 2 bị chặn (`409 CONFLICT`). |
| **E2E-05** | **Đổi quà 2 bước (Reserve → Confirm) & Hủy** | `POST /api/v1/app/redemptions/reserve` → `POST /api/v1/pos/redemptions/confirm` | Khách đổi quà: khóa `locked_points` + tăng `stock_reserved`, sinh mã `RDM-XXXXXX` trạng thái `RESERVED` (`15 phút`). Thu ngân quét/nhập mã xác nhận → trạng thái thành `CONFIRMED`; xác nhận lại lần 2 bị từ chối (`409`). Hủy khi còn `RESERVED` (`POST /api/v1/app/redemptions/{id}/cancel`) hoàn lại điểm & tồn kho. |
| **E2E-06** | **Hoàn trả hóa đơn & Thu hồi điểm** | `POST /api/v1/pos/bills/{id}/refund` | Tạo bút toán bù trừ (`REFUND_COMPENSATE`) trên sổ điểm bất biến, hoàn trả tồn kho SKU về `store_inventories`, cập nhật lại `available_points` (không âm) và phát SSE `bill.refunded`. |
| **E2E-07** | **Immutable Ledger DB Trigger** | SQL trực tiếp: `UPDATE`/`DELETE` trên `point_ledger_entries` | PostgreSQL từ chối bằng exception từ trigger `trg_prevent_ledger_mutation`. Chỉ `POST /api/v1/demo/reset` (thiết lập `SET LOCAL primera.allow_demo_reset = 'true'`) mới xóa được dữ liệu demo. |
| **E2E-08** | **Open API v1 & Idempotency Replay / Conflict** | `POST /api/open/v1/transactions` với `X-Api-Key` & `Idempotency-Key` | Gửi lần 1: tạo giao dịch `200`. Gửi lần 2 cùng key + cùng payload: trả đúng response cũ (`"idempotent_replay": true`), **không cộng điểm 2 lần**. Gửi lần 3 cùng key + khác payload: trả `409 CONFLICT`. |
| **E2E-09** | **Ca bán hàng (POS Shifts) & Phân quyền Kho** | `/pos?tab=shifts`, `/pos?tab=inventory`, `/portal?section=catalog_inventory`, `/portal?section=whitelabel` | Mở ca → bán hàng → đóng ca khớp chênh lệch tiền mặt. Tại `/pos?tab=inventory` chỉ có thao tác xem tồn & nhập hàng; tạo SKU/NCC mới chỉ khả dụng tại `/portal?section=catalog_inventory`. |
| **E2E-10** | **Điểm danh Streak, Nhiệm vụ, Giới thiệu & Chế độ Zalo Native** | `/app` (tab `missions`), `/app?native=1` | Điểm danh 1 lần/ngày theo ngày UTC+7 Việt Nam (điểm danh lần 2 cùng ngày báo `409`). Truy cập `/app?native=1` ẩn thanh `UnifiedWorkspaceBar` và khung iPhone giả lập, render full-screen cho Zalo WebView. |

---

## 5. Cổng nghiệm thu trước khi bàn giao (Release Quality Gate) `[VERIFIED]`

Một bản dựng / PR chỉ được coi là **ĐẠT (PASS)** khi đồng thời vượt qua 5 cổng sau:

1. **Backend Format & Lint:** `cargo fmt --check` và `cargo clippy --all-targets` không báo lỗi.
2. **Backend Tests:** `cargo test` báo **0 failed** (bao gồm 15 unit tests và 10 tests trong `architecture_guard.rs`).
3. **Frontend Lint:** `pnpm run lint` báo **0 errors**.
4. **Frontend Guardrail Tests:** `pnpm test` báo **9/9 file pass (45/45 tests)**.
5. **Dual Build:** Cả `pnpm run build` (Web SPA → `dist/`) và `pnpm run build:zalo` (Zalo Mini App → `www/` + `app-config.json`) đều hoàn thành với exit code `0`.
