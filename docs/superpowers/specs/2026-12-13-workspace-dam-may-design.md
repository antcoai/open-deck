# Workspace đám mây (nhóm D)

Ngày: 2026-12-13

## Quyết định của người dùng

- Workspace chạy trên **một máy chủ tập trung**.
- Tạm thời **đăng nhập bằng email + mật khẩu**.

Mọi thứ khác Claude tự quyết, vì người dùng giao toàn quyền ("làm toàn bộ").

## Mục tiêu

Một nhóm cùng lưu, mở, sửa và góp ý bộ slide trên một máy chủ chung, giống PowerPoint 365 hay Google Slides nhưng tự chạy được.

- **Tài khoản:** email + mật khẩu. Người đầu tiên đăng ký trở thành quản trị. Người sau cần link mời, trừ khi máy chủ bật `RELAY_WS_OPEN_SIGNUP=1`.
- **Thư mục chung:** mỗi thư mục có danh sách thành viên kèm quyền (xem / sửa). Bộ slide trong thư mục thừa hưởng quyền của thư mục.
- **Bộ slide:** lưu dưới dạng gói `.zip`, mỗi lần lưu là một phiên bản mới.
  - Xem lịch sử, tải bất kỳ phiên bản nào, khôi phục một phiên bản cũ (tạo phiên bản mới).
  - Có ảnh xem trước dạng HTML để xem ngay trên web.
- **Chia sẻ cho người cụ thể:** thêm email kèm quyền xem / sửa.
  - Chủ bộ slide và quản trị đổi được quyền.
  - Người có quyền sửa lưu được phiên bản mới.
- **Bình luận** theo từng slide, có trả lời và đánh dấu đã xong.
- **Sửa cùng lúc:**
  - Hiện ai đang mở hoặc đang sửa (tín hiệu mỗi 30 giây).
  - Khi lưu, phải nêu phiên bản gốc. Nếu người khác đã lưu sau đó thì máy chủ báo xung đột (409) kèm tên người lưu. App cho chọn tải bản mới về hoặc lưu thành bộ riêng.
- **Thùng rác:** xoá thì bộ slide vào thùng rác, khôi phục được. Xoá lần nữa trong thùng rác là xoá hẳn.
- **Trang web `/ws`:** đăng nhập, xem thư mục và bộ slide, xem trước, tải về, quản lý thành viên, phiên bản, bình luận. Quản trị có thêm mục người dùng và lời mời.
- **App:** màn "Đám mây".
  - Đăng nhập, xem danh sách, mở một bộ slide (tải về rồi mở như gói .zip).
  - "Lưu lên đám mây" từ bộ slide đang mở, "Đưa bộ slide này lên đám mây".
  - Xem và viết bình luận cho slide hiện tại.

## Không làm (lần này)

- Đồng sửa theo thời gian thực từng ký tự (kiểu Google Docs). Cần mô hình CRDT cho HTML, rất lớn. Lần này dùng khoá mềm + phát hiện xung đột.
- Đăng nhập Google / SSO (người dùng nói "tạm thời"). Sẽ để chỗ để thêm sau.
- Gửi email thật. Link mời và đặt lại mật khẩu do quản trị chép rồi gửi tay.

## Cách làm (Claude quyết)

| Cách | Được | Mất |
|---|---|---|
| **Gắn vào `opendeck-relay` (chọn)** | Một file chạy, cùng HTTPS, cùng thư mục dữ liệu; dùng lại phần chia sẻ `/s/` | relay to hơn |
| Máy chủ riêng `opendeck-ws` | Tách bạch | Thêm một dịch vụ để triển khai, hai cấu hình |
| Dịch vụ sẵn có (Nextcloud/S3) | Ít code | Không có quyền theo bộ slide, bình luận theo slide; phụ thuộc ngoài |

## Chi tiết kỹ thuật

- **Mã nguồn:** module `crates/relay/src/workspace.rs`, đường dẫn API `/api/ws/*`, trang `/ws`.
- **Lưu trữ:**
  - Dữ liệu chung ở `$RELAY_DATA/ws/state.json`, ghi kiểu ghi file tạm rồi đổi tên.
  - Mỗi phiên bản ở `ws/decks/<mã>/v<n>.zip` và `v<n>.html` (bản xem trước, đã bỏ ghi chú diễn giả).
- **Mật khẩu:**
  - Băm PBKDF2-HMAC-SHA256, 120 000 vòng, muối ngẫu nhiên 16 byte; mật khẩu tối thiểu 8 ký tự.
  - Sai 8 lần liên tiếp thì khoá email đó 5 phút.
- **Phiên đăng nhập:**
  - Token ngẫu nhiên 32 byte. Máy chủ chỉ lưu bản băm sha256 của token. Hết hạn sau 30 ngày.
  - App gửi `Authorization: Bearer`. Web dùng cookie `odws` HttpOnly, SameSite=Lax.
  - API đổi dữ liệu bằng cookie phải kèm header `X-OD: 1` để chặn CSRF.
- **Quyền:** chủ bộ slide > quyền sửa > quyền xem. Quản trị chỉ quản lý tài khoản và lời mời, không tự thấy bộ slide riêng của người khác (như Google Workspace). Quyền của một người trên bộ slide là mức cao nhất trong số:
  - quyền gán riêng cho bộ slide;
  - quyền ở thư mục chứa nó;
  - chủ sở hữu.
- **Giới hạn:** gói tối đa `RELAY_WS_MAX_MB` (mặc định 200 MB); mỗi bộ giữ tối đa 50 phiên bản, tự xoá bản cũ nhất.
