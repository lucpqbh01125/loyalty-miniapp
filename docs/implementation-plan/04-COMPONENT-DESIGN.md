# 04 — Đặc tả Thiết kế & Danh mục Toàn bộ 55 Vue Components

> **Mục tiêu:** Bóc tách đầy đủ **100% component thực tế (`55` file `.vue` + `FoxgoUiPlugin` tại `src/components/ui/index.js`)** trong `frontend/src/` `[VERIFIED]`. AI Agent tái tạo dự án **bắt buộc tái sử dụng** các component có sẵn dưới đây, tuyệt đối không tạo component trùng chức năng.

---

## 1. Kiến trúc Phân tầng Component (5 Nhóm · 55 File `.vue`) `[VERIFIED]`

```mermaid
flowchart TD
    Base["1. Base Components (13)<br/>VButton, VStatus, VTextarea, BaseBadge, BaseModal,<br/>BaseBottomSheet, BasePagination, BaseQrView, BaseSkeleton,<br/>AsyncStateBlock, PageHeader, BaseToastStack, PrimeraBrandMark"]
    Comp["2. Composite Components (4 + FoxgoUiPlugin)<br/>CCard, VInput, VSelect, VLanguage"]
    Layout["3. Layout Components (7)<br/>App, UnifiedWorkspaceBar, SplitViewContainer,<br/>WorkspaceLayout, AppSidebar, AppHeader, AppTagsView"]
    Feature["4. Feature Components (8)<br/>DigitalMemberCard, VoucherTicketCard, LedgerTable, PosReceiptModal,<br/>NotificationBellPanel, NotificationCenterModal, NewTenantModal, ZaloConnectModal"]
    Page["5. Page / View Components (23)<br/>Auth (1) · Customer App (8) · Mini POS (6) · Admin Portal (8)"]

    Page --> Feature
    Page --> Layout
    Page --> Comp
    Page --> Base
    Feature --> Comp
    Feature --> Base
    Layout --> Comp
    Layout --> Base
    Comp --> Base
```

### Quy tắc Đăng ký Toàn cục (`src/components/ui/index.js`) `[VERIFIED]`
`FoxgoUiPlugin` được cài trong `src/main.js`, đăng ký toàn cục 7 component: `VButton`, `VInput`, `VSelect`, `VStatus`, `CCard`, `VTextarea`, `VLanguage`. Các component khác được import trực tiếp bằng alias `@/components/...`.

---

## 2. Nhóm 1 — Base Components (13 Components) `[VERIFIED]`

### 2.1 `PrimeraBrandMark`
- **File path:** `frontend/src/components/base/PrimeraBrandMark.vue`
- **Responsibility:** Biểu trưng thương hiệu vector `PL` kèm ngôi sao 4 cánh trên nền cam gradient Foxgo.
- **Props:** `size: String` (default `'md'`, validator: `['sm', 'md']`).
- **Events:** Không.
- **Internal state:** Không (stateless SVG).
- **Dependencies:** CSS tokens (`--primary-500`, `--primary-700`, `--amber-150`, `--color-white`).
- **Styling & Responsive:** `.pl-mark--md` (`2.5714rem × 2.5714rem`, radius `0.7857rem`), `.pl-mark--sm` (`1.8571rem × 1.8571rem`, radius `0.5rem`), `aria-hidden="true"`.
- **Loading / Empty / Error:** Không áp dụng (tĩnh).
- **Usage example:** `<PrimeraBrandMark size="md" />` (`AppSidebar.vue`), `<PrimeraBrandMark size="sm" />` (`UnifiedWorkspaceBar.vue`).

### 2.2 `BaseBadge`
- **File path:** `frontend/src/components/base/BaseBadge.vue`
- **Responsibility:** Nhãn trạng thái nhỏ dạng bo góc nhẹ dùng trong `/app` và `ZaloConnectModal`.
- **Props:** `tone: String` (default `'neutral'`, hỗ trợ `neutral`, `success`, `warning`, `danger`, `indigo`, `primary`, `info`).
- **Events:** Không. Slots: `default`.
- **Internal state / Dependencies:** Stateless; chỉ dùng CSS tokens.
- **Styling & Responsive:** `display: inline-flex`, `white-space: nowrap`, padding `0.1429rem 0.5714rem`, font `0.8214rem`.
- **Loading / Empty / Error:** Hiển thị slot text trực tiếp.
- **Usage example:** `<BaseBadge tone="success">{{ t('app.home.campaignOpenBadge') }}</BaseBadge>` (`HomeTab.vue`).

### 2.3 `VStatus`
- **File path:** `frontend/src/components/ui/VStatus.vue`
- **Responsibility:** Pill badge trạng thái chuẩn Foxgo (hỗ trợ chấm tròn `dot`, `icon`, và ánh xạ từ bảng `config[state]`).
- **Props:** `label: String ('')`, `tone: String ('neutral' | 'orange' | 'primary' | 'success' | 'info' | 'warning' | 'danger' | 'violet')`, `state: String|Number ('')`, `config: Object (null)`, `size: String ('xs' | 'sm' | 'md', default 'sm')`, `dot: Boolean (false)`, `icon: Object|Function (null)`, `uppercase: Boolean (false)`.
- **Events:** Không. Slots: `default`.
- **Internal state:** `computed` `mapped`, `resolvedTone` (ánh xạ `primary -> orange`), `resolvedLabel`.
- **Dependencies:** `@/i18n`.
- **Styling & Responsive:** Pill `border-radius: 999rem`, `white-space: nowrap`, `flex-shrink: 0`.
- **Loading / Empty / Error:** Fallback chuỗi `String(props.state || '')`.
- **Usage example:** `<VStatus tone="orange" size="sm" dot>{{ badgeText }}</VStatus>` (`PortalOverviewView.vue`, `LedgerTable.vue`).

### 2.4 `VButton`
- **File path:** `frontend/src/components/ui/VButton.vue`
- **Responsibility:** Nút bấm 3D xúc giác chuẩn Foxgo với gờ đáy (`--btn-lip`) cân chỉnh chiều cao khít `VInput`/`VSelect` cùng hàng.
- **Props:** `label: String ('')`, `variant: String ('primary' | 'secondary' | 'tertiary' | 'select' | 'success' | 'danger' | 'info' | 'ghost', default 'primary')`, `size: String ('xs' | 'sm' | 'md' | 'lg', default 'md')`, `type: String ('button')`, `icon: Object|Function (null)`, `iconPosition: String ('left' | 'right', default 'left')`, `iconOnly: Boolean (false)`, `active: Boolean (false)`, `fluid: Boolean (false)`, `shadow: Boolean (true)`, `uppercase: Boolean (false)`, `loading: Boolean (false)`, `disabled: Boolean (false)`.
- **Events:** `click(event)` (bị chặn khi `disabled || loading`).
- **Internal state:** `computed` `iconSize` (`13/15/16/18`), `buttonClasses`.
- **Dependencies:** CSS tokens `--btn-*`.
- **Styling & Responsive:** `height: calc(var(--btn-h) - var(--btn-lip))`, `margin-bottom: var(--btn-lip)`, `--btn-h`: `2.2857rem` (`xs`), `2.5714rem` (`sm`), `2.8571rem` (`md`), `3.4286rem` (`lg`); nhấn xuống dịch `translateY(0.1429rem)`.
- **Loading / Empty / Error:** Khi `loading=true`, tự khóa nút, đặt `aria-busy="true"` và hiện spinner `.v-btn__spinner`.
- **Usage example:** `<VButton variant="primary" size="sm" uppercase :icon="Plus" :loading="submitting" :label="t('common.save')" @click="submit()" />`.

### 2.5 `VTextarea`
- **File path:** `frontend/src/components/ui/VTextarea.vue`
- **Responsibility:** Ô nhập đa dòng (`v-model`) chuẩn Foxgo hỗ trợ trạng thái `invalid` và `disabled`.
- **Props:** `modelValue: String ('')`, `rows: Number (3)`, `placeholder: String ('')`, `disabled: Boolean (false)`, `readonly: Boolean (false)`, `invalid: Boolean (false)`.
- **Events:** `update:modelValue(value)`.
- **Internal state / Dependencies:** Stateless; CSS tokens.
- **Styling & Responsive:** `width: 100%`, `min-height: 5.4286rem`, `resize: vertical`, viền focus `--primary-500` + `--shadow-focus-orange`.
- **Loading / Empty / Error:** Hiển thị `placeholder` khi rỗng, viền đỏ `.is-invalid` (`--rose-500`) khi lỗi.
- **Usage example:** `<VTextarea v-model="refundReason" :rows="3" />` (`PosBillsRefundView.vue`).

### 2.6 `BaseSkeleton`
- **File path:** `frontend/src/components/base/BaseSkeleton.vue`
- **Responsibility:** Shimmer loading placeholder mô phỏng bố cục Mobile `/app`.
- **Props:** `variant: String ('card' | 'pass' | 'tiles' | 'qr' | 'ticket' | 'list', default 'card')`, `count: Number (3)`.
- **Events / Internal state / Dependencies:** Stateless, `aria-hidden="true"`.
- **Styling & Responsive:** Linear gradient animation `sk-shimmer` `1.3s`, tự tắt khi `prefers-reduced-motion: reduce`.
- **Loading / Empty / Error:** Chính là component Loading State chuẩn cho toàn bộ tab mobile.
- **Usage example:** `<BaseSkeleton v-if="loading" variant="ticket" :count="3" />` (`RewardsTab.vue`, `WalletTab.vue`, `MissionsTab.vue`).

### 2.7 `BaseQrView`
- **File path:** `frontend/src/components/base/BaseQrView.vue`
- **Responsibility:** Render mã QR dạng DataURL kèm khung trắng và caption monospace.
- **Props:** `value: String ('')`, `size: Number (200)`, `caption: String ('')`.
- **Events:** Không.
- **Internal state:** Sử dụng `useQrCode(() => props.value, props.size)` -> `{ qrDataUrl, qrError }`.
- **Dependencies:** `@/composables/useQrCode`, `@/i18n`, thư viện `qrcode`.
- **Styling & Responsive:** Khung trắng `padding: 0.8571rem`, `border-radius: 1.1429rem`, caption dạng pill `.mono`.
- **Loading / Empty / Error:** Khi chưa sinh xong hiển thị `.qr-placeholder` (`t('common.generatingQr')`); nếu lỗi hiển thị `qrError`.
- **Usage example:** `<BaseQrView :value="claimQrPayload" :size="136" :caption="bill.claim_code" />` (`PosReceiptModal.vue`, `MemberQrSheet.vue`, `WalletTab.vue`, `ZaloConnectModal.vue`).

### 2.8 `AsyncStateBlock`
- **File path:** `frontend/src/components/base/AsyncStateBlock.vue`
- **Responsibility:** Khối trạng thái hợp nhất Loading / Error (có nút Thử lại) / Empty (có slot CTA).
- **Props:** `loading: Boolean (false)`, `error: String ('')`, `empty: Boolean (false)`, `compact: Boolean (false)`, `loadingText: String ('')`, `emptyTitle: String ('')`, `emptyDescription: String ('')`.
- **Events:** `retry()`. Slots: `default` (hiển thị trong trạng thái empty).
- **Internal state:** `computed` `resolvedLoadingText`, `resolvedEmptyTitle`.
- **Dependencies:** `lucide-vue-next` (`AlertCircle`, `Inbox`, `Loader2`, `RefreshCw`), `@/i18n`.
- **Styling & Responsive:** Flex column căn giữa; `.compact` thêm khung viền nét đứt cho mobile.
- **Loading / Empty / Error:** Ưu tiên hiển thị theo thứ tự `v-if="loading"` -> `v-else-if="error"` (`role="alert"`) -> `v-else-if="empty"`.
- **Usage example:** `<AsyncStateBlock :loading="loading" :error="loadError" :empty="items.length === 0" @retry="loadData()" />`.

### 2.9 `PageHeader`
- **File path:** `frontend/src/components/base/PageHeader.vue`
- **Responsibility:** Tiêu đề trang tiêu chuẩn cho toàn bộ màn hình `/portal` và `/pos`.
- **Props:** `title: String (required)`, `description: String ('')`.
- **Events:** Không. Slots: `badge`, `actions`.
- **Internal state / Dependencies:** Stateless.
- **Styling & Responsive:** `flex-wrap: wrap`, `justify-content: space-between`, tiêu đề `1.5rem` bold `800`.
- **Loading / Empty / Error:** Nút hành động trong slot `#actions` truyền `:loading`.
- **Usage example:** `<PageHeader :title="t('portal.overviewTitle')"><template #badge>...</template><template #actions>...</template></PageHeader>`.

### 2.10 `BaseModal`
- **File path:** `frontend/src/components/base/BaseModal.vue`
- **Responsibility:** Hộp thoại Teleport ra `<body>`, đóng bằng backdrop/Escape, tự quản lý focus.
- **Props:** `open: Boolean (false)`, `title: String ('')`, `width: String ('37.1429rem')`.
- **Events:** `close()`. Slots: `default`, `footer`.
- **Internal state:** `panelRef`, `previousFocus` (trả focus khi đóng).
- **Dependencies:** `lucide-vue-next` (`X`), `@/i18n`.
- **Styling & Responsive:** `z-index: var(--z-modal)` (`900`), `max-height: 90vh`; tại `<= 40rem` tự biến thành bottom-sheet neo đáy (`max-height: 92dvh`, bo góc trên).
- **Loading / Empty / Error:** Phụ thuộc nội dung slot.
- **Usage example:** `<BaseModal :open="showModal" :title="title" width="32.8571rem" @close="showModal = false">...</BaseModal>`.

### 2.11 `BaseBottomSheet`
- **File path:** `frontend/src/components/base/BaseBottomSheet.vue`
- **Responsibility:** Ngăn trượt từ đáy dành riêng cho khung mobile `/app` (nằm gọn bên trong `.iphone-screen`).
- **Props:** `open: Boolean (false)`, `title: String ('')`.
- **Events:** `close()`. Slots: `default`.
- **Internal state:** `sheetRef`, `previousFocus`, listener phím `Escape`.
- **Dependencies:** `lucide-vue-next` (`X`), `@/i18n`.
- **Styling & Responsive:** `position: absolute; inset: 0; z-index: var(--z-sheet)` (`260`), transition `sheet-fade` trượt `translateY(100%)`, padding đáy tôn trọng `env(safe-area-inset-bottom)`.
- **Loading / Empty / Error:** Phụ thuộc slot con.
- **Usage example:** `<BaseBottomSheet :open="open" :title="t('app.qrSheet.title')" @close="emit('close')">...</BaseBottomSheet>` (`MemberQrSheet.vue`, `RewardsTab.vue`, `WalletTab.vue`).

### 2.12 `BasePagination`
- **File path:** `frontend/src/components/base/BasePagination.vue`
- **Responsibility:** Thanh phân trang hiển thị tối đa 5 nút số trang + chỉ số `start–end / total`.
- **Props:** `page: Number (1)`, `totalItems: Number (0)`, `pageSize: Number (10)`.
- **Events:** `update:page(nextPage)`.
- **Internal state:** `computed` `totalPages`, `safePage`, `startIndex`, `endIndex`, `visiblePages`.
- **Dependencies:** `lucide-vue-next` (`ChevronLeft`, `ChevronRight`), `@/i18n`.
- **Styling & Responsive:** Ẩn hoàn toàn khi `totalItems <= 0`; dưới `32.5rem` căn giữa và wrap nút.
- **Loading / Empty / Error:** Không render khi không có item.
- **Usage example:** `<BasePagination :page="page" :total-items="filtered.length" :page-size="8" @update:page="page = $event" />`.

### 2.13 `BaseToastStack`
- **File path:** `frontend/src/components/base/BaseToastStack.vue`
- **Responsibility:** Ngăn xếp thông báo nổi góc trên-phải (tối đa 4 toast cùng lúc, tự ẩn sau `4200ms`, có pill cộng/trừ điểm).
- **Props / Events:** Không (đọc trực tiếp `toastStore`).
- **Internal state:** `nativeZalo` (`isNativeZaloMiniAppMode()`).
- **Dependencies:** `lucide-vue-next`, `@/stores/toast.store`, `@/composables/useFormat`, `@/services/zalo.bridge`, `@/i18n`.
- **Styling & Responsive:** `position: fixed; top: calc(var(--sysbar-height) + 0.8571rem); right: 1.2857rem; z-index: var(--z-toast)` (`1000`); hỗ trợ 5 tone `points`, `success`, `warning`, `error`, `info`; dưới `40rem` giãn full ngang.
- **Loading / Empty / Error:** Render rỗng khi `toastStore.items` trống.
- **Usage example:** Mount duy nhất 1 lần trong `App.vue` (`<BaseToastStack />`).

---

## 3. Nhóm 2 — Composite Components (4 Components) `[VERIFIED]`

### 3.1 `CCard`
- **File path:** `frontend/src/components/ui/CCard.vue`
- **Responsibility:** Khung card đa năng cho toàn bộ Admin Portal & Mini POS (`overflow: visible` để không cắt dropdown `VInput`/`VSelect`).
- **Props:** `title: String ('')`, `icon: Object|Function (null)`, `tone: String ('fox')`, `padding: String ('flush' | 'sm' | 'md' | 'lg', default 'md')`, `elevation: String ('flat' | 'soft' | 'tactile', default 'soft')`, `interactive: Boolean (false)`.
- **Events:** Không. Slots: `header`, `badge`, `actions`, `toolbar`, `default`, `footer`.
- **Internal state:** `computed` `hasHeader` (dựa vào `useSlots()`).
- **Dependencies:** CSS tokens & tone classes `.tone--*`.
- **Styling & Responsive:** `border-radius: 1.1429rem`, `overflow: visible`; dưới `40rem` co padding còn `1rem`.
- **Loading / Empty / Error:** Bọc `AsyncStateBlock` bên trong slot mặc định với `padding="flush"`.
- **Usage example:** `<CCard :title="title" :icon="ShieldCheck" tone="info" padding="flush"><template #toolbar>...</template>...</CCard>`.

### 3.2 `VInput`
- **File path:** `frontend/src/components/ui/VInput.vue`
- **Responsibility:** Ô nhập liệu 2-trong-1 hỗ trợ prefix icon, nút xóa `clearable`, spinner `loading`, và popover gợi ý live autocomplete sử dụng `splitHighlight` an toàn (không `v-html`).
- **Props:** `modelValue: String|Number ('')`, `type: String ('text')`, `placeholder: String ('')`, `size: String ('xs'|'sm'|'md'|'lg', default 'md')`, `prefixIcon: Object|Function (null)`, `clearable: Boolean (false)`, `mono: Boolean (false)`, `invalid: Boolean (false)`, `disabled: Boolean (false)`, `readonly: Boolean (false)`, `fluid: Boolean (true)`, `loading: Boolean (false)`, `min/max/step/maxlength`, `autocomplete: String ('off')`, `suggestions: Array (null)`, `maxSuggestions: Number (7)`, `showSuggestionsOnFocus: Boolean (false)`, `showEmptySuggestions: Boolean (false)`, `emptySuggestionText: String ('')`, `hideDropdownToggle: Boolean (false)`.
- **Events:** `update:modelValue`, `select(item)`, `clear()`, `enter(value)`, `focus(event)`, `blur(event)`. `defineExpose({ focus })`.
- **Internal state:** `rootRef`, `inputRef`, `isFocused`, `dropdownOpen`, `forcedOpen`, `highlightedIndex`.
- **Dependencies:** `lucide-vue-next` (`ChevronDown`, `X`), `@/i18n`.
- **Styling & Responsive:** Chiều cao đồng bộ `VButton`/`VSelect` (`2.2857`/`2.5714`/`2.8571`/`3.4286rem`), dropdown `z-index: var(--z-dropdown)`.
- **Loading / Empty / Error:** Hiện spinner khi `loading=true`; hiện `emptySuggestionText` khi không có gợi ý; viền đỏ `.is-invalid`.
- **Usage example:** `<VInput v-model="q" :prefix-icon="Search" clearable :suggestions="memberSuggestions" @select="onPick" />`.

### 3.3 `VSelect`
- **File path:** `frontend/src/components/ui/VSelect.vue`
- **Responsibility:** Combobox 2-trong-1 có thể gõ lọc trực tiếp (`searchable=true` mặc định), highlight khớp từ bằng `<mark>`, điều hướng bàn phím đầy đủ (`ArrowUp`/`ArrowDown`/`Enter`/`Escape`).
- **Props:** `modelValue: String|Number|Boolean ('')`, `options: Array ([])`, `optionLabel: String ('label')`, `optionValue: String ('value')`, `placeholder: String ('')`, `size: String ('xs'|'sm'|'md'|'lg', default 'md')`, `prefixIcon: Object|Function (null)`, `searchable: Boolean (true)`, `clearable: Boolean (false)`, `disabled: Boolean (false)`, `invalid: Boolean (false)`, `fluid: Boolean (true)`.
- **Events:** `update:modelValue(val)`, `change(val, opt)`.
- **Internal state:** `rootRef`, `inputRef`, `isOpen`, `isTyping`, `searchQuery`, `highlightedIndex`.
- **Dependencies:** `lucide-vue-next` (`Check`, `ChevronDown`, `X`), `@/i18n`.
- **Styling & Responsive:** `role="combobox"`, menu `max-width: min(22.8571rem, calc(100vw - 1.7143rem))`, `max-height: 17.7143rem`.
- **Loading / Empty / Error:** Hiện `t('common.noOptions')` khi lọc rỗng; `.is-invalid` khi lỗi.
- **Usage example:** `<VSelect v-model="tier" :options="TIER_OPTIONS" />`.

### 3.4 `VLanguage`
- **File path:** `frontend/src/components/ui/VLanguage.vue`
- **Responsibility:** Bộ chuyển đổi ngôn ngữ `Tiếng Việt (VI)` / `English (EN)` kèm cờ SVG nội tuyến.
- **Props / Events:** Không (đọc/ghi trực tiếp `useI18n()`).
- **Internal state:** `rootRef`, `isOpen`, `LANGUAGES` (`vi`, `en`).
- **Dependencies:** `lucide-vue-next` (`Check`, `ChevronDown`), `@/i18n`.
- **Styling & Responsive:** Dưới `45rem` chuyển nhãn sang `VI`/`EN`; dưới `30rem` ẩn mũi tên chevron.
- **Loading / Empty / Error:** Không áp dụng.
- **Usage example:** `<VLanguage />` (`AppHeader.vue`).

---

## 4. Nhóm 3 — Layout Components (7 Components) `[VERIFIED]`

### 4.1 `App`
- **File path:** `frontend/src/App.vue`
- **Responsibility:** Root component khởi động workspace (`bootstrapWorkspace`), gắn `useRealtimeSync()`, đồng bộ query URL, tự đăng nhập Zalo SDK nếu chạy trong WebView Zalo, và render `UnifiedWorkspaceBar` + (`SplitViewContainer` hoặc `<router-view>`) + các global modal/toast.
- **Props / Events:** Không.
- **Internal state:** `nativeZalo`, `VALID_PORTAL_SECTIONS`, `VALID_POS_TABS`.
- **Dependencies:** `UnifiedWorkspaceBar`, `SplitViewContainer`, `ZaloConnectModal`, `NotificationCenterModal`, `BaseToastStack`, `workspace.store`, `zalo.bridge`, `useRealtimeSync`, `vue-router`.
- **Styling & Responsive:** `.app-root` `min-height: 100vh; flex-direction: column`.
- **Loading / Empty / Error:** Khi `!workspaceStore.initialized`: hiển thị `.boot-loader-card` (loading) hoặc `.boot-error-card` với nút `retryBootstrap()` (error).
- **Usage example:** Mount tại `src/main.js`.

### 4.2 `UnifiedWorkspaceBar`
- **File path:** `frontend/src/components/workspace/UnifiedWorkspaceBar.vue`
- **Responsibility:** Thanh điều khiển đa vai trò tối màu cố định ở trên cùng: chuyển Tenant, mở `NewTenantModal`, chuyển 3 Role (kèm phím tắt `1/2/3`), trạng thái Zalo, chọn Customer Persona/Guest, bật/tắt `Split-View`, đổi `VI/EN`, và Reset Demo.
- **Props / Events:** Không.
- **Internal state:** `showNewTenantModal`.
- **Dependencies:** `PrimeraBrandMark`, `NewTenantModal`, `ROLE_TABS`, `ROLES`, `workspace.store`, `vue-router`, `@/i18n`.
- **Styling & Responsive:** `height: var(--sysbar-height)`, dưới `85rem` cuộn ngang 1 dòng và ẩn `<kbd>`, dưới `40rem` ẩn `.sys-title`.
- **Loading / Empty / Error:** Nút Reset bị `:disabled="workspaceStore.loading"`.
- **Usage example:** `<UnifiedWorkspaceBar v-if="!nativeZalo" />` (`App.vue`).

### 4.3 `SplitViewContainer`
- **File path:** `frontend/src/components/workspace/SplitViewContainer.vue`
- **Responsibility:** Chế độ chia đôi màn hình realtime: trái là `CustomerAppShell embedded`, phải là `MiniPosShell embedded`.
- **Props / Events / Internal state:** Stateless.
- **Dependencies:** `CustomerAppShell`, `MiniPosShell`, `@/i18n`.
- **Styling & Responsive:** Grid `28.8571rem minmax(0, 1fr)`; dưới `70rem` xếp 1 cột dọc.
- **Loading / Empty / Error:** Ủy quyền cho 2 shell con.
- **Usage example:** `<SplitViewContainer v-if="workspaceStore.isSplitView && route.name !== 'ZaloCallback'" />` (`App.vue`).

### 4.4 `WorkspaceLayout`
- **File path:** `frontend/src/components/layout/WorkspaceLayout.vue`
- **Responsibility:** Khung ứng dụng SaaS hợp nhất dùng chung cho cả `/portal` (`MerchantPortalShell`) và `/pos` (`MiniPosShell`), quản lý sidebar, header, TagsView và `fade-transform` transition.
- **Props:** `areaKey: String ('portal')`, `areaLabel: String (required)`, `navItems: Array ([])`, `activeKey: String (required)`, `roleName: String (required)`, `roleSubLabel: String ('')`, `roleCode: String ('AD')`, `embedded: Boolean (false)`.
- **Events:** `update:activeKey(key)`. Slots: `context`, `default`.
- **Internal state:** `embeddedCollapsed` (default `true`), `computed` `isCollapsed`, `defaultKey`, `visitedKeys`, `currentTitle`.
- **Dependencies:** `AppSidebar`, `AppHeader`, `AppTagsView`, `workspace.store`.
- **Styling & Responsive:** `.ws-shell` flex layout, dưới `60rem` giảm padding main còn `--space-3`.
- **Loading / Empty / Error:** Ủy quyền cho từng page view trong slot mặc định.
- **Usage example:** `<WorkspaceLayout area-key="portal" :nav-items="navItems" :active-key="section" @update:active-key="...">...</WorkspaceLayout>`.

### 4.5 `AppSidebar`
- **File path:** `frontend/src/components/layout/AppSidebar.vue`
- **Responsibility:** Thanh điều hướng trái phân nhóm (`group`), hỗ trợ thu gọn icon-only và trượt off-canvas drawer trên mobile.
- **Props:** `areaLabel: String (required)`, `navItems: Array ([])`, `activeKey: String (required)`, `collapsed: Boolean (false)`, `mobileOpen: Boolean (false)`, `embedded: Boolean (false)`.
- **Events:** `select(key)`, `toggle-collapse()`, `close-mobile()`.
- **Internal state:** `computed` `groupedNav` (gom theo `item.group`).
- **Dependencies:** `PrimeraBrandMark`, `lucide-vue-next`, `@/i18n`.
- **Styling & Responsive:** Rộng `17.7143rem` / thu gọn `4.8571rem`; dưới `60rem` (và `42.5rem` khi embedded) chuyển thành drawer `position: fixed; z-index: 200` + backdrop.
- **Loading / Empty / Error:** Render rỗng nếu `navItems` trống.
- **Usage example:** Mounted trong `WorkspaceLayout.vue`.

### 4.6 `AppHeader`
- **File path:** `frontend/src/components/layout/AppHeader.vue`
- **Responsibility:** Thanh tiêu đề trên cùng của `WorkspaceLayout`: nút mở drawer/thu gọn sidebar, breadcrumb, slot `#context`, chuông thông báo `NotificationBellPanel` có hoạt ảnh rung, `VLanguage`, và dropdown chuyển nhanh vai trò/Split-View/Zalo/Reset.
- **Props:** `areaLabel: String (required)`, `currentTitle: String (required)`, `roleName: String (required)`, `roleSubLabel: String ('')`, `roleCode: String ('AD')`, `collapsed: Boolean (false)`, `embedded: Boolean (false)`.
- **Events:** `open-mobile-menu()`, `toggle-collapse()`, `select-home()`. Slots: `context`.
- **Internal state:** `notifOpen`, `userMenuOpen`, `headerRightRef`, `isRinging` (watch `notificationStore.bellPulse`).
- **Dependencies:** `NotificationBellPanel`, `VLanguage`, `notification.store`, `workspace.store`, `vue-router`, `@/i18n`.
- **Styling & Responsive:** Sticky `height: 4.1429rem`, thu gọn dần theo breakpoints `60rem`, `42.5rem`, `30rem`.
- **Loading / Empty / Error:** Badge số thông báo chưa đọc tự giới hạn `99+`.
- **Usage example:** Mounted trong `WorkspaceLayout.vue`.

### 4.7 `AppTagsView`
- **File path:** `frontend/src/components/layout/AppTagsView.vue`
- **Responsibility:** Thanh tab các màn hình đã mở (giống Foxgo/Element Admin) cho phép chuyển nhanh, đóng từng tab (trừ `affixKey`) hoặc đóng tất cả tab khác.
- **Props:** `navItems: Array ([])`, `visitedKeys: Array ([])`, `activeKey: String (required)`, `affixKey: String ('')`.
- **Events:** `select(key)`, `close(key)`, `close-others()`.
- **Internal state:** `computed` `tabs`.
- **Dependencies:** `lucide-vue-next` (`X`), `@/i18n`.
- **Styling & Responsive:** Cao `2.7143rem`, cuộn ngang ẩn scrollbar `.tags-scroll`.
- **Loading / Empty / Error:** Luôn giữ tối thiểu `affixKey` hoặc `activeKey`.
- **Usage example:** `<AppTagsView v-if="!embedded" ... />` (`WorkspaceLayout.vue`).

---

## 5. Nhóm 4 — Feature Components (8 Components) `[VERIFIED]`

### 5.1 `DigitalMemberCard`
- **File path:** `frontend/src/components/shared/DigitalMemberCard.vue`
- **Responsibility:** Thẻ hội viên số white-label trên App Khách hàng: tên thương hiệu + hạng thẻ & hệ số nhân (`TIER · ×mult`), số dư điểm hoạt ảnh count-up (`useCountUp`, `380ms`), điểm đang giữ chỗ, thanh tiến độ lên hạng tiếp theo (`tierProgress.progress_percent` & `points_to_next_tier`), tên/mã thẻ và cảnh báo điểm sắp hết hạn.
- **Props:** `brandName: String ('Primera Loyalty')`, `memberName: String ('')`, `memberCode: String ('MBR-0000')`, `tier: String ('STANDARD')`, `tierMultiplier: [Number, String] (1)`, `availablePoints: Number (0)`, `lockedPoints: Number (0)`, `tierProgress: Object (null)`, `expiringSoonPoints: Number (0)`, `clickable: Boolean (false)`.
- **Events:** Không tự emit (khi `clickable=true`, thẻ nhận `@click` từ component cha `HomeTab.vue` và hiện nút biểu tượng QR `.mp-qr-chip` `2.5714rem × 2.5714rem` ở bên phải `.mp-mid`).
- **Internal state:** `resolvedMemberName`, `animatedPoints` (`useCountUp`), `progressPct`, `nextTierHint`.
- **Dependencies:** `lucide-vue-next` (`QrCode`), `useCountUp`, `useFormat`, `getTierLabel`, `@/i18n`.
- **Styling & Responsive:** `.member-pass` nền phẳng **`var(--brand-primary)`** (không dùng gradient để giữ độ tương phản cao trên màn hình mobile), chữ trắng, `border-radius: 1rem`, `padding: 1.1429rem`, `gap: 0.8571rem`, `.mp-points` `1.9286rem` bold `700` `.tabular`, `.mp-tier` pill nền `--alpha-white-16`, thanh tiến độ `.mp-bar` + `.mp-bar-fill`.
- **Loading / Empty / Error:** Khi `tierProgress.next_tier` null hiển thị thông điệp hạng cao nhất (`app.memberCard.maxTierHint`).
- **Usage example:** `<DigitalMemberCard clickable :brand-name="..." :member-name="..." :available-points="..." @click="emit('open-qr')" />` (`HomeTab.vue`).

### 5.2 `VoucherTicketCard`
- **File path:** `frontend/src/components/shared/VoucherTicketCard.vue`
- **Responsibility:** Thẻ ưu đãi/quà tặng dạng cuống vé đục lỗ (`.m-ticket` → `.m-ticket-top` → đường đục lỗ ngang `.m-ticket-perf` có 2 khuyết tròn 2 bên → `.m-ticket-foot`), tự tính số điểm còn thiếu (`shortfall`) và khóa nút khi hết tồn kho hoặc thiếu điểm.
- **Props:** `reward: Object (required)`, `canRedeem: Boolean (true)`, `memberPoints: Number (null)`, `actionLabel: String ('')`.
- **Events:** `select(reward)`.
- **Internal state:** `computed` `resolvedActionLabel`, `shortfall`.
- **Dependencies:** `lucide-vue-next` (`Gift`, `Ticket`), `getTierLabel`, `useFormat`, `@/i18n`.
- **Styling & Responsive:** `.m-ticket-top` gồm biểu tượng `Ticket`/`Gift`, tên + mô tả + badge hạng tối thiểu & tồn còn lại; `.m-ticket-foot` gồm `.m-coin-badge` giá điểm và nút `.btn.btn-brand.m-btn-sm`; giảm `opacity: 0.6` khi `stock_available <= 0`.
- **Loading / Empty / Error:** Nút tự đổi nhãn: Hết quà / Thiếu X điểm / Đổi ngay.
- **Usage example:** `<VoucherTicketCard :reward="r" :member-points="pts" @select="selectedReward = $event" />` (`HomeTab.vue`, `RewardsTab.vue`).

### 5.3 `LedgerTable`
- **File path:** `frontend/src/components/shared/LedgerTable.vue`
- **Responsibility:** Bảng sổ cái điểm bất biến tái sử dụng (dùng ở `PortalOverviewView`, `PortalPointsRulesView`, và modal chi tiết trong `PortalMembersView`), tự phân trang, tự dịch nhãn tham chiếu đặc biệt (`ledger.refs.*`).
- **Props:** `entries: Array ([])`, `showMember: Boolean (true)`, `loading: Boolean (false)`, `error: String ('')`, `pageSize: Number (10)`.
- **Events:** `retry()`.
- **Internal state:** `currentPage`, `computed` `safeEntries`, `pagedEntries`.
- **Dependencies:** `AsyncStateBlock`, `BasePagination`, `VStatus`, `LEDGER_TYPE_META`, `useFormat`, `@/i18n`.
- **Cột bảng (`.data-table`):** `#` (`.col-idx`) · `Thời gian` (`formatDateTime`, `.mono`) · `Hội viên` (ẩn khi `showMember=false`, gồm tên + `.mono` `member_code`) · `Loại giao dịch` (`VStatus` ánh xạ từ `LEDGER_TYPE_META`) · `Biến động` (`.col-right`, xanh `+`, đỏ `-`, cam `REDEEM_COMMIT`, kèm `locked_delta` nếu có) · `Số dư sau` (`.col-right`, `.mono`) · `Tham chiếu / Ghi chú` (`reference_type`/`reference_code`, nhãn dịch `ledger.refs.*`, badge `v{rule_version}`).
- **Loading / Empty / Error:** Ủy quyền hoàn toàn cho `AsyncStateBlock`.
- **Usage example:** `<LedgerTable :entries="filteredLedger" :loading="loadingLedger" :error="ledgerError" @retry="loadLedger()" />`.

### 5.4 `PosReceiptModal`
- **File path:** `frontend/src/components/pos/PosReceiptModal.vue`
- **Responsibility:** Hóa đơn nhiệt 80mm sau thanh toán hoặc in lại từ lịch sử hóa đơn: hiển thị thông tin chi nhánh, danh sách món + ghi chú món, tiền mặt/tiền thối, điểm đã cộng HOẶC **Mã QR tích điểm sau 48h** (`PRIMERA_CLAIM|<TENANT_CODE>|<CLAIM_CODE>`) cho khách lẻ kèm nút gửi sang App (Split-View) và form gắn khách cộng điểm trực tiếp tại quầy (`posApi.claimBillForMember`).
- **Props:** `open: Boolean (false)`, `bill: Object (null)`.
- **Events:** `close()`, `claimed(claimedPayload)`.
- **Internal state:** `attachQuery`, `attaching`, `localClaimed`, `computed` `storeInfo`, `hasUnclaimedQr`, `claimQrPayload`.
- **Dependencies:** `BaseModal`, `BaseQrView`, `VButton`, `VInput`, `VStatus`, `posApi`, `workspace.store`, `platform.store`, `notification.store`, `toast.store`, `zalo.bridge`.
- **Bố cục bên trong (`BaseModal` `width="31.4286rem"`):** `.receipt-paper` nền trắng viền nét đứt gồm: (1) Đầu phiếu tên thương hiệu/chi nhánh + địa chỉ, (2) Thông tin hóa đơn (`bill_number`, `created_at`, thu ngân, hội viên nếu có), (3) Bảng dòng hàng + `item.note`, (4) Tổng cộng / giảm giá thủ công / giảm voucher / khách thanh toán / tiền thối, (5) Khối điểm đã tích HOẶC khung QR Claim 48h (`<BaseQrView :size="136" :value="claimQrPayload" :caption="bill.claim_code" />`, nút `bridgeClaimCodeToApp` khi `isSplitView && !nativeZalo`, ô `VInput` + `VButton` gắn hội viên tích điểm ngay tại quầy), (6) Footer nút In phiếu (`window.print()`) và Đóng.
- **Loading / Empty / Error:** Trạng thái `attaching` trên nút tích điểm tại quầy, báo toast nếu không tìm thấy hội viên hoặc claim lỗi.
- **Usage example:** `<PosReceiptModal :open="Boolean(completedReceipt)" :bill="completedReceipt" @close="completedReceipt = null" />` (`PosCheckoutView.vue`, `PosBillsRefundView.vue`).

### 5.5 `NotificationBellPanel`
- **File path:** `frontend/src/components/notification/NotificationBellPanel.vue`
- **Responsibility:** Popover danh sách 8 thông báo mới nhất dưới chuông ở `AppHeader`, lọc Tất cả / Chưa đọc, đánh dấu đã đọc tất cả, bấm từng dòng tự điều hướng tới đúng màn hình Portal/POS tương ứng.
- **Props:** Không.
- **Events:** `close()`.
- **Internal state:** `filterTab` (`'all'` | `'unread'`), `computed` `filteredList`.
- **Dependencies:** `VButton`, `VStatus`, `notification.store`, `workspace.store`, `vue-router`, `@/i18n`.
- **Styling & Responsive:** Rộng `26.2857rem`, `max-height: 35rem`; dưới `40rem` ghim `position: fixed` full chiều ngang.
- **Loading / Empty / Error:** Hiển thị `.bell-empty` khi danh sách trống.
- **Usage example:** `<NotificationBellPanel v-if="notifOpen" @close="notifOpen = false" />` (`AppHeader.vue`).

### 5.6 `NotificationCenterModal`
- **File path:** `frontend/src/components/notification/NotificationCenterModal.vue`
- **Responsibility:** Trung tâm thông báo toàn màn hình dạng modal: lọc 4 nhóm (`all`, `unread`, `transaction`, `system`), ô tìm kiếm 2-in-1 có gợi ý autocomplete, xóa từng mục / dọn mục đã đọc, và modal xem chi tiết thông báo + điều hướng nhanh.
- **Props / Events:** Không (điều khiển bởi `notificationStore.centerOpen` và `notificationStore.detailItem`).
- **Internal state:** `activeCategory`, `query`, `computed` `filteredItems`, `searchSuggestions`.
- **Dependencies:** `BaseModal`, `VButton`, `VInput`, `VStatus`, `notification.store`, `workspace.store`, `vue-router`.
- **Styling & Responsive:** Hai `BaseModal` (`width="54.2857rem"` cho trung tâm và `32.8571rem` cho chi tiết).
- **Loading / Empty / Error:** Hiển thị `.nc-empty` phân biệt rỗng toàn bộ vs rỗng theo bộ lọc.
- **Usage example:** Mount duy nhất trong `App.vue`.

### 5.7 `NewTenantModal`
- **File path:** `frontend/src/components/workspace/NewTenantModal.vue`
- **Responsibility:** Modal tạo nhanh doanh nghiệp (Tenant) mới kèm gói SaaS, màu thương hiệu (color picker + 5 chấm preset) và tagline, tự chuyển workspace sang tenant vừa tạo.
- **Props:** `open: Boolean (false)`.
- **Events:** `close()`.
- **Internal state:** `submitting`, `form` (`code`, `name`, `saas_plan`, `primary_color`, `tagline`).
- **Dependencies:** `BaseModal`, `VButton`, `VInput`, `VSelect`, `workspaceApi`, `workspace.store`, `toast.store`, `PRESET_THEMES`, `SAAS_PLANS`.
- **Styling & Responsive:** Stack dọc bên trong `BaseModal`.
- **Loading / Empty / Error:** Validate rỗng `code`/`name` bằng toast cảnh báo; `:loading="submitting"`.
- **Usage example:** `<NewTenantModal :open="showNewTenantModal" @close="showNewTenantModal = false" />` (`UnifiedWorkspaceBar.vue`).

### 5.8 `ZaloConnectModal`
- **File path:** `frontend/src/components/workspace/ZaloConnectModal.vue`
- **Responsibility:** Trung tâm kết nối Zalo: hiển thị trạng thái kết nối, QR quét mở Zalo Mini App Testing (`354838590194035512`), 1-Click Sandbox Login (hội viên cũ / khách mới test Consent), và khu vực kỹ thuật `<details>` thu gọn (xác thực Access Token từ Zalo API Explorer + Web OAuth v4 PKCE + kích hoạt động file `/zalo_verifier*.html`).
- **Props:** `open: Boolean (false)`.
- **Events:** `close()`.
- **Internal state:** `devTab`, `backendStatus`, `copied`, `oauthLoading`, `tokenInput`, `tokenLoading`, `sandboxLoading`, `verifierInput`, `verifierSaving`, `savedVerifier`.
- **Dependencies:** `BaseModal`, `BaseBadge`, `BaseQrView`, `authApi`, `zalo.bridge`, `workspace.store`, `platform.store`, `toast.store`.
- **Styling & Responsive:** `BaseModal` rộng `44.2857rem`, lưới `.sandbox-actions` (`1.35fr 1fr`).
- **Loading / Empty / Error:** Disabled button & loading label riêng cho từng hành động; báo toast lỗi chi tiết từ Zalo Graph.
- **Usage example:** Mount toàn cục trong `App.vue` (`:open="workspaceStore.showZaloModal"`).

---

## 6. Nhóm 5 — Đặc tả UI Blueprint Chi tiết Toàn bộ 23 Page / View Components `[VERIFIED]`

> Mục này mô tả đầy đủ **cấu trúc DOM từng vùng, lưới CSS (`rem`), bảng cột, bộ lọc, preset chips, biểu đồ, modal/bottom-sheet và liên kết API** của cả **23 Page/View Components** để AI Agent tái tạo chính xác giao diện và hành vi từng màn hình.

### 6.1 Auth View (1)

#### 1. `ZaloCallbackView` (`frontend/src/views/auth/ZaloCallbackView.vue`)
- **Props / Events:** Không (đọc `useRoute().query`: `code`, `state`, `error`, `error_description`).
- **API & Store:** `authApi.exchangeZalo({ code, state, tenant_id })` → `saveZaloCustomerSession(...)` → đặt `workspaceStore.activeRole = ROLES.CUSTOMER` → `pushToast` → `router.replace('/app')`.
- **Layout & Scoped CSS:** `.cb-wrap` (`min-height: 70dvh`, flex căn giữa, nền `--mobile-canvas`), `.cb-card` (`.info-card`, `max-width: 31.4286rem`, `padding: var(--space-6)`, text-align center).
- **Trạng thái UI:** `.cb-badge` (`3.4286rem × 3.4286rem`, nền `--primary-50` xoay `Loader2` `0.9s linear infinite`; khi lỗi đổi `.err` nền `--rose-50` hiện `AlertCircle`), tiêu đề `Zalo OAuth Callback (Miniappdemo089)`, `.err-box` kèm nút `.btn.btn-primary.btn-touch.btn-tactile` quay về `/app`.

---

### 6.2 Customer Mini App Views (8 — `frontend/src/views/customer-app/`)

#### 2. `CustomerAppShell` (`CustomerAppShell.vue`)
- **Props:** `embedded: Boolean (false)`, `previewMode: Boolean (false)`, `previewConfig: Object (null)`, `previewAsGuest: Boolean (false)`.
- **API & Store:** `appApi.claimBill`, `platformStore` (`appHome`, `appHomeLoading`, `appHomeError`, `reservedCount`), `workspaceStore` (`activeTenantId`, `appIncomingClaimCode`, `isGuestMode`, `syncTick`), `toastStore`, `useWhiteLabel()`.
- **Layout & 4 Chế độ hiển thị (Scoped CSS):**
  - **Desktop / Split-View:** Khung `.iphone-shell` Titanium (`width: 28rem; height: 56.4286rem; padding: 0.7857rem; border-radius: 3.5714rem; background: linear-gradient(145deg, var(--titanium-bezel-start), var(--titanium-bezel-mid), var(--titanium-bezel-end))`) kèm 3 nút cứng cạnh máy (`.hw-btn--silent`, `--vol-up`, `--vol-down`). Bên trong là `.iphone-screen` (`border-radius: 2.8571rem`).
  - **Live Preview (`previewMode=true`):** Thu nhỏ `.is-preview` (`width: 26.7143rem; height: 52.8571rem`), áp `previewConfig` và `previewAsGuest`, chặn các mutation thật.
  - **Native Zalo (`native-zalo`):** Gỡ khung Titanium, ẩn `.ios-statusbar` và capsule Zalo giả, full `100% × 100dvh`.
- **Cấu trúc DOM bên trong `.iphone-screen`:**
  1. `.ios-statusbar` (`height: 2.7143rem`): đồng hồ `HH:MM`, **Dynamic Island `.ios-island`** (`width: 7rem`, tự phồng thành `15rem` `.expanded` khi có toast mới để hiển thị tiêu đề/điểm realtime), cụm sóng/wifi/pin.
  2. `.zalo-topbar`: nền kính mờ (`--glass-white-92`), ô logo `2.2857rem` nền `--brand-primary` hiện `logo_text`, tên thương hiệu + lời chào & badge hạng, pill điểm bấm được + nút QR mở `MemberQrSheet`, và capsule Zalo giả (`••• | ○`).
  3. `.phone-body`: vùng cuộn nền `--mobile-canvas`, render `BaseSkeleton` (`pass` + `tiles` + `ticket`) khi loading, `AsyncStateBlock compact` khi lỗi, `OnboardingConsentView` khi khách chưa consent (`isGuestMode || !member?.consent_accepted_at || previewAsGuest`), hoặc 1 trong 5 tab (`home`, `missions`, `rewards`, `wallet`, `history`).
  4. **`.bottom-nav` (Thanh điều hướng phẳng neo đáy):** `background: var(--bg-surface); border-top: 0.0714rem solid var(--border-color); display: grid; grid-template-columns: repeat(5, 1fr)`, gồm 5 nút tab (`home`, `missions`, `rewards`, `wallet` kèm badge đếm `platformStore.reservedCount`, `history`), tab active tô chữ/icon `var(--brand-primary)` và gắn `aria-current="page"`.
  5. `<MemberQrSheet :open="qrSheetOpen" @close="qrSheetOpen = false" />`.

#### 3. `OnboardingConsentView` (`OnboardingConsentView.vue`)
- **Props (đủ 6 props):** `brandName: String`, `logoText: String`, `tagline: String`, `welcomeBonusPoints: Number (50)`, `existingMember: Object (null)`, `previewMode: Boolean (false)`.
- **Events:** `activated()`.
- **API & Logic:** `loginWithZaloMiniAppSdk()` (khi Native Zalo) hoặc mở `workspaceStore.showZaloModal = true` (trên Web); form validate SĐT regex `/^[0-9+\s]{8,15}$/` và gửi `appApi.submitConsent({ full_name, phone, accepted: true })`.
- **Cấu trúc DOM:** Thẻ hero thương hiệu (ô logo `3.4286rem` nền `--brand-primary`, tên thương hiệu, tagline, badge thưởng chào mừng `+welcomeBonusPoints`) → Nút đăng nhập nhanh Zalo (`.btn.btn-touch`, nền `--zalo-500`) → Dải ngăn cách `"hoặc"` → Form họ tên, SĐT (kèm `.field-error`), checkbox điều khoản PDPA (`.check-field`) → Nút kích hoạt `.btn.btn-brand.btn-touch.btn-tactile` toàn chiều rộng.

#### 4. `HomeTab` (`HomeTab.vue`)
- **Props:** `homeData: Object (required)`, `visibleBlocks: Array`, `previewMode: Boolean`, `incomingClaimCode: String`, `claimingBill: Boolean`. **Events:** `open-qr()`, `go-tab(tabKey)`, `select-reward(reward)`, `claim-bill(code)`.
- **Cấu trúc DOM động theo thứ tự `visibleBlocks` (`resolveSortedHomeBlocks`):**
  1. `hero_card`: `<DigitalMemberCard clickable @click="emit('open-qr')" />`.
  2. `quick_actions`: Lưới `.quick-grid` 4 cột (`<= 22.4375rem` thành `2×2`: `Mã QR`, `Nhiệm vụ`, `Đổi quà`, `Ví quà` dạng `.action-tile`) → Banner lối tắt Điểm danh / Nhiệm vụ → **Khối Tích điểm Hóa đơn 48h** (ô `.input.mono` tự tách `CLAIM_CODE` nếu dán nguyên chuỗi `PRIMERA_CLAIM|<TENANT>|<CODE>` + nút nhận điểm).
  3. `featured_rewards`: Tiêu đề mục + nút xem tất cả sang tab `rewards` + tối đa 3 `<VoucherTicketCard />`.
  4. `active_campaigns`: Danh sách thẻ chiến dịch đang chạy kèm badge nhân điểm (`×2`) hoặc thưởng cố định (`+50đ`).

#### 5. `MissionsTab` (`MissionsTab.vue`)
- **Events:** `go-tab(tabKey)`. **API:** `appApi.getMissions()`, `appApi.checkInDaily()`, `appApi.claimMission(code)`, `appApi.applyReferral({ referral_code })`.
- **Cấu trúc DOM (3 khối xếp dọc):**
  1. **Điểm danh Chuỗi 7 ngày:** Header số ngày liên tiếp (`current_streak`), dải lưới 7 ô `D1..D7` (hiển thị `+15`, `+17`, ..., `+25`, `D7 +40` gồm thưởng mốc tuần; đánh dấu đã nhận / hôm nay / sắp tới), nút điểm danh `.btn.btn-brand.btn-touch` (khóa khi `checked_in_today`).
  2. **Danh sách Nhiệm vụ:** Các thẻ nhiệm vụ gồm tên, mô tả, `.m-coin-badge` (`+reward_points`), thanh tiến độ (`progress_current / progress_target`), nút `Nhận thưởng` / `Đã nhận` / `Thực hiện`.
  3. **Giới thiệu Bạn bè:** Khung sao chép mã hội viên cá nhân (`member_code`, `+40đ` người mời / `+20đ` người mới, đếm `referrals_count / max_referrals`) + form nhập mã người giới thiệu (khóa sau khi đã áp mã `referred_by_code`).
- **Loading / Error:** `BaseSkeleton` (`pass` + `ticket`), `AsyncStateBlock compact`.

#### 6. `RewardsTab` (`RewardsTab.vue`)
- **Props:** `preselectedReward: Object (null)`. **Events:** `reserved(data)`, `clear-preselect()`. **API:** `appApi.getRewards(filter)`, `appApi.reserveRedemption({ reward_id })`.
- **Cấu trúc DOM:** Thanh hiển thị điểm khả dụng → Bộ lọc 4 đoạn `.m-seg` (`all`, `affordable`, `voucher`, `gift`) → Danh sách `<VoucherTicketCard />` (`BaseSkeleton variant="ticket"` khi loading).
- **Bottom Sheet xác nhận (`BaseBottomSheet`):** Tóm tắt phần thưởng, bảng tính điểm 3 dòng (`Số dư hiện có` / `Điểm quy đổi` / `Số dư sau khi đổi`), ghi chú giữ chỗ `15 phút`, nút xác nhận `.btn.btn-brand.btn-touch`.

#### 7. `WalletTab` (`WalletTab.vue`)
- **Events:** `go-rewards()`. **API:** `appApi.getWallet()`, `appApi.cancelRedemption(id)`. **Timer:** `setInterval` mỗi `1000ms` cập nhật đồng hồ đếm ngược `mm:ss`.
- **Cấu trúc DOM:** Bộ lọc 3 đoạn `.m-seg` (`RESERVED`, `CONFIRMED`, `OTHER`) có đếm số lượng → Danh sách thẻ voucher hiển thị trạng thái, tên quà, `.mono` mã `RDM-XXXXXX`, đếm ngược thời gian giữ chỗ còn lại.
- **Bottom Sheet chi tiết (`BaseBottomSheet`):** `<BaseQrView :size="192" :value="activeItem.one_time_code" :caption="activeItem.one_time_code" />`, đếm ngược live, nút gửi mã sang POS (`bridgeRedemptionCodeToPos`, chỉ hiện khi `isSplitView && !nativeZalo && status === 'RESERVED'`), và nút Hủy & Hoàn điểm (`btn-danger`).

#### 8. `HistoryTierTab` (`HistoryTierTab.vue`)
- **API:** `appApi.getLedger(category)`.
- **Cấu trúc DOM:** `.m-seg` chuyển 2 chế độ:
  - `ledger`: 4 chip lọc (`all`, `earn`, `redeem`, `other`) + `.m-list-card` chứa các `.m-list-row` (loại giao dịch, ngày giờ, biến động điểm xanh/đỏ, số dư sau).
  - `tiers`: 3 thẻ quyền lợi hạng (`STANDARD ×1.0`, `GOLD ×1.5 >= 1.000`, `DIAMOND ×2.0 >= 3.000`, đánh dấu hạng hiện tại) + danh sách chi nhánh áp dụng.

#### 9. `MemberQrSheet` (`MemberQrSheet.vue`)
- **Props:** `open: Boolean (false)`. **Events:** `close()`. **API:** `appApi.getQr()`.
- **Cấu trúc DOM:** `BaseBottomSheet` chứa `BaseSkeleton variant="qr"` / `AsyncStateBlock compact` / `.qr-sheet-body` gồm pill tên + hạng (`TIER ×mult`), `<BaseQrView :size="196" :value="qrInfo.qr_payload" :caption="qrInfo.member_code" />`, dòng hướng dẫn, và nút `bridgeMemberQrToPos` (`v-if="workspaceStore.isSplitView && !nativeZalo"`).

---

### 6.3 Staff Mini POS Views (6 — `frontend/src/views/mini-pos/`)

#### 10. `MiniPosShell` (`MiniPosShell.vue`)
- **Props:** `embedded: Boolean (false)`.
- **Cấu trúc:** Bọc `<WorkspaceLayout area-key="pos" role-code="POS">` với 5 mục sidebar chia nhóm (`checkout`, `redeem`, `bills`, `inventory`, `shifts`), gắn `<VSelect size="sm" :searchable="false" />` chọn chi nhánh vào slot `#context` (rộng `14.5rem`, dưới `42.5rem` co bằng `clamp(8.5rem, 34vw, 12.5rem)`).

#### 11. `PosCheckoutView` (`PosCheckoutView.vue`)
- **API & Store:** `posApi.getCatalog`, `posApi.lookupMember`, `posApi.createMember`, `posApi.assistReserveReward`, `posApi.previewPoints`, `posApi.createBill`, `posApi.getCurrentShift`, `portalApi.getMembers` (autocomplete gợi ý); đồng bộ `workspaceStore.posIncomingMemberQuery` & `syncTick`; lưu đơn tạm vào `localStorage` (`primera_pos_parked_v1_<tenant>_<store>`).
- **Layout & Scoped CSS:**
  - `PageHeader`: Badge trạng thái ca (`OPEN` hoặc cảnh báo chưa mở ca bấm chuyển sang tab `shifts`), nút Danh sách đơn giữ tạm (có badge đếm), nút Làm mới.
  - Lưới chính `.checkout-grid`: `grid-template-columns: minmax(0, 1.55fr) minmax(23.5714rem, 1fr)` (dưới `65rem` về `1fr`).
  - **Cột trái — Menu Sản phẩm (`CCard`):** Ô tìm kiếm `VInput` (`clearable`, autocomplete) + thanh chip/tab lọc danh mục → `.sku-grid` (`repeat(auto-fill, minmax(14.5rem, 1fr))`). Mỗi `.sku-card` có 3 vùng:
    1. `.sku-media` tỷ lệ 16:10 (`resolveSkuImageUrl(sku)` + fallback icon theo danh mục), badge nổi góc trên-trái `+sku.bonus_points` (`v-if="sku.bonus_points > 0"`), badge tồn kho nổi góc trên-phải (`Còn N` / `Sắp hết` / `Hết hàng`), lớp phủ `.sku-out-scrim` khi hết tồn.
    2. `.sku-body`: danh mục, tên món, mô tả 2 dòng (`sku.description`).
    3. `.sku-bottom`: giá bán `.tabular` + `/ unit`, nút `+` hoặc bộ đếm inline `- qty +` (`.sku-inline-stepper`) khi món đã có trong giỏ.
  - **Cột phải — Quầy tính tiền & Loyalty (`.bill-card`, `CCard` sticky):**
    1. **Gắn Hội viên / Khách lẻ:** `VInput` autocomplete + nút `Gắn` + nút `+ Mở thẻ nhanh` (`openQuickMemberModal`) + tip QR 48h cho khách lẻ. Khi đã gắn khách: `.attached-member-card` gồm `.fx-avatar`, tên, `.mono` mã thẻ, hạng `×mult`, điểm khả dụng, thanh ước tính điểm `.preview-points-bar`, **Cashier Copilot `.copilot-bar`** (gợi ý số tiền còn thiếu để lên hạng tiếp theo hoặc thông báo đã đạt mốc), dải `.voucher-strip` chọn voucher `RESERVED` sẵn có của khách, và dải **Đổi quà hộ tại quầy** (tối đa 3 quà đủ điểm gọi `posApi.assistReserveReward`).
    2. **Danh sách Giỏ hàng (`.cart-list`):** Ảnh nhỏ `.cart-thumb`, tên + đơn giá, bộ tăng giảm `- / +`, nút xóa, ô ghi chú từng món kèm **5 preset ghi chú nhanh** (`Ít đá`, `50% đường`, `Không đường`, `Mang đi`, `Ít ngọt`).
    3. **Giảm giá, Voucher & Ghi chú hóa đơn:** Giảm giá thủ công (`-5%`, `-10%`, `-15%` chips hoặc nhập VND), ghi chú chung.
    4. **Thanh toán & Tính tiền thối:** Chọn `CASH` / `BANK_QR` / `CARD`; khi `CASH` hiện ô tiền khách đưa + preset mệnh giá (`Khớp tiền`, `50k`, `100k`, `200k`, `500k`) và tính `Tiền thối lại`.
    5. **Nút hành động:** `Giữ đơn` (header actions), `Xóa giỏ`, và nút `Thanh toán & In phiếu` (`posApi.createBill` → mở `PosReceiptModal`).
- **4 Modals:** Mở thẻ nhanh (`BaseModal`), Đặt tên đơn giữ tạm (`BaseModal`), Danh sách đơn giữ tạm khôi phục/xóa (`BaseModal`), và `<PosReceiptModal>`.

#### 12. `PosRedeemVerifyView` (`PosRedeemVerifyView.vue`)
- **API & Store:** `posApi.getPendingRedemptions()`, `posApi.confirmRedemption({ one_time_code })`; lắng nghe `workspaceStore.posIncomingRedemptionCode` từ Split-View.
- **Cấu trúc DOM:** `PageHeader` → `CCard` Xác nhận mã 1 lần (`VInput mono` tự viết hoa + autocomplete danh sách mã chờ + `VButton` xác nhận, banner `.status-banner.success`/`.error` sau khi xác nhận) → `CCard padding="flush"` Bảng danh sách mã đang giữ chỗ (`Mã đổi quà`, `Khách hàng`, `Quà tặng`, `Điểm giữ`, `Hết hạn`, nút chọn xác nhận nhanh) + `BasePagination` (`PAGE_SIZE = 6`).

#### 13. `PosBillsRefundView` (`PosBillsRefundView.vue`)
- **API:** `posApi.getBills()`, `posApi.refundBill(id, { reason })`, `exportRowsToCsv()`.
- **Cấu trúc DOM:** `PageHeader` (nút `Xuất CSV` + Làm mới) → `.fx-stat-grid` 4 thẻ KPI (Tổng hóa đơn, Doanh thu ròng, Điểm đã cấp, Đơn hoàn / Chờ claim) → `CCard padding="flush"` với `#toolbar` (`VInput` tìm mã HĐ/khách + `VSelect` lọc trạng thái) → `.data-table` (`#`, `Mã HĐ & Thời gian`, `Khách hàng`, `Món`, `Thanh toán`, `Tổng tiền`, `Điểm / Claim QR`, `Trạng thái`, `Thao tác`: `Xem phiếu/QR` mở `PosReceiptModal` + `Hoàn đơn`) + `BasePagination` (`PAGE_SIZE = 8`).
- **Modals:** `BaseModal` Hoàn trả hóa đơn (bắt buộc nhập `VTextarea` lý do `>= 3` ký tự) và `<PosReceiptModal>`.

#### 14. `PosInventoryView` (`PosInventoryView.vue`)
- **Phân quyền cứng (`roleFeatures.test.js`):** Chỉ đọc tồn kho & nhập kho chi nhánh; **tuyệt đối không gọi `posApi.createSku` hay `posApi.createSupplier`**.
- **API:** `posApi.getCatalog(storeId)`, `posApi.getSuppliers()`, `posApi.getStockInReceipts()`, `posApi.createStockIn(payload)`.
- **Cấu trúc DOM:** `PageHeader` → `.fx-stat-grid` 4 thẻ KPI → 2 tab (`Tồn kho chi nhánh` & `Nhập kho / Lịch sử phiếu nhập`):
  - Tab Tồn kho: toolbar tìm kiếm + lọc (`ALL` / `LOW` / `OUT`), bảng `.data-table` có ảnh sản phẩm + tồn/ngưỡng cảnh báo + nút `Nhập thêm` gọi `prefillRestock(sku)` tự điền sẵn SKU ở tab Nhập kho.
  - Tab Nhập kho: form chọn NCC, SKU, số lượng, giá nhập, ghi chú + bảng lịch sử phiếu nhập (`BasePagination`).

#### 15. `PosShiftsView` (`PosShiftsView.vue`)
- **API:** `posApi.getCurrentShift(storeId)`, `posApi.getShifts(storeId)`, `posApi.openShift(payload)`, `posApi.closeShift(id, payload)`.
- **Cấu trúc DOM:** `PageHeader` → `.fx-stat-grid` 4 thẻ KPI (Tiền mặt dự kiến, Doanh thu tiền mặt, Doanh thu QR/Thẻ, Số đơn & Điểm cấp) → Card chính:
  - Khi chưa mở ca: Form mở ca `.open-shift-grid` 3 cột (gộp 1 cột `<= 51.25rem`: `cashier_name`, `opening_cash_vnd`, `note`) + **4 chip `FLOAT_PRESETS`** (`500.000`, `1.000.000`, `2.000.000`, `5.000.000`) + nút `Mở ca`.
  - Khi có ca `OPEN`: Thẻ ca hiện tại hiển thị `shift_code`, thu ngân, công thức `đầu ca + tiền mặt - hoàn trả = expected_cash_vnd`, nút `Đóng ca`.
  - Bảng lịch sử ca (`.data-table` + `BasePagination`).
- **Modal Đóng ca (`BaseModal`):** Hiển thị `expected_cash_vnd`, ô nhập tiền kiểm đếm thực tế (`closing_cash_counted_vnd`), badge chênh lệch live (`Khớp két` / `Thừa` / `Thiếu`), ghi chú, xác nhận đóng ca.

---

### 6.4 Store Owner Admin Portal Views (8 — `frontend/src/views/merchant-portal/`)

#### 16. `MerchantPortalShell` (`MerchantPortalShell.vue`)
- **Cấu trúc:** Bọc `<WorkspaceLayout area-key="portal" role-code="AD">` với 7 mục sidebar (`overview`, `members`, `points_rules`, `rewards_campaigns`, `catalog_inventory`, `whitelabel`, `api_audit`) và `#context` slot hiển thị `VStatus` gói SaaS + số chi nhánh (ẩn `<= 42.5rem`).

#### 17. `PortalOverviewView` (`PortalOverviewView.vue`)
- **API:** `portalApi.getOverview()`.
- **Cấu trúc DOM:**
  1. `PageHeader` với badge ngày hiện tại (`todayLabel`) và nút Làm mới.
  2. **`.fx-stat-grid` (4 thẻ KPI):** 3 thẻ đầu là `.fx-stat-card--clickable` (bấm chuyển section): `Tổng hội viên` (`members`), `Điểm lưu hành` + sub điểm giữ chỗ (`points_rules`), `Lượt đổi quà xác nhận` (`rewards_campaigns`); thẻ thứ 4 hiển thị `Doanh thu POS` + sub số đơn hoàn tất.
  3. **`.fx-quick-grid` (6 lối tắt 1 dòng):** 6 nút `.fx-quick-card` điều hướng nhanh tới các mục quản trị.
  4. **`.mid-grid` (2 cột `minmax(0, 1.65fr) minmax(21.4286rem, 1fr)`, 1 cột `<= 72rem`):**
     - **Trái — Biểu đồ 7 ngày (`CCard` `.chart-card`):** Legend `+totalEarned7d` (cam) & `-totalRedeemed7d` (xanh), nút chuyển tab `Cột` (`bar`) / `Đường` (`line`). Chế độ `bar` vẽ trục Y + 7 cặp cột tỷ lệ phần trăm kèm giá trị hover; chế độ `line` vẽ SVG `viewBox="0 0 700 220"` bằng **đường cong monotone cubic Bézier** (`buildMonotoneLinePath`) + vùng tô gradient + chấm tương tác & tooltip + thanh tổng hợp 4 chỉ số (`+earned`, `-redeemed`, `net`, `peakDay`).
     - **Phải — Cảnh báo tồn kho thấp (`low_stock_alerts`):** Danh sách SKU dưới ngưỡng theo chi nhánh + nút chuyển sang `catalog_inventory`.
  5. **Bảng Hiệu suất Chi nhánh (`store_breakdown`):** So sánh ca hiện tại, số đơn, doanh thu, điểm cấp, thanh tỷ trọng từng chi nhánh.
  6. **Giao dịch Sổ cái Gần nhất (`CCard`):** Nhúng `<LedgerTable :entries="overview.recent_ledger" :page-size="6" />`.

#### 18. `PortalMembersView` (`PortalMembersView.vue`)
- **API:** `portalApi.getMembers`, `portalApi.getMemberDetail`, `portalApi.createMember`, `portalApi.updateMember`, `portalApi.grantSegmentBonus`, `portalApi.mergeMembers`, `exportRowsToCsv()`.
- **Cấu trúc DOM:**
  - `PageHeader` với 4 nút hành động: `Xuất CSV`, `Gộp hồ sơ trùng`, `Thưởng điểm nhóm`, `+ Thêm hội viên`.
  - 4 `.fx-stat-card`s (Tổng hội viên, VIP Gold/Diamond, Sắp lên hạng, Tổng điểm khả dụng).
  - 5 chip phân khúc (`ALL`, `VIP`, `NEAR_UPGRADE`, `NO_CONSENT`, `NO_PURCHASE`) + `#toolbar` (`VInput` tìm debounce 200ms có gợi ý + `VSelect` lọc hạng `STANDARD`/`GOLD`/`DIAMOND`).
  - `.data-table` (`#`, `.fx-user-cell` với `.fx-avatar` chữ cái đầu + tên + mã thẻ, SĐT & trạng thái Zalo/PDPA, Hạng `VStatus`, Điểm khả dụng/giữ chỗ, Tổng chi tiêu, thao tác `Chi tiết` & `Sửa`) + `BasePagination` (`PAGE_SIZE = 8`).
- **4 Modals (`BaseModal`):** Chi tiết hội viên + `<LedgerTable :show-member="false" />`, Tạo/Sửa hội viên, Thưởng điểm theo phân khúc (`points` `1..50.000`, `reason >= 4`), và Gộp 2 hồ sơ trùng (`source_member_id` → `target_member_id`).

#### 19. `PortalPointsRulesView` (`PortalPointsRulesView.vue`)
- **API:** `portalApi.getRules`, `portalApi.updateRules`, `portalApi.simulateRules`, `portalApi.getLedger`, `portalApi.adjustPoints`, `exportRowsToCsv()`. *(Lưu ý: API đối soát `GET /api/v1/portal/ledger/reconcile` / `portalApi.reconcileLedger` tồn tại cho kiểm toán hệ thống, không có nút bấm riêng trên UI view này.)*
- **Cấu trúc DOM:**
  - `PageHeader` (nút `Lưu phiên bản luật` khi ở tab `rules`; nút `Xuất CSV` + `Điều chỉnh điểm thủ công` khi ở tab `ledger`).
  - `.tab-bar-wrap` (2 nút `VButton variant="select"`: `rules` và `ledger`).
  - **Tab `rules` (2 `CCard` xếp dọc):**
    1. `CCard` Cấu hình Rule: banner tóm tắt luật hiện hành + `.form-grid-auto` gồm `vnd_per_point`, `rounding_mode` (`FLOOR`/`ROUND`/`CEIL`), `std_mult`, `gold_mult`, `diamond_mult`, `max_points_per_bill`, `point_expiry_days`.
    2. `CCard` Mô phỏng Tính điểm realtime (watch `deep` trên `ruleForm` & `simInput`): `.sim-controls` (`amount_vnd`, `tier`, `.switch-toggle` `apply_active_campaigns`) + **`.pipeline-box` 3 nút tính toán** (`grid-template-columns: 1fr auto 1fr auto 1fr`, gộp 1 cột `<= 51.25rem`): `Điểm gốc (base_points)` → `× tier_multiplier` → `Sau hạng (after_tier)` → `× campaign_multiplier` → **`.pipe-final` (nền Foxgo cam 3D lip `final_points`)**.
  - **Tab `ledger`:** `CCard padding="flush"` với toolbar tìm kiếm + lọc 10 loại bút toán → nhúng `<LedgerTable :page-size="10" />`.
- **Modal:** `BaseModal` Điều chỉnh điểm thủ công (`member_id` `VSelect searchable`, `points_delta` có dấu, `reason` `VTextarea`).

#### 20. `PortalRewardsCampaignsView` (`PortalRewardsCampaignsView.vue`)
- **API:** `portalApi.{get,create,update}Rewards`, `portalApi.{get,create,update,toggle}Campaign`, `portalApi.{get,create,update,toggle}Mission`.
- **Cấu trúc DOM:**
  - `PageHeader` (2 nút: `+ Tạo chiến dịch`, `+ Thêm quà tặng`).
  - **`.fx-stat-grid` (4 thẻ KPI):** Tổng quà tặng, Tồn quà khả dụng, Đang giữ chỗ, Chiến dịch đang chạy (`active / total`).
  - **3 `CCard padding="flush"` xếp dọc (không tách tab):**
    1. **Kho Quà tặng & Voucher:** toolbar tìm kiếm autocomplete + `VSelect` loại (`ALL`/`VOUCHER`/`GIFT`), `.data-table` (`PAGE_SIZE = 6`) có cột **thanh tiến độ tồn kho `.stock-bar`** (chuyển màu `--primary-600` khi `<= 25%`), nút Sửa & Ẩn/Hiện.
    2. **Chiến dịch Khuyến mãi:** `.data-table` (`PAGE_SIZE = 6`) hiển thị `×multiplier` hoặc `+bonus_points`, nút Sửa & Bật/Tắt.
    3. **Nhiệm vụ Gamification:** nút `+ Thêm nhiệm vụ` ở header, bảng 7 cột (Mã, Tên & mô tả, Loại nhiệm vụ, `+reward_points`, `max_claims_per_member`, Trạng thái, Sửa & Bật/Tắt).
- **3 Modals (`BaseModal` mặc định `37.1429rem`, `.form-grid-2`):** Upsert Mission, Upsert Reward, Upsert Campaign (tự đổi ô nhập `multiplier` vs `bonus_points` theo `campaign_type`).

#### 21. `PortalCatalogInventoryView` (`PortalCatalogInventoryView.vue`)
- **API:** `portalApi.{get,create,update,toggle}Sku`, `portalApi.adjustInventory`, `portalApi.{get,create,update}Supplier`, `portalApi.{get,create}StockInReceipts`.
- **Cấu trúc DOM:**
  - `PageHeader` với **`VSelect` chọn chi nhánh `.branch-pick` (`width: 15rem`)** + nút `+ Nhà cung cấp` + `+ Thêm sản phẩm`.
  - **`.fx-stat-grid` (4 thẻ KPI):** Tổng SKU danh mục (sub đang bán), Sắp hết / Hết hàng, Giá trị tồn kho vốn (`stockValueVnd`), Nhà cung cấp (sub số phiếu nhập).
  - **1 `CCard padding="flush"` với 3 tab (`VButton variant="select"` trong `#toolbar`: `skus`, `suppliers`, `stockin`):**
    - Tab `skus`: tìm kiếm autocomplete + lọc trạng thái (`ALL`/`ACTIVE`/`PAUSED`/`LOW`) + bảng `.data-table` (`PAGE_SIZE = 8`) có ảnh `.sku-table-thumb` (`3.1429rem × 2.4286rem`), mô tả cắt 1 dòng, **`+bonus_points`**, giá vốn, giá bán + **`marginPercent` `%`**, tồn chi nhánh / tổng chuỗi + ngưỡng cảnh báo, nút `Kiểm kê`, `Sửa`, `Tạm ngưng`.
    - Tab `suppliers`: bảng danh sách NCC + nút Sửa.
    - Tab `stockin`: khung `.admin-stockin-box` (`.form-grid-auto` chọn NCC, SKU, SL, đơn giá nhập + tự tính tổng tiền + nút Lập phiếu) ngay phía trên bảng lịch sử phiếu nhập (`PAGE_SIZE = 8`).
- **3 Modals (`BaseModal`):**
  1. Tạo/Sửa SKU (`.form-grid-2`): `sku_code`, `barcode`, `name`, `description` (`VTextarea`), `image_url` + **lưới 8 nút chọn ảnh studio `.img-preset-grid` (`repeat(8, minmax(0, 1fr))`, `aspect-ratio: 4/3`, `PRODUCT_IMAGE_PRESETS`)**, `category`, `unit`, `sale_price_vnd`, `cost_price_vnd`, **`skuForm.bonus_points`**, `low_stock_threshold`, `initial_quantity` (khi tạo mới).
  2. Kiểm kê / Điều chỉnh tồn kho (`width="31.4286rem"`): hiển thị tồn hệ thống hiện tại, `new_quantity`, `low_stock_threshold`, `reason`.
  3. Tạo/Sửa Nhà cung cấp (`width="31.4286rem"`): `code`, `name`, `phone`, `address`.

#### 22. `PortalWhiteLabelView` (`PortalWhiteLabelView.vue`)
- **API:** `portalApi.{get,create,update}Store`, `portalApi.{get,create,update,toggle}Staff`, `portalApi.updateWhitelabel`.
- **Cấu trúc DOM:**
  - `PageHeader` (badge gói SaaS hiện tại; hiện nút `Lưu & Xuất bản` khi ở tab `app_design`).
  - `.subtab-bar` (2 nút `VButton variant="select"`): **`stores_staff` (mặc định)** và **`app_design`**.
  - **Sub-tab 1 (`stores_staff`):**
    1. `CCard` Chi nhánh: bảng danh sách chi nhánh + nút Sửa, `#footer` chứa `.add-store-row` thêm nhanh chi nhánh (`code`, `name`, nút `+ Thêm`).
    2. `CCard` Nhân sự: bảng nhân sự (`username`, `full_name`, vai trò `MERCHANT_ADMIN`/`STAFF_POS`, chi nhánh, trạng thái, nút Sửa & Khóa/Mở).
  - **Sub-tab 2 (`app_design`) — Lưới 2 cột `.wl-split` (`minmax(0, 1fr) 27.8571rem`, về 1 cột `<= 70rem`):**
    - **Trái (`CCard`):** `.wl-grid` (`1fr 10.7143rem`: `brand_name`, `logo_text` max 4 ký tự, `tagline`), chọn màu chủ đạo (`<input type="color">` `.color-box` + 5 nút `.preset-pill` từ `PRESET_THEMES`), danh sách 4 khối trang chủ `.block-list` (mỗi `.block-row` có `.switch-toggle` bật/tắt + nút `ArrowUp`/`ArrowDown` đổi thứ tự `moveBlock`), và `VSelect` chọn gói SaaS (`BASIC` / `BUSINESS` / `ENTERPRISE`).
    - **Phải (`.preview-col`, sticky):** Thanh chuyển chế độ xem thử (`Hội viên` vs `Khách mới` `previewAsGuest`) + nhúng trực tiếp **`<CustomerAppShell preview-mode :preview-config="draft" :preview-as-guest="previewAsGuest" />`**.
- **2 Modals (`width="31.4286rem"`):** Tạo/Sửa Nhân sự (`username`, `full_name`, `role`, `store_id`) và Sửa Chi nhánh (`code`, `is_active` switch, `name`, `address`).

#### 23. `PortalApiAuditView` (`PortalApiAuditView.vue`)
- **API:** `portalApi.getAuditLogs()`, `openApi.sendTransaction(apiKey, idempotencyKey, payload)`.
- **Cấu trúc DOM:**
  - `PageHeader` (badge trạng thái Open API theo gói `BASIC` locked vs active + nút Làm mới).
  - **`.fx-stat-grid.cols-3` (3 thẻ KPI):** Tổng nhật ký, Thao tác tại quầy (`STAFF_POS`), Thao tác chủ cửa hàng (`MERCHANT_ADMIN`).
  - **`CCard padding="flush"` Nhật ký hoạt động:** toolbar tìm kiếm autocomplete (`logSuggestions`) + `VSelect` vai trò (`ALL`, `MERCHANT_ADMIN`, `STAFF_POS`, `OPEN_API`), bảng `.data-table` 6 cột (`#`, `Thời gian`, `Vai trò`, `Hành động`, `Đối tượng`, `Ghi chú`) + `BasePagination` (`PAGE_SIZE = 8`).
  - **`CCard` Kết nối Phần mềm POS ngoài:** Dải 5 pill đối tác (`POS_PARTNERS`: `KiotViet`, `Sapo`, `iPOS`, `PosApp`, `Haravan`), khung `.connect-code-box` hiển thị mã `maskedConnectCode` + nút Sao chép, và khung **`.quick-sim-box` Gửi thử đơn đồng bộ** (`VSelect` chọn hội viên mẫu, `VInput` số tiền VND, nút `Send` gọi `openApi.sendTransaction` tự sinh `Idempotency-Key`, kèm `.status-banner` kết quả).
