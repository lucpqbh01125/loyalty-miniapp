# 08 — CODING STANDARDS & QUALITY GUARDRAILS

> **Tài liệu quy chuẩn mã nguồn, đặt tên, tách tầng, xử lý lỗi và các guardrail tự động của dự án PrimeraLabs Loyalty (`Miniapp-demo`).**
> Mọi quy tắc dưới đây được trích xuất và xác minh trực tiếp từ `backend/tests/architecture_guard.rs`, `frontend/eslint.config.js`, và `frontend/tests/*.test.js`.
>
> **Quy ước gắn nhãn bằng chứng:** `[VERIFIED]` = xác minh từ source/test thực tế · `[INFERRED]` = suy luận từ mẫu triển khai xuyên suốt repo · `[UNKNOWN / NEED VERIFICATION]` = chưa đủ dữ liệu xác minh.

---

## 1. Quy tắc bất biến (Non-Negotiable Architecture Guardrails) `[VERIFIED]`

Dự án có các **automated architectural guard tests** chạy trên cả Backend (`cargo test`) và Frontend (`pnpm test`, `pnpm run lint`). Vi phạm bất kỳ quy tắc nào bên dưới sẽ làm **fail CI / test suite ngay lập tức**:

| # | Phạm vi | Quy tắc bắt buộc | Test / Tool kiểm soát |
|---|---|---|---|
| 1 | Backend | Bắt buộc tồn tại đủ 9 tầng FoxGo trong `backend/src/` kèm `mod.rs`: `constants`, `common`, `domain`, `models`, `repositories`, `services`, `controllers`, `router`, `seed`. Cấm `src/modules/`, `src/router.rs` và `src/dtos/` rời | `enforces_foxgo_layered_directory_structure` |
| 2 | Backend | **100% folder-per-service kèm `dtos/`** (`src/services/<module>_service/{mod.rs, *.rs, dtos/mod.rs, dtos/*_dto.rs}`), **100% folder-per-repository** (`base_repository/` + 21 domain repos = `>= 22` folders), và đủ **21 SeaORM Entities** trong `src/models/entities/` | `enforces_foxgo_service_dto_and_repository_folder_conventions` |
| 3 | Backend | **0 câu lệnh `sqlx::query`** trên toàn `backend/src/` (mọi truy vấn dùng SeaORM `Entity` / `BaseRepository<E>` trong `src/repositories/`); cấm gọi SeaORM query trực tiếp ngoài `repositories/` & `models/` | `enforces_strict_layer_isolation_zero_sql_outside_repositories_and_zero_axum_in_data_layers` |
| 4 | Backend | **0 lệnh `use axum::`** bên trong `repositories/`, `models/`, `domain/`, `constants/`, và mọi `services/*/dtos/` | nt |
| 5 | Backend | **Mọi file `.rs` trong `backend/src/` phải `<= 250` dòng** | `enforces_small_readable_files_max_250_lines` |
| 6 | Backend | **100% đối xứng song ngữ `vi`/`en` & placeholder `{0}`..`{4}`** cho toàn bộ `all_message_keys()` (`>= 120` keys trong `common/i18n/`) + **0 chuỗi tiếng Việt có dấu hardcode** ngoài `common/i18n/` và seed demo (`seed_repository/`, `tenant_provisioning_repo.rs`) | `i18n_locale_parsing_and_vi_en_parity`, `enforces_zero_hardcoded_vietnamese_outside_i18n_and_seed` |
| 7 | Backend | **100% `try/catch` boundary (`try_controller` / `try_service`)** trên mọi `pub async fn` của `src/controllers/*.rs` và `src/services/*/*.rs` (bắt cả panic qua `AssertUnwindSafe::catch_unwind`, log 5xx kèm `context` + `request_id` + `locale`, không lộ SQL/reqwest/panic thô ra client) | `enforces_try_catch_boundaries_on_all_controllers_and_services` |
| 8 | Frontend | **Pure JavaScript ESM (`"type": "module"`)**, 0 TypeScript, 0 Tailwind CSS | `frontend/package.json` |
| 9 | Frontend | **0 đơn vị `px`** trong toàn bộ `frontend/src/` trừ đúng 1 khai báo gốc `html { font-size: 14px; }` trong `src/styles/main.css` (`1rem = 14px`; `tokens.css` chứa **0** đơn vị `px`) | `tests/designSystem.test.js` |
| 10 | Frontend | **0 mã màu thô** (`#hex`, `rgb()`, `rgba()`, `hsl()`, `hsla()`) ngoài `src/styles/tokens.css` và `src/styles/themeTokens.js` | `tests/designSystem.test.js` |
| 11 | Frontend | **0 `v-html`** trong toàn bộ `frontend/src/` (chống XSS tuyệt đối) | `tests/roleFeatures.test.js` |
| 12 | Frontend | **0 ký hiệu `₫`** trong toàn bộ `frontend/src/` (bắt buộc hiển thị tiền tệ `VND` qua `formatCurrency`) | `tests/roleFeatures.test.js` |
| 13 | Frontend | **0 chuỗi tiếng Việt có dấu hardcode** ngoài `src/i18n/locales/vi.js` và `src/components/ui/VLanguage.vue` | `tests/fullI18nCoverage.test.js` |
| 14 | Frontend | **100% đối xứng key & `{placeholder}`** (đệ quy) giữa `src/i18n/locales/vi.js` và `src/i18n/locales/en.js`; mọi key tĩnh trong `t()`/`$t()`/`titleKey`/`messageKey` đều tồn tại | `tests/fullI18nCoverage.test.js` |
| 15 | Frontend | `VButton` phải dùng budget chiều cao 3D lip `calc(var(--btn-h) - var(--btn-lip))`; `CCard` giữ `overflow: visible`; Admin & POS dùng chung `WorkspaceLayout` + `PageHeader` + `CCard` + `VButton` | `tests/designSystem.test.js` |
| 16 | Frontend | Chống CSV Formula Injection: mọi cell bắt đầu bằng `=`, `+`, `-`, `@`, `\t`, `\r` phải thêm dấu `'` đầu chuỗi và xuất kèm UTF-8 BOM `\uFEFF` | `tests/ecosystemExpansion.test.js` |

---

## 2. Chuẩn Code Backend (Rust 2021 · Axum 0.8 · SeaORM 1.1) `[VERIFIED]`

### 2.1. Quy tắc chia tầng, SeaORM Query Builder & `BaseRepository<E>`

- **Phụ thuộc một chiều (Unidirectional Dependency):**
  ```
  router -> controllers -> services/<module>_service/ (service + dtos/) -> repositories/<module>_repository/ (BaseRepository<E> + SeaORM) -> models (entities/ + views)
                                                                        -> domain (pure functions)
              common & constants (dùng chéo; constants/models/domain/repositories/dtos cấm use axum::)
  ```
- **Chuẩn viết truy vấn SeaORM kiểu Eloquent / FoxGo (`src/repositories/base_repository/`):**
  - Mọi hàm repository nhận **`db: &C` (`C: sea_orm::ConnectionTrait`)** để chạy linh hoạt cả trên `&state.db` (`DatabaseConnection`) lẫn `&tx` (`DatabaseTransaction`).
  - Luôn ưu tiên **`BaseRepository::<E>::query_for_tenant(tenant_id)`**, `find_by_id_scoped`, `lock_by_id_scoped` (`.lock_exclusive()` → `SELECT ... FOR UPDATE`), `create`, `update`, `delete_scoped`, `count_scoped`, `paginate` (`PaginatorTrait`) và `ilike_any` thay vì viết SQL thô.
  - **Partial update an toàn (kiểu FoxGo):** dùng `existing.into_active_model()` và chỉ gán `Set(...)` cho các trường thay đổi; trường `Option` không được truyền giữ nguyên `Unchanged`/`NotSet` (không ghi đè `NULL`).
  - Khi dùng `OnConflict::columns(...).do_nothing()` trên `Entity::insert_many(...)`, **bắt buộc** nối `.do_nothing()` trên builder để tránh `DbErr::RecordNotInserted` khi 0 dòng được chèn.
  - Chỉ dùng `Statement::from_sql_and_values(DbBackend::Postgres, ...)` cho các truy vấn phân tích đặc thù PostgreSQL (`generate_series` CTE, `UNION ALL`, `FILTER (WHERE ...)`, `SET LOCAL primera.allow_demo_reset`), luôn cast `::bigint` cho `SUM(...)`.
- **Chuẩn tổ chức thư mục FoxGo & tách file chủ động:**
  - Mọi Service trong `src/services/` đều là folder `<module>_service/` (kèm `mod.rs`, file `<module>_service.rs` hoặc các sub-service, và thư mục `dtos/` nội bộ). Khi 1 file nghiệp vụ tiến gần `200–220` dòng, tách thêm file con ngay trong folder đó. Ví dụ thực tế trong repo:
    - `src/services/pos_bill_service/` (`mod.rs`, `bill_checkout_service.rs`, `bill_checkout_tx.rs`, `bill_claim_service.rs`, `bill_preview_service.rs`, `bill_refund_service.rs`, `dtos/{mod.rs, pos_bill_dto.rs}`)
    - `src/services/inventory_service/` (`mod.rs`, `portal_sku_service.rs`, `pos_catalog_service.rs`, `stock_service.rs`, `supplier_service.rs`, `dtos/{mod.rs, inventory_dto.rs, sku_dto.rs, supplier_dto.rs}`)
    - `src/services/audit_log_service/` (`mod.rs` với `#[allow(clippy::module_inception)]`, `audit_log_service.rs`, `dtos/{mod.rs, audit_log_dto.rs}`)
  - Mọi Repository trong `src/repositories/` đều là folder `<module>_repository/` (gồm `base_repository/` + 21 domain repos = 22 folders; tách `*_read_repo.rs` & `*_write_repo.rs` khi > 200 dòng):
    - `src/repositories/base_repository/` (`mod.rs`, `base_repository.rs`)
    - `src/repositories/point_ledger_repository/` (`mod.rs`, `ledger_read_repo.rs`, `ledger_write_repo.rs`)
    - `src/repositories/reward_repository/` (`mod.rs`, `reward_read_repo.rs`, `reward_write_repo.rs`)
    - `src/repositories/redemption_repository/` (`mod.rs`, `redemption_read_repo.rs`, `redemption_write_repo.rs`)
    - `src/repositories/sku_repository/` (`mod.rs`, `sku_read_repo.rs`, `sku_write_repo.rs`)
  - `src/seed/` (`mod.rs`, `runner.rs`, `specs_coffee.rs`, `specs_green_mart.rs`, `specs_garden.rs`, `types.rs`)

### 2.2. Quy ước đặt tên Backend

| Thành phần | Quy ước | Ví dụ thực tế `[VERIFIED]` |
|---|---|---|
| Crate & package | `snake_case` | `primera_loyalty_be` |
| Folder & file `.rs` | `snake_case` | `bill_checkout_service.rs`, `redemption_repo.rs` |
| Controller file | `<domain>_controller.rs` | `pos_controller.rs`, `zalo_auth_controller.rs` |
| Service folder & file | `services/<module>_service/{mod.rs, <action>_service.rs, dtos/}` | `services/pos_bill_service/bill_checkout_service.rs`, `services/audit_log_service/audit_log_service.rs` |
| DTO file (trong Service) | `services/<module>_service/dtos/<entity>_dto.rs` | `services/pos_bill_service/dtos/pos_bill_dto.rs`, `services/dashboard_service/dtos/dashboard_dto.rs` |
| Repository folder & file | `repositories/<module>_repository/{mod.rs, <repo>.rs}` | `repositories/base_repository/base_repository.rs`, `repositories/point_ledger_repository/ledger_write_repo.rs` |
| DTO structs | `<Action><Entity>Request` / `<Entity>Response` / `<Entity>Item` | `CreateBillRequest`, `PortalOverviewResponseDto` |
| SeaORM Entities & Views | `entities/<entity>.rs` (`DeriveEntityModel`) · `<domain>.rs` (`FromQueryResult`) | `entities::campaign::Entity`, `CampaignView`, `LedgerEntryView` |
| Constants | `SCREAMING_SNAKE_CASE` | `ENTRY_EARN_BILL`, `ROLE_MERCHANT_ADMIN`, `REDEMPTION_RESERVED` |
| SQL Tables / Columns | `snake_case` số nhiều (bảng), số ít (cột), `UUID` PK | `point_ledger_entries`, `tenant_id`, `created_at` |
| Migrations | `YYYYMMDDNNNN_snake_case_description.sql` | `202612160007_add_sku_image_url.sql` |

### 2.3. Chuẩn Validation & DTO (`common/validation.rs`) `[VERIFIED]`

- Mọi request DTO có dữ liệu nhập từ client đều implement trait `ValidateRequest`:
  ```rust
  pub trait ValidateRequest {
      fn validate(&mut self) -> Result<(), Vec<FieldError>>;
  }
  ```
- Hàm `validate(&mut self)` vừa **chuẩn hóa tại chỗ** (`.trim()`, `.to_uppercase()`, `.to_lowercase()`) vừa gom tất cả lỗi vào `Vec<FieldError>` (`field`, `message`) rồi trả `AppError::Validation(errs)`.
- Query phân trang dùng `PaginationParams { page, per_page }.normalized()` — tự động kẹp `page >= 1`, `per_page` trong `1..=100` để ngăn DoS tải bảng lớn.
- Query sắp xếp dùng `normalize_sort_direction(input, default)` — whitelist đúng `"ASC"` hoặc `"DESC"`, tuyệt đối không nội suy chuỗi người dùng vào SQL `ORDER BY`.

### 2.4. Chuẩn xử lý lỗi, `try/catch` & Song ngữ (`common/error.rs`, `common/try_catch.rs`, `common/i18n/`, `common/response.rs`) `[VERIFIED]`

- Mọi `pub async fn` trong `src/controllers/*.rs` **bắt buộc** trả `Result<..., AppError>` và bọc thân hàm trong `try_controller("<controller>::<action>", async move { ... }).await`.
- Mọi `pub async fn` trong `src/services/<module>_service/*.rs` **bắt buộc** trả `Result<..., AppError>` và bọc thân hàm trong `try_service("<service>::<fn>", async { ... }).await`.
- `try_controller` / `try_service` (`src/common/try_catch.rs`) dùng `futures_util::FutureExt::catch_unwind(AssertUnwindSafe(fut))`:
  - Giữ nguyên mã lỗi nghiệp vụ `4xx` (`BadRequest`/`Unauthorized`/`Forbidden`/`NotFound`/`Conflict`/`Validation`).
  - Bắt mọi panic bất ngờ và chuyển thành `AppError::Internal(...)` → trả HTTP `500` an toàn với thông điệp song ngữ `t("internal_error")`, tuyệt đối không rò rỉ SQL/stack trace/reqwest error ra client.
  - Ghi log `tracing::error!` đầy đủ `context`, `request_id` (`current_request_id()`), `locale` (`current_locale()`).
- **Song ngữ Backend 100% (`src/common/i18n/`):** `request_id_middleware` trích xuất `Accept-Language` một lần mỗi request và bọc toàn bộ luồng xử lý bằng `REQUEST_LOCALE.scope(locale, ...)`. Mọi tầng (`controllers`, `services`, `dtos`, `domain`, `repositories`, `common`) gọi `t("key")`, `ts("key")`, hoặc `t_args("key", &[...])` để tự động dịch sang `Locale::Vi` hoặc `Locale::En`. Mọi key mới phải đăng ký trong `KEYS` và `lookup` ở đúng catalog file (`catalog_common`, `catalog_validation`, `catalog_controllers`, `catalog_services_a|b|c`) với đủ cả `Vi` và `En`.

### 2.5. Chuẩn Transaction, Concurrency, Timezone & Realtime `[VERIFIED]`

- **Múi giờ nghiệp vụ:** Mọi phép tính theo ngày (điểm danh, giới hạn ngày, biểu đồ 7 ngày, ca bán hàng) bắt buộc dùng **UTC+7 Việt Nam** thông qua `common::time::{to_vn_date, vn_day_utc_bounds}`. Cấm dùng `Utc::now().date_naive()` làm ranh giới ngày nghiệp vụ.
- **Chuẩn ghi Sổ điểm bất biến (Immutable Ledger Pattern):**
  1. Mở SeaORM transaction `let tx = state.db.begin().await?;` (`sea_orm::TransactionTrait`).
  2. Khóa hàng thành viên bằng `BaseRepository::<member::Entity>::lock_by_id_scoped(&tx, tenant_id, member_id)` (`.lock_exclusive()` → `SELECT ... FOR UPDATE`) hoặc khóa `redemptions` / `store_inventories` / `pos_bills` tương ứng để chống race condition & double-spend.
  3. Gọi `loyalty_service::append_ledger_and_update_member(&tx, ...)` — thực hiện `INSERT` vào `point_ledger_entries` qua `point_ledger_repository` (chỉ append, không bao giờ `UPDATE`/`DELETE`), cập nhật `members.available_points`, `members.locked_points`, `members.lifetime_points`, và tự tính lại `members.tier` qua `domain::tier::evaluate_tier`.
  4. Ghi nhận truy vết `common::audit::write_audit_log(&tx, ...)` trong cùng transaction.
  5. `tx.commit().await?;`
  6. **Chỉ sau khi `commit()` thành công**, mới gọi `state.realtime.publish(...)` phát SSE event ra `RealtimeHub` (tránh phát sự kiện ma nếu DB rollback).
- **Truy vết Request ID:** Middleware `common/middleware.rs` đọc `x-request-id`, lọc ký tự hợp lệ qua `sanitize_or_generate_request_id` (chặn CRLF injection; tạo UUID v4 mới nếu không hợp lệ) và phản hồi lại ở cả HTTP header lẫn JSON body.
- **Cô lập Multi-Tenant:** Mọi query đọc/ghi dữ liệu nghiệp vụ phải lọc tường minh `WHERE tenant_id = $1` lấy từ JWT claims (`AuthContext.tenant_id`) hoặc API Key (`OpenApiContext.tenant_id`), **không bao giờ tin `tenant_id` gửi từ body/query của client** (ngoại trừ các luồng chuyển ngữ cảnh công khai/demo đã được thiết kế riêng).

---

## 3. Chuẩn Code Frontend (Vue 3.5 Pure JS ESM · Vite 6) `[VERIFIED]`

### 3.1. ESLint 10 Flat Config (`frontend/eslint.config.js`)

Áp dụng cho `src/**/*.{js,vue}` và `tests/**/*.js` (bỏ qua `dist/**`, `node_modules/**`):
- Kết hợp `@eslint/js` (`js.configs.recommended`) và `eslint-plugin-vue` (`flat/recommended`).
- Các quy tắc lỗi nghiêm (`error`):
  - `no-var: 'error'` — cấm tuyệt đối `var`.
  - `prefer-const: 'error'` — dùng `const` cho mọi biến không gán lại.
  - `eqeqeq: ['error', 'always', { null: 'ignore' }]` — luôn dùng `===` / `!==`.
  - `no-unused-vars: ['error', { argsIgnorePattern: '^_', varsIgnorePattern: '^_' }]` — tham số/biến cố ý bỏ qua phải có tiền tố `_`.
- Quy tắc cảnh báo (`warn`):
  - `no-console: ['warn', { allow: ['warn', 'error'] }]` — không để sót `console.log` trong `src/`.
- Các quy tắc format HTML của Vue được tắt để giữ linh hoạt với Prettier (`vue/max-attributes-per-line`, `vue/html-indent`, `vue/attributes-order`, `vue/multi-word-component-names`, v.v.).

### 3.2. Quy ước đặt tên Frontend `[VERIFIED]`

| Loại file / Thành phần | Quy ước | Ví dụ thực tế |
|---|---|---|
| Vue SFC Components | `PascalCase.vue` | `VButton.vue`, `DigitalMemberCard.vue` |
| Page Views | `PascalCaseView.vue` theo nhóm `customer-app/`, `mini-pos/`, `merchant-portal/`, `auth/` | `PosCheckoutView.vue`, `PortalOverviewView.vue` |
| UI Primitives (FoxGo) | Tiền tố `V*` / `C*` / `Base*` | `VButton`, `VInput`, `VSelect`, `CCard`, `BaseModal` |
| Reactive Stores | `<domain>.store.js` (module-level `reactive`) | `workspace.store.js`, `toast.store.js` |
| Composables | `use<Name>.js` | `useFormat.js`, `useRealtimeSync.js`, `useWhiteLabel.js` |
| API modules | `src/api/http.client.js` & `src/api/index.js` | `workspaceApi`, `authApi`, `appApi`, `posApi`, `portalApi`, `openApi` |
| Utilities & Services | `camelCase.js` / `kebab.role.js` | `exportCsv.js`, `productMedia.js`, `zalo.bridge.js` |
| CSS Custom Properties | `--<nhóm>-<tên>` (`kebab-case`) | `--brand-primary`, `--btn-h`, `--btn-lip`, `--radius-lg` |
| i18n Keys | `camelCase` phân cấp theo màn hình/module | `pos.checkout.submitBtn`, `portal.overview.title` |

### 3.3. Quy chuẩn Vue SFC (`<script setup>`) `[VERIFIED]`

- **Thứ tự block chuẩn trong `.vue`:** `<script setup>` → `<template>` → `<style scoped>` (hoặc `<style>` chỉ cho global utility).
- **Không dùng Options API** (`data()`, `methods:`, `mounted()`); toàn bộ 55 component sử dụng Composition API `<script setup>`.
- **Tái sử dụng UI chuẩn trước khi tạo mới:**
  - Mọi view trong **Admin Portal (`/portal/*`)** và **Mini POS (`/pos/*`)** phải được bọc trong `WorkspaceLayout`, tiêu đề dùng `PageHeader`, khối nội dung dùng `CCard`, nút hành động dùng `VButton`, input/select dùng `VInput`/`VSelect`, modal dùng `BaseModal` (desktop) hoặc `BaseBottomSheet` (mobile customer app), và trạng thái tải/rỗng/lỗi dùng `AsyncStateBlock`.
  - Các component nền đã được đăng ký toàn cục bởi `FoxgoUiPlugin` (`src/components/ui/index.js`): `VButton`, `VInput`, `VSelect`, `VTextarea`, `VStatus`, `VLanguage`, `CCard`.
- **Tách quyền rõ ràng trên UI (`roleFeatures.test.js`):**
  - `PosInventoryView.vue` chỉ phục vụ **xem tồn kho & nhập kho tại quầy**, **TUYỆT ĐỐI KHÔNG** gọi `posApi.createSku` hoặc `posApi.createSupplier` (việc tạo mới SKU và Nhà cung cấp thuộc độc quyền Admin tại `PortalCatalogInventoryView.vue`).

### 3.4. Quy chuẩn Styling & Design System (`03-UI-UX-GUIDELINES.md`) `[VERIFIED]`

1. **Quy tắc `rem` 100% (`1rem = 14px`):**
   - Trong `src/styles/main.css`, `html { font-size: 14px; }` là **nơi duy nhất** được phép chứa `px` (`tokens.css` có **0** đơn vị `px`).
   - Mọi kích thước, padding, border, shadow blur, media query, và inline style trong `src/**/*.{css,vue,js}` đều phải quy đổi sang `rem` (ví dụ `14px = 1rem`, `1px = 0.0714rem`, `8px = 0.5714rem`).
2. **Quy tắc Token màu 100%:**
   - Cấm viết `#fff`, `#000`, `rgb(...)`, `rgba(...)`, `hsl(...)` trong component `.vue`, `main.css`, hay `components.css`.
   - Bắt buộc tham chiếu CSS variables từ `tokens.css` (`var(--bg-surface)`, `var(--text-primary)`, `var(--brand-primary)`, `var(--border-subtle)`, ...) hoặc đọc từ `src/styles/themeTokens.js` (dành cho JS/Canvas/QR code).
3. **Nút bấm 3D Lip (`VButton`):**
   - Chiều cao nội tại của phần mặt nút phải tuân thủ công thức `calc(var(--btn-h) - var(--btn-lip))` để hiệu ứng nhấn chìm (`translateY(var(--btn-lip))`) không làm giật layout (zero layout shift).
4. **Light Mode Mặc định & Tương thích Dark CSS:**
   - UI hiện tại đã khóa ở **Light Mode** trong `workspace.store.js` (đã bỏ nút chuyển sáng/tối theo yêu cầu người dùng), nhưng `tokens.css` vẫn **giữ nguyên** các block `html.dark` và `html.dark .iphone-screen` để thỏa mãn `designSystem.test.js` và sẵn sàng mở lại khi cần.

### 3.5. Quy chuẩn Bảo mật, i18n & Xử lý Lỗi Frontend `[VERIFIED]`

- **Chống XSS:** Cấm hoàn toàn `v-html`. Khi cần tô sáng từ khóa tìm kiếm, dùng hàm tách đoạn an toàn (`splitHighlight`) và render bằng `v-for` kết hợp `<mark>{{ part.text }}</mark>` (text interpolation).
- **Định dạng Tiền tệ & Số:** Luôn dùng `useFormat()` (`formatCurrency`, `formatNumber`, `formatDateTime`). `formatCurrency` phải định dạng theo chuẩn `VND` (ví dụ `45.000 VND`), **tuyệt đối không** dùng ký hiệu `₫`.
- **i18n Song ngữ (`vi` / `en`):**
  - Mọi nhãn hiển thị, placeholder, toast, lỗi, cột bảng đều đi qua `t('key')` hoặc `titleKey`/`messageKey`.
  - Khi thêm key mới: thêm đồng thời vào `src/i18n/locales/vi.js` và `src/i18n/locales/en.js` với **cùng cấu trúc lồng nhau** và **cùng danh sách `{placeholder}`**.
  - `http.client.js` tự động gắn header `Accept-Language: vi|en` theo `workspace.locale` để thông báo lỗi từ Backend đồng bộ ngôn ngữ với giao diện.
- **Xuất CSV an toàn (`src/utils/exportCsv.js`):**
  - Luôn thêm tiền tố UTF-8 BOM `\uFEFF` để Excel mở đúng tiếng Việt.
  - Mọi giá trị ô có ký tự đầu thuộc `^[=+\-@\t\r]` phải được thêm tiền tố `'` trước khi quote CSV để chặn CSV Formula Injection.
- **Xử lý lỗi API chuẩn:**
  - `src/api/http.client.js` chuẩn hóa mọi lỗi HTTP/mạng thành `ApiClientError(message, { status, code, details, requestId })`.
  - Component hứng lỗi trong `try/catch/finally`: lỗi tải trang đẩy vào `errorMessage` và truyền cho `<AsyncStateBlock :error="errorMessage" @retry="loadData" />`; lỗi thao tác ghi (submit/delete) gọi `pushToast({ type: 'error', message: err.message })`.
  - Lỗi `401 Unauthorized` trên token hết hạn được `workspace.store.js` xử lý bằng cách tự tái lập ngữ cảnh demo (khi `DEMO_MODE=true`) hoặc thông báo đăng nhập lại.
