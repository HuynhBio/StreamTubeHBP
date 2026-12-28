# Stream Tube Desktop — Performance Audit

Read-only audit of startup latency and hardware usage (CPU, GPU, RAM) across the Rust + GPUI workspace.

## Summary of Priority Findings

| Severity | Area | Top Issues |
|---|---|---|
| **High** | Startup Blockers | Synchronous SQLite `PRAGMA quick_check(1)` + schema/migration (`src/main.rs:147`, `src/store.rs:849-851`); synchronous N×3 filesystem `stat()` in `offline::load_library` (`src/ui/app.rs:2875`, `src/offline.rs:205-256`); synchronous full `history` table scan in `store::progress_map()` (`src/ui/app.rs:2876`). |
| **High** | Render & GPU | Global `cx.refresh_windows()` storms every 250–500 ms during downloads (`src/downloads.rs:402,1489`, `src/offline.rs:564`) and on metadata arrivals (`src/ui/cards.rs:76,291,507,595,1375`); synchronous SQLite queries + JSON parsing inside `render()` (`src/ui/pages/library.rs:234,306,419,471-472`, `src/ui/pages/subscriptions.rs:276,293,675,740`); non-virtualized dynamic lists (`playlist.rs`, `library.rs`, `watch.rs` chat/related/queue, `subscriptions.rs` manager); `PlayerView::render` cloning `VideoItem` at 60 FPS (`src/player/view.rs:731`). |
| **Medium** | Async / Threads | No direct `tokio` runtime in `src/`, but `tokio`/`hyper`/`quinn` are pulled transitively via `gpui-kit` → `gpui-kit-assets` → `gpui-pre-reqwest`; overlapping custom thread pools (`src/ui/mod.rs:668-735`, `src/ui/image_cache.rs:81-98`) + 64 direct `std::thread::spawn` sites + permanent 5 s connectivity polling thread (`src/offline.rs:119-125`). |
| **Medium** | Memory & Build | `VideoItem`/`Comment`/`ChannelItem` use `String` instead of `SharedString`/`Arc<str>` (`src/api/types.rs:4-184`), forcing per-frame allocations; `SidebarData` deep-cloned on every `AppView::render` (`src/ui/app.rs:6536`); `[profile.release]` missing `codegen-units = 1`, `strip = true`, `panic = "abort"`; no `mimalloc` global allocator. |

---

## 1. Startup Blockers (Pre-`open_window` & First Frame)

### 1.1 Synchronous SQLite Open + `PRAGMA quick_check(1)` Before `open_window`
- **Location**: `src/main.rs:147` → `src/store.rs:996-999`, `src/store.rs:975-994`, `src/store.rs:849-855`
- **Severity**: **High**
- **Impact**: `store::init()` runs synchronously on the main thread before `gpui_kit::application().run(...)`. It opens `streamtube.db`, executes `PRAGMA quick_check(1)` (scanning B-tree pages on disk; on corruption, it rebuilds the entire DB synchronously), runs `CREATE TABLE/INDEX` DDL, `migrate_history_sync`, and a `COUNT(*)` query. On large databases or cold disk caches this adds 50–300+ ms before the window even appears.
- **Minimal Fix**: Keep `settings.json` reading (`settings_file()` in `src/store.rs:556`) lightweight and independent of `db()` so window bounds/theme can be read without opening SQLite (or store window bounds in a tiny sidecar/settings field). Defer `store::db()` initialization and `PRAGMA quick_check(1)` to `cx.background_executor()` right after `open_window`, notifying views once ready.

### 1.2 Synchronous Offline Library Filesystem Scan Inside `open_window`
- **Location**: `src/ui/app.rs:2875` → `src/offline.rs:205-256`
- **Severity**: **High**
- **Impact**: `offline::load_library(cx)` runs synchronously inside `AppView::new_in_window` during `gpui_kit::open_window`. It queries SQLite, deserializes `Vec<StoredOfflineItem>`, and executes up to 3 synchronous filesystem calls (`Path::is_file()`, `fs::metadata()`, thumbnail `Path::is_file()`) per offline video on the UI thread before the first frame paints.
- **Minimal Fix**: Initialize `OfflineLibrary` as empty in `new_in_window`, run the SQLite read + filesystem verification on `cx.background_executor()`, and populate `OfflineLibrary` + notify only interested views (`OfflinePage`) upon completion.

### 1.3 Synchronous Full `history` Table Scan & Download History Load Inside `open_window`
- **Location**: `src/ui/app.rs:2874, 2876` → `src/downloads.rs:1409-1429`, `src/store.rs:1616-1623`
- **Severity**: **High**
- **Impact**: `store::progress_map()` runs `SELECT video_id, progress, duration FROM history` (full table scan + `HashMap<String, (f64, f64)>` allocation) synchronously on the UI thread inside `open_window`. (Notably, `store::watched_ids()` at `src/store.rs:1632` explicitly comments that reading `history` should be done off the UI thread.) `downloads::load_history(cx)` also queries SQLite and deserializes JSON synchronously.
- **Minimal Fix**: Initialize `Watched(HashMap::new())` and `Downloads::default()` immediately, load both on `cx.background_executor()`, and swap them in via `cx.update(...)` after the first frame.

### 1.4 Synchronous Cookie Directory Sweep & IPC Listener Setup Before `open_window`
- **Location**: `src/main.rs:148, 152` → `src/api/web.rs:189-201`, `src/links.rs:172-215`
- **Severity**: **Low**
- **Impact**: `sweep_cookie_files()` performs synchronous `fs::read_dir`, Win32 `OpenProcess`/`QueryFullProcessImageNameW` checks, and `fs::remove_file` on the main thread before GPUI starts. `links::listen()` binds TCP, writes the `instance` file, and spawns an OS thread before `open_window`.
- **Minimal Fix**: Move `api::web::sweep_cookie_files()` onto `cx.background_executor()` after `open_window`. `links::listen()` can also start immediately after `open_window` since `forward_to_running()` already ran.

### 1.5 Synchronous Locale JSON Parsing on First Render (Non-English)
- **Location**: `src/i18n.rs:124-135`, first triggered at `src/ui/app.rs:2878`
- **Severity**: **Low**
- **Impact**: For non-English locales, the first `t(...)` call inside `AppView::new_in_window` synchronously parses a 67–97 KB embedded JSON file (`src/i18n/locales/*.json`) into a `HashMap<String, String>` (~2,000 heap-allocated strings) on the UI thread.
- **Minimal Fix**: Either pre-warm the active `Catalog` on a background thread immediately after `settings_snapshot()`, or deserialize into `HashMap<&'static str, &'static str>` (zero-copy borrowing from `include_str!` where JSON escapes allow, or `Cow<'static, str>`) to cut both parse time and RAM.

---

## 2. Async Runtime & Threading Overhead

### 2.1 Transitive `tokio` / `hyper` / `quinn` Dependency Bloat (No Direct Usage)
- **Location**: `Cargo.toml:9` (`gpui-kit = "0.10"`), `Cargo.lock:2150, 2481, 6553`
- **Severity**: **Low** (Binary size & compile time; zero runtime overhead in `src/`)
- **Impact**: `src/` does **not** import or start `tokio` (good — no duplicate async runtime running). However, `gpui-kit` pulls `gpui-kit-assets` → `gpui-pre-reqwest` → `tokio`, `hyper`, `h2`, `quinn`, `tokio-rustls`, even though Stream Tube uses `ureq` (`src/ui/mod.rs:768`) as its GPUI `HttpClient`.
- **Minimal Fix**: Check if `gpui-kit` exposes `default-features = false` to omit `gpui-pre-reqwest` / `reqwest` while keeping assets and components; if not, keep avoiding direct `tokio` usage.

### 2.2 Overlapping Custom Thread Pools & Unbounded `std::thread::spawn` Sites
- **Location**: `src/ui/mod.rs:668-735` (`BlockingPool`, up to 24 OS threads), `src/ui/image_cache.rs:81-98` (8 permanent OS threads), plus **64** direct `std::thread::spawn` / `thread::Builder` calls across `src/`
- **Severity**: **Medium**
- **Impact**:
  - `src/ui/image_cache.rs:84-94` spawns 8 permanent OS threads blocked on a single `Mutex<mpsc::Receiver>` that never exit (~8–16 MB virtual/stack footprint even while idle, plus mutex contention on wakeup).
  - `src/ui/mod.rs:668-735` maintains a separate 24-thread `BlockingPool` alongside GPUI's `cx.background_executor()`.
  - 64 ad-hoc `std::thread::spawn` calls (e.g., `src/links.rs:189`, `src/ui/app_icon.rs:161`, `src/offline.rs:108`) bypass both pools.
- **Minimal Fix**: Keep GPUI's `cx.background_executor()` for CPU-bound/async tasks (e.g., image decoding via `cx.background_executor().spawn(...)` after HTTP fetch, or using a shared bounded channel with idle-timeout workers in `BlockingPool`) and route ad-hoc short-lived `std::thread::spawn` tasks through the existing `BlockingPool` instead of spawning raw OS threads.

### 2.3 Permanent 5-Second Network Polling Thread + 2-Second UI Timer Loop
- **Location**: `src/offline.rs:115-146`
- **Severity**: **Medium**
- **Impact**: `start_network_monitor()` spawns a permanent OS thread that calls `api::http::probe_connectivity()` every 5 seconds forever, even when the window is idle, minimized, or playing a local/offline video. Simultaneously, `start_network_ui_watcher()` wakes the GPUI executor every 2 seconds to poll `is_network_offline()`. This prevents CPU deep-sleep (C-states) and wastes battery/network overhead.
- **Minimal Fix**: Only probe connectivity on demand (when a request fails or when offline and waiting to recover), or back off exponentially (e.g., 5 s → 15 s → 60 s) when online/idle, and push state transitions via a `futures::channel::mpsc` / watch channel instead of a 2-second UI polling loop.

---

## 3. Render & GPU Bottlenecks

### 3.1 Overly Broad `cx.refresh_windows()` Storms & Root `AppView` Global Subscriptions
- **Location**:
  - Periodic full-window refreshes: `src/downloads.rs:402` (500 ms), `src/downloads.rs:1489` (250 ms), `src/offline.rs:564` (500 ms)
  - Batched card-metadata full-window refreshes: `src/ui/cards.rs:76, 291, 507, 595, 1375` (80–150 ms timers calling `cx.refresh_windows()`)
  - Root shell subscriptions: `src/ui/app.rs:2945-2954` (`AppView` observes 9 globals — `Pal`, `UiState`, `OpenMenu`, `OpenSubmenu`, `Toasts`, `Downloads`, `OfflineLibrary`, `NetworkStatus`, `PipWindow` — and calls `cx.notify()` on the root view)
  - ~80+ total `cx.refresh_windows()` calls across `src/`
- **Severity**: **High**
- **Impact**: `cx.refresh_windows()` invalidates every view in every open window (main window + PiP window + active page + sidebar + topbar). During active downloads or feed browsing (when DeArrow/AI/quality/upcoming badges resolve), the entire UI tree is rebuilt and re-laid out 2–12 times per second even when the Downloads/Offline panel is closed. Similarly, opening a context menu (`OpenMenu`) or showing a toast (`Toasts`) re-renders the entire `AppView` shell.
- **Minimal Fix**:
  - Replace `cx.refresh_windows()` in `downloads.rs` and `offline.rs` with targeted `cx.notify()` on a dedicated `DownloadsBadge` / `DownloadsPage` / `OfflinePage` entity (or update a lightweight `Entity` observed only by the download indicator and downloads/offline pages).
  - Extract `OpenMenu`, `OpenSubmenu`, and `Toasts` into thin sibling overlay views inside `Shell` so menu/toast changes never re-render `AppView` (topbar/sidebar/tabs).
  - In `src/ui/cards.rs`, notify only the active page entity (via `App::notify(cx, page_entity_id)`) instead of `cx.refresh_windows()`.

### 3.2 Synchronous SQLite Queries & JSON Deserialization Inside `Render::render()`
- **Location**:
  - `src/ui/pages/library.rs:306` (`HistoryPage::render` calls `store::history_list(&q, self.limit)`)
  - `src/ui/pages/library.rs:234` (`HistoryPage::search_list` calls `store::search_history("", 500)`)
  - `src/ui/pages/library.rs:419, 471-472` (`LibraryPage::render` calls `store::playlists()`, `store::saved_playlists()`, `store::history_list("", 12)`)
  - `src/ui/pages/subscriptions.rs:276, 293, 675, 740, 1121` (`SubscriptionsPage::render` calls `store::subscriptions()` and `store::profiles()`)
  - `src/ui/pages/channel.rs:314` (`ChannelPage::render` calls `store::channel_speed(&d.info.id)`)
  - `src/ui/pages/settings.rs:3627, 3629` (`SettingsPage::render` calls `store::subscriptions().len()`, `store::playlists().len()`)
- **Severity**: **High**
- **Impact**: Every frame re-render of these pages (scrolling, hovering, resizing, or a background `refresh_windows()`) acquires the global SQLite `Mutex<Connection>`, runs SQL queries, and deserializes `VideoItem` JSON blobs on the UI thread, causing frame drops and mutex contention with background playback/sync writes.
- **Minimal Fix**: Cache query results on the page struct keyed by `(store::generation(), filter_query, limit)` (matching the pattern already used in `AppView::sidebar_data`), and load/refresh them via `cx.background_executor()` when the generation or filter changes.

### 3.3 Non-Virtualized Dynamic Lists
*(Note: `home.rs`, `search.rs`, and `subscriptions.rs` feed already use GPUI `list(...)`, and `channel.rs` / `watch.rs` comments use manual viewport slicing. The following dynamic collections do not.)*
- **Location**:
  - `src/ui/pages/playlist.rs:590` — `PlaylistPage::render` (`for (i, v) in vs` — playlists can hold 500–5,000+ videos)
  - `src/ui/pages/library.rs:166, 238, 309` — `HistoryPage::render` (grows by +100 per scroll without eviction; search history renders up to 500 rows)
  - `src/ui/pages/watch.rs:688` — `WatchPage::render_chat` (`for (i, m) in chat.messages` — live chat accumulates hundreds of rows)
  - `src/ui/pages/watch.rs:2800` — `WatchPage::render_related` (infinite-scroll related videos)
  - `src/ui/pages/watch.rs:2443, 2674` — `WatchPage::render_queue_panel` / music queue (full playlist queues)
  - `src/ui/pages/subscriptions.rs:867` — `SubscriptionsPage` channel manager (`for s in &subs` — 100–500+ channels)
  - `src/ui/pages/offline.rs:424` & `src/ui/pages/downloads.rs:28` — full item/job lists
- **Severity**: **High** (for `playlist.rs`, `library.rs`, `watch.rs` chat/related/queue, `subscriptions.rs` manager); **Low** (for `offline.rs`, `downloads.rs`)
- **Impact**: Building GPUI element trees, text layouts, and image slots for hundreds/thousands of off-screen rows spikes CPU layout time, RAM, and GPU draw-call/atlas churn on every scroll or state update.
- **Minimal Fix**: Convert fixed-height row lists (`playlist.rs`, `library.rs` history/search, `watch.rs` queue, `subscriptions.rs` manager, `downloads.rs`, `offline.rs`) to `uniform_list`, and variable-height lists (`watch.rs` live chat and related videos) to GPUI `list(...)` (as already done in `home.rs`/`search.rs`).

### 3.4 Heavy Per-Frame Allocations in 60 FPS `PlayerView::render` and `AppView::render`
- **Location**:
  - `src/player/view.rs:728-731` — clones `pl.upcoming`, `pl.error`, and **`pl.video.clone()`** (a `VideoItem` with ~16 heap-allocated `String`/`Vec` fields) on **every decoded video frame (up to 60×/sec)**.
  - `src/ui/app.rs:6533-6549` — `sidebar_data()` returns `c.clone()` (deep-cloning `Vec<Subscription>`, `Vec<LocalPlaylist>`, and `HashMap` of channel statuses) on **every `AppView::render()`**.
  - `src/ui/cards.rs:636-640` (and throughout `cards.rs`) — allocates `SharedString::from(url.clone())`, `format!("...")` IDs, and `store::settings_snapshot()` per card per frame.
- **Severity**: **High** (`PlayerView::render` at 60 FPS), **Medium** (`sidebar_data`, `cards.rs`)
- **Impact**: At 60 FPS video playback, `PlayerView::render` performs ~15–20 unnecessary heap allocs/frees per frame (~1,000+/sec) just to copy `VideoItem` strings that rarely change. `AppView::render` clones all subscriptions on every shell repaint.
- **Minimal Fix**:
  - Store `Player::video` as `Option<Arc<VideoItem>>` (or borrow `&pl.video` and only clone the single needed field when `short_cover` or `audio_only` is active).
  - Change `AppView::sidebar_cache` from `Option<SidebarData>` to `Option<Arc<SidebarData>>` so `sidebar_data()` is an O(1) `Arc::clone`.

### 3.5 GPU Shadow Layers on Frequent Overlays
- **Location**: `src/ui/pages/watch.rs:3001` (ambient glow `BoxShadow` with `blur_radius: px(90.)` around the active video player), `src/player/view.rs:1234, 1548, 1786, 1818, 2152, 2974, 3007, 3033, 3046, 3572, 3676`, `src/ui/app.rs:2327, 5404, 6026, 7303, 7347, 7454, 7896, 7964, 8288, 9453, 9515, 9617, 9661`
- **Severity**: **Low**
- **Impact**: Multiple `shadow_xl()` / `shadow_2xl()` layers (especially inside `player/view.rs` overlays and SponsorBlock/seekbar tooltips that repaint at 60 FPS while hovering/scrubbing) add extra fragment shader overdraw on integrated GPUs. (`LruImageCache` in `src/ui/image_cache.rs` already caps decoded images at `854×480` and 48 MB total, which is well-optimized.)
- **Minimal Fix**: Keep `shadow_lg`/`shadow_2xl` on transient modals/dialogs, and prefer lighter 1px borders (`border_1`) or `shadow_sm` on 60 FPS player overlays and per-item tooltips.

---

## 4. Memory & Build Configuration

### 4.1 `String` Instead of `SharedString` / `Arc<str>` in Hot UI Data Structures
- **Location**: `src/api/types.rs:4-184` (`VideoItem`, `ChannelItem`, `PlaylistItem`, `Comment`), `src/store.rs:42-47` (`FavoriteChannel`), `src/ui/cards.rs:636-640`, `src/ui/mod.rs:1125, 1186`
- **Severity**: **Medium**
- **Impact**: Every `VideoItem`, `ChannelItem`, and `Comment` stores `title`, `channel_name`, `thumbnail`, `duration_text`, `views_text`, `published_text`, `author`, `text` as owned `String`. Because GPUI's `IntoElement` and `img(...)` take `SharedString`, every card/comment render copies these `String`s into newly allocated `SharedString`s (or clones `String`s into `on_click` closures), multiplying heap churn and memory fragmentation across feeds of hundreds of items.
- **Minimal Fix**: Incrementally convert hot read-mostly fields on `VideoItem` / `ChannelItem` / `Comment` (`id`, `title`, `channel_name`, `thumbnail`, `duration_text`, `views_text`, `published_text`) to `SharedString` (or `Arc<str>`, both `serde`-compatible). Cloning into GPUI elements and click closures then becomes a cheap atomic refcount increment.

### 4.2 `[profile.release]` Tuning in `Cargo.toml`
- **Location**: `Cargo.toml:45-47`
- **Severity**: **Medium**
- **Impact**: Currently `[profile.release]` only specifies `opt-level = 3` and `lto = "thin"`. Default `codegen-units = 16` limits cross-module inlining across GPUI's generic element builders, default `panic = "unwind"` inflates binary size and icache pressure with unwinding tables, and unstripped symbols inflate executable size on disk (slowing cold start binary paging).
- **Minimal Fix**:
  ```toml
  [profile.release]
  opt-level = 3
  lto = "thin"        # or "fat" for release builds
  codegen-units = 1
  panic = "abort"     # note: remove/guard catch_unwind in src/ui/mod.rs:724 if enabled, or keep "unwind" if worker panic isolation is required
  strip = true
  ```
  *(Note: `src/ui/mod.rs:724` uses `std::panic::catch_unwind` in `BlockingPool`; if keeping `catch_unwind` for worker isolation, keep `panic = "unwind"` and still apply `codegen-units = 1` + `strip = true`.)*

### 4.3 Missing High-Performance Global Allocator (`mimalloc`)
- **Location**: `Cargo.toml` (dependencies), `src/main.rs` (no `#[global_allocator]`)
- **Severity**: **Medium**
- **Impact**: On Windows especially, the default MSVC system allocator (`HeapAlloc`) suffers from lock contention and higher fragmentation under GPUI's allocation-heavy per-frame element-tree construction, JSON parsing, and multi-threaded image/network workers.
- **Minimal Fix**: Add `mimalloc = { version = "0.1", default-features = false }` to `Cargo.toml` and declare `#[global_allocator] static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;` in `src/main.rs`. Typically yields 10–25% lower frame-build CPU time and lower RSS on Windows with zero architectural changes.

