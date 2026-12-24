# 00 — Tổng quan Dự án (`PrimeraLabs Loyalty` / `Miniapp-demo`)

> **Mục đích tài liệu:** Cung cấp cái nhìn toàn cảnh về sản phẩm, mục tiêu nghiệp vụ, 3 vai trò người dùng, tech stack thực tế và ranh giới hệ thống để bất kỳ AI Agent hoặc kỹ sư mới nào có thể nắm bắt ngay trong 5 phút.
>
> **Quy ước phân loại bằng chứng trong toàn bộ bộ tài liệu:**
> - `[VERIFIED]` — Đã xác minh trực tiếp từ source code, SQL migration, cấu hình build hoặc automated test trong repo.
> - `[INFERRED]` — Suy luận hợp lý từ kiến trúc, Docker topology hoặc cách sử dụng thực tế.
> - `[UNKNOWN / NEED VERIFICATION]` — Không có trong source code hiện tại (ví dụ: thông tin triển khai production, secret thật, cơ chế xác thực nhân viên khi tắt `DEMO_MODE`); tuyệt đối không tự bịa đặt.

---

## 1. Giới thiệu sản phẩm `[VERIFIED]`

**PrimeraLabs Loyalty** (`Miniapp-demo`) là nền tảng **Multi-tenant White-label Loyalty SaaS** giúp các chuỗi cửa hàng bán lẻ / F&B (cà phê, siêu thị thực phẩm hữu cơ, cửa hàng cây cảnh...) vận hành trọn bộ chương trình khách hàng thân thiết tích hợp **Zalo Mini App**, **Mini POS tại quầy**, **Cổng quản trị chủ cửa hàng (Admin Portal)** và **Open API v1** cho phần mềm POS bên thứ ba.

Điểm kiến trúc đặc trưng của dự án là mô hình **"01 Web Hội Tụ 3 Role · 3 UI + `Split-View` Realtime SSE"**:
- Một ứng dụng Vue 3 duy nhất phục vụ đồng thời 3 giao diện chuyên biệt cho 3 vai trò (`/app`, `/pos`, `/portal`) và cho phép bật chế độ **Split-View** (hiển thị song song App Khách hàng bên trái và Mini POS Thu ngân bên phải) với đồng bộ tức thời qua **Server-Sent Events (SSE)**.
- Cùng một codebase frontend có thể chạy ở **2 chế độ đóng gói**:
  1. **Web App (Docker + Nginx)** trên trình duyệt desktop/mobile (`pnpm run build` -> `dist/`).
  2. **Zalo Mini App Native** chạy trực tiếp trong ứng dụng Zalo (`pnpm run build:zalo` -> `www/` + `app-config.json`, App ID `354838590194035512`, tích hợp `zmp-sdk`).

---

## 2. Mô hình Multi-tenant & 3 Gói SaaS `[VERIFIED]`

Mỗi doanh nghiệp (Tenant) có không gian dữ liệu độc lập (`tenant_id` trên mọi bảng nghiệp vụ), cấu hình nhận diện thương hiệu (`whitelabel_config` JSONB) và API Key riêng (`api_key_hash` SHA-256).

### 2.1 Ba gói SaaS (`backend/src/constants/plans.rs`, `frontend/src/constants/index.js`) `[VERIFIED]`
| Mã gói | Tên hiển thị (VI / EN) | Số chi nhánh tối đa (UI metadata) | Quyền dùng Open API v1 |
| :--- | :--- | :---: | :---: |
| `BASIC` | Cơ bản / Basic | 2 | **Bị chặn** (`403 Forbidden` trong `OpenApiTenant`) |
| `BUSINESS` | Kinh doanh / Business | 15 | **Được phép** |
| `ENTERPRISE` | Doanh nghiệp / Enterprise | Không giới hạn (`999`) | **Được phép** |

### 2.2 Ba Thương hiệu Demo được Seed tự động (`backend/src/seed/`) `[VERIFIED]`
Khi PostgreSQL trống (`tenants = 0`), backend tự động seed 3 tenant mẫu (`seed_if_empty` trong `backend/src/seed/runner.rs`):
1. **`COFFEE`** — Chuỗi cà phê đặc sản (`CF-*` SKUs, 6 món, màu Espresso `#6F4E37`, 3 hội viên mẫu: `MBR-CF-0108` GOLD, `MBR-CF-0209` DIAMOND, `MBR-CF-0310` STANDARD).
2. **`GREEN_MART`** — Chuỗi thực phẩm hữu cơ (`GM-*` SKUs, 6 sản phẩm, màu Emerald `#0F6A43`).
3. **`GARDEN`** — Cửa hàng cây cảnh nội thất (`GD-*` SKUs, 6 sản phẩm, màu Cobalt `#1D4ED8`).

Mỗi tenant khi seed có sẵn: chi nhánh (`stores`), nhân sự (`staff_users`), bộ quy tắc tích điểm `version = 1` (`loyalty_rules`), chiến dịch mẫu (`campaigns`), nhà cung cấp (`suppliers`), danh mục SKU kèm mô tả và ảnh studio (`skus`, `store_inventories`, `stock_in_receipts`), kho quà tặng/voucher (`rewards`), 5 nhiệm vụ gamification (`loyalty_missions`), 3 hội viên mẫu + lịch sử sổ cái điểm bất biến (`members`, `point_ledger_entries`), 1 hóa đơn mẫu (`pos_bills`, `pos_bill_items`) và nhật ký kiểm toán (`audit_logs`).

---

## 3. Ba Vai trò Người dùng & Phạm vi Chức năng `[VERIFIED]`

| Vai trò (`role`) | Route | Shell Component | Chức năng chính |
| :--- | :--- | :--- | :--- |
| **Khách hàng (`CUSTOMER`)** | `/app` | `CustomerAppShell.vue` | Đăng nhập Zalo (`zmp-sdk` / OAuth v4 PKCE / Token / Sandbox) hoặc đăng ký nhanh + PDPA Consent nhận Welcome Bonus; Thẻ hội viên số white-label (`DigitalMemberCard`); Mã QR định danh; Nhập mã QR tích điểm sau hóa đơn 48h; Điểm danh chuỗi 7 ngày + Nhiệm vụ + Giới thiệu bạn bè (`MissionsTab`); Đổi quà giữ chỗ 15 phút (`RewardsTab`); Ví Voucher đếm ngược & hủy hoàn điểm (`WalletTab`); Sổ cái điểm, quyền lợi hạng thẻ & danh sách chi nhánh (`HistoryTierTab`). |
| **Nhân viên Thu ngân (`STAFF_POS`)** | `/pos` | `MiniPosShell.vue` | Bán hàng tại quầy (`PosCheckoutView`: menu ảnh 16:10, ghi chú món, giảm giá, giữ đơn tạm `localStorage`, tìm/tạo nhanh khách, Cashier Copilot gợi ý lên hạng & đổi quà hộ tại quầy, tính tiền thối, in phiếu 80mm có mã QR tích điểm sau 48h); Xác nhận giao quà 1 lần (`PosRedeemVerifyView`); Tra cứu hóa đơn, in lại phiếu, hoàn trả & thu hồi điểm + xuất CSV (`PosBillsRefundView`); Nhập kho chi nhánh & cảnh báo sắp hết hàng (`PosInventoryView`); Mở ca / đóng ca & đối soát lệch tiền mặt (`PosShiftsView`). |
| **Chủ cửa hàng (`MERCHANT_ADMIN`)** | `/portal` | `MerchantPortalShell.vue` | Tổng quan 7 ngày (`PortalOverviewView`: 4 KPI, biểu đồ Cột/Đường 7 ngày, hiệu suất từng chi nhánh, lối tắt nhanh, giao dịch mới nhất); Quản lý Hội viên (`PortalMembersView`: CRUD, phân khúc VIP/Sắp lên hạng/Chưa đồng ý/Chưa mua, thưởng điểm theo nhóm, gộp hồ sơ trùng, xuất CSV); Luật điểm & Sổ cái (`PortalPointsRulesView`: 2 tab gồm cấu hình rule có version + mô phỏng tính điểm 3 bước `.pipeline-box`, và sổ cái điểm toàn hệ thống + điều chỉnh điểm thủ công + xuất CSV; API đối soát `GET /api/v1/portal/ledger/reconcile` sẵn sàng cho kiểm toán); Quà tặng, Chiến dịch & Nhiệm vụ (`PortalRewardsCampaignsView`); Danh mục Hàng hóa, Kho & Nhà cung cấp (`PortalCatalogInventoryView`: CRUD SKU + ảnh + mô tả + điểm thưởng món, kiểm kê điều chỉnh tồn kho, nhập kho); Chi nhánh, Nhân sự & Giao diện thương hiệu (`PortalWhiteLabelView`: Live Preview iPhone trực tiếp); Kết nối POS ngoài Open API v1 & Nhật ký hoạt động (`PortalApiAuditView`). |

---

## 4. Công nghệ sử dụng (Tech Stack) `[VERIFIED]`

### 4.1 Backend (`backend/Cargo.toml`)
| Thành phần | Phiên bản / Crate | Vai trò |
| :--- | :--- | :--- |
| Ngôn ngữ & Runtime | Rust Edition `2021`, `tokio = 1` (`full`) | Async server + background worker 30s |
| Web Framework | `axum = 0.8` (`macros`), `tower = 0.5`, `tower-http = 0.6` (`cors`, `trace`) | Routing, extractors, middleware, SSE |
| ORM & Query Builder | `sea-orm = 1.1` (`sqlx-postgres`, `runtime-tokio-native-tls`, `with-uuid`, `with-chrono`, `with-rust_decimal`, `with-json`, `macros`) | 21 SeaORM Entities, `BaseRepository<E>`, Eloquent-style Query Builder, partial-update `ActiveModel` (`Set`/`NotSet`) |
| DB Driver & Migrations | `sqlx = 0.8` (`postgres`, `migrate`, `tls-native-tls`) | Driver PostgreSQL nền dưới SeaORM (`SqlxPostgresConnector`) & chạy embedded SQL migrations lúc khởi động |
| HTTP Client | `reqwest = 0.12` (`json`, `native-tls`) | Gọi Zalo OAuth v4 & Zalo Graph v2.0 |
| Bảo mật & Mã hóa | `hmac = 0.12`, `sha2 = 0.10`, `hex = 0.4`, `base64 = 0.22`, `rand = 0.8` | Tự ký/xác thực JWT HS256, `appsecret_proof`, SHA-256 API key & Idempotency hash, PKCE S256 |
| Kiểu dữ liệu & Lỗi | `serde = 1`, `serde_json = 1`, `uuid = 1`, `chrono = 0.4`, `rust_decimal = 1.36`, `thiserror = 2`, `urlencoding = 2.1` | Tính điểm chính xác thập phân, chuẩn hóa lỗi `AppError` |
| Cấu hình & Logging | `dotenvy = 0.15`, `tracing = 0.1`, `tracing-subscriber = 0.3` | Đọc `.env`, structured logging |

### 4.2 Frontend (`frontend/package.json`)
| Thành phần | Phiên bản / Package | Vai trò |
| :--- | :--- | :--- |
| Core Framework | `vue = ^3.5.13` (Thuần JavaScript ESM, `<script setup>`, **không dùng TypeScript**) | SPA & Zalo Mini App UI |
| Routing | `vue-router = ^4.5.0` | `createWebHistory` (Web) / `createWebHashHistory` (Native Zalo) |
| Icons & QR | `lucide-vue-next = ^0.475.0`, `qrcode = ^1.5.4` | Biểu tượng vector và render QR canvas/DataURL |
| Zalo Ecosystem | `zmp-sdk = ^2.55.0`, `zmp-cli = ^4.0.7` | Gọi `authorize`, `getAccessToken` và deploy Zalo Mini App |
| Build & Test | `vite = ^6.0.7`, `@vitejs/plugin-vue = ^5.2.1`, `vitest = ^5.1.2` | Dev server, build Web/Zalo, 9 bộ test tự động (45 test cases) |
| Lint & Format | `eslint = ^10.16.0`, `eslint-plugin-vue = ^10.13.0`, `prettier = ^3.10.2`, `pnpm@11` | Kiểm soát chuẩn code ESM + Vue 3 |
| CSS Architecture | Thuần CSS Custom Properties (`tokens.css`, `main.css`, `components.css`), **không dùng Tailwind** | Hệ thống Design System Foxgo (`1rem = 14px`, zero `px`, zero raw hex) |

### 4.3 Cơ sở dữ liệu & Hạ tầng (`docker-compose.yml`, `frontend/nginx.conf`)
| Dịch vụ | Image / Container | Cổng | Vai trò |
| :--- | :--- | :---: | :--- |
| PostgreSQL | `postgres:16-alpine` (`miniapp_loyalty_pg`) | `5432:5432` | 21 bảng nghiệp vụ + Trigger chặn sửa/xóa sổ cái điểm |
| Rust API | `rust:1-bookworm` (`miniapp_loyalty_be`) | `8080:8080` | 95 HTTP endpoints (94 REST + 1 SSE stream) |
| Nginx SPA Proxy | `nginx:1.27-alpine` (`miniapp_loyalty_fe`) | `5173:80` | Phục vụ static SPA, proxy `/api/` zero-buffering SSE, rewrite `/zalo_verifier*.html` |
| HTTPS Tunnel | `cloudflare/cloudflared:latest` (`miniapp_loyalty_tunnel`) | — | Public HTTPS tunnel phục vụ Zalo OAuth v4 callback & domain verification |

---

## 5. Sơ đồ Ngữ cảnh Hệ thống `[VERIFIED]`

```mermaid
flowchart LR
    Customer["Khách hàng (Web / Zalo Mini App /app)"] --> Nginx["Nginx Reverse Proxy (:5173 -> :80)"]
    Cashier["Thu ngân (Mini POS /pos)"] --> Nginx
    Owner["Chủ cửa hàng (Admin Portal /portal)"] --> Nginx
    ExtPOS["Phần mềm POS ngoài (KiotViet / Sapo / iPOS)"] -->|"Open API v1 (X-Api-Key + Idempotency-Key)"| Nginx
    Tunnel["Cloudflare Tunnel (HTTPS)"] --> Nginx

    Nginx -->|"Static SPA /index.html"| Browser["Vue 3 ESM Bundle"]
    Nginx -->|"/api/* (SSE proxy_buffering off)"| Backend["Rust Axum 0.8 API (:8080)"]
    Nginx -->|"/zalo_verifier*.html"| Backend

    Backend -->|"SeaORM 1.1 (SQLx Postgres) + Trigger Immutable Ledger"| DB["PostgreSQL 16 (:5432)"]
    Backend -->|"OAuth v4 PKCE + Graph v2.0 + appsecret_proof"| Zalo["Zalo Platform APIs"]
```

---

## 6. Mục lục Bộ tài liệu Tái tạo Dự án

1. [00-PROJECT-OVERVIEW.md](./00-PROJECT-OVERVIEW.md) — Tổng quan dự án, sản phẩm, tech stack.
2. [01-ARCHITECTURE.md](./01-ARCHITECTURE.md) — Kiến trúc tổng thể 9 tầng chuẩn FoxGo (Service + `dtos/` nội bộ & folder-per-repository), frontend SPA/Zalo, luồng auth & SSE.
3. [02-FOLDER-STRUCTURE.md](./02-FOLDER-STRUCTURE.md) — Cây thư mục đầy đủ và trách nhiệm từng folder/file.
4. [03-UI-UX-GUIDELINES.md](./03-UI-UX-GUIDELINES.md) — Design tokens, hệ màu Foxgo, typography `14px = 1rem`, responsive & a11y.
5. [04-COMPONENT-DESIGN.md](./04-COMPONENT-DESIGN.md) — Đặc tả chi tiết toàn bộ **55 Vue components**.
6. [05-DATA-AND-API.md](./05-DATA-AND-API.md) — 21 bảng PostgreSQL, Models/DTOs, **95 HTTP endpoints** và 4 Vue Stores.
7. [06-BUSINESS-FLOWS.md](./06-BUSINESS-FLOWS.md) — 12 luồng nghiệp vụ cốt lõi & state machine chi tiết.
8. [07-IMPLEMENTATION-PLAN.md](./07-IMPLEMENTATION-PLAN.md) — Kế hoạch triển khai theo dependency `PLAN 01` → `PLAN 10`.
9. [08-CODING-STANDARDS.md](./08-CODING-STANDARDS.md) — Quy chuẩn code & guardrail kiểm thử tự động.
10. [09-TESTING-AND-VALIDATION.md](./09-TESTING-AND-VALIDATION.md) — Hướng dẫn test backend (15 unit tests + 10 guard tests) & frontend (9 files / 45 tests).
11. [10-DEPLOYMENT.md](./10-DEPLOYMENT.md) — Docker Compose, môi trường `.env`, Cloudflare Tunnel & deploy Zalo Mini App.
12. [AI-AGENT-INSTRUCTIONS.md](./AI-AGENT-INSTRUCTIONS.md) — Sổ tay vận hành từng bước dành riêng cho AI Agent tái tạo repo.
