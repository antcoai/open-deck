# Clone ảnh, clone web, lấy phong cách, hiệu ứng

## Vì sao

Team và người dùng app muốn tự làm những việc mà hiện chỉ làm được qua skill `thiet-ke-slide` của Claude Code:
dựng slide từ ảnh hoặc trang web, lấy phong cách của mẫu, và có nhiều hiệu ứng hơn. Đích là làm được ngay trong app,
không cần chạy script.

## Phạm vi (người dùng chọn: cả ba kiểu clone + hiệu ứng)

- **A. Sao y bố cục** từ ảnh hoặc link: slide gần giống bản gốc (vị trí, màu, font), chữ sửa được.
- **B. Lấy phong cách** từ ảnh hoặc link: màu và font áp lên bộ slide.
- **C. Lấy nội dung web**: link trang → bộ slide trình bày nội dung, giao diện theo bộ slide.
- **Hiệu ứng**: thêm kiểu xuất hiện, chuyển slide, chuyển động lặp trong trình sửa; bộ cũ dùng được.

Không làm: vượt đăng nhập hay paywall, tải hàng loạt, nhúng font không phải Google Fonts.

## Cách làm (người dùng chọn cách 3: kết hợp)

App tự đo những gì có số liệu thật; trợ lý AI lo phần phải hiểu. Đã cân nhắc:
1. giao hết cho AI (nhanh làm, nhưng web chỉ đoán từ ảnh, kết quả thất thường);
2. app tự làm hết (OCR tiếng Việt cục bộ yếu, C cần AI) → bỏ.

### Crate mới `replica`
- `image`: bảng màu (k-means), đo khối (nền theo viền, gom vùng), cắt ảnh, chấm điểm giống (0–100, 3×3 ô lệch nhất)
  và ảnh so sánh (gốc | bản dựng / chồng | khác biệt). Chuyển từ `palette.py`, `blocks.py`, `compare.py`.
- `fonts`: tên font gốc → font Google Fonts có tiếng Việt (bảng thay thế như Arial→Arimo), tải woff2 về `assets/fonts`.
- `web`: mở trang trong Chrome headless (cho Internet, chặn localhost/mạng nội bộ), đo phần tử
  (chữ, ảnh, SVG, khối màu) theo khung 1920 rộng, cắt thành các màn 1080 cao, rút nội dung chính (markdown), chụp ảnh.
  Chuyển từ `mau_web.mjs`.
- `build`: phần tử đã đo → slide HTML toạ độ tuyệt đối dùng `deck.css` (chuyển từ `dung_html.py`), ảnh vào `assets/mau/`.
- `style`: phong cách (màu nền/chữ/nhấn, font tiêu đề/thân) → khối CSS có đánh dấu cuối `deck.css`, chạy lại thì thay.

### Trợ lý AI: công cụ mới
- `clone_web {url, mode: layout|content|style, max}`: layout dựng slide luôn (không cần AI viết HTML);
  content trả nội dung + ảnh đã tải; style trả màu/font + ảnh chụp.
- `analyze_image {id}`: số đo khối + bảng màu + ảnh đánh số khối của ảnh đính kèm.
- `compare_slide {slide, id}`: điểm giống + ô lệch + ảnh so sánh, để AI sửa vòng lặp tới ≥ 90.
- `crop_image {id, x, y, w, h}`: cắt phần ảnh gốc (logo, ảnh) vào bộ slide.
- `apply_style {colors, heading_font, body_font}`: áp phong cách cả bộ.
Lời dặn hệ thống thêm mục quy trình clone.

### Giao diện
Trang chủ, dưới ô "Tạo slide": hàng nút chọn kiểu: Clone ảnh · Clone trang web · Lấy phong cách · Slide từ trang web.
Chọn kiểu thì đổi gợi ý trong ô (dán link / đính kèm ảnh) và gửi kèm chỉ dẫn cho trợ lý.

### Hiệu ứng
- Gói `chuyen-dong` (mask, grow, growx, flip, tilt, stamp, split, slidein; m-float, m-shine, m-orbit…) đưa vào khuôn
  `deck.css`; bộ cũ được tự thêm gói khi lưu slide dùng kiểu mới.
- Trình sửa: danh sách kiểu xuất hiện, chuyển slide (thêm push, wipe, iris đã có trong trình chiếu), chuyển động lặp.

## Ràng buộc
- Font chỉ từ Google Fonts (OFL); font gốc khác → font gần nhất.
- Chrome dùng cho web phải chặn địa chỉ nội bộ (127.0.0.0/8, 10/8, 172.16/12, 192.168/16, link-local, ::1, fc00::/7).
- Ảnh trong mẫu chỉ để dựng thử; nhắc người dùng thay trước khi phát hành.
- Cần tài khoản AI cho clone ảnh, B và C (như "Tạo slide" hiện nay).

## Để người làm tự quyết
Ngưỡng đo khối, số màn tối đa (mặc định 6), bố cục hàng nút.
