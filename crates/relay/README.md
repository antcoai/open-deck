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

## Workspace đám mây (`/ws`)

Bộ slide chung của nhóm: tài khoản email + mật khẩu, thư mục chung, phiên bản, chia sẻ theo email, bình luận theo slide.

- Mở `https://<máy chủ>/ws`. **Người đầu tiên đăng ký trở thành quản trị.** Người sau cần link mời: vào mục *Thành viên* → *Mời người*, rồi gửi link cho họ.
- Muốn ai cũng tự đăng ký được thì đặt `RELAY_WS_OPEN_SIGNUP=1`.
- Token quản trị (`RELAY_ADMIN_TOKEN`) cũng tạo được lời mời qua `POST /api/ws/invites`.
- Trong app OpenDeck:
  - mục **Đám mây** ở thanh bên trái: đăng nhập, xem và mở bộ slide;
  - nút **☁** trên thanh trên của bộ slide: đưa lên, lưu phiên bản mới, bình luận. Có người lưu trước thì app báo xung đột và cho chọn cách xử lý.
- Dữ liệu nằm ở `$RELAY_DATA/ws/`: `state.json` và `decks/<mã>/v<n>.zip|html`. Máy chủ không lưu mật khẩu thô (PBKDF2) và không lưu token thô.
- Biến môi trường:
  - `RELAY_WS_MAX_MB`: dung lượng tối đa một gói, mặc định 200;
  - `RELAY_WS_OPEN_SIGNUP`: cho tự đăng ký không cần link mời.

| API | Việc |
|---|---|
| `POST /api/ws/signup`, `/login`, `/logout`; `GET/PATCH /api/ws/me` | Tài khoản |
| `GET/POST /api/ws/invites`; `GET/PATCH/DELETE /api/ws/users/{id}` | Quản trị |
| `GET/POST /api/ws/folders`; `PATCH/DELETE /api/ws/folders/{id}` | Thư mục chung, thành viên |
| `GET/POST /api/ws/decks`; `GET/PATCH/DELETE /api/ws/decks/{id}` | Bộ slide: quyền, thư mục, thùng rác |
| `GET/PUT /api/ws/decks/{id}/file?base=` | Tải về / lưu phiên bản (409 khi có bản mới hơn) |
| `PUT .../preview`, `POST .../restore?v=`, `POST .../copy` | Bản xem web, khôi phục, tạo bản sao |
| `GET/POST .../comments`; `PATCH/DELETE /api/ws/comments/{id}` | Bình luận |
| `POST .../presence` | Ai đang mở / đang sửa |
| `GET /api/ws/maket`; `GET/PUT/DELETE /api/ws/maket/{id}?updated=` | Kho maket riêng của từng tài khoản (chỉ chủ tài khoản đọc, ghi được); lưu ở `ws/maket/<người dùng>/`, tối đa 500 mẫu, 80 MB mỗi mẫu |

## Kho tài nguyên theo lĩnh vực (`/api/kho`)

Slide tương tác dựng sẵn theo môn / lĩnh vực: trò chơi, công thức có hình minh hoạ chuyển động, mô phỏng, câu hỏi. Người dùng lấy về khi tạo slide:

- Trong app: màn **Sửa** → nút **Kho** dưới danh sách slide. Chọn lĩnh vực ở cột trái, gõ từ khoá, bấm một tài nguyên để chèn sau slide đang chọn.
- Trợ lý AI: công cụ `get_resources` (lọc theo `field`, `q`; lấy HTML bằng `id`).
- App dùng máy chủ phòng đã đặt ở **Kết nối**. Chưa đặt thì dùng máy chủ workspace. Biến `OPENDECK_KHO` ghi đè cả hai.

Ai cũng đọc được kho (không cần đăng nhập). Thêm, sửa, xoá cần token quản trị hoặc tài khoản workspace là quản trị. Dữ liệu nằm ở `$RELAY_DATA/kho/`: `kho.json` và `<id>/{slide.html, thumb}`.

| API | Việc | Quyền |
|---|---|---|
| `GET /api/kho?field=&q=` | `{fields:[{name,count}], total, items}`. `fields` luôn đếm trên cả kho | công khai |
| `GET /api/kho/{id}` | Mô tả một tài nguyên | công khai |
| `GET /api/kho/{id}/slide.html` | HTML slide, trả dạng văn bản, đếm lượt dùng | công khai |
| `GET /api/kho/{id}/thumb` | Ảnh xem trước | công khai |
| `POST /api/kho` `{id?, title, fields[], kind, mode?, about?, edit?, tags?, html}` | Thêm | quản trị |
| `PATCH /api/kho/{id}` (các trường như trên, trừ `html`) | Sửa mô tả | quản trị |
| `PUT /api/kho/{id}/slide.html`, `PUT /api/kho/{id}/thumb` (JPEG/PNG/WebP) | Thay HTML, ảnh | quản trị |
| `DELETE /api/kho/{id}` | Xoá | quản trị |

Slide trong kho viết theo khuôn chuẩn: tài nguyên ở `../assets/`, nạp `../assets/od.js`. App tự chép od.js, thư viện khối và (với bộ không dùng khuôn chuẩn) deck.css vào `assets/mau/`. Slide có `<script>` chứa code được đánh dấu `script: true`. Trợ lý AI không ghi được những slide này.

Kho khởi đầu nằm ở `crates/relay/kho-mau/`: 11 slide cho Toán, Vật lý, Hoá học, Sinh học, Ngữ văn, Địa lý, kèm ảnh xem trước. Nạp lên máy chủ:

```bash
cargo run -p ai --example kho -- nap https://<máy chủ> <token quản trị> crates/relay/kho-mau   # kèm 9 slide tương tác mẫu của app (lĩnh vực "Dùng chung"…)
cargo run -p ai --example kho -- anh crates/relay/kho-mau                                     # chụp lại ảnh xem trước (cần Chrome)
```

Thêm tài nguyên mới vào kho khởi đầu: đặt file vào `slides/`, thêm một mục vào `kho.json`, chạy `anh` rồi `nap`. `nap` cập nhật theo `id` nếu tài nguyên đã có.
