# 07 — Kế hoạch Triển khai Chi tiết (`PLAN 01` → `PLAN 10`)

> Kế hoạch dưới đây sắp xếp chặt chẽ theo **đồ thị phụ thuộc kỹ thuật thực tế** của repo `PrimeraLabs Loyalty` (`Miniapp-demo`) `[VERIFIED]`. AI Agent tái tạo dự án phải thực hiện tuần tự từ `PLAN 01` đến `PLAN 10`, **chỉ chuyển sang PLAN tiếp theo sau khi PLAN hiện tại vượt qua toàn bộ Validation & Acceptance Criteria**.

---

## 1. Biểu đồ Phụ thuộc & Bảng Tổng hợp `PLAN 01` → `PLAN 10` `[VERIFIED]`

```mermaid
flowchart TD
    P01["PLAN 01: Project Init & Env"] --> P02["PLAN 02: Architecture, Migrations & Routing"]
    P02 --> P03["PLAN 03: Design System & Tokens"]
    P03 --> P04["PLAN 04: Base & Composite UI Components"]
    P04 --> P05["PLAN 05: Layout, Header, Sidebar & Shells"]
    P02 --> P06["PLAN 06: Data Layer, Backend Core, API & Stores"]
    P05 --> P06
    P06 --> P07["PLAN 07: Core Business Features (3 Roles)"]
    P07 --> P08["PLAN 08: Advanced Features (Zalo, Missions, Shifts, Open API)"]
    P08 --> P09["PLAN 09: Automated Tests & Optimization"]
    P09 --> P10["PLAN 10: Build, Docker, Nginx SSE & Zalo Deploy"]
```

| Plan | Nội dung chính | Kết quả đầu ra (Milestone) |
| :--- | :--- | :--- |
| **PLAN 01** | Khởi tạo dự án, cấu hình môi trường & assets | Backend Rust & Frontend Vite khởi động được |
| **PLAN 02** | Kiến trúc 9 tầng FoxGo, 7 Migrations (21 bảng), Routing & i18n | Nền tảng cấu trúc, DB & đa ngôn ngữ `vi`/`en` |
| **PLAN 03** | Design System Foxgo (`14px = 1rem`, tokens, utility CSS) | Hoàn thiện màu sắc, typography, spacing, shadows |
| **PLAN 04** | 13 Base + 4 Composite UI Components & Composables/Utils | Thư viện UI tái sử dụng đầy đủ (`FoxgoUiPlugin`) |
| **PLAN 05** | Layout, Sidebar, Header, TagsView, WorkspaceBar & 3 Shells | Khung giao diện hợp nhất `/app`, `/pos`, `/portal`, `Split-View` |
| **PLAN 06** | Domain Math, Core Repos/Seed, HTTP Client, 4 Stores & SSE | Kết nối dữ liệu, auth JWT & đồng bộ realtime |
| **PLAN 07** | Nghiệp vụ cốt lõi (Loyalty, POS Checkout/Redeem/Bills, Admin Core) | Trọn vòng đời tích điểm, đổi quà, bán hàng & quản trị |
| **PLAN 08** | Nghiệp vụ nâng cao (Zalo PKCE, Missions, Shifts, White-label, Open API) | Đầy đủ hệ sinh thái SaaS & Zalo Mini App |
| **PLAN 09** | Testing tự động (`architecture_guard` + 9 Vitest suites), Lint & Fix | 100% test xanh, 0 lỗi lint, 0 vi phạm kiến trúc |
| **PLAN 10** | Build Web/Zalo, Nginx SSE, Docker Compose & Deployment | Sẵn sàng chạy 1 lệnh Docker & deploy Zalo Mini App |

---

# PLAN 01 — PROJECT INITIALIZATION & ENVIRONMENT CONFIGURATION

## 1. Objective
Khởi tạo cấu trúc monorepo (`backend/` + `frontend/`), cấu hình biên dịch Rust/Vite/ESLint/Vitest/Zalo Mini App, biến môi trường mẫu và bộ 8 ảnh sản phẩm studio để cả hai ứng dụng có thể cài đặt phụ thuộc và khởi động thành công.

## 2. Scope
- Cấu hình gốc: `.gitignore`, `docker-compose.yml`.
- Backend Rust: `Cargo.toml`, `Dockerfile`, `.dockerignore`, `.env.example`, `src/{config.rs, state.rs, lib.rs, main.rs}`.
- Frontend Vue 3 ESM: `package.json`, `vite.config.js`, `vitest.config.js`, `eslint.config.js`, `.prettierrc.json`, `jsconfig.json`, `index.html`, `app-config.json`, `zmp-cli.json`, `.env.example`, `.env.zalo.example`, `public/images/products/*.jpg`.

## 3. Prerequisites
- Không (PLAN đầu tiên). Cần cài sẵn Docker Desktop (hoặc PostgreSQL 16), Rust toolchain (edition 2021), Node.js 22+ và `pnpm@11`.

## 4. Folders & Files to Create
- Root: `.gitignore`, `docker-compose.yml`.
- `backend/`: `Cargo.toml`, `Dockerfile`, `.dockerignore`, `.env.example`, `src/config.rs`, `src/state.rs`, `src/lib.rs`, `src/main.rs`.
- `frontend/`: `package.json`, `vite.config.js`, `vitest.config.js`, `eslint.config.js`, `.prettierrc.json`, `jsconfig.json`, `index.html`, `app-config.json`, `zmp-cli.json`, `.env.example`, `.env.zalo.example`, `pnpm-workspace.yaml`, `public/images/products/{cf-arabica,cf-beans,cf-coldbrew,cf-croissant,cf-matcha,cf-peachtea,gd-plant,gm-organic}.jpg`.

## 5. Files to Modify
- Không (khởi tạo mới).

## 6. Implementation Order
1. Tạo `backend/Cargo.toml` với đầy đủ **24 crate** đúng phiên bản (`axum 0.8`, `sea-orm 1.1` với features `sqlx-postgres`, `runtime-tokio-native-tls`, `with-uuid`, `with-chrono`, `with-rust_decimal`, `with-json`, `macros`, `sqlx 0.8`, `tokio 1`, `tokio-stream 0.1`, `futures-util 0.3`, `rust_decimal 1.36`, `hmac`, `sha2`, `reqwest 0.12`, ...).
2. Tạo `backend/.env.example`, `backend/src/config.rs` (kèm `validate()`), `backend/src/state.rs`, `backend/src/lib.rs`, `backend/src/main.rs`.
3. Tạo `frontend/package.json` (`"type": "module"`, scripts `dev`, `build`, `build:zalo`, `deploy:zalo`, `lint`, `test`, `check`).
4. Tạo `frontend/vite.config.js` (alias `@`, dev proxy `/api -> :8080`, `zaloMiniAppBundlePlugin` cho `--mode zalo`), `vitest.config.js`, `eslint.config.js`, `index.html`, `app-config.json`, `zmp-cli.json`.
5. Đặt 8 file JPEG sản phẩm vào `frontend/public/images/products/`.
6. Tạo `docker-compose.yml` cho 4 container (`postgres`, `backend`, `frontend`, `tunnel`).

## 7. Technical & Component Specifications
- `frontend/index.html`: tải Google Fonts `Plus Jakarta Sans`, `Be Vietnam Pro`, `JetBrains Mono`; đặt `<title>PrimeraLabs Loyalty</title>`.
- `frontend/vite.config.js`: khi `mode === 'zalo'`, thiết lập `base: ''`, `outDir: 'www'`, `target: 'es2015'`, `inlineDynamicImports: true`, tự cập nhật `listCSS` và `listSyncJS` vào `app-config.json`.
- `backend/src/config.rs`: chặn chạy khi `DEMO_MODE=false` mà `JWT_SECRET` yếu (`< 24` ký tự hoặc dùng giá trị mặc định).

## 8. Related APIs & Data
- Kết nối PostgreSQL qua `DATABASE_URL` (`postgres://primera:primera_secret@localhost:5432/primera_loyalty`), pool `max_connections(15)`.

## 9. Dependencies
- Không phụ thuộc PLAN trước.

## 10. Coding Instructions & Common Pitfalls to Avoid
- Trên Windows PowerShell 5.1, chạy `pnpm.cmd` thay vì `pnpm` nếu bị chặn ExecutionPolicy.
- Không commit `backend/.env` chứa `ZALO_APP_SECRET` thật; chỉ commit `.env.example`.
- Không thêm TypeScript (`tsconfig.json`) hay Tailwind vào `frontend/` — repo thuần JavaScript ESM + CSS custom properties.

## 11. Validation & Test Cases
- `cd backend && cargo check` thành công.
- `cd frontend && pnpm install` và `pnpm run dev` mở được cổng `5173`.
- `app-config.json` & `zmp-cli.json` đúng `appId: "354838590194035512"`.

## 12. Acceptance Criteria
- Cả backend và frontend cài đặt dependency sạch lỗi, cấu hình môi trường đầy đủ.

## 13. Definition of Done
- Toàn bộ file config tồn tại, `cargo check` và `pnpm install` exit code `0`.

## 14. Completion Status
- Repo gốc: `[x] COMPLETED [VERIFIED]` | Tái tạo mới: `[ ] PENDING`.

---

# PLAN 02 — ARCHITECTURE FOUNDATION, DATABASE SCHEMA, ROUTING & I18N

## 1. Objective
Thiết lập nền móng kiến trúc 9 tầng FoxGo ở backend (DTO co-located trong `services/<module>_service/dtos/` & folder-per-repository), toàn bộ 7 SQLx migrations (21 bảng + trigger bất biến sổ cái), router frontend (Web History + Zalo Hash History), hệ thống hằng số và hệ thống đa ngôn ngữ `vi`/`en`.

## 2. Scope
- 7 SQLx migrations (`202612160001` → `202612160007`).
- Backend layers `constants/`, `common/`, skeleton `router/mod.rs` + `GET /api/v1/health`.
- Frontend `src/main.js`, `src/router/index.js`, `src/constants/index.js`, `src/i18n/{index.js, locales/vi.js, locales/en.js}`.

## 3. Prerequisites
- `PLAN 01` hoàn thành.

## 4. Folders & Files to Create
- `backend/migrations/202612160001_init_core_schema.sql` → `202612160007_add_sku_image_url.sql`.
- `backend/src/constants/{mod,events,headers,loyalty,pagination,pg_codes,plans,roles,status}.rs`.
- `backend/src/common/{mod,audit,auth,error,middleware,pagination,realtime,request_id,response,sort,tenant,time,try_catch,validation}.rs` và thư mục `backend/src/common/i18n/{mod,catalog_common,catalog_validation,catalog_controllers,catalog_services_a,catalog_services_b,catalog_services_c}.rs`.
- `backend/src/router/mod.rs` (+ tạo sẵn `mod.rs` cho 9 thư mục tầng bắt buộc; cấm tạo `src/dtos/` rời).
- `frontend/src/main.js`, `frontend/src/router/index.js`, `frontend/src/constants/index.js`, `frontend/src/i18n/{index.js,locales/vi.js,locales/en.js}`.

## 5. Files to Modify
- `backend/src/lib.rs`, `backend/src/main.rs` (khai báo 9 module tầng + `config`/`state` và gắn `build_router`).

## 6. Implementation Order
1. Viết tuần tự 7 file migration SQL (hoặc đảm bảo chạy đủ `0001`→`0007` khớp schema 21 bảng + trigger `trg_prevent_ledger_mutation`).
2. Tạo `constants/` (zero `sqlx`, zero `axum`).
3. Tạo `common/` (`error.rs`, `response.rs`, `validation.rs`, `try_catch.rs`, thư mục 7 file `i18n/`, `time.rs`, `pagination.rs`, `sort.rs`, `request_id.rs`, `auth.rs`, `realtime.rs`, `audit.rs`, `tenant.rs`, `middleware.rs`).
4. Tạo `router/mod.rs` với CORS, `request_id_middleware` (tự scope `REQUEST_LOCALE` + `CURRENT_REQUEST_ID`), `TraceLayer` và route `/api/v1/health`.
5. Tạo `frontend/src/i18n/index.js` + bộ từ điển song ngữ `vi.js` & `en.js`, `frontend/src/constants/index.js` (dùng `get label()` reactive), và `frontend/src/router/index.js` (`/app`, `/pos`, `/portal`, `/auth/zalo/callback`).

## 7. Technical & Component Specifications
- `common/time.rs`: `to_vn_date(utc)` và `vn_day_utc_bounds(day)` tính đúng ranh giới ngày `UTC+7` (`17:00 UTC` ngày trước đến `17:00 UTC` ngày hiện tại).
- `common/i18n/`: `all_message_keys()` (`>= 120` keys chia across 6 file `catalog_*.rs`) đảm bảo mọi key có bản dịch `Vi` và `En` khác rỗng, khác nhau và khớp placeholder `{0}`..`{4}`.
- `common/try_catch.rs`: `try_controller` & `try_service` dùng `AssertUnwindSafe::catch_unwind` bắt panic thành `AppError::Internal`, log 5xx kèm `request_id`/`locale` — bắt buộc bọc 100% `pub async fn` ở `controllers/` và `services/`.
- `frontend/src/router/index.js`: tự động chọn `createWebHashHistory()` khi `isNativeZaloMiniAppMode()` trả `true`, ngược lại `createWebHistory()`; `router.afterEach` đồng bộ `workspaceStore.activeRole`.

## 8. Related APIs & Data
- `GET /api/v1/health`; 21 bảng PostgreSQL & trigger bất biến sổ cái.

## 9. Dependencies
- Phụ thuộc `PLAN 01`.

## 10. Coding Instructions & Common Pitfalls to Avoid
- **Cấm tuyệt đối `sqlx::query`** trên toàn `backend/src/` (mọi truy vấn DB dùng SeaORM Entities / `BaseRepository<E>` chỉ nằm trong `repositories/`; `middleware.rs` phải gọi qua `tenant_repository`).
- Giữ mọi file `.rs` dưới 250 dòng ngay từ đầu.
- Mọi key trong `vi.js` và `en.js` phải giống nhau 100% cả cây lẫn `{placeholder}`.

## 11. Validation & Test Cases
- Chạy `sqlx::migrate!` lên PostgreSQL 16 -> kiểm tra đủ 21 bảng sống và test `UPDATE point_ledger_entries` bị trigger chặn.
- Gọi `GET http://localhost:8080/api/v1/health` trả `200 OK` kèm header `x-request-id`.

## 12. Acceptance Criteria
- 10 thư mục backend tồn tại đầy đủ `mod.rs`, migrations chạy sạch, frontend router & i18n khởi chạy không lỗi.

## 13. Definition of Done
- DB migrate thành công 7/7 file, `/api/v1/health` hoạt động, `i18n` đổi `vi`/`en` mượt.

## 14. Completion Status
- Repo gốc: `[x] COMPLETED [VERIFIED]` | Tái tạo mới: `[ ] PENDING`.

---

# PLAN 03 — DESIGN SYSTEM & UI FOUNDATION

## 1. Objective
Xây dựng toàn bộ hệ thống Design Tokens Foxgo (màu sắc, typography `14px = 1rem`, spacing, radii, shadows, 3D button tokens, mobile 5-step scale, white-label tokens) và các CSS utility classes dùng chung.

## 2. Scope
- `frontend/src/styles/tokens.css`, `themeTokens.js`, `main.css`, `components.css`.

## 3. Prerequisites
- `PLAN 01`, `PLAN 02` hoàn thành.

## 4. Folders & Files to Create
- `frontend/src/styles/tokens.css` (688 dòng — Single Source of Truth cho toàn bộ màu sắc, bao gồm 8 nhóm `--btn-*`, 5 nhóm `--toast-*`, `html.dark` và `html.dark .iphone-screen`; chứa **0** đơn vị `px`).
- `frontend/src/styles/themeTokens.js` (`QR_CANVAS_COLORS`, `DEFAULT_WHITELABEL_THEME`, 5 `WHITELABEL_PRESET_THEMES`).
- `frontend/src/styles/main.css` (dòng `px` duy nhất `html { font-size: 14px; }`, `:focus-visible`, `prefers-reduced-motion`, scrollbar).
- `frontend/src/styles/components.css` (1.474 dòng / 8 phần: cards, typography helpers, buttons, forms/`.switch-toggle`, mobile `.m-seg`/`.m-list-card`/`.m-ticket`/`.m-ticket-perf`/`.m-pill`/`.m-coin-badge`, layout/KPI/`.data-table`, Foxgo Admin `.tone--*`/`.fx-stat-card`/`.fx-quick-grid`/`.fx-filter-bar`/`.fx-avatar`/`fade-transform`, responsive breakpoints `80rem`/`70rem`/`40rem`).

## 5. Files to Modify
- `frontend/src/main.js` (import `./styles/main.css`).

## 6. Implementation Order
1. Tạo `tokens.css` đúng đủ 100% biến trong [03-UI-UX-GUIDELINES.md](./03-UI-UX-GUIDELINES.md) mục 2 (Tier 1 scales → Tier 2 semantic/glass/alpha/glow/titanium → 8 nhóm `--btn-*` → 5 nhóm `--toast-*` → Typography/Spacing/Radii/Shadows/Z-index → `html.dark` & `html.dark .iphone-screen`).
2. Tạo `themeTokens.js` đúng đặc tả mục 3.1 của `03-UI-UX-GUIDELINES.md` cho color picker & QR canvas.
3. Tạo `main.css` nhập `@import './tokens.css';` và `@import './components.css';` cùng đúng 1 dòng `html { font-size: 14px; }` (mục 3.2).
4. Tạo `components.css` đủ cả 8 phần class (mục 4 của `03-UI-UX-GUIDELINES.md`), dùng 100% `var(--...)` và đơn vị `rem`.

## 7. Technical & Component Specifications
- Kiểm tra đủ các token và class bắt buộc trong `designSystem.test.js`: `--mobile-canvas`, `--m-font-body: 1rem`, `--m-btn-h: 3.1429rem`, `--m-btn-sm-h: 2.4286rem`, `--control-height-md: 3.1429rem`, `--control-height-touch: 3.4286rem`, `--z-toast`, `.btn-outline`, `.btn-ghost`, `.btn-icon`, `.m-seg`, `.m-list-card`, `.m-ticket`, `.m-ticket-perf`, `.switch-toggle`, `.field-error`, `.fx-stat-card`, `.fx-filter-bar`, `.fx-quick-card`, `.tone--primary`, `min-width: 48.5714rem`.

## 8. Related APIs & Data
- Không (thuần CSS/JS tokens).

## 9. Dependencies
- `PLAN 01`, `PLAN 02`.

## 10. Coding Instructions & Common Pitfalls to Avoid
- **Tuyệt đối không viết `px`** trong `tokens.css` và `components.css` (chỉ có 1 dòng `font-size: 14px;` trong `main.css`).
- **Tuyệt đối không viết mã màu raw `#hex`/`rgba`** trong `components.css` hay `main.css`.

## 11. Validation & Test Cases
- Chạy regex kiểm tra zero `px` và zero raw colors ngoài `tokens.css`/`themeTokens.js`.

## 12. Acceptance Criteria
- 100% design tokens và utility classes hợp lệ, không vi phạm quy tắc màu/đơn vị.

## 13. Definition of Done
- `vite build` đóng gói CSS sạch lỗi; mọi kiểm tra token của `designSystem.test.js` sẵn sàng pass.

## 14. Completion Status
- Repo gốc: `[x] COMPLETED [VERIFIED]` | Tái tạo mới: `[ ] PENDING`.

---

# PLAN 04 — BASE & COMPOSITE UI COMPONENTS + UTILITIES

## 1. Objective
Triển khai trọn bộ **13 Base Components**, **4 Composite Components** (`FoxgoUiPlugin`), **4 Composables UI** và **2 Utilities** (`exportCsv`, `productMedia`) để làm khối lắp ghép cho toàn bộ 3 giao diện.

## 2. Scope
- `src/components/base/*.vue` (10 files), `src/components/ui/{*.vue, index.js}` (7 `.vue` + 1 plugin), `src/composables/{useCountUp,useFormat,useQrCode,useWhiteLabel}.js`, `src/utils/{exportCsv,productMedia}.js`.

## 3. Prerequisites
- `PLAN 03` hoàn thành.

## 4. Folders & Files to Create
- Composables & Utils: `useFormat.js`, `useCountUp.js`, `useQrCode.js`, `useWhiteLabel.js`, `exportCsv.js`, `productMedia.js`.
- Base (`src/components/base/`): `PrimeraBrandMark.vue`, `BaseBadge.vue`, `BaseSkeleton.vue`, `BaseQrView.vue`, `AsyncStateBlock.vue`, `PageHeader.vue`, `BaseModal.vue`, `BaseBottomSheet.vue`, `BasePagination.vue`, `BaseToastStack.vue`.
- UI (`src/components/ui/`): `VButton.vue`, `VStatus.vue`, `VTextarea.vue`, `CCard.vue`, `VInput.vue`, `VSelect.vue`, `VLanguage.vue`, `index.js`.

## 5. Files to Modify
- `frontend/src/main.js` (`.use(FoxgoUiPlugin)`).

## 6. Implementation Order
1. Tạo `useFormat.js`, `useCountUp.js`, `useQrCode.js`, `useWhiteLabel.js`, `exportCsv.js`, `productMedia.js`.
2. Tạo các Base atomic không phụ thuộc nhau: `PrimeraBrandMark`, `BaseBadge`, `BaseSkeleton`, `BaseQrView`, `AsyncStateBlock`, `PageHeader`, `BasePagination`, `BaseModal`, `BaseBottomSheet`, `BaseToastStack`.
3. Tạo Foxgo UI Primitives & Composites: `VStatus`, `VTextarea`, `VButton` (3D lip budget), `CCard` (`overflow: visible`), `VInput` (`splitHighlight` autocomplete), `VSelect` (`role="combobox"`), `VLanguage`, và `components/ui/index.js`.

## 7. Technical & Component Specifications
- Xem chi tiết từng Props/Events/State/Styling tại [04-COMPONENT-DESIGN.md](./04-COMPONENT-DESIGN.md) mục 2 & 3.
- `VButton.vue`: bắt buộc dùng `height: calc(var(--btn-h) - var(--btn-lip))`, `margin-bottom: var(--btn-lip)`, `border-width: 0.2857rem` (`md`/`lg`) và `box-shadow: 0 0.2857rem 0 0 var(--btn-*-lip)`.
- `VInput.vue` & `VSelect.vue`: bắt buộc dùng hàm `splitHighlight` tách đoạn chuỗi render thẻ `<mark>`, **cấm `v-html`**.

## 8. Related APIs & Data
- `BaseToastStack` đọc `toastStore`; `VLanguage` đọc/ghi `useI18n()`.

## 9. Dependencies
- `PLAN 03`, `lucide-vue-next`, `qrcode`.

## 10. Coding Instructions & Common Pitfalls to Avoid
- Không hardcode chữ tiếng Việt trong bất kỳ component nào (ngoại lệ duy nhất `'Tiếng Việt'` trong `VLanguage.vue`).
- Đảm bảo `CCard.vue` giữ `overflow: visible` để dropdown của `VInput`/`VSelect` bên trong không bị cắt xén.

## 11. Validation & Test Cases
- Chạy `tests/format.test.js`, `tests/whitelabel.test.js` và các assertion về `VButton`/`VInput`/`VSelect`/`CCard` trong `tests/designSystem.test.js`.

## 12. Acceptance Criteria
- Toàn bộ 17 component Base/Composite render chuẩn, thẳng hàng trên cùng row (`VButton` + `VInput` + `VSelect`), hỗ trợ bàn phím và responsive.

## 13. Definition of Done
- `FoxgoUiPlugin` đăng ký đủ 7 component, 0 lỗi ESLint, 0 `px`, 0 raw color, 0 `v-html`.

## 14. Completion Status
- Repo gốc: `[x] COMPLETED [VERIFIED]` | Tái tạo mới: `[ ] PENDING`.

---

# PLAN 05 — LAYOUT, HEADER, SIDEBAR, TAGSVIEW & WORKSPACE NAVIGATION

## 1. Objective
Xây dựng toàn bộ hệ khung giao diện hội tụ 3 vai trò: `UnifiedWorkspaceBar`, `WorkspaceLayout` dùng chung cho `/portal` & `/pos`, `SplitViewContainer`, `CustomerAppShell`, `MerchantPortalShell`, `MiniPosShell` và `App.vue`.

## 2. Scope
- 4 Layout components (`src/components/layout/`), 2 Workspace layout components (`UnifiedWorkspaceBar`, `SplitViewContainer`), 3 Role Shell views, và `App.vue`.

## 3. Prerequisites
- `PLAN 04` hoàn thành.

## 4. Folders & Files to Create
- `src/components/layout/{AppSidebar,AppHeader,AppTagsView,WorkspaceLayout}.vue`.
- `src/components/workspace/{UnifiedWorkspaceBar,SplitViewContainer}.vue`.
- `src/views/merchant-portal/MerchantPortalShell.vue`, `src/views/mini-pos/MiniPosShell.vue`, `src/views/customer-app/CustomerAppShell.vue`.
- `src/App.vue`.

## 5. Files to Modify
- `frontend/src/router/index.js` (nối 3 Shell vào `/app`, `/pos`, `/portal`).

## 6. Implementation Order
1. Tạo `AppSidebar.vue`, `AppHeader.vue` (chưa có nút Dark Mode), `AppTagsView.vue`, sau đó lắp vào `WorkspaceLayout.vue`.
2. Tạo `UnifiedWorkspaceBar.vue` (phím tắt `1/2/3`, tenant switcher, persona, Split-View, VI/EN, Reset).
3. Tạo `MerchantPortalShell.vue` (7 mục nav) và `MiniPosShell.vue` (5 mục nav + `VSelect` chi nhánh) cùng gắn trên `WorkspaceLayout`.
4. Tạo `CustomerAppShell.vue` (Titanium frame `28rem × 56.4286rem` / preview `26.7143rem × 52.8571rem` + 3 nút cứng + Dynamic Island `7rem → 15rem` + frosted `zalo-topbar` + **thanh điều hướng phẳng neo đáy `bottom-nav` 5 tab** `border-top: 0.0714rem solid var(--border-color)` + `native-zalo` full-bleed).
5. Tạo `SplitViewContainer.vue` (`grid-template-columns: 28.8571rem minmax(0, 1fr)`, 1 cột `<= 70rem`) và hoàn thiện `App.vue`.

## 7. Technical & Component Specifications
- Cả `MerchantPortalShell` và `MiniPosShell` **bắt buộc** bọc trên `WorkspaceLayout` (không tự tạo topbar/sidebar riêng — kiểm tra bởi `designSystem.test.js`).
- Kích thước khung chuẩn (`03-UI-UX-GUIDELINES.md` mục 5 & `04-COMPONENT-DESIGN.md` mục 4): `UnifiedWorkspaceBar` `3.1429rem`, `AppSidebar` `17.7143rem` / thu gọn `4.8571rem`, `AppHeader` `4.1429rem`, `AppTagsView` `2.7143rem`.
- `AppHeader.vue`: `header-left` có `min-width: 2.5714rem`, `header-right` có `flex-shrink: 1`, gắn `NotificationBellPanel` và `VLanguage`.
- `AppSidebar.vue` & `CustomerAppShell.vue`: gắn `aria-current="page"` trên mục đang chọn.

## 8. Related APIs & Data
- Đọc/ghi `workspaceStore` (`activeRole`, `isSplitView`, `portalSection`, `posSubTab`, `visitedTabs`, `sidebarCollapsed`, `mobileSidebarOpen`).

## 9. Dependencies
- `PLAN 04`, `PLAN 06` (store stubs cần có trước khi chạy runtime).

## 10. Coding Instructions & Common Pitfalls to Avoid
- Không đưa nút bật/tắt Dark Mode vào `AppHeader.vue` (đã khóa Light Mode).
- Khi ở `nativeZalo`, phải ẩn `UnifiedWorkspaceBar` và toàn bộ khung/statusbar iPhone giả lập.

## 11. Validation & Test Cases
- Chuyển giữa `/app`, `/pos`, `/portal` bằng nút và phím `1/2/3`; thu nhỏ viewport kiểm tra drawer `<= 60rem` và Split-View 1 cột `<= 70rem`.

## 12. Acceptance Criteria
- 3 Role Shells và Split-View hiển thị mượt, không vỡ bố cục từ `360px` đến `1920px`.

## 13. Definition of Done
- Tất cả layout tests trong `designSystem.test.js` pass.

## 14. Completion Status
- Repo gốc: `[x] COMPLETED [VERIFIED]` | Tái tạo mới: `[ ] PENDING`.

---

# PLAN 06 — DATA LAYER, BACKEND CORE ENGINE/AUTH/SEED, API CLIENT & STORES

## 1. Objective
Hoàn thiện tầng dữ liệu đầu-cuối: 4 module Domain Math thuần túy, Models/DTOs, Repositories nền tảng, Seeder 3 thương hiệu demo, Auth JWT + SSE RealtimeHub ở backend; cùng HTTP Client, API namespace, Zalo Bridge, 4 Reactive Stores và `useRealtimeSync` ở frontend.

## 2. Scope
- Backend: `domain/*`, `models/*`, core `repositories/{tenant_repository,store_repository,zalo_auth_repository,seed_repository,audit_log_repository}` (100% folder-per-repository), `seed/*`, `services/{auth_service,tenant_service}` (mỗi service chứa file nghiệp vụ + `dtos/` nội bộ), `controllers/{auth_controller,tenant_controller,store_controller}`, `router/{auth_routes,tenant_routes}`.
- Frontend: `api/{http.client.js,index.js}`, `services/zalo.bridge.js`, `stores/{toast,notification,workspace,platform}.store.js`, `composables/useRealtimeSync.js`.

## 3. Prerequisites
- `PLAN 02` hoàn thành (có thể triển khai song song với `PLAN 03–05`, nối vào `PLAN 05` trước khi chạy E2E).

## 4. Folders & Files to Create
- Backend `src/domain/{mod,rule_engine,tier,ledger,redemption}.rs`.
- Backend `src/models/entities/*.rs` (21 SeaORM Entities + `mod.rs` + `prelude.rs`) & `src/models/*.rs` (17 View Models `FromQueryResult`).
- Backend `src/repositories/base_repository/{mod.rs, base_repository.rs}` (`BaseRepository<E: EntityTrait>`, `TenantScopedEntity`, `PaginatedItems`, `ilike_any`) và `src/repositories/{tenant_repository/*,store_repository/*,zalo_auth_repository/*,seed_repository/*,audit_log_repository/*}` (100% folder-per-repository dùng SeaORM `ConnectionTrait`).
- Backend `src/seed/{mod,runner,types,specs_coffee,specs_green_mart,specs_garden}.rs`.
- Backend `src/services/{auth_service/{*,dtos/*},tenant_service/{*,dtos/*}}`, `controllers/{auth,tenant,store}_controller.rs`, `router/{auth,tenant}_routes.rs`.
- Frontend `src/api/{http.client.js,index.js}`, `src/services/zalo.bridge.js`, `src/stores/{toast,notification,workspace,platform}.store.js`, `src/composables/useRealtimeSync.js`.

## 5. Files to Modify
- `backend/src/router/mod.rs` (merge `tenant_routes` & `auth_routes`), `backend/src/main.rs` (gọi `seed_if_empty`).

## 6. Implementation Order
1. Viết `domain/*` kèm toàn bộ unit tests toán học (rule engine, tier, ledger, redemption).
2. Viết 21 SeaORM Entities (`models/entities/*`) + 17 View Models (`models/*`) + `repositories/base_repository/*`, sau đó tạo từng `<module>_service/dtos/*_dto.rs` (implement `ValidateRequest`) ngay trong folder service tương ứng.
3. Viết `seed_repository/*` + `seed/*` để DB có ngay 3 brand demo khi khởi động.
4. Viết `auth_service/*` (Demo switch-context, Zalo OAuth PKCE, Sandbox, Domain Verifier) + `tenant_service/*` (Bootstrap, Create Tenant, Reset Demo, SSE stream, Stores, White-label).
5. Viết frontend `http.client.js` -> `api/index.js` -> `zalo.bridge.js` -> `toast.store.js` -> `notification.store.js` -> `workspace.store.js` (đăng ký `registerApiContextProvider`) -> `platform.store.js` -> `useRealtimeSync.js`.

## 7. Technical & Component Specifications
- Đối chiếu đầy đủ hợp đồng dữ liệu tại [05-DATA-AND-API.md](./05-DATA-AND-API.md) mục 4.3 (6 API namespaces: `workspaceApi`, `authApi`, `appApi`, `posApi`, `portalApi`, `openApi`), mục 4.4 (`constants/index.js` & `productMedia.js`), mục 5 (JSON Request/Response & 9 SSE payloads) và mục 6 (dữ liệu seed 3 tenant `COFFEE`, `GREEN_MART`, `GARDEN`).
- `http.client.js`: timeout 12s, `AbortController`, đọc `x-request-id`, tự gắn `Accept-Language`, `Authorization`, `X-Tenant-Id`.
- `workspace.store.js`: khóa `theme: 'light'`, hỗ trợ đồng thời 3 `roleTokens`, lưu phiên Zalo trong `sessionStorage`.
- `notification.store.js`: `BroadcastChannel('primera_foxgo_noti_v1')`, chống trùng `dedupKey` 2.5s, clock `nowTick` 60s.

## 8. Related APIs & Data
- Toàn bộ 17 endpoint thuộc `tenant_routes.rs` (9) và `auth_routes.rs` (8) + SSE `/api/v1/events/stream`.

## 9. Dependencies
- `PLAN 02`, `PLAN 05`.

## 10. Coding Instructions & Common Pitfalls to Avoid
- Khi `POST /api/v1/demo/reset` xóa bảng `point_ledger_entries`, **bắt buộc** chạy `SET LOCAL primera.allow_demo_reset = 'true'` bên trong cùng transaction trước khi `DELETE`.
- Trong `useRealtimeSync.js`, bỏ qua kết nối SSE nếu URL có `?nosse=1`.

## 11. Validation & Test Cases
- `cargo test` các unit test trong `domain/` và `common/auth.rs` pass.
- `pnpm test tests/httpClient.test.js tests/zaloBridge.test.js tests/notificationI18n.test.js` pass.
- Mở trình duyệt -> `bootstrapWorkspace()` tải đủ 3 tenant và mở kết nối `EventSource` thành công.

## 12. Acceptance Criteria
- Bootstrap tự seed 3 tenant, chuyển đổi tenant/role/store/persona cấp JWT hợp lệ, SSE kết nối thông suốt.

## 13. Definition of Done
- Toàn bộ data layer & auth core chạy thông trên local/Docker.

## 14. Completion Status
- Repo gốc: `[x] COMPLETED [VERIFIED]` | Tái tạo mới: `[ ] PENDING`.

---

# PLAN 07 — CORE BUSINESS FEATURES (CUSTOMER, MINI POS & ADMIN PORTAL)

## 1. Objective
Triển khai đầy đủ chuỗi nghiệp vụ cốt lõi end-to-end (Backend Repositories -> Services -> Controllers -> Routes + Shared Feature Components + Core Page Views) cho cả 3 vai trò.

## 2. Scope
- **Backend:** Modules `member`, `loyalty` (rules + ledger + reconcile), `reward` & `redemption` (reserve/confirm/cancel), `campaign`, `dashboard`, `pos_bill` (preview/checkout/claim/refund), `inventory` (SKUs/Suppliers/Stock-in/Adjust).
- **Frontend Feature Components:** `DigitalMemberCard.vue`, `VoucherTicketCard.vue`, `LedgerTable.vue`, `PosReceiptModal.vue`.
- **Frontend Views:**
  - Customer: `OnboardingConsentView`, `HomeTab`, `RewardsTab`, `WalletTab`, `HistoryTierTab`, `MemberQrSheet`.
  - Mini POS: `PosCheckoutView`, `PosRedeemVerifyView`, `PosBillsRefundView`, `PosInventoryView`.
  - Admin Portal: `PortalOverviewView`, `PortalMembersView`, `PortalPointsRulesView`, `PortalRewardsCampaignsView`, `PortalCatalogInventoryView`.

## 3. Prerequisites
- `PLAN 05` và `PLAN 06` hoàn thành.

## 4. Folders & Files to Create
- Backend repositories/services/controllers/routes: `member_routes`, `loyalty_routes`, `reward_routes`, `campaign_routes`, `pos_bill_routes`, `inventory_routes` và toàn bộ file repo/service/controller tương ứng (xem danh sách chính xác tại [02-FOLDER-STRUCTURE.md](./02-FOLDER-STRUCTURE.md)).
- Frontend: `components/shared/{DigitalMemberCard,VoucherTicketCard,LedgerTable}.vue`, `components/pos/PosReceiptModal.vue`, 6 view Customer, 4 view POS, 5 view Portal.

## 5. Files to Modify
- `backend/src/router/mod.rs` (merge 6 route modules), `CustomerAppShell.vue`, `MiniPosShell.vue`, `MerchantPortalShell.vue` (mount các view thật).

## 6. Implementation Order
1. **Member & Onboarding:** `member_repository` -> `member_service` -> `app_member_controller` & `portal_member_controller` -> `OnboardingConsentView`, `MemberQrSheet`, `PortalMembersView`.
2. **Loyalty Rules & Immutable Ledger:** `loyalty_rule_repository`, `point_ledger_repository` -> `loyalty_service` -> `ledger_controller`, `loyalty_rule_controller` -> `LedgerTable`, `HistoryTierTab`, `PortalPointsRulesView`.
3. **Rewards & 4-Step Redemption:** `reward_repository`, `redemption_repository` -> `reward_service` -> `reward_controller`, `redemption_controller` -> `VoucherTicketCard`, `RewardsTab`, `WalletTab`, `PosRedeemVerifyView`, `PortalRewardsCampaignsView`.
4. **Catalog, Inventory & Suppliers:** `sku_repository`, `inventory_repository`, `supplier_repository` -> `inventory_service` -> controllers -> `PortalCatalogInventoryView`, `PosInventoryView`.
5. **POS Checkout, 80mm Claim QR & Refund:** `pos_bill_repository` -> `pos_bill_service` -> `pos_bill_controller` -> `PosReceiptModal`, `PosCheckoutView`, `PosBillsRefundView`, `DigitalMemberCard`, `HomeTab`.
6. **Dashboard Overview & Campaigns:** `dashboard_repository`, `campaign_repository` -> `dashboard_service`, `campaign_service` -> `PortalOverviewView` (biểu đồ 7 ngày Cột/Đường + `store_breakdown`).

## 7. Technical & Component Specifications
- **Bắt buộc bám sát UI Blueprint chi tiết của từng màn hình** tại [04-COMPONENT-DESIGN.md](./04-COMPONENT-DESIGN.md) mục 5 & mục 6 (lưới CSS `rem`, số lượng `.fx-stat-card`, cột `.data-table`, modal width & các preset chips):
- Mọi page view trong `/portal` và `/pos` **bắt buộc** dùng `PageHeader`, `CCard`, `VButton`.
- **Customer Core Views:** `DigitalMemberCard` (nền `var(--brand-primary)`, prop `clickable` + `.mp-qr-chip`), `OnboardingConsentView` (đủ 6 props), `HomeTab` (4 block động + ô nhập Claim QR 48h), `RewardsTab` (`.m-seg` 4 đoạn + bottom-sheet xác nhận), `WalletTab` (`.m-seg` 3 đoạn + timer 1s + QR sheet), `HistoryTierTab`, `MemberQrSheet`.
- **`PosCheckoutView`:** `.checkout-grid` (`minmax(0, 1.55fr) minmax(23.5714rem, 1fr)`, 1 cột `<= 65rem`), `.sku-grid` thẻ ảnh 16:10 (`resolveSkuImageUrl(sku)`) + badge **`sku.bonus_points`** + inline `- qty +`, 5 preset ghi chú món, chip giảm giá & mệnh giá tiền mặt, Cashier Copilot, Parked Bills (`localStorage`), và 4 modal (`QuickMember`, `ParkLabel`, `ParkedList`, `PosReceiptModal` 80mm QR `PRIMERA_CLAIM|<TENANT_CODE>|<CLAIM_CODE>`).
- **`PosInventoryView`:** chỉ nhập kho chi nhánh & `prefillRestock`, **không gọi** `posApi.createSku` hay `posApi.createSupplier`.
- **`PortalOverviewView`:** 4 `.fx-stat-card` (3 thẻ clickable), 6 `.fx-quick-card`, `.mid-grid` (biểu đồ 7 ngày Cột/Đường cong monotone cubic SVG `700×220` + Low Stock Alerts), `store_breakdown`, và `LedgerTable`.
- **`PortalMembersView` / `PortalPointsRulesView` / `PortalRewardsCampaignsView` / `PortalCatalogInventoryView`:** 5 phân khúc + 4 modal hội viên; 2 tab rule (`form-grid-auto` + `.pipeline-box` 3 nút tính điểm) & sổ cái (Manual Adjust + CSV); 3 `CCard` xếp dọc Quà/Chiến dịch/Nhiệm vụ kèm `.stock-bar`; chọn chi nhánh + `skuForm.bonus_points` + lưới 8 preset ảnh `PRODUCT_IMAGE_PRESETS` (`repeat(8, minmax(0, 1fr))`).
- **`PortalMembersView`, `PortalPointsRulesView`, `PosBillsRefundView`:** gắn nút Xuất CSV qua `exportRowsToCsv`.

## 8. Related APIs & Data
- Toàn bộ 54 endpoint thuộc `member_routes`, `loyalty_routes`, `reward_routes`, `campaign_routes`, `pos_bill_routes`, `inventory_routes`.

## 9. Dependencies
- `PLAN 05`, `PLAN 06`.

## 10. Coding Instructions & Common Pitfalls to Avoid
- Mọi thao tác cộng/trừ điểm đều phải đi qua `append_ledger_and_update_member` bên trong transaction với khóa `FOR UPDATE` — tuyệt đối không cập nhật trực tiếp `members.available_points` bên ngoài.
- Khi tách file Rust dài, luôn giữ mỗi file `<= 250` dòng.
- Bảo vệ các nút demo gửi mã sang POS trong `MemberQrSheet` & `WalletTab` bằng `workspaceStore.isSplitView && !nativeZalo`.

## 11. Validation & Test Cases
- Chạy kịch bản Split-View đầy đủ: (1) Khách mở QR -> gửi sang POS -> thanh toán -> điểm khách nhảy count-up tức thời; (2) Khách lẻ thanh toán -> nhận QR 48h -> gửi sang App -> nhận điểm; (3) Khách đổi quà -> mã `RESERVED` -> POS xác nhận -> `CONFIRMED`; (4) POS hoàn trả -> điểm thu hồi & tồn kho cộng lại; (5) Admin chạy Đối soát sổ cái -> khớp 100%.

## 12. Acceptance Criteria
- Toàn bộ luồng bán hàng, tích điểm, đổi quà, hoàn trả, tồn kho và quản trị lõi hoạt động chính xác, đồng bộ SSE tức thời.

## 13. Definition of Done
- `roleFeatures.test.js` pass 100%, không còn mock data ở UI.

## 14. Completion Status
- Repo gốc: `[x] COMPLETED [VERIFIED]` | Tái tạo mới: `[ ] PENDING`.

---

# PLAN 08 — ADVANCED ECOSYSTEM FEATURES

## 1. Objective
Hoàn thiện toàn bộ các module nâng cao tạo lợi thế cạnh tranh SaaS: Zalo OAuth v4 PKCE + Zalo Hub, Gamified Missions + Daily Check-in Streak + Referrals, POS Cashier Shifts, Quản lý Nhân sự + Live White-label Preview, Open API v1 với Idempotency + Audit Logs, Notification Center và Worker 30s tự hủy mã quá hạn.

## 2. Scope
- Backend: `mission_routes`, `shift_staff_routes`, `open_api_routes` + toàn bộ repo/service/controller tương ứng + `redemption_expiry_service.rs` (30s worker trong `main.rs`).
- Frontend: `ZaloConnectModal.vue`, `ZaloCallbackView.vue`, `NewTenantModal.vue`, `NotificationBellPanel.vue`, `NotificationCenterModal.vue`, `MissionsTab.vue`, `PosShiftsView.vue`, `PortalWhiteLabelView.vue`, `PortalApiAuditView.vue`.

## 3. Prerequisites
- `PLAN 07` hoàn thành.

## 4. Folders & Files to Create
- **Backend (100% folder-per-repository & folder-per-service + `dtos/` theo `architecture_guard.rs`):**
  - Repositories: `repositories/checkin_referral_repository/{mod.rs, checkin_referral_repository.rs}`, `repositories/mission_repository/{mod.rs, mission_read_repo.rs, mission_write_repo.rs}`, `repositories/pos_shift_repository/{mod.rs, pos_shift_repository.rs}`, `repositories/staff_user_repository/{mod.rs, staff_user_repository.rs}`, `repositories/open_api_repository/{mod.rs, open_api_repository.rs}`.
  - Services + `dtos/`: `services/mission_service/{mod.rs, checkin_service.rs, mission_claim_service.rs, mission_list_service.rs, portal_mission_service.rs, referral_service.rs, dtos/{mod.rs, mission_dto.rs}}`, `services/shift_service/{mod.rs, shift_query_service.rs, shift_service.rs, dtos/{mod.rs, shift_dto.rs}}`, `services/staff_service/{mod.rs, staff_service.rs, dtos/{mod.rs, staff_dto.rs}}`, `services/open_api_service/{mod.rs, open_member_reward_service.rs, open_transaction_service.rs, open_refund_service.rs, dtos/{mod.rs, open_api_dto.rs}}`, `services/reward_service/redemption_expiry_service.rs`.
  - Controllers & Routes: `controllers/{mission,shift,staff,open_api,audit_log}_controller.rs`, `router/{mission_routes,shift_staff_routes,open_api_routes}.rs`.
- **Frontend:** `components/workspace/{NewTenantModal,ZaloConnectModal}.vue`, `components/notification/{NotificationBellPanel,NotificationCenterModal}.vue`, `views/auth/ZaloCallbackView.vue`, `views/customer-app/MissionsTab.vue`, `views/mini-pos/PosShiftsView.vue`, `views/merchant-portal/{PortalWhiteLabelView,PortalApiAuditView}.vue`.

## 5. Files to Modify
- `backend/src/router/mod.rs` (merge 3 route modules cuối), `backend/src/main.rs` (spawn worker 30s `expire_overdue_redemptions`).
- `App.vue`, `AppHeader.vue`, `UnifiedWorkspaceBar.vue`, `CustomerAppShell.vue`, `MiniPosShell.vue`, `MerchantPortalShell.vue`, `PortalRewardsCampaignsView.vue` (gắn quản trị Missions).

## 6. Implementation Order
1. Triển khai `redemption_expiry_service.rs` và gắn vào vòng lặp 30s trong `main.rs`.
2. Triển khai Gamification (`mission_routes` + `MissionsTab.vue` + mục Nhiệm vụ trong `PortalRewardsCampaignsView`).
3. Triển khai Ca thu ngân & Nhân sự (`shift_staff_routes` + `PosShiftsView.vue` + tab Chi nhánh & Nhân sự trong `PortalWhiteLabelView.vue`).
4. Triển khai White-label Live Preview (`PortalWhiteLabelView.vue` nhúng `CustomerAppShell preview-mode`) & `NewTenantModal.vue`.
5. Triển khai Open API v1 & Audit Logs (`open_api_routes` + `PortalApiAuditView.vue`).
6. Triển khai `ZaloConnectModal.vue`, `ZaloCallbackView.vue`, `NotificationBellPanel.vue` và `NotificationCenterModal.vue`.

## 7. Technical & Component Specifications
- Đối chiếu UI Blueprint chi tiết tại [04-COMPONENT-DESIGN.md](./04-COMPONENT-DESIGN.md) mục 5 & mục 6:
- `MissionsTab.vue`: dải điểm danh chuỗi 7 ngày (`D1..D7`, `+15..+25`, `D7 +40`), danh sách nhiệm vụ có thanh tiến độ, khối copy mã giới thiệu (`+40/+20`).
- `PortalWhiteLabelView.vue`: 2 sub-tab (`stores_staff` mặc định gồm bảng Chi nhánh + `#footer` thêm nhanh & bảng Nhân sự; `app_design` chia `.wl-split` `minmax(0, 1fr) 27.8571rem` về 1 cột `<= 70rem`) nhúng trực tiếp `<CustomerAppShell preview-mode :preview-config="draft" :preview-as-guest="previewAsGuest" />` và phát `whitelabel.updated` khi lưu.
- `PortalApiAuditView.vue`: `.fx-stat-grid.cols-3`, bảng Audit Logs (`PAGE_SIZE = 8`), dải 5 pill đối tác POS (`KiotViet`, `Sapo`, `iPOS`, `PosApp`, `Haravan`), badge khóa gói `BASIC` (`403`), khung `.connect-code-box` và `.quick-sim-box` gửi đơn mẫu qua `openApi.sendTransaction`.
- `PosShiftsView.vue`: 4 `.fx-stat-card`, form mở ca `.open-shift-grid` kèm 4 chip `FLOAT_PRESETS` (`500k`/`1M`/`2M`/`5M`), thẻ ca mở realtime và modal đóng ca tính `expected_cash_vnd` & chênh lệch `cash_discrepancy_vnd`.

## 8. Related APIs & Data
- Toàn bộ 24 endpoint thuộc `mission_routes` (8), `shift_staff_routes` (8), `open_api_routes` (8).

## 9. Dependencies
- `PLAN 07`.

## 10. Coding Instructions & Common Pitfalls to Avoid
- Điểm danh `checkin_service.rs` bắt buộc dùng `current_vn_date()` (UTC+7), không dùng `Utc::now().date_naive()` kẻo lệch ngày từ `00:00–07:00` sáng giờ Việt Nam.
- Open API `Idempotency-Key` bắt buộc kiểm tra hash payload; trùng key nhưng khác `amount_vnd` phải trả `409 Conflict`.

## 11. Validation & Test Cases
- Chạy `tests/ecosystemExpansion.test.js`.
- Test thủ công: Điểm danh ngày 1 -> `+15đ`, thử điểm danh lại -> `409`; Mở ca -> bán đơn tiền mặt -> đóng ca lệch tiền; Gửi 2 request Open API cùng `Idempotency-Key` -> lần 2 trả `idempotent_replay: true` không cộng điểm lần 2.

## 12. Acceptance Criteria
- Đủ 95 HTTP endpoints hoạt động, tất cả 55 Vue components đã được lắp ghép hoàn chỉnh.

## 13. Definition of Done
- Toàn bộ tính năng nâng cao chạy ổn định, không rò rỉ dữ liệu cross-tenant.

## 14. Completion Status
- Repo gốc: `[x] COMPLETED [VERIFIED]` | Tái tạo mới: `[ ] PENDING`.

---

# PLAN 09 — AUTOMATED TESTING, ARCHITECTURE GUARDRAILS & OPTIMIZATION

## 1. Objective
Thiết lập và chạy trọn bộ cổng kiểm thử tự động cho cả Backend (**10 `architecture_guard` tests + 15 inline unit tests** + Clippy) và Frontend (**9 Vitest suites / 45 tests** + ESLint 10) để đạt **0 errors, 100% pass**.

## 2. Scope
- `backend/tests/architecture_guard.rs`.
- 9 file test trong `frontend/tests/*.test.js`.

## 3. Prerequisites
- `PLAN 08` hoàn thành.

## 4. Folders & Files to Create
- `backend/tests/architecture_guard.rs`.
- `frontend/tests/{designSystem,ecosystemExpansion,format,fullI18nCoverage,httpClient,notificationI18n,roleFeatures,whitelabel,zaloBridge}.test.js`.

## 5. Files to Modify
- Sửa các file phát sinh vi phạm (nếu có): tách file `.rs > 250` dòng, bổ sung key `vi`/`en` thiếu, thay mọi `px`/raw color/chữ tiếng Việt cứng lọt ra ngoài.

## 6. Implementation Order
1. Tạo `backend/tests/architecture_guard.rs` và chạy `cargo test`.
2. Tạo lần lượt 9 bộ test Vitest ở `frontend/tests/`.
3. Chạy `pnpm run lint`, `pnpm test`, sửa sạch mọi vi phạm cho đến khi 0 lỗi.
4. Kiểm tra tối ưu ảnh sản phẩm (`34–53 KB`), loại bỏ code thừa (`PosVietQrModal.vue` và bảng SePay không tồn tại).

## 7. Technical & Component Specifications
- Chi tiết toàn bộ 10 backend guard tests, 15 lib unit tests và 9 frontend test files (45 test cases) xem tại [09-TESTING-AND-VALIDATION.md](./09-TESTING-AND-VALIDATION.md).

## 8. Related APIs & Data
- Kiểm thử mock `fetch` với `http.client.js`, không cần DB chạy cho bộ unit/guard tests.

## 9. Dependencies
- `PLAN 08`.

## 10. Coding Instructions & Common Pitfalls to Avoid
- Không sửa/nới lỏng test để né lỗi — phải sửa code tuân thủ đúng chuẩn (ví dụ: không thêm ngoại lệ vào `fullI18nCoverage.test.js` hay `designSystem.test.js`).

## 11. Validation & Test Cases
- `cd backend && cargo test` -> 100% passed (bao gồm **10/10 `architecture_guard`** và **15/15 lib unit tests**).
- `cd frontend && pnpm run check` (`lint && test && build`) -> 0 errors, 9/9 test files (45/45 tests) passed.

## 12. Acceptance Criteria
- Toàn bộ guardrails kiến trúc, design system, i18n và nghiệp vụ đều xanh 100%.

## 13. Definition of Done
- `cargo test`, `pnpm run lint`, `pnpm test` đều trả exit code `0`.

## 14. Completion Status
- Repo gốc: `[x] COMPLETED [VERIFIED]` | Tái tạo mới: `[ ] PENDING`.

---

# PLAN 10 — BUILD, DOCKER COMPOSE, NGINX SSE & ZALO MINI APP DEPLOYMENT

## 1. Objective
Đóng gói sản phẩm hoàn chỉnh ở cả hai kênh phát hành: Web SaaS chạy bằng 1 lệnh Docker Compose (kèm Nginx SSE Proxy & Cloudflare HTTPS Tunnel) và gói Zalo Mini App (`www/` + `app-config.json` + `zmp-cli`).

## 2. Scope
- `frontend/nginx.conf`, `frontend/Dockerfile`, `backend/Dockerfile`, `docker-compose.yml`, cấu hình `.env` / `.env.zalo`, đóng gói `build` & `build:zalo`.

## 3. Prerequisites
- `PLAN 09` đạt 100% pass.

## 4. Folders & Files to Create
- `frontend/nginx.conf`, `frontend/Dockerfile` (nếu chưa tạo ở PLAN 01).

## 5. Files to Modify
- Kiểm tra đồng bộ `docker-compose.yml`, `frontend/app-config.json` (tự sinh khi chạy `pnpm run build:zalo`).

## 6. Implementation Order
1. Cấu hình `frontend/nginx.conf` (SPA fallback, `/api/` zero-buffering SSE, `/zalo_verifier*.html` rewrite).
2. Cấu hình multi-stage `frontend/Dockerfile` (`node:22-alpine` -> `nginx:1.27-alpine`).
3. Chạy `pnpm run build` (Web `dist/`) và `pnpm run build:zalo` (Zalo `www/` + đồng bộ `app-config.json`).
4. Chạy `docker compose up -d --build` và kiểm tra sức khỏe 4 container (`postgres`, `backend`, `frontend`, `tunnel`).
5. Xác minh thực tế trên `http://localhost:5173` (Web) và deploy bản testing Zalo Mini App (`pnpm run deploy:zalo`) khi có tài khoản Zalo Developer.

## 7. Technical & Component Specifications
- Xem chi tiết biến môi trường, lệnh build và cấu hình Nginx tại [10-DEPLOYMENT.md](./10-DEPLOYMENT.md).

## 8. Related APIs & Data
- Xác minh `GET http://localhost:5173/api/v1/health`, `GET http://localhost:5173/api/v1/workspace/bootstrap`, và luồng SSE `GET http://localhost:5173/api/v1/events/stream?tenant_id=...` qua Nginx.

## 9. Dependencies
- `PLAN 09`.

## 10. Coding Instructions & Common Pitfalls to Avoid
- Quên `proxy_buffering off;` trong `nginx.conf` sẽ làm SSE realtime không đẩy sự kiện ngay xuống trình duyệt.
- Khi build Zalo Mini App (`build:zalo`), phải cấu hình `VITE_API_BASE_URL` trong `frontend/.env.zalo` trỏ tới domain `https://` hợp lệ đã khai báo trên Zalo Mini App Portal.

## 11. Validation & Test Cases
- `docker compose ps` cho thấy `postgres` (`healthy`), `backend` (`Up`), `frontend` (`healthy`), `tunnel` (`Up`).
- `pnpm run build` và `pnpm run build:zalo` đều exit code `0`.

## 12. Acceptance Criteria
- Hệ thống chạy trọn vẹn bằng 1 lệnh Docker; cả Web App lẫn Zalo Mini App bundle đều build sạch và vận hành đồng bộ SSE.

## 13. Definition of Done
- Toàn bộ checklist vận hành trong [10-DEPLOYMENT.md](./10-DEPLOYMENT.md) được xác minh.

## 14. Completion Status
- Repo gốc: `[x] COMPLETED [VERIFIED]` | Tái tạo mới: `[ ] PENDING`.
