#!/usr/bin/env bash
# Chạy app ở chế độ tự kiểm tra với một bộ slide, chụp màn hình ở mỗi mốc.
# Dùng (chỉ trên màn ảo riêng, vd. DISPLAY=:78): selftest-app.sh <bin> <gói slide> <thư mục ảnh>
# Dữ liệu app nằm trong <thư mục ảnh>/home (OPENDECK_HOME), không đụng dữ liệu thật.
set -uo pipefail
BIN=$1 DECK=$2 OUT=$3; mkdir -p "$OUT/home/decks"
cp -r "$DECK" "$OUT/home/decks/" 2>/dev/null
OPENDECK_HOME="$OUT/home" OPENDECK_SELFTEST="$DECK" "$BIN" 2>"$OUT/stderr.txt" | while read -r a b rest; do
  echo "$a $b $rest"
  # máy chủ QR: trang khán giả phải trả 200
  if [[ $a == MARK && $b == url && -n $rest ]]; then echo "HTTP $(curl -s -o /dev/null -w '%{http_code}' "$rest")"; fi
  # khán giả tải bộ slide: phải 200 (bỏ ghi chú đã có test trong crate export, file nhúng base64)
  if [[ $a == MARK && $b == dl && -n $rest ]]; then
    curl -s -o "$OUT/dl.html" -w 'DL %{http_code} %{size_download}\n' "$rest"
  fi
  # trang khán giả trên "điện thoại" (Chrome không giao diện, khung 390x844)
  if [[ $a == MARK && $b == phone && -n $rest ]] && command -v google-chrome >/dev/null; then
    # chạy nền, không đụng màn ảo (DISPLAY rỗng), để không chặn các bước chụp sau
    DISPLAY= timeout 25 google-chrome --headless=new --disable-gpu --no-first-run --user-data-dir="$OUT/chrome" --hide-scrollbars \
      --window-size=390,844 --force-device-scale-factor=2 --timeout=3000 --screenshot="$OUT/phone.png" "$rest" >/dev/null 2>&1 &
  fi
  if [[ $a == MARK && $b =~ ^(home|videos|deck|menu|exportpanel|show|remotepop|engage|engageforms|overlay|ovbars|ovtext|ovscale|editforms|timerpop|grid|black|end|edit|editsel|editai|aimenu|connect|guide|guide2)$ ]]; then
    ffmpeg -nostdin -loglevel error -y -f x11grab -video_size 2600x900 -i "$DISPLAY" -frames:v 1 "$OUT/$b.png"
  fi
done
