# OpenDeck (Rust)

Đây là codebase chính. Bản Electron ở `~/html-presenter/src` chỉ dùng để đối chiếu, không thêm tính năng ở đó.

## Cấu trúc

| Crate | Vai trò |
|---|---|
| `app` | Giao diện Iced (8 theme động + WebView2 live sync, hướng dẫn ngữ cảnh 2 lớp & Hub `?`), nhiều cửa sổ. Slide hiển thị trong webview wry. |
| `bridge` | WASM chạy trong trang slide, đặt ở `window.__od` (18 hiệu ứng GPU, kéo/resize cảm ứng, `pins.rs`, `data-od-slide`). |
| `deck` | Đọc và ghi gói slide, 16 khổ `format`, `import_html` (6 bộ nhận diện gồm Document-Scroll), `pptx` v2, `vault`, `templates`. |
| `present` | Logic trình chiếu. |
| `remote` | Máy chủ cho điện thoại và QR. Module `remote::relay` dùng để nối máy chủ phòng. |
| `relay` | Máy chủ phòng `opendeck-relay` (kèm `deploy/relay/`). Xem `crates/relay/README.md`. |
| `edit` | Sửa slide byte-exact, kiểm chính tả (`<br>`/`s*` SVG) và đa ngôn ngữ `i18n`. |
| `ai` | Trợ lý AI (timeout `180s`/`300s`, tự chia lô `i18n`, 24 skills + Sandbox, Smart Router, Co-pilot). |
| `gamma` | Tạo slide bằng Gamma. |
| `capture`, `export` | Chụp ảnh slide (Chrome/Edge auto-fallback, `DevToolsActivePort`, `open_local_page`, dọn tiến trình mồ côi đa nền tảng) và xuất file. |
| `replica` | Nhân bản / tái dựng giao diện trang web & DOM Snapshot SPA động (`import_headless`) thành slide HTML. |
| `video` | Video Studio 1080p: Blaze TTS, phụ đề WebVTT đa/song ngữ, đồng hồ ảo `clock.js`, `ffmpeg`. |

## Build và test

```bash
export PATH=$HOME/.cargo/bin:$PATH PKG_CONFIG_PATH=$HOME/.local/devroot/usr/lib/x86_64-linux-gnu/pkgconfig:$HOME/.local/devroot/usr/share/pkgconfig CARGO_INCREMENTAL=0
bash scripts/build-bridge.sh      # WASM của bridge
cargo build -p opendeck
cargo test -p opendeck -p bridge -p remote -p relay
```

Trên Windows dùng PowerShell:

```powershell
.\scripts\dev.ps1 -Task bridge
.\scripts\dev.ps1 -Task fast
.\scripts\dev.ps1 -Task test -ExtraArgs '-p deck -p present -p bridge -p remote -p gamma -p capture -p export -p ai -p relay -p replica -p video -p opendeck'
.\scripts\dev.ps1 -Task test -ExtraArgs '-p edit --lib --test htmledit'
.\scripts\dev.ps1 -Task release
```

Trên Linux chạy tự kiểm tra trên một Xvfb riêng, không bao giờ dùng DISPLAY=:0 (màn hình thật của người dùng):

```bash
DISPLAY=:<xvfb> bash scripts/selftest-app.sh target/debug/opendeck <thư mục deck> <thư mục ảnh>
```

Lệnh này in các dòng `MARK <bước>` và chụp ảnh PNG từng bước vào thư mục ảnh.

## Quy ước

- Giao diện, chú thích code và commit viết bằng tiếng Việt.
- Chỉ dùng font của Google Fonts (giấy phép OFL).
- Commit thường xuyên. Chỉ push khi người dùng yêu cầu.
