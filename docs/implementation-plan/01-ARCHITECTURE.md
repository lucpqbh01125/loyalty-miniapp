# 01 — Kiến trúc Hệ thống & Luồng Dữ liệu

> Snapshot kiến trúc Rust ban đầu. Source router hiện có 14 route modules/143 method-path entries; schema hiện có 29 bảng live qua 13 SQL migrations. Xem [`../../migration-docs/`](../../migration-docs/) cho trạng thái migration Laravel mới nhất.

> Tài liệu mô tả kiến trúc thực tế của cả **Backend (Rust Axum 9 tầng chuẩn FoxGo — mỗi Service có folder `dtos/` nội bộ, mỗi Repository 1 folder)**, **Frontend (Vue 3 ESM + Reactive Stores + SSE)**, **Nginx Proxy**, **Cơ chế Xác thực/Phân quyền** và **các giới hạn kiến trúc đã phát hiện** từ source code.

---

## 1. Kiến trúc Tổng thể (System Topology) `[VERIFIED]`

```mermaid
flowchart TD
    subgraph ClientLayer["Client & Edge Layer"]
        WebUser["Trình duyệt Web (/app, /pos, /portal, Split-View)"]
        ZaloApp["Zalo Super App (zmp-sdk WebView)"]
        ThirdPartyPOS["POS Bên thứ 3 (REST Open API v1)"]
        CF["Cloudflare Tunnel (miniapp_loyalty_tunnel)"]
    end

    subgraph ProxyLayer["Reverse Proxy (miniapp_loyalty_fe - Nginx 1.27)"]
        NginxStatic["Static Assets & SPA Fallback (/index.html)"]
        NginxApi["/api/* Proxy (proxy_buffering off, 3600s SSE)"]
        NginxZalo["/zalo_verifier*.html -> /api/v1/auth/zalo/verifier-html"]
    end

    subgraph BackendLayer["Backend API (miniapp_loyalty_be - Rust Axum 0.8)"]
        MW["Tower Trace + CORS + request_id_middleware"]
        Router["14 Route Modules (143 method/path entries; source inventory 2026-12-23)"]
        Controllers["19 Controllers (AuthContext / OpenApiTenant + DTO Validate)"]
        Services["Services (DB Transactions + Audit Log + RealtimeHub)"]
        Domain["Pure Domain Math (rule_engine, tier, ledger, redemption)"]
        Repos["Repositories (BaseRepository<E> + 21 SeaORM Repos)"]
        Worker["Background Worker (30s expire_overdue_redemptions)"]
        Hub["RealtimeHub (tokio::sync::broadcast 512)"]
    end

    subgraph DataLayer["Data & External Services"]
        PG["PostgreSQL 16 (21 Tables + Immutable Ledger Trigger)"]
        ZaloAPI["Zalo OAuth v4 & Graph API v2.0"]
    end

    WebUser --> NginxStatic
    WebUser --> NginxApi
    ZaloApp --> CF
    CF --> NginxStatic
    CF --> NginxApi
    CF --> NginxZalo
    ThirdPartyPOS --> NginxApi

    NginxApi --> MW
    NginxZalo --> MW
    MW --> Router --> Controllers --> Services
    Services --> Domain
    Services --> Repos --> PG
    Services --> Hub
    Services --> ZaloAPI
    Worker --> Repos
    Worker --> Hub
    Hub -.->|"SSE /api/v1/events/stream"| NginxApi
```

---

## 2. Kiến trúc Backend — FoxGo 9-Layer Strict Architecture `[VERIFIED]`

Kiến trúc backend tại `backend/src/` được kiểm tra tự động bằng 10 integration tests trong `backend/tests/architecture_guard.rs`. Bất kỳ vi phạm nào về phân tầng, cấu trúc folder `services/<module>_service/dtos/` hay `repositories/<module>_repository/`, giới hạn 250 dòng/file, hardcode tiếng Việt ngoài `common/i18n/` & seed, hoặc thiếu biên `try_controller`/`try_service` sẽ làm `cargo test` thất bại ngay lập tức.

### 2.1 Chín tầng bắt buộc & Chiều phụ thuộc
```mermaid
flowchart LR
    R["router/"] --> C["controllers/"]
    C --> S["services/<module>_service/ (Service + dtos/)"]
    S --> Dom["domain/"]
    S --> Repo["repositories/<module>_repository/"]
    S --> Com["common/"]
    Repo --> Mod["models/"]
    Dom --> Con["constants/"]
    Com --> Con
    Seed["seed/"] --> Repo
```

| Tầng | Đường dẫn | Trách nhiệm cốt lõi | Luật cách ly (`architecture_guard.rs`) |
| :---: | :--- | :--- | :--- |
| 1 | `src/constants/` | Hằng số sự kiện SSE, header HTTP, gói SaaS, role, trạng thái hóa đơn/ca, mã lỗi PostgreSQL, hằng số referral. | **Cấm** `sqlx::query`, **cấm** `use axum::`. |
| 2 | `src/common/` | `AppError`, `ApiResponse<T>`, JWT HS256 (`auth.rs`), extractors `AuthContext` & `OpenApiTenant` (`middleware.rs`), `RealtimeHub`, `write_audit_log`, `i18n/` song ngữ VI/EN + task-local `REQUEST_LOCALE` (`t`/`ts`/`t_args`), `try_catch.rs` (`try_controller` & `try_service` bắt panic & log ngữ cảnh 5xx/External), `pagination`, `sort`, `validation`, UTC+7 `time.rs`, `request_id` (`CURRENT_REQUEST_ID`). | **Cấm** `sqlx::query`, **cấm** tiếng Việt hardcode ngoài `common/i18n/`. |
| 3 | `src/domain/` | Logic nghiệp vụ thuần túy, deterministic, không phụ thuộc DB/HTTP: `rule_engine.rs`, `tier.rs`, `ledger.rs`, `redemption.rs`. Kèm unit test nội bộ. | **Cấm** `sqlx::query`, **cấm** `use axum::`. |
| 4 | `src/models/` | Gồm **21 SeaORM Entities** tại `src/models/entities/` (`DeriveEntityModel`, `Relation`, `ActiveModel`) ánh xạ 1:1 với 21 bảng PostgreSQL, cùng **17 file View Models** (`#[derive(sea_orm::FromQueryResult)]` + `From<EntityModel>`). | **Cấm** `sqlx::query`, **cấm** `use axum::`. |
| 5 | `src/repositories/` | **Tầng duy nhất được thực thi truy vấn SeaORM**. Gồm **`base_repository/` (`BaseRepository<E: EntityTrait>` + `TenantScopedEntity` + `ilike_any` + `PaginatorTrait`)** và **21 folder `<module>_repository/`** nhận `&C` (`C: ConnectionTrait` — dùng chung cho cả `&DatabaseConnection` lẫn `&DatabaseTransaction`). Hỗ trợ Eloquent-style Query Builder, partial update `ActiveModel` (`Set`/`NotSet`), `.lock_exclusive()` (`FOR UPDATE`), và `Statement::from_sql_and_values` cho truy vấn phân tích PostgreSQL. | **Cấm** `sqlx::query`, **cấm** `use axum::`, bắt buộc folder-per-repository (`>= 22` folders). |
| 6 | `src/services/` | Gồm **14 folder `<module>_service/`** chuẩn FoxGo. Mỗi folder chứa file service nghiệp vụ (100% `pub async fn` bọc `try_service(...)`, 100% thông điệp qua `common::i18n`, PostgreSQL Transaction qua `sea_orm::TransactionTrait::begin()`, khóa dòng `FOR UPDATE`, ghi `audit_logs`, phát `RealtimeHub` sau commit) **VÀ thư mục con `dtos/`** (`dtos/mod.rs` + `*_dto.rs` implement `ValidateRequest` song ngữ). Cấm tồn tại `src/dtos/` rời ở cấp ngoài. | **Cấm** `sqlx::query`, **cấm** truy vấn SeaORM trực tiếp; **cấm** `use axum::` trong `*/dtos/`; **bắt buộc** 100% `try_service` & 0 tiếng Việt hardcode. |
| 7 | `src/controllers/` | Nhận Axum extractors (`State<AppState>`, `AuthContext`/`OpenApiTenant`, `Path`, `Query`, `ValidatedJson`), 100% `pub async fn` bọc `try_controller(...)`, kiểm tra phân quyền role, gọi service và đóng gói `ApiResponse` với thông điệp song ngữ `common::i18n`. | **Cấm** `sqlx::query`; **bắt buộc** 100% `try_controller` & 0 tiếng Việt hardcode. |
| 8 | `src/router/` | Chia thành 11 module route gộp trong `router/mod.rs`, gắn middleware stack: `TraceLayer` -> `CorsLayer` -> `request_id_middleware` (tự động scope task-local `REQUEST_LOCALE` từ `Accept-Language` và `CURRENT_REQUEST_ID`). | **Cấm** `sqlx::query`. |
| 9 | `src/seed/` | Dữ liệu khởi tạo 3 tenant demo (`COFFEE`, `GREEN_MART`, `GARDEN`) và quy trình reset demo an toàn. | **Cấm** `sqlx::query` (gọi qua `seed_repository`). |

### 2.2 Khởi động tiến trình & `AppState` (`backend/src/main.rs`, `state.rs`) `[VERIFIED]`
1. Khởi tạo `tracing_subscriber` với `EnvFilter` mặc định `info,primera_loyalty_be=debug,sqlx=warn`.
2. Nạp `AppConfig::from_env()` và chạy `config.validate()` (chặn khởi động nếu `DEMO_MODE=false` mà `JWT_SECRET < 24` ký tự hoặc dùng secret mặc định).
3. Mở `PgPoolOptions` (`max_connections(15)`, `acquire_timeout(10s)`), chạy `sqlx::migrate!("./migrations").run(&pool)`, rồi bọc sang SeaORM `DatabaseConnection` qua `SqlxPostgresConnector::from_sqlx_postgres_pool(pool)`.
4. Tự động gọi `seed_if_empty(&db)` nếu chưa có tenant nào.
5. Khởi tạo `AppState`:
   - `db: sea_orm::DatabaseConnection`
   - `config: Arc<AppConfig>`
   - `realtime: RealtimeHub` (`tokio::sync::broadcast::channel(512)`)
   - `http_client: reqwest::Client` (`connect_timeout: 5s`, `timeout: 15s`)
   - `zalo_pkce_store: Arc<RwLock<HashMap<String, ZaloPkceSession>>>` (TTL dọn dẹp 15 phút)
   - `zalo_domain_verifier: Arc<RwLock<Option<String>>>` (khởi tạo từ env `ZALO_DOMAIN_VERIFIER` nếu có)
7. Spawn background task định kỳ **mỗi 30 giây** (`tokio::time::interval(30s)`) gọi `expire_overdue_redemptions(&worker_pool, &worker_hub)` để tự động chuyển mã `RESERVED` quá hạn sang `EXPIRED`, hoàn `locked_points` và `stock_reserved`. Hỗ trợ graceful shutdown qua `tokio::signal::ctrl_c()` và `watch::channel`.

---

## 3. Kiến trúc Frontend — Vue 3 ESM + Reactive Stores `[VERIFIED]`

Frontend (`frontend/src/`) không sử dụng Pinia hay Vuex mà tổ chức **4 Reactive Singleton Stores** bằng `reactive()` + `computed()` của Vue 3.5, kết hợp `FoxgoUiPlugin` và `I18nPlugin` đăng ký toàn cục trong `src/main.js`.

### 3.1 Chuỗi khởi động ứng dụng (`src/main.js` -> `src/App.vue`) `[VERIFIED]`
1. `main.js`: tìm `#app` (hoặc tự tạo DOM `<div id="app">` để tương thích WebView Zalo), đăng ký `router`, `I18nPlugin`, `FoxgoUiPlugin`, import `./styles/main.css` và mount `App.vue`.
2. `App.vue`:
   - Kích hoạt `useRealtimeSync()` ngay khi khởi tạo để tự động mở `EventSource` theo `workspaceStore.activeTenantId`.
   - Đọc query string (`?split=1`, `?zalo=1`, `?collapsed=1`, `?section=...`, `?tab=...`, `?guest=1`) qua `applyQueryState()`.
   - Gọi `bootstrapWorkspace()`: gọi `GET /api/v1/workspace/bootstrap`, khôi phục phiên Zalo nếu có trong `sessionStorage` (`primera_zalo_customer_session_v1`), sau đó gọi song song 3 request `POST /api/v1/demo/switch-context` để cấp đồng thời 3 JWT token cho 3 role (`CUSTOMER`, `STAFF_POS`, `MERCHANT_ADMIN`) lưu vào `workspaceStore.roleTokens`.
   - Nếu đang chạy trong Zalo Mini App thật (`detectZaloMiniAppRuntime()`), tự động chạy `loginWithZaloMiniAppSdk()` (fallback nhẹ nhàng về màn hình Consent nếu người dùng từ chối).

### 3.2 Luồng dữ liệu giữa UI, Stores, HTTP Client và SSE `[VERIFIED]`
```mermaid
sequenceDiagram
    participant View as Vue View / Component
    participant Store as workspace.store / platform.store
    participant Client as api/http.client.js
    participant API as Rust Axum API
    participant SSE as useRealtimeSync (EventSource)

    View->>Client: posApi.createBill(payload) [role=STAFF_POS]
    Client->>Store: contextProvider() -> { tenantId, roleTokens, locale }
    Client->>API: POST /api/v1/pos/bills (Bearer STAFF_POS, X-Tenant-Id, Accept-Language)
    API-->>Client: 201 Created { success: true, data: bill } + x-request-id
    API-->>SSE: SSE event "points.earned" & "inventory.updated"
    SSE->>Store: pushToast() + pushNotification() + fetchAppHomeData() + bumpSyncTick()
    Store-->>View: Các view đang watch(workspaceStore.syncTick) tự động reload dữ liệu mới
```

### 3.3 Cơ chế Routing & 2 Chế độ Chạy (`src/router/index.js`, `src/services/zalo.bridge.js`) `[VERIFIED]`
- **Web mode:** `createWebHistory()`, thanh `UnifiedWorkspaceBar` hiển thị ở trên cùng, hỗ trợ phím tắt `1` (`/app`), `2` (`/pos`), `3` (`/portal`) và `Split-View`.
- **Native Zalo Mini App mode** (kích hoạt khi có `window.ZaloJavaScriptInterface`, `window.zmp`, User-Agent Zalo, `VITE_ZALO_MINIAPP_BUILD === 'true'`, hoặc `?native=1`):
  - Chuyển sang `createWebHashHistory()`.
  - Ẩn `UnifiedWorkspaceBar`, ẩn khung Titanium iPhone, hiển thị `CustomerAppShell` full-bleed toàn màn hình (`native-zalo`), ẩn các nút demo nội bộ gửi mã sang POS.

---

## 4. Kiến trúc Xác thực, Phân quyền & Bảo mật `[VERIFIED]`

### 4.1 Luồng 1 — Internal JWT HS256 (`AuthContext` trong `backend/src/common/middleware.rs`)
- Tự triển khai JWT HS256 bằng `hmac` + `sha2` + `base64 URL_SAFE_NO_PAD` (`backend/src/common/auth.rs`), payload `JwtClaims`:
  `{ sub, tenant_id, role, store_id, member_id, is_guest, exp }`.
- Mọi request có `AuthContext`:
  1. Đọc `Accept-Language` -> `Locale::Vi` hoặc `Locale::En`.
  2. Xác thực `Authorization: Bearer <token>` và hạn `exp`.
  3. Nếu có header `X-Tenant-Id`, **bắt buộc khớp `claims.tenant_id`**, nếu lệch trả `403 Forbidden` (`tenant_mismatch`) — ngăn chặn Cross-Tenant Data Leak.
  4. Controller gọi guard tương ứng:
     - `auth.require_customer()` / `auth.require_member_id()` cho `/api/v1/app/*`.
     - `auth.require_pos_or_admin()` cho `/api/v1/pos/*`.
     - `auth.require_admin()` cho `/api/v1/portal/*`.

### 4.2 Luồng 2 — External POS Open API v1 (`OpenApiTenant`)
- Dùng cho 7 endpoint `/api/open/v1/*`:
  1. Đọc header `X-Api-Key`, băm `sha256_hex(api_key)` và tra `tenants.api_key_hash`.
  2. Từ chối `403 Forbidden` nếu `tenant.saas_plan == "BASIC"`.
  3. Các endpoint ghi giao dịch (`POST /api/open/v1/transactions`, `POST /api/open/v1/refund`) bắt buộc header `Idempotency-Key`, băm payload `sha256_hex`, khóa dòng `idempotency_records` `FOR UPDATE`:
     - Trùng key + **khớp hash payload**: trả lại đúng `response_body` cũ kèm `"idempotent_replay": true` (không cộng/trừ điểm lần 2).
     - Trùng key + **khác hash payload**: trả `409 Conflict`.

### 4.3 Luồng 3 — Bảo vệ Sổ cái Bất biến & An toàn Frontend
- **Database Trigger (`202612160002_ledger_immutability.sql`):** Chặn cứng mọi lệnh `UPDATE` và `DELETE` trên `point_ledger_entries` (chỉ cho phép `DELETE` khi transaction thiết lập `SET LOCAL primera.allow_demo_reset = 'true'`).
- **XSS & Formula Injection Prevention:** Cấm hoàn toàn `v-html` trên toàn bộ `frontend/src/` (highlight từ khóa bằng mảng token `splitHighlight` + `<mark>`); xuất CSV qua `exportCsv.js` luôn thêm UTF-8 BOM `\uFEFF` và chèn tiền tố `'` cho các ô bắt đầu bằng `=`, `+`, `-`, `@`, `\t`, `\r`.

---

## 5. Các Vấn đề & Giới hạn Kiến trúc Phát hiện được `[VERIFIED]`

Đây là các điểm kỹ thuật thực tế phát hiện khi reverse-engineer repo (AI Agent tái tạo hoặc kỹ sư đưa lên production cần lưu ý):

1. **Trạng thái In-Memory trên Backend (`backend/src/state.rs`, `common/realtime.rs`):**
   - `zalo_pkce_store`, `zalo_domain_verifier` và `RealtimeHub` (`broadcast::channel(512)`) đều nằm trong RAM của 1 tiến trình Rust.
   - *Hệ quả:* Hoạt động mượt trên triển khai 1 node; nếu scale ngang nhiều replica backend cần thay bằng Redis/PostgreSQL `LISTEN/NOTIFY`.
2. **Xác thực Nhân sự / Chủ cửa hàng khi `DEMO_MODE=false` (`demo_auth_service.rs`, `staff_users`):**
   - Bảng `staff_users` hiện không có cột `password_hash` hay cấu hình OIDC/SSO, và không có endpoint `POST /api/v1/auth/staff/login`.
   - Khi `DEMO_MODE=false`, `POST /api/v1/demo/switch-context` trả `403 Forbidden`. `[UNKNOWN / NEED VERIFICATION]` về cơ chế đăng nhập nhân viên/admin cho môi trường production thật.
3. **SSE Stream chưa kiểm tra JWT (`GET /api/v1/events/stream?tenant_id=...`):**
   - Vì chuẩn `EventSource` của trình duyệt không hỗ trợ gắn custom header `Authorization`, stream hiện chỉ lọc theo query `tenant_id`. `[INFERRED]` Trên production nên bổ sung short-lived SSE ticket hoặc HttpOnly cookie.
4. **Phụ thuộc chéo Role Token tại `PosCheckoutView.vue` (dòng 209):**
   - Khi thu ngân gõ tìm hội viên trong ô autocomplete, `PosCheckoutView.vue` gọi `portalApi.getMembers({ q })` (sử dụng token `MERCHANT_ADMIN` trong `workspaceStore.roleTokens`) để lấy danh sách gợi ý nhanh, và dùng `posApi.lookupMember(q)` (`STAFF_POS`) khi xác nhận chọn khách. Trong chế độ hội tụ 3 role cả 3 token đều sẵn có; nếu tách ứng dụng POS độc lập chỉ có token `STAFF_POS` thì lời gọi autocomplete sẽ rơi vào `catch` (trả mảng rỗng) còn lookup chính vẫn chạy bình thường.
5. **Backend `Dockerfile` tối ưu cho Dev (`backend/Dockerfile`):**
   - Đang dùng `FROM rust:1-bookworm` và `CMD ["cargo", "run"]` kèm volume bind-mount `./backend:/app`. Trên production nên chuyển sang multi-stage build `cargo build --release` copy binary sang `debian:bookworm-slim`.
6. **Phân trang Client-side trên một số danh sách:**
   - Dù `backend/src/common/pagination.rs` đã có và `GET /api/v1/portal/ledger` phân trang server-side, nhiều danh sách khác (`members`, `bills`, `rewards`, `skus`) trả toàn bộ danh sách theo tenant và phân trang phía client qua `BasePagination.vue` (`PAGE_SIZE = 6` hoặc `8`).
7. **Tài liệu `README.md` gốc có thông tin cũ:**
   - `README.md` ghi "16 bảng multi-tenant" và dẫn link `./doc.md`, `./plan.md` không tồn tại trên đĩa; thực tế sau 7 migration có **21 bảng domain đang hoạt động**.
8. **Ledger `EXPIRE` chưa có background worker tự động `[VERIFIED]`:**
   - Cột `point_ledger_entries.expires_at` và hằng số `ENTRY_EXPIRE` (`#[allow(dead_code)]` trong `backend/src/domain/ledger.rs`) đã có sẵn trong schema và domain, nhưng chưa có scheduled job quét hết hạn điểm (khác với worker 30s cho `redemptions`).
