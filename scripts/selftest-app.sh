#!/usr/bin/env bash
# Chạy app ở chế độ tự kiểm tra với một bộ slide, chụp màn hình ở mỗi mốc.
# Dùng (chỉ trên màn ảo riêng, vd. DISPLAY=:78): selftest-app.sh <bin> <gói slide> <thư mục ảnh>
# OPENDECK_SELFTEST_TU=5850 chỉ chạy phần maket.
# Dữ liệu app nằm trong <thư mục ảnh>/home (OPENDECK_HOME), không đụng dữ liệu thật.
set -uo pipefail
BIN=$1 DECK=$2 OUT=$3; mkdir -p "$OUT/home/decks"
cp -r "$DECK" "$OUT/home/decks/" 2>/dev/null
# kịch bản có sửa và lưu slide: chỉ làm trên bản sao, không đụng bộ slide gốc
DECK=$(realpath "$OUT/home/decks/$(basename "$DECK")")
# máy chủ phòng riêng cho bước chia sẻ (nếu đã build opendeck-relay cạnh app)
RELAY_BIN=${RELAY_BIN:-$(dirname "$BIN")/opendeck-relay}
if [[ -x $RELAY_BIN ]]; then
  RPORT=$((20000 + RANDOM % 20000))
  RELAY_ADDR=127.0.0.1:$RPORT RELAY_DATA="$OUT/relay" RELAY_ADMIN_TOKEN=selftest "$RELAY_BIN" 2>"$OUT/relay.txt" &
  RELAY_PID=$!
  trap 'kill $RELAY_PID 2>/dev/null' EXIT
  mkdir -p "$OUT/home/data"
  printf '{"relayUrl":"http://127.0.0.1:%s","relayToken":"selftest"}' "$RPORT" >"$OUT/home/data/prefs.json"
  # nạp kho tài nguyên khởi đầu (crates/relay/kho-mau) bằng curl + jq
  KHO=$(dirname "$0")/../crates/relay/kho-mau
  if [[ -f $KHO/kho.json ]] && command -v jq >/dev/null; then
    for _ in $(seq 50); do curl -s -o /dev/null "http://127.0.0.1:$RPORT/health" && break; sleep 0.1; done
    jq -c '.tai_nguyen[]' "$KHO/kho.json" | while read -r it; do
      ID=$(jq -r .id <<<"$it") FILE=$(jq -r .file <<<"$it")
      jq --rawfile html "$KHO/slides/$FILE" '. + {html: $html} | del(.file)' <<<"$it" |
        curl -s -o /dev/null -w "KHO $ID %{http_code}\n" -H 'authorization: Bearer selftest' -H 'content-type: application/json' --data-binary @- "http://127.0.0.1:$RPORT/api/kho"
      [[ -f $KHO/anh/$ID.jpg ]] && curl -s -o /dev/null -X PUT -H 'authorization: Bearer selftest' --data-binary @"$KHO/anh/$ID.jpg" "http://127.0.0.1:$RPORT/api/kho/$ID/thumb"
    done
  fi
fi
OPENDECK_HOME="$OUT/home" OPENDECK_SELFTEST="$DECK" "$BIN" 2>"$OUT/stderr.txt" | while read -r a b rest; do
  echo "$a $b $rest"
  # máy chủ QR: trang khán giả phải trả 200
  if [[ $a == MARK && $b == url && -n $rest ]]; then echo "HTTP $(curl -s -o /dev/null -w '%{http_code}' "$rest")"; fi
  # khán giả tải bộ slide: phải 200 (bỏ ghi chú đã có test trong crate export, file nhúng base64)
  if [[ $a == MARK && $b == dl && -n $rest ]]; then
    curl -s -o "$OUT/dl.html" -w 'DL %{http_code} %{size_download}\n' "$rest"
  fi
  # link chia sẻ: mở được, gửi vài lượt xem để app đọc thống kê
  if [[ $a == MARK && $b == shareurl && -n $rest ]]; then
    echo "SHARE $(curl -s -o /dev/null -w '%{http_code}' "$rest")"
    for j in '{"v":"selftest01","open":1}' '{"v":"selftest02","open":1}' '{"v":"selftest01","s":0,"ms":42000}' '{"v":"selftest02","s":1,"ms":15000}' '{"v":"selftest01","sec":"gioi-thieu","ms":21000}' '{"v":"selftest02","sec":"lien-he","ms":9000}'; do
      curl -s -o /dev/null -H 'content-type: application/json' -d "$j" "$rest/beacon"
    done
  fi
  # đám mây: một "đồng nghiệp" (được mời bằng token quản trị) lưu phiên bản mới và đang sửa → app phải báo xung đột
  if [[ $a == MARK && $b == cloudid && -n $rest ]]; then
    read -r CS CID <<<"$rest"
    INV=$(curl -s -H 'authorization: Bearer selftest' -H 'content-type: application/json' -d '{"email":"dongnghiep@opendeck.vn"}' "$CS/api/ws/invites" | sed -n 's/.*"code":"\([^"]*\)".*/\1/p')
    TOK=$(curl -s -H 'content-type: application/json' -d "{\"email\":\"dongnghiep@opendeck.vn\",\"name\":\"Đồng Nghiệp\",\"password\":\"dongnghiep-1\",\"invite\":\"$INV\"}" "$CS/api/ws/signup" | sed -n 's/.*"token":"\([^"]*\)".*/\1/p')
    (cd "$DECK" && zip -qr "$OUT/colleague.zip" .)
    echo "COLLEAGUE $(curl -s -o /dev/null -w '%{http_code}' -X PUT -H "authorization: Bearer $TOK" --data-binary @"$OUT/colleague.zip" "$CS/api/ws/decks/$CID/file?base=2&note=B%E1%BA%A3n%20c%E1%BB%A7a%20%C4%91%E1%BB%93ng%20nghi%E1%BB%87p")"
    curl -s -o /dev/null -H "authorization: Bearer $TOK" -H 'content-type: application/json' -d '{"editing":true,"slide":1}' "$CS/api/ws/decks/$CID/presence"
  fi
  # trang khán giả trên "điện thoại" (Chrome không giao diện, khung 390x844)
  if [[ $a == MARK && $b =~ ^phone && -n $rest ]] && command -v google-chrome >/dev/null; then
    # chạy nền, không đụng màn ảo (DISPLAY rỗng), để không chặn các bước chụp sau
    DISPLAY= timeout 25 google-chrome --headless=new --disable-gpu --no-first-run --user-data-dir="$OUT/chrome-$b" --hide-scrollbars \
      --window-size=390,844 --force-device-scale-factor=2 --timeout=3000 --screenshot="$OUT/$b.png" "$rest" >/dev/null 2>&1 &
  fi
  if [[ $a == MARK && $b =~ ^(home|homekinds|homepick|homemore|homeother|homesmall|videos|deck|menu|exportpanel|show|remotepop|engage|engageforms|overlay|ovbars|ovtext|ovscale|editforms|editforms2|editlangs|editshare|quizlobby|quizq|quizreveal|quizboard|quizdraw|collect|data|datacollect|maudeck|mau|mauadd|kho|khofield|khoadd|maket|maketnew|maketmenu|maketmine|maketngang|accout|accin|searchbar|searchtyped|deckrail|deckshare|deckforms|editrail|editcomps|editaifull|propsforms|propsforms2|sharenew|share|sharelogin|cloudlogin|cloudpopup|cloudhome|cloudup|cloud|cloudconflict|cloudlist|timerpop|grid|black|end|edit|editsel|editai|aimore|aipick|aichat|aimenu|connect|guide|guide2|webdeck|webphone|webedit|webedit2|webshare)$ ]]; then
    ffmpeg -nostdin -loglevel error -y -f x11grab -video_size 2600x900 -i "$DISPLAY" -frames:v 1 "$OUT/$b.png"
  fi
done
