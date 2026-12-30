#!/usr/bin/env bash
# Đóng gói bản đã build (cargo build --release --target <T>) thành file tải về trong dist/.
#   bash scripts/goi/dong-goi.sh <tên gói> <target> <phiên bản>
# tên gói: mac-arm64 | mac-x64 | win-x64 | linux-x64
# Kèm ffmpeg tĩnh (xuất video/GIF) đặt cạnh file chạy, app tự tìm ở đó.
set -euo pipefail
NAME=$1 TARGET=$2 VER=${3#v}
# chưa gắn tag (đẩy nhánh): dùng số tạm để .deb và Info.plist hợp lệ
[[ $VER =~ ^[0-9]+\.[0-9] ]] || VER=0.1.0
cd "$(dirname "$0")/../.."
BIN=target/$TARGET/release/opendeck
OUT=dist; rm -rf "$OUT"; mkdir -p "$OUT"
FF_REL=https://github.com/eugeneware/ffmpeg-static/releases/download/b6.1.1
ffmpeg_to() { # <tên trên máy chủ> <file đích>
  curl -fsSL "$FF_REL/ffmpeg-$1.gz" | gunzip > "$2"
  chmod +x "$2"
}

case $NAME in
mac-*)
  APP="$OUT/OpenDeck.app"
  mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
  cp "$BIN" "$APP/Contents/MacOS/opendeck"
  ffmpeg_to "darwin-${NAME#mac-}" "$APP/Contents/MacOS/ffmpeg"
  # biểu tượng .icns từ ảnh PNG
  ICS=$(mktemp -d)/opendeck.iconset; mkdir -p "$ICS"
  for s in 16 32 128 256 512; do
    sips -z $s $s crates/app/assets/opendeck.png --out "$ICS/icon_${s}x${s}.png" >/dev/null
    sips -z $((s*2)) $((s*2)) crates/app/assets/opendeck.png --out "$ICS/icon_${s}x${s}@2x.png" >/dev/null
  done
  iconutil -c icns "$ICS" -o "$APP/Contents/Resources/opendeck.icns"
  sed "s/@VER@/$VER/g" scripts/goi/Info.plist > "$APP/Contents/Info.plist"
  if [[ -n "${APPLE_SIGN_IDENTITY:-}" ]]; then
    echo "Ký số bằng Developer ID..."
    codesign --force --options runtime --timestamp --sign "$APPLE_SIGN_IDENTITY" "$APP/Contents/MacOS/ffmpeg"
    codesign --force --options runtime --timestamp --sign "$APPLE_SIGN_IDENTITY" "$APP/Contents/MacOS/opendeck"
    codesign --force --options runtime --timestamp --sign "$APPLE_SIGN_IDENTITY" "$APP"
  else
    # chữ ký tạm (ad-hoc): máy Mac chip M bắt buộc phải có mới chạy được
    codesign --force --deep --sign - "$APP"
  fi
  DMG_DIR="$(mktemp -d)"
  cp -R "$APP" "$DMG_DIR/OpenDeck.app"
  ln -s /Applications "$DMG_DIR/Applications"
  cat > "$DMG_DIR/HUONG-DAN-MAC.txt" <<'TXT'
HUONG DAN CAI DAT OPENDECK TREN MACOS
=====================================

1. Keo "OpenDeck.app" tha vao thu muc "Applications" ngay ben canh.

2. Neu ban tai file .dmg bang trinh duyet (chua co chu ky Apple Developer ID),
   macOS se gan co bao ve (quarantine) va co the canh bao khong mo duoc
   hoac bao nham "OpenDeck bi hong (damaged)".

   Cach xu ly nhanh (mo Terminal va dan 1 lenh sau):
     xattr -cr /Applications/OpenDeck.app

   Hoac tren macOS Sequoia 15+:
     Thu mo OpenDeck 1 lan -> vao System Settings (Cai dat he thong)
     -> Privacy & Security (Quyen rieng tu & Bao mat)
     -> keo xuong muc Security -> bam "Open Anyway" (Van mo).

3. Hoac cai nhanh 1 lenh (khong bi trinh duyet gan quarantine):
     curl -fsSL https://raw.githubusercontent.com/antcoai/open-deck/main/scripts/install-mac.sh | bash
TXT
  DMG="$OUT/OpenDeck-$NAME.dmg"
  hdiutil create -volname OpenDeck -srcfolder "$DMG_DIR" -ov -format UDZO "$DMG"
  rm -rf "$DMG_DIR" "$APP"
  if [[ -n "${APPLE_SIGN_IDENTITY:-}" && -n "${APPLE_ID:-}" && -n "${APPLE_APP_PASSWORD:-}" && -n "${APPLE_TEAM_ID:-}" ]]; then
    echo "Gửi $DMG lên Apple notarytool..."
    xcrun notarytool submit "$DMG" \
      --apple-id "$APPLE_ID" \
      --password "$APPLE_APP_PASSWORD" \
      --team-id "$APPLE_TEAM_ID" \
      --wait
    xcrun stapler staple "$DMG"
  fi
  ;;
win-*)
  D="$OUT/OpenDeck"; mkdir -p "$D"
  cp "$BIN.exe" "$D/OpenDeck.exe"
  ffmpeg_to win32-x64 "$D/ffmpeg.exe"
  (cd "$OUT" && 7z a -tzip "OpenDeck-$NAME.zip" OpenDeck >/dev/null)
  rm -rf "$D"
  ;;
linux-*)
  D="$OUT/OpenDeck"; mkdir -p "$D"
  cp "$BIN" "$D/opendeck"
  ffmpeg_to linux-x64 "$D/ffmpeg"
  cp crates/app/assets/opendeck.png crates/app/assets/opendeck.desktop "$D/"
  tar -C "$OUT" -czf "$OUT/OpenDeck-$NAME.tar.gz" OpenDeck
  rm -rf "$D"
  # gói .deb cho Ubuntu/Debian (cargo-deb, khai báo ở crates/app/Cargo.toml)
  if command -v cargo-deb >/dev/null; then
    cargo deb -p opendeck --no-build --target "$TARGET" --deb-version "$VER" -o "$OUT/"
  fi
  ;;
esac
ls -l "$OUT"
