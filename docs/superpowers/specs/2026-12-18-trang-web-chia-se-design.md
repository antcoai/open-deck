# Trang web bằng OpenDeck, chia sẻ qua link

Ngày: 2026-12-18 · Trạng thái: chờ duyệt

## Mục đích

Ngoài slide, người dùng tạo được một **trang web** trong OpenDeck rồi gửi link. Người nhận mở link bằng trình duyệt (phần lớn trên điện thoại), không cần cài gì, và đọc được thoải mái như một trang web thật: cuộn dọc, co giãn theo màn hình.

Người tạo vẫn sửa trang trong app như sửa slide. Bấm *Cập nhật nội dung* là người giữ link thấy bản mới, link giữ nguyên.

## Mục tiêu

- Có khổ mới "Trang web" ở màn hình bắt đầu, cạnh các khổ Trình chiếu, In ấn, Mạng xã hội, Banner.
- Trang co giãn thật. Trên máy tính có nhiều cột, trên điện thoại dồn thành một cột, chữ đủ lớn để đọc mà không phải phóng to.
- Trong trình sửa, xem thử được ở hai cỡ "Máy tính" và "Điện thoại".
- Đăng bằng nút **Chia sẻ** đang có. Link `/s/<mã>`, mật khẩu, hạn dùng, thu hồi, cho tải file và thống kê vẫn giữ nguyên.
- Người xem thấy một trang cuộn, không có trình chiếu slide. Thống kê đếm thời gian xem theo từng mục.
- Trợ lý AI tạo và sửa được trang web theo quy tắc co giãn.

## Không làm (lần này)

- Người nhận link sửa trang trên trình duyệt. Đã chọn: chỉ người tạo sửa, và sửa trong app.
- Trang web nhiều trang con (`/gioi-thieu`, `/lien-he`). Chỉ làm một trang dài gồm nhiều mục.
- Tên miền riêng, SEO, để Google tìm thấy. Trang chia sẻ vẫn để `noindex` như bây giờ.
- Trình dựng kéo thả khối kiểu Wix.
- Form thu thập thông tin trên trang web. Nút kêu gọi chỉ là liên kết: điện thoại, email, Zalo, link ngoài.

## Không được để xảy ra

- Mở trên điện thoại mà chữ bé tí, hoặc phải kéo ngang. Đây là lý do chọn cách này, hỏng chỗ này là hỏng cả tính năng.
- Cập nhật nội dung mà link đổi, hoặc mất thống kê.
- Bộ slide và các khổ cũ chạy khác đi (xuất HTML, chia sẻ, trình chiếu).

## Các cách đã cân nhắc

| Cách | Nội dung | Được / mất |
|---|---|---|
| A. Trang cố định xếp chồng | Khổ 1440×900, mỗi trang một mục, thu phóng theo bề ngang | Nhanh, dùng lại hết. Nhưng trên điện thoại chữ còn ~30%, không đọc được. **Bỏ.** |
| **B. Trang co giãn thật** | Mỗi trang trong bộ là một mục viết co giãn (chiều cao theo nội dung, xếp lại theo bề ngang). Xem thử máy tính/điện thoại. Đăng qua Chia sẻ | Đọc được trên điện thoại. Phải sửa chỗ trình sửa, xuất file và AI đang giả định khung cố định. **Đã chọn.** |
| C. Trình dựng web riêng | Làm lại trình sửa kéo thả khối | Gần như làm lại từ đầu, không dùng được gì của OpenDeck. **Bỏ.** |

## Thiết kế

### 1. Khổ "Trang web" (`crates/deck/src/format.rs`)

Thiết kế này dựa trên phần khổ đã commit ở `8eea410`. `Group::Web`, `Layout::Web`, `is_web()` và khổ `web-page` chưa có, phải viết mới.

- Thêm `Group::Web` ("Trang web") và `Layout::Web`.
- Thêm khổ `web-page` tên "Trang web", kích thước danh nghĩa 1440×900. Đây là bề ngang thiết kế trên máy tính, chiều cao không có ý nghĩa. `is_slides()` trả về false.
- Thêm `Format::is_web()`. Mọi chỗ đang dựa vào "khung cố định" thì kiểm tra hàm này.
- Gói vẫn lưu `"format": "web-page"` và `"size": [1440, 900]` như các khổ khác. Đọc và ghi gói không đổi.

### 2. Mục (mỗi "trang" trong bộ là một mục)

- Mỗi file trong `slides/` là một mục của trang, theo đúng thứ tự trong bộ. Thanh trái của app vẫn là danh sách mục. Thêm, xoá, kéo đổi thứ tự dùng chung code với slide.
- Một mục là một tài liệu HTML riêng, đặt `<body class="web">` và **không** dùng `#fit` cũng như phép thu phóng `fit()` của `deck.js`. Nội dung dùng đơn vị co giãn (`clamp()`, `%`, `rem`, flex, grid), không đặt chiều cao px cố định, và có một mốc đổi bố cục ở 720px.
- Mục vẫn nạp đủ bộ chạy của slide (`deck.js`, `od.js`, cầu nối `window.__od`), nên các khối tương tác (`<od-game>`, kho mẫu) và công cụ sửa vẫn dùng được. Lúc xuất, file vẫn được nhúng bằng `used()` và shim như bản HTML hiện có. `deck.js` bỏ qua `fit()` và chân trang khi body có lớp `web`. *(Quyết định của mình.)*
- Có một file CSS chung là `assets/web.css`. File này chứa biến màu, font, khung nội dung (`max-width` ~1200px, căn giữa), các lớp `.cols-2/.cols-3` (dồn về một cột khi hẹp), `.btn`, và menu đầu trang (trên điện thoại thu thành nút ☰).
- Mỗi mục có mã ổn định, ghi ở `<body class="web" data-id="gioi-thieu">`. Mã sinh từ tiêu đề lúc tạo mục (bỏ dấu, nối bằng gạch ngang, thêm `-2`, `-3`… nếu trùng) và **không đổi** khi đổi thứ tự, đổi tên file hay đổi tiêu đề. Liên kết `href="#gioi-thieu"` ở menu cuộn tới mục có mã đó. Mục nào thiếu `data-id` (do người dùng hoặc AI sửa mất) thì lấy tên file bỏ số đầu, và app ghi lại mã vào file ở lần lưu sau. *(Quyết định của mình.)*
- Khuôn khởi đầu (`crates/ai/src/khuon.rs`, `Layout::Web`) gồm 5 mục: Đầu trang (menu và hero có nút kêu gọi), Giới thiệu, Tính năng (3 cột), Số liệu hoặc cảm nhận, Liên hệ kèm chân trang.

### 3. Trình sửa trong app

- Ở khổ web, khung sửa (`__od/edit.html`) hiện mục ở **bề ngang xem thử** thay cho khung w×h cố định. Bề ngang máy tính là 1280, điện thoại là 390. Chiều cao theo nội dung. Mục được thu cho vừa bề ngang vùng sửa, phần thừa thì cuộn dọc.
- Thanh trên có nút chuyển 🖥 Máy tính / 📱 Điện thoại, chỉ hiện ở khổ web.
- Ảnh thu nhỏ ở thanh trái chụp mục ở bề ngang 1280, cắt theo tỉ lệ 16:9 từ trên xuống.
- Nút **Trình chiếu** đổi thành **Xem trang**. Nút này mở trang ghép đầy đủ (như bản người xem sẽ thấy) trong một cửa sổ cuộn được. Ở khổ web không có chế độ trình chiếu và ghi chú người nói.
- Các công cụ sửa chữ, ảnh, màu, kiểu dáng vẫn dùng như cũ. Thao tác nào giả định vị trí tuyệt đối (kéo thả phần tử theo toạ độ) thì tắt ở khổ web.

### 4. Xuất thành một file HTML (`crates/export`)

- Thêm `export::web_html(deck, out, cancel, public)`. Hàm này ghi một file HTML tự chứa, giống cách `html.rs` nhúng file bằng base64 và dùng lại `used()` cùng `strip_notes()`.
- Mỗi mục hiển thị trong một `iframe` xếp chồng từ trên xuống, rộng 100%. Chiều cao tự khớp nội dung: mục báo chiều cao lên bằng `postMessage`, báo lại khi đổi cỡ màn hình. Dùng iframe để CSS của các mục không đè lên nhau.
- Bấm liên kết `#mã-mục` bên trong iframe thì trang ngoài cuộn tới mục đó. Liên kết ra ngoài mở trong tab mới.
- `<meta viewport>`, tiêu đề, `og:title` và `og:description` lấy từ tên bộ.
- Menu *Xuất → HTML* ở khổ web dùng hàm này.

### 5. Chia sẻ (`crates/relay/src/share.rs`, `crates/app/src/sharectl.rs`)

- Ở khổ web, app gửi file từ `web_html` thay cho `html_public`. Cả lúc tạo lẫn lúc cập nhật (`PUT`), app đều gửi kèm `?kind=`. Nếu bộ đổi khổ sau khi đã chia sẻ, máy chủ đổi `kind` theo và giữ link cùng thống kê đã có. App hiện tại chưa có chỗ đổi khổ nên trường hợp này hiếm gặp. Nút Chia sẻ, Cập nhật nội dung và các quyền giữ nguyên.
- Bản đăng có thêm trường `kind`: `"deck"` (mặc định, nên dữ liệu cũ vẫn đọc được) hoặc `"web"`. App gửi `?kind=web` khi tạo.
- Với `kind=web`, `view()`:
  - ghi `og:description` thành "Trang web chia sẻ qua OpenDeck";
  - thống kê theo **mục đang hiện trên màn hình** (IntersectionObserver) thay cho `location.hash`. Trang gửi `{v, sec: "<mã mục>", ms}`. Máy chủ cộng vào một bảng mới `Stats.section_ms` theo mã mục, nên thêm, xoá hay đổi thứ tự mục cũng không làm thời gian xem bị cộng nhầm sang mục khác. Bản đăng kiểu `deck` vẫn dùng `slide_ms` như cũ. Hộp Chia sẻ hiện thời gian theo tên mục của bản hiện tại; mục đã bị xoá thì gộp vào dòng "Mục đã xoá". *(Quyết định của mình.)*
  - nếu cho tải file thì nút ⬇ hiện ở góc dưới phải, vì trang web không có thanh `nav` của trình xem slide.
- Chữ trong hộp Chia sẻ và trang báo lỗi đổi "bộ slide" thành "trang web" khi `kind=web`.

### 6. Trợ lý AI (`crates/ai`)

- `describe()`/gợi ý của khổ web nêu rõ các quy tắc: mỗi file là một mục; viết co giãn, ưu tiên điện thoại; không đặt chiều cao px cố định, không dùng `position:absolute` để bố cục; chữ thân ≥ 16px trên điện thoại; dùng lớp có sẵn trong `web.css`; menu trỏ tới `#mã-mục`.
- Công cụ chụp hoặc so sánh mục (`capture`) chụp ở cả 1280 và 390 để AI tự kiểm tra bản điện thoại.

### 7. Kiểm thử

- `deck`: khổ web hợp lệ, `is_web`, đọc và ghi gói khổ web.
- `export`: `web_html` có đủ mục, có viewport, không có ghi chú.
- `relay`: tạo bản đăng `kind=web`, dữ liệu cũ thiếu `kind` đọc ra `deck`, `view()` chèn đúng đoạn thống kê.
- Tự kiểm tra (`scripts/selftest-app.sh`, trên Xvfb riêng): thêm bước tạo trang web, chuyển xem thử điện thoại, rồi Xem trang. Mỗi bước chụp ảnh.
- Kiểm tra bằng mắt: mở file xuất ở bề ngang 390 và 1280 trong Chrome ẩn. Chữ đọc được, không có thanh cuộn ngang.

## Lưu ý khi làm

Trong cùng thư mục làm việc này đang có một phiên khác sửa dở `app.rs`, `shell.rs`, `start.rs`, `format.rs` (bỏ khổ 4:3) và `export`. Tính năng này làm trên một nhánh riêng tách từ `rust-rewrite` (git worktree riêng), để hai bên không ghi đè lên nhau. Việc bỏ khổ 4:3 không thuộc thiết kế này.

## Người làm tự quyết

- Kiểu chữ và màu của khuôn khởi đầu (chỉ dùng Google Fonts).
- Chi tiết dựng khung sửa co giãn trong `edit.html`.
- Cách sắp code giữa `html.rs` và hàm xuất web mới.

## Quyết định của mình (người dùng có thể đổi)

- Thống kê theo mã mục, không theo thứ tự.
- Mã mục lưu ở `data-id` và không đổi.
- Mục vẫn nạp bộ chạy của slide để khối tương tác hoạt động.
- Ghép các mục bằng iframe, không gộp CSS vào chung một tài liệu, để tránh các mục đè kiểu của nhau.
- Đổi "Trình chiếu" thành "Xem trang" ở khổ web.
- Giữ `noindex` cho trang chia sẻ.
