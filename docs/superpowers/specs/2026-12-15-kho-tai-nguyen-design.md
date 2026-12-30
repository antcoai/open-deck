# Kho tài nguyên theo lĩnh vực

Ngày: 2026-12-15

## Yêu cầu của người dùng

- Thêm một kho tài nguyên, chia theo từng lĩnh vực, để người dùng dùng khi tạo slide. Ví dụ: trò chơi, công thức toán có hình minh hoạ chuyển động.
- Tài nguyên **tải từ máy chủ về**, không đóng gói sẵn trong app.
- Người dùng bảo "làm đi". Các quyết định dưới đây do Claude tự chọn.

## Thiết kế

- **Một tài nguyên = một slide HTML 1920×1080** theo khuôn chuẩn (`../assets/`, od.js). Cùng định dạng với slide tương tác mẫu (`deck/tuongtac`), nên trình sửa, trợ lý AI và bộ kiểm dùng lại được.
  - Mô tả gồm: `title`, `fields[]` (lĩnh vực, nhiều được), `kind` (Trò chơi, Minh hoạ động, Mô phỏng…), `mode` (none / zones / full), `about` (dùng khi nào), `edit` (sửa chỗ nào), `tags`.
  - Máy chủ tự đánh dấu `script` khi slide có code JS.
- **Máy chủ:** module `relay::kho`, chạy trên máy chủ phòng sẵn có.
  - Đọc công khai, để app mở được kho khi chưa đăng nhập.
  - Ghi cần token quản trị hoặc tài khoản workspace là quản trị.
  - API viết trong `crates/relay/README.md`.
- **App:** nút **Kho** (biểu tượng thư mục) dưới danh sách slide ở màn Sửa. Bảng gồm:
  - cột lĩnh vực có số đếm, ô tìm;
  - lưới ảnh xem trước. Bấm một tài nguyên thì chèn sau slide đang chọn; phần "Sửa:" thành ghi chú của slide.
- **Đường dẫn tài nguyên khi chèn:** dùng `ai::mau::prepare_html`, chung với slide mẫu.
  - Bộ không dùng khuôn chuẩn thì deck.css được chép vào `assets/mau/`.
  - `od.js` và `assets/lib/` luôn trỏ vào `assets/` của bộ, trình sửa tự chép khi ghi.
- **Địa chỉ máy chủ:** lần lượt `OPENDECK_KHO`, máy chủ phòng (Kết nối), máy chủ workspace.
- **Trợ lý AI:** công cụ `get_resources` (`field`, `q`, `id`). Lời dặn hệ thống bảo AI gọi công cụ này trước khi làm slide cho một môn cụ thể. Không có kho thì quay về `get_interactive`.
- **Kho khởi đầu** `crates/relay/kho-mau/`: 11 slide không có code JS cho 6 lĩnh vực, kèm ảnh xem trước.
  - Minh hoạ động viết bằng CSS `@keyframes` / SVG. Nút "Chạy lại" dùng `data-od-on="click: play .cd"`.
  - Công cụ `cargo run -p ai --example kho -- anh|nap …`. `nap` mặc định kèm 9 slide tương tác mẫu của app.

## Cách khác đã cân nhắc

- **Đóng gói kho trong app**, như 20 slide mẫu. Bị loại: người dùng muốn tải từ máy chủ, cập nhật kho không cần ra bản app mới.
- **Tài nguyên là cả bộ slide `.zip`.** Để sau. Nhu cầu hiện tại là lấy từng "nguyên liệu" (một game, một hình động) chèn vào bài đang làm.
- **Tài nguyên dạng khối nhỏ (đoạn HTML) chèn vào slide đang có.** Để sau. Cần trình sửa ghép bố cục; slide trọn vẹn dùng được ngay và AI chép theo dễ hơn.

## Chưa làm

- Trang web quản lý kho (hiện đưa lên bằng API / `nap`).
- Người dùng thường tự đóng góp tài nguyên, kiểm duyệt.
- Xem thử chạy được ngay trong bảng chọn (hiện chỉ có ảnh tĩnh).
