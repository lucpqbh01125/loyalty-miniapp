# 03 — Quy chuẩn Giao diện, Design System, CSS Architecture & Responsive (UI/UX Guidelines)

> Mọi token, mã màu gốc, kích thước `rem`, utility class, breakpoint và luật thiết kế dưới đây đều được trích xuất và xác minh **100% nguyên bản** từ `frontend/src/styles/tokens.css` (688 dòng), `frontend/src/styles/themeTokens.js` (50 dòng), `frontend/src/styles/main.css` (78 dòng), `frontend/src/styles/components.css` (1.474 dòng) và `frontend/tests/designSystem.test.js` `[VERIFIED]`.
>
> **Mục đích:** Cung cấp đặc tả CSS & Design System đủ sâu để AI Agent tái tạo **trọn vẹn 4 file trong `frontend/src/styles/`** với độ khớp giao diện và vượt qua 100% bài test `designSystem.test.js` mà không cần đoán token hay class.

---

## 1. Bốn Định luật Cứng của Design System (Test-Enforced) `[VERIFIED]`

Các quy tắc sau được kiểm tra tự động mỗi lần chạy `pnpm test` (`designSystem.test.js`, `roleFeatures.test.js`, `fullI18nCoverage.test.js`):

1. **Hệ quy đổi gốc `1rem = 14px`:** `src/styles/main.css` khai báo `html { font-size: 14px; }` và `body { font-size: 1rem; }`. (`tokens.css` chứa **0** đơn vị `px`.)
2. **Zero `px` Units:** Cấm tuyệt đối mọi đơn vị `px` trong toàn bộ `frontend/src/**/*.{vue,js,css}` — **ngoại lệ duy nhất** là dòng `font-size: 14px;` trong `src/styles/main.css`. Mọi kích thước đều viết bằng `rem` (quy đổi `px / 14`, ví dụ `1px = 0.0714rem`, `2px = 0.1429rem`, `4px = 0.2857rem`, `8px = 0.5714rem`, `12px = 0.8571rem`, `16px = 1.1429rem`).
3. **Zero Raw Color Literals:** Cấm mọi mã màu `#hex`, `rgb(...)`, `rgba(...)`, `hsl(...)`, `hsla(...)` ngoài **2 file duy nhất** là `src/styles/tokens.css` và `src/styles/themeTokens.js`. Mọi file `.css`, `.vue`, `.js` khác bắt buộc dùng `var(--...)`.
4. **Zero `v-html` & Zero ký hiệu `₫`:** Không dùng `v-html` ở bất kỳ file nào; tiền tệ luôn hiển thị định dạng `110.000 VND` qua `useFormat().formatCurrency()`.

---

## 2. Đặc tả Đầy đủ `src/styles/tokens.css` (688 dòng) `[VERIFIED]`

> File này là **Single Source of Truth** cho toàn bộ màu sắc, alpha/glass/glow, 3D button tokens, toast tokens, typography, spacing, radii, shadows, z-index và 2 block `html.dark` / `html.dark .iphone-screen`.

### 2.1 Tier 1 — Base Palette Scales (`:root`)

#### A. Pure & Neutral Gray / Slate / Zinc Scales
| Nhóm | Token & Giá trị gốc |
| :--- | :--- |
| **Pure** | `--color-white: #ffffff` · `--color-black: #000000` |
| **Warm Gray (Foxgo)** | `--gray-50: #fafafa` · `--gray-100: #f5f5f5` · `--gray-150: #f2f2f5` · `--gray-200: #e6e6e6` · `--gray-250: #e2e2e6` · `--gray-300: #cccccc` · `--gray-400: #b3b3b3` · `--gray-500: #8c8c8c` · `--gray-600: #6e6e6e` · `--gray-700: #5e5e5e` · `--gray-800: #474747` · `--gray-900: #333333` · `--gray-1000: #262626` |
| **Cool Slate** | `--slate-50: #f8fafc` · `--slate-100: #f1f5f9` · `--slate-200: #e2e8f0` · `--slate-300: #cbd5e1` · `--slate-400: #94a3b8` · `--slate-500: #64748b` · `--slate-600: #475569` · `--slate-700: #334155` · `--slate-800: #1e293b` · `--slate-900: #0f172a` · `--slate-950: #090d16` |
| **Zinc (Workspace Bar)** | `--zinc-200: #e4e4e7` · `--zinc-300: #d4d4d8` · `--zinc-500: #71717a` · `--zinc-600: #52525b` · `--zinc-700: #3f3f46` · `--zinc-800: #27272a` · `--zinc-900: #18181b` |

#### B. Brand & Semantic Color Scales
| Nhóm màu | Toàn bộ Token & Giá trị gốc (`tokens.css`) | Aliases |
| :--- | :--- | :--- |
| **Foxgo Orange (`--primary-*`)** | `--primary-1000: #663c00` · `900: #7a4800` · `800: #a66200` · `750: #c77200` · `700: #d98000` · `650: #fc8002` · `600: #fa9300` · `550: #edb55e` · `500: #ffa82b` · `400: #ffb955` · `300: #ffcb80` · `200: #ffdcaa` · `100: #ffeed5` · `50: #fff8ed` · `25: #fffaf2` · `--primary-border: var(--primary-200)` · `--primary-lip: var(--primary-700)` | `--fox-700/600/500/200/100/50/border` trỏ sang `--primary-*`; `--indigo-600/700/50` trỏ sang `--primary-600/700/50`; `--indigo-gradient: linear-gradient(135deg, var(--primary-500) 0%, var(--primary-600) 100%)` |
| **Mask Green (`--emerald-*`)** | `--emerald-900: #4b7c0e` · `800: #065f46` · `700: #5ea010` · `650: #047857` · `600: #74c015` · `550: #059669` · `500: #89e219` · `450: #9ee04f` · `400: #b1ee64` · `300: #c4f28a` · `200: #d8f6b1` · `150: #a7f3d0` · `100: #e7fad1` · `75: #ecfdf5` · `50: #f2fce5` · `25: #f7feef` · `--emerald-border: var(--emerald-300)` | `--success: var(--emerald-600)` |
| **Gold Coin (`--amber-*`)** | `--amber-900: #78350f` · `850: #92400e` · `800: #9a6b00` · `750: #b45309` · `725: #b38c00` · `700: #d9aa00` · `650: #d97706` · `600: #d98000` · `500: #ffc800` · `400: #ffd12b` · `300: #ffe380` · `200: #fde68a` · `150: #fef3c7` · `100: #fff6d5` · `75: #fffbeb` · `50: #fffbed` · `--amber-border: var(--amber-300)` | `--warning: var(--amber-600)`; `--coin-500: var(--amber-400)` · `--coin-600: var(--primary-700)` · `--coin-700: var(--primary-800)` · `--coin-50: var(--primary-50)` · `--coin-border: var(--primary-200)` |
| **Cardinal Red (`--rose-*`)** | `--rose-900: #991b1b` · `800: #b20000` · `700: #d80000` · `650: #dc2626` · `600: #e01e1e` · `500: #ff2525` · `400: #ff6b6b` · `350: #ff7b7b` · `300: #ff8f8f` · `250: #ff9494` · `200: #ffa5a5` · `150: #ffc0c0` · `100: #ffd2d2` · `75: #fee2e2` · `50: #fff0f0` · `--rose-border: var(--rose-200)` | `--danger: var(--rose-600)` |
| **Macaw Blue (`--sky-*`)** | `--sky-800: #066fa1` · `700: #0887c3` · `600: #099fe5` · `500: #1cb0f6` · `450: #4cc4fa` · `400: #49c0f8` · `350: #5ac8fa` · `300: #77d0fa` · `200: #a4dffb` · `150: #bfe8fc` · `100: #d2effd` · `50: #eff8ff` · `--sky-border: var(--sky-200)` | — |
| **Violet (`--violet-*`)** | `--violet-800: #3730a3` · `600: #7c3aed` · `500: #6366f1` · `400: #a78bfa` · `300: #c4b5fd` · `200: #ddd6fe` · `100: #e0e7ff` · `75: #eef2ff` · `50: #f5f3ff` · `--violet-border: var(--violet-200)` | — |
| **Zalo Brand (`--zalo-*`)** | `--zalo-700: #0052cc` · `600: #0056d6` · `500: #0068ff` · `450: #2563eb` · `200: #bfdbfe` · `100: #dbeafe` · `75: #eff6ff` · `50: #f0f7ff` · `--zalo-glow: rgba(0, 104, 255, 0.35)` · `--zalo-glow-strong: rgba(0, 104, 255, 0.5)` | — |
| **SVG Flag Icons** | `--flag-vn-red: #da251d` · `--flag-vn-star: #ffdd00` · `--flag-en-blue: #1d4ed8` · `--flag-en-red: #dc2626` | Dùng trong `VLanguage.vue` |

### 2.2 Tier 2 — Semantic Surfaces, Glass, Alpha, Glows, Titanium & White-label

| Nhóm | Token & Giá trị gốc (`:root`) |
| :--- | :--- |
| **Surfaces & Borders** | `--bg-canvas: #f7f7f8` · `--ws-content-bg: #f7f7f8` · `--mobile-canvas: #f2f5fc` · `--bg-surface: var(--color-white)` · `--bg-subtle: #f5f5f7` · `--bg-muted: #ececef` · `--border-subtle: #f0f0f2` · `--border-color: var(--gray-200)` · `--border-strong: var(--zinc-300)` · `--table-head-bg: var(--gray-50)` · `--table-row-hover: #fffbf4` · `--table-stripe-bg: #fcfcfd` · `--scrollbar-thumb: var(--slate-300)` · `--scrollbar-thumb-hover: var(--slate-400)` |
| **Text Hierarchy** | `--text-primary: var(--gray-1000)` (`#262626`) · `--text-secondary: var(--gray-700)` (`#5e5e5e`) · `--text-muted: var(--gray-500)` (`#8c8c8c`) · `--text-disabled: #b0b0b0` · `--text-on-brand: var(--color-white)` |
| **Stage & Workspace Bar** | `--stage-bg: #f7f7f8` · `--workspace-bar-bg: var(--zinc-900)` (`#18181b`) · `--sysbar-border: rgba(255, 255, 255, 0.06)` · `--sysbar-pill-bg: rgba(255, 255, 255, 0.06)` · `--sysbar-pill-hover: rgba(255, 255, 255, 0.14)` · `--sysbar-text: var(--zinc-200)` · `--sysbar-muted: var(--slate-400)` |
| **Sidebar** | `--sidebar-bg: var(--color-white)` · `--sidebar-border: #f0f0f2` · `--sidebar-text: var(--gray-700)` · `--sidebar-hover-bg: #f7f7f8` |
| **Glass White** | `--glass-white-96: rgba(255,255,255,0.96)` · `92: 0.92` · `88: 0.88` · `84: 0.84` · `82: 0.82` |
| **Alpha White** | `--alpha-white-6` (`0.06`) · `10` · `14` · `16` · `18` · `20` · `22` · `24` · `28` · `36` (`rgba(255,255,255, N/100)`) |
| **Alpha Black & Ink** | `--alpha-black-6/8/35/48` (`rgba(0,0,0,...)`); `--alpha-ink-4` (`0.045`), `5/6/7/8/9/10/12/14/16/18/20/22/42/45/48/52` (`rgba(15,23,42,...)`); `--overlay-backdrop: rgba(15,23,42,0.5)`; `--overlay-sheet: rgba(15,23,42,0.48)` |
| **Soft Glows** | `--glow-primary-soft: rgba(250,147,0,0.1)` · `--glow-primary: 0.18` · `--glow-primary-mid: 0.25` · `--glow-primary-strong: 0.28` · `--glow-primary-intense: 0.35` · `--glow-emerald: rgba(116,192,21,0.14)` · `--glow-emerald-soft: rgba(5,150,105,0.2)` · `--glow-amber: rgba(217,170,0,0.14)` · `--glow-rose-soft: rgba(239,68,68,0.12)` · `--glow-rose: rgba(224,30,30,0.14)` · `--glow-sky: rgba(9,159,229,0.14)` · `--glow-sky-mid: rgba(9,159,229,0.22)` · `--glow-zalo-soft: rgba(37,99,235,0.35)` · `--glow-dark: rgba(20,20,21,0.14)` · `--glow-dark-strong: rgba(20,20,21,0.16)` |
| **Titanium iPhone Frame** | `--titanium-bezel-start: #2e3444` · `--titanium-bezel-mid: #1b1f29` · `--titanium-bezel-end: #101319` · `--titanium-hw-btn: #32394a` · `--titanium-island: #090d16` |
| **Dynamic White-label (`/app`)** | `--brand-primary: #6f4e37` · `--brand-gradient: linear-gradient(135deg, #5c3d2e 0%, #2c1a12 100%)` · `--brand-soft: #fdf8f5` · `--brand-lip: rgba(15, 23, 42, 0.24)` *(ghi đè runtime bởi `useWhiteLabel()`)* |

### 2.3 Bảng 8 Nhóm Token Nút 3D Foxgo (`VButton.vue`) `[VERIFIED]`

| Variant | `bg` | `border` | `text` | `lip` | `hover-bg` / `hover-border` / `hover-lip` | `active-bg` / `active-border` / `active-lip` |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`primary`** | `--primary-600` | `--primary-500` | `--color-white` | `--primary-700` | `--primary-500` / `--primary-400` / `--primary-600` | `--primary-500` / `--primary-600` / — |
| **`secondary`** | `--bg-surface` | `--primary-200` | `--primary-600` | `--primary-500` | `--primary-50` / `--primary-300` / `--primary-550` | `--primary-200` / `--primary-400` / `--primary-650` |
| **`tertiary`** | `--bg-surface` | `--gray-150` | `--text-primary` | `--gray-250` | `--gray-100` / `--gray-200` / `--gray-300` | `--amber-50` / `--gray-300` / `--gray-400` |
| **`select`** | `--gray-50` | `--gray-200` | `--gray-800` | `--gray-200` | `--gray-100` / `--primary-200` / `text: --gray-1000` | `--primary-50` / `--primary-500` / `text: --primary-600`, `lip: --primary-500` |
| **`success`** | `--emerald-100` | `--emerald-300` | `--emerald-900` | `--emerald-500` | `--emerald-200` / `--emerald-400` / `--emerald-500` | `--emerald-300` / — / `--emerald-600` |
| **`danger`** | `--rose-100` | `--rose-200` | `--rose-800` | `--rose-400` | `--rose-150` / `--rose-300` / `--rose-700` | `--rose-200` / — / `--rose-600` |
| **`info`** | `--sky-100` | `--sky-200` | `--sky-800` | `--sky-400` | `--sky-150` / `--sky-300` / `--sky-500` | — / — / `--sky-600` |
| **`disabled`** | `--gray-200` | `--gray-100` | `--gray-500` | `--gray-300` | — | — |

### 2.4 Bảng 5 Nhóm Token Toast (`BaseToastStack.vue`) `[VERIFIED]`

| Type | `--toast-*-bg` | `--toast-*-border` | `--toast-*-lip` | `--toast-*-shadow` |
| :--- | :--- | :--- | :--- | :--- |
| **`points`** | `--primary-50` | `--primary-500` | `--primary-200` | `0 0.8571rem 2rem var(--glow-primary), 0 0.2143rem 0 0 var(--toast-points-lip)` |
| **`success`** | `--emerald-25` | `--emerald-300` | `--emerald-300` | `0 0.8571rem 1.8571rem var(--glow-emerald), 0 0.2143rem 0 0 var(--toast-success-lip)` |
| **`warning`** | `--amber-50` | `--amber-300` | `--amber-300` | `0 0.8571rem 1.8571rem var(--glow-amber), 0 0.2143rem 0 0 var(--toast-warning-lip)` |
| **`error`** | `--rose-50` | `--rose-200` | `--rose-200` | `0 0.8571rem 1.8571rem var(--glow-rose), 0 0.2143rem 0 0 var(--toast-error-lip)` |
| **`info`** | `--sky-50` | `--sky-200` | `--sky-200` | `0 0.8571rem 1.8571rem var(--glow-sky), 0 0.2143rem 0 0 var(--toast-info-lip)` |

### 2.5 Typography, Spacing, Radii, Control Dimensions, Shadows, Z-Index & Motion `[VERIFIED]`

- **Font Families (`frontend/index.html` + `tokens.css`):**
  - `--font-sans`: `'Plus Jakarta Sans', 'Be Vietnam Pro', 'Inter', system-ui, -apple-system, sans-serif`
  - `--font-mono`: `'JetBrains Mono', ui-monospace, SFMono-Regular, Menlo, monospace`
- **Desktop Typography Scale:**
  `--text-xs: 0.7857rem` (11px) · `--text-sm: 0.8929rem` (12.5px) · `--text-base: 0.9643rem` (13.5px) · `--text-md: 1.0714rem` (15px) · `--text-lg: 1.2143rem` (17px) · `--text-xl: 1.4286rem` (20px) · `--text-2xl: 2rem` (28px) · `--text-hero: 2.4286rem` (34px).
- **Strict 5-Step Mobile Typography Scale (`/app`):**
  `--m-font-hero: 2rem` (28px) · `--m-font-title: 1.1429rem` (16px) · `--m-font-section: 1.0714rem` (15px) · `--m-font-body: 1rem` (14px) · `--m-font-meta: 0.8571rem` (12px).
- **Spacing Scale (lưới cơ sở `0.2857rem` = 4px):**
  `--space-1: 0.2857rem` · `--space-2: 0.5714rem` · `--space-3: 0.8571rem` · `--space-4: 1.1429rem` · `--space-5: 1.4286rem` · `--space-6: 1.7143rem` · `--space-7: 2rem` · `--space-8: 2.2857rem`.
- **Border Radii & Aliases:**
  `--radius-sm: 0.5714rem` · `--radius-md: 0.8571rem` · `--radius-lg: 1rem` · `--radius-xl: 1.1429rem` · `--radius-2xl: 1.7143rem` · `--radius-full: 999rem`.
  Aliases: `--radius-card: var(--radius-xl)` · `--radius-control: var(--radius-md)` · `--radius-pill: var(--radius-full)` · `--radius-mobile-card: var(--radius-xl)` · `--radius-hero: var(--radius-2xl)`.
- **Layout & Control Dimensions:**
  - Shell Chrome: `--sysbar-height: 3.1429rem` (44px) · `--header-height: 4.1429rem` (58px) · `--tags-height: 2.7143rem` (38px) · `--sidebar-width: 17.7143rem` (248px) · `--sidebar-collapsed-width: 4.8571rem` (68px).
  - Global Controls (`components.css`): `--control-height: 2.8571rem` (40px) · `--control-height-sm: 2.4286rem` (34px) · `--control-height-md: 3.1429rem` (44px) · `--control-height-lg: 3.2857rem` (46px) · `--control-height-touch: 3.4286rem` (48px).
  - Foxgo UI Primitives (`VButton` / `VInput` / `VSelect` 4-size scale): `xs = 2.2857rem` (32px), `sm = 2.5714rem` (36px), `md = 2.8571rem` (40px), `lg = 3.4286rem` (48px). `VButton` dùng `height: calc(var(--btn-h) - var(--btn-lip))` + `margin-bottom: var(--btn-lip)` để thẳng hàng tuyệt đối với `VInput`/`VSelect` cùng hàng.
  - Mobile Touch & Card Tokens: `--m-btn-h: 3.1429rem` · `--m-btn-sm-h: 2.4286rem` · `--m-seg-h: 2.7143rem` · `--m-card-border: rgba(15, 23, 42, 0.075)` · `--m-card-shadow: 0 0.2857rem 0.8571rem -0.2143rem rgba(15, 23, 42, 0.065), 0 0.0714rem 0.1429rem rgba(15, 23, 42, 0.035)` · `--m-card-shadow-lift: 0 0.5714rem 1.4286rem -0.3571rem rgba(15, 23, 42, 0.11), 0 0.1429rem 0.2857rem rgba(15, 23, 42, 0.05)`.
- **Shadows (exact):**
  - `--shadow-xs: 0 0.0714rem 0.1429rem rgba(20, 20, 21, 0.05)`
  - `--shadow-sm: 0 0.1429rem 0.4286rem rgba(20, 20, 21, 0.06)`
  - `--shadow-card: 0 0.1429rem 0.2143rem rgba(20, 20, 21, 0.04), 0 0.2857rem 0.8571rem rgba(20, 20, 21, 0.03)`
  - `--shadow-md: 0 0.2857rem 0.8571rem rgba(20, 20, 21, 0.08), 0 0.0714rem 0.2143rem rgba(20, 20, 21, 0.05)`
  - `--shadow-float: 0 0.8571rem 2rem rgba(20, 20, 21, 0.12), 0 0.1429rem 0.5714rem rgba(20, 20, 21, 0.06)`
  - `--shadow-modal: 0 1.7143rem 4.2857rem rgba(20, 20, 21, 0.2)`
  - `--shadow-tactile: 0 0.2857rem 0 0 var(--primary-700)`
  - `--shadow-focus-orange: 0 0 0 0.2143rem rgba(255, 168, 43, 0.24)`
  - `--shadow-focus-rose: 0 0 0 0.2143rem rgba(255, 37, 37, 0.14)`
  - `--shadow-hero: 0 1.2857rem 2.4286rem -0.8571rem rgba(15, 23, 42, 0.34), inset 0 0.0714rem 0 rgba(255, 255, 255, 0.28)`
- **Z-Index Layers:**
  `--z-sticky: 40` · `--z-dock: 45` · `--z-dropdown: 160` · `--z-sidebar: 200` · `--z-sheet: 260` · `--z-modal: 900` · `--z-toast: 1000`.
- **Motion & Easing:**
  `--duration-fast: 140ms` · `--duration-normal: 220ms` · `--duration-spring: 320ms` · `--ease-standard: cubic-bezier(0.2, 0, 0, 1)` · `--spring: cubic-bezier(0.22, 1, 0.36, 1)` · `--spring-bounce: cubic-bezier(0.34, 1.56, 0.64, 1)`.

### 2.6 Block `html.dark` và Cô lập `html.dark .iphone-screen` `[VERIFIED]`

> **Lưu ý quan trọng:** UI hiện đã bỏ nút Dark Mode khỏi `AppHeader.vue` và khóa `workspaceStore.theme = 'light'` (`applyWorkspaceTheme()` luôn gỡ class `dark`). **Tuy nhiên**, `tokens.css` **bắt buộc giữ nguyên** 2 block dưới đây để thỏa mãn test `designSystem.test.js` (`implements Foxgo Admin workspace shell, TagsView, multi-tone stat cards, and isolated dark mode`):

- **`html.dark` (`tokens.css` dòng 513–650):**
  - `color-scheme: dark`; nền `--ws-content-bg / --bg-canvas / --stage-bg: #12141a`, `--bg-surface: #1b1f29`, `--bg-subtle: #242936`, `--bg-muted: #2e3444`, `--border-subtle: #262c3a`, `--border-color: #32394a`, `--border-strong: #454e63`, `--table-head-bg: #171b24`, `--table-row-hover: rgba(250, 147, 0, 0.08)`, `--table-stripe-bg: #181c25`, `--scrollbar-thumb: #3a4358`, `--scrollbar-thumb-hover: #525e78`.
  - Sidebar tối (`#171b24`, border `#262c3a`, text `#a1a8b8`, hover `#222735`); text (`#f4f4f6`, `#c8cdd8`, `#8f96a6`, `#646c7d`); tint `*-50/100/border` dạng `rgba(..., 0.16..0.42)`; toàn bộ `--btn-{secondary,tertiary,select,success,danger,info,disabled}-*` dark; toàn bộ `--toast-{points,success,warning,error,info}-*` dark; và `--shadow-{xs,sm,card,md,float,modal}` tối.
- **`html.dark .iphone-screen` (`tokens.css` dòng 653–688):**
  - Cô lập hoàn toàn màn hình Mini App & White-label Live Preview về `color-scheme: light` với `--bg-canvas: #f8fafc`, `--mobile-canvas: #f2f5fc`, `--bg-surface: #ffffff`, `--bg-subtle: #f1f5f9`, `--bg-muted: #e2e8f0`, `--border-subtle: #edf2f7`, `--border-color: #e2e8f0`, `--border-strong: #cbd5e1`, `--text-primary: #0f172a`, `--text-secondary: #475569`, `--text-muted: #64748b`, `--text-disabled: #94a3b8`, các tint `primary/emerald/amber/rose/sky` sáng và `--shadow-xs`, `--shadow-card`, `--m-card-*` sáng.

---

## 3. Đặc tả `src/styles/themeTokens.js` & `src/styles/main.css` `[VERIFIED]`

### 3.1 `src/styles/themeTokens.js` (50 dòng — File JS duy nhất được chứa `#hex`)
Dùng riêng cho `<input type="color">` và `<canvas>` QR code (`useQrCode.js`):

```js
export const QR_CANVAS_COLORS = Object.freeze({
  dark: '#0F172A',
  light: '#FFFFFF',
})

export const DEFAULT_WHITELABEL_THEME = Object.freeze({
  primary_color: '#6F4E37',
  gradient_end: '#1E1B4B',
  gradient: 'linear-gradient(135deg, #5C3D2E 0%, #2C1A12 100%)',
  soft_bg: '#FDF8F5',
})

export const WHITELABEL_PRESET_THEMES = Object.freeze([
  { name: 'Espresso Coffee',    primary_color: '#6F4E37', gradient: 'linear-gradient(135deg, #5C3D2E 0%, #2C1A12 100%)', soft_bg: '#FDF8F5' },
  { name: 'Green Mart Emerald', primary_color: '#0F6A43', gradient: 'linear-gradient(135deg, #136F48 0%, #083A24 100%)', soft_bg: '#ECFDF5' },
  { name: 'Garden Cobalt',      primary_color: '#1D4ED8', gradient: 'linear-gradient(135deg, #2563EB 0%, #0F2557 100%)', soft_bg: '#EFF6FF' },
  { name: 'Primera Indigo',     primary_color: '#4F46E5', gradient: 'linear-gradient(135deg, #4F46E5 0%, #1E1B4B 100%)', soft_bg: '#EEF2FF' },
  { name: 'Crimson Berry',      primary_color: '#BE123C', gradient: 'linear-gradient(135deg, #E11D48 0%, #4C0519 100%)', soft_bg: '#FFF1F2' },
])
```

### 3.2 `src/styles/main.css` (78 dòng)
- Dòng 1–2: `@import './tokens.css';` và `@import './components.css';`.
- Reset: `*, *::before, *::after { box-sizing: border-box; }`.
- **Dòng `px` duy nhất toàn `src/`:** `html { font-size: 14px; -webkit-text-size-adjust: 100%; margin: 0; padding: 0; }`.
- `body`: `margin: 0; padding: 0; font-size: 1rem; font-family: var(--font-sans); background: var(--bg-canvas); color: var(--text-primary); -webkit-font-smoothing: antialiased;`.
- `a { color: inherit; text-decoration: none; }` và `button, input, select, textarea { font-family: inherit; }`.
- Accessibility focus ring: `button:focus-visible, a:focus-visible, [role='tab']:focus-visible, .switch-toggle:focus-visible { outline: 0.1429rem solid var(--primary-600); outline-offset: 0.1429rem; }`.
- Reduced motion: `@media (prefers-reduced-motion: reduce)` đặt `--duration-*` về `0.01ms` và ép `animation-duration` / `transition-duration` `0.01ms !important`, `scroll-behavior: auto !important`.
- Scrollbar WebKit: `width/height: 0.5rem`, track `transparent`, thumb `var(--scrollbar-thumb)` bo tròn `var(--radius-full)`, hover `var(--scrollbar-thumb-hover)`.

---

## 4. Đặc tả Đầy đủ 8 Phần Utility Classes trong `src/styles/components.css` (1.474 dòng) `[VERIFIED]`

> Tất cả 8 phần sau **100% dùng `var(--...)` và `rem`**, không chứa mã màu thô hay `px`. Các class có ký hiệu `[TESTED]` bị `designSystem.test.js` kiểm tra trực tiếp.

### Phần 1 — Card & Tile System (dòng 3–149)
| Class | Đặc tả CSS thực tế |
| :--- | :--- |
| `.card` | `background: var(--bg-surface); border: 0.1429rem solid var(--border-subtle); border-radius: var(--radius-xl); box-shadow: var(--shadow-card)` |
| `.card-pad` / `.card-body` / `.card-body-flush` | Padding `var(--space-5)` (hoặc `0` với `-flush`) |
| `.card-header`, `.card-header-title-wrap`, `.card-header-icon`, `.card-header-copy`, `.card-title`, `.card-subtitle` | Flex `justify-content: space-between; padding: 0.9286rem var(--space-5); border-bottom: 0.0714rem solid var(--border-subtle)`; icon box `2.1429rem × 2.1429rem` bo `0.5714rem`; title `1.0357rem` bold `700`; subtitle `0.8571rem` muted |
| `.feature-card`, `.info-card`, `.reward-card` | `border: 0.1071rem solid var(--border-color); border-radius: var(--radius-xl); padding: var(--space-4); box-shadow: var(--shadow-card)` |
| `.product-card` | `border: 0.1071rem solid var(--border-color); border-radius: var(--radius-lg); padding: var(--space-3); box-shadow: var(--shadow-xs)`; hover `--primary-border` + `--shadow-sm`; active `scale(0.97)` |
| `.action-tile` | Flex column căn giữa, `min-height: 6.2857rem`, radius `--radius-xl`, bottom lip `0 0.2143rem 0 var(--alpha-ink-5)`; hover nâng `-0.1429rem` viền `--brand-primary`; active ấn `scale(0.96)` |
| `.empty-state-card` | Viền nét đứt `0.1071rem dashed var(--border-strong)`, radius `--radius-xl`, `padding: var(--space-6) var(--space-4)`, căn giữa |

### Phần 2 — Typography Helpers (dòng 150–194)
- `.tabular`: `font-variant-numeric: tabular-nums`
- `.mono`: `font-family: var(--font-mono); font-variant-numeric: tabular-nums`
- `.section-heading`: `font-size: var(--text-md); font-weight: 700; line-height: 1.4; letter-spacing: -0.01em`
- Màu chữ tiện ích: `.muted` (`--text-muted`), `.text-disabled` (`--text-disabled`), `.text-emerald` (`--emerald-600`), `.text-rose` (`--rose-600`), `.text-amber` (`--amber-600`), `.text-indigo` (`--primary-600`).

### Phần 3 — Button System (dòng 195–371 — dùng trong `/app` & Modal)
- Base `.btn`: `height: var(--control-height)` (`2.8571rem`), `padding: 0 1rem`, `border-radius: var(--radius-md)`, `font-size: 0.9286rem`, `font-weight: 700`, `border: 0.1071rem solid transparent`, `active`: `translateY(0.0714rem) scale(0.98)`, `disabled`: `opacity: 0.52`.
- Variants: `.btn-primary` (`--primary-600`, hover `700`), `.btn-brand` (`--brand-primary`, hover `brightness(1.06)`), `.btn-secondary` (`--bg-surface`, viền `--border-strong`), `.btn-outline` `[TESTED]` (viền `--primary-border`, chữ `--primary-600`), `.btn-ghost` `[TESTED]` (trong suốt, hover `--bg-subtle`), `.btn-icon` `[TESTED]` (vuông `var(--control-height)`), `.btn-danger` (`--rose-50`, chữ `--rose-600`, viền `--rose-border`), `.btn-emerald` (`--emerald-600`, chữ trắng).
- Sizes & States: `.btn-sm` (`--control-height-sm`), `.btn-lg` (`--control-height-lg`), `.btn-touch` (`--m-btn-h: 3.1429rem`), `.m-btn-sm` (`--m-btn-sm-h: 2.4286rem`), `.btn-tactile` (`--shadow-xs`), `.btn.is-loading` (tạo vòng xoay `::before` `1rem × 1rem` với `@keyframes btn-spin`).

### Phần 4 — Form Components & Switch (dòng 372–537)
- `.input`, `.select`, `.textarea`: `width: 100%`, `border: 0.1071rem solid var(--border-strong)`, `border-radius: var(--radius-md)`, `font-size: 0.9286rem`; `.input`/`.select` cao `var(--control-height)`; `.input-touch`/`.select-touch` cao `var(--control-height-touch)`; `.input-sm`/`.select-sm` cao `var(--control-height-sm)`; `.textarea` `min-height: 5.4286rem; resize: vertical`.
- Focus: `border-color: var(--primary-500); box-shadow: var(--shadow-focus-orange)`. Invalid (`.is-invalid`): `border-color: var(--rose-500); box-shadow: 0 0 0 0.2143rem var(--glow-rose-soft)`.
- `.field-label` (`0.8571rem`, bold `700`, margin-bottom `0.4286rem`), `.field-error` `[TESTED]` (`--text-xs`, `--rose-600`).
- `.check-field` / `.radio-field`: flex gap `0.5714rem`, input `1.2143rem × 1.2143rem` `accent-color: var(--primary-600)`.
- `.switch-toggle` `[TESTED]`: `width: 2.8571rem; height: 1.5714rem; border-radius: var(--radius-full); background: var(--border-strong)`; nút tròn `::after` `1.2857rem × 1.2857rem` trượt `translateX(1.2857rem)` khi `:checked` (nền `--primary-600`).

### Phần 5 — Mobile Customer App (`/app`) Primitives (dòng 538–732)
- `.m-seg` `[TESTED]` & `.m-seg-btn`: `display: grid; grid-auto-flow: column; grid-auto-columns: 1fr; height: 2.5714rem; padding: 0.1786rem; background: var(--bg-muted); border-radius: 0.6429rem`. Nút `.m-seg-btn` cao `2.2143rem`, khi `.active` nền `--bg-surface`, chữ `--text-primary`, `font-weight: 600`, `--shadow-xs`.
- `.m-list-card` `[TESTED]` & `.m-list-row`: Khối danh sách gộp nền `--bg-surface`, viền `0.0714rem solid var(--border-color)`, bo `0.8571rem`; mỗi hàng padding `0.8571rem 1rem` ngăn bởi `--border-subtle`.
- `.m-ticket` `[TESTED]`, `.m-ticket-top`, `.m-ticket-perf` `[TESTED]`, `.m-ticket-foot`: Cuống vé voucher với đường đục lỗ ngang `border-top: 0.0714rem dashed var(--border-color)` và 2 khuyết tròn `::before`/`::after` kích thước `1.0714rem × 1.0714rem` nền `var(--bg-subtle)` xoay `45deg` ở 2 cạnh trái/phải.
- `.m-pill-bar`, `.m-pill`, `.m-pill.active`, `.m-pill-count`: Thanh pill cuộn ngang cao `--control-height-md`, khi `.active` tô nền `--brand-primary` chữ trắng.
- `.m-coin-badge`: Pill hiển thị điểm thưởng nền `--coin-50`, viền `--coin-border`, chữ `--coin-700`, bold `800`.

### Phần 6 — Page, Filter, KPI, Banners, Data Table & Chips (dòng 733–1047)
- `.page-stack`: Flex column `gap: var(--space-4)`.
- `.filter-toolbar`, `.filter-group`, `.search-field` (`min-width: 15.7143rem; max-width: 25.7143rem`), `.action-row`.
- `.segmented-tabs` & `.seg-tab`: Thanh tab con nền `--bg-subtle`, viền `--border-color`, `.seg-tab.active` nền `--bg-surface` + `--shadow-xs`.
- `.kpi-grid` (`repeat(4, minmax(0, 1fr))`), `.kpi-card` / `.stat-card`, `.kpi-top`, `.kpi-label`, `.kpi-icon-box` (`2.4286rem`), `.kpi-value` (`1.7143rem` bold), `.kpi-meta`.
- Form grids: `.form-stack`, `.form-grid-2` (`repeat(2, minmax(0, 1fr))`), `.form-grid-auto` (`repeat(auto-fit, minmax(14.2857rem, 1fr))`), `.col-span-2`.
- `.status-banner` (`.success`, `.error`, `.warning`): Banner thông báo có viền và nền semantic (`--emerald-50` / `--rose-50` / `--amber-50`).
- `.data-table-wrap` (`overflow-x: auto`) + `.data-table` `[TESTED]` (**`min-width: 48.5714rem`**): `th` chữ hoa `0.8214rem` nền `--table-head-bg` viền đáy `0.1429rem`, `td` padding `0.8571rem 1.1429rem` `tabular-nums`, hover `--table-row-hover`, `.col-right`, `.col-idx` (`width: 3.4286rem`, mono), `.cell-primary`, `.cell-sub`.
- `.chip` (`.active` Foxgo orange, `.brand-active` white-label), `.empty-state`.

### Phần 7 — Foxgo Admin Tone Palette, Stat Cards, Quick Access, Filter Bar, Avatar & Page Transition (dòng 1048–1412)
- **8 Tone Classes:** `.tone--primary` `[TESTED]`, `.tone--success`, `.tone--warning`, `.tone--fox`, `.tone--danger`, `.tone--info`, `.tone--violet`, `.tone--neutral` (kèm override `html.dark .tone--*` cho chữ sáng hơn).
- **Foxgo Horizontal Stat Cards:**
  - `.fx-stat-grid` (4 cột) & `.fx-stat-grid.cols-3` (3 cột), `gap: 1rem`.
  - `.fx-stat-card` `[TESTED]`: flex row `align-items: center; gap: 1rem; padding: 1rem 1.1429rem; border: 0.1429rem solid var(--border-subtle); border-radius: var(--radius-xl); box-shadow: 0 0.2143rem 0 0 var(--border-subtle), var(--shadow-xs)`.
  - `.fx-stat-card--clickable`: hover viền `--primary-200`, gờ đáy `--primary-200`, nâng `-0.1429rem`.
  - Bên trong: `.fx-stat-icon` (`3rem × 3rem`, radius `0.8571rem`), `.fx-stat-body`, `.fx-stat-label` (`0.7857rem` uppercase), `.fx-stat-value` (`1.4286rem` bold `800` `tabular-nums`), `.fx-stat-sub` (`0.8214rem` muted).
- **Foxgo Quick Access Grid:**
  - `.fx-section-label`, `.fx-quick-grid` (`repeat(6, minmax(0, 1fr))`, gap `0.7143rem`), `.fx-quick-card` `[TESTED]` (flex row 1 dòng, viền `0.1429rem`, gờ đáy `0 0.2143rem 0 0 var(--border-subtle)`, hover `--primary-300`), `.fx-quick-icon` (`2.4286rem`), `.fx-quick-title` (`0.8929rem` bold), `.fx-quick-desc` (`0.7857rem`).
- **Foxgo Filter Bar & Avatar:**
  - `.fx-filter-bar` `[TESTED]`, `.fx-search-wrap` (`min-width: 15.7143rem; max-width: 24.2857rem`), `.fx-clear-btn`, `.fx-filter-reset`, `.fx-filter-count` (`margin-left: auto`).
  - `.fx-user-cell` (`gap: 0.7143rem; min-width: 10.5714rem`), `.fx-avatar` (`2.2857rem`), `.fx-avatar--sm` (`1.7143rem`), `.fx-avatar--lg` (`3.2857rem`).
- **Vue Page Transition:** `.fade-transform-enter-active` / `.fade-transform-leave-active` (`180ms ease`), enter từ `translateY(0.4286rem)`, leave tới `translateY(-0.2857rem)`.

### Phần 8 — Global Responsive Breakpoints trong `components.css` (dòng 1413–1474)
- `<= 80rem`: `.fx-quick-grid` → `3` cột.
- `<= 70rem`: `.kpi-grid`, `.fx-stat-grid`, `.fx-stat-grid.cols-3` → `2` cột.
- `<= 40rem`: `.kpi-grid` / `.fx-stat-grid` / `.cols-3` → `1` cột; `.fx-quick-grid` → `2` cột; `.fx-search-wrap` / `.search-field` → `100%`; `.fx-filter-count` → `margin-left: 0`; `.form-grid-2` → `1` cột; `.col-span-2` → `span 1`; `.card-header` / `.card-body` / `.card-pad` giảm padding về `--space-4`.

---

## 5. Cấu trúc Layout theo Từng Bề mặt UI `[VERIFIED]`

### 5.1 Thanh Hệ thống Trên cùng (`UnifiedWorkspaceBar.vue`)
- Chiều cao cố định `--sysbar-height: 3.1429rem` (44px), nền tối `--workspace-bar-bg` (`#18181b`), sticky `top: 0`, `z-index: 120`.
- Gồm 3 cụm: (Trái) Logo `PrimeraBrandMark` + `PrimeraLabs Loyalty` + bộ chuyển Tenant + nút `+`; (Giữa) 3 vai trò kèm phím tắt `1`/`2`/`3`; (Phải) Nút Zalo Hub, dropdown chọn Customer Persona (bao gồm Khách mới chưa đăng ký), nút `Split-View`, nút đổi `VI/EN`, nút Reset Demo.
- **Ẩn hoàn toàn** khi ở chế độ Zalo Mini App thật (`!nativeZalo`).

### 5.2 Khung SaaS Hợp nhất cho Admin Portal (`/portal`) & Mini POS (`/pos`)
Cả hai màn hình dùng chung `WorkspaceLayout.vue`:
- **`AppSidebar.vue`:** Rộng `--sidebar-width: 17.7143rem` (248px), thu gọn còn `--sidebar-collapsed-width: 4.8571rem` (68px). Hiển thị `PrimeraBrandMark` (`PL` + sao 4 cánh) + tên `PrimeraLabs Loyalty` + tên khu vực, nhóm menu theo `group`, nút thu gọn ở đáy.
- **`AppHeader.vue`:** Cao `--header-height: 4.1429rem` (58px), sticky dưới `sysbar`. Trái: nút menu mobile + nút thu gọn sidebar + Breadcrumb bấm về trang đầu; Phải: slot `#context` (Admin hiện Badge gói SaaS & số chi nhánh; POS hiện `VSelect` chọn chi nhánh), chuông `NotificationBellPanel` có hiệu ứng rung `bell-ring`, `VLanguage`, dropdown tài khoản chuyển nhanh vai trò. *(Không có nút Dark Mode.)*
- **`AppTagsView.vue`:** Cao `--tags-height: 2.7143rem` (38px), hiển thị các tab đã mở (ẩn khi `embedded` trong Split-View), tab đầu tiên là `affixKey` không cho đóng, có nút đóng các tab khác.
- **Main Content (`ws-main`):** Padding `--space-5`, chuyển trang mượt bằng `<transition name="fade-transform" mode="out-in">`. Mọi trang con đều bắt đầu bằng `<PageHeader>` và bố cục `<div class="page-stack">`.

### 5.3 Khung Customer Mini App (`/app` — `CustomerAppShell.vue`)
- **Desktop / Split-View / Live Preview:** Hiển thị khung mô phỏng iPhone Titanium (`28rem × 56.4286rem`; trong `previewMode` là `26.7143rem × 52.8571rem`), 3 nút cứng cạnh trái/phải, thanh trạng thái iOS với **Dynamic Island** (`7rem` mở rộng lên `15rem` khi có live toast), header kính mờ `zalo-topbar` (logo 2 chữ nền `--brand-primary`, lời chào + badge hạng, pill điểm + nút mở QR, capsule Zalo), vùng cuộn `phone-body` (`--mobile-canvas`), và **thanh điều hướng phẳng neo đáy `bottom-nav`** (`background: var(--bg-surface); border-top: 0.0714rem solid var(--border-color)`, 5 tab đều nhau: Trang chủ, Nhiệm vụ, Đổi quà, Ví quà + badge số lượng `RESERVED`, Lịch sử).
- **Native Zalo Mini App (`native-zalo`):** Gỡ khung Titanium, gỡ statusbar iOS & capsule giả, full `100%` chiều rộng & chiều cao viewport thiết bị thật.

---

## 6. Bảng Tổng hợp Responsive Breakpoints Toàn Dự án `[VERIFIED]`

| Breakpoint (`max-width`) | Tương đương (~px) | Hành vi Responsive thực tế trong source |
| :--- | :---: | :--- |
| `85rem` | ~1190px | `UnifiedWorkspaceBar` chuyển sang cuộn ngang 1 dòng (`flex-wrap: nowrap; overflow-x: auto`), ẩn keycap `1/2/3`. |
| `80rem` | ~1120px | `.fx-quick-grid` giảm từ 6 cột xuống 3 cột. |
| `72rem` | ~1008px | `PortalOverviewView` `.mid-grid` và `PortalWhiteLabelView` `.wl-split` thu về 1 cột dọc. |
| `70rem` | ~980px | `.kpi-grid`, `.fx-stat-grid` (và `.cols-3`) giảm xuống 2 cột; `SplitViewContainer` chuyển từ 2 cột (`28.8571rem 1fr`) sang 1 cột dọc. |
| `68rem` / `65rem` | ~952px / ~910px | `PortalPointsRulesView` `.rules-grid` (68rem) và `PosCheckoutView` `.checkout-grid` (65rem) chuyển từ 2 cột sang 1 cột dọc. |
| `60rem` | ~840px | `AppSidebar` (non-embedded) chuyển thành off-canvas drawer trượt từ trái (`z-index: 200`) kèm backdrop mờ; `AppHeader` hiện nút `mobile-menu-btn`, ẩn breadcrumb cha; `.ws-main` giảm padding còn `--space-3`. |
| `51.25rem` | ~718px | Form 3 cột (`PosShiftsView` `.open-shift-grid`) gộp thành 1 cột. |
| `45rem` | ~630px | `VLanguage` ẩn tên ngôn ngữ đầy đủ, hiển thị mã ngắn `VI` / `EN`. |
| `42.5rem` | ~595px | `AppHeader` ẩn `account-meta`, divider, chevron; `AppSidebar.embedded` cũng chuyển sang off-canvas drawer; `MerchantPortalShell` ẩn badge gói SaaS ở header; `MiniPosShell` co `VSelect` chi nhánh bằng `clamp(...)`. |
| `40rem` | ~560px | `.kpi-grid` / `.fx-stat-grid` xuống 1 cột; `.fx-quick-grid` xuống 2 cột; `.form-grid-2` xuống 1 cột; `BaseModal` biến thành Bottom Sheet neo đáy màn hình (`max-height: 92dvh`, bo góc trên); `BaseToastStack` giãn full ngang top; `NotificationBellPanel` ghim `position: fixed` full ngang. |
| `32.5rem` | ~455px | `BasePagination` căn giữa và wrap nút trang. |
| `30rem` | ~420px | `AppHeader` ẩn breadcrumb; `VLanguage` ẩn mũi tên chevron. |
| `22.4375rem` | ~314px | `HomeTab` `.quick-grid` giảm từ 4 nút xuống lưới 2×2. |

---

## 7. Chuẩn Trạng thái UI & Accessibility `[VERIFIED]`

- **Loading / Empty / Error chuẩn hóa:**
  - Desktop (`/portal`, `/pos`): Dùng `AsyncStateBlock.vue` với `role="status"` (loading), `role="alert"` + nút Thử lại (error), và hộp trống (empty).
  - Mobile (`/app`): Dùng `BaseSkeleton.vue` shimmer đúng hình dạng (`card`, `pass`, `tiles`, `qr`, `ticket`, `list`) khi đang tải, và `AsyncStateBlock compact` khi lỗi/trống.
- **Accessibility:**
  - Bắt buộc `:focus-visible` với viền cam `0.1429rem solid var(--primary-600)` (`main.css`).
  - Hỗ trợ `@media (prefers-reduced-motion: reduce)` vô hiệu hóa toàn bộ transition/animation và tắt hiệu ứng `useCountUp`.
  - Modal/BottomSheet dùng `role="dialog"`, `aria-modal="true"`, tự động focus khi mở, đóng bằng phím `Escape` và trả focus về phần tử trước đó khi đóng.
  - Navigation dùng `aria-current="page"`, dropdown tìm kiếm dùng `role="combobox"` + `role="listbox"` + `role="option"` hỗ trợ mũi tên `ArrowUp`/`ArrowDown`/`Enter`/`Escape`.
- **Bảng dữ liệu thương mại (`.data-table`):** Luôn bọc trong `.data-table-wrap` (`overflow-x: auto`), `min-width: 48.5714rem`, cột số căn phải `.col-right`, cột STT `.col-idx`, ô người dùng `.fx-user-cell` + `.fx-avatar`.
