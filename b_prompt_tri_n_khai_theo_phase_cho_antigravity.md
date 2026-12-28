# Bộ Prompt Triển khai UI Redesign theo Phase (Antigravity)

> **Hướng dẫn sử dụng:**
> 1. Lưu file `STREAMTUBE_UI_SPEC.md` vào thư mục gốc của dự án (cùng cấp với `Cargo.toml`).
> 2. Chạy lần lượt từ **Phase 1 → Phase 5** trong Antigravity.
> 3. Sau mỗi Phase, chạy `cargo check` (và chạy thử app) để xác nhận không lỗi biên dịch hoặc vỡ layout trước khi sang Phase tiếp theo.

---

## PHASE 1: Hệ thống Design Tokens & 5 Phong cách (`UiStyle`)

```text
Hãy đọc file `STREAMTUBE_UI_SPEC.md` (Mục 1 và Mục 2) và triển khai Phase 1: Nâng cấp hệ thống Design Tokens & hỗ trợ 5 phong cách giao diện (`UiStyle`).

Phạm vi công việc:
1. Trong module cài đặt (`Settings` / `src/store/`):
   - Thêm enum `UiStyle` với 5 biến thể: `Obsidian` (mặc định), `Cinema`, `Bento`, `Tiling`, `Editorial` (hỗ trợ Serialize/Deserialize với `#[serde(default)]` để tương thích dữ liệu cũ).
   - Thêm trường `pub ui_style: UiStyle` vào `Settings`.
2. Trong `src/ui/mod.rs`:
   - Thêm struct `UiMetrics` vào `Pal` chứa các thông số hình học (`shell_pad`, `shell_gap`, `radius_shell`, `radius_card`, `radius_control`, `grid_gap`, `grid_col_offset`, `show_status_bar`, `card_always_surface`).
   - Mở rộng `Pal` với đầy đủ các màu phân tầng 4 cấp độ (`shell_bg`, `canvas`, `surface_1`, `surface_2`, `surface_3`, `surface_overlay`, `border_subtle`, `border_strong`, `text_primary`, `text_secondary`, `text_muted`) và 2 màu phái sinh từ accent (`accent_soft` alpha 0.14, `accent_border` alpha 0.50).
   - Giữ lại (hoặc ánh xạ tương thích ngược) các tên trường cũ của `Pal` để không làm gãy code ở các file chưa refactor trong Phase này.
   - Đọc `settings.ui_style` trong `apply_theme` / khởi tạo `Pal` để áp đúng bảng màu & `UiMetrics` cho cả Dark và Light mode.

Ràng buộc:
- Không thay đổi cấu trúc `assets/accent/*`, không sửa `vendor/`.
- Chạy `cargo check` và đảm bảo không có lỗi biên dịch.
```

---

## PHASE 2: Khung Shell, Topbar tinh gọn, Floating Pill Tabs, Sidebar & Tiling Status Bar

```text
Hãy đọc `STREAMTUBE_UI_SPEC.md` (Mục 3.1 và 3.2) và triển khai Phase 2 trong `src/ui/app.rs` (và các helper liên quan nếu có).

Phạm vi công việc:
1. Khung `Shell` & `AppView`:
   - Áp dụng `pal.shell_bg`, `pal.metrics.shell_pad`, `pal.metrics.shell_gap` cho khung ứng dụng.
   - Khi `UiStyle::Bento`, áp dụng bo góc `pal.metrics.radius_shell` và viền `1px` `pal.border_subtle` cho Topbar, Sidebar và vùng nội dung chính.
2. Tab Bar:
   - Thiết kế lại các tab thành dạng Floating Pill Tabs (`rounded_full()` hoặc `radius_control` với `Tiling`), tab active dùng `surface_2` + viền `border_strong` + chấm tròn `accent`. Giữ nguyên viền tím `#a855f7` cho tab ẩn danh và toàn bộ logic kéo-thả tách/gộp tab (`TabDragIntent`).
3. Topbar (`48px`, nền `surface_1`):
   - Tinh gọn cụm bên trái thành: `[Menu] [Back] [Forward] [Refresh] [Quick Action +] [Logo]`.
   - Gom các hành động `New tab`, `New incognito tab`, `New window`, `Open YouTube link` vào menu thả xuống của nút `+` (giữ nguyên toàn bộ phím tắt và cơ chế overflow `⋮` khi cửa sổ hẹp).
   - Nâng cấp ô tìm kiếm thành kiểu Command Bar (`surface_2`, viền `border_subtle`, viền `accent` khi focus, bo góc `radius_control`, có nhãn phím tắt `/` ở bên phải).
4. Sidebar:
   - Nền `surface_1`, viền phải `border_subtle`.
   - Mục active dùng nền `accent_soft`, icon màu `accent`, và thêm vạch chỉ thị dọc rộng `3px` màu `accent` ở mép trái.
   - Ở chế độ `UiStyle::Cinema`, mặc định thu gọn Sidebar dạng Rail `88px` (vẫn cho phép toggle bằng `Ctrl+B` hoặc nút Menu).
5. Tiling Status Bar:
   - Khi `pal.metrics.show_status_bar == true` (`UiStyle::Tiling`), render thêm thanh Status Bar cao `24px` ở đáy `Shell` hiển thị trạng thái mạng (`NetworkStatus`), dung lượng đĩa offline và gợi ý phím tắt nhanh.

Ràng buộc:
- Tuyệt đối giữ nguyên cơ chế `SlotFollower`, `PlayerSlot`, `MiniSlot`, `PageClip`, `topbar_drag` và z-order của Drawer/Dialog/Menu.
- Mọi `svg()` phải gán `.text_color(...)` tường minh.
- Chạy `cargo check` để xác nhận sạch lỗi.
```

---

## PHASE 3: Video Hover Cards, Nhãn AI tinh tế & Lưới thích ứng theo `UiStyle`

```text
Hãy đọc `STREAMTUBE_UI_SPEC.md` (Mục 3.3) và triển khai Phase 3 trong `src/ui/cards.rs` cùng các trang sử dụng lưới thẻ (`pages/home.rs`, `pages/search.rs`, `pages/channel.rs`, `pages/subscriptions.rs`).

Phạm vi công việc:
1. Video Card (`src/ui/cards.rs`):
   - Nâng cấp thẻ video sang phong cách Hover Card:
     - Với `Obsidian` / `Editorial`: mặc định nền trong suốt, khi hover chuyển sang `surface_2` + viền `border_subtle` + bo góc `radius_card`.
     - Với `Cinema`: khi hover dùng `surface_2` + viền `accent_border`.
     - Với `Bento` / `Tiling`: luôn hiển thị nền (`surface_2` cho Bento, `surface_1` cho Tiling) và viền `border_subtle`.
   - Căn chỉnh lại typography thẻ: tiêu đề rõ nét (tối đa 2 dòng), tên kênh & lượt xem dùng `text_secondary`.
2. Nhãn phát hiện AI (`# Có dùng AI` / `# Nghi AI`):
   - Thay thế badge màu đặc cũ bằng Pill nền tối độ mờ cao (`rgba(15, 17, 22, 0.90)`), chữ sáng, chấm tròn `6px` + viền `1px` màu xanh dương (`#3ea6ff` 55%) cho AI đã xác nhận hoặc vàng (`#ffa000` 60%) cho Nghi AI.
3. Lưới responsive & Ảo hóa danh sách:
   - Cập nhật `cards::grid_columns` để cộng thêm `pal.metrics.grid_col_offset` (Cinema: -1 cột lớn hơn, Tiling: +1 cột dày hơn, giới hạn tối thiểu 1 cột).
   - Cập nhật `grid_gap` theo `pal.metrics.grid_gap` và điều chỉnh lại chiều cao ước lượng hàng ảo hóa (`FeedRow`, `SearchRow`, `SubscriptionRow`) để không bị giật khi cuộn mượt (`PageScroll`).

Ràng buộc:
- Giữ nguyên toàn bộ tính năng hover preview (`PreviewView`), context menu chuột phải và đồng bộ tiến độ đã xem (`Watched`).
- Chạy `cargo check` để xác nhận không có lỗi.
```

---

## PHASE 4: Lột xác Trang Shorts, Playlist, Video Offline & Cài đặt

```text
Hãy đọc `STREAMTUBE_UI_SPEC.md` (Mục 3.4) và triển khai Phase 4 trên 4 trang: `pages/shorts.rs`, `pages/playlist.rs`, `pages/offline.rs` và `pages/settings.rs`.

Phạm vi công việc:
1. `src/ui/pages/shorts.rs`:
   - Chuyển sang bố cục trung tâm khép kín: giữ `player_slot` 9:16 ở chính giữa, đặt cột nút hành động sát cạnh phải khung video.
   - Đưa thông tin kênh (Avatar, tên kênh, nút Đăng ký, tiêu đề, lượt xem) vào vùng cạnh dưới khung video với nền gradient tối (không để trôi dạt ở góc dưới bên trái màn hình).
   - Panel bình luận trượt cạnh dùng nền `surface_2`, viền `border_strong`, bo góc `radius_card`.
2. `src/ui/pages/playlist.rs`:
   - Cột thông tin Playlist bên trái dùng thẻ `surface_2`, viền `border_subtle`, bo `radius_card`.
   - Phân cấp rõ nút Primary (`Phát tất cả`: nền `accent`, chữ trắng) và Secondary (`Trộn bài`: nền `surface_3`, viền `border_strong`).
3. `src/ui/pages/offline.rs`:
   - Thẻ `Quản lý dung lượng` dùng `surface_2` viền `border_subtle`; tăng độ dày thanh tiến trình lên `12px` bo tròn với màu phân đoạn khớp 4 thẻ con (`canvas`, viền `border_subtle`).
4. `src/ui/pages/settings.rs`:
   - Cột danh mục 8 mục bên trái cố định dạng Sticky, mục đang chọn dùng `accent_soft` + icon `accent`.
   - Thêm hàng cài đặt **"Phong cách giao diện"** cho phép chọn trực tiếp 5 `UiStyle` (`Obsidian`, `Cinema`, `Bento`, `Tiling`, `Editorial`) trong mục *Chung & Giao diện* (kèm khóa dịch `i18n` tiếng Việt & tiếng Anh, hoặc fallback an toàn).
   - Các nhóm cài đặt bên phải dùng thẻ `surface_2`, viền `border_subtle`, đường phân cách `1px` `border_subtle`.

Ràng buộc:
- Không làm hỏng cơ chế `player_slot` trong Shorts hoặc `dd_overlay` dropdown nổi trong Settings.
- Chạy `cargo check` để xác nhận sạch lỗi.
```

---

## PHASE 5: Đồng bộ Player Overlays, Popovers, Mini-Player & Kiểm tra Toàn diện

```text
Hãy đọc `STREAMTUBE_UI_SPEC.md` (Mục 3.5) và triển khai Phase 5: Đồng bộ lớp phủ & kiểm tra toàn diện.

Phạm vi công việc:
1. Đồng bộ toàn bộ lớp nổi trong `src/player/view.rs` (20 menu bánh răng, Stats for nerds, thông báo SponsorBlock) và `src/ui/app.rs` (`dl_panel`, `OpenMenu`, `translate_popup`, 6 `Dialog`, `Toasts`, `render_mini_player`):
   - Dùng thống nhất `pal.surface_overlay`, `pal.border_strong`, `pal.metrics.radius_card` / `radius_control`.
   - Không sử dụng bất kỳ hiệu ứng blur nào.
2. Rà soát & sửa lỗi hiển thị:
   - Kiểm tra tất cả `svg()` mới/đã sửa đều có `.text_color(...)` tường minh.
   - Kiểm tra chuyển đổi qua lại giữa cả 5 `UiStyle` x 2 chế độ Dark/Light x 7 màu nhấn không gây panic hoặc lệch z-order đè lên `PlayerSlot`.
   - Kiểm tra `ui_scale` ở 90%, 100%, 110% không bị tràn chữ hay cắt nút.
3. Chạy `cargo check` và `cargo test` (nếu có) rồi tóm tắt ngắn gọn các file đã thay đổi.
```