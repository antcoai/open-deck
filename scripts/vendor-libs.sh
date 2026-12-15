#!/usr/bin/env bash
# Tải và đóng gói thư viện cho khối web (od-*) vào crates/deck/lib (nhúng vào app, chép vào bộ slide khi dùng).
# Chạy lại khi muốn nâng phiên bản: bash scripts/vendor-libs.sh
# Giấy phép: KaTeX MIT (font OFL), JSXGraph MIT (chọn MIT trong MIT/LGPL), three.js MIT.
set -euo pipefail
KATEX=0.19.1 JSXGRAPH=1.14.4 THREE=0.187.0 ESBUILD=0.25.0
ROOT=$(cd "$(dirname "$0")/.." && pwd); OUT=$ROOT/crates/deck/lib
TMP=$(mktemp -d); trap 'rm -rf "$TMP"' EXIT
cd "$TMP"
npm init -y >/dev/null
npm i --silent --no-audit --no-fund katex@$KATEX jsxgraph@$JSXGRAPH three@$THREE esbuild@$ESBUILD
N=$TMP/node_modules
rm -rf "$OUT"; mkdir -p "$OUT/katex/fonts" "$OUT/jsxgraph" "$OUT/three"
# KaTeX + mhchem, chỉ giữ font woff2
cp $N/katex/dist/katex.min.js $N/katex/dist/contrib/mhchem.min.js "$OUT/katex/"
cp $N/katex/dist/fonts/*.woff2 "$OUT/katex/fonts/"
sed -E 's/,url\(fonts\/[A-Za-z0-9_-]+\.woff\) format\("woff"\)//g; s/,url\(fonts\/[A-Za-z0-9_-]+\.ttf\) format\("truetype"\)//g' $N/katex/dist/katex.min.css > "$OUT/katex/katex.min.css"
cp $N/katex/LICENSE "$OUT/katex/LICENSE"
# JSXGraph
cp $N/jsxgraph/distrib/jsxgraphcore.js $N/jsxgraph/distrib/jsxgraph.css "$OUT/jsxgraph/"
cp $N/jsxgraph/LICENSE.MIT "$OUT/jsxgraph/LICENSE"
# three.js + OrbitControls + GLTFLoader → một file IIFE, window.THREE
cat > entry.js <<'JS'
import * as T from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
window.THREE = Object.assign({}, T, { OrbitControls, GLTFLoader });
JS
npx esbuild entry.js --bundle --minify --format=iife --legal-comments=none --outfile="$OUT/three/three.min.js" --log-level=warning
cp $N/three/LICENSE "$OUT/three/LICENSE"
printf 'katex %s\njsxgraph %s\nthree %s\n' $KATEX $JSXGRAPH $THREE > "$OUT/VERSIONS"
du -sh "$OUT"/*
