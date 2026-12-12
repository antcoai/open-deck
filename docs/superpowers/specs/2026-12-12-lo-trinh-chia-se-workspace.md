# Lộ trình: chia sẻ slide qua URL, trình chiếu qua đám mây, tương tác, workspace

Ngày: 2026-12-12 · Yêu cầu: "nghiên cứu và làm toàn bộ để full giải pháp" (chia sẻ slide URL, cloud share khi
trình chiếu, tương tác người xem, tính năng kiểu PowerPoint bản workspace).

## Hiện trạng (đã đọc code)

| Có rồi | Ở đâu |
|---|---|
| Khán giả xem trực tiếp qua QR (LAN / Cloudflare / máy chủ phòng) | `remote`, `relay` |
| Máy chủ phòng: phòng cố định, QR do máy chủ cấp, mở/khoá, hạn dùng, trang /admin | `crates/relay` |
| Hỏi đáp, cảm xúc, biểu mẫu 5 loại câu, lưu/xuất kết quả | `remote::model`, `remote::results` |
| Xuất HTML / PDF / PPTX / zip | `crates/export` |

Thiếu lớn nhất: **máy chủ phòng chỉ chuyển tiếp tới app**. App tắt là link chết; không có link xem lại bộ slide,
không có quyền xem, thống kê hay chia sẻ sau buổi.

## Đối chiếu với PowerPoint 365 / Google Slides

| Tính năng phổ biến | OpenDeck | Nhóm |
|---|---|---|
| Chia sẻ link xem (ai có link / cần mật khẩu / hết hạn), thu hồi | chưa | A |
| Cập nhật nội dung mà giữ nguyên link | chưa | A |
| Nhúng (embed) vào web khác, ảnh xem trước khi dán link | chưa | A |
| Thống kê ai/bao nhiêu người xem, xem slide nào lâu | chưa | A |
| Present Live: khán giả xem trên điện thoại, xem lại slide trước | có (tới slide đã chiếu) | B |
| Cho khán giả tải / xem toàn bộ slide sau buổi | chưa | B |
| Báo cáo sau buổi (người xem, Q&A, biểu mẫu, cảm xúc) | rời rạc | B |
| Q&A có bình chọn câu hỏi (upvote), kiểm duyệt | chưa (chỉ ẩn/đánh dấu) | C |
| Quiz có điểm, bảng xếp hạng | chưa (đợt 2 biểu mẫu) | C |
| Lưu bộ slide trên đám mây, mở ở máy khác | chưa | D |
| Chia sẻ quyền sửa, bình luận trên slide, lịch sử phiên bản | chưa | D |
| Đồng sửa thời gian thực | chưa | D |

## Thứ tự làm (quyết định của Claude — người dùng giao toàn quyền "làm toàn bộ")

1. **B1 – Gửi slide cho khán giả** (nhỏ, giá trị cao): công tắc "Cho khán giả xem toàn bộ" khi trình chiếu
   (bỏ giới hạn `maxReached`), nút "Tải PDF" trên trang khán giả khi diễn giả cho phép.
2. **A1–A2 – Xuất bản lên máy chủ phòng, link xem cố định** `https://<máy chủ>/s/<mã>`:
   - App đóng gói bộ slide (đã lọc ghi chú) gửi lên relay; relay lưu tĩnh, phục vụ trang xem riêng
     (điều hướng, toàn màn hình, vuốt trên điện thoại) — không cần app đang mở.
   - Quyền: công khai / mật khẩu / hạn dùng; thu hồi; xuất bản lại giữ nguyên link; tuỳ chọn cho tải PDF.
   - Trong app: nút "Chia sẻ" ở màn bộ slide → hộp thoại tạo link, sao chép, QR, danh sách link đã tạo.
   - Trang /admin của relay liệt kê các bản xuất bản.
3. **A3 – Thống kê xem** (ẩn danh): lượt xem, người xem khác nhau, thời gian trên từng slide; hiện trong hộp
   thoại Chia sẻ.
4. **B2 – Báo cáo sau buổi**: một file Markdown/HTML gộp số người xem cao nhất, Q&A, kết quả mọi biểu mẫu,
   tổng cảm xúc; nút trong popup Tương tác và khi kết thúc trình chiếu.
5. **C1 – Q&A upvote + kiểm duyệt**: khán giả bấm "+1" câu hỏi của người khác, sắp theo số phiếu; tuỳ chọn
   "duyệt trước khi hiện" cho diễn giả.
6. **A4 – Nhúng & xem trước link**: mã `<iframe>`, thẻ Open Graph với ảnh bìa (ảnh slide 1 do `capture` chụp).
7. **C2 – Quiz** (đợt 2 biểu mẫu): đáp án đúng, đếm giờ, tên người chơi, bảng xếp hạng.
8. **D – Workspace đám mây** (tài khoản, thư mục chung, quyền sửa, bình luận, lịch sử phiên bản, đồng sửa):
   **cần người dùng quyết** máy chủ chạy ở đâu và đăng nhập bằng gì (tài khoản riêng / Google / SSO công ty),
   vì nó quyết định lưu trữ, bảo mật và chi phí. Chưa làm cho tới khi có câu trả lời.

## Ràng buộc chung

- Nội dung gửi lên máy chủ **không kèm ghi chú diễn giả** (dùng `strip_notes` như trang khán giả).
- Link chia sẻ khó đoán (≥ 10 ký tự ngẫu nhiên), mật khẩu băm (không lưu thô), giới hạn dung lượng tải lên.
- Relay vẫn là một file chạy duy nhất, lưu trên đĩa (`RELAY_DATA`), không thêm cơ sở dữ liệu ngoài.
- Mọi giao diện tiếng Việt; font Google Fonts.
