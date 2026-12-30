# Triển khai `opendeck-relay` (Production / Self-Host / On-Prem)

Thư mục này chứa trọn bộ cấu hình chạy `opendeck-relay` (~5.8 MB) ở môi trường thực tế kèm HTTPS (Caddy), tự động chuyển tiếp WebSocket và SSE (đặt `flush_interval -1` để không giữ buffer SSE).

## 1. Docker Compose + Caddy HTTPS (khuyến nghị)

```bash
cd deploy/relay
cp Caddyfile.example Caddyfile   # đổi relay.example.com thành tên miền thật
RELAY_PUBLIC=https://relay.congty.vn \
RELAY_ADMIN_TOKEN="chuoi-bi-mat-dai" \
docker compose up -d --build
```

Dữ liệu (`hub.db`, `collab.db`, `blobs/`, `admin-token`) nằm trong volume `relay_data`.

## 2. Linux (`systemd` + Caddy)

```bash
sudo useradd -r -m -d /var/lib/opendeck-relay opendeck
sudo cp target/release/opendeck-relay /usr/local/bin/
sudo cp deploy/relay/opendeck-relay.service /etc/systemd/system/
# Tạo /etc/opendeck-relay.env với RELAY_PUBLIC và RELAY_ADMIN_TOKEN
sudo systemctl daemon-reload
sudo systemctl enable --now opendeck-relay
```

## 3. Windows Server / Mini-PC hội trường

Chạy PowerShell quyền Administrator:

```powershell
.\deploy\relay\install-windows-service.ps1 -PublicUrl "https://relay.congty.vn" -AdminToken "chuoi-bi-mat-dai"
```

## Biến môi trường chính

| Biến | Mặc định | Ý nghĩa |
|---|---|---|
| `RELAY_ADDR` | `0.0.0.0:8787` | Địa chỉ lắng nghe |
| `RELAY_DATA` | `./data` | Thư mục lưu DB, blob, `admin-token` |
| `RELAY_PUBLIC` | *(tuỳ chọn)* | URL HTTPS công khai (dùng in QR) |
| `RELAY_ADMIN_TOKEN` | *(tự sinh)* | Token quản trị trang `/admin` |
| `RELAY_REQUIRE_SKILL_APPROVAL` | `false` | Bật `true` để duyệt skill/kit trước khi công khai |
