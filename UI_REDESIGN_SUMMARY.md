# Tóm tắt kiến trúc UI — Stream Tube Desktop (`HuynhBioPatch-0.0.2`)

Tài liệu tóm tắt cấu trúc giao diện hiện tại để làm đầu vào cho việc thiết kế lại UI (UI Redesign), tập trung vào kiến trúc, danh mục thành phần, gắn kết backend và các ràng buộc kỹ thuật.

---

## 1. Framework UI, phiên bản & thư viện giao diện

### Core UI Framework
- **Ngôn ngữ / Edition**: Rust (`edition = "2024"`).
- **Framework chính**: **GPUI** thông qua bộ `gpui-kit` (GPU-accelerated retained/immediate hybrid desktop UI, không dùng WebView/HTML/CSS):
  - `gpui-kit` `0.10.0` (facade chính)
  - `gpui-component` `0.10.0` (dùng chủ yếu `Theme`, `Input` / `InputState`, `Tooltip`, `Scrollbar`)
  - `gpui-base` `0.10.0`, `gpui-kit-assets` `0.10.0` (bộ icon Lucide nhúng sẵn)
  - `gpui-pre` `0.3.12` cùng các backend `gpui-pre-windows`, `gpui-pre-wgpu`, `gpui-pre-linux`, `gpui-pre-platform`, `gpui-pre-http-client` (`0.3.12`)

### Các crate được patch cục bộ (`[patch.crates-io]` trong `vendor/`)
- `vendor/gpui-pre`: sửa hướng cử chỉ chạm (touch pan axis).
- `vendor/gpui-pre-windows`: sửa thứ tự glyph RTL (DirectWrite) cho tiếng Ả Rập/Do Thái.
- `vendor/gpui-pre-wgpu`: sửa thứ tự glyph RTL cho `cosmic-text`.
- `vendor/gpui-pre-linux`: bổ sung `wl_touch` trên Wayland.
- `vendor/xim-ctext`: giải mã compound text không phải UTF-8 tránh crash IME trên Linux.

### Thư viện đồ họa, media, i18n & tích hợp OS liên quan đến UI
| Nhóm | Thư viện & Phiên bản (`Cargo.lock`) | Vai trò trong UI |
|---|---|---|
| Ảnh & SVG | `image 0.25.10`, `resvg` / `usvg` (`0.45.1`, `0.46.0`), `rust-embed 8.14.0` | Giải mã thumbnail/avatar/GIF động, vẽ SVG icon & logo |
| Video surface | `libloading 0.9` + `libmpv` (Software Render API) | Render khung hình video BGRA thành `RenderImage` của GPUI |
| Văn bản & Unicode | `unicode-linebreak 0.1.5`, `unicode-segmentation 1.13.3` | Ngắt dòng, chọn văn bản (`selectable_text`), đo ký tự |
| Đa ngôn ngữ (i18n) | `rust-i18n 4.2.4` | 16 ngôn ngữ (`en` + 15 tệp JSON trong `src/i18n/locales/`, 1.248 khóa) |
| Tương tác OS | `raw-window-handle 0.6.2`, `open 5.4.5` | Handle cửa sổ gốc (PiP, tray, idle inhibit), mở URL/thư mục |
| Windows | `windows 0.62.2` | Custom titlebar drag, PiP move/resize (`WM_NCLBUTTONDOWN`), System Tray, SMTC media controls, Display Power Request |
| Linux | `wayland-client 0.31`, `wayland-protocols 0.32`, `x11rb 0.13.2`, `zbus 5` | Idle inhibit Wayland/X11, MPRIS D-Bus media controls, phát hiện cửa sổ bị che |

---

## 2. Cây thư mục các file liên quan đến UI / Theme

```text
Stream-Tube-Desktop/
├── assets/
│   ├── logo.svg, logo.png, streamtube.ico, streamtube.rc   # Nhận diện thương hiệu & icon app
│   └── accent/                                             # 7 bộ icon theo màu nhấn (.ico & .png)
│       └── {ff0033, f0307e, ab47bc, 3ea6ff, 00bfa5, 2ba640, ffa000}
├── vendor/                                                 # 5 crate GPUI/XIM đã patch cục bộ
├── src/
│   ├── assets.rs                      (41 dòng)            # AssetSource: Lucide + 9 SVG bổ sung + logo động theo accent
│   ├── i18n.rs                        (312 dòng)           # Quản lý ngôn ngữ & định dạng chuỗi
│   ├── i18n/locales/*.json            (15 tệp)             # Bản dịch (ar, az, de, es-419, fr, ja, kk, pl, pt, ru, tr, uk, vi, zh-CN, zh-TW)
│   ├── shortcuts.rs                   (735 dòng)           # Định nghĩa 51 Action phím tắt, chuẩn hóa & xử lý xung đột
│   ├── tray.rs                        (160 dòng)           # Khay hệ thống (Windows) & cập nhật icon menu (Linux)
│   ├── idle_inhibit.rs                (402 dòng)           # Chống tắt màn hình theo trạng thái phát từng cửa sổ
│   ├── display.rs                     (82 dòng)            # Phát hiện & dự phòng Wayland/X11 trên Linux
│   ├── player/
│   │   ├── view.rs                    (4.798 dòng)         # Toàn bộ UI trình phát (video, controls, 20 menu, stats, overlay)
│   │   ├── controller.rs              (4.414 dòng)         # State & logic điều khiển phát (`Player`, `PlayerHandle`)
│   │   ├── preview.rs                 (454 dòng)           # Trình phát xem trước khi hover thumbnail (`PreviewView`)
│   │   ├── aspect.rs                                       # Tỷ lệ khung hình / zoom / crop
│   │   └── captions.rs                                     # Chuẩn hóa & hiển thị phụ đề
│   └── ui/
│       ├── mod.rs                     (689 dòng)           # Theme (`Pal`, `apply_theme`), `ui_rem_size`, `icon()`, `Toasts`, `BlockingPool`, `UreqHttp`
│       ├── app.rs                     (9.467 dòng)         # `Shell`, `AppView`, định tuyến `Route`, topbar, tab bar, sidebar/drawer, mini-player, dialogs, menus, phím tắt
│       ├── app_icon.rs                (225 dòng)           # Đổi icon cửa sổ/tray/SVG động theo màu nhấn (accent)
│       ├── motion.rs                  (269 dòng)           # Hệ thống animation GPU (4 preset: Standard, Fluid, Minimal, Off)
│       ├── slot.rs                    (183 dòng)           # `SlotFollower`, `PlayerSlot`, `MiniSlot`, `PageClip` (vẽ video đè ngoài cây trang)
│       ├── widgets.rs                 (1.080 dòng)         # `PageScroll` (cuộn mượt), `nested_scroll`, `rich_text`, `comment_body`, `selectable_text`, `chip_row`, `Load<T>`
│       ├── cards.rs                   (1.999 dòng)         # Video/Shorts/Channel/Playlist card & row, nút Subscribe, context menu video/kênh, lưới responsive
│       ├── image_cache.rs             (350 dòng)           # Bộ nhớ đệm LRU Decode ảnh BGRA có ngân sách RAM
│       ├── music.rs                   (796 dòng)           # Chế độ Âm nhạc (`MusicMode`, `MusicBar` đáy màn hình, cuộn âm lượng)
│       ├── pip.rs                     (565 dòng)           # Cửa sổ Picture-in-Picture nổi (`PipView`, `PipWindow`, lưu vị trí)
│       ├── topbar_drag.rs             (103 dòng)           # Vùng kéo thanh tiêu đề tùy chỉnh trên Windows/Linux
│       ├── transcript_menu.rs         (196 dòng)           # Menu tải/xem/sao chép bản chép lời (transcript)
│       ├── history.rs                 (122 dòng)           # Đồng bộ tiến độ lịch sử xem phục vụ UI
│       └── pages/
│           ├── mod.rs                 (11 dòng)            # Export các module trang
│           ├── home.rs                (779 dòng)           # Trang chủ & Khám phá (`Explore`), thanh chip danh mục, banner Music mode
│           ├── watch.rs               (3.410 dòng)         # Trang xem video (player slot, info, mô tả, nhạc nhận diện, bình luận, live chat, chương, hàng đợi, Now Playing)
│           ├── shorts.rs              (1.358 dòng)         # Trình xem Shorts dọc + ngăn kéo bình luận + thanh hành động phải
│           ├── search.rs              (404 dòng)           # Trang tìm kiếm + bảng bộ lọc (Ngày, Loại, Thời lượng, Sắp xếp)
│           ├── channel.rs             (677 dòng)           # Trang kênh (banner, avatar, tab Videos/Shorts/Live/Playlists/Posts/Search)
│           ├── subscriptions.rs       (1.289 dòng)         # Bảng tin đăng ký (`FeedPage`) & Quản lý kênh (`ChannelsPage` + bộ lọc trạng thái)
│           ├── library.rs             (521 dòng)           # Lịch sử xem (`HistoryPage`) & Thư viện Playlist (`LibraryPage`)
│           ├── playlist.rs            (610 dòng)           # Trang chi tiết Playlist cục bộ & YouTube (kéo/sắp xếp, phát toàn bộ, trộn)
│           ├── downloads.rs           (137 dòng)           # Trang quản lý hàng đợi tải xuống toàn màn hình
│           ├── offline.rs             (637 dòng)           # Thư viện video ngoại tuyến + thẻ biểu đồ tròn dung lượng lưu trữ
│           └── settings.rs            (3.069 dòng)         # Trang Cài đặt 8 mục có tìm kiếm cài đặt & dropdown nổi
```

---

## 3. Danh sách đầy đủ Màn hình, Panel, Modal, Nút bấm, Phím tắt & State/Action

### 3.1. Khung ứng dụng (`Shell` & `AppView`) và Cửa sổ phụ
- **Cửa sổ chính (`Shell` → `AppView`)**:
  - **Tab bar** (ẩn khi 1 tab nếu tắt *Always show tab bar*, cao `38px`): danh sách tab thường & tab ẩn danh (viền tím `#a855f7`), hỗ trợ kéo-thả sắp xếp, kéo tách ra cửa sổ mới (`TabDragIntent::Detach`), kéo gộp sang cửa sổ khác (`TabDragIntent::Merge`), chuột giữa đóng tab, nút `+` mở tab mới.
  - **Top bar (thanh tiêu đề tùy chỉnh, kéo được cửa sổ)**:
    - *Trái*: Nút menu 3 gạch (`Toggle sidebar`/drawer), Quay lại (`Back`), Tiến tới (`Forward`), Làm mới (`Refresh`), Tab mới (`New tab`), Tab ẩn danh mới (`New incognito tab`), Cửa sổ mới (`New window`), Mở link YouTube (`Open link`), Menu tràn `⋮` (`topbar-more` tự gom các nút nhanh khi thu hẹp cửa sổ), Logo + Wordmark (click về Home, chuột giữa mở tab mới).
    - *Giữa*: Ô tìm kiếm (`Input`) + nút Tìm + danh sách gợi ý tìm kiếm (lịch sử + autocomplete YouTube); tự thu gọn thành nút kính lúp + **Search overlay** khi cửa sổ hẹp.
    - *Phải*: Cảnh báo mất mạng (`No internet`), Cảnh báo đầy dung lượng offline (`Disk limit`), Nút tiến trình tải xuống (`dl` mở `dl_panel`), Nút chọn nhanh công cụ & ngôn ngữ dịch (`globe`), Nút tài khoản / Ẩn danh (mở menu hồ sơ, đăng nhập TV/Trình duyệt, chuyển tài khoản, bật/tắt Ẩn danh, Cài đặt), các nút điều khiển cửa sổ (Thu nhỏ / Phóng to / Đóng).
  - **Banner chế độ Ẩn danh**: thanh thông báo kèm nút tắt nhanh khi bật Ẩn danh toàn cục hoặc tab ẩn danh.
  - **Sidebar trái**: 3 trạng thái tự thích ứng theo breakpoint (`>= 1000px` rộng `232px`, `800–999px` thu gọn thành Rail `88px`, `< 800px` hoặc trên Watch page thì ẩn và mở dạng **Slide-over Drawer** có nền mờ scrim):
    - *Chính*: Home, Shorts (ẩn nếu bật `hide_shorts`), Subscriptions.
    - *Bạn (`You`)*: History, Playlists (`Library`), danh sách Playlist cục bộ / Watch Later (`WL`) / Favorites / Liked videos (`LL` khi đăng nhập), Offline videos (khi bật `offline_enabled`), Downloads.
    - *Kênh yêu thích & Kênh đăng ký*: avatar + chỉ báo trạng thái (đang Live viền đỏ, sắp phát sóng, chấm xanh video mới, biểu tượng kênh bị xóa) + tooltip chi tiết.
    - *Khám phá (`Explore`)*: các danh mục từ `innertube::EXPLORE`.
    - *Cuối*: Settings.
  - **Mini-player nội bộ (`render_mini_player`)**: khung nổi góc dưới-phải có thể kéo di chuyển (`MiniDrag`), hiển thị khi rời trang xem video hoặc cuộn xuống quá trình phát (scroll mini-player), gồm nút phát/tạm dừng, mở lại trang xem, đóng/ẩn.
  - **Thanh Âm nhạc (`MusicBar`)**: thanh cố định đáy màn hình trong chế độ Music mode (ảnh bìa, tên bài/kênh, Play/Pause, Trước/Sau, thanh tua, âm lượng có cuộn chuột, lặp, mở lại Now Playing, thoát Music mode).
  - **Cửa sổ Picture-in-Picture (`PipView`)**: cửa sổ popup nổi độc lập luôn trên cùng, tự lưu kích thước, hỗ trợ kéo cửa sổ và resize 8 cạnh/góc; tự mở khi thu nhỏ cửa sổ chính nếu bật `auto_pip`.
  - **Lớp vẽ nổi toàn cục**: `SlotFollower` (video chính & mini-player), `PreviewView` (video xem trước khi hover thumbnail), `Toasts` (tối đa 4 thông báo chồng nhau góc dưới-trái, hỗ trợ nút hành động như *Undo*, *Unskip*, *Upvote/Downvote*, *Music mode*).

### 3.2. Danh sách 15 Màn hình (`Route`)
| Route | Trang / File | Thành phần & Nút chính | Logic Backend gắn kết |
|---|---|---|---|
| `Home` | `pages/home.rs` | Chip lọc chủ đề (`chip_row`), lưới video ảo hóa (`FeedRow`), gợi ý bật Music mode, nút cuộn tải thêm | `api::innertube::home`, `store::settings`, `ai_detect`, `services::dearrow` |
| `Explore(usize)` | `pages/home.rs` | Lưới nội dung theo danh mục khám phá (Âm nhạc, Trò chơi, Tin tức...) | `api::innertube::explore` |
| `Shorts(Option<String>)` | `pages/shorts.rs` | Player dọc (`player_slot`), thanh nút phải (Thích, Không thích, Bình luận, Chia sẻ/Menu, Tải, Âm thanh), nút lên/xuống, **Panel bình luận trượt cạnh** | `api::innertube::shorts`, `player::shorts_preload`, `api::web` (like/comment) |
| `Subscriptions` | `pages/subscriptions.rs` (`FeedPage`) | Bộ lọc (Tất cả / Video / Shorts / Live), nút Làm mới, nút Quản lý kênh, chuyển lưới/danh sách, nhóm theo ngày | `feed::refresh`, `store::feed_cache_all`, `api::innertube::subscriptions_feed` |
| `Channels` | `pages/subscriptions.rs` (`ChannelsPage`) | Ô lọc tìm kênh, bộ lọc trạng thái (Tất cả / Đang Live / Sắp phát / Có video mới / Yêu thích / Đã xóa), nút Hủy đăng ký, Ghim yêu thích | `store::subscriptions`, `store::toggle_favorite_channel`, `feed::channel_statuses` |
| `History` | `pages/library.rs` (`HistoryPage`) | Tab (Lịch sử xem / Lịch sử tìm kiếm), ô tìm kiếm cục bộ, nút Tạm dừng lịch sử, Xóa từng mục / Xóa toàn bộ, đồng bộ YouTube | `store::history_*`, `store::search_history*`, `api::history` |
| `Library` | `pages/library.rs` (`LibraryPage`) | Nút Tạo playlist mới, danh sách Playlist cục bộ (Xem sau, Yêu thích, tự tạo) & Playlist YouTube đã lưu / đồng bộ | `store::playlists`, `store::playlist_create`, `store::saved_playlists`, `api::innertube` |
| `LocalPlaylist(i64)` / `Playlist(String)` | `pages/playlist.rs` | Nút Phát tất cả, Phát trộn (Shuffle), Đổi tên, Xóa playlist, Lưu/Bỏ lưu playlist, di chuyển lên/xuống, xóa video khỏi danh sách | `store::playlist_*`, `api::innertube::playlist`, `player::controller` (queue) |
| `Search(String)` | `pages/search.rs` | Nút mở **Bảng bộ lọc** (Ngày tải lên, Loại, Thời lượng, Sắp xếp), danh sách kết quả ảo hóa (`SearchRow`: video, kênh, playlist, Shorts) | `api::innertube::search`, `store::search_history_add` |
| `Channel(String)` | `pages/channel.rs` | Banner, Avatar, nút Đăng ký/Ghim yêu thích, thanh Tab (Home, Videos, Shorts, Live, Playlists, Posts, Tìm kiếm trong kênh), bộ lọc sắp xếp (Mới nhất/Phổ biến/Cũ nhất) | `api::innertube::channel*`, `cards::sync_subscription` |
| `Watch { id, playlist, start }` | `pages/watch.rs` | Vùng `player_slot` (Normal / Theater / Fullscreen / **Music Now Playing** chuyển *Song ↔ Video*), nút Like/Dislike (RYD), Lưu playlist, Chia sẻ, Tải xuống, Lưu offline, Mở trình phát ngoài, Bản chép lời (`transcript_menu`), Nút Dịch tiêu đề/mô tả, Mô tả mở rộng + liên kết + thẻ nhạc nhận diện, **Panel Live Chat** (cả chế độ thường & Fullscreen Chat), **Panel Chương (Chapters)**, **Panel Hàng đợi (Queue)**, khu **Bình luận** (sắp xếp Top/Mới nhất, đăng bình luận/trả lời, dịch bình luận, phân nhánh ảo hóa), cột **Video liên quan** | `player::controller`, `api::innertube::watch`, `api::services` (RYD, SponsorBlock, DeArrow), `api::translate`, `api::music_id`, `api::web` (like/comment/chat), `downloads`, `offline` |
| `Downloads` | `pages/downloads.rs` | Danh sách tác vụ tải (tiến độ, tốc độ, tạm dừng/hủy, mở tệp, mở thư mục, xóa lịch sử tải) | `downloads::Downloads` (`Global`) |
| `Offline` | `pages/offline.rs` | **Thẻ thống kê lưu trữ + Biểu đồ tròn (Pie chart)**, nút Đổi thư mục / Dọn bộ nhớ, bộ lọc/tìm video offline, phát offline, xóa video offline | `offline::OfflineLibrary`, `offline::cached_disk_space`, `player::controller::play_offline` |
| `Settings` | `pages/settings.rs` | Thanh tìm kiếm cài đặt, thanh điều hướng **8 mục** (*Chung & Giao diện*, *Trình phát*, *Phụ đề & Dịch thuật*, *Bảng tin & Bộ lọc*, *SponsorBlock & DeArrow*, *Phím tắt*, *Tải xuống & Ngoại tuyến*, *Quyền riêng tư, Mạng & Dữ liệu*), xem trước phụ đề trực tiếp, thanh trượt cỡ phụ đề, trình ghi phím tắt, nút tải/kiểm tra `yt-dlp`/`FFmpeg`, phát hiện trình phát ngoài, nhập/xuất dữ liệu (JSON/OPML/CSV/NewPipe/Takeout), nút cập nhật `ejs` solver | `store::Settings` & `store::update_settings`, `import`, `downloads`, `offline`, `api::streams`, `api::jsc`, `api::auth`, `api::web`, `api::services` |

### 3.3. Danh sách đầy đủ Modal, Panel & Menu nổi
- **6 Modal Dialog (`Dialog` trong `src/ui/app.rs`)**:
  1. `SignIn` — Đăng nhập tài khoản YouTube qua mã thiết bị TV (hiển thị mã + link kích hoạt + polling).
  2. `WebSignIn` — Kết nối phiên đăng nhập trình duyệt (chọn trình duyệt, nhập cookie, xác nhận kênh).
  3. `SaveToPlaylist(VideoItem)` — Tick chọn lưu video vào nhiều playlist cục bộ / YouTube, tạo playlist mới ngay trong modal.
  4. `TextPrompt` — Hộp thoại nhập liệu dùng chung (Mở liên kết YouTube, Tạo/Đổi tên playlist, Thêm từ khóa lọc...).
  5. `Confirm` — Hộp thoại xác nhận hành động phá hủy (Xóa lịch sử, Xóa playlist, Đăng xuất, Xóa dữ liệu...).
  6. `OfflineDirChange` — Xác nhận di chuyển/giữ lại video ngoại tuyến khi đổi thư mục lưu offline.
- **Panel & Popover nổi**:
  - `dl_panel` (Topbar): Popover danh sách tải xuống nhanh (có thanh tiến trình, mở file, hủy, đi tới trang Downloads).
  - `translate_popup` (`SelectionTranslatePopup`): Popup dịch đoạn văn bản bôi đen ở bất kỳ đâu (hiển thị nguồn → đích, đổi engine/ngôn ngữ, sao chép).
  - `OpenMenu`: Context menu chuột phải + submenu lồng nhau (dùng cho thẻ video, kênh, tab, nút `⋮` topbar, nút dịch nhanh `globe`, tài khoản, trình phát).
  - `SettingsPage.dd_overlay`: Dropdown nổi vẽ ngoài vùng cuộn (tự lật lên/xuống, tự cuộn tới mục đang chọn, có submenu *Ngôn ngữ khác*).
  - **20 trạng thái Menu bánh răng của Trình phát (`player/view.rs::Menu`)**: `Main`, `Quality`, `Speed`, `Captions`, `SubTranslateLang`, `SubTranslateLangOther`, `Audio`, `Equalizer`, `Aspect`, `AudioOnly`, `Ambient`, `Annotations`, `CaptionOptions`, `CaptionPick(7 trường)`, `CaptionSize`, `Download`, `DownloadVideo`, `DownloadAudio`, `DownloadAudioTracks`, `DownloadSub`.
  - **Các lớp phủ trên Video (`player/view.rs`)**: Thanh tiêu đề & tên kênh gradient cạnh trên, Thanh điều khiển đáy (Play/Pause, Next, Mute + Volume slider, Thời gian / nút `● LIVE`, Seek bar + **Heatmap** + **Vạch phân đoạn SponsorBlock** + **Mốc A-B repeat** + **Thumbnail preview khi hover thanh tua**, CC, Xoay video, Nhận diện nhạc, Lưu offline, Tải xuống, Bánh răng Settings, Miniplayer/PiP, Theater, Fill window, Fullscreen), Lớp phụ đề dịch song ngữ, Lớp chú thích YouTube cổ điển (`Annotations`), Thẻ màn hình kết thúc (`Endscreen`), Thông báo SponsorBlock (`Skip`/`Unskip`), Biểu tượng phản hồi phím tắt giữa màn hình, Bảng **Stats for nerds** (cập nhật 1s/lần).

### 3.4. Danh sách đầy đủ Phím tắt (`src/shortcuts.rs` & `src/ui/app.rs`)
Tổng cộng **51 phím tắt tùy biến** (lưu trong `Settings.shortcuts`, hỗ trợ chuẩn hóa bàn phím Nga và phát hiện xung đột) + **các phím cứng theo ngữ cảnh**:

- **Phát lại (28 phím tắt tùy biến)**:
  - `K` (Play/Pause), `←`/`→` (Tua ngắn theo `seek_step`), `J`/`L` (Tua ±10s), `↑`/`↓` (Âm lượng ±5%), `M` (Tắt/bật tiếng)
  - `C` (Phụ đề), `Shift+C` (Dịch phụ đề thời gian thực)
  - `<` hoặc `-` (Giảm tốc độ), `>` hoặc `+` (Tăng tốc độ), `Backspace` (Đặt lại tốc độ 1x)
  - `Ctrl+Shift+↑` / `Ctrl+Shift+↓` (Tăng/giảm chất lượng)
  - `Shift+L` (Lặp video), `Shift+S` (Chụp ảnh màn hình), `Shift+E` (Nhảy tới mép trực tiếp LIVE)
  - `,` / `.` (Khung hình trước/sau khi tạm dừng), `Ctrl+←` / `Ctrl+→` (Chương trước/sau)
  - `Shift+N` / `Shift+P` (Video tiếp/trước), `A` (Chế độ chỉ âm thanh)
  - `Shift+A` / `Shift+B` / `Shift+X` (Đánh dấu A / B / Xóa lặp A-B)
- **Giao diện trình phát (7 phím tắt tùy biến)**:
  - `F` (Toàn màn hình), `T` (Chế độ rạp chiếu phim), `'` (Lấp đầy cửa sổ), `I` (Miniplayer / PiP), `Z` (Tỷ lệ khung hình), `R` (Xoay video), `Shift+I` (Stats for nerds)
- **Điều hướng & Ứng dụng (16 phím tắt tùy biến)**:
  - `Ctrl+B` (Bật/tắt Sidebar), `/` hoặc `Ctrl+L`/`Ctrl+K` (Tập trung tìm kiếm), `Ctrl+R` hoặc `F5` (Làm mới)
  - `Alt+←` / `Alt+→` (Quay lại / Tiến tới)
  - `Ctrl+T` (Tab mới), `Ctrl+Shift+N` (Tab ẩn danh mới), `Ctrl+W` (Đóng tab), `Ctrl+Tab`/`Ctrl+PgDn` (Tab kế), `Ctrl+Shift+Tab`/`Ctrl+PgUp` (Tab trước), `Ctrl+N` (Cửa sổ mới)
  - `Ctrl+O` (Mở link YouTube), `Ctrl+,` (Mở Cài đặt), `Ctrl+=`/`Ctrl++` (Phóng to UI), `Ctrl+-` (Thu nhỏ UI), `Ctrl+0` (Đặt lại zoom UI)
- **Phím cứng theo ngữ cảnh (`app.rs`)**:
  - `Space`: Nhấn thả = Play/Pause (hoặc cuộn trang khi không có video); Nhấn giữ = tua nhanh tạm 2x (`start_boost`).
  - `0`–`9`: Nhảy tới 0%–90% thời lượng video; `Home`/`End`: Đầu video / Cuối video (hoặc mép LIVE).
  - `Esc`: Đóng theo thứ tự ưu tiên: Popup dịch → Modal Dialog → Context menu → Menu trình phát → Drawer sidebar → Ô tìm kiếm → Quay lại trang trước.
  - `↑`/`↓` trong Shorts = chuyển video Shorts; `↑`/`↓` khi focus ô tìm kiếm = chọn gợi ý; `PageUp`/`PageDown` = cuộn trang.

### 3.5. State toàn cục (`Global`) & Ánh xạ sang Backend
| Global State | Nơi định nghĩa | Gắn với logic Backend |
|---|---|---|
| `Pal` | `src/ui/mod.rs` | Đọc `store::settings_snapshot()` (`theme`, `accent`, `ui_scale`) → đồng bộ `gpui_kit::component::Theme` |
| `UiState` | `src/ui/app.rs` | Trạng thái layout toàn cục (`fullscreen`, `windowed`, `shorts`, `sidebar_open`, `tab_bar_open`, `drawer_open/closing`, `content_width`, `viewport`) |
| `AppHandle`, `WindowRegistry` | `src/ui/app.rs` | Điều phối đa cửa sổ, chuyển tab giữa cửa sổ, phát hiện cửa sổ sở hữu `Player`, đóng ứng dụng |
| `PlayerHandle` (`active`, `tabs`) | `src/player/controller.rs` | Quản lý `Entity<Player>` (1 chung hoặc mỗi tab 1 engine khi bật `independent_tab_playback`), gắn `libmpv`, `proxy`, `api::streams`, `api::web::PlaybackReport`, `store::history_*`, `media_controls`/`mpris` |
| `PlayerSlot`, `MiniSlot`, `PageClip`, `PreviewSlot`, `PreviewHandle` | `src/ui/slot.rs`, `src/player/preview.rs` | Đo tọa độ `Bounds<Pixels>` mỗi khung hình để `Shell` vẽ video đè lên đúng vị trí mà không re-render trang |
| `MusicMode` | `src/ui/music.rs` | Chuyển đổi layout Watch ↔ Now Playing & Mini-player ↔ `MusicBar` |
| `PipWindow` | `src/ui/pip.rs` | Quản lý cửa sổ PiP & tương tác với `idle_inhibit` + tự động PiP khi thu nhỏ |
| `OpenMenu`, `Toasts` | `src/ui/app.rs`, `src/ui/mod.rs` | Lớp overlay menu ngữ cảnh và hàng đợi thông báo |
| `Watched` | `src/ui/cards.rs` | Cache tiến độ đã xem trong RAM (giới hạn 10.000 mục) đồng bộ từ `Player::on_time` và `store` |
| `Downloads`, `OfflineLibrary`, `NetworkStatus` | `src/downloads.rs`, `src/offline.rs` | Theo dõi hàng đợi `yt-dlp`/`FFmpeg`, dung lượng đĩa, trạng thái online/offline |
| `Casting`, `IdleInhibit` | `src/lan_cast.rs`, `src/idle_inhibit.rs` | Trạng thái phát LAN Cast & giữ sáng màn hình OS |

---

## 4. Hạn chế & Ràng buộc kỹ thuật của phần UI hiện tại

1. **Kiến trúc `Shell` + `SlotFollower` tách rời video khỏi cây DOM/View**:
   - Video chính, mini-player và preview không nằm trực tiếp trong cây element của trang mà được `Shell` vẽ đè lên tọa độ `Bounds` ghi nhận bằng `canvas` ở pha `prepaint` (`PlayerSlot` / `MiniSlot` / `PageClip`).
   - *Ràng buộc khi redesign*: Mọi layout mới chứa video (Watch, Shorts, Music Now Playing, Mini-player) **bắt buộc** giữ cơ chế `player_slot` / `PageClip` để không làm re-render toàn bộ trang 60 lần/giây theo khung hình `libmpv`. Đồng thời phải cẩn thận z-order để các overlay (drawer, dropdown, dialog, menu) luôn nằm trên lớp video.
2. **Hạn chế của GPUI so với Web/CSS**:
   - Không có `backdrop-filter: blur(...)` (hiệu ứng kính mờ), nên menu/overlay trên video phải dùng nền tối độ mờ cao (`alpha ~0.94`) để đảm bảo độ tương phản.
   - Không hỗ trợ CSS Grid đầy đủ hay media queries tự động: bố cục lưới thẻ (`cards::grid_columns`) và breakpoint responsive (`1000px`, `800px`, topbar overflow) đều tính toán thủ công từ `UiState.content_width` / `viewport` (dễ trễ 1 khung hình khi resize).
   - `svg()` trong GPUI **không kế thừa màu chữ từ phần tử cha** — mọi icon đều phải gán `.text_color(...)` tường minh nếu không sẽ tàng hình.
3. **Quản lý lớp nổi (Overlay / Portal / Z-Index) thủ công & dễ xung đột**:
   - Không có hệ thống Modal/Popover stack thống nhất: `dd_overlay`, `OpenMenu`, `dl_panel`, `translate_popup`, `Dialog`, `Toasts`, `PlayerView` gear menu đang tự xếp bằng `deferred(...).with_priority(...)` + `anchored()` + `occlude()`.
   - Đóng popover khi click ngoài (`on_mouse_down_out`) phải dùng workaround thời gian (`dd_closed_at < 300ms`) để tránh click vào nút mở bị đóng rồi mở lại ngay.
4. **Các file UI quá lớn (Monolithic) & coupling cao giữa UI và logic**:
   - 5 file chiếm hơn 25.000 dòng: `app.rs` (9.467), `player/view.rs` (4.798), `player/controller.rs` (4.414), `pages/watch.rs` (3.410), `pages/settings.rs` (3.069).
   - Styling inline, quản lý state cục bộ, gọi API/SQLite và FFI nền tảng (Win32/X11) đan xen trong cùng hàm `render()`. Khi redesign nên tách dần lớp **Design Tokens / Component Primitives** ra khỏi state và hành động backend.
5. **Hệ thống Theme/Token còn sơ khai**:
   - `Pal` chỉ là struct phẳng 16 màu (Dark/Light) cộng 7 màu nhấn gắn cứng với bộ file ảnh tĩnh `assets/accent/*.{ico,png}` (đổi sang màu nhấn mới cần tạo bộ icon tương ứng hoặc sinh động).
   - Đơn vị kích thước đang trộn giữa `px(...)` cố định và `rems(...)` co giãn theo `ui_scale` (`window.set_rem_size`), dễ gây lệch tỷ lệ ở mức zoom cao/thấp nếu thiết kế mới không thống nhất dùng `rems`.
6. **Animation & Smooth Scrolling tự quản lý**:
   - Toàn bộ hiệu ứng nằm trong `motion.rs` (4 preset: `Standard`, `Fluid`, `Minimal`, `Off`), hoạt động dựa trên `with_animation` và tracking thủ công (`SWITCH_STATE`, `drawer_anim_gen`). Phải tránh animate các thuộc tính gây reflow lưới thẻ.
   - Cuộn mượt (`PageScroll` trong `widgets.rs`) và ảo hóa danh sách (`FeedRow`, `SearchRow`, `SubscriptionRow`) viết tay; bất kỳ thay đổi chiều cao thẻ nào cần cập nhật lại logic ước lượng chiều cao hàng.
7. **Phụ thuộc 5 crate patch trong `vendor/` và custom window chrome**:
   - Nâng cấp `gpui-kit` hoặc thay đổi hành vi nhập liệu/touch/RTL/topbar drag đòi hỏi kiểm tra lại 5 bản vá trong `vendor/` và cơ chế hit-test Win32/Linux (`topbar_drag.rs`, `pip.rs`).
8. **Ràng buộc hiệu năng luồng UI & bảo mật/ẩn danh**:
   - Mọi tác vụ mạng/đĩa phải chạy qua pool `ui::blocking` (giới hạn 24 worker, tự truyền ngữ cảnh `incognito`); cần tránh gọi đồng bộ `mpv.get_string`/`get_f64` hoặc I/O nặng trong các hàm `render()` / `on_click()`.
   - Thiết kế mới cho Tab bar, Topbar, Sidebar và Player phải giữ nguyên cơ chế cách ly Ẩn danh 2 tầng (toàn cục + theo tab), kéo-thả chuyển tab giữa nhiều cửa sổ và hỗ trợ đa ngôn ngữ (bao gồm RTL tiếng Ả Rập và chuỗi dài như tiếng Đức/Nga/Việt).

