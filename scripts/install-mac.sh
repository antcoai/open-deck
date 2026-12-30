#!/usr/bin/env bash
# Cài đặt nhanh OpenDeck trên macOS (không qua trình duyệt nên không bị gắn cờ quarantine).
# Dùng:
#   curl -fsSL https://raw.githubusercontent.com/antcoai/open-deck/main/scripts/install-mac.sh | bash
# Hoặc chỉ định phiên bản cụ thể:
#   curl -fsSL https://raw.githubusercontent.com/antcoai/open-deck/main/scripts/install-mac.sh | bash -s -- v0.2.0
set -euo pipefail

REPO="${OPENDECK_REPO:-antcoai/open-deck}"
TAG="${1:-latest}"
ARCH="$(uname -m)"

case "$ARCH" in
  arm64)  PKG="OpenDeck-mac-arm64.dmg" ;;
  x86_64) PKG="OpenDeck-mac-x64.dmg" ;;
  *)
    echo "Lỗi: kiến trúc CPU không hỗ trợ: $ARCH" >&2
    exit 1
    ;;
esac

if [[ "$TAG" == "latest" ]]; then
  URL="https://github.com/$REPO/releases/latest/download/$PKG"
else
  URL="https://github.com/$REPO/releases/download/$TAG/$PKG"
fi

TMP_DIR="$(mktemp -d)"
DMG="$TMP_DIR/$PKG"
MNT="$TMP_DIR/mount"
mkdir -p "$MNT"

cleanup() {
  hdiutil detach "$MNT" -quiet 2>/dev/null || true
  rm -rf "$TMP_DIR"
}
trap cleanup EXIT

echo "Đang tải $PKG ($TAG) cho $ARCH..."
if ! curl -fL --progress-bar "$URL" -o "$DMG"; then
  echo "Không tải được từ: $URL" >&2
  echo "Hãy kiểm tra danh sách bản phát hành tại: https://github.com/$REPO/releases" >&2
  exit 1
fi

echo "Đang mở ảnh đĩa DMG..."
hdiutil attach -nobrowse -readonly -quiet -mountpoint "$MNT" "$DMG"

if [[ ! -d "$MNT/OpenDeck.app" ]]; then
  echo "Lỗi: không tìm thấy OpenDeck.app bên trong $PKG" >&2
  exit 1
fi

DEST="/Applications/OpenDeck.app"
if [[ -d "$DEST" ]]; then
  echo "Đang gỡ bản OpenDeck cũ..."
  rm -rf "$DEST"
fi

echo "Đang cài đặt vào $DEST..."
ditto "$MNT/OpenDeck.app" "$DEST"
xattr -cr "$DEST" 2>/dev/null || true

echo "Hoàn tất! Đang mở OpenDeck..."
open "$DEST"
