# Mini game, biểu mẫu thu thập thông tin, màn quản lý dữ liệu — thiết kế (đợt 2)

Ngày: 2026-12-12 · Trạng thái: đang làm (người dùng yêu cầu "làm ngay", không qua bước duyệt — các quyết định dưới đây
là của người làm, ghi lại để người dùng xem và sửa).

## 1. Mục đích

Xây tiếp trên biểu mẫu tương tác đợt 1 (`2026-12-12-bieu-mau-tuong-tac-design.md`):

1. **Mini game "Đố vui"**: diễn giả soạn câu hỏi có đáp án đúng, khán giả đặt biệt danh, trả lời trên điện thoại theo
   từng câu có đếm giờ, điểm theo tốc độ, bảng xếp hạng trên màn chiếu.
2. **Quay số trúng thưởng**: chọn ngẫu nhiên một người trong số người đã tham gia (biệt danh hoặc họ tên), hiện lên màn
   chiếu. Dùng được cho đố vui và biểu mẫu thu thập.
3. **Biểu mẫu "Thu thập thông tin"**: họ tên, email, số điện thoại, câu tự do, chọn một/nhiều; trường bắt buộc; ô đồng ý
   (nội dung do diễn giả soạn). Gửi một lần cả biểu mẫu. Kết quả **không bao giờ** lên màn chiếu, chỉ hiện số người đã gửi.
4. **Màn "Dữ liệu"** trong app (nút ở thanh trái): mọi lần chạy của mọi bộ slide; lọc theo loại, tìm kiếm; xem chi tiết
   từng người; xoá một người (quyền xoá dữ liệu), xoá cả lần chạy; xuất CSV/Markdown; xuất gộp danh bạ từ mọi biểu mẫu
   thu thập.

## 2. Quyết định chính

- Một biểu mẫu có **loại** (`kind`): `survey` (mặc định, như đợt 1), `quiz`, `collect`. Lưu cùng `engage.forms`
  trong `deck.json`, thiếu `kind` = `survey` nên đọc được dữ liệu cũ.
- Loại câu theo loại biểu mẫu:
  - survey: single, multi, wordcloud, text, scale (như cũ).
  - quiz: single, multi; mỗi câu có `correct` (chỉ số đúng) và `seconds` (5–120, mặc định 20).
  - collect: name, email, phone (mới), text, single, multi; mỗi câu có `required`. Biểu mẫu có `consent` (chữ ô đồng ý;
    trống = không cần ô đồng ý).
- Điểm đố vui: đúng = `round(1000 × (1 − 0,5 × thời gian trả lời / thời gian câu))`, sai/không trả lời = 0. Chọn nhiều
  chỉ đúng khi trùng khớp hoàn toàn. Trễ quá hạn 1 giây (bù độ trễ mạng) bị từ chối.
- Đố vui do diễn giả điều nhịp bằng một nút "Tiếp": Phòng chờ → Câu 1 → Đáp án → Bảng xếp hạng → Câu 2 … → Kết quả cuối.
  Hết giờ thì app tự chuyển sang Đáp án.
- Đáp án đúng **không** gửi cho điện thoại trước khi lộ đáp án (bản cho khán giả lọc bỏ `correct`).
- Điện thoại hỏi điểm của chính mình qua `GET /watch/me` (snapshot khán giả là chung cho mọi người).
- Đường mới: `POST /watch/join` (biệt danh), `POST /watch/submit` (gửi cả biểu mẫu thu thập), `GET /watch/me`.
- Dữ liệu cá nhân chỉ lưu trên máy diễn giả, trong thư mục kết quả như đợt 1 (không nằm trong gói slide). Mỗi lần chạy
  lưu thêm tên/đường dẫn bộ slide để màn Dữ liệu hiển thị.
- Biệt danh 1–20 ký tự, không trùng (không phân biệt hoa thường). Email kiểm tra dạng `a@b.c`; SĐT 8–15 chữ số, cho
  phép `+`, dấu cách, `.`, `-`, `()`.

## 3. Không làm đợt này

Tự xoá dữ liệu sau N ngày; gộp trùng danh bạ; gửi email cảm ơn; xáo trộn câu/lựa chọn; ảnh trong câu hỏi; đội chơi;
trò chơi khác ngoài đố vui và quay số.

## 4. Kiểm thử

- `deck`: đọc/ghi `kind`, `correct`, `seconds`, `required`, `consent`; kiểm tra lỗi theo loại.
- `remote::model`: tham gia/biệt danh trùng, nhịp đố vui, chấm điểm, trễ hạn, không lộ đáp án; gửi biểu mẫu thu thập
  (thiếu trường bắt buộc, email/SĐT sai, gửi hai lần, thiếu đồng ý); quay số.
- `remote::results`: CSV đố vui/thu thập, xuất gộp danh bạ, xoá một người.
- `remote` tests/server.rs: `/watch/join`, `/watch/submit`, `/watch/me`.
- `bridge::overlay`: HTML các thẻ mới (phòng chờ, câu đố, đáp án, bảng xếp hạng, thu thập, quay số).
