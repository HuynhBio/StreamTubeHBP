# Changelog

## HuynhBioPatch-0.0.2 (2026-12-26)

### Thuật toán lấy nguồn & Phát video
- **Khắc phục triệt để bộ giải JS YouTube (`yt-dlp/ejs 0.9.0+`)**: Cập nhật lớp bootstrap hỗ trợ định dạng `lib.lib` + `require("meriyah" | "astring")` + `jsc.default(...)`, sửa lỗi `Dynamic require of "meriyah" is not supported` trên Deno 2.9+, bổ sung polyfill `structuredClone` cho QuickJS, tự động chuyển dự phòng từ Deno sang QuickJS tích hợp và nhúng sẵn `ejs 0.9.0` đã xác thực mã băm vào mã nguồn để không phụ thuộc tải mạng lần đầu.
- **Tăng tốc `yt-dlp` và mở luồng Adaptive DASH EDL**:
  - Bỏ bước khởi chạy lạnh `yt-dlp --version` khi xác thực trực tiếp được tệp thực thi trên đĩa hoặc trong `PATH`.
  - Trích xuất trực tiếp dung lượng byte chính xác từ tham số `&clen=` đã ký trên URL `googlevideo.com`, loại bỏ 2 lượt thăm dò `probe_len()` (`Range: bytes=0-0`) chặn đầu trên cả video và audio.
  - Bổ sung **tải trước song song chunk đầu (`prefetch_adaptive_opening`)** cho cả luồng Adaptive EDL và Muxed (tái sử dụng chunk âm thanh khi đổi độ phân giải video), kết hợp giới hạn `demuxer-lavf-analyzeduration=1.0`.
  - Hạ ngưỡng nhận diện Node.js xuống `>= 18.0.0` cho `--js-runtimes` của `yt-dlp`, thêm `--no-color` và `--socket-timeout 10`, đồng thời rút gọn vòng lặp thử mù của client `iOS` từ 5 xuống tối đa 2 lần.
- **Sửa lỗi đứt luồng phát & tăng độ ổn định**:
  - Sửa lỗi phân loại `hls_only` cho video VOD chỉ có playlist `.m3u8` (tránh rơi nhầm vào Adaptive EDL `/s/{id}` gây `HTTP 502 Bad Gateway`) và tái sử dụng cache VOD master playlist trong `hls_variants()`.
  - Nối chuỗi dự phòng tự động sang `yt-dlp` cho tất cả các chế độ client (`TV`, `visionOS`, `Android VR`).
  - Ngắt lỗi sớm trên proxy khi nhận `HTTP 403` (sau `FRESH_URL_WAIT`) hoặc `404`/`410` thay vì chờ thêm 12.5 giây backoff, đặt lại bộ đếm stall khi luồng tiếp tục tải, và sửa lỗi tùy chọn `demuxer-lavf-o` có dấu phẩy làm hỏng lệnh `loadfile` của `libmpv`.

### Bảo mật & Quyền riêng tư
- **Bảo vệ cấu hình khi nhập bản sao lưu**: Ngăn tệp backup JSON ghi đè các trường nhạy cảm của máy chủ (`ytdlp_path`, `ffmpeg_path`, `external_player`, `proxy`, `sponsorblock_server`, `download_dir`, `offline_dir`, `sb_user_id`) và giới hạn dung lượng đọc tối đa 64 MiB.
- **Chống rò rỉ proxy (fail-closed)**: Khóa kết nối fail-closed khi cấu hình proxy không hợp lệ; chặn chuyển hướng `302` trực tiếp qua proxy cục bộ khi đang dùng proxy; định tuyến xem trước livestream và kiểm tra kết nối mạng qua đúng proxy và cấu hình IPv4 của ứng dụng.
- **Mã hóa phiên đăng nhập & phân quyền tệp**: Bảo vệ OAuth token và web session bằng **Windows DPAPI** (tương thích ngược với dữ liệu cũ), áp dụng quyền riêng tư (`0o600`/`0o700`) cho thư mục dữ liệu kể cả chế độ di động (portable) trên Unix, và tự động xóa tệp cookie tạm bằng RAII.
- **Chế độ Ẩn danh độc lập theo tab & ẩn metadata hệ thống**: Cô lập trạng thái ẩn danh cho từng tab/phiên phát, ẩn tiêu đề và ảnh bìa video trên Windows SMTC và Linux MPRIS, đồng thời dọn sạch cache stream và ảnh bìa khi bật/tắt Ẩn danh hoặc thoát ứng dụng.
- **Chống SSRF, path traversal & thực thi lệnh không an toàn**: Chuẩn hóa ID tệp (`safe_file_id`) khi lưu ảnh chụp màn hình, thumbnail offline và ảnh bìa MPRIS; xác thực URL từ xa và giới hạn tải ảnh 10 MiB; kiểm tra chặt tên miền `googlevideo.com`, giới hạn 128 kết nối đồng thời và 16 KiB tiêu đề trên proxy cục bộ; áp whitelist giao thức `http,tcp` loopback cho `ffmpeg` nhận diện nhạc; chỉ nhận thư mục tuyệt đối và đuôi `.exe` khi tìm công cụ trên `PATH` Windows; mở liên kết/thư mục trên luồng nền và escape đường dẫn trong `packaging/linux/install.sh`.

### Sửa lỗi, Ổn định & Hiệu năng
- **Sửa lỗi treo cửa sổ (`Not Responding`) khi chuyển Ứng dụng phát**: Khắc phục lỗi tự deadlock trên khóa `PLAYLISTS` trong luồng tải trước HLS (`prefetch_opening`), tách thao tác xóa bảng stream đang phát ra khỏi việc chuyển `Playback client` để không làm đứt video đang xem, và đưa `clear_cache()` ra ngoài khóa ghi cài đặt.
- **An toàn `libmpv`, khay hệ thống & đa tab/đa cửa sổ**: Giải phóng đầy đủ handle, render context và luồng `libmpv` khi khởi tạo lỗi sớm; sửa lỗi thiếu biểu tượng khay hệ thống Windows (`LoadIconW`) kèm `LR_SHARED`; hỗ trợ báo cáo lịch sử xem song song cho nhiều tab độc lập; theo dõi hiển thị theo từng cửa sổ cho chống tắt màn hình (`idle_inhibit`); tuần tự hóa làm mới OAuth token; thêm giới hạn thời gian (timeout) cho các tiến trình con (`yt-dlp`, `ffmpeg`, `tar`, runtime JS); xác minh tên tiến trình và giới hạn kết nối IPC `streamtube://`, kèm checkpoint SQLite WAL trước khi chuyển Wayland → X11.
- **Khắc phục lỗi logic cốt lõi**: Bảo vệ danh sách video bên trong playlist hệ thống (*Xem sau*) khi gọi xóa; nhận diện trình phát ngoài theo tên tệp thực thi thay vì đường dẫn thư mục cha; hủy `yt-dlp` và xóa phụ đề kèm theo khi xóa video offline; sửa phân tích thẻ RSS (ranh giới thẻ, thẻ tự đóng, thứ tự unescape `&amp;`) và chống tràn số thời lượng; chuyển chụp ảnh màn hình sang luồng nền có xác nhận tệp đã ghi; cập nhật `FFmpeg` nguyên tử kèm dọn thư mục tạm; escape ký tự đại diện `LIKE` trong lịch sử tìm kiếm.
- **Tối ưu luồng giao diện & SQLite**: Đưa `Mpv::drop` và cập nhật biểu tượng menu Linux ra luồng nền; thay luồng nền UI không giới hạn bằng worker pool 24 luồng có bắt panic; thêm chỉ mục SQLite cho lịch sử xem và gộp transaction hàng loạt khi nhập dữ liệu/nạp bảng tin; bỏ clone `segments` mỗi nhịp phát, giới hạn bộ nhớ `Watched`, tối ưu khóa `LruImageCache` và tránh `Box::leak` lặp lại; kiểm tra dung lượng đĩa nền bằng `df -Pk` tương thích POSIX; bỏ qua ghi registry/shortcut khi chạy ở chế độ di động (portable).

### Giao diện, Hiệu ứng & Cài đặt
- **Hệ thống chuyển động GPU đa nền tảng**: Thiết kế lại ngăn kéo menu trượt kiểu YouTube web và toàn bộ hiệu ứng chuyển cảnh chạy qua GPU (không gây giật bố cục lưới trên Windows, Linux Wayland và X11) với 4 chế độ tùy chọn trong Cài đặt (*Tiêu chuẩn*, *Uyển chuyển*, *Tối giản*, *Tắt*).
- **Thanh điều khiển trên cùng thích ứng & Đa cửa sổ**: Tự động thu gọn khoảng cách và gom biểu tượng phụ vào menu tràn khi thu hẹp cửa sổ để không mất nút truy cập nhanh; cửa sổ mới mở ra kế thừa đúng kích thước cửa sổ gốc và tự căn gọn trong vùng làm việc màn hình để không che mất nút đóng `×`.
- **Nâng cấp trải nghiệm Cài đặt**:
  - Tự động phát hiện **Trình phát bên ngoài** đã cài trên máy (VLC, mpv, MPC-HC/BE, PotPlayer, Celluloid, Haruna, Flatpak...) kèm nút chọn tệp thực thi trực tiếp.
  - Thêm nút **Chọn thư mục** / **Mở thư mục** gốc cho *Thư mục tải xuống* và *Thư mục lưu offline*.
  - Khắc phục menu dịch nhanh góc trên bị đè lên biểu tượng quả địa cầu; hiển thị nổi không bị khung che và tự cuộn tới mục đang chọn ở tất cả các menu thả xuống trong Cài đặt.
  - Cập nhật cài đặt phím tắt đầy đủ và tinh chỉnh các giá trị mặc định tối ưu (*Khôi phục trạng thái trước khi tắt*, *Ẩn thanh tab khi chỉ có 1 tab*, *Bật trình phát thu nhỏ khi cuộn trang*, *Hiển thị tiêu đề trong trình phát*, *Bật xem offline mặc định ở 720p*).

### Kiểm định QA, Ngôn ngữ, Đóng gói & Kiểm thử
- **Hoàn tất rà soát QA & kiểm toán mã nguồn toàn diện**: Xử lý trọn vẹn bộ kiểm định QA (`NEW-01` → `SYS-05`) cùng 38 phát hiện kiểm toán bảo mật, logic, đồng thời và hiệu năng.
- **Đồng bộ 16 ngôn ngữ**: Đồng bộ trọn vẹn **1.248 khóa** giao diện trên cả 15 tệp bản dịch và tiếng Anh (`0` thiếu, `0` thừa, `0` lỗi tham số).
- **Cập nhật CI & gói phát hành**: Hỗ trợ tag `HuynhBioPatch-*` trong workflow phát hành GitHub Actions và cập nhật đồng bộ liên kết kho lưu trữ `HuynhBio/Stream-Tube-Desktop` trong gói Linux, bộ cài Windows và userscript.
- **Kiểm thử tự động**: Bổ sung unit test cho bộ giải `ejs 0.9+`, phân tích `clen=`, phân loại `hls_only`, tải trước song song `prefetch_adaptive_opening`, tùy chọn `libmpv`, các bản vá bảo mật và chống deadlock (**305/305** unit test đạt, `0` lỗi, `0` cảnh báo).

---

## HuynhBioPatch-0.0.1 (2026-12-22)

### Tính năng mới & Giao diện
- **Trình phát thu nhỏ khi cuộn trang**: Tự động hiện mini player khi cuộn trang xem video xuống phần bình luận; nút phóng to cuộn ngược lên video, nút `X` ẩn không dừng phát (chỉ hiện lại sau khi cuộn lên thấy lại video), không hiện ở chế độ toàn màn hình / Âm nhạc, có công tắc bật/tắt trong *Cài đặt → Trình phát → Trình phát thu nhỏ khi cuộn trang*.
- **Thanh tiêu đề & tên kênh kiểu YouTube**: Nâng cấp tùy chọn *Hiển thị tiêu đề video trong trình phát* thành thanh gradient phủ cạnh trên kèm tên kênh, tự phóng to khi toàn màn hình, tự cắt gọn bằng dấu `…` với tiêu đề dài và ẩn cùng thanh điều khiển.
- **Tối ưu menu Cài đặt 8 mục**: Tổ chức lại 14 mục cài đặt rời rạc thành **8 mục** có chia thẻ nhóm con rõ ràng (*Chung & Giao diện*, *Trình phát*, *Phụ đề & Dịch thuật*, *Bảng tin & Bộ lọc*, *SponsorBlock & DeArrow*, *Phím tắt*, *Tải xuống & Ngoại tuyến*, *Quyền riêng tư, Mạng & Dữ liệu*), gom công cụ ngoài (`yt-dlp`, `FFmpeg`) vào một thẻ duy nhất và tự ẩn nhóm trống khi tìm kiếm.
- **Cải tiến công cụ dịch nhanh**: Bổ sung tùy chỉnh **ngôn ngữ nguồn** (tự nhận diện hoặc chọn thủ công), gom 16 ngôn ngữ ứng dụng lên đầu + menu phụ *Ngôn ngữ khác*, đồng bộ giao diện menu dịch nhanh góc trên bên phải theo chủ đề ứng dụng.
- **Giữ nguyên kích thước phụ đề khi bật dịch**: Khớp tỷ lệ chữ và vị trí lớp phụ đề dịch theo thời gian thực với phụ đề gốc của `libmpv`.

### Sửa lỗi & Cải tiến trải nghiệm
- **Livestream**: Luôn mở livestream ngay tại **mép trực tiếp** (bỏ qua vị trí lưu *Tiếp tục từ chỗ dừng lần trước*); mở rộng nút `● LIVE` lớn hơn, luôn có nền hover và nhảy thẳng tới giây mới nhất của buổi phát sóng.
- **Picture-in-Picture & Mini-player**: Cố định mở ở góc dưới bên phải đúng màn hình đang chứa cửa sổ Stream Tube, sửa lỗi chỉ phát âm thanh do lệch trạng thái `audio_only`, và khôi phục đúng hiện trạng tab/video khi phóng to từ PiP.
- **Sửa lỗi danh sách & Tab nền**: Thu gọn vùng nhận click của liên kết tên kênh trong các dòng danh sách (playlist, video liên quan, tìm kiếm, thẻ lưới) đúng bằng chiều rộng chữ; giữ đúng thứ tự mở cho các tab nền (chuột giữa / `Ctrl+Click`) giống trình duyệt.
- **Enhanced bitrate**: Chỉ ghi đè ưu tiên codec VP9/AV1 khi có luồng YouTube Premium thực sự (`itag 616` / `356`).
- **Sửa lỗi crash & tối ưu logic**: Khắc phục lỗi panic `AppView` khi nhấn `Shift+N` / `Ctrl+N`, tách biệt cache và ngôn ngữ nguồn giữa dịch phụ đề / live chat / bình luận, thêm fallback tiếp nối live chat, đồng bộ chế độ chỉ âm thanh giữa các tab và tối ưu cache kết nối X11 trên Linux.
- **Sửa lỗi biên dịch trên Linux**: Sửa lỗi lệch kiểu `Result` khi gọi `get_window_attributes` của `x11rb` trên Arch Linux.

### Bảo mật, Ngôn ngữ & Tài liệu
- **Vá lỗ hổng bảo mật**: Ghim phiên bản trình giải JS YouTube (`yt-dlp/ejs`) kèm xác thực SHA-256, chạy sandbox (Deno không cấp quyền hoặc QuickJS tích hợp, chỉ cập nhật thủ công hoặc khi giải mã lỗi); siết chặt kiểm tra liên kết `http`/`https`, giải nén `FFmpeg` an toàn và thêm `--` chống chèn tham số cho trình phát ngoài.
- **Đồng bộ 16 ngôn ngữ**: Đồng bộ đầy đủ toàn bộ khóa giao diện trên cả 15 tệp bản dịch và tiếng Anh (`1223` khóa, `0` lỗi).
- **Cập nhật phiên bản & tài liệu**: Nâng phiên bản lên `HuynhBioPatch-0.0.1` (`0.0.1+HuynhBioPatch`), cập nhật `README.md`, `README.vi.md` và bộ cài đặt Windows.
