# Nhật ký thay đổi (Changelog)

Mọi thay đổi đáng chú ý của **OpenDeck** (`antcoai/open-deck`, workspace 13 crates) được ghi lại tại đây theo định dạng [Keep a Changelog](https://keepachangelog.com/vi/1.1.0/).

---

## [0.2.1] - 2026-12-31 (Wave 15)

### Added
- **Hệ thống Hướng dẫn Ngữ cảnh 2 lớp & Trung tâm `?` (`crates/app/src/prefs.rs`, `crates/app/src/ui/guide.rs`, `start.rs`, `app.rs`, `shell.rs`, `deckview.rs`, `editview.rs`, `vault.rs`, `cloud.rs`):**
  - Thêm `guideSeen`, `guideHintsEnabled`, `reset_guides()` (giữ tương thích ngược `guideDone` cũ) kèm unit test.
  - Thẻ **Chào đón** lần đầu ở Trang chủ; thẻ mời gọn không che WebView2 ở đỉnh cột trái `Deck`/`Edit`; dải mời lịch sự ở `Vault`/`Cloud`/`Videos`.
  - Phủ đủ **6 ngữ cảnh** (`Trang chủ`, `Trình chiếu`, `Trình sửa`, `Kho & Kit`, `Đám mây`, `Videos`) với **Spotlight khớp toạ độ động** (`home_metrics`, `a.rail_w`/`rail_right`, `EDIT_STATUS = 26px`), sơ đồ mini trực quan, keycap phím tắt, ngăn mở rộng **Tìm hiểu sâu** (phím `D`), nút **Thử ngay** và **Trung tâm Hướng dẫn (`?`)**.
- **Chuẩn hoá & tích hợp HTML Document-Scroll (`crates/deck/src/import_html.rs`, `crates/bridge/src/editor/canvas.rs`, `crates/app/src/ui/deckview.rs`):**
  - Thêm detector `single_html_document_slides` tách **con trực tiếp** `<main>` (bảo toàn `<section class="case-panel">` con trong `<figure>`), trích tiêu đề mục lục từ `<select id="pages">`, gỡ `<header>`/`<nav>`/`.toolbar` và `<script>` cuộn.
  - Tự nhận khổ `16:9` gốc theo `main { max-width: Npx }` (`1440×810` / `1472×828`), xuất `compat.css` tràn viền `16:9` (`object-fit: contain` chống cắt chân ảnh dưới `.slide-label`) + `doc-fit.js` ngưỡng kép (`≥ 0.82` co vừa khít, `< 0.82` giữ `0.85` + cuộn dọc nhẹ, ép vừa ở `body.final`).
  - Tự sao chép file PDF/PPTX tồn tại cạnh file gốc vào `assets/docs/`; link thiếu file tự khoá an toàn (`od-missing-doc-link`, gạch chân đứt, không gây trang 404).
  - Đổi `loading="lazy"` → `"eager"`, nhận `data-od-slide` trong `canvas.rs::is_root()` và thêm unit test.

### Fixed
- Đổi chữ nút `chip` đang chọn ở `crates/app/src/ui/data.rs` từ `Color::WHITE` sang `p.on_acc` để đảm bảo độ tương phản trên theme `Obsidian`.

### Docs
- Cập nhật đồng bộ `README.md`, `CHANGELOG.md` và `CLAUDE.md` cho `v0.2.1` (cách cài 1 lệnh macOS, 8 theme, hướng dẫn ngữ cảnh và tương thích HTML/ZIP/Document-Scroll).

---

## [0.2.0] - 2026-12-31 (Waves 13–14 — PR #16, #17, #18)

### Added (Wave 14 — PR #17 `a6bc4f2`, PR #18 `29f313d`)
- **Tương thích ngược HTML/ZIP/thư mục ngoài (`crates/deck/src/import_html.rs`, `package.rs`, `crates/capture/src/web.rs`, `crates/replica/src/import_headless.rs`):** 5 bộ nhận diện ban đầu (`var S/A`, bản xuất OpenDeck HTML, HTML đa slide/Reveal, ZIP/thư mục nhiều HTML & web export, SPA động), nhúng & khử trùng Base64 FNV-1a, bóc HUD 2 lớp, `find_root()` an toàn cho ZIP wrapper, `open_local_page()` & `import_headless()`.
- **Trang chủ 1-viewport & Khử trùng Windows (`crates/app/src/ui/start.rs`, `crates/app/src/library.rs`):** bố cục gọn 1 màn hình với thanh dock 4 nút (`Mở file`, `Mở thư mục`, `20 slide mẫu`, `+ Tạo trống`), danh sách deck cuộn nội bộ, trang `Slides của tôi`, và `norm_path_key()` gỡ tiền tố `\\?\` Windows.
- **Hệ 8 Theme đồng bộ Iced ↔ WebView2 (`crates/app/src/ui/style.rs`, `web.rs`, `edit.html`, `stage.html`, `shell.rs`, `editview.rs`):** 4 Sáng (`Paper`, `Ocean`, `Emerald`, `Nordic`) + 4 Tối (`Midnight`, `Graphite`, `Sunset`, `Obsidian`), `on_acc`, `warn*`, `scrim`, `dot`, `pick_style`, `window.__odApplyTheme`, nền dot-grid, Cài đặt `4×1` không scrollbar, nút đổi nhanh Theme (`Menu::Theme`).
- **Timeout AI phân tầng, tự chia lô `i18n` & marquee `<br>` (`crates/ai`, `crates/edit`, `i18nctl.rs`, `ui/i18n.rs`, `ui/diff_review.rs`):** `180s`/`300s`, `split_translation_batches()` (`≤ 8` slide / `≤ 8.000` ký tự) giữ `"shared"` toàn cục kèm đồng hồ đếm giây & nút **Dừng**, hỗ trợ chữ `<svg><text>` (`s*`), lọc cảnh báo giả ranh giới `<br>`, giữ dòng `<br>` & marquee dừng `1.5s` cuối phải.
- **Đóng gói macOS thân thiện (`scripts/goi/dong-goi.sh`, `scripts/install-mac.sh`, `.github/workflows/phat-hanh.yml`):** symlink `/Applications` + `HUONG-DAN-MAC.txt` trong DMG, script cài 1 lệnh bằng `curl` tránh cờ quarantine trình duyệt, và hook ký số Developer ID / `notarytool` tuỳ chọn.

### Fixed (Wave 14)
- Sửa lỗi Z-order `Cài đặt → Tài khoản AI…`: đóng `settings_open` trong `Ac::Open`, đưa `connect::layer` lên trên cùng trong `ui/mod.rs` và ưu tiên `Escape`.
- Sửa bố cục `edit_header` dạng flex không chồng lấn nút Palette/Undo/Redo và nới khoảng cách tab cột trái.

### Added (Wave 13 Parity & Cleanup — PR #16 `a48e46c`)

Hoàn tất 100% parity từ bản tham chiếu độc lập `opendeck-dev` và dọn sạch cảnh báo biên dịch trên toàn workspace 13 crates.

### Added
- **Co-Space-Design v2 trực tiếp trên canvas (`crates/bridge/src/editor/pins.rs`, `crates/app/assets/edit.html`, `crates/app/src/ui/shell.rs`, `crates/app/src/ui/editview.rs`, `crates/app/src/app.rs`):**
  - Thêm lớp ghim góp ý `#pinLayer` & `#pinModeLayer` (`#pinModeHint`, `#pinComposer`) tỉ lệ nghịch `--k`, tự lật thẻ bình luận trái/lên khi sát mép, kèm 2 unit test.
  - Thêm nút **Ghim góp ý** trên header màn sửa khi đang kết nối phòng và thanh cảnh báo không chặn kèm nút **Xin mở khoá** gọn trong thanh trạng thái cố định `EDIT_STATUS` (`26px`, không xô lệch WebView2).
  - Nối đầy đủ IPC (`edit-loaded`, `collab-pin-add`, `collab-pin-resolve`) và hook AI (`record_ai_files`, `on_local_brief_changed`, `on_ai_turn_finished`).
- **Asset Vault — Banner gợi ý khối từ AI & lưu khối đang chọn (`crates/app/src/ui/ai.rs`, `crates/app/src/ui/editview.rs`, `crates/app/src/app.rs`, `crates/bridge/src/editor/mod.rs`):**
  - Nối `reset_ai_turn`, `scan_ai_changed`, `refresh_ai_suggestions`, `on_editor_selection` và lệnh `captureSel`.
  - Hiện banner gọn mời lưu khối HTML/SVG đẹp từ lượt AI (0 token) và thêm hàng 3 nút **Kho · Gợi ý · Lưu khối** trong tab Thành phần.
- **Smart Router UI — Chế độ máy yếu, Đồng hồ token live & Modal xác nhận lượt lớn (`crates/ai/src/service.rs`, `crates/app/src/aictl.rs`, `crates/app/src/app/connect.rs`, `crates/app/src/ui/connect.rs`, `crates/app/src/ui/ai.rs`, `crates/app/src/ui/mod.rs`):**
  - Áp dụng ghi đè `model` theo từng lượt trong `send()` & `new_deck()` mà không sửa `accounts.json`.
  - Nâng cấp hộp **Tài khoản AI** với 2 slot `account::model_id`, công tắc **Chế độ máy yếu (bỏ qua Ollama)**, ô ngưỡng **Hỏi xác nhận vượt N token** (giữ nguyên tuỳ chọn `Tự kiểm hình ảnh view_slides`).
  - Thêm huy hiệu ước tính token offline live ở khung chat và modal xác nhận lượt gửi lớn đủ 4 điểm Z-order WebView2.
- **Bộ triển khai Self-Host `opendeck-relay` (`deploy/relay/`):** `Dockerfile`, `docker-compose.yml`, `Caddyfile.example`, `opendeck-relay.service`, `install-windows-service.ps1`, `README.md`.
- **`CHANGELOG.md`** ở gốc repository.

### Fixed
- Dọn sạch cảnh báo `dead_code` / `unused_*` trên toàn workspace 13 crates.

---

## [Unified 13 Crates — Waves 01–12] - 2026-12-30

Hợp nhất đầy đủ trên nền upstream `antcoai/open-deck` (`v0.1.0`, `b8e8f95`) qua 12 PR xếp chồng (`PR #1 → #12`, `PR #15 → phat-hanh`, `PR #14 → main`), CI `Phát hành` xanh 4/4 nền tảng (`mac-arm64`, `mac-x64`, `win-x64`, `linux-x64`):

- **Wave 01 (`#1`):** Bản vá Windows WebView2/DPI/focus, `crates/app/src/diag.rs`, sửa CRLF 16 khổ và bộ cài NSIS tiếng Việt có icon (`17.95 MB`).
- **Wave 02 (`#2`):** Crate thứ 13 `crates/video` (Blaze TTS, WebVTT, đồng hồ ảo `clock.js`, ffmpeg MP4 1080p, AI viết lời) và nhập `PPTX v2` offline.
- **Wave 03 (`#3`):** Đa ngôn ngữ slide `i18n/<lang>.json` xuyên suốt màn sửa / diễn giả / khán giả QR, kiểm chính tả 3 tầng, 5 mẫu chuẩn (0 token), đặt khối `(x, y)`.
- **Wave 04 (`#4`):** AI Co-pilot Q&A hậu trường, `stable_deck_id` (sửa 403 iframe QR), đồng bộ QR & video 2 màn hình, z-order `Ngôn ngữ`/`Video`, `rust-lld` + `release-fast`.
- **Wave 05 (`#5`):** 24 kỹ năng `SKILL.md` + Sandbox/Eval trong RAM, Multi-AI REST API (OpenAI/Ollama/Anthropic/Gemini) + Smart Router, Skill Hub SQLite/FTS5 (`rusqlite 0.37`), Diff Review.
- **Wave 06 (`#6`):** Asset Vault offline, Brand Kit `.odkit` + AI Studio, Co-Space-Design (`SyncEngine` + WebSocket), rail co dãn Trái/Phải và 5 theme động `pal()` (mặc định `Paper`).
- **Wave 07 (`#7`):** Sửa focus bàn phím AI/Chính tả, chọn nhiều slide, 5 splitter co dãn, 8 tay nắm cảm ứng `PointerEvent` (`#selBox`), đặt khối click/dblclick & `z-order`.
- **Wave 08 (`#8`):** 18 hiệu ứng chuyển trang GPU 60fps + áp dụng mọi slide, khôi phục slash skill picker `/` (`/chinh-ta` 0 token).
- **Wave 09 (`#9`):** Auto-fallback headless Chrome 159 → Edge, `aiVisionMode` (`off`/`once`/`thorough`), auto `no_vision`, nén ảnh các lượt cũ, ngữ cảnh gọn `id|text`.
- **Wave 10 (`#10`):** Căn giữa modal Video, phụ đề đa/song ngữ 2 dòng & xuất hàng loạt; sửa lỗi bootstrapper Edge thoát `ExitStatus(0)` bằng `DevToolsActivePort` & tái sử dụng `Capturer`.
- **Wave 11 (`#11`):** Gia cố CI đa nền tảng (`.gitattributes` LF cho `.sh`/`.yml`, Edge Linux, LibreOffice macOS, `cargo metadata --locked`) và dọn tiến trình headless mồ côi an toàn (`opendeck-(vid-)?chrome-`).
- **Wave 12 (`#12`):** Cập nhật `README.md` & `CLAUDE.md` đầy đủ 13 crates & hướng dẫn đa nền tảng.

---

## [0.1.0] - 2026-12-18 (upstream `antcoai/open-deck`)

- Kiến trúc Rust 12 crates (`deck`, `present`, `bridge`, `app`, `remote`, `relay`, `edit`, `ai`, `gamma`, `capture`, `export`, `replica`).
- 16 khổ `deck::format`, `CloneMode`, `Đám mây`, `Chia sẻ`, `Biểu mẫu/Dữ liệu`, `Mẫu`, `Kho`, `od.js` r5, xuất PDF/PPTX/HTML/MP4/GIF.
- CI đóng gói 4 nền tảng (`.dmg` arm64/x64, `.zip` Windows, `.deb`/`.tar.gz` Linux).

---

## [1.4.0] - 2026-12-11 (tham chiếu Electron cũ)

- Đa AI qua API trực tiếp, cầu nối Web AI 0 đồng, duyệt dàn ý trước khi vẽ, hiệu ứng `data-step`, vẽ ảnh minh hoạ AI, Live Poll/Q&A và 5 bảng màu Sáng/Tối.
