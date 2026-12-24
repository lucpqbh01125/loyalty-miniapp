# Primera Loyalty SaaS Platform (`Miniapp-demo`)

Multi-tenant loyalty app with a Vue 3 frontend, Rust/Axum backend, and PostgreSQL.

## Backend

- The Rust service in `backend/` is the API entry point at `http://localhost:8080`.
- Docker Compose builds that service from `backend/Dockerfile`; Nginx forwards `/api/` and SSE requests to it.
- API contracts remain documented in [05-DATA-AND-API.md](docs/implementation-plan/05-DATA-AND-API.md); the reference backend folder layout is in [02-FOLDER-STRUCTURE.md](docs/implementation-plan/02-FOLDER-STRUCTURE.md).

## Local setup

Copy the ignored environment files once, preserving any existing `.env` files:

```powershell
if (-not (Test-Path .env)) { Copy-Item .env.example .env }
if (-not (Test-Path backend/.env)) { Copy-Item backend/.env.example backend/.env }
```

Set `JWT_SECRET` in the root `.env` if you need to override the development value. Then start the database, backend, and frontend:

```powershell
docker compose up -d --build --remove-orphans postgres backend frontend
```

Add `tunnel` to the Compose command only after placing a real `CLOUDFLARE_TUNNEL_TOKEN` in the root `.env`.

| Service | URL | Role |
| --- | --- | --- |
| Frontend | `http://localhost:5173` | Vue 3 SPA, Nginx proxy and Zalo callback |
| Rust API | `http://localhost:8080` | Application API |
| PostgreSQL 16 | `localhost:5432` | Current application database |

## Zalo login

Keep the Zalo settings in `backend/.env`. The callback URL used for local setup is `http://localhost:5173/auth/zalo/callback`; public testing requires a configured HTTPS domain in Zalo Developers.

## Product documentation

- [Product and UI overview](doc.md)
- [Feature flow document](docs/TAI-LIEU-LUONG-CHUC-NANG-PRIMERA-LOYALTY.md)
- [API/data contracts and source migration plan](docs/implementation-plan/05-DATA-AND-API.md)


pnpm.cmd exec zmp login
pnpm.cmd run deploy:zalo