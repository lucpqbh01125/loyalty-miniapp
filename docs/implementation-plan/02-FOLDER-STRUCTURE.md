# 02 — Cấu trúc Thư mục & Trách nhiệm Từng File (Chuẩn FoxGo)

> Toàn bộ cây thư mục và danh mục file dưới đây được xác minh trực tiếp từ repo `d:\PrimeraLabs\Miniapp-demo` `[VERIFIED]` sau khi chuẩn hóa toàn bộ Backend sang **quy ước thư mục kiểu FoxGo** (mỗi Service là một thư mục `<module>_service/` chứa file service đó kèm thư mục `dtos/` nội bộ; mỗi Repository là một thư mục `<module>_repository/` riêng biệt).

---

## 1. Quy ước Tổ chức Folder Chuẩn FoxGo `[VERIFIED]`

Tương đồng trực tiếp với mô hình `FoxGo-BE` / `Foxgo-BE-Admin`, toàn bộ tầng nghiệp vụ và truy cập dữ liệu của `backend/src/` tuân thủ quy tắc **gom nhóm theo module (Feature-Cohesive Module Folders)** và được khóa chặt tự động bởi `backend/tests/architecture_guard.rs`:

```text
backend/src/
├── services/
│   ├── mod.rs
│   └── <module>_service/              # Mỗi Service là 1 folder riêng biệt (14 folders)
│       ├── mod.rs                     # Khai báo pub mod dtos; + re-export hàm service
│       ├── <module>_service.rs        # (hoặc tách thành nhiều sub-service .rs <= 250 dòng)
│       └── dtos/                      # Folder DTO nằm NGAY BÊN TRONG service sở hữu nó
│           ├── mod.rs
│           └── <entity>_dto.rs        # Request / Query / Output DTOs (+ ValidateRequest)
│
└── repositories/
    ├── mod.rs
    ├── base_repository/               # Generic BaseRepository<E: EntityTrait> + TenantScopedEntity (giống FoxGo BaseRepository)
    │   ├── mod.rs
    │   └── base_repository.rs         # query_for_tenant, find_by_id_scoped, lock_by_id_scoped, create, update, paginate, ilike_any
    └── <module>_repository/           # Mỗi domain Repository là 1 folder riêng biệt (21 folders -> tổng 22 folders)
        ├── mod.rs                     # Re-export pub use *;
        └── <module>_repository.rs     # SeaORM Query Builder + ActiveModel (Set/NotSet) (hoặc tách *_read_repo / *_write_repo <= 250 dòng)
```

**Lợi ích cốt lõi:**
- Mở bất kỳ thư mục `services/<module>_service/` nào là thấy trọn vẹn **nghiệp vụ (`*.rs`) + hợp đồng dữ liệu đầu vào/ra (`dtos/*_dto.rs`)** của đúng domain đó, không phải nhảy chéo sang một thư mục `src/dtos/` phẳng rời rạc.
- Mở bất kỳ thư mục `repositories/<module>_repository/` nào là thấy trọn vẹn toàn bộ truy vấn SeaORM (`BaseRepository<E>` / `ActiveModel`) và cơ chế khóa hàng (`FOR UPDATE`) của bảng tương ứng; khi file chạm ngưỡng `220–250` dòng chỉ cần tách thêm file con ngay trong folder đó mà không đổi đường dẫn import của tầng trên.

---

## 2. Cây Thư mục Thực tế Đầy đủ (Khai triển 100% từng File) `[VERIFIED]`

*(Đã loại trừ các thư mục sinh tự động `node_modules/`, `target/`, `dist/`, `www/`, `.git/`.)*

```text
Miniapp-demo/
├── .gitignore
├── README.md
├── docker-compose.yml                         # 4 services: postgres, backend, frontend (Nginx), tunnel (cloudflared)
├── report_loyalty_releveled.docx              # Tài liệu báo cáo tham khảo ngoài code
├── system-prompt.md                           # Ghi chú prompt thiết kế ngoài code
├── docs/
│   └── implementation-plan/                   # Bộ 12 tài liệu kỹ thuật & AI reconstruction này
│
├── backend/                                   # Rust 2021 + Axum 0.8 + SeaORM 1.1 (SQLx 0.8 Postgres) — 9 top-level layers
│   ├── .dockerignore
│   ├── .env                                   # (Gitignored — chứa secret cục bộ)
│   ├── .env.example
│   ├── Cargo.lock
│   ├── Cargo.toml
│   ├── Dockerfile
│   ├── migrations/                            # 7 SQLx migrations -> 21 bảng sống + 1 trigger bất biến
│   │   ├── 202612160001_init_core_schema.sql
│   │   ├── 202612160002_ledger_immutability.sql
│   │   ├── 202612160003_pos_admin_loyalty_expansion.sql
│   │   ├── 202612160004_sepay_missions_shifts_staff.sql
│   │   ├── 202612160005_drop_sepay_tables.sql
│   │   ├── 202612160006_add_sku_description.sql
│   │   └── 202612160007_add_sku_image_url.sql
│   ├── tests/
│   │   └── architecture_guard.rs              # 10 integration & FoxGo architecture/i18n/try-catch guard tests
│   └── src/
│       ├── config.rs                          # Đọc & validate biến môi trường (AppConfig)
│       ├── lib.rs                             # Khai báo 9 tầng + config/state (không còn top-level dtos)
│       ├── main.rs                            # Bootstrap DB pool, migrate, seed, 30s expiry worker, Axum server
│       ├── state.rs                           # AppState (PgPool, Config, RealtimeHub, HTTP client, PKCE store)
│       │
│       ├── constants/                         # Layer 1: Constants (8 files + mod.rs)
│       │   ├── mod.rs
│       │   ├── events.rs                      # 9 tên sự kiện SSE realtime
│       │   ├── headers.rs                     # Header chuẩn (Authorization, X-Tenant-Id, X-Api-Key, Idempotency-Key...)
│       │   ├── loyalty.rs                     # Hằng số referral, điểm danh, loại bút toán sổ cái
│       │   ├── pagination.rs                  # Giới hạn phân trang mặc định & tối đa
│       │   ├── pg_codes.rs                    # PostgreSQL SQLSTATE (23505, 23514, 23503)
│       │   ├── plans.rs                       # Gói SaaS (BASIC, BUSINESS, ENTERPRISE)
│       │   ├── roles.rs                       # Vai trò (CUSTOMER, STAFF_POS, MERCHANT_ADMIN)
│       │   └── status.rs                      # Trạng thái hóa đơn, đổi quà, ca bán hàng
│       │
│       ├── common/                            # Layer 2: Cross-cutting Primitives (i18n/, try_catch.rs, auth, error, middleware...)
│       │   ├── mod.rs
│       │   ├── audit.rs                       # Helper write_audit_log ghi vào bảng audit_logs trong tx
│       │   ├── auth.rs                        # Ký/verify JWT HS256 (lỗi song ngữ), SHA-256 hex, HMAC-SHA256 appsecret_proof
│       │   ├── error.rs                       # AppError & ánh xạ HTTP status / SQLSTATE tự động theo REQUEST_LOCALE
│       │   ├── i18n/                          # Engine i18n song ngữ VI/EN (task-local REQUEST_LOCALE + t/ts/t_args)
│       │   │   ├── mod.rs                     # Locale, REQUEST_LOCALE, current_locale(), msg, t, ts, t_args, all_message_keys()
│       │   │   ├── catalog_common.rs          # Key chung: auth, middleware, DB constraint, domain, repositories
│       │   │   ├── catalog_validation.rs      # Key validation DTO (ValidateRequest)
│       │   │   ├── catalog_controllers.rs     # Key phản hồi thành công của 19 controllers
│       │   │   ├── catalog_services_a.rs      # Key nghiệp vụ: auth, campaign, inventory, loyalty
│       │   │   ├── catalog_services_b.rs      # Key nghiệp vụ: member, mission, checkin, referral
│       │   │   └── catalog_services_c.rs      # Key nghiệp vụ: open_api, pos_bill, reward, shift, staff, tenant
│       │   ├── middleware.rs                  # Axum extractors AuthContext & OpenApiTenant
│       │   ├── pagination.rs                  # PaginationParams::normalized (clamp page >= 1, per_page 1..=100)
│       │   ├── realtime.rs                    # RealtimeHub (tokio::sync::broadcast channel 512)
│       │   ├── request_id.rs                  # sanitize_or_generate_request_id, CURRENT_REQUEST_ID & request_id_middleware (scope Locale)
│       │   ├── response.rs                    # ApiResponse<T> envelope chuẩn + ApiMeta
│       │   ├── sort.rs                        # normalize_sort_direction (ASC/DESC whitelist)
│       │   ├── tenant.rs                      # Helper lấy & xác thực tenant/store context
│       │   ├── time.rs                        # Múi giờ Việt Nam UTC+7 (to_vn_date, vn_day_utc_bounds)
│       │   ├── try_catch.rs                   # Biên try_controller & try_service bắt panic (catch_unwind) & log 5xx kèm request_id/locale
│       │   └── validation.rs                  # Trait ValidateRequest, ValidatedJson (sync_scope Locale) & FieldError
│       │
│       ├── domain/                            # Layer 3: Pure Business Math (4 files + mod.rs + 10 inline unit tests; tổng 15 lib unit tests)
│       │   ├── mod.rs
│       │   ├── ledger.rs                      # Tính biến động số dư, kiểm tra bất biến không âm, đối soát từ 0
│       │   ├── redemption.rs                  # Sinh mã đổi quà 1 lần, kiểm tra hết hạn & chuyển trạng thái
│       │   ├── rule_engine.rs                 # Pipeline tính điểm (base -> tier -> campaign -> rounding -> cap)
│       │   └── tier.rs                        # Đánh giá 3 hạng thẻ (STANDARD / GOLD / DIAMOND) & tiến độ lên hạng
│       │
│       ├── models/                            # Layer 4: 21 SeaORM Entities + 17 View Model files (FromQueryResult)
│       │   ├── mod.rs
│       │   ├── entities/                      # 21 SeaORM Entity Models (DeriveEntityModel + Relation + ActiveModel)
│       │   │   ├── mod.rs
│       │   │   ├── prelude.rs                 # Export 21 Entity aliases (Campaign, Member, PosBill, Reward...)
│       │   │   ├── audit_log.rs
│       │   │   ├── campaign.rs
│       │   │   ├── idempotency_record.rs
│       │   │   ├── loyalty_mission.rs
│       │   │   ├── loyalty_rule.rs
│       │   │   ├── member.rs
│       │   │   ├── member_checkin.rs
│       │   │   ├── member_mission_claim.rs
│       │   │   ├── point_ledger_entry.rs
│       │   │   ├── pos_bill.rs
│       │   │   ├── pos_bill_item.rs
│       │   │   ├── pos_shift.rs
│       │   │   ├── redemption.rs
│       │   │   ├── reward.rs
│       │   │   ├── sku.rs
│       │   │   ├── staff_user.rs
│       │   │   ├── stock_in_receipt.rs
│       │   │   ├── store.rs
│       │   │   ├── store_inventory.rs
│       │   │   ├── supplier.rs
│       │   │   └── tenant.rs
│       │   ├── audit_log.rs
│       │   ├── auth.rs
│       │   ├── campaign.rs
│       │   ├── dashboard.rs
│       │   ├── inventory.rs
│       │   ├── ledger.rs
│       │   ├── loyalty_rule.rs
│       │   ├── member.rs
│       │   ├── mission.rs
│       │   ├── pos_bill.rs
│       │   ├── pos_shift.rs
│       │   ├── redemption.rs
│       │   ├── reward.rs
│       │   ├── sku.rs
│       │   ├── staff_user.rs
│       │   ├── store.rs
│       │   └── tenant.rs
│       │
│       ├── repositories/                      # Layer 5: SeaORM Repositories ONLY (BaseRepository + 21 Domain Folders = 22)
│       │   ├── mod.rs
│       │   ├── base_repository/
│       │   │   ├── mod.rs
│       │   │   └── base_repository.rs         # Generic BaseRepository<E: EntityTrait>, TenantScopedEntity, PaginatedItems, ilike_any
│       │   ├── audit_log_repository/
│       │   │   ├── mod.rs
│       │   │   └── audit_log_repository.rs    # SeaORM BaseRepository<AuditLog> insert & filter
│       │   ├── campaign_repository/
│       │   │   ├── mod.rs
│       │   │   └── campaign_repository.rs     # SeaORM BaseRepository<Campaign> CRUD & toggle ActiveModel
│       │   ├── checkin_referral_repository/
│       │   │   ├── mod.rs
│       │   │   └── checkin_referral_repository.rs  # SeaORM điểm danh 7 ngày & giới thiệu (.lock_exclusive())
│       │   ├── dashboard_repository/
│       │   │   ├── mod.rs
│       │   │   └── dashboard_repository.rs    # KPIs tổng quan, biểu đồ 7 ngày, cảnh báo tồn, store breakdown
│       │   ├── inventory_repository/
│       │   │   ├── mod.rs
│       │   │   └── inventory_repository.rs    # SeaORM tồn kho chi nhánh (OnConflict upsert + .lock_exclusive()) & phiếu nhập
│       │   ├── loyalty_rule_repository/
│       │   │   ├── mod.rs
│       │   │   └── loyalty_rule_repository.rs # SeaORM quy tắc tích điểm theo version & chiến dịch nhân điểm
│       │   ├── member_repository/
│       │   │   ├── mod.rs
│       │   │   ├── member_overview_repo.rs    # Thống kê, voucher hoạt động, sổ điểm & đơn gần nhất
│       │   │   ├── member_read_repo.rs        # Tra cứu theo ID/SĐT/mã thẻ + .lock_exclusive()
│       │   │   └── member_write_repo.rs       # Tạo, sửa, consent, cập nhật điểm/hạng, gộp hội viên (ActiveModel)
│       │   ├── mission_repository/
│       │   │   ├── mod.rs
│       │   │   ├── mission_read_repo.rs       # Danh sách nhiệm vụ & tiến độ hoàn thành (group_by)
│       │   │   └── mission_write_repo.rs      # CRUD nhiệm vụ & ghi nhận claim thưởng (ActiveModel)
│       │   ├── open_api_repository/
│       │   │   ├── mod.rs
│       │   │   └── open_api_repository.rs     # SeaORM idempotency_records (.lock_exclusive()) & tra cứu Open API
│       │   ├── point_ledger_repository/
│       │   │   ├── mod.rs
│       │   │   ├── ledger_read_repo.rs        # Sổ cái App/Portal (JOIN Member + phân trang) & đối soát từ 0
│       │   │   └── ledger_write_repo.rs       # Khóa số dư hội viên, append point_ledger_entries & cập nhật số dư
│       │   ├── pos_bill_repository/
│       │   │   ├── mod.rs
│       │   │   ├── bill_read_claim_repo.rs    # Đọc hóa đơn (LEFT JOIN Member), dòng món, khóa claim QR 48h
│       │   │   └── bill_write_repo.rs         # Tạo pos_bills / pos_bill_items, trừ/hoàn tồn kho (update_many)
│       │   ├── pos_shift_repository/
│       │   │   ├── mod.rs
│       │   │   └── pos_shift_repository.rs    # Mở/đóng ca bán hàng (ActiveModel), tổng hợp doanh thu ca
│       │   ├── redemption_repository/
│       │   │   ├── mod.rs
│       │   │   ├── redemption_read_repo.rs    # Ví voucher, danh sách POS chờ giao, quét quá hạn (SKIP LOCKED)
│       │   │   └── redemption_write_repo.rs   # Giữ chỗ, cập nhật trạng thái & xác nhận giao quà 1 lần
│       │   ├── reward_repository/
│       │   │   ├── mod.rs
│       │   │   ├── reward_read_repo.rs        # Danh mục quà App/Portal & khóa quà (.lock_exclusive())
│       │   │   └── reward_write_repo.rs       # CRUD quà (ActiveModel) & cộng/trừ stock_reserved (update_many)
│       │   ├── seed_repository/
│       │   │   ├── mod.rs
│       │   │   ├── seed_catalog_repo.rs       # SeaORM seed nhà cung cấp, SKU, tồn kho, quà
│       │   │   ├── seed_member_repo.rs        # SeaORM seed hội viên, sổ điểm, hóa đơn mẫu
│       │   │   └── seed_tenant_repo.rs        # SeaORM seed tenant, stores, staff, rules, campaigns & reset demo
│       │   ├── sku_repository/
│       │   │   ├── mod.rs
│       │   │   ├── sku_read_repo.rs           # Menu POS, danh mục Portal kèm tổng tồn chuỗi & khóa SKU
│       │   │   └── sku_write_repo.rs          # CRUD SKU (partial ActiveModel), toggle & khởi tạo tồn đa chi nhánh
│       │   ├── staff_user_repository/
│       │   │   ├── mod.rs
│       │   │   └── staff_user_repository.rs   # SeaORM LEFT JOIN Store & CRUD nhân sự (partial ActiveModel)
│       │   ├── store_repository/
│       │   │   ├── mod.rs
│       │   │   └── store_repository.rs        # SeaORM CRUD chi nhánh, đếm & khởi tạo tồn (OnConflict DO NOTHING)
│       │   ├── supplier_repository/
│       │   │   ├── mod.rs
│       │   │   └── supplier_repository.rs     # SeaORM BaseRepository<Supplier> CRUD nhà cung cấp
│       │   ├── tenant_repository/
│       │   │   ├── mod.rs
│       │   │   ├── tenant_provisioning_repo.rs # SeaORM tạo tenant mới kèm dữ liệu khởi tạo & seed_default_missions
│       │   │   └── tenant_queries.rs          # Đọc tenant, verify API key, partial update whitelabel (ActiveModel)
│       │   └── zalo_auth_repository/
│       │       ├── mod.rs
│       │       └── zalo_auth_repository.rs    # SeaORM liên kết zalo_user_id <-> member & sandbox member
│       │
│       ├── services/                          # Layer 6: Business Services + Co-located DTOs (14 Folders · 19 DTO Files)
│       │   ├── mod.rs
│       │   ├── audit_log_service/
│       │   │   ├── mod.rs
│       │   │   ├── audit_log_service.rs       # Truy vấn nhật ký kiểm toán Portal
│       │   │   └── dtos/
│       │   │       ├── mod.rs
│       │   │       └── audit_log_dto.rs       # AuditLogQuery
│       │   ├── auth_service/
│       │   │   ├── mod.rs
│       │   │   ├── demo_auth_service.rs       # Demo switch-context cấp JWT 3 vai trò & get_auth_me
│       │   │   ├── zalo_oauth_service.rs      # Đổi authorization_code PKCE / access_token qua Zalo Graph v2.0
│       │   │   ├── zalo_pkce_service.rs       # Trạng thái cấu hình Zalo & sinh URL OAuth v4 PKCE S256
│       │   │   ├── zalo_sandbox_service.rs    # Đăng nhập Zalo Sandbox & quản lý mã xác minh tên miền HTML
│       │   │   └── dtos/
│       │   │       ├── mod.rs
│       │   │       └── auth_dto.rs            # DemoSwitchRequest, ZaloLoginUrlQuery, ZaloExchangeRequest...
│       │   ├── campaign_service/
│       │   │   ├── mod.rs
│       │   │   ├── campaign_service.rs        # CRUD & bật/tắt chiến dịch nhân điểm
│       │   │   └── dtos/
│       │   │       ├── mod.rs
│       │   │       └── campaign_dto.rs        # UpsertCampaignRequest
│       │   ├── dashboard_service/
│       │   │   ├── mod.rs
│       │   │   ├── dashboard_service.rs       # Tổng hợp KPIs 7 ngày, biểu đồ, cảnh báo kho, store breakdown
│       │   │   └── dtos/
│       │   │       ├── mod.rs
│       │   │       └── dashboard_dto.rs       # PortalOverviewKpisDto, PortalOverviewResponseDto
│       │   ├── inventory_service/
│       │   │   ├── mod.rs
│       │   │   ├── portal_sku_service.rs      # Admin CRUD SKU, ảnh, mô tả
│       │   │   ├── portal_sku_toggle_service.rs # Admin bật/tắt trạng thái mở bán SKU
│       │   │   ├── pos_catalog_service.rs     # Đọc menu POS kèm tồn chi nhánh & tạo nhanh SKU
│       │   │   ├── stock_service.rs           # Lập phiếu nhập kho & kiểm kê điều chỉnh tồn kho
│       │   │   ├── supplier_service.rs        # Quản lý danh sách nhà cung cấp
│       │   │   └── dtos/
│       │   │       ├── mod.rs
│       │   │       ├── inventory_dto.rs       # CreateStockInRequest, AdjustInventoryRequest
│       │   │       ├── sku_dto.rs             # CatalogQuery, CreateSkuRequest, UpsertPortalSkuRequest
│       │   │       └── supplier_dto.rs        # CreateSupplierRequest
│       │   ├── loyalty_service/
│       │   │   ├── mod.rs
│       │   │   ├── ledger_mutation_service.rs # Core append_ledger_and_update_member & cộng/trừ điểm thủ công
│       │   │   ├── ledger_query_service.rs    # Đọc sổ điểm App/Portal & đối soát số dư toàn hệ thống
│       │   │   ├── loyalty_rule_service.rs    # Đọc/cập nhật rule tích điểm có version & mô phỏng tính điểm
│       │   │   └── dtos/
│       │   │       ├── mod.rs
│       │   │       ├── ledger_dto.rs          # LedgerAppendInput, LedgerAppendResult, ManualAdjustRequest...
│       │   │       └── loyalty_rule_dto.rs    # UpdateRuleRequest, SimulateRuleRequest
│       │   ├── member_service/
│       │   │   ├── mod.rs
│       │   │   ├── app_consent_service.rs     # Consent PDPA nhận Welcome Bonus & cấp JWT hội viên
│       │   │   ├── app_member_service.rs      # Trang chủ App hội viên & mã QR thẻ thành viên
│       │   │   ├── member_merge_service.rs    # Gộp 2 hồ sơ hội viên trùng (chuyển điểm + audit)
│       │   │   ├── member_onboarding_service.rs # Tạo hội viên dùng chung (App/POS/Portal) + thưởng chào mừng
│       │   │   ├── member_segment_service.rs  # Thưởng điểm hàng loạt theo phân khúc hội viên
│       │   │   ├── portal_member_service.rs   # Danh sách, chi tiết & cập nhật hội viên từ Portal
│       │   │   ├── pos_member_service.rs      # Tra cứu khách tại quầy & đổi quà hộ (Cashier Copilot)
│       │   │   └── dtos/
│       │   │       ├── mod.rs
│       │   │       └── member_dto.rs          # ConsentRequest, CreateMemberRequest, MergeMembersRequest...
│       │   ├── mission_service/
│       │   │   ├── mod.rs
│       │   │   ├── checkin_service.rs         # Điểm danh hàng ngày UTC+7 & thưởng chuỗi 7 ngày
│       │   │   ├── mission_claim_service.rs   # Nhận thưởng nhiệm vụ đã đạt điều kiện
│       │   │   ├── mission_list_service.rs    # Tính tiến độ & liệt kê nhiệm vụ cho khách hàng
│       │   │   ├── portal_mission_service.rs  # Admin CRUD & bật/tắt nhiệm vụ gamification
│       │   │   ├── referral_service.rs        # Áp mã giới thiệu thưởng cả 2 bên (chống tự giới thiệu)
│       │   │   └── dtos/
│       │   │       ├── mod.rs
│       │   │       └── mission_dto.rs         # ApplyReferralRequest, UpsertMissionRequest
│       │   ├── open_api_service/
│       │   │   ├── mod.rs
│       │   │   ├── open_member_reward_service.rs # Open API v1: đồng bộ hội viên, tra số dư, quà & đổi quà
│       │   │   ├── open_refund_service.rs        # Open API v1: hoàn đơn & thu hồi điểm có Idempotency-Key
│       │   │   ├── open_transaction_service.rs   # Open API v1: tích điểm POS ngoài có Idempotency-Key
│       │   │   └── dtos/
│       │   │       ├── mod.rs
│       │   │       └── open_api_dto.rs        # OpenCreateMemberRequest, OpenTransactionRequest...
│       │   ├── pos_bill_service/
│       │   │   ├── mod.rs
│       │   │   ├── bill_checkout_service.rs   # Thanh toán đơn POS, xuất hóa đơn 80mm & Claim QR 48h
│       │   │   ├── bill_checkout_tx.rs        # Trừ tồn kho từng dòng món & hạch toán điểm trong tx
│       │   │   ├── bill_claim_service.rs      # Quét/nhập mã Claim QR 48h nhận điểm cho khách vãng lai
│       │   │   ├── bill_preview_service.rs    # Ước tính điểm thưởng giỏ hàng trước khi thu tiền
│       │   │   ├── bill_query_service.rs      # Danh sách hóa đơn POS kèm dòng món
│       │   │   ├── bill_refund_service.rs     # Hoàn trả hóa đơn, hoàn tồn kho & thu hồi điểm
│       │   │   └── dtos/
│       │   │       ├── mod.rs
│       │   │       └── pos_bill_dto.rs        # BillItemInput, CreateBillRequest, RefundBillRequest...
│       │   ├── reward_service/
│       │   │   ├── mod.rs
│       │   │   ├── redemption_confirm_service.rs # Thu ngân xác nhận giao quà 1 lần (chống dùng lại)
│       │   │   ├── redemption_expiry_service.rs  # Worker 30s tự động hết hạn giữ chỗ quá 15 phút
│       │   │   ├── redemption_reserve_service.rs # Khách đổi quà giữ chỗ 15 phút, xem ví & hủy hoàn điểm
│       │   │   ├── reward_catalog_service.rs     # Danh mục quà App & Admin CRUD kho quà
│       │   │   └── dtos/
│       │   │       ├── mod.rs
│       │   │       ├── redemption_dto.rs      # ReserveRedemptionRequest, ConfirmRedemptionRequest...
│       │   │       └── reward_dto.rs          # AppRewardsQuery, UpsertRewardRequest
│       │   ├── shift_service/
│       │   │   ├── mod.rs
│       │   │   ├── shift_query_service.rs     # Xem ca hiện tại (doanh thu live) & lịch sử ca bán hàng
│       │   │   ├── shift_service.rs           # Mở ca & đóng ca đối soát tiền mặt (audit + SSE)
│       │   │   └── dtos/
│       │   │       ├── mod.rs
│       │   │       └── shift_dto.rs           # ShiftStoreQuery, OpenShiftRequest, CloseShiftRequest
│       │   ├── staff_service/
│       │   │   ├── mod.rs
│       │   │   ├── staff_service.rs           # Admin CRUD & khóa/mở tài khoản nhân sự
│       │   │   └── dtos/
│       │   │       ├── mod.rs
│       │   │       └── staff_dto.rs           # UpsertStaffRequest
│       │   └── tenant_service/
│       │       ├── mod.rs
│       │       ├── store_service.rs           # Quản lý chi nhánh cửa hàng của Tenant
│       │       ├── whitelabel_service.rs      # Cập nhật nhận diện thương hiệu (màu, logo, khẩu hiệu)
│       │       ├── workspace_service.rs       # Health check, bootstrap workspace, tạo Tenant mới, reset demo
│       │       └── dtos/
│       │           ├── mod.rs
│       │           ├── store_dto.rs           # CreateStoreRequest, UpdateStoreRequest
│       │           └── tenant_dto.rs          # CreateTenantRequest, UpdateWhitelabelRequest, EventsStreamQuery
│       │
│       ├── controllers/                       # Layer 7: Thin HTTP Handlers (19 files + mod.rs)
│       │   ├── mod.rs
│       │   ├── app_member_controller.rs
│       │   ├── audit_log_controller.rs
│       │   ├── auth_controller.rs
│       │   ├── campaign_controller.rs
│       │   ├── dashboard_controller.rs
│       │   ├── inventory_controller.rs
│       │   ├── ledger_controller.rs
│       │   ├── loyalty_rule_controller.rs
│       │   ├── mission_controller.rs
│       │   ├── open_api_controller.rs
│       │   ├── portal_member_controller.rs
│       │   ├── pos_bill_controller.rs
│       │   ├── redemption_controller.rs
│       │   ├── reward_controller.rs
│       │   ├── shift_controller.rs
│       │   ├── sku_controller.rs
│       │   ├── staff_controller.rs
│       │   ├── store_controller.rs
│       │   ├── supplier_controller.rs
│       │   └── tenant_controller.rs
│       │
│       ├── router/                            # Layer 8: Route Wiring (11 route modules + mod.rs -> 95 endpoints)
│       │   ├── mod.rs
│       │   ├── auth_routes.rs
│       │   ├── campaign_routes.rs
│       │   ├── inventory_routes.rs
│       │   ├── loyalty_routes.rs
│       │   ├── member_routes.rs
│       │   ├── mission_routes.rs
│       │   ├── open_api_routes.rs
│       │   ├── pos_bill_routes.rs
│       │   ├── reward_routes.rs
│       │   ├── shift_staff_routes.rs
│       │   └── tenant_routes.rs
│       │
│       └── seed/                              # Layer 9: Demo Seeders (5 files + mod.rs)
│           ├── mod.rs
│           ├── runner.rs
│           ├── specs_coffee.rs
│           ├── specs_garden.rs
│           ├── specs_green_mart.rs
│           └── types.rs
│
└── frontend/                                  # Vue 3.5 Pure JS ESM + Vite 6 + zmp-sdk + Nginx
    ├── .dockerignore
    ├── .env                                   # (Cục bộ Web)
    ├── .env.example
    ├── .env.zalo                              # (Cục bộ Zalo Mini App)
    ├── .env.zalo.example
    ├── .prettierrc.json
    ├── Dockerfile
    ├── app-config.json                        # Manifest Zalo Mini App (tự sync khi build:zalo)
    ├── eslint.config.js
    ├── index.html
    ├── jsconfig.json
    ├── nginx.conf
    ├── package.json
    ├── pnpm-lock.yaml
    ├── pnpm-workspace.yaml
    ├── vite.config.js
    ├── vitest.config.js
    ├── zmp-cli.json                           # Cấu hình deploy Zalo Mini App ID 354838590194035512
    ├── public/
    │   └── images/products/                   # 8 ảnh sản phẩm studio JPEG (34–53 KB)
    │       ├── cf-arabica.jpg
    │       ├── cf-beans.jpg
    │       ├── cf-coldbrew.jpg
    │       ├── cf-croissant.jpg
    │       ├── cf-matcha.jpg
    │       ├── cf-peachtea.jpg
    │       ├── gd-plant.jpg
    │       └── gm-organic.jpg
    ├── tests/                                 # 9 Vitest suites (45 tests)
    │   ├── designSystem.test.js
    │   ├── ecosystemExpansion.test.js
    │   ├── format.test.js
    │   ├── fullI18nCoverage.test.js
    │   ├── httpClient.test.js
    │   ├── notificationI18n.test.js
    │   ├── roleFeatures.test.js
    │   ├── whitelabel.test.js
    │   └── zaloBridge.test.js
    └── src/                                   # 55 .vue files + JS modules + CSS tokens
        ├── App.vue
        ├── main.js
        ├── api/
        │   ├── http.client.js
        │   └── index.js
        ├── components/
        │   ├── base/                          # 10 Base components
        │   │   ├── AsyncStateBlock.vue
        │   │   ├── BaseBadge.vue
        │   │   ├── BaseBottomSheet.vue
        │   │   ├── BaseModal.vue
        │   │   ├── BasePagination.vue
        │   │   ├── BaseQrView.vue
        │   │   ├── BaseSkeleton.vue
        │   │   ├── BaseToastStack.vue
        │   │   ├── PageHeader.vue
        │   │   └── PrimeraBrandMark.vue
        │   ├── ui/                            # 7 Foxgo UI primitives + FoxgoUiPlugin
        │   │   ├── CCard.vue
        │   │   ├── VButton.vue
        │   │   ├── VInput.vue
        │   │   ├── VLanguage.vue
        │   │   ├── VSelect.vue
        │   │   ├── VStatus.vue
        │   │   ├── VTextarea.vue
        │   │   └── index.js
        │   ├── layout/                        # 4 Unified SaaS Layout components
        │   │   ├── AppHeader.vue
        │   │   ├── AppSidebar.vue
        │   │   ├── AppTagsView.vue
        │   │   └── WorkspaceLayout.vue
        │   ├── workspace/                     # 4 Workspace / Demo / Zalo components
        │   │   ├── NewTenantModal.vue
        │   │   ├── SplitViewContainer.vue
        │   │   ├── UnifiedWorkspaceBar.vue
        │   │   └── ZaloConnectModal.vue
        │   ├── notification/                  # 2 Notification UI components
        │   │   ├── NotificationBellPanel.vue
        │   │   └── NotificationCenterModal.vue
        │   ├── pos/                           # 1 POS Receipt component
        │   │   └── PosReceiptModal.vue
        │   └── shared/                        # 3 Shared Domain components
        │       ├── DigitalMemberCard.vue
        │       ├── LedgerTable.vue
        │       └── VoucherTicketCard.vue
        ├── composables/
        │   ├── useCountUp.js
        │   ├── useFormat.js
        │   ├── useQrCode.js
        │   ├── useRealtimeSync.js
        │   └── useWhiteLabel.js
        ├── constants/
        │   └── index.js
        ├── i18n/
        │   ├── index.js
        │   └── locales/
        │       ├── en.js
        │       └── vi.js
        ├── router/
        │   └── index.js
        ├── services/
        │   └── zalo.bridge.js
        ├── stores/
        │   ├── notification.store.js
        │   ├── platform.store.js
        │   ├── toast.store.js
        │   └── workspace.store.js
        ├── styles/
        │   ├── components.css
        │   ├── main.css
        │   ├── themeTokens.js
        │   └── tokens.css
        ├── utils/
        │   ├── exportCsv.js
        │   └── productMedia.js
        └── views/
            ├── auth/
            │   └── ZaloCallbackView.vue
            ├── customer-app/                  # 8 Customer Mini App views
            │   ├── CustomerAppShell.vue
            │   ├── HistoryTierTab.vue
            │   ├── HomeTab.vue
            │   ├── MemberQrSheet.vue
            │   ├── MissionsTab.vue
            │   ├── OnboardingConsentView.vue
            │   ├── RewardsTab.vue
            │   └── WalletTab.vue
            ├── merchant-portal/               # 8 Admin Portal views
            │   ├── MerchantPortalShell.vue
            │   ├── PortalApiAuditView.vue
            │   ├── PortalCatalogInventoryView.vue
            │   ├── PortalMembersView.vue
            │   ├── PortalOverviewView.vue
            │   ├── PortalPointsRulesView.vue
            │   ├── PortalRewardsCampaignsView.vue
            │   └── PortalWhiteLabelView.vue
            └── mini-pos/                      # 6 Staff Mini POS views
                ├── MiniPosShell.vue
                ├── PosBillsRefundView.vue
                ├── PosCheckoutView.vue
                ├── PosInventoryView.vue
                ├── PosRedeemVerifyView.vue
                └── PosShiftsView.vue
```

---

## 3. Đặc tả Chi tiết 14 Service Folders & 19 DTO Files (`backend/src/services/`) `[VERIFIED]`

Bảng dưới đây liệt kê đầy đủ từng folder Service, từng file `.rs` xử lý nghiệp vụ bên trong, từng file DTO đi kèm trong `dtos/`, và các Controller / Repository liên kết trực tiếp — giúp nắm trọn kiến trúc Backend chỉ qua một bảng:

| # | Folder Service (`src/services/...`) | Các file Service & Hàm Public chính | Folder `dtos/` & Struct DTO bên trong | Controller & Repository liên kết |
| :---: | :--- | :--- | :--- | :--- |
| 1 | **`audit_log_service/`** | • `audit_log_service.rs`: `get_portal_audit_logs` | • `dtos/audit_log_dto.rs`: `AuditLogQuery` | `audit_log_controller` → `audit_log_repository` |
| 2 | **`auth_service/`** | • `demo_auth_service.rs`: `demo_switch_context`, `get_auth_me`<br>• `zalo_oauth_service.rs`: `exchange_zalo_auth`<br>• `zalo_pkce_service.rs`: `get_zalo_status`, `get_zalo_login_url`<br>• `zalo_sandbox_service.rs`: `zalo_sandbox_login`, `set_zalo_domain_verifier`, `get_zalo_domain_verifier_html` | • `dtos/auth_dto.rs`: `DemoSwitchRequest`, `ZaloLoginUrlQuery`, `ZaloExchangeRequest`, `ZaloSandboxRequest`, `ZaloDomainVerifierRequest` | `auth_controller` → `zalo_auth_repository`, `tenant_repository`, `member_repository`, `staff_user_repository` |
| 3 | **`campaign_service/`** | • `campaign_service.rs`: `list_portal_campaigns`, `create_portal_campaign`, `update_portal_campaign`, `toggle_portal_campaign` | • `dtos/campaign_dto.rs`: `UpsertCampaignRequest` | `campaign_controller` → `campaign_repository` |
| 4 | **`dashboard_service/`** | • `dashboard_service.rs`: `get_portal_overview` | • `dtos/dashboard_dto.rs`: `PortalOverviewKpisDto`, `PortalOverviewResponseDto` | `dashboard_controller` → `dashboard_repository` |
| 5 | **`inventory_service/`** | • `portal_sku_service.rs`: `get_portal_skus`, `create_portal_sku`, `update_portal_sku`<br>• `portal_sku_toggle_service.rs`: `toggle_portal_sku`<br>• `pos_catalog_service.rs`: `get_pos_catalog`, `create_pos_sku`<br>• `stock_service.rs`: `list_stock_in_receipts`, `create_stock_in_receipt`, `adjust_portal_inventory`<br>• `supplier_service.rs`: `list_suppliers`, `create_pos_supplier`, `create_portal_supplier`, `update_portal_supplier` | • `dtos/inventory_dto.rs`: `CreateStockInRequest`, `AdjustInventoryRequest`<br>• `dtos/sku_dto.rs`: `CatalogQuery`, `CreateSkuRequest`, `UpsertPortalSkuRequest`<br>• `dtos/supplier_dto.rs`: `CreateSupplierRequest` | `inventory_controller`, `sku_controller`, `supplier_controller` → `inventory_repository`, `sku_repository`, `supplier_repository`, `store_repository` |
| 6 | **`loyalty_service/`** | • `ledger_mutation_service.rs`: `append_ledger_and_update_member`, `manual_adjust_points`<br>• `ledger_query_service.rs`: `get_app_ledger`, `get_portal_ledger`, `reconcile_portal_ledger`<br>• `loyalty_rule_service.rs`: `get_portal_rules`, `update_portal_rules`, `simulate_portal_rules` | • `dtos/ledger_dto.rs`: `LedgerAppendInput`, `LedgerAppendResult`, `AppLedgerQuery`, `PortalLedgerQuery`, `ManualAdjustRequest`<br>• `dtos/loyalty_rule_dto.rs`: `UpdateRuleRequest`, `SimulateRuleRequest` | `ledger_controller`, `loyalty_rule_controller` → `point_ledger_repository`, `loyalty_rule_repository`, `member_repository`, `campaign_repository` |
| 7 | **`member_service/`** | • `app_consent_service.rs`: `submit_app_consent`<br>• `app_member_service.rs`: `get_app_home`, `get_app_qr`<br>• `member_onboarding_service.rs`: `create_member_shared`<br>• `member_merge_service.rs`: `merge_portal_members`<br>• `member_segment_service.rs`: `grant_portal_segment_bonus`<br>• `portal_member_service.rs`: `update_portal_member`, `list_portal_members`, `get_portal_member_detail`<br>• `pos_member_service.rs`: `pos_lookup_member`, `pos_assist_reserve_reward` | • `dtos/member_dto.rs`: `ConsentRequest`, `PosMemberLookupQuery`, `CreateMemberRequest`, `UpdateMemberRequest`, `SegmentBonusRequest`, `PosAssistReserveRequest`, `PortalMembersQuery`, `MergeMembersRequest` | `app_member_controller`, `portal_member_controller` → `member_repository`, `loyalty_rule_repository`, `reward_repository` (+ gọi `loyalty_service`, `reward_service`) |
| 8 | **`mission_service/`** | • `checkin_service.rs`: `check_in_daily`<br>• `mission_claim_service.rs`: `claim_app_mission`<br>• `mission_list_service.rs`: `get_app_missions`<br>• `portal_mission_service.rs`: `list_portal_missions`, `create_portal_mission`, `update_portal_mission`, `toggle_portal_mission`<br>• `referral_service.rs`: `apply_app_referral` | • `dtos/mission_dto.rs`: `ApplyReferralRequest`, `UpsertMissionRequest` | `mission_controller` → `mission_repository`, `checkin_referral_repository`, `member_repository` (+ gọi `loyalty_service`) |
| 9 | **`open_api_service/`** | • `open_member_reward_service.rs`: `open_create_member`, `open_get_balance`, `open_get_rewards`, `open_reserve_redemption`, `open_confirm_redemption`<br>• `open_transaction_service.rs`: `open_create_transaction`<br>• `open_refund_service.rs`: `open_refund_transaction` | • `dtos/open_api_dto.rs`: `OpenCreateMemberRequest`, `OpenBalanceQuery`, `OpenTransactionRequest`, `OpenRefundRequest`, `OpenReserveRequest`, `OpenConfirmRequest` | `open_api_controller` → `open_api_repository`, `member_repository`, `reward_repository` (+ gọi `loyalty_service`, `reward_service`) |
| 10 | **`pos_bill_service/`** | • `bill_checkout_service.rs`: `create_pos_bill`<br>• `bill_checkout_tx.rs`: `deduct_bill_items_in_tx`, `settle_bill_loyalty_in_tx`<br>• `bill_claim_service.rs`: `claim_bill_for_member`<br>• `bill_preview_service.rs`: `preview_bill_points`<br>• `bill_query_service.rs`: `list_pos_bills`<br>• `bill_refund_service.rs`: `refund_pos_bill` | • `dtos/pos_bill_dto.rs`: `BillItemInput`, `PreviewBillPointsRequest`, `CreateBillRequest`, `RefundBillRequest`, `AppClaimBillRequest`, `PosClaimBillRequest` | `pos_bill_controller` → `pos_bill_repository`, `inventory_repository`, `sku_repository`, `member_repository`, `loyalty_rule_repository`, `campaign_repository` |
| 11 | **`reward_service/`** | • `redemption_confirm_service.rs`: `get_pos_pending_redemptions`, `confirm_redemption_tx`, `confirm_pos_redemption`<br>• `redemption_expiry_service.rs`: `expire_overdue_redemptions`<br>• `redemption_reserve_service.rs`: `reserve_redemption_tx`, `reserve_app_redemption`, `get_app_wallet`, `cancel_app_redemption`<br>• `reward_catalog_service.rs`: `get_app_rewards`, `list_portal_rewards`, `create_portal_reward`, `update_portal_reward`, `delete_portal_reward` | • `dtos/redemption_dto.rs`: `ReserveRedemptionRequest`, `ReservedRedemptionOutput`, `ConfirmRedemptionRequest`, `ConfirmedRedemptionOutput`<br>• `dtos/reward_dto.rs`: `AppRewardsQuery`, `UpsertRewardRequest` | `reward_controller`, `redemption_controller`, `main.rs` (30s worker) → `reward_repository`, `redemption_repository`, `member_repository` |
| 12 | **`shift_service/`** | • `shift_query_service.rs`: `get_current_pos_shift`, `list_pos_shifts`<br>• `shift_service.rs`: `open_pos_shift`, `close_pos_shift` | • `dtos/shift_dto.rs`: `ShiftStoreQuery`, `OpenShiftRequest`, `CloseShiftRequest` | `shift_controller` → `pos_shift_repository`, `store_repository` |
| 13 | **`staff_service/`** | • `staff_service.rs`: `list_portal_staff`, `create_portal_staff`, `update_portal_staff`, `toggle_portal_staff` | • `dtos/staff_dto.rs`: `UpsertStaffRequest` | `staff_controller` → `staff_user_repository`, `store_repository` |
| 14 | **`tenant_service/`** | • `store_service.rs`: `create_portal_store`, `list_portal_stores`, `update_portal_store`<br>• `whitelabel_service.rs`: `update_portal_whitelabel`<br>• `workspace_service.rs`: `health_check`, `workspace_bootstrap`, `create_tenant`, `reset_demo` | • `dtos/store_dto.rs`: `CreateStoreRequest`, `UpdateStoreRequest`<br>• `dtos/tenant_dto.rs`: `CreateTenantRequest`, `UpdateWhitelabelRequest`, `EventsStreamQuery` | `tenant_controller`, `store_controller` → `tenant_repository`, `store_repository`, `seed_repository` |

---

## 4. Đặc tả Chi tiết 22 Repository Folders (`BaseRepository<E>` + 21 Domain Repos) `[VERIFIED]`

Tất cả 22 repository đều tổ chức theo chuẩn 1 folder/repository (`mod.rs` re-export toàn bộ hàm của file con) và sử dụng **SeaORM 1.1** (`C: ConnectionTrait`). **Cấm tuyệt đối `sqlx::query*` trên toàn `backend/src/`** và **cấm `use axum::` trong tầng data/model**.

| # | Folder Repository (`src/repositories/...`) | Các file `.rs` bên trong | Số hàm `pub` | Bảng PostgreSQL chính | Khóa dòng `FOR UPDATE` |
| :---: | :--- | :--- | :---: | :--- | :---: |
| 0 | **`base_repository/`** | `base_repository.rs` | 11 | Generic cho 21 Entities (`BaseRepository<E: EntityTrait>`, `TenantScopedEntity`, `PaginatedItems`, `ilike_any`) | **Có** (`lock_by_id_scoped`) |
| 1 | `audit_log_repository/` | `audit_log_repository.rs` | 2 | `audit_logs` | Không |
| 2 | `campaign_repository/` | `campaign_repository.rs` | 4 | `campaigns` | Không |
| 3 | `checkin_referral_repository/` | `checkin_referral_repository.rs` | 9 | `member_checkins`, `members` | **Có** |
| 4 | `dashboard_repository/` | `dashboard_repository.rs` | 8 | `members`, `pos_bills`, `point_ledger_entries`, `rewards`, `store_inventories`, `stores`, `pos_shifts` | Không |
| 5 | `inventory_repository/` | `inventory_repository.rs` | 6 | `store_inventories`, `stock_in_receipts`, `skus` | **Có** |
| 6 | `loyalty_rule_repository/` | `loyalty_rule_repository.rs` | 5 | `loyalty_rules`, `campaigns` | Không |
| 7 | `member_repository/` | `member_overview_repo.rs`, `member_read_repo.rs`, `member_write_repo.rs` | 24 | `members`, `point_ledger_entries`, `pos_bills`, `redemptions` | **Có** |
| 8 | `mission_repository/` | `mission_read_repo.rs`, `mission_write_repo.rs` | 14 | `loyalty_missions`, `member_mission_claims` | Không |
| 9 | `open_api_repository/` | `open_api_repository.rs` | 6 | `idempotency_records`, `members`, `rewards` | **Có** |
| 10 | `point_ledger_repository/` | `ledger_read_repo.rs`, `ledger_write_repo.rs` | 8 | `point_ledger_entries` (append-only), `members` | **Có** |
| 11 | `pos_bill_repository/` | `bill_read_claim_repo.rs`, `bill_write_repo.rs` | 21 | `pos_bills`, `pos_bill_items`, `store_inventories` | **Có** |
| 12 | `pos_shift_repository/` | `pos_shift_repository.rs` | 8 | `pos_shifts`, `pos_bills` | **Có** |
| 13 | `redemption_repository/` | `redemption_read_repo.rs`, `redemption_write_repo.rs` | 10 | `redemptions`, `rewards`, `members` | **Có** (`SKIP LOCKED`) |
| 14 | `reward_repository/` | `reward_read_repo.rs`, `reward_write_repo.rs` | 11 | `rewards`, `members` | **Có** |
| 15 | `seed_repository/` | `seed_catalog_repo.rs`, `seed_member_repo.rs`, `seed_tenant_repo.rs` | 13 | Toàn bộ 21 bảng khi seed/reset demo | Không |
| 16 | `sku_repository/` | `sku_read_repo.rs`, `sku_write_repo.rs` | 8 | `skus`, `store_inventories`, `stores` | **Có** |
| 17 | `staff_user_repository/` | `staff_user_repository.rs` | 5 | `staff_users`, `stores` | Không |
| 18 | `store_repository/` | `store_repository.rs` | 10 | `stores`, `store_inventories` | **Có** |
| 19 | `supplier_repository/` | `supplier_repository.rs` | 3 | `suppliers` | Không |
| 20 | `tenant_repository/` | `tenant_provisioning_repo.rs`, `tenant_queries.rs` | 11 | `tenants`, `stores`, `loyalty_rules`, `loyalty_missions` | Không |
| 21 | `zalo_auth_repository/` | `zalo_auth_repository.rs` | 10 | `members`, `tenants`, `stores` | Không |

---

## 5. Đặc tả Các Tầng Nền tảng Backend & Toàn bộ Frontend `[VERIFIED]`

### 5.1 Các Tầng Backend còn lại & Hạ tầng Gốc
| Đường dẫn | Chức năng & Trách nhiệm | Input / Output | Phụ thuộc | Quy tắc đặt tên |
| :--- | :--- | :--- | :--- | :--- |
| `docker-compose.yml` | Điều phối 4 service (`postgres`, `backend`, `frontend`, `tunnel`) và 4 named volumes. | Input: `backend/.env`; Output: stack cục bộ cổng `5432`, `8080`, `5173`. | `backend/Dockerfile`, `frontend/Dockerfile` | Standard Docker Compose YAML |
| `backend/migrations/*.sql` | Định nghĩa 21 bảng sống, index, trigger bất biến sổ cái, backfill mô tả & ảnh SKU. | Input: PostgreSQL 16; Output: schema + trigger sẵn sàng. | `sqlx::migrate!("./migrations")` | `YYYYMMDDNNNN_<snake_case>.sql` |
| `backend/src/main.rs` | Bootstrap pool, migrate, seed, spawn worker 30s hết hạn redemption, khởi chạy Axum với graceful shutdown. | Input: ENV; Output: HTTP server `:8080`. | `config`, `state`, `router`, `seed`, `reward_service` | Rust binary entry |
| `backend/src/config.rs` | Đọc và kiểm tra biến môi trường (`AppConfig::from_env`, `validate`). | Input: `.env` / OS env; Output: `Result<AppConfig, String>`. | `dotenvy` | `snake_case.rs` |
| `backend/src/state.rs` | Định nghĩa `AppState` (pool, config, `RealtimeHub`, `reqwest::Client`, `zalo_pkce_store`, `zalo_domain_verifier`). | Input: `PgPool`, `AppConfig`; Output: `AppState` (Clone). | `common::realtime`, `config` | `snake_case.rs` |
| `backend/src/constants/*` | Tập trung hằng số domain/HTTP/SQLSTATE (`23505`, `23514`, `23503`). | Output: `&'static str`, `i64`. | Không phụ thuộc tầng trên | `<domain>.rs` |
| `backend/src/common/*` | Xử lý lỗi, phản hồi JSON chuẩn, JWT HS256, Extractors (`AuthContext`, `OpenApiTenant`), `RealtimeHub`, `i18n`, `time` UTC+7, `audit`, `request_id`, `ValidateRequest`. | Input: HTTP Parts / HeaderMap; Output: `AuthContext`, `ApiResponse`, `AppError`. | `constants`, `repositories::tenant_repository` (riêng `middleware.rs`) | `<concern>.rs` |
| `backend/src/domain/*` | Thuật toán tính điểm, xét hạng thẻ, cộng/trừ & đối soát sổ cái, kiểm tra chuyển trạng thái đổi quà (kèm 11 unit tests). | Input: số tiền, hạng, rule, ledger rows; Output: `PointsCalculation`, `TierProgress`, `BalanceSnapshot`, `MemberReconcileResult`. | Chỉ phụ thuộc `common::error`, `rust_decimal`, `chrono` | `<entity>.rs` |
| `backend/src/models/*` | **21 SeaORM Entities** trong `models/entities/` (`DeriveEntityModel`, `Relation`, `ActiveModel`) + **17 View Model files** (`sea_orm::FromQueryResult`, `Serialize`, `From<EntityModel>`). | Input: SeaORM rows/queries; Output: strongly-typed Rust structs. | `sea_orm`, `serde`, `uuid`, `chrono` | `entities/<entity>.rs`, `<domain>.rs` |
| `backend/src/controllers/*` | 19 thin HTTP handler ánh xạ request sang service, kiểm tra role, validate DTO từ `services::<module>_service::dtos::*`. | Input: Axum extractors; Output: `Result<impl IntoResponse, AppError>`. | `services` (kèm `dtos`), `common::{middleware, response, validation}` | `<entity>_controller.rs` |
| `backend/src/router/*` | 11 module route khai báo 95 HTTP endpoints, CORS, `request_id_middleware`, `TraceLayer`. | Input: `AppState`; Output: `axum::Router`. | `controllers`, `common::request_id` | `<module>_routes.rs` |
| `backend/src/seed/*` | Seed 3 tenant demo (`COFFEE`, `GREEN_MART`, `GARDEN`) và reset demo. | Input: `&PgPool`; Output: DB demo đầy đủ. | `repositories::seed_repository`, `common::auth::sha256_hex` | `runner.rs`, `specs_<brand>.rs` |

### 5.2 Thư mục Frontend (`frontend/`)
| Đường dẫn | Chức năng & Trách nhiệm | Input / Output | Phụ thuộc | Quy tắc đặt tên |
| :--- | :--- | :--- | :--- | :--- |
| `frontend/vite.config.js` | Cấu hình alias `@ -> src`, dev proxy `/api -> :8080`, và plugin `zaloMiniAppBundlePlugin` (mode `zalo` build ra `www/` + đồng bộ `app-config.json`). | Input: `mode` (`development`/`production`/`zalo`); Output: `dist/` hoặc `www/`. | `@vitejs/plugin-vue`, `app-config.json` | Vite config |
| `frontend/nginx.conf` | Phục vụ SPA fallback `try_files`, reverse proxy `/api/` tắt buffering cho SSE, rewrite `/zalo_verifier*.html`. | Input: HTTP `:80`; Output: Static files hoặc upstream `backend:8080`. | Container `backend` | Nginx config |
| `frontend/src/api/http.client.js` | Fetch wrapper tự gắn `Accept-Language`, `Authorization`, `X-Tenant-Id`, timeout `12000ms`, `AbortController`, chuẩn hóa `ApiClientError` kèm `requestId`. | Input: `(path, options)`; Output: Promise JSON `{ success, message, data, meta? }`. | `@/i18n` | `<name>.client.js` |
| `frontend/src/api/index.js` | Gom 6 namespace gọi API: `workspaceApi`, `authApi`, `appApi`, `posApi`, `portalApi`, `openApi`. | Input: params/payload; Output: Promise từ `apiRequest`. | `http.client.js`, `@/constants` | `index.js` |
| `frontend/src/stores/*.store.js` | 4 reactive store đơn thể: `workspace.store.js` (tenant/store/member/tokens/tabs/syncTick/bridge), `platform.store.js` (Customer app home & reserved badge), `notification.store.js` (feed + `BroadcastChannel` cross-tab + `nowTick`), `toast.store.js` (dedup 500ms, tối đa 4 toast). | Input: actions; Output: reactive state + computed. | `@/api`, `@/constants`, `@/i18n` | `<domain>.store.js` |
| `frontend/src/composables/use*.js` | 5 composable tái sử dụng: `useFormat` (VND/số/ngày UTC+7/countdown/idempotency), `useCountUp`, `useQrCode`, `useRealtimeSync` (SSE), `useWhiteLabel`. | Input: reactive getter/value; Output: reactive ref/computed/formatted string. | `qrcode`, `stores/*`, `styles/themeTokens.js` | `use<Name>.js` |
| `frontend/src/services/zalo.bridge.js` | Nhận diện runtime Zalo WebView, bọc `zmp-sdk/apis` (`authorize`, `getAccessToken`), Web OAuth v4 redirect, Access Token & Sandbox login. | Input: `tenantId`, options; Output: `{ mode, data }`. | `zmp-sdk/apis`, `@/api` | `<provider>.bridge.js` |
| `frontend/src/i18n/*` | Bộ i18n phản ứng (`vi` & `en`), lưu `primera_locale_v1`, hỗ trợ nội suy `{token}` và fallback an toàn. | Input: `t(key, params, fallback)`; Output: chuỗi đã dịch. | `locales/vi.js`, `locales/en.js` | `locales/<lang>.js` |
| `frontend/src/styles/*` | Single Source of Truth cho toàn bộ màu sắc, typography, spacing, shadows và CSS class toàn cục. | Output: CSS variables & global utility classes. | Import theo thứ tự `tokens.css` -> `components.css` trong `main.css` | `camelCase.js` / `kebab.css` |
| `frontend/src/utils/*` | `exportCsv.js` (escape chống Formula Injection + BOM), `productMedia.js` (8 preset ảnh studio + fallback theo tên/nhóm SKU). | Input: rows/sku; Output: CSV download / URL ảnh. | `import.meta.env.BASE_URL` | `camelCase.js` |
| `frontend/src/components/*` | 31 component tái sử dụng chia theo `base/`, `ui/`, `layout/`, `workspace/`, `notification/`, `pos/`, `shared/`. | Props -> Rendered UI + Emits. | `lucide-vue-next`, `stores`, `composables`, `i18n` | `PascalCase.vue` |
| `frontend/src/views/*` | 23 màn hình nghiệp vụ chia theo 4 vai trò/khu vực: `auth/`, `customer-app/`, `mini-pos/`, `merchant-portal/`. | Route/Shell state -> Full interactive pages. | `components/*`, `api`, `stores`, `composables` | `<Area><Feature>View.vue` / `<Name>Tab.vue` / `<Area>Shell.vue` |

---

## 6. Những File Không Được Tùy Tiện Thay Đổi (Protected Contract Files) `[VERIFIED]`

Các file dưới đây ràng buộc trực tiếp bởi automated test hoặc database trigger. Sửa sai sẽ phá vỡ kiểm thử hoặc toàn vẹn dữ liệu:

1. **`backend/migrations/202612160002_ledger_immutability.sql`** — Trigger PostgreSQL bảo vệ sổ cái điểm bất biến (`prevent_ledger_mutation`).
2. **`backend/tests/architecture_guard.rs`** — Khóa chặt 9 tầng FoxGo, 21 SeaORM Entities (`models/entities/`), `BaseRepository<E>` (`repositories/base_repository/`), quy ước 100% folder-per-service kèm `dtos/` (cấm `src/dtos/` rời), 100% folder-per-repository (`>= 22` folders), giới hạn `<= 250` dòng/file `.rs`, cấm tuyệt đối `sqlx::query` trên toàn `src/`, cấm gọi SeaORM query ngoài `repositories/`/`models/` và cấm `use axum::` trong tầng data/domain/dtos.
3. **`frontend/src/styles/tokens.css` & `frontend/src/styles/themeTokens.js`** — Hai file **duy nhất** được phép chứa mã màu hex/rgb/hsl (`designSystem.test.js`). Giữ nguyên block `html.dark` và `html.dark .iphone-screen` để pass test dù UI khóa Light Mode.
4. **`frontend/src/styles/main.css`** — Dòng `font-size: 14px;` trong `html { ... }` là ngoại lệ `px` **duy nhất** được phép trên toàn `frontend/src/`.
5. **`frontend/src/i18n/locales/vi.js` & `en.js`** — Phải giữ đồng bộ 100% key đệ quy và danh sách `{placeholder}` (`fullI18nCoverage.test.js`). Không được viết chữ tiếng Việt có dấu ngoài `vi.js` và `VLanguage.vue`.
6. **`frontend/app-config.json` & `frontend/zmp-cli.json`** — Ràng buộc App ID `354838590194035512` và title `Primera Loyalty` (`zaloBridge.test.js`).
7. **`frontend/nginx.conf`** — Phải giữ `proxy_buffering off;` và `proxy_read_timeout 3600s;` cho `/api/` nếu không SSE realtime sẽ bị nghẽn hoặc ngắt kết nối.
