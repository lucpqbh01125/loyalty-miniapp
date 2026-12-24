# AI AGENT RECONSTRUCTION INSTRUCTIONS

> **Tài liệu hướng dẫn tác chiến trực tiếp dành cho một AI Agent hoàn toàn mới để tái tạo (reconstruct) toàn bộ dự án PrimeraLabs Loyalty (`Miniapp-demo`) từ đầu với kiến trúc, giao diện, thành phần, API và hành vi khớp tối đa với repo gốc.**
>
> **NGUYÊN TẮC TỐI THƯỢNG:** Đọc đúng thứ tự tài liệu · Tuân thủ tuyệt đối 10 bất biến kiến trúc · Triển khai tuần tự từng PLAN từ `PLAN 01` đến `PLAN 10` · **KHÔNG BAO GIỜ** nhảy sang `PLAN N+1` khi `PLAN N` chưa vượt qua Acceptance Criteria · **KHÔNG TỰ BỊA** các chi tiết gắn nhãn `[UNKNOWN / NEED VERIFICATION]`.

---

## 1. Thứ tự đọc tài liệu bắt buộc (Mandatory Reading Order)

Trước khi viết dòng code đầu tiên, hãy đọc trọn vẹn các tài liệu trong `docs/implementation-plan/` theo đúng thứ tự phụ thuộc sau:

| Bước | File tài liệu | Mục đích đọc |
|---|---|---|
| 1 | `00-PROJECT-OVERVIEW.md` | Nắm mục tiêu sản phẩm 3 vai trò (`Customer` / `Staff POS` / `Admin Portal`), 3 Tenant mẫu, tech stack cố định (Rust Axum + SQLx + Postgres 16 · Vue 3.5 pure JS ESM + Vite 6). |
| 2 | `01-ARCHITECTURE.md` | Nắm kiến trúc 9 tầng chuẩn FoxGo Backend (Service + `dtos/` nội bộ & folder-per-repository), kiến trúc Frontend không TypeScript/không Tailwind, cơ chế SSE realtime, cô lập Multi-Tenant, Sổ điểm bất biến. |
| 3 | `02-FOLDER-STRUCTURE.md` | Nắm cây thư mục đích và trách nhiệm chính xác từng folder/file, tránh tạo file sai tầng hoặc thừa file. |
| 4 | `08-CODING-STANDARDS.md` | **Đọc trước khi code!** Nắm 14 guardrail tự động (<=250 dòng `.rs`, 0 SQL ngoài `repositories/`, 0 `px`, 0 màu thô, 0 `v-html`, 0 `₫`, 100% i18n `vi`/`en`). |
| 5 | `03-UI-UX-GUIDELINES.md` | Nắm toàn bộ Design Tokens (`1rem = 14px`), màu sắc white-label, 3D lip button, layout `UnifiedWorkspaceBar` + `SplitViewContainer` + `WorkspaceLayout`, Light Mode mặc định. |
| 6 | `04-COMPONENT-DESIGN.md` | Nắm đủ **55 `.vue` components** phân theo 5 tầng (13 Base, 4 Composite + `FoxgoUiPlugin`, 7 Layout, 8 Feature, 23 Page) để tái sử dụng, cấm viết trùng. |
| 7 | `05-DATA-AND-API.md` | Nắm đủ **21 bảng PostgreSQL**, trigger `trg_prevent_ledger_mutation`, **95 HTTP endpoints** (11 route modules), **9 SSE events**, `http.client.js` và 4 reactive stores. |
| 8 | `06-BUSINESS-FLOWS.md` | Nắm công thức tích điểm, xếp hạng, đổi quà 2 bước, Claim QR 48h, hoàn trả, ca bán hàng, điểm danh UTC+7, Open API idempotency, Zalo OAuth PKCE. |
| 9 | `07-IMPLEMENTATION-PLAN.md` | Kế hoạch triển khai chi tiết **PLAN 01 → PLAN 10** với thứ tự file và điều kiện nghiệm thu cho từng bước. |
| 10 | `09-TESTING-AND-VALIDATION.md` | Bộ lệnh và danh sách toàn bộ test bắt buộc vượt qua (10 backend guard tests + 15 unit tests + 9 frontend test files / 45 tests). |
| 11 | `10-DEPLOYMENT.md` | Cấu hình `.env`, Docker Compose 4 service, `nginx.conf` (SSE zero-buffering), và đóng gói Zalo Mini App (`build:zalo`). |

---

## 2. Mười Bất biến Không Được Vi phạm (10 Hard Invariants)

Trong suốt quá trình tái tạo code, luôn kiểm tra lại 10 bất biến này trước khi hoàn thành mỗi file:

1. **Stack cố định:** Backend là **Rust 2021 + Axum 0.8 + SeaORM 1.1 (`BaseRepository<E>` trên driver `sqlx 0.8` Postgres + PostgreSQL 16)**; Frontend là **Vue 3.5 `<script setup>` thuần JavaScript ESM (`"type": "module"`) + Vite 6 + `lucide-vue-next` + `qrcode` + `zmp-sdk`**. Không tự thêm TypeScript, Pinia, Tailwind CSS, hay UI framework ngoài (Element Plus / Vuetify).
2. **Backend đúng 9 tầng FoxGo & chuẩn folder module:** `constants/`, `common/`, `domain/`, `models/` (kèm `models/entities/` chứa 21 SeaORM Entities), `repositories/` (kèm `base_repository/` + 21 domain repos), `services/`, `controllers/`, `router/`, `seed/` — mỗi tầng có `mod.rs`. Mọi Service phải là folder `services/<module>_service/` (chứa file service + subfolder `dtos/`); mọi Repository phải là folder `repositories/<module>_repository/`. Cấm tạo `src/modules/`, `src/router.rs` hoặc `src/dtos/` rời.
3. **Cách ly tầng tuyệt đối:** **0 `sqlx::query`** trên toàn `backend/src/` (mọi truy vấn chạy qua SeaORM `Entity` / `BaseRepository<E>` chỉ nằm trong `backend/src/repositories/`). `use axum::` **CẤM** xuất hiện trong `repositories/`, `models/`, `domain/`, `constants/`, và `services/*/dtos/`.
4. **Giới hạn 250 dòng `.rs`:** Mọi file `.rs` trong `backend/src/` phải `<= 250` dòng. Nếu vượt `210` dòng, lập tức tách thành sub-module folder.
5. **Sổ điểm bất biến + Múi giờ UTC+7:** Không bao giờ `UPDATE`/`DELETE` `point_ledger_entries`; luôn khóa `FOR UPDATE` trong transaction, ghi `append_ledger_and_update_member` + `write_audit_log`, `commit()`, rồi mới phát SSE qua `RealtimeHub::publish`. Mọi mốc ngày dùng `common::time::{to_vn_date, vn_day_utc_bounds}`.
6. **Zero `px` & Zero Raw Colors:** Toàn bộ `frontend/src/` chỉ có duy nhất 1 `px` là `html { font-size: 14px; }` trong `src/styles/main.css` (`tokens.css` chứa **0** đơn vị `px`). Mọi kích thước khác dùng `rem`. Mọi màu sắc dùng CSS variables từ `tokens.css` hoặc `themeTokens.js`.
7. **Zero `v-html` & Zero `₫`:** Không bao giờ dùng `v-html` (dùng tách chuỗi + `<mark>`). Không bao giờ viết ký hiệu `₫` (luôn hiển thị `VND` qua `useFormat().formatCurrency`).
8. **100% i18n `vi` / `en` & 100% `try/catch` Backend:** Không hardcode chuỗi tiếng Việt có dấu ngoài `frontend/src/i18n/locales/vi.js`, `VLanguage.vue`, `backend/src/common/i18n/`, và dữ liệu seed mẫu. Mọi key & placeholder phải khớp 100% giữa `vi` và `en` trên cả FE lẫn BE (`all_message_keys()`). Mọi `pub async fn` trong `backend/src/controllers/` và `backend/src/services/` phải bọc `try_controller` / `try_service`.
9. **Tái sử dụng UI & Phân quyền đúng vai trò:** Toàn bộ màn Admin (`/portal/*`) và Mini POS (`/pos/*`) phải dùng chung `WorkspaceLayout`, `PageHeader`, `CCard`, `VButton`, `VInput`, `VSelect`, `BaseModal`, `AsyncStateBlock`. `PosInventoryView.vue` tuyệt đối không gọi `createSku` hay `createSupplier`.
10. **Light Mode Mặc định & Chế độ Zalo Native:** UI khóa Light Mode trong `workspace.store.js` (nhưng vẫn giữ CSS `html.dark` & `html.dark .iphone-screen` trong `tokens.css`); hỗ trợ `?native=1` ẩn chrome demo để chạy full-screen trong Zalo Mini App WebView.

---

## 3. Quy trình Tạo & Tái sử dụng Code Chuẩn

### 3.1. Khi thêm hoặc tái tạo một tính năng Backend
1. Khai báo hằng số trong `src/constants/` (nếu cần).
2. Khai báo/kiểm tra bảng trong `migrations/`, SeaORM Entity trong `src/models/entities/` (gắn `TenantScopedEntity` nếu có `tenant_id`), và View struct `sea_orm::FromQueryResult` trong `src/models/`.
3. Tạo DTO Request/Query/Response trong `src/services/<module>_service/dtos/<entity>_dto.rs` (khai báo trong `dtos/mod.rs`) và implement `ValidateRequest` cho mọi Request DTO.
4. Viết hàm tính toán thuần (không IO, không Axum) trong `src/domain/` kèm unit test.
5. Viết toàn bộ truy vấn SeaORM qua `BaseRepository<E>` + `ActiveModel` (`Set`/`NotSet`) + `.lock_exclusive()` trong `src/repositories/<module>_repository/` (nhận `db: &C` với `C: ConnectionTrait`).
6. Điều phối transaction, audit log và post-commit SSE trong `src/services/<module>_service/`.
7. Viết thin HTTP handler trong `src/controllers/` (trích `AuthContext` / `Locale`, validate DTO, gọi service, trả `ok_response`).
8. Gắn route trong đúng module thuộc `src/router/` và đảm bảo file `<= 250` dòng.

### 3.2. Khi thêm hoặc tái tạo một màn hình / component Frontend
1. **Kiểm tra `04-COMPONENT-DESIGN.md` trước** để tái sử dụng 13 Base + 4 Composite + 7 Layout + 8 Feature components đã có — không tự viết lại nút, thẻ, bảng sổ điểm, modal, QR view hay pagination.
2. Đặt tên file `PascalCase.vue`, dùng `<script setup>`, viết thuần JS ESM.
3. Gọi API qua `src/api/index.js` (`workspaceApi`, `authApi`, `appApi`, `posApi`, `portalApi`, `openApi`) — không gọi `fetch()` trực tiếp trong `.vue`.
4. Quản lý trạng thái chia sẻ qua 4 store (`workspace`, `platform`, `toast`, `notification`), lắng nghe realtime qua `useRealtimeSync`, áp dụng branding qua `useWhiteLabel`.
5. Xử lý đủ 3 trạng thái `loading` / `empty` / `error` bằng `AsyncStateBlock` (và `BaseSkeleton` khi cần).
6. Thêm toàn bộ text vào cả `src/i18n/locales/vi.js` và `src/i18n/locales/en.js`, sau đó chạy ngay `pnpm run lint && pnpm test`.

---

## 4. Quy trình Thực thi Tuần tự PLAN 01 → PLAN 10 (Strict Gate Protocol)

AI Agent **PHẢI** thực hiện đúng thứ tự 10 PLAN được mô tả chi tiết trong `07-IMPLEMENTATION-PLAN.md`. **Cấm nhảy cóc hoặc chuyển sang PLAN kế tiếp khi cổng kiểm tra của PLAN hiện tại chưa xanh 100%.**

| PLAN | Phạm vi cốt lõi | Lệnh kiểm tra bắt buộc (Gate Command) | Điều kiện được chuyển bước |
|---|---|---|---|
| **PLAN 01** | Khởi tạo Workspace, PostgreSQL 16, `Cargo.toml`, `package.json`, `vite.config.js`, `.env`, Docker | `docker compose up -d postgres` · `cargo check` · `pnpm install` | Postgres healthy, Backend compile, Frontend cài dependency thành công. |
| **PLAN 02** | 7 SQLx Migrations (21 bảng + trigger bất biến), khung 9 tầng FoxGo, `config.rs`, `state.rs`, `common/*` (`i18n/`, `try_catch.rs`), `architecture_guard.rs`, Vue Router & i18n | `cargo test --test architecture_guard` · `pnpm run lint` | 10/10 backend guard tests PASS; `GET /api/v1/health` trả `200`; router Frontend chuyển route không lỗi. |
| **PLAN 03** | Design System (`tokens.css`, `themeTokens.js`, `main.css`, `components.css`), i18n `vi`/`en`, `useWhiteLabel`, `useFormat`, `exportCsv`, `productMedia` | `pnpm test tests/designSystem.test.js tests/format.test.js tests/whitelabel.test.js` | 0 `px` ngoài `html` (`main.css`), 0 màu thô, định dạng `VND` chuẩn, đổi theme Tenant tức thì. |
| **PLAN 04** | 13 Base Components + 4 Composite Components + `FoxgoUiPlugin` (`src/components/base/`, `src/components/ui/`) | `pnpm run lint` · `pnpm test tests/designSystem.test.js` | Mọi primitive render đúng props/events, `VButton` 3D lip chuẩn, `CCard` `overflow: visible`. |
| **PLAN 05** | 7 Layout Components (`App`, `UnifiedWorkspaceBar`, `SplitViewContainer`, `WorkspaceLayout`, `AppSidebar`, `AppHeader`, `AppTagsView`) + 3 Role Shells | `pnpm run lint` · `pnpm test tests/notificationI18n.test.js` | Chuyển đổi 3 vai trò (`Customer`/`POS`/`Admin`), `Split-View`, và `?native=1` hoạt động mượt. |
| **PLAN 06** | Backend `domain/`, `models/`, `repositories/<module>_repository/`, `services/<module>_service/{...,dtos/}`, `seed/` (3 Tenants), `RealtimeHub` SSE & Frontend `http.client.js`, `api/index.js`, 4 Stores, `useRealtimeSync` | `cargo test` · `pnpm test tests/httpClient.test.js` | Auto-seed 3 tenant (`COFFEE`, `GREEN_MART`, `GARDEN`) thành công; SSE phát đủ 9 sự kiện (`points.earned`, `redemption.*`, `bill.refunded`, `whitelabel.updated`, `inventory.updated`, `shift.updated`, `demo.reset`); `architecture_guard` PASS. |
| **PLAN 07** | Nghiệp vụ cốt lõi (Core Business): Customer App (`/app`), Mini POS (`/pos`), Admin Portal (`/portal`) + Feature Components | `cargo test` · `pnpm test tests/roleFeatures.test.js` | Hoàn tất toàn bộ luồng E2E-01 → E2E-07 (tích điểm, Claim QR 48h, đổi quà 2 bước, hoàn trả, phân quyền kho). |
| **PLAN 08** | Tính năng nâng cao (Advanced): Missions, Daily Streak UTC+7, Referrals, POS Shifts, Admin Staff CRUD, Open API v1 (`Idempotency-Key`), Zalo OAuth v4 PKCE, `zalo.bridge.js`, CSV Export | `cargo test` · `pnpm test tests/ecosystemExpansion.test.js tests/zaloBridge.test.js` | Hoàn tất E2E-08 → E2E-10; Open API replay (`idempotent_replay: true`)/409 đúng; CSV chống formula injection; Zalo bridge nhận diện đúng. |
| **PLAN 09** | Kiểm thử toàn hệ thống, i18n 100%, rà soát lỗi & tối ưu hóa | `cargo fmt --check` · `cargo clippy --all-targets` · `cargo test` · `pnpm run check` | **0 lint errors**, **10/10 backend guard tests + 15 unit tests PASS**, **9/9 frontend test files (45/45 tests) PASS**. |
| **PLAN 10** | Build Production Web SPA, Zalo Mini App (`build:zalo`), Docker Compose 4 services, `nginx.conf`, nghiệm thu cuối | `pnpm run build` · `pnpm run build:zalo` · `docker compose up -d --build` | `dist/` và `www/` + `app-config.json` build sạch; 4 container healthy; SSE hoạt động qua Nginx. |

---

## 5. Chính sách Xử lý Thông tin `[UNKNOWN / NEED VERIFICATION]`

Khi gặp bất kỳ hạng mục nào được đánh dấu `[UNKNOWN / NEED VERIFICATION]` trong bộ tài liệu này, AI Agent **PHẢI DỪNG VÀ HỎI NGƯỜI VẬN HÀNH** trước khi triển khai production thay vì tự suy đoán:

1. **`ZALO_APP_SECRET` và `VITE_API_BASE_URL` (HTTPS thật):** Yêu cầu người dùng cung cấp giá trị bí mật / tên miền công khai; trong môi trường local chỉ dùng giá trị placeholder của `.env.example`.
2. **Cơ chế đăng nhập Staff/Admin khi `DEMO_MODE=false`:** Hỏi người dùng muốn dùng Email/Password (`Argon2`), OIDC/SSO, hay giữ `DEMO_MODE=true` cho môi trường demo.
3. **Chính sách Cron hết hạn điểm (`EXPIRE` / hằng số `ENTRY_EXPIRE`):** Hỏi lịch chạy & quy tắc thông báo trước khi kích hoạt job tự động trừ điểm hết hạn.
4. **Kiến trúc Scale ngang & CI/CD Production:** Hỏi người dùng có triển khai nhiều replica Backend (cần Redis cho PKCE + SSE pub/sub) và nhà cung cấp CI/CD mục tiêu hay không.

---

## 6. Checklist Tự kiểm tra Cuối cùng của AI Agent

Trước khi báo cáo hoàn thành quá trình tái tạo dự án cho người dùng, xác nhận toàn bộ các mục sau:
- [ ] `backend/tests/architecture_guard.rs` đạt **10/10 PASS** (9 tầng FoxGo, 21 SeaORM Entities, `BaseRepository<E>` + 21 domain repos, 100% folder-per-service + `dtos/`, mọi `.rs` `<= 250` dòng, 0 `sqlx::query` toàn `src/`, 0 `use axum::` ở data/domain/dtos, 100% đối xứng i18n VI/EN & 0 tiếng Việt hardcode, 100% `try_controller`/`try_service`).
- [ ] `cargo test` và `cargo clippy --all-targets` đạt **0 lỗi**.
- [ ] `pnpm run check` (`lint` + `test` + `build`) đạt **0 lỗi**, **45/45 tests PASS**.
- [ ] `pnpm run build:zalo` tạo sạch `frontend/www/` và cập nhật `frontend/app-config.json`.
- [ ] Đủ 3 Tenant mẫu (`COFFEE`, `GREEN_MART`, `GARDEN`) hoạt động độc lập, SSE realtime đồng bộ tức thời giữa `/pos` và `/app` trong `Split-View`.
