# OpenDeck (bản Rust — 13 crates)

Ứng dụng trình chiếu, biên tập trực quan, trợ lý AI và tạo video thuyết trình cho bộ slide HTML — hỗ trợ thư mục chuẩn (`deck.json` / `assets/config.js`), gói `.zip` / `.hpdeck`, PowerPoint (`.pptx` / `.ppt` / `.odp`), **và mọi file `.html` / tài liệu cuộn-trang do AI bên ngoài tạo**.

- **Giao diện gốc** viết bằng Iced 0.14 (**8 theme động** — 4 Sáng / 4 Tối đồng bộ trực tiếp sang WebView2, mặc định **Sáng ấm `Paper`**, thanh điều hướng rail co dãn Trái/Phải).
- **Slide & khung sửa** hiển thị trong webview hệ điều hành (`wry` — WebView2 trên Windows, WebKitGTK trên Linux, WKWebView trên macOS).
- **Lõi chạy trong slide** là Rust biên dịch sang WebAssembly (`crates/bridge`, đặt tại `window.__od`).
- **Đa nền tảng CI:** Windows 10/11, macOS (Apple Silicon & Intel) và Linux (`x86_64`).

---

## Cài đặt nhanh (`v0.2.1`)

Tải bản mới nhất tại trang [GitHub Releases](https://github.com/antcoai/open-deck/releases):

| Nền tảng | Cách cài đặt |
| --- | --- |
| **macOS (khuyên dùng — 1 lệnh Terminal, không bị chặn Gatekeeper)** | `curl -fsSL https://raw.githubusercontent.com/antcoai/open-deck/main/scripts/install-mac.sh \| bash` |
| **macOS (tải `.dmg` bằng trình duyệt)** | Mở `OpenDeck-mac-arm64.dmg` (chip M1–M4) hoặc `OpenDeck-mac-x64.dmg` (Intel), kéo `OpenDeck.app` vào `Applications`. Nếu báo *"bị hỏng"* / bị chặn trên Sequoia 15+, chạy: `xattr -cr /Applications/OpenDeck.app` (hoặc *System Settings → Privacy & Security → Open Anyway*). |
| **Windows 10/11** | Tải `OpenDeck-win-x64.zip` (giải nén, chạy `OpenDeck.exe`) hoặc tự build bộ cài NSIS tiếng Việt bằng `packaging\windows\build-installer.ps1`. |
| **Linux (Ubuntu/Debian)** | Cài gói `opendeck_*.deb` (hoặc giải nén `OpenDeck-linux-x64.tar.gz`). |

> **Vì sao macOS dùng 1 lệnh lại chạy ngay?** Script `scripts/install-mac.sh` tự nhận diện chip `arm64`/`x86_64`, tải bằng `curl` (trình duyệt không gắn cờ `com.apple.quarantine`), cài vào `/Applications/OpenDeck.app`, gỡ thuộc tính chặn và tự mở app. Workflow CI cũng đã tích hợp sẵn hook ký số Apple Developer ID & `notarytool` tuỳ chọn qua GitHub Secrets (`APPLE_SIGN_IDENTITY`, `APPLE_ID`, `APPLE_APP_PASSWORD`, `APPLE_TEAM_ID`).

---

## Có gì mới ở `v0.2.1` (Waves 13–15)

- **Hướng dẫn Ngữ cảnh 2 lớp & Trung tâm `?` (Wave 15):**
  - Lần đầu mở app hiện **Thẻ Chào đón** thân thiện (*Khám phá nhanh ~45s* / *Để sau*).
  - Lần đầu vào từng màn con (`Trình chiếu`, `Trình sửa`, `Kho & Brand Kit`, `Đám mây`, `Videos`), chỉ hiện **thẻ mời gọn không che nội dung** (nằm trong vùng Iced, 0 đè WebView2).
  - Tour tương tác có **Spotlight khớp toạ độ động** (tự bám theo độ rộng rail, rail Trái/Phải và `EDIT_STATUS`), **sơ đồ mini trực quan** cho vùng WebView2/Trình chiếu, badge phím tắt, ngăn mở rộng **Tìm hiểu sâu ▾/▴** và nút **Thử ngay**.
  - Bấm **`?`** ở góc cuối rail (hoặc *Tệp → Hướng dẫn sử dụng*) mở **Trung tâm Hướng dẫn**: ưu tiên đúng màn hình đang đứng, lưới 6 chủ đề kèm `✓ Đã xem`/`Mới`, bảng phím tắt nhanh, công tắc bật/tắt gợi ý lần đầu và nút **Đặt lại hướng dẫn**.
- **Tương thích HTML/ZIP ngoài & HTML Document-Scroll (`crates/deck/src/import_html.rs`, Waves 14–15):**
  - Hỗ trợ **6 mẫu nhận diện** (0 dependency mới, 0 token): `var S + var A`, bản xuất OpenDeck HTML, HTML đa slide (`.slide` / Reveal.js), **HTML Document-Scroll** (`<header>`/`<nav>` + `<main>` chứa `N` thẻ `<figure>`), ZIP/thư mục nhiều HTML, và SPA động (`replica::import_headless` DOM Snapshot).
  - Tự động **loại bỏ thanh điều hướng riêng & `<script>` cuộn**, trích **tiêu đề mục lục từ `<select id="pages">`** (kể cả slide chỉ có ảnh), giữ nguyên tỷ lệ `16:9` gốc (`1440×810` / `1472×828`), tách & khử trùng lặp Base64 ảnh/font **WOFF2** (FNV-1a), đổi `loading="lazy"` → `"eager"`.
  - Chuẩn hoá **tràn viền `16:9`** (ảnh kèm `.slide-label` không cắt chân), kèm `doc-fit.js` **ngưỡng kép** (tràn `≤ 18%` co vừa khít `zoom`, dài hơn giữ `0.85` + cuộn dọc nhẹ, ép vừa ở `body.final`).
  - Xử lý **link PDF/PPTX cục bộ** an toàn: tự sao chép nếu file nằm cạnh file HTML gốc vào `assets/docs/`; thiếu file sẽ khoá điều hướng chết (`od-missing-doc-link`, gạch chân đứt, không gây trang 404 trắng slide).
  - Tích hợp `data-od-slide` trong `crates/bridge/src/editor/canvas.rs` để sửa mượt trong trình biên tập.
- **Trang chủ 1-viewport & 8 Theme đồng bộ Iced ↔ WebView2 (Wave 14):**
  - Trang chủ gọn trong đúng 1 màn hình không cuộn kéo dài, thanh dock mở nhanh **`.html`, `.zip`, `.pptx`, thư mục, 20 slide mẫu, tạo trống**, danh sách deck cuộn nội bộ và khử trùng tiền tố `\\?\` Windows (`library::norm_path_key`).
  - **8 Theme động** (`4` Sáng: `Paper`, `Ocean`, `Emerald`, `Nordic` · `4` Tối: `Midnight`, `Graphite`, `Sunset`, `Obsidian`) đồng bộ trực tiếp sang `edit.html` & `stage.html` (`window.__odApplyTheme`), nền dot-grid, `p.on_acc` tương phản chuẩn trên `Obsidian`, Cài đặt `4×1` không scrollbar và nút đổi nhanh Theme (`Menu::Theme`).
- **Tối ưu AI, Smart Router, Cộng tác `pins.rs` & Đóng gói (Waves 13–14):**
  - Timeout AI phân tầng (`180s` nhanh / `300s` suy luận sâu, Sandbox, BrandKit AI, Video), **tự chia lô `i18n`** (`≤ 8` slide / `≤ 8.000` ký tự) giữ từ điển `"shared"` toàn cục kèm đồng hồ đếm giây và nút **Dừng**.
  - Marquee bản dịch dài giữ nguyên xuống dòng `<br>`, dừng `1.5s` cuối phải rồi lặp lại trái→phải; kiểm chính tả bỏ qua cảnh báo giả ở ranh giới `<br>`.
  - **Smart Router UI** hoàn chỉnh (2 cột Strong/Fast, **Chế độ máy yếu**, ngưỡng xác nhận token & ước tính token live), **Co-Space-Design v2** ghim góp ý trực tiếp trên canvas (`pins.rs`), thanh khoá slide `Xin mở khoá` gọn trong `EDIT_STATUS` (`26px`), banner gợi ý Asset Vault từ AI, bộ triển khai **`deploy/relay/`**, và sửa Z-order **`Cài đặt → Tài khoản AI`**.

---

## Tính năng nổi bật (tổng hợp Waves 01–15)

- **16 khổ thiết kế (`deck::format`) & Trình chiếu 2 màn hình:** slide `16:9`, in ấn, mạng xã hội, băng rôn, trang web co giãn (`web-page`), `CloneMode`, đồng bộ 2 màn hình (`HTTP Range 206`/`416`, `od.js` r5, bút vẽ/laser, màn đen/trắng, đồng hồ, DPI-safe Windows).
- **Trình sửa slide trực quan & cảm ứng:** 5 splitter co dãn (`DragSplit`), `#selBox` 8 tay nắm cảm ứng (`PointerEvent`), đặt khối `(x, y)` click/double-click 380ms, `zfront`/`zback`, `Alt+Click` chọn xuyên khối, **18 hiệu ứng chuyển trang GPU 60fps** + áp dụng mọi slide.
- **Trợ lý AI đa nhà cung cấp & 24 kỹ năng tích hợp:** Claude, ChatGPT (Codex CLI), Gemini, OpenAI-compatible, Ollama + **Smart Router** (`TaskTier::{Fast, Balanced, Design}`); **24 kỹ năng `SKILL.md`** + **Slash Skill Picker** (`/` · `/chinh-ta` 0 token) + **Skill Sandbox/Eval** trong RAM; tối ưu `aiVisionMode` (`off`/`once`/`thorough`), auto `no_vision`, nén ảnh cũ.
- **Kiểm chính tả 3 tầng & Đa ngôn ngữ slide (`i18n`):** rule offline 0 token → AI nén `id|text` → Diff Review vá byte-exact; bản dịch lưu riêng `i18n/<mã>.json` kèm hỗ trợ chữ `<svg><text>` (`s*`) và QR khán giả tự chọn ngôn ngữ.
- **AI Co-pilot Q&A hậu trường & Đồng bộ QR 2 chiều:** ghi nhận `Slide N` khán giả đang xem, gom nhóm/gợi ý trả lời từ ghi chú, đồng bộ 2 chiều điện thoại diễn giả (`stable_deck_id`).
- **Video Studio (`crates/video`) & Chuyển đổi tài liệu:** MP4 1080p bằng Blaze TTS (cache SHA-1), đồng hồ ảo `clock.js`, `ffmpeg`, **phụ đề đa/song ngữ 2 dòng & xuất hàng loạt**; nhập **`PPTX v2`** offline, `.ppt`/`.odp` qua LibreOffice; xuất PDF, PowerPoint, HTML đơn, PNG, MP4 và GIF.
- **Asset Vault, Brand Kit `.odkit`, 5 Mẫu chuẩn & Co-Space-Design:** kho SVG/HTML/Ảnh offline 0 token, Brand Kit `.odkit` + tạo bằng AI, **5 mẫu chuẩn 0 token**, cộng tác thời gian thực qua `opendeck-relay` (`collab.db` WAL/FTS5, ghim góp ý `pins.rs`, khoá slide).
- **Ổn định đa nền tảng & Tự bảo trì:** auto-fallback Chrome → Edge bằng probe HTML thật (`DevToolsActivePort`), tự dọn tiến trình headless mồ côi an toàn (`opendeck-(vid-)?chrome-`), nút **Dọn tiến trình lỗi** & log liên tục `<dataDir>/logs/opendeck.log`.

---

## Cấu trúc 13 crates

| Crate | Vai trò |
| --- | --- |
| `crates/deck` | Đọc/ghi gói slide, 16 khổ `format`, giải nén zip an toàn (`find_root`), `import_html` (6 bộ nhận diện), `pptx` v2, `vault`, `templates`, `forms` |
| `crates/present` | Trạng thái buổi chiếu: chuyển slide, màn đen/trắng, đồng hồ, phím tắt |
| `crates/bridge` | Rust → WASM chạy trong slide (`window.__od`): sân khấu, 18 hiệu ứng GPU, kéo/resize cảm ứng, `pins.rs`, `data-od-slide` |
| `crates/app` | Ứng dụng `opendeck`: Iced 0.14 (8 theme động + WebView2 live sync, Hướng dẫn ngữ cảnh 2 lớp & Hub `?`), webview `wry`, trình chiếu, biên tập, video |
| `crates/remote` | Máy chủ điện thoại/QR, điều khiển 2 chiều, tunnel & client `collab` (Co-Space-Design) |
| `crates/relay` | Máy chủ `opendeck-relay`: phòng chiếu, `workspace`, `kho`, `share`, Skill Hub & Brand Kit SQLite/FTS5, `collab.db` (kèm `deploy/relay/`) |
| `crates/edit` | Phân tích/vá DOM byte-exact, `configjs`, kiểm chính tả offline (`<br>`/`s*` SVG) & `i18n` (giữ `<br>`, marquee) |
| `crates/ai` | Trợ lý AI đa nhà cung cấp (timeout `180s`/`300s`), Smart Router, tự chia lô `i18n`, 24 kỹ năng + Sandbox, Co-pilot, Brand Kit AI, gợi ý Kho |
| `crates/gamma` | Tích hợp tạo slide bằng Gamma |
| `crates/capture` | Chụp slide headless (Chrome/Edge auto-fallback, `DevToolsActivePort`, `open_local_page`, dọn tiến trình mồ côi đa nền tảng) |
| `crates/export` | Xuất PDF in ấn, PowerPoint (`.pptx`), HTML đơn, ảnh PNG, GIF & MP4 |
| `crates/replica` | Nhân bản / tái dựng trang web & DOM Snapshot SPA động (`import_headless`) thành slide HTML |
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
.\packaging\windows\build-installer.ps1 -Version "0.2.1"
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
# Cài nhanh cho người dùng cuối (từ GitHub Releases):
curl -fsSL https://raw.githubusercontent.com/antcoai/open-deck/main/scripts/install-mac.sh | bash

# Tự build & đóng gói DMG (kèm symlink /Applications + HUONG-DAN-MAC.txt):
bash scripts/build-bridge.sh
cargo build --release --locked -p opendeck
bash scripts/goi/dong-goi.sh mac-arm64 aarch64-apple-darwin 0.2.1
```

Tự kiểm tra CI không đè màn hình thật (Linux Xvfb):
`scripts/selftest-app.sh target/release/opendeck <thư mục deck> <thư mục ảnh>`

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
| Hướng dẫn (`?`) | `←` / `→` · `D` · `Esc` | Chuyển bước · Mở/thu gọn *Tìm hiểu sâu* · Đóng |

---

## Chẩn đoán & bảo trì nhanh

- **Log liên tục:** `%APPDATA%\HTML Presenter\logs\opendeck.log` (hoặc `<OPENDECK_HOME>\data\logs\opendeck.log` khi chạy sandbox). Bấm **Mở log** trong **Cài đặt giao diện** để xem ngay; đặt `OPENDECK_LOG=0` để tắt.
- **Tiến trình Chrome/Edge ẩn còn sót:** app tự quét và dọn nền lúc mở/đóng; có thể bấm **Dọn tiến trình lỗi** trong **Cài đặt giao diện** bất kỳ lúc nào (an toàn tuyệt đối với cửa sổ trình duyệt thường).
- **Ghi đè trình duyệt chụp ảnh:** đặt biến môi trường `OPENDECK_CHROME` trỏ tới đường dẫn thực thi nếu muốn cố định Chrome/Chromium/Edge; đặt `OPENDECK_FFMPEG` nếu dùng `ffmpeg` riêng.
