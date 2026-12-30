# Trang web bằng OpenDeck — Kế hoạch làm

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Thêm khổ "Trang web" (một trang cuộn, co giãn, gồm nhiều mục), xuất thành một file HTML, và chia sẻ qua link `/s/<mã>` có thống kê theo mục.

**Architecture:** Mỗi trang trong bộ là một mục HTML co giãn (`<body class="web" data-id="…">`, `assets/web.css`). Trong app, mục hiện trong khung nhìn cố định: máy tính 1440×900, điện thoại 390×844. Mục dài hơn khung thì cuộn bên trong khung, nhờ vậy stage, trình sửa và bridge gần như không phải đổi. Khi xuất, các mục được xếp chồng thành iframe tự khớp chiều cao. Máy chủ đánh dấu bản đăng là `kind=web` và cộng thời gian xem theo mã mục.

**Tech Stack:** Rust (deck, ai, export, relay, remote, app/Iced), JS thuần cho trình xem.

**Spec:** `docs/superpowers/specs/2026-12-18-trang-web-chia-se-design.md`

## Global Constraints

- Giao diện, chú thích code và commit viết bằng tiếng Việt. Chỉ dùng font Google Fonts.
- Khổ `web-page`: 1440×900, nhóm "Trang web". Khung xem thử điện thoại 390×844.
- Mốc đổi bố cục 720px. Chữ thân ≥ 16px trên điện thoại.
- Bản đăng cũ không có `kind` thì đọc ra `"deck"`. Thống kê `slideMs` của bộ slide giữ nguyên.
- Test chạy bằng `cargo test -p deck -p ai -p export -p relay -p remote -p opendeck`. Tự kiểm tra chạy trên Xvfb riêng, không dùng `:0`.

## Review Focus

- Mục bị sửa mất `data-id`: thống kê và menu dùng tên file bỏ số đầu (task 2 và 3 test việc này).
- Liên kết `#mã` trỏ tới mục không tồn tại: không làm gì, không báo lỗi (task 3).
- Bản đăng cũ không có `kind` và `sectionMs` vẫn đọc được (task 4).
- Bản đăng `kind=web` mà beacon gửi `s` dạng số (trang cũ còn mở): vẫn cộng vào `slideMs` (task 4).
- Bộ slide thường: xuất HTML và chia sẻ không đổi gì (các test cũ của export và relay vẫn qua).

---

### Task 1: Khổ "Trang web" (`crates/deck/src/format.rs`)

**Produces:** `Group::Web`, `Layout::Web`, `Format::is_web(&self) -> bool`, khổ `"web-page"`, `pub const WEB_PHONE: (u32, u32) = (390, 844)`, `Deck::is_web(&self) -> bool` (trong `lib.rs`).

- [ ] Test `trang_web`: `find("web-page")` có kích thước (1440, 900), `is_web()` đúng, `!is_slides()`, `Group::ALL` có `Web`. Test cũ `khong_trung_ma_va_hop_le` vẫn qua.
- [ ] Viết code, `cargo test -p deck`, commit.

### Task 2: Khuôn trang web và AI (`crates/ai`)

**Consumes:** Task 1. **Produces:** `khuon::WEB_CSS: &str` (nội dung `assets/web.css`), `khuon::section_id(file: &str, html: &str) -> String`, `khuon::slug_id(title: &str) -> String`.

- [ ] `khuon::pages` với `Layout::Web` trả về 5 mục: `01-dau-trang.html` (menu + hero), `02-gioi-thieu.html`, `03-tinh-nang.html` (`.cols-3`), `04-so-lieu.html`, `05-lien-he.html`. Mỗi mục là `<body class="web" data-id="…">`, nạp `../assets/web.css`, `../assets/config.js`, `../assets/deck.js`, không có `#fit`/`.stage`. Menu trỏ tới `#gioi-thieu`, `#tinh-nang`, `#so-lieu`, `#lien-he`.
- [ ] `new_deck_dir_in` ghi thêm `assets/web.css` khi `f.is_web()`.
- [ ] Gợi ý (`hint`) của khổ và `prompt.rs` nêu các quy tắc co giãn trong spec mục 6.
- [ ] Test: tạo bộ `web-page` thì có 5 trang và `assets/web.css`; mục không có `class="stage"`; `section_id("slides/02-gioi-thieu.html", "<body class=\"web\">")` trả về `"gioi-thieu"`; có `data-id="x"` thì trả về `"x"`; `slug_id("Liên hệ")` trả về `"lien-he"`.
- [ ] Commit.

### Task 3: Xuất trang web (`crates/export`)

**Consumes:** `khuon::section_id` (chép logic vào export để không phụ thuộc ai: `export::section_id`). **Produces:** `export::web_html(deck: &Deck, out: &Path, cancel: &dyn Fn() -> bool, public: bool) -> io::Result<()>`; `Kind::Html` gọi hàm này khi `deck.is_web()`.

- [ ] `webplayer.js`: dùng lại cách nhúng của `player.js`. Mỗi mục một iframe `srcdoc`, rộng 100%, `id` = mã mục. Trong mỗi mục chèn đoạn script: báo `{deck:'h',h}` khi đổi cỡ (ResizeObserver), chặn bấm `a[href^="#"]` để báo `{deck:'go',id}`, và mở link ngoài ở `_blank`. Trang ngoài đặt chiều cao iframe, cuộn tới `#id` khi có, còn `#id` không tồn tại thì bỏ qua. Trang có `<meta viewport>`, `og:title`, nền trắng, không có thanh `nav`.
- [ ] Test `web_html_co_du_muc`: file ra có 5 iframe-mục (đếm theo mã trong JSON `sections`), có `name="viewport"`, có `"gioi-thieu"`, không có `class="notes"` khi `public`. Test `section_id_khi_mat_data_id`.
- [ ] Commit.

### Task 4: Máy chủ và client chia sẻ (`crates/relay`, `crates/remote`)

**Produces:** `Share.kind: String` (mặc định `"deck"`); `Stats.section_ms: BTreeMap<String,u64>`; `?kind=web|deck` cho POST và PUT; beacon `{v, sec, ms}`; trong JSON trả về có `kind` và `stats.sectionMs`. Bên remote: `ShareInfo.kind`, `ShareStats.section_ms`, và `publish_share`/`update_share` nhận thêm `kind: &str`.

- [ ] `view()` khi `kind=="web"`: `og:description` = "Trang web chia sẻ qua OpenDeck". Đoạn thống kê dùng IntersectionObserver trên `iframe[data-sec]` (mục chiếm nhiều màn hình nhất). Nút ⬇ cố định ở góc dưới phải. Khi `kind=="deck"` thì giữ đoạn cũ.
- [ ] Test relay: tạo với `kind=web`, beacon `sec:"gioi-thieu"` cộng vào `sectionMs`; mã mục dài quá 64 ký tự hoặc có ký tự lạ thì bỏ qua; PUT `?kind=deck` đổi kind và giữ thống kê; JSON cũ thiếu `kind` đọc ra `"deck"`.
- [ ] Commit.

### Task 5: App (`crates/app`)

**Consumes:** task 1–4.

- [ ] `sharectl`: bộ web thì dùng `export::web_html(…, true)` và gửi `kind`. Hộp Chia sẻ đổi chữ "bộ slide"/"slide" thành "trang web"/"mục". Thống kê theo `section_ms`, tên mục lấy theo mã mục của bản hiện tại, mục không còn thì vào dòng "Mục đã xoá".
- [ ] Xem thử: `App.web_phone: bool`. `deck_size()` trả về `WEB_PHONE` khi bộ là web và đang bật điện thoại. Thanh trên hiện nút "🖥 Máy tính / 📱 Điện thoại" (chỉ ở bộ web). Đổi chế độ thì tạo lại các webview.
- [ ] Ở bộ web, nút "Trình chiếu" thành "Xem trang": xuất `web_html` vào cache rồi mở bằng trình duyệt hệ thống.
- [ ] Ở trang chủ, nhóm "Trang web" hiện trong hàng chọn khổ (đã tự có qua `Group::ALL`). Nhãn nút là "Tạo trang web".
- [ ] `cargo build -p opendeck`, chạy test. Tự kiểm tra trên Xvfb: tạo trang web, chụp màn bộ, bật điện thoại, chụp lại. Commit.
