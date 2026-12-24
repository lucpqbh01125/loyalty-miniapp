# 06 — Luồng Nghiệp vụ & State Machine (Business Flows)

> Tài liệu mô tả chính xác 12 luồng nghiệp vụ cốt lõi đã xác minh từ tầng `domain/`, `services/` (Rust) và `views/`, `stores/` (Vue 3) `[VERIFIED]`.

---

## 1. Khởi tạo Workspace, Chuyển Ngữ cảnh & Demo Reset `[VERIFIED]`

1. Khi mở ứng dụng web, `App.vue` gọi `bootstrapWorkspace()` -> `GET /api/v1/workspace/bootstrap`.
2. Hệ thống chọn `targetTenantId` theo thứ tự ưu tiên: `preferredTenantId` -> phiên Zalo đang lưu trong `sessionStorage` -> tenant đầu tiên (`COFFEE`).
3. `acquireRoleTokensForTenant()` gọi song song 3 lệnh `POST /api/v1/demo/switch-context` (khi `DEMO_MODE=true`) để lấy đồng thời 3 JWT độc lập cho `CUSTOMER`, `STAFF_POS`, `MERCHANT_ADMIN` — giúp người dùng chuyển qua lại giữa `/app`, `/pos`, `/portal` hoặc chạy song song trong `Split-View` mà không mất phiên của vai trò khác.
4. **Reset Demo (`POST /api/v1/demo/reset`):** Mở transaction, chạy `SET LOCAL primera.allow_demo_reset = 'true'` để vượt qua trigger `trg_prevent_ledger_mutation` một cách có kiểm soát, xóa sạch dữ liệu các tenant cũ, seed lại 3 tenant gốc (`COFFEE`, `GREEN_MART`, `GARDEN`), commit và phát SSE `demo.reset`.

---

## 2. Luồng Xác thực Zalo (4 Kênh + Domain Verifier) `[VERIFIED]`

```mermaid
flowchart TD
    Start["Người dùng bấm Đăng nhập Zalo"] --> CheckRT{"Trong Zalo WebView?<br/>(ZaloJavaScriptInterface / zmp)"}
    CheckRT -->|"Có (Native Zalo)"| SDK["zmp-sdk: authorize(scope.userInfo) -> getAccessToken()"]
    SDK --> Exchange["POST /api/v1/auth/zalo/exchange (zalo_access_token)"]
    CheckRT -->|"Không (Web Browser)"| CheckHTTP{"Origin http://localhost?"}
    CheckHTTP -->|"Có"| Hub["Mở ZaloConnectModal (Sandbox / Token Explorer / Tunnel HTTPS)"]
    CheckHTTP -->|"HTTPS Domain / Tunnel"| PKCE["GET /api/v1/auth/zalo/login-url (PKCE S256 + state 15m)"]
    PKCE --> ZaloPerm["Redirect oauth.zaloapp.com/v4/permission"]
    ZaloPerm --> Callback["/auth/zalo/callback -> POST /api/v1/auth/zalo/exchange (code + state)"]
    Exchange --> Graph["Backend gọi graph.zalo.me/v2.0/me + HMAC appsecret_proof"]
    Callback --> Graph
    Graph --> Upsert["Tìm/Tạo Member (MBR-<PREFIX>-ZXXXX) -> Cấp JWT CUSTOMER"]
    Upsert --> Consent{"consent_accepted_at IS NULL?"}
    Consent -->|"Có"| Onb["OnboardingConsentView"]
    Consent -->|"Không"| Home["CustomerAppShell HomeTab"]
```

- **Chống giả mạo Zalo Graph:** Khi `ZALO_ENABLE_APPSECRET_PROOF=true`, backend ký `HMAC-SHA256(ZALO_APP_SECRET, access_token)` gửi trong header `appsecret_proof`.
- **Xác minh Domain động:** Chủ hệ thống dán mã verifier trong `ZaloConnectModal` -> `POST /api/v1/auth/zalo/domain-verifier` -> Nginx rewrite mọi đường dẫn `/zalo_verifier*.html` về `GET /api/v1/auth/zalo/verifier-html`.

---

## 3. Luồng Onboarding, PDPA Consent & Welcome Bonus `[VERIFIED]`

1. Khách lẻ (`is_guest = true`) hoặc hội viên Zalo mới (`consent_accepted_at IS NULL`) tự động được `CustomerAppShell` chuyển sang `OnboardingConsentView.vue`.
2. Khách điền họ tên, SĐT (regex `^[0-9+\s]{8,15}$`), tick đồng ý điều khoản (`accepted: true`) và gọi `POST /api/v1/app/consent`.
3. Backend (`member_onboarding_service.rs`):
   - Kiểm tra trùng SĐT chưa gộp trong tenant; cập nhật hoặc tạo mới `members`, ghi `consent_accepted_at = NOW()`.
   - Kiểm tra chiến dịch `WELCOME_BONUS` đang bật -> nếu có và chưa từng nhận, ghi bút toán `WELCOME_BONUS` vào `point_ledger_entries` (chống trùng qua `idempotency_key`), cập nhật số dư & hạng thẻ.
   - Cấp JWT `CUSTOMER` mới gắn `member_id` thật và trả `welcome_points_awarded`.

---

## 4. Rule Engine Tính điểm Có Version & Xét Hạng Thẻ `[VERIFIED]`

Định nghĩa thuần trong `backend/src/domain/rule_engine.rs` và `backend/src/domain/tier.rs`:

1. **Công thức tính điểm (`calculate_points`):**
   - `base_points = floor(max(net_amount_vnd, 0) / max(vnd_per_point, 1))`
   - `after_tier = Decimal(base_points) * tier_multiplier(member_tier)` (mặc định: `STANDARD = 1.0`, `GOLD = 1.5`, `DIAMOND = 2.0`)
   - Chọn **1 chiến dịch `POINT_MULTIPLIER` có hệ số cao nhất** (`multiplier > 1.0`) đang hiệu lực: `after_campaign = after_tier * campaign_multiplier`
   - Làm tròn theo `rounding_mode`:
     - `FLOOR`: `RoundingStrategy::ToZero`
     - `ROUND`: `RoundingStrategy::MidpointAwayFromZero`
     - `CEIL`: `RoundingStrategy::AwayFromZero`
   - Giới hạn trần: nếu `max_points_per_bill > 0` và `final_points > cap` -> gán `final_points = cap`, `capped = true`.
   - Toàn bộ các bước trung gian được đóng gói vào `PointsCalculation` và lưu vào cột `point_ledger_entries.calculation_trace` (JSONB) cùng `rule_version` để truy vết minh bạch.
   - *Ví dụ chuẩn (đã có unit test):* Đơn `350.000 VND`, hạng `GOLD` (`×1.5`), chiến dịch `FRIDAY_X2` (`×2`), `vnd_per_point = 10.000` -> `base = 35` -> `after_tier = 52.5` -> `after_campaign = 105.0` -> `final_points = 105`.
2. **Xét hạng thẻ (`evaluate_tier`, `compute_tier_progress`):**
   - Dựa trên `lifetime_points` (ngưỡng mặc định `tier_thresholds`: `GOLD >= 1000`, `DIAMOND >= 3000`).
   - Tiến độ hiển thị trên `DigitalMemberCard`: tính `%` từ ngưỡng hiện tại tới ngưỡng kế tiếp (`0–100%`).
3. **Versioning:** Mỗi lần Admin lưu luật mới (`PUT /api/v1/portal/rules`), backend tắt bản cũ và chèn bản ghi `loyalty_rules` mới với `version = old_version + 1` — không làm sai lệch `rule_version` của các giao dịch lịch sử.

---

## 5. Luồng Thanh toán POS, Cashier Copilot & QR Tích điểm Sau 48h `[VERIFIED]`

1. **Chuẩn bị đơn tại `PosCheckoutView.vue`:**
   - Chọn món từ lưới menu có ảnh 16:10, ghi chú từng món (`Ít đá`, `50% đường`, ...), áp giảm giá thủ công (`-5%/-10%/-15%` hoặc nhập VND), hoặc **Giữ đơn tạm** vào `localStorage` (`primera_pos_parked_v1_<tenant>_<store>`).
   - Tìm/quét khách hàng (`posApi.lookupMember`) hoặc tạo nhanh khách lẻ (`posApi.createMember`).
   - **Cashier Copilot:** Khi đã gắn khách, hiển thị gợi ý số tiền cần mua thêm để lên hạng tiếp theo (`memberVndToNextTier`) và danh sách quà đủ điểm cho phép thu ngân bấm **Đổi hộ tại quầy** (`POST /api/v1/pos/members/{id}/reserve-reward`) rồi áp ngay mã voucher vào đơn.
   - Tự động gọi `POST /api/v1/pos/bills/preview-points` hiển thị số điểm dự kiến + điểm thưởng thêm theo SKU (`skus.bonus_points`).
2. **Thanh toán nguyên tử (`POST /api/v1/pos/bills` — `bill_checkout_service.rs`):**
   - Mở PostgreSQL Transaction:
     1. Khóa và trừ tồn kho chi nhánh `store_inventories` (`deduct_bill_items_in_tx`), tính `subtotal_vnd` và tổng `sku_bonus_points`.
     2. Nếu có `voucher_code`: gọi `confirm_redemption_tx` trong cùng transaction (chuyển `RESERVED -> CONFIRMED`, trừ `stock_total`, ghi `REDEEM_COMMIT`) và cộng `discount_vnd`.
     3. Tính `total_vnd = max(0, subtotal_vnd - min(subtotal_vnd, manual_discount + voucher_discount))` và `change_due_vnd = max(0, cash_received_vnd - total_vnd)`.
     4. **Nhánh A — Có `member_id`:** Tính điểm qua `calculate_points(total_vnd, ...)` + `sku_bonus_points`, ghi `EARN_BILL` vào `point_ledger_entries`, cập nhật số dư & hạng thẻ.
     5. **Nhánh B — Khách lẻ (`member_id = NULL`):** Không cộng điểm ngay; sinh mã `claim_code` duy nhất, lưu `claimable_points` và `claim_expires_at = NOW() + 48 hours`.
     6. Ghi `pos_bills`, `pos_bill_items`, cập nhật doanh số vào ca `pos_shifts` đang mở (nếu có) và `tx.commit()`.
   - Sau commit: phát SSE `inventory.updated` và `points.earned`.
3. **Tích điểm sau qua QR Hóa đơn 80mm (`PosReceiptModal.vue` -> `bill_claim_service.rs`):**
   - Hóa đơn khách lẻ in mã QR payload `PRIMERA_CLAIM|<TENANT_CODE>|<CLAIM_CODE>`.
   - Khách quét/nhập trên `HomeTab` (`POST /api/v1/app/bills/claim`) hoặc thu ngân gắn bù tại quầy (`POST /api/v1/pos/bills/claim`).
   - Backend khóa dòng hóa đơn `FOR UPDATE`, kiểm tra chưa hoàn trả (`COMPLETED`), chưa claim (`claimed_at IS NULL`), còn hạn 48h, tính lại điểm theo hạng của hội viên claim + `sku_bonus_points`, ghi bút toán `EARN_BILL` (`idempotency_key = pos_bill_claim:<bill_id>`), đánh dấu `claimed_at = NOW()`, ghi `audit_logs` và phát SSE `points.earned`.

---

## 6. Luồng Hoàn trả Hóa đơn & Bù trừ Điểm (`bill_refund_service.rs`) `[VERIFIED]`

1. Thu ngân bấm Hoàn trả trên `PosBillsRefundView.vue`, bắt buộc nhập lý do (`>= 3` ký tự) -> `POST /api/v1/pos/bills/{id}/refund`.
2. Trong transaction:
   - Chuyển `pos_bills.status = 'REFUNDED'`, ghi `refund_reason`, `refunded_at`.
   - Hoàn lại số lượng hàng vào `store_inventories` theo `pos_bill_items`.
   - Nếu hóa đơn đã tích điểm cho hội viên: gọi `compute_refund_compensation(points_earned, current_available)` trong `domain/ledger.rs`:
     - Chỉ trừ tối đa số điểm khả dụng hiện có (`deductible = min(points_earned, available_points)`) để **số dư không bao giờ âm** (`CHECK (available_points >= 0)`).
     - Phần thiếu hụt (`shortfall = points_earned - deductible`) được ghi rõ vào `calculation_trace` của bút toán `REFUND_COMPENSATE`.
   - Cộng dồn `refund_total_vnd` vào ca thu ngân đang mở, ghi `audit_logs`, commit và phát SSE `bill.refunded`.

---

## 7. Máy trạng thái Đổi quà An toàn 4 Bước (`redemption.rs` & `reward_service/`) `[VERIFIED]`

```mermaid
stateDiagram-v2
    [*] --> RESERVED : "Customer/POS Reserve (TTL 15m)\n-cost avail, +cost locked, +1 stock_reserved\nLedger: REDEEM_LOCK"
    RESERVED --> CONFIRMED : "POS Confirm (1-time code)\n-cost locked, -1 stock_reserved, -1 stock_total\nLedger: REDEEM_COMMIT + Audit"
    RESERVED --> CANCELLED : "Customer Cancel\n+cost avail, -cost locked, -1 stock_reserved\nLedger: REDEEM_RELEASE"
    RESERVED --> EXPIRED : "30s Background Worker (now > expires_at)\n+cost avail, -cost locked, -1 stock_reserved\nLedger: REDEEM_RELEASE"
    CONFIRMED --> [*]
    CANCELLED --> [*]
    EXPIRED --> [*]
```

- **Chống Race Condition & Double-Spend:** Khóa `FOR UPDATE` trên cả dòng `members`, `rewards`, và `redemptions`; kiểm tra `is_active`, `meets_min_tier(member_tier, reward.min_tier)`, `stock_total - stock_reserved > 0`, `available_points >= points_cost`.
- Mã 1 lần sinh bằng bảng chữ cái bỏ ký tự dễ nhầm (`0/O/1/I`): `RDM-XXXXXX` (`generate_one_time_code()`).
- Mọi nỗ lực xác nhận lại mã đã `CONFIRMED` / `CANCELLED` / `EXPIRED` hoặc quá hạn đều bị `validate_confirm_transition()` từ chối với `409 Conflict`.

---

## 8. Luồng Gamification: Điểm danh 7 Ngày, Nhiệm vụ & Giới thiệu Bạn bè `[VERIFIED]`

1. **Điểm danh hằng ngày (`checkin_service.rs`):**
   - Dùng ngày Việt Nam UTC+7 (`current_vn_date()`). Ràng buộc `UNIQUE(tenant_id, member_id, checkin_date)` chặn điểm danh 2 lần/ngày.
   - Nếu hôm qua có điểm danh: `streak_days = prev_streak + 1`, ngược lại reset về `1`.
   - Công thức thưởng (`checkin_points_for_streak`):
     $$\text{points} = 15 + \min(\max(\text{streak} - 1, 0), 5) \times 2 + (\text{streak} \bmod 7 = 0 \ ? \ 15 : 0)$$
     (Ngày 1: `+15`, Ngày 2: `+17`, ..., Ngày 6: `+25`, Ngày 7: `+40` gồm thưởng mốc tuần `+15`).
   - Ghi bút toán `MISSION_REWARD` (`idempotency_key = checkin:<member_id>:<YYYY-MM-DD>`).
2. **Nhiệm vụ (`mission_list_service.rs`, `mission_claim_service.rs`):**
   - Tự tính tiến độ động theo `mission_type`: `COMPLETE_PROFILE` (đủ họ tên + SĐT), `FIRST_POS_BILL` (có hóa đơn hoàn tất), `FIRST_REWARD_REDEEM` (có đổi quà), `REFER_FRIEND` (số người mời), `CUSTOM_ACTION` (nhận trực tiếp như theo dõi Zalo OA).
   - Giới hạn số lần nhận bằng `max_claims_per_member` & `UNIQUE(tenant_id, member_id, claim_key)`.
3. **Giới thiệu bạn bè (`referral_service.rs`, `constants/loyalty.rs`):**
   - Khách mới nhập mã hội viên (`member_code`) của người mời (không tự mời chính mình, mỗi khách chỉ áp 1 lần qua `members.referred_by_member_id`).
   - Cộng `+40` điểm cho người mời (tối đa `10` lượt/người mời) và `+20` điểm cho người được mời bằng bút toán `REFERRAL_BONUS`.

---

## 9. Phân tách Quyền Danh mục Hàng hóa & Kho Chi nhánh `[VERIFIED]`

- **Admin Portal (`PortalCatalogInventoryView.vue`):** Toàn quyền quản lý danh mục gốc (`skus` gồm giá bán, giá vốn, mô tả, 8 preset ảnh studio, `bonus_points`, bật/tắt bán), nhà cung cấp (`suppliers`), kiểm kê điều chỉnh số tồn (`POST /api/v1/portal/inventory/adjust` kèm lý do lưu audit log) và lập phiếu nhập kho.
- **Staff Mini POS (`PosInventoryView.vue`):** Chỉ xem tồn kho chi nhánh đang chọn, lọc hàng sắp hết (`quantity <= low_stock_threshold`), bấm **Đặt nhập nhanh (`prefillRestock`)** và lập phiếu nhập kho (`POST /api/v1/pos/inventory/stock-in`). Giao diện chủ đích không cho thu ngân tạo SKU hay NCC gốc.

---

## 10. Quản lý Ca Thu ngân (`shift_service.rs` & `PosShiftsView.vue`) `[VERIFIED]`

1. Mỗi chi nhánh chỉ có **tối đa 1 ca `OPEN`** (đảm bảo bởi partial unique index `uq_pos_shifts_one_open_per_store`).
2. Mở ca (`POST /api/v1/pos/shifts/open`): ghi nhận `cashier_name`, `opening_cash_vnd` (tiền đầu ca).
3. Trong ca: `GET /api/v1/pos/shifts/current` tổng hợp thời gian thực `cash_sales_vnd`, `qr_sales_vnd`, `refund_total_vnd`, `bills_count`, `points_issued` và tính:
   $$\text{expected\_cash\_vnd} = \text{opening\_cash\_vnd} + \text{cash\_sales\_vnd} - \text{refund\_total\_vnd}$$
4. Đóng ca (`POST /api/v1/pos/shifts/{id}/close`): thu ngân nhập tiền kiểm đếm thực tế `closing_cash_counted_vnd`, hệ thống chốt `cash_discrepancy_vnd = closing_cash_counted_vnd - expected_cash_vnd`, ghi `audit_logs` và phát SSE `shift.updated`.

---

## 11. Nghiệp vụ CRM Hội viên: Thưởng Điểm Nhóm & Gộp Hồ sơ Trùng `[VERIFIED]`

1. **Thưởng theo phân khúc (`POST /api/v1/portal/members/segment-bonus`):** Admin chọn 1 trong 5 nhóm (`VIP`, `NEAR_UPGRADE`, `NO_CONSENT`, `NO_PURCHASE`, `ALL`), nhập số điểm (`1..50.000`) và lý do (`>= 4` ký tự). Backend lặp qua từng hội viên thỏa điều kiện trong transaction, ghi bút toán `MANUAL_ADJUST` và audit log.
2. **Gộp hồ sơ trùng (`POST /api/v1/portal/members/merge`):** Chuyển toàn bộ điểm khả dụng, điểm giữ chỗ, lifetime points, tổng chi tiêu từ `source_member_id` sang `target_member_id`, đánh dấu `source.merged_into_member_id = target_id`, `is_active = false`, ghi `audit_logs` đầy đủ `before_json`/`after_json`.

---

## 12. Open API v1 Idempotency, Đối soát Sổ cái & Đồng bộ SSE `[VERIFIED]`

1. **Open API v1 chống cộng trùng (`open_transaction_service.rs`):**
   - Kiểm tra gói SaaS (`BASIC` -> `403`).
   - Băm SHA-256 JSON payload -> khóa `idempotency_records` theo `(tenant_id, Idempotency-Key)`:
     - Đã tồn tại + khớp hash -> trả lại kết quả cũ + `"idempotent_replay": true`.
     - Đã tồn tại + lệch hash -> `409 Conflict`.
     - Chưa tồn tại -> chạy `calculate_points`, ghi `point_ledger_entries` + `idempotency_records` + `audit_logs` trong cùng transaction, phát SSE `points.earned`.
2. **Đối soát Sổ cái (`GET /api/v1/portal/ledger/reconcile` — `reconcile_member_ledger`):**
   - Duyệt toàn bộ bút toán theo thứ tự thời gian từ `0/0`, cộng dồn `points_delta` và `locked_delta`, kiểm tra khớp `balance_after`/`locked_after` ở **từng dòng** và khớp số dư cuối cùng trên bảng `members`.
3. **Đồng bộ Realtime SSE + Split-View Bridge:**
   - Mọi mutation thành công phát sự kiện qua `RealtimeHub` -> `useRealtimeSync.js` nhận qua `EventSource`, hiện toast, đẩy thông báo vào `notificationStore` (broadcast sang các tab khác), gọi `fetchAppHomeData()` và tăng `workspaceStore.syncTick` khiến mọi màn hình đang mở tự động đồng bộ dữ liệu mới ngay lập tức.
