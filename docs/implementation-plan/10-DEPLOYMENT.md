# 10 — BUILD, ENVIRONMENT & DEPLOYMENT GUIDE

> **Tài liệu hướng dẫn cấu hình biến môi trường, đóng gói build, triển khai Docker Compose, phát triển cục bộ, mở Cloudflare Tunnel và triển khai Zalo Mini App cho PrimeraLabs Loyalty (`Miniapp-demo`).**
>
> **Quy ước gắn nhãn bằng chứng:** `[VERIFIED]` = xác minh từ file cấu hình thực tế · `[INFERRED]` = suy luận từ kiến trúc hiện tại · `[UNKNOWN / NEED VERIFICATION]` = thông tin sản xuất chưa có trong repo.

---

## 1. Cấu hình Biến Môi trường (Environment Variables) `[VERIFIED]`

### 1.1. Backend (`backend/.env` — mẫu tại `backend/.env.example`, đọc bởi `backend/src/config.rs`)

| Biến môi trường | Bắt buộc | Giá trị mặc định / Mẫu | Ý nghĩa & Ràng buộc thực tế |
|---|---|---|---|
| `APP_HOST` | Không | `0.0.0.0` | Địa chỉ lắng nghe của Axum HTTP server. |
| `APP_PORT` | Không | `8080` | Cổng HTTP của Backend API. |
| `RUST_LOG` | Không | `info,primera_loyalty_be=debug,sqlx=warn` | Bộ lọc log `tracing_subscriber`. |
| `DATABASE_URL` | **Có** | `postgres://primera:primera_secret@localhost:5432/primera_loyalty` | Chuỗi kết nối PostgreSQL 16 (trong Docker Compose bị ghi đè sang host `postgres:5432`). |
| `JWT_SECRET` | **Có** | `primera_loyalty_local_dev_jwt_secret_key_2026_change_in_prod` | Khóa ký JWT `HS256`. **Ràng buộc:** khi `DEMO_MODE=false`, `config.rs` bắt buộc `JWT_SECRET.len() >= 24` và khác khóa mẫu dev. |
| `JWT_EXPIRES_HOURS` | Không | `24` | Thời hạn hiệu lực JWT tính bằng giờ. |
| `DEMO_MODE` | Không | `true` | Khi `true`: tự động chạy seed 3 tenant lúc boot, mở `/api/v1/demo/switch-context` và `/api/v1/demo/reset`. Khi `false`: khóa endpoint switch-context/reset (`403`). |
| `FRONTEND_ORIGIN` | Không | `http://localhost:5173` | Origin được cấp phép CORS cùng fallback redirect sau đăng nhập Zalo. |
| `ZALO_APP_ID` | Khi bật Zalo | `3943211615741207291` | App ID của Zalo App (`Miniappdemo089`) cho luồng Zalo Web OAuth v4 PKCE. |
| `ZALO_APP_SECRET` | Khi bật Zalo | `REPLACE_WITH_YOUR_ZALO_APP_SECRET` | `[UNKNOWN / NEED VERIFICATION]` Secret thật của Zalo App (phải cấp ngoài repo, dùng tạo `appsecret_proof` HMAC-SHA256). |
| `ZALO_REDIRECT_URI` | Khi bật Zalo | `http://localhost:5173/auth/zalo/callback` | Callback URL khớp với cấu hình trên Zalo Developers (cần HTTPS public khi chạy thật). |
| `ZALO_ENABLE_APPSECRET_PROOF` | Không | `true` | Bật/tắt gửi header/param `appsecret_proof` tới Zalo Graph API. |

### 1.2. Frontend Web SPA (`frontend/.env` — mẫu tại `frontend/.env.example`)

| Biến môi trường | Giá trị mẫu | Ý nghĩa |
|---|---|---|
| `VITE_API_BASE_URL` | `/api` | Base URL cho `src/api/http.client.js`. Khi chạy Web SPA qua Nginx hoặc Vite dev proxy, dùng đường dẫn tương đối `/api`. |
| `VITE_APP_NAME` | `Primera Loyalty Demo` | Tên ứng dụng hiển thị ở tiêu đề / metadata. |

### 1.3. Frontend Zalo Mini App (`frontend/.env.zalo` — mẫu tại `frontend/.env.zalo.example`)

| Biến môi trường | Giá trị mẫu | Ý nghĩa |
|---|---|---|
| `VITE_ZALO_MINIAPP_BUILD` | `true` | Bật chế độ đóng gói Mini App (tự ép `true` trong `vite.config.js` khi `--mode zalo`). |
| `VITE_API_BASE_URL` | `https://YOUR_HTTPS_BACKEND_DOMAIN/api` | `[UNKNOWN / NEED VERIFICATION]` URL HTTPS công khai của Backend API (Zalo Mini App WebView không gọi được `/api` tương đối hay HTTP không mã hóa). |
| `VITE_ZALO_MINI_APP_ID` | `REPLACE_WITH_MINI_APP_ID_FROM_MINI_ZALO_ME` | Mini App ID lấy từ `mini.zalo.me` (trong `zmp-cli.json` hiện đang khai báo `354838590194035512`). |

---

## 2. Bốn Chế độ Triển khai & Vận hành `[VERIFIED]`

### Chế độ 1: Docker Compose Toàn phần (4 Services — Khuyến nghị chạy nhanh & Demo)

Kiến trúc container trong `docker-compose.yml`:

```mermaid
flowchart LR
  User["Browser / Zalo Client"] -->|"HTTPS (Cloudflare)"| Tunnel["tunnel (cloudflared)"]
  User -->|"HTTP :5173"| FE["frontend (nginx:1.27-alpine)"]
  Tunnel -->|"http://frontend:80"| FE
  FE -->|"SPA /dist"| FE
  FE -->|"/api/* & /zalo_verifier*.html"| BE["backend (rust:1-bookworm :8080)"]
  BE -->|"SeaORM 1.1 / SQLx Pool :5432"| PG["postgres (postgres:16-alpine)"]
```

- **Danh sách Service & Volume:**
  1. `postgres` (`miniapp_loyalty_pg`): `postgres:16-alpine`, cổng `5432:5432`, healthcheck `pg_isready`, volume `miniapp_pgdata`.
  2. `backend` (`miniapp_loyalty_be`): build từ `backend/Dockerfile` (`rust:1-bookworm`, lệnh `cargo run`), phụ thuộc `postgres: service_healthy`, cổng `8080:8080`, đọc `./backend/.env`, mount `./backend:/app` cùng 3 volume cache (`miniapp_cargo_registry`, `miniapp_cargo_git`, `miniapp_cargo_target`).
  3. `frontend` (`miniapp_loyalty_fe`): multi-stage build từ `frontend/Dockerfile` (`node:22-alpine` + `pnpm@11` build `dist/` → `nginx:1.27-alpine`), cổng `5173:80`, healthcheck `wget`.
  4. `tunnel` (`miniapp_loyalty_tunnel`): `cloudflare/cloudflared:latest`, lệnh `tunnel --no-autoupdate --url http://frontend:80` mở URL HTTPS tạm (`*.trycloudflare.com`).
- **Lệnh triển khai:**
  ```bash
  cp backend/.env.example backend/.env
  docker compose up -d --build
  docker compose logs -f backend
  ```
- **Cấu hình Nginx sống còn (`frontend/nginx.conf`):**
  - `location /api/`: trỏ `http://backend:8080/api/` với `proxy_http_version 1.1`, `proxy_set_header Connection ""`, **`proxy_buffering off;`**, `proxy_cache off;`, `chunked_transfer_encoding off;`, **`proxy_read_timeout 3600s;`** — **bắt buộc** để kết nối SSE `/api/v1/events/stream` truyền sự kiện thời gian thực không bị Nginx gom buffer hay ngắt kết nối sớm.
  - `location ~ ^/zalo_verifier.*\.html$`: rewrite sang `/api/v1/auth/zalo/verifier-html` để xác minh tên miền Zalo động không cần sửa ảnh Docker.
  - `location /`: `try_files $uri $uri/ /index.html;` phục vụ Vue Router HTML5 History Mode (`/app`, `/pos`, `/portal`, `/auth/zalo/callback`).

---

### Chế độ 2: Phát triển Cục bộ (Local Bare-Metal Dev)

Phù hợp khi phát triển tích cực trên máy cá nhân với hot-reload:

1. **Khởi chạy PostgreSQL** (chỉ bật service DB trong Docker hoặc Postgres cài sẵn):
   ```bash
   docker compose up -d postgres
   ```
2. **Chạy Rust Backend (`:8080`):**
   ```bash
   cd backend
   cp .env.example .env
   cargo run
   ```
   *(Backend tự động chạy 7 file SQLx migrations trong `backend/migrations/` và tự động seed 3 tenant mẫu khi `DEMO_MODE=true`.)*
3. **Chạy Vue Frontend (`:5173`):**
   ```bash
   cd frontend
   cp .env.example .env
   pnpm install --frozen-lockfile
   pnpm run dev
   ```
   *(Lưu ý trên Windows PowerShell: dùng `pnpm.cmd install --frozen-lockfile` và `pnpm.cmd run dev` nếu ExecutionPolicy chặn script `.ps1`. Vite tự động proxy `/api` sang `http://localhost:8080` theo `vite.config.js`.)*

---

### Chế độ 3: Phơi HTTPS qua Cloudflare Tunnel cho Zalo OAuth v4 PKCE

Khi kiểm thử đăng nhập Zalo thật hoặc xác minh tên miền trên Zalo Developers:
1. Lấy URL HTTPS được `tunnel` sinh ra:
   ```bash
   docker compose logs tunnel | grep trycloudflare.com
   ```
2. Cập nhật `ZALO_REDIRECT_URI=https://<random>.trycloudflare.com/auth/zalo/callback` và `FRONTEND_ORIGIN=https://<random>.trycloudflare.com` trong `backend/.env` (hoặc cấu hình trong Zalo Connect Modal trên UI), sau đó restart `backend`.
3. Nếu cần xác minh tên miền với Zalo, dán mã xác minh vào `ZaloConnectModal` (gọi `POST /api/v1/auth/zalo/domain-verifier`); Nginx sẽ tự định tuyến `/zalo_verifier*.html` về Backend.

---

### Chế độ 4: Đóng gói & Triển khai Zalo Mini App (`zmp-cli`)

`frontend/vite.config.js` cung cấp nhánh build chuyên biệt cho chế độ `--mode zalo`:
- `base: ''` (đường dẫn tài sản tương đối trong gói Mini App).
- `build.target: 'es2015'`, `outDir: 'www'`, `emptyOutDir: true`, `assetsInlineLimit: 0`.
- `rollupOptions.output.inlineDynamicImports: true`, xuất entry dạng `assets/[name].[hash].module.js`.
- Plugin nội bộ **`zaloMiniAppBundlePlugin()`** tự động đọc `frontend/app-config.json`, cập nhật danh sách `listCSS` và `listSyncJS` mới nhất từ bundle vừa build, ghi đè lại `app-config.json` gốc và phát hành bản sao vào `www/app-config.json`.
- **Các bước thực hiện:**
  ```bash
  cd frontend
  cp .env.zalo.example .env.zalo
  # Điền VITE_API_BASE_URL (HTTPS backend công khai) và VITE_ZALO_MINI_APP_ID vào .env.zalo
  pnpm run build:zalo
  # Đẩy bản testing lên Zalo Mini App (App ID cấu hình trong zmp-cli.json: 354838590194035512)
  pnpm run deploy:zalo
  ```
  *(Lưu ý: `pnpm run deploy:zalo` chạy lệnh `node ./node_modules/zmp-cli/index.js deploy --existing --passive --testing --outputDir www -m "Primera Loyalty HTTPS"` và yêu cầu phiên đăng nhập `zmp-cli` hợp lệ.)*

---

## 3. Danh sách Cần Gia cố Trước Production (Production Hardening Checklist) `[VERIFIED]` / `[UNKNOWN / NEED VERIFICATION]`

Phân tích mã nguồn hiện tại cho thấy repo được tối ưu cho **Single-Node Demo / Sandbox**. Trước khi triển khai Production đa người dùng quy mô lớn, bắt buộc hoàn tất các hạng mục sau:

| # | Hạng mục | Hiện trạng phát hiện từ mã nguồn (`[VERIFIED]`) | Hành động cần thiết cho Production |
|---|---|---|---|
| 1 | **Release Docker Image cho Backend** | `backend/Dockerfile` chạy `cargo run` (debug build) trên ảnh `rust:1-bookworm` kèm volume source code. | Chuyển sang multi-stage Dockerfile (`cargo build --release` → runtime `debian:bookworm-slim`), loại bỏ bind-mount source code và `cargo` toolchain khỏi runtime container. |
| 2 | **Xác thực Staff/Admin khi `DEMO_MODE=false`** | Bảng `staff_users` chưa có cột `password_hash`; endpoint `/api/v1/demo/switch-context` trả `403` khi `DEMO_MODE=false`. `[UNKNOWN / NEED VERIFICATION]` | Thiết kế và bổ sung luồng đăng nhập thật cho `STAFF` và `MERCHANT_ADMIN` (email/password Argon2 + refresh token hoặc SSO/OIDC). |
| 3 | **Xác thực kết nối SSE** | `GET /api/v1/events/stream?tenant_id=...` chưa kiểm tra JWT hoặc single-use ticket. | Cấp short-lived SSE ticket (đổi từ JWT qua POST) hoặc xác thực cookie `HttpOnly` để ngăn thuê bao chéo Tenant. |
| 4 | **Trạng thái in-memory khi Scale ngang** | `zalo_pkce_store`, `zalo_domain_verifier`, và `RealtimeHub` (`tokio::sync::broadcast`) đang nằm trong RAM của 1 process Backend. | Nếu chạy > 1 replica Backend, chuyển PKCE state & pub/sub SSE sang Redis (hoặc PostgreSQL `LISTEN/NOTIFY`). |
| 5 | **Hết hạn điểm theo lịch (`expires_at`)** | Cột `point_ledger_entries.expires_at` đã có trong DB và hằng số `ENTRY_EXPIRE` đang gắn `#[allow(dead_code)]`, chưa có background cron job. `[UNKNOWN / NEED VERIFICATION]` | Bổ sung worker/cron job định kỳ ghi bút toán `EXPIRE` cho các khoản điểm đến hạn theo múi giờ UTC+7. |
| 6 | **Hạ tầng Hosting, TLS & CI/CD** | Chưa có file workflow CI/CD (`.github/workflows/`), tên miền production cố định hay cấu hình backup PostgreSQL trong repo. `[UNKNOWN / NEED VERIFICATION]` | Thiết lập CI chạy `cargo test` + `pnpm run check`, backup định kỳ `miniapp_pgdata`, đặt `DEMO_MODE=false` và `JWT_SECRET` mạnh (>= 32 bytes ngẫu nhiên) trong Secret Manager. |
