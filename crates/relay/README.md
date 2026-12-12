# opendeck-relay — máy chủ phòng OpenDeck

Cấp phòng cho buổi trình chiếu. Mỗi phòng có mã QR cố định (`https://<máy chủ>/j/<MÃ>`).
Khán giả quét mã là vào xem, không cần chung mạng với máy trình chiếu.

## Chạy

```bash
cargo build --release -p relay          # ra target/release/opendeck-relay
RELAY_ADDR=0.0.0.0:8787 \
RELAY_DATA=/var/lib/opendeck-relay \
RELAY_PUBLIC=https://phong.congty.vn \
RELAY_ADMIN_TOKEN=<chuỗi bí mật> \
./opendeck-relay
```

- `RELAY_ADMIN_TOKEN` không đặt thì máy chủ tự tạo token và lưu ở `$RELAY_DATA/admin-token`.
- Đặt sau một proxy HTTPS. Ví dụ với Caddy:

  ```
  phong.congty.vn {
      reverse_proxy 127.0.0.1:8787
  }
  ```

  Caddy tự chuyển WebSocket và SSE.

## Dùng

- **Trong app:** vào Trình chiếu → *Điện thoại / QR* → *Máy chủ phòng*. Nhập địa chỉ và token quản trị, rồi bấm *Tạo phòng*. Từ đó QR khán giả là QR do máy chủ cấp.
  - App nhớ phòng. Lần sau bật máy chủ QR, app tự vào lại đúng phòng.
  - *Khoá phòng* / *Mở phòng* chặn hoặc cho khán giả vào ngay lập tức.
- **Quản lý:** trang `https://<máy chủ>/admin`. Ở đây có thể tạo phòng, đặt hạn dùng, mở/khoá, xem QR, xoá, và xem app đã nối chưa cùng số người đang xem.
- **Điện thoại:** có thể *Thêm vào màn hình chính* (PWA). Mở lại từ màn hình chính sẽ vào thẳng phòng.

## API

| Phương thức | Đường dẫn | Quyền |
|---|---|---|
| `POST` | `/api/rooms` `{name, ttlHours?}` | quản trị |
| `GET` | `/api/rooms` | quản trị |
| `GET` / `PATCH` / `DELETE` | `/api/rooms/{id}`, PATCH `{enabled?, name?, ttlHours?}` | quản trị hoặc khoá phòng |
| `GET` | `/api/rooms/{id}/qr.svg` | công khai |
| `GET` (WebSocket) | `/api/rooms/{id}/host?key=…` | app trình chiếu |
| `GET` | `/j/{id}` | khán giả (chuyển vào trang xem) |
| mọi phương thức | `/r/{id}/…` | chuyển tiếp tới app |

| `GET` / `POST` | `/api/shares`, POST thân là file HTML, `?title=&download=1&ttlHours=` | quản trị hoặc khoá phòng |
| `GET` / `PUT` / `PATCH` / `DELETE` | `/api/shares/{id}`, PUT thay nội dung, PATCH `{title?, enabled?, download?, password?, ttlHours?, resetStats?}` | quản trị, khoá phòng đã đăng, hoặc khoá sửa |
| `GET` | `/api/shares/{id}/qr.svg` | công khai |
| `GET` / `POST` | `/s/{id}`: trang xem; POST `pw=` để mở khoá mật khẩu; `?download` để tải file | người xem |
| `POST` | `/s/{id}/beacon` | trang xem gửi thống kê |

Quyền "quản trị" và "khoá phòng" gửi qua header `Authorization: Bearer …`.

## Chia sẻ bộ slide qua link

- Trong app: bấm **Chia sẻ** ở thanh trên. App đăng bộ slide dưới dạng một file HTML, đã bỏ ghi chú diễn giả.
  - Link `https://<máy chủ>/s/<mã>` vẫn mở được khi máy trình chiếu đã tắt.
  - Bấm **Cập nhật nội dung** để đăng bản sửa mới. Link và thống kê giữ nguyên.
- Quyền xem:
  - thu hồi hoặc mở lại link;
  - đặt hạn dùng;
  - đặt mật khẩu (lưu dạng băm sha256 có muối);
  - cho hoặc không cho tải file.
- Thống kê (ẩn danh): lượt mở, số người xem khác nhau, thời gian xem từng slide.
- Dữ liệu lưu ở `$RELAY_DATA/shares.json` và `$RELAY_DATA/shares/<mã>/deck.html`. Mỗi bản đăng tối đa `RELAY_SHARE_MAX_MB` (mặc định 80).

Trang báo cho khán giả:
- **Phòng khoá:** "Phòng đang khoá".
- **Hết hạn:** "Phòng đã hết hạn".
- **App chưa nối:** "Chưa bắt đầu", trang tự thử lại.
