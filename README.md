# OpenDeck (bản Rust — 13 crates)

Ứng dụng trình chiếu, biên tập trực quan, trợ lý AI và tạo video thuyết trình cho bộ slide HTML (thư mục có `deck.json` hoặc `assets/config.js`, file `.zip` / `.hpdeck`, hoặc nhập trực tiếp từ `.pptx` / `.ppt` / `.odp`).

- **Giao diện gốc** viết bằng Iced 0.14 (5 theme động Sáng/Tối, mặc định **Sáng ấm `Paper`**, thanh điều hướng rail co dãn Trái/Phải).
- **Slide & khung sửa** hiển thị trong webview hệ điều hành (`wry` — WebView2 trên Windows, WebKitGTK trên Linux, WKWebView trên macOS).
- **Lõi chạy trong slide** là Rust biên dịch sang WebAssembly (`crates/bridge`, đặt tại `window.__od`).
- **Đa nền tảng CI:** Windows 10/11, macOS (Apple Silicon & Intel) và Linux (`x86_64`).

---

## Tính năng nổi bật (Base `v0.1.0` + Waves 01–11)

- **16 khổ thiết kế (`deck::format`) & Trình chiếu 2 màn hình:**
  - Hỗ trợ slide `16:9`, ấn phẩm in ấn/mạng xã hội/băng rôn, trang web co giãn (`web-page`), xem trước điện thoại và `CloneMode`.
  - Đồng bộ 2 màn hình mượt mà (hỗ trợ video có `HTTP Range 206`/`416`, `od.js` r5, bút vẽ/laser, màn đen/trắng, đồng hồ bấm giờ, chế độ toàn màn hình mặc định và đổi chỗ màn DPI-safe trên Windows).
- **Trình sửa slide trực quan & cảm ứng:**
  - Kéo dãn 5 khung giao diện (`DragSplit`, tự lưu `prefs.json`), khung chọn `#selBox` 8 tay nắm hỗ trợ cảm ứng (`PointerEvent`), đặt component trực tiếp `(x, y)` (click hoặc double-click 380ms thả giữa slide), xếp lớp `zfront`/`zback`, `Alt+Click` chọn xuyên khối.
  - **18 hiệu ứng chuyển trang GPU 60fps** (chia 5 nhóm `<optgroup>`), kèm nút **Áp dụng cho mọi slide** đồng bộ cả khi trình chiếu, xuất HTML và xuất video.
- **Trợ lý AI đa nhà cung cấp & 24 kỹ năng tích hợp:**
  - Hỗ trợ Claude, ChatGPT (Codex CLI), Gemini, OpenAI-compatible và Ollama kèm **Smart Router** (`TaskTier::{Fast, Balanced, Design}`).
  - **24 kỹ năng AI (`library/*/SKILL.md`)** + **Slash Skill Picker** (gõ `/` trong ô chat AI hoặc Trang chủ, nổi bật **`/chinh-ta` — 0 token offline**) + **Skill Sandbox/Eval** chạy thử an toàn trong RAM.
  - Chọn nhiều slide (`Ctrl/Shift+Click` + `+ Chọn trang`) áp dụng cho cả prompt AI lẫn rà soát chính tả.
  - **Tối ưu Vision & Token:** 3 chế độ `aiVisionMode` (`off` / `once` [mặc định] / `thorough`), tự phát hiện & cache `no_vision`, nén ảnh các lượt cũ, ngữ cảnh gọn `id|text` cho yêu cầu thuần chữ và chặn trần lượt `view_slides`.
- **Kiểm chính tả 3 tầng & Đa ngôn ngữ slide (`i18n`):**
  - Rà soát chính tả theo thứ tự: rule offline 0 token → AI nén `id|text` → **Diff Review** vá byte-exact không làm hỏng HTML/CSS/SVG.
  - Đa ngôn ngữ slide `i18n/<lang>.json` xuyên suốt màn sửa (`ui/i18n.rs`), diễn giả và khán giả quét QR (`ACTIVE_TRANS` RAM cache).
- **AI Co-pilot Q&A hậu trường & Đồng bộ QR 2 chiều:**
  - Ghi nhận `Slide N` khán giả đang xem lúc gửi câu hỏi (chỉ hiển thị phía diễn giả), gom nhóm/gợi ý trả lời từ ghi chú bằng AI nhanh, đồng bộ điều khiển 2 chiều trên điện thoại diễn giả và sửa lỗi mã deck rỗng `403` (`stable_deck_id`).
- **Video Studio (`crates/video`) & Chuyển đổi tài liệu:**
  - Tạo MP4 1080p bằng Blaze TTS (cache SHA-1), đồng hồ ảo `clock.js`, `ffmpeg`, AI viết lời thuyết trình.
  - Modal **Tạo video** căn giữa responsive; hỗ trợ **phụ đề đa ngôn ngữ & song ngữ 2 dòng**, xuất hàng loạt mỗi ngôn ngữ 1 MP4 hoặc kèm nhiều file `phu-de-<lang>.vtt`, dịch phụ đề AI 1 lượt.
  - Nhập PowerPoint gốc offline **`PPTX v2`** (SVG connector/arrow/polygon, gradient, group, video/audio, cảnh báo font `VNI`/`.Vn`); hỗ trợ `.ppt`/`.odp` qua LibreOffice (Windows/macOS/Linux). Xuất PDF, PowerPoint, HTML đơn, PNG, MP4 và GIF.
- **Asset Vault, Brand Kit `.odkit`, 5 Mẫu chuẩn & Co-Space-Design:**
  - Kho tài sản offline + đề xuất khối HTML/SVG đẹp từ slide đang mở (**0 token**); **Brand Kit `.odkit`** + tạo kit bằng AI; **5 mẫu slide chuẩn** (0 token).
  - Cộng tác thời gian thực **Co-Space-Design** (gộp chung với `Đám mây` qua `opendeck-relay`, `collab.db` SQLite WAL/FTS5, khoá slide, góp ý ghim & chia sẻ brief AI).
- **Ổn định đa nền tảng & Tự bảo trì:**
  - Tự động dò & fallback Chrome → Microsoft Edge (Windows/macOS/Linux) bằng probe HTML thật; xử lý bootstrapper Edge Windows thoát mã `0` (`DevToolsActivePort` + `stderr` non-UTF-8-safe) và đóng sạch qua CDP `Browser.close`.
  - Tự động dọn an toàn tiến trình Chrome/Edge ẩn mồ côi khi mở/đóng app (Windows `Get-CimInstance`, Linux `/proc`, macOS `ps`) — **chỉ** chạm hồ sơ `opendeck-(vid-)?chrome-`, không ảnh hưởng trình duyệt thường. Có nút **Dọn tiến trình lỗi** trong **Cài đặt giao diện**.
  - Ghi log chẩn đoán liên tục `<dataDir>/logs/opendeck.log` (panic hook, `JSERR`, `HTTP >= 400`, `ERR`, xoay 5 MB; nút **Mở log** trong Cài đặt).

---

## Cấu trúc 13 crates

| Crate | Vai trò |
| --- | --- |
| `crates/deck` | Đọc/ghi gói slide, 16 khổ `format`, giải nén zip an toàn, `pptx` v2, `vault`, `templates`, `forms` |
| `crates/present` | Trạng thái buổi chiếu: chuyển slide, màn đen/trắng, đồng hồ, phím tắt |
| `crates/bridge` | Rust → WASM chạy trong slide (`window.__od`): sân khấu, 18 hiệu ứng GPU, kéo/resize cảm ứng |
| `crates/app` | Ứng dụng `opendeck`: giao diện Iced 0.14 (5 theme động), webview `wry`, trình chiếu, biên tập, video |
| `crates/remote` | Máy chủ điện thoại/QR, điều khiển 2 chiều, tunnel & client `collab` (Co-Space-Design) |
| `crates/relay` | Máy chủ `opendeck-relay`: phòng chiếu, `workspace`, `kho`, `share`, Skill Hub & Brand Kit SQLite/FTS5, `collab.db` |
| `crates/edit` | Phân tích/vá DOM byte-exact, `configjs`, kiểm chính tả offline & `i18n` |
| `crates/ai` | Trợ lý AI đa nhà cung cấp, Smart Router, 24 kỹ năng + Sandbox, Co-pilot, Brand Kit AI, gợi ý Kho |
| `crates/gamma` | Tích hợp tạo slide bằng Gamma |
| `crates/capture` | Chụp slide headless (Chrome/Edge auto-fallback, `DevToolsActivePort`, dọn tiến trình mồ côi đa nền tảng) |
| `crates/export` | Xuất PDF in ấn, PowerPoint (`.pptx`), HTML đơn, ảnh PNG, GIF & MP4 |
| `crates/replica` | Nhân bản / tái dựng giao diện trang web thành slide HTML |
| `crates/video` | Video Studio 1080p: Blaze TTS, lập lịch phụ đề WebVTT đa/song ngữ, đồng hồ ảo `clock.js`, `ffmpeg` |
| `spike/` | Bản thử Iced và Slint cùng kết quả so sánh (`spike/KET-QUA.md`) |

---

## Dựng, kiểm thử & đóng gói đa nền tảng

Yêu cầu chung: Rust `stable`, target `wasm32-unknown-unknown`, và `wasm-bindgen-cli` cùng phiên bản với `wasm-bindgen` trong `Cargo.lock` (`0.2.130`).

### Windows 10/11 (PowerShell)
```powershell
.\scripts\dev.ps1 -Task bridge    # dựng WASM bridge
.\scripts\dev.ps1 -Task fast      # build nhanh [profile.release-fast] (rust-lld, -Jobs 4)
.\scripts\dev.ps1 -Task release   # build release: opendeck.exe + opendeck-relay.exe
.\scripts\dev.ps1 -Task test -ExtraArgs '-p deck -p present -p bridge -p remote -p gamma -p capture -p export -p ai -p relay -p replica -p video -p opendeck'
.\scripts\dev.ps1 -Task test -ExtraArgs '-p edit --lib --test htmledit'

# Kiểm thử chụp slide headless thực tế (không cần OPENDECK_CHROME):
.\scripts\dev.ps1 -Task test -ExtraArgs '-p capture --test capture -- --ignored --nocapture'

# Đóng gói Portable ZIP + bộ cài NSIS tiếng Việt có icon (dist\):
.\packaging\windows\build-installer.ps1 -Version "2.0.0"
```

### Linux (Ubuntu / Debian)
```bash
sudo apt-get update
sudo apt-get install -y libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libjavascriptcoregtk-4.1-dev \
  libxdo-dev libxkbcommon-dev libxkbcommon-x11-0 libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev xvfb
bash scripts/build-bridge.sh
cargo build --release --locked -p opendeck
cargo deb -p opendeck             # tạo gói .deb
cargo test --workspace
```

### macOS (Apple Silicon / Intel)
```bash
bash scripts/build-bridge.sh
cargo build --release --locked -p opendeck
bash scripts/goi/dong-goi.sh mac-arm64 aarch64-apple-darwin 0.1.0
```

Tự kiểm tra CI không đè màn hình thật (Linux Xvfb):
`scripts/selftest-app.sh target/release/opendeck <thư mục gói> <thư mục ảnh>`

Kiểm tra tính nhất quán `Cargo.lock` trước khi gửi PR:
`cargo metadata --locked --format-version 1 > /dev/null`

---

## Phím tắt chính

| Ngữ cảnh | Phím | Việc |
| --- | --- | --- |
| Trình chiếu | `→` `↓` `PageDown` `Space` `Enter` `N` | Slide sau |
| Trình chiếu | `←` `↑` `PageUp` `Backspace` `P` | Slide trước |
| Trình chiếu | `Home` / `End` · Số + `Enter` | Slide đầu / cuối · Nhảy tới slide |
| Trình chiếu | `B` `.` / `W` `,` | Màn đen / màn trắng |
| Trình chiếu | `R` · `T` · `Q` · `I` | Chạy lại hiệu ứng · Đồng hồ · QR · Khoá tương tác |
| Trình chiếu | `S` / `Tab` / `Esc` | Đổi màn chiếu · Thu/phóng màn chiếu · Kết thúc |
| Không chiếu | `↑`/`↓` · `F5` · `Ctrl+E` · `Ctrl+O` | Chọn slide · Chiếu từ đầu · Mở sửa · Mở gói |
| Chỉnh sửa | `Ctrl+Z` / `Ctrl+Shift+Z` · `Alt+Click` | Hoàn tác / Làm lại · Chọn xuyên khối bị che |

---

## Chẩn đoán & bảo trì nhanh

- **Log liên tục:** `%APPDATA%\HTML Presenter\logs\opendeck.log` (hoặc `<OPENDECK_HOME>\data\logs\opendeck.log` khi chạy sandbox). Bấm **Mở log** trong **Cài đặt giao diện** để xem ngay; đặt `OPENDECK_LOG=0` để tắt.
- **Tiến trình Chrome/Edge ẩn còn sót:** app tự quét và dọn nền lúc mở/đóng; có thể bấm **Dọn tiến trình lỗi** trong **Cài đặt giao diện** bất kỳ lúc nào (an toàn tuyệt đối với cửa sổ trình duyệt thường).
- **Ghi đè trình duyệt chụp ảnh:** đặt biến môi trường `OPENDECK_CHROME` trỏ tới đường dẫn thực thi nếu muốn cố định Chrome/Chromium/Edge; đặt `OPENDECK_FFMPEG` nếu dùng `ffmpeg` riêng.
