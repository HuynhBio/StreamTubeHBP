# Đặc tả Kỹ thuật Thiết kế lại UI — Stream Tube Desktop (5-Preset GPUI System)

Tài liệu này mô tả chi tiết hệ thống giao diện đa phong cách (**5 UI Presets**) cho **Stream Tube Desktop** (`Rust 2024` / `gpui-kit 0.10.0`), đảm bảo **100% tương thích GPUI** (không dùng `backdrop-filter: blur`, tôn trọng `SlotFollower`/`PageClip`, hỗ trợ `ui_scale` bằng `rems`, giữ nguyên 7 màu nhấn `assets/accent/*`, RTL và 51 phím tắt).

---

## 1. Nguyên tắc & Ràng buộc Kỹ thuật Bắt buộc (GPUI Guardrails)

1. **Không dùng hiệu ứng làm mờ nền (No Blur):** Mọi popover, context menu, dropdown, mini-player và overlay trên video phải dùng nền màu đặc độ mờ cao (`surface_overlay`, alpha `0.96–0.98`) kết hợp viền mảnh `1px` (`border_strong`).
2. **Bảo toàn kiến trúc Video (`SlotFollower` / `PageClip`):** Tuyệt đối không đưa `RenderImage` của `libmpv` vào cây element thông thường. Mọi layout mới của `Watch`, `Shorts`, `Music Now Playing` và `Mini-player` phải giữ nguyên `PlayerSlot`, `MiniSlot`, `PageClip` và z-order overlay (`deferred().with_priority(...)` + `occlude()`).
3. **Màu SVG tường minh:** Mọi `svg()` trong GPUI phải gán `.text_color(...)` rõ ràng (không kế thừa màu từ phần tử cha).
4. **Chuẩn hóa đơn vị `rems()`:** Toàn bộ khoảng cách, bo góc, cỡ chữ và chiều cao thanh điều khiển mới ưu tiên dùng `rems(...)` (trừ viền `px(1.)` và vạch chỉ thị `px(3.)`) để co giãn đồng đều theo `Settings.ui_scale`.
5. **Không chạm vào `vendor/` và không gọi I/O đồng bộ trong `render()`:** Giữ nguyên 5 crate patch trong `vendor/`, giữ cơ chế chạy tác vụ nền qua `ui::blocking` và giữ cách ly Ẩn danh 2 tầng (toàn cục + theo tab).

---

## 2. Hệ thống 5 Phong cách Giao diện (`UiStyle`)

Thêm trường mới vào `Settings` (`src/store/settings.rs` hoặc struct `Settings` hiện tại) với giá trị mặc định là `Obsidian`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiStyle {
    #[default]
    Obsidian,   // 1. Obsidian Native (Phân tầng 4 lớp kiểu Linear/Zed)
    Cinema,     // 2. Cinema Velvet (AMOLED đen sâu, Rail mặc định, thẻ lớn)
    Bento,      // 3. Bento Studio (Đảo nổi bo 16px, khe hở 8px, thẻ nổi khối)
    Tiling,     // 4. Tiling Minimal (Góc sắc 2-4px, mật độ cao, Mono meta, Status Bar)
    Editorial,  // 5. Warm Editorial (Tông ấm Espresso/Paper, viền ấm áp)
}
```

### 2.1. Bảng Màu Phân tầng 4 Cấp độ (Surface Elevation Tokens)

Nâng cấp `Pal` trong `src/ui/mod.rs` để cung cấp đầy đủ các token bề mặt và viền theo `(UiStyle, ThemeMode)`:

| Token | Obsidian (Dark / Light) | Cinema (Dark / Light) | Bento (Dark / Light) | Tiling (Dark / Light) | Editorial (Dark / Light) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `shell_bg` | `#0B0C0E` / `#F4F5F7` | `#050507` / `#F3F3F7` | `#090A0D` / `#E4E7EE` | `#0D0E11` / `#ECEEF0` | `#13110F` / `#F6F3EE` |
| `canvas` | `#0B0C0E` / `#F4F5F7` | `#050507` / `#F3F3F7` | `#12141A` / `#FFFFFF` | `#0D0E11` / `#F8F9FA` | `#13110F` / `#F6F3EE` |
| `surface_1` | `#111216` / `#FFFFFF` | `#0A0A0E` / `#FAFAFC` | `#12141A` / `#FFFFFF` | `#111317` / `#F1F3F5` | `#1B1815` / `#EFECE5` |
| `surface_2` | `#17191E` / `#FFFFFF` | `#111118` / `#FFFFFF` | `#1A1D26` / `#F4F6FA` | `#16181D` / `#FFFFFF` | `#24201C` / `#FFFFFF` |
| `surface_3` | `#1F2229` / `#ECEEF2` | `#1A1A24` / `#EAEAEE` | `#232734` / `#E9ECF3` | `#1E2128` / `#E6E9ED` | `#2E2924` / `#E6E1D7` |
| `surface_overlay` | `rgba(28,31,38,0.96)` / `rgba(255,255,255,0.97)` | `rgba(17,17,24,0.96)` / `rgba(255,255,255,0.97)` | `rgba(26,29,38,0.96)` / `rgba(255,255,255,0.97)` | `rgba(22,24,29,0.97)` / `rgba(255,255,255,0.98)` | `rgba(36,32,28,0.96)` / `rgba(255,255,255,0.97)` |
| `border_subtle` | `white 6%` / `black 7%` | `white 5%` / `black 7%` | `white 7%` / `slate 8%` | `white 9%` / `black 11%` | `warm 8%` / `brown 9%` |
| `border_strong` | `white 13%` / `black 14%` | `white 11%` / `black 14%` | `white 14%` / `slate 15%` | `white 18%` / `black 22%` | `warm 16%` / `brown 18%` |
| `text_primary` | `#F3F4F6` / `#111827` | `#FAFAFC` / `#0D0D14` | `#F4F5F8` / `#0F172A` | `#E6E8EC` / `#14171A` | `#F2ECE4` / `#1F1A14` |
| `text_secondary` | `#9BA1A6` / `#4B5563` | `#9898A6` / `#4E4E60` | `#9CA3B2` / `#475569` | `#8F96A3` / `#495057` | `#B5AA9C` / `#5C5246` |
| `text_muted` | `#6B7280` / `#9CA3AF` | `#5E5E6E` / `#8C8C9E` | `#687082` / `#94A3B8` | `#5C6370` / `#868E96` | `#7C7266` / `#93887A` |

* **Màu nhấn (Accent):** Giữ nguyên 7 mã màu hiện có (`#ff0033`, `#f0307e`, `#ab47bc`, `#3ea6ff`, `#00bfa5`, `#2ba640`, `#ffa000`). Sinh tự động 2 token phái sinh trong `Pal`:
  * `accent_soft`: `accent` với `alpha = 0.14` (dùng làm nền mục active trong Sidebar/Settings).
  * `accent_border`: `accent` với `alpha = 0.50` (dùng làm viền focus/hover nổi bật).

### 2.2. Bảng Hình học & Mật độ (`UiMetrics` trong `Pal`)

| Token | Obsidian | Cinema | Bento | Tiling | Editorial |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `shell_pad` | `0px` | `0px` | `8px` (`0.5rem`) | `0px` | `0px` |
| `shell_gap` | `0px` | `0px` | `8px` (`0.5rem`) | `0px` | `0px` |
| `radius_shell` | `0px` | `0px` | `16px` (`1.0rem`) | `0px` | `0px` |
| `radius_card` | `12px` (`0.75rem`) | `14px` (`0.875rem`) | `16px` (`1.0rem`) | `4px` (`0.25rem`) | `10px` (`0.625rem`) |
| `radius_control` | `8px` (`0.5rem`) | `10px` (`0.625rem`) | `12px` (`0.75rem`) | `3px` (`0.2rem`) | `8px` (`0.5rem`) |
| `grid_gap` | `14px` | `20px` | `16px` | `8px` | `18px` |
| `grid_col_offset` | `0` (4 cột @ XL) | `-1` (3 cột lớn @ XL) | `0` (4 cột @ XL) | `+1` (5 cột @ XL) | `0` (4 cột @ XL) |
| `show_status_bar` | `false` | `false` | `false` | `true` (24px đáy) | `false` |
| `card_always_surface` | `false` (Hover card) | `false` (Hover + accent border) | `true` (Nổi khối sẵn) | `true` (Khung viền sắc) | `false` (Hover card) |

---

## 3. Đặc tả Chi tiết Từng Khu vực Giao diện

### 3.1. Shell, Tab Bar & Topbar (`src/ui/app.rs`)
* **Shell Container:** Bao toàn bộ cửa sổ bằng nền `pal.shell_bg`, padding `pal.metrics.shell_pad`, gap `pal.metrics.shell_gap`. Ở chế độ **Bento**, Topbar, Sidebar và Main Viewport đều có `.rounded(pal.metrics.radius_shell)` và `.border_1().border_color(pal.border_subtle)`.
* **Floating Pill Tab Bar (cao `38px`):**
  * Các tab dùng kiểu viên thuốc (`rounded_full()` hoặc `radius_control` ở Tiling), tab active có nền `surface_2` + viền `border_strong` + chấm màu `accent`.
  * Tab ẩn danh giữ viền tím `#a855f7` (`alpha 0.45`) + nền tím mờ `alpha 0.14`.
* **Topbar (cao `48px`, nền `surface_1`):**
  * **Cụm trái tinh gọn:** `[Menu ☰] [←] [→] [↻] [+] [Logo Stream Tube]`.
  * Gom các nút phụ (*Tab mới, Tab ẩn danh, Cửa sổ mới, Mở link YouTube*) vào menu thả xuống của nút **`+`** (kèm hiển thị phím tắt `Ctrl+T`, `Ctrl+Shift+N`, `Ctrl+N`, `Ctrl+O`). Giữ cơ chế overflow `⋮` khi cửa sổ hẹp.
  * **Ô tìm kiếm giữa (Command Bar):** Nền `surface_2`, viền `border_subtle` (đổi sang `accent` khi focus), bo góc `radius_control`, hiển thị badge phím tắt `/` ở góc phải.
* **Tiling Status Bar (chỉ hiện khi `UiStyle::Tiling`):** Thanh cao `24px` ở đáy `Shell`, nền `surface_1`, viền trên `border_subtle`, hiển thị: trạng thái mạng (`● ONLINE` / `● OFFLINE`), dung lượng trống ổ đĩa offline, và gợi ý phím tắt nhanh (`/`, `Ctrl+B`, `F`, `T`).

### 3.2. Sidebar (`src/ui/app.rs`)
* Nền `surface_1`, viền phải `border_subtle`.
* Mục đang chọn (`active`): nền `accent_soft`, chữ `text_primary` đậm, icon màu `accent`, và **vạch chỉ thị dọc (indicator pill)** rộng `3px` cao `18px` sát mép trái màu `accent`.
* Trạng thái thu gọn (Rail `88px`): căn giữa icon, chữ `10px` 1 dòng cắt gọn (`truncate`), ẩn các mục danh sách dài (*Kênh yêu thích, Kênh đăng ký*).
* Ở phong cách **Cinema**, mặc định ưu tiên trạng thái Rail (vẫn cho người dùng bấm `Ctrl+B` để mở rộng).

### 3.3. Video Cards & AI Detection Pill (`src/ui/cards.rs`)
* **Hover Card:** Ở `Obsidian`/`Cinema`/`Editorial`, thẻ mặc định trong suốt (`border_transparent`), khi hover đổi nền sang `surface_2` + viền `border_subtle` (riêng `Cinema` dùng `accent_border`). Ở `Bento`/`Tiling`, thẻ có sẵn nền và viền.
* **Nhãn AI tinh tế (`# Có dùng AI` / `# Nghi AI`):**
  * Thay badge xanh/vàng đặc cũ bằng Pill nền tối `rgba(15, 17, 22, 0.90)`, chữ `#F3F4F6` `11px`, có chấm tròn `6px` + viền mảnh `1px`:
    * Đã xác nhận AI: chấm & viền `#3ea6ff` (`alpha 0.55`).
    * Nghi ngờ AI: chấm & viền `#ffa000` (`alpha 0.60`).
* **Tính lại chiều cao hàng ảo hóa (`FeedRow`, `SearchRow`):** Cập nhật ước lượng chiều cao thẻ khớp với padding mới (`+8px` trên/dưới) và `grid_col_offset` theo từng `UiStyle`.

### 3.4. Các Trang Chuyên biệt (`src/ui/pages/*.rs`)
* **Shorts (`pages/shorts.rs`):**
  * Chuyển sang bố cục **trung tâm khép kín**: khung `player_slot` 9:16 ở giữa, thanh nút hành động (Thích, Không thích, Bình luận, Chia sẻ, Tự lướt, Mở video) đặt sát cạnh phải khung video.
  * Thông tin kênh (Avatar, tên kênh, nút Đăng ký, tiêu đề, lượt xem) neo gọn vào cạnh dưới khung video trên lớp nền gradient tối (không đẩy trôi dạt sang góc dưới bên trái màn hình).
  * Panel bình luận mở trượt ngay cạnh phải thanh nút hành động với nền `surface_2`, viền `border_strong`.
* **Playlist / Video đã thích (`pages/playlist.rs`):**
  * Cột trái là thẻ tổng quan sticky (`surface_2`, viền `border_subtle`, bo `radius_card`), phần đầu có dải gradient nhẹ tông màu trầm.
  * Nút `Phát tất cả` dùng Primary (`bg: accent`, chữ trắng), nút `Trộn bài` dùng Secondary (`bg: surface_3`, viền `border_strong`).
* **Video Offline (`pages/offline.rs`):**
  * Thẻ `Quản lý dung lượng` dùng `surface_2`, thanh tiến trình nâng độ dày lên `12px` bo tròn, phân đoạn màu rõ ràng (Xanh lá = Video offline, Xanh dương = Dữ liệu khác, Nền `surface_3` = Trống) khớp với 4 thẻ thống kê con nền `canvas` bên dưới.
* **Cài đặt (`pages/settings.rs`):**
  * Cột trái 8 mục cố định dạng Sticky, mục active dùng `accent_soft` + icon `accent`.
  * Bổ sung mục chọn **Phong cách giao diện (`UiStyle`)** gồm 5 nút chọn (*Obsidian, Cinema, Bento, Tiling, Editorial*) ngay phía trên mục chọn Giao diện (Tối/Sáng/Hệ thống) trong tab *Chung & Giao diện*.
  * Các nhóm cài đặt bên phải bọc trong thẻ `surface_2` viền `border_subtle`, các dòng ngăn cách nhau bởi đường kẻ `1px` `border_subtle`.

### 3.5. Player Overlays, Mini-Player & Popovers (`src/player/view.rs`, `src/ui/app.rs`)
* Đồng bộ toàn bộ 20 menu bánh răng, `dl_panel`, `OpenMenu`, `translate_popup`, `Dialog` và `Toasts` sang dùng `pal.surface_overlay` + `pal.border_strong` + `pal.metrics.radius_card`.
* Đảm bảo `Mini-player` dùng viền `border_strong`, thanh tiến trình `accent` cao `3px` và giữ nguyên cơ chế kéo `MiniDrag` + `MiniSlot`.