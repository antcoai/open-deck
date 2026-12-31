//! Tầng 1: Nhập & chuẩn hoá file `.html`/`.htm`, `.zip`, hoặc thư mục ngoài chuẩn OpenDeck (0 dependency mới, 0 token).
//!
//! Hỗ trợ 5 bộ phát hiện (Detector):
//! - **1A (`single_html_bundle_sa`)**: Single-HTML player chứa `var S = [...]` + `var A = [...]` + placeholder `@@A<n>@@`.
//! - **1B (`opendeck_html_export`)**: File HTML xuất ra từ chính OpenDeck (`<script type="text/plain" id="f0">`).
//! - **2 (`single_html_multi_slide`)**: `<section class="slide">` / `[data-slide]` / Reveal.js `.slides > section` / `scroll-snap`.
//! - **3 (`zip_multi_html` / `zip_web_export`)**: Gói `.zip` hoặc thư mục chứa nhiều `.html` (natural sort) hoặc `index.html` + `css/js/images/fonts`.
//! - **4 (`single_html_page`)**: File HTML 1 trang (tự phát hiện `16:9` vs `web-page` và gắn cờ `needs_headless` cho SPA React/Babel/Vue/Tailwind JS).
//!
//! Nguyên tắc: không bao giờ sửa file/thư mục gốc của người dùng — luôn xuất vào `cache/goi/<hash>`.

use crate::DeckError;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub const IMPORT_META_FILE: &str = "import-meta.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportMeta {
    pub version: u32,
    pub source_path: String,
    pub source_name: String,
    pub detector: String,
    pub slide_count: usize,
    pub extracted_assets: usize,
    pub deduped_assets: usize,
    pub stripped_hud_nodes: usize,
    #[serde(default)]
    pub google_fonts: Vec<String>,
    #[serde(default)]
    pub fonts_status: String,
    #[serde(default)]
    pub needs_headless: bool,
    #[serde(default)]
    pub headless_used: bool,
}

pub fn read_import_meta(root: &Path) -> Option<ImportMeta> {
    let raw = std::fs::read_to_string(root.join(IMPORT_META_FILE)).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn write_import_meta(root: &Path, meta: &ImportMeta) -> Result<(), DeckError> {
    let p = root.join(IMPORT_META_FILE);
    let body = serde_json::to_vec_pretty(meta).map_err(|e| DeckError::Bad(e.to_string()))?;
    std::fs::write(&p, body).map_err(|e| DeckError::Io(p.display().to_string(), e))
}

// ───────────── Helper thuần Rust (0 dep mới) ─────────────

pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub fn decode_base64(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0u8;
    for &b in input.as_bytes() {
        let v = match b {
            b'A'..=b'Z' => (b - b'A') as u32,
            b'a'..=b'z' => (b - b'a' + 26) as u32,
            b'0'..=b'9' => (b - b'0' + 52) as u32,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' => break,
            b' ' | b'\t' | b'\r' | b'\n' => continue,
            _ => return None,
        };
        buf = (buf << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    Some(out)
}

fn percent_decode_bytes(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let hx = |c: u8| (c as char).to_digit(16);
            if let (Some(h), Some(l)) = (hx(b[i + 1]), hx(b[i + 2])) {
                out.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

pub fn mime_to_ext(mime: &str) -> &'static str {
    match mime.trim().to_ascii_lowercase().as_str() {
        "image/png" => "png",
        "image/jpeg" | "image/jpg" => "jpg",
        "image/webp" => "webp",
        "image/gif" => "gif",
        "image/svg+xml" => "svg",
        "image/avif" => "avif",
        "image/x-icon" | "image/vnd.microsoft.icon" => "ico",
        "font/woff2" | "application/font-woff2" => "woff2",
        "font/woff" | "application/font-woff" => "woff",
        "font/ttf" | "application/x-font-ttf" => "ttf",
        "font/otf" | "application/x-font-opentype" => "otf",
        "video/mp4" => "mp4",
        "video/webm" => "webm",
        "audio/mpeg" => "mp3",
        "audio/wav" => "wav",
        "audio/mp4" => "m4a",
        _ => "bin",
    }
}

/// So sánh tự nhiên để `slide2.html < slide10.html`.
pub fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let (ab, bb) = (a.as_bytes(), b.as_bytes());
    let (mut i, mut j) = (0usize, 0usize);
    while i < ab.len() && j < bb.len() {
        if ab[i].is_ascii_digit() && bb[j].is_ascii_digit() {
            let is = i;
            while i < ab.len() && ab[i].is_ascii_digit() { i += 1; }
            let js = j;
            while j < bb.len() && bb[j].is_ascii_digit() { j += 1; }
            let na = &a[is..i];
            let nb = &b[js..j];
            let az = na.trim_start_matches('0');
            let bz = nb.trim_start_matches('0');
            match az.len().cmp(&bz.len()).then_with(|| az.cmp(bz)).then_with(|| na.len().cmp(&nb.len())) {
                std::cmp::Ordering::Equal => continue,
                ord => return ord,
            }
        }
        match ab[i].to_ascii_lowercase().cmp(&bb[j].to_ascii_lowercase()) {
            std::cmp::Ordering::Equal => { i += 1; j += 1; }
            ord => return ord,
        }
    }
    ab.len().cmp(&bb.len())
}

fn decode_data_uri(uri: &str) -> Option<(Vec<u8>, &'static str)> {
    let rest = uri.strip_prefix("data:")?;
    let (meta, body) = rest.split_once(',')?;
    let mime = meta.split(';').next().unwrap_or("").trim();
    let is_b64 = meta.split(';').any(|p| p.trim().eq_ignore_ascii_case("base64"));
    let bytes = if is_b64 { decode_base64(body)? } else { percent_decode_bytes(body) };
    Some((bytes, mime_to_ext(mime)))
}

static GOOGLE_FONT_LINK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)https?://fonts\.googleapis\.com/css2?\?([^"'<>\s)]+)"#).unwrap()
});

/// Trích danh sách họ Google Font duy nhất từ `<link href="https://fonts.googleapis.com/...">`.
pub fn extract_google_fonts(html: &str) -> Vec<String> {
    let mut set = BTreeSet::new();
    let mut ordered = Vec::new();
    for cap in GOOGLE_FONT_LINK.captures_iter(html) {
        let q = cap[1].replace("&amp;", "&");
        for part in q.split('&') {
            if let Some(val) = part.strip_prefix("family=") {
                for fam in val.split('|') {
                    let raw = fam.split(':').next().unwrap_or("").replace('+', " ");
                    let dec = String::from_utf8_lossy(&percent_decode_bytes(&raw)).trim().to_string();
                    if !dec.is_empty() && set.insert(dec.to_ascii_lowercase()) {
                        ordered.push(dec);
                    }
                }
            }
        }
    }
    ordered
}

/// Quét & tách mọi `data:<mime>;base64,...` (dài >= `min_len` ký tự) thành file thật có khử trùng lặp FNV-1a.
/// Trả `(chuỗi_mới, số_file_mới_tạo, số_lần_khử_trùng_lặp)`.
pub fn dedup_data_uris(
    input: &str,
    assets_dir: &Path,
    rel_prefix: &str,
    min_len: usize,
    cache: &mut HashMap<u64, String>,
) -> Result<(String, usize, usize), DeckError> {
    let mut out = String::with_capacity(input.len());
    let mut extracted = 0usize;
    let mut deduped = 0usize;
    let mut pos = 0usize;
    let mut dir_ready = false;

    while let Some(rel) = input[pos..].find("data:") {
        let start = pos + rel;
        out.push_str(&input[pos..start]);
        // Tìm điểm kết thúc URI (dấu nháy, dấu ngoặc, khoảng trắng, <, >)
        let after = &input[start..];
        let uri_end = find_data_uri_end(after);
        let uri = &after[..uri_end];
        if uri.len() >= min_len && uri.contains(";base64,") {
            if let Some((bytes, ext)) = decode_data_uri(uri) {
                if !bytes.is_empty() {
                    let h = fnv1a64(&bytes);
                    let fname = if let Some(existing) = cache.get(&h) {
                        deduped += 1;
                        existing.clone()
                    } else {
                        if !dir_ready {
                            std::fs::create_dir_all(assets_dir).map_err(|e| DeckError::Io(assets_dir.display().to_string(), e))?;
                            dir_ready = true;
                        }
                        let name = format!("img_{h:016x}.{ext}");
                        let fp = assets_dir.join(&name);
                        std::fs::write(&fp, &bytes).map_err(|e| DeckError::Io(fp.display().to_string(), e))?;
                        cache.insert(h, name.clone());
                        extracted += 1;
                        name
                    };
                    out.push_str(rel_prefix);
                    out.push_str(&fname);
                    pos = start + uri_end;
                    continue;
                }
            }
        }
        out.push_str("data:");
        pos = start + 5;
    }
    out.push_str(&input[pos..]);
    Ok((out, extracted, deduped))
}

fn find_data_uri_end(s: &str) -> usize {
    for (i, c) in s.char_indices() {
        if matches!(c, '"' | '\'' | ')' | '`' | ' ' | '\t' | '\r' | '\n' | '<' | '>') {
            return i;
        }
    }
    s.len()
}

// ───────────── Quét HTML cân bằng thẻ ─────────────

fn find_tag_end(html: &str, at: usize) -> Option<usize> {
    let b = html.as_bytes();
    let mut i = at + 1;
    let mut quote: Option<u8> = None;
    while i < b.len() {
        let ch = b[i];
        if let Some(q) = quote {
            if ch == q { quote = None; }
        } else if ch == b'"' || ch == b'\'' {
            quote = Some(ch);
        } else if ch == b'>' {
            return Some(i + 1);
        }
        i += 1;
    }
    None
}

fn parse_tag_name(tag_raw: &str) -> (bool, String, bool) {
    let inner = tag_raw.trim_start_matches('<').trim_end_matches('>').trim_start();
    if let Some(rest) = inner.strip_prefix('/') {
        let n: String = rest.trim_start().chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == ':').collect();
        return (true, n.to_ascii_lowercase(), false);
    }
    let n: String = inner.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == ':').collect();
    let self_close = inner.trim_end().ends_with('/') || matches!(n.to_ascii_lowercase().as_str(), "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link" | "meta" | "param" | "source" | "track" | "wbr");
    (false, n.to_ascii_lowercase(), self_close)
}

fn get_attr(tag_raw: &str, attr: &str) -> Option<String> {
    let lo = tag_raw.to_ascii_lowercase();
    let key = attr.to_ascii_lowercase();
    let b = lo.as_bytes();
    let mut from = 0;
    while let Some(off) = lo[from..].find(&key).map(|k| from + k) {
        from = off + 1;
        if off > 0 && (b[off - 1].is_ascii_alphanumeric() || b[off - 1] == b'-' || b[off - 1] == b'_') {
            continue;
        }
        let mut j = off + key.len();
        while j < b.len() && b[j].is_ascii_whitespace() { j += 1; }
        if b.get(j) != Some(&b'=') { continue; }
        j += 1;
        while j < b.len() && b[j].is_ascii_whitespace() { j += 1; }
        match b.get(j) {
            Some(&q @ (b'"' | b'\'')) => {
                let s = j + 1;
                let e = tag_raw[s..].find(q as char).map(|p| s + p)?;
                return Some(tag_raw[s..e].to_string());
            }
            Some(_) => {
                let s = j;
                let mut e = s;
                while e < b.len() && !b[e].is_ascii_whitespace() && b[e] != b'>' { e += 1; }
                return Some(tag_raw[s..e].to_string());
            }
            None => return None,
        }
    }
    None
}

fn has_class(tag_raw: &str, cls: &str) -> bool {
    get_attr(tag_raw, "class")
        .map(|c| c.split_ascii_whitespace().any(|t| t.eq_ignore_ascii_case(cls)))
        .unwrap_or(false)
}

/// Tìm vị trí kết thúc ngay sau thẻ đóng tương ứng với thẻ mở bắt đầu tại `open_at`.
fn find_matching_close_tag(html: &str, open_at: usize, target_tag: &str) -> Option<usize> {
    let open_end = find_tag_end(html, open_at)?;
    let (_, _, self_close) = parse_tag_name(&html[open_at..open_end]);
    if self_close {
        return Some(open_end);
    }
    let mut depth = 1usize;
    let mut i = open_end;
    while i < html.len() {
        let Some(rel) = html[i..].find('<') else { return None };
        let lt = i + rel;
        if html[lt..].starts_with("<!--") {
            i = html[lt + 4..].find("-->").map(|p| lt + 4 + p + 3).unwrap_or(html.len());
            continue;
        }
        let Some(end) = find_tag_end(html, lt) else { return None };
        let (is_close, name, sc) = parse_tag_name(&html[lt..end]);
        if !sc && name == target_tag {
            if is_close {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(end);
                }
            } else {
                depth += 1;
            }
        } else if !is_close && !sc && matches!(name.as_str(), "script" | "style") {
            let close_pat = format!("</{name}");
            let mut j = end;
            let mut found = html.len();
            while let Some(r) = html[j..].to_ascii_lowercase().find(&close_pat) {
                let p = j + r;
                if let Some(ce) = find_tag_end(html, p) {
                    found = ce;
                    break;
                }
                j = p + close_pat.len();
            }
            i = found;
            continue;
        }
        i = end;
    }
    None
}

static ID_ATTR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)\bid\s*=\s*["']([^"']+)["']"#).unwrap());

/// Xác định thẻ mở có phải khối HUD điều khiển ngoài/trong cần gỡ bỏ không.
fn is_hud_open_tag(tag_raw: &str, name: &str) -> bool {
    if !matches!(name, "nav" | "div" | "aside" | "footer" | "header") {
        return false;
    }
    let id = get_attr(tag_raw, "id").unwrap_or_default().to_ascii_lowercase();
    if matches!(id.as_str(), "bar" | "hud-bar" | "hudbar" | "hud-controls" | "presentation-controls" | "deck-nav") {
        return true;
    }
    for c in [
        "hud-bar",
        "hud-controls",
        "presentation-controls",
        "slide-controls",
        "deck-controls",
        "nav-bar-hud",
        "doc-nav",
        "slide-nav",
        "page-nav",
        "pager",
        "pagination",
        "toc-sidebar",
    ] {
        if has_class(tag_raw, c) {
            return true;
        }
    }
    if name == "nav" {
        if let Some(aria) = get_attr(tag_raw, "aria-label") {
            let al = aria.to_lowercase();
            if al.contains("điều hướng") || al.contains("navigation") || al.contains("slide") || al.contains("page") {
                return true;
            }
        }
    }
    false
}

/// Kiểm tra khối `<header>`/`<div class="toolbar">` có thật sự là thanh điều hướng tài liệu ngoài không.
fn is_doc_toolbar_block(tag_raw: &str, name: &str, block: &str) -> bool {
    if !matches!(name, "header" | "div") {
        return false;
    }
    if name == "div" && !has_class(tag_raw, "toolbar") {
        return false;
    }
    let bl = block.to_lowercase();
    let has_nav = bl.contains("<nav") && (bl.contains("điều hướng") || bl.contains("navigation") || bl.contains("id=\"pages\"") || bl.contains("id=\"prev\""));
    let has_ctrl = (bl.contains("id=\"prev\"") || bl.contains("id='prev'")) && (bl.contains("id=\"next\"") || bl.contains("id='next'"));
    has_nav || has_ctrl
}

/// Gỡ bỏ sạch cả HUD vỏ ngoài lẫn `.hud-controls` nội bộ trong slide.
/// Nếu `<script>` còn lại nhắc tới `id` của nút HUD vừa xoá, tiêm shim 6 dòng an toàn chống `TypeError`.
pub fn strip_hud_elements(html: &str) -> (String, usize) {
    let mut out = String::with_capacity(html.len());
    let mut removed_ids = BTreeSet::new();
    let mut stripped = 0usize;
    let mut i = 0usize;

    while i < html.len() {
        let Some(rel) = html[i..].find('<') else {
            out.push_str(&html[i..]);
            break;
        };
        let lt = i + rel;
        out.push_str(&html[i..lt]);
        if html[lt..].starts_with("<!--") {
            let end = html[lt + 4..].find("-->").map(|p| lt + 4 + p + 3).unwrap_or(html.len());
            out.push_str(&html[lt..end]);
            i = end;
            continue;
        }
        let Some(end) = find_tag_end(html, lt) else {
            out.push_str(&html[lt..]);
            break;
        };
        let tag_raw = &html[lt..end];
        let (is_close, name, sc) = parse_tag_name(tag_raw);
        if !is_close && !sc && matches!(name.as_str(), "script" | "style") {
            let close_end = find_matching_close_tag(html, lt, &name).unwrap_or(html.len());
            out.push_str(&html[lt..close_end]);
            i = close_end;
            continue;
        }
        if !is_close && !sc {
            let hud_match = is_hud_open_tag(tag_raw, &name);
            let toolbar_check = !hud_match && (name == "header" || (name == "div" && has_class(tag_raw, "toolbar")));
            if hud_match || toolbar_check {
                if let Some(block_end) = find_matching_close_tag(html, lt, &name) {
                    let block = &html[lt..block_end];
                    if hud_match || is_doc_toolbar_block(tag_raw, &name, block) {
                        for cap in ID_ATTR.captures_iter(block) {
                            removed_ids.insert(cap[1].to_string());
                        }
                        stripped += 1;
                        i = block_end;
                        continue;
                    }
                }
            }
        }
        out.push_str(tag_raw);
        i = end;
    }

    if !removed_ids.is_empty() {
        let lower = out.to_ascii_lowercase();
        let needed: Vec<String> = removed_ids
            .into_iter()
            .filter(|id| {
                let id_l = id.to_ascii_lowercase();
                lower.contains(&format!("'{id_l}'")) || lower.contains(&format!("\"{id_l}\""))
            })
            .collect();
        if !needed.is_empty() {
            let arr_json = serde_json::to_string(&needed).unwrap_or_else(|_| "[]".into());
            let shim = format!(
                r#"<script data-od-hud-shim>(function(){{var s={arr_json};var o=document.getElementById.bind(document);document.getElementById=function(id){{var el=o(id);if(el||s.indexOf(id)<0)return el;var d=document.createElement('span');d.style.display='none';return d;}};}})();</script>"#
            );
            if let Some(pos) = out.to_ascii_lowercase().find("<script") {
                out.insert_str(pos, &shim);
            }
        }
    }
    (out, stripped)
}

/// Bỏ thẻ `<script>` vỏ player trong file multi-slide (rescaleStage, showSlide, btnClean, btnFull...).
fn strip_shell_scripts(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut i = 0usize;
    while i < html.len() {
        let Some(rel) = html[i..].find('<') else {
            out.push_str(&html[i..]);
            break;
        };
        let lt = i + rel;
        out.push_str(&html[i..lt]);
        let Some(end) = find_tag_end(html, lt) else {
            out.push_str(&html[lt..]);
            break;
        };
        let (is_close, name, sc) = parse_tag_name(&html[lt..end]);
        if !is_close && !sc && name == "script" {
            let close_end = find_matching_close_tag(html, lt, "script").unwrap_or(html.len());
            let block = &html[lt..close_end];
            let is_shell = [
                "rescaleStage",
                "showSlide(",
                "btnClean",
                "btnFull",
                "data-go",
                "updateHud(",
                "scrollIntoView",
                "syncPage",
                "updateScrollSpacing",
                "#pages",
                "#prev",
                "#next",
                "querySelectorAll('figure')",
                "querySelectorAll(\"figure\")",
            ]
            .iter()
            .filter(|k| block.contains(**k))
            .count()
                >= 2;
            if is_shell {
                i = close_end;
                continue;
            }
            out.push_str(block);
            i = close_end;
            continue;
        }
        out.push_str(&html[lt..end]);
        i = end;
    }
    out
}

/// Tách mảng JSON bắt đầu ngay sau `var <name> = [` (hoặc `const`/`let`).
fn extract_js_json_array(src: &str, var_name: &str) -> Option<Value> {
    let pat = format!(r"\b(?:var|let|const)\s+{}\s*=\s*\[", regex::escape(var_name));
    let re = Regex::new(&pat).ok()?;
    let m = re.find(src)?;
    let start = m.end() - 1; // vị trí dấu '['
    let b = src.as_bytes();
    let mut depth = 0usize;
    let mut in_str = false;
    let mut esc = false;
    let mut i = start;
    while i < b.len() {
        let ch = b[i];
        if in_str {
            if esc {
                esc = false;
            } else if ch == b'\\' {
                esc = true;
            } else if ch == b'"' {
                in_str = false;
            }
        } else {
            match ch {
                b'"' => in_str = true,
                b'[' => depth += 1,
                b']' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        let raw = &src[start..=i];
                        return serde_json::from_str::<Value>(raw).ok();
                    }
                }
                _ => {}
            }
        }
        i += 1;
    }
    None
}

static TITLE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<title[^>]*>(.*?)</title>").unwrap());
static H1_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<h1[^>]*>(.*?)</h1>").unwrap());
static TAG_STRIP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<[^>]+>").unwrap());
static STYLE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<style[^>]*>(.*?)</style>").unwrap());
static LINK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<link\b[^>]*>").unwrap());
static STAGE_DIM_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(?:--stage-w|width)\s*:\s*(1920|1600|1440|1366|1280|1080)px").unwrap());
static STAGE_H_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(?:--stage-h|height)\s*:\s*(1080|900|810|768|720|1920|1350|1440)px").unwrap());

fn clean_text_title(raw: &str) -> String {
    let s = TAG_STRIP.replace_all(raw, " ");
    let s = s.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&nbsp;", " ");
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn extract_title_from_html(html: &str, fallback: &str) -> String {
    if let Some(c) = H1_RE.captures(html) {
        let t = clean_text_title(&c[1]);
        if !t.is_empty() && t.chars().count() <= 120 { return t; }
    }
    if let Some(c) = TITLE_RE.captures(html) {
        let t = clean_text_title(&c[1]);
        if !t.is_empty() { return t; }
    }
    fallback.to_string()
}

fn detect_stage_size(html: &str) -> (u32, u32) {
    let w = STAGE_DIM_RE.captures(html).and_then(|c| c[1].parse::<u32>().ok()).unwrap_or(1920);
    let h = STAGE_H_RE.captures(html).and_then(|c| c[1].parse::<u32>().ok()).unwrap_or(1080);
    if w >= 720 && h >= 480 { (w, h) } else { (1920, 1080) }
}

/// Đọc bề rộng thiết kế từ `main { max-width: Npx }` của tài liệu cuộn-trang để tính khổ 16:9 đúng tỷ lệ gốc.
fn detect_doc_stage_size(html: &str) -> (u32, u32) {
    static MAIN_MAXW_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?is)(?:^|[\s,}])main\s*\{[^}]*?\bmax-width\s*:\s*(\d+)\s*px").unwrap()
    });
    for cap in STYLE_RE.captures_iter(html) {
        if let Some(m) = MAIN_MAXW_RE.captures(&cap[1]) {
            if let Ok(w) = m[1].parse::<u32>() {
                if (1200..=1600).contains(&w) {
                    return (w, (w * 9 + 8) / 16);
                }
            }
        }
    }
    (1440, 810)
}

/// Trích mục lục trang từ `<select>` nằm trong `<header>` hoặc `<nav>` ngoài slide.
fn extract_select_page_titles(html: &str) -> Vec<String> {
    static SELECT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<select\b[^>]*>(.*?)</select>").unwrap());
    static OPTION_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<option\b[^>]*>(.*?)</option>").unwrap());
    static PREFIX_NUM_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^\s*\d+\s*(?:/\s*\d+\s*)?[·\-–—:.]\s*").unwrap()
    });

    let mut i = 0usize;
    while i < html.len() {
        let Some(rel) = html[i..].find('<') else { break };
        let lt = i + rel;
        if html[lt..].starts_with("<!--") {
            i = html[lt + 4..].find("-->").map(|p| lt + 4 + p + 3).unwrap_or(html.len());
            continue;
        }
        let Some(end) = find_tag_end(html, lt) else { break };
        let (is_close, name, sc) = parse_tag_name(&html[lt..end]);
        if !is_close && !sc && matches!(name.as_str(), "header" | "nav") {
            if let Some(block_end) = find_matching_close_tag(html, lt, &name) {
                let block = &html[lt..block_end];
                if let Some(sel) = SELECT_RE.captures(block) {
                    let titles: Vec<String> = OPTION_RE
                        .captures_iter(&sel[1])
                        .filter_map(|oc| {
                            let clean = clean_text_title(&oc[1]);
                            let stripped = PREFIX_NUM_RE.replace(&clean, "").trim().to_string();
                            let out = if stripped.is_empty() { clean } else { stripped };
                            (!out.is_empty()).then_some(out)
                        })
                        .collect();
                    if titles.len() >= 2 {
                        return titles;
                    }
                }
                i = block_end;
                continue;
            }
        }
        i = end;
    }
    Vec::new()
}

fn tag_root_od_slide(slide_html: &str) -> String {
    let Some(lt) = slide_html.find('<') else { return slide_html.to_string() };
    let Some(end) = find_tag_end(slide_html, lt) else { return slide_html.to_string() };
    let open = &slide_html[lt..end];
    if open.to_ascii_lowercase().contains("data-od-slide") {
        return slide_html.to_string();
    }
    let insert_at = end - 1;
    let mut out = String::with_capacity(slide_html.len() + 18);
    out.push_str(&slide_html[..insert_at]);
    out.push_str(r#" data-od-slide="1""#);
    out.push_str(&slide_html[insert_at..]);
    out
}

fn force_eager_images(html: &str) -> String {
    static LAZY_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)\bloading\s*=\s*(?:"lazy"|'lazy'|lazy)"#).unwrap());
    LAZY_RE.replace_all(html, r#"loading="eager""#).into_owned()
}

fn html_attr_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;").replace('>', "&gt;")
}

fn encode_url_path_component(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for &b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn safe_doc_filename(raw_name: &str, unique_hint: u64) -> String {
    let base: String = raw_name
        .chars()
        .map(|c| if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') { '_' } else { c })
        .collect();
    let trimmed = base.trim().trim_matches('.');
    if trimmed.is_empty() {
        format!("doc_{unique_hint:08x}.bin")
    } else {
        trimmed.to_string()
    }
}

/// Xử lý các liên kết tài liệu cục bộ (`<a href="...pdf|pptx|docx...">`):
/// - Nếu file đích tồn tại cạnh file nguồn (≤ 50 MB): sao chép 1 lần vào `dest_root/assets/docs/` và mở tab mới.
/// - Nếu thiếu file: vô hiệu hoá điều hướng chết (`javascript:void(0)`) để không gây 404 làm trắng khung slide.
fn resolve_local_doc_links(
    html: &str,
    src_dir: Option<&Path>,
    dest_root: &Path,
    copied_cache: &mut HashMap<PathBuf, String>,
) -> String {
    static ANCHOR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<a\b([^>]*)>").unwrap());
    static HREF_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?is)\bhref\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'=<>`]+))"#).unwrap()
    });
    static CLASS_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?is)\bclass\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap()
    });
    const DOC_EXTS: &[&str] = &[
        ".pdf", ".pptx", ".ppt", ".docx", ".doc", ".xlsx", ".xls", ".odp", ".odt", ".zip", ".csv", ".txt",
    ];
    const MAX_DOC_BYTES: u64 = 50 * 1024 * 1024;

    ANCHOR_RE
        .replace_all(html, |ac: &regex::Captures| {
            let attrs = &ac[1];
            let Some(hm) = HREF_RE.captures(attrs) else {
                return ac[0].to_string();
            };
            let href_full = hm.get(1).or_else(|| hm.get(2)).or_else(|| hm.get(3)).map(|m| m.as_str()).unwrap_or("");
            let lo = href_full.trim().to_ascii_lowercase();
            if lo.is_empty()
                || lo.starts_with("http://")
                || lo.starts_with("https://")
                || lo.starts_with("mailto:")
                || lo.starts_with("tel:")
                || lo.starts_with("javascript:")
                || lo.starts_with('#')
                || lo.starts_with("data:")
                || lo.starts_with("blob:")
                || lo.starts_with("../assets/")
            {
                return ac[0].to_string();
            }

            let split_idx = href_full.find(['#', '?']).unwrap_or(href_full.len());
            let path_part = &href_full[..split_idx];
            let frag_part = &href_full[split_idx..];
            let decoded_path = String::from_utf8_lossy(&percent_decode_bytes(path_part)).into_owned();
            let decoded_lo = decoded_path.to_ascii_lowercase();
            if !DOC_EXTS.iter().any(|ext| decoded_lo.ends_with(ext)) {
                return ac[0].to_string();
            }

            let candidate = src_dir.map(|d| d.join(&decoded_path));
            let found_file = candidate.filter(|p| {
                p.is_file() && std::fs::metadata(p).map(|m| m.len() <= MAX_DOC_BYTES).unwrap_or(false)
            });

            if let Some(src_file) = found_file {
                let canon = std::fs::canonicalize(&src_file).unwrap_or_else(|_| src_file.clone());
                let saved_name = if let Some(existing) = copied_cache.get(&canon) {
                    existing.clone()
                } else {
                    let docs_dir = dest_root.join("assets/docs");
                    if std::fs::create_dir_all(&docs_dir).is_err() {
                        return ac[0].to_string();
                    }
                    let raw_fname = src_file.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                    let h = fnv1a64(canon.to_string_lossy().as_bytes());
                    let mut name = safe_doc_filename(&raw_fname, h);
                    if docs_dir.join(&name).exists() && copied_cache.values().any(|v| v == &name) {
                        name = format!("{:08x}_{name}", (h & 0xffff_ffff) as u32);
                    }
                    let dst = docs_dir.join(&name);
                    if std::fs::copy(&src_file, &dst).is_err() {
                        return ac[0].to_string();
                    }
                    copied_cache.insert(canon, name.clone());
                    name
                };
                let new_href = format!("href=\"../assets/docs/{}{}\"", encode_url_path_component(&saved_name), frag_part);
                let mut new_attrs = HREF_RE.replace(attrs, new_href.as_str()).into_owned();
                if !new_attrs.to_ascii_lowercase().contains("target=") {
                    new_attrs.push_str(r#" target="_blank""#);
                }
                if !new_attrs.to_ascii_lowercase().contains("rel=") {
                    new_attrs.push_str(r#" rel="noopener""#);
                }
                format!("<a{new_attrs}>")
            } else {
                let basename = Path::new(&decoded_path)
                    .file_name()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| decoded_path.clone());
                let tip = html_attr_escape(&format!("Tài liệu tham khảo: {basename} (không có file đính kèm)"));
                let orig_esc = html_attr_escape(href_full);
                let mut new_attrs = HREF_RE.replace(attrs, r#"href="javascript:void(0)""#).into_owned();
                if CLASS_RE.is_match(&new_attrs) {
                    new_attrs = CLASS_RE
                        .replace(&new_attrs, |cc: &regex::Captures| {
                            let val = cc.get(1).or_else(|| cc.get(2)).map(|m| m.as_str()).unwrap_or("");
                            format!(r#"class="{val} od-missing-doc-link""#)
                        })
                        .into_owned();
                } else {
                    new_attrs.push_str(r#" class="od-missing-doc-link""#);
                }
                new_attrs.push_str(&format!(r#" data-od-missing-doc="{orig_esc}" onclick="return false" title="{tip}""#));
                format!("<a{new_attrs}>")
            }
        })
        .into_owned()
}

/// Phát hiện file SPA/React/Babel/Vue/Tailwind JS rỗng cần Tầng 2 Headless Chrome/Edge DOM Snapshot.
pub fn detect_needs_headless(html: &str) -> bool {
    let lo = html.to_ascii_lowercase();
    let has_framework = lo.contains("text/babel")
        || lo.contains("reactdom")
        || lo.contains("createroot(")
        || lo.contains("react.production")
        || lo.contains("react.development")
        || lo.contains("cdn.tailwindcss.com")
        || lo.contains("vue.global")
        || lo.contains("createapp(");
    if !has_framework {
        return false;
    }
    // Kiểm tra lượng chữ hiển thị tĩnh trong <body> (bỏ <script>/<style>)
    let body = if let Some(p) = lo.find("<body") {
        let start = find_tag_end(html, p).unwrap_or(p);
        let end = lo.rfind("</body>").unwrap_or(html.len());
        &html[start..end]
    } else {
        html
    };
    let no_script = Regex::new(r"(?is)<(?:script|style)[^>]*>.*?</(?:script|style)>").unwrap().replace_all(body, "");
    let plain = clean_text_title(&no_script);
    plain.chars().count() < 80 || lo.contains(r#"id="root"></div>"#) || lo.contains(r#"id="app"></div>"#)
}

fn write_compat_css(dest: &Path, sw: u32, sh: u32) -> Result<(), DeckError> {
    let assets = dest.join("assets/imported");
    std::fs::create_dir_all(&assets).map_err(|e| DeckError::Io(assets.display().to_string(), e))?;
    let css = format!(
        r##"/* OpenDeck compat.css — giữ nguyên thẩm mỹ gốc, vô hiệu hoá ẩn slide player ngoài */
html, body {{
  margin: 0 !important;
  padding: 0 !important;
  width: {sw}px;
  height: {sh}px;
  overflow: hidden !important;
  background: transparent;
}}
.app-shell {{
  width: {sw}px !important;
  height: {sh}px !important;
  padding: 0 !important;
  margin: 0 !important;
  display: block !important;
}}
.stage {{
  width: {sw}px !important;
  height: {sh}px !important;
  transform: none !important;
  margin: 0 !important;
  position: relative !important;
}}
.slide, section.slide, [data-slide] {{
  display: block !important;
  opacity: 1 !important;
  visibility: visible !important;
  position: relative !important;
  width: {sw}px;
  height: {sh}px;
}}
.hud-bar, .hud-controls, #bar, .presentation-controls {{
  display: none !important;
}}
body.final *, body.final *::before, body.final *::after {{
  animation-iteration-count: 1 !important;
  transition-duration: 0s !important;
}}
"##
    );
    let fp = assets.join("compat.css");
    std::fs::write(&fp, css).map_err(|e| DeckError::Io(fp.display().to_string(), e))
}

fn write_deck_json(dest: &Path, title: &str, size: (u32, u32), slides: &[(String, String)], is_web: bool) -> Result<(), DeckError> {
    let fmt = if is_web {
        json!({ "id": "web-page", "width": size.0, "height": size.1 })
    } else {
        json!({ "width": size.0, "height": size.1 })
    };
    let arr: Vec<Value> = slides
        .iter()
        .map(|(file, stitle)| json!({ "file": file, "title": stitle, "notes": "" }))
        .collect();
    let doc = json!({
        "title": title,
        "size": [size.0, size.1],
        "format": fmt,
        "slides": arr,
    });
    let fp = dest.join("deck.json");
    let body = serde_json::to_vec_pretty(&doc).map_err(|e| DeckError::Bad(e.to_string()))?;
    std::fs::write(&fp, body).map_err(|e| DeckError::Io(fp.display().to_string(), e))
}

/// Viết lại đường dẫn tương đối cục bộ (`href="css/..."`, `src="./images/..."`) khi slide nằm sâu hơn 1 cấp (`slides/NN.html`).
fn prefix_relative_assets(html: &str, prefix: &str) -> String {
    static REL_ATTR: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?i)\b(href|src|poster)\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap()
    });
    REL_ATTR
        .replace_all(html, |c: &regex::Captures| {
            let attr = &c[1];
            let (q, val) = if let Some(m) = c.get(2) {
                ("\"", m.as_str())
            } else if let Some(m) = c.get(3) {
                ("'", m.as_str())
            } else {
                return c[0].to_string();
            };
            let lo = val.to_ascii_lowercase();
            if val.is_empty()
                || lo.starts_with("http://")
                || lo.starts_with("https://")
                || lo.starts_with("data:")
                || lo.starts_with("blob:")
                || lo.starts_with('#')
                || lo.starts_with('/')
                || lo.starts_with("../")
                || lo.starts_with("mailto:")
                || lo.starts_with("javascript:")
                || lo.starts_with("@@a")
            {
                return c[0].to_string();
            }
            let clean = val.strip_prefix("./").unwrap_or(val);
            format!("{attr}={q}{prefix}{clean}{q}")
        })
        .into_owned()
}

// ───────────── Detector 1A: var S + var A + @@An@@ ─────────────

fn try_import_bundle_sa(html: &str, src: &Path, dest: &Path) -> Result<Option<ImportMeta>, DeckError> {
    if !html.contains("var S") && !html.contains("const S") && !html.contains("let S") {
        return Ok(None);
    }
    let Some(Value::Array(s_arr)) = extract_js_json_array(html, "S") else {
        return Ok(None);
    };
    if s_arr.is_empty() || !s_arr[0].get("h").is_some_and(Value::is_string) {
        return Ok(None);
    }
    let assets_dir = dest.join("assets/imported");
    let slides_dir = dest.join("slides");
    std::fs::create_dir_all(&assets_dir).map_err(|e| DeckError::Io(assets_dir.display().to_string(), e))?;
    std::fs::create_dir_all(&slides_dir).map_err(|e| DeckError::Io(slides_dir.display().to_string(), e))?;

    let mut asset_replacements: Vec<(String, String)> = Vec::new();
    let mut extracted = 0usize;
    if let Some(Value::Array(a_arr)) = extract_js_json_array(html, "A") {
        for (i, item) in a_arr.iter().enumerate() {
            if let Some(uri) = item.as_str() {
                if let Some((bytes, ext)) = decode_data_uri(uri) {
                    let fname = format!("a{i:03}.{ext}");
                    let fp = assets_dir.join(&fname);
                    std::fs::write(&fp, &bytes).map_err(|e| DeckError::Io(fp.display().to_string(), e))?;
                    asset_replacements.push((format!("@@A{i}@@"), format!("../assets/imported/{fname}")));
                    extracted += 1;
                }
            }
        }
    }

    let mut slide_entries = Vec::new();
    let mut total_stripped = 0usize;
    let mut fonts_set = BTreeSet::new();
    let mut google_fonts = Vec::new();
    let mut size = (1920u32, 1080u32);

    for (idx, item) in s_arr.iter().enumerate() {
        let Some(raw_h) = item.get("h").and_then(Value::as_str) else { continue };
        let mut h = raw_h.to_string();
        for (token, path) in &asset_replacements {
            if h.contains(token.as_str()) {
                h = h.replace(token.as_str(), path.as_str());
            }
        }
        if idx == 0 {
            size = detect_stage_size(&h);
        }
        for f in extract_google_fonts(&h) {
            if fonts_set.insert(f.to_ascii_lowercase()) {
                google_fonts.push(f);
            }
        }
        let (clean_h, stripped) = strip_hud_elements(&h);
        total_stripped += stripped;
        let fallback_t = format!("Slide {}", idx + 1);
        let stitle = item
            .get("t")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| extract_title_from_html(&clean_h, &fallback_t));
        let rel = format!("slides/{:02}.html", idx + 1);
        let fp = dest.join(&rel);
        std::fs::write(&fp, clean_h.as_bytes()).map_err(|e| DeckError::Io(fp.display().to_string(), e))?;
        slide_entries.push((rel, stitle));
    }

    let deck_title = src
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| extract_title_from_html(html, "Imported Deck"));
    write_deck_json(dest, &deck_title, size, &slide_entries, false)?;
    let meta = ImportMeta {
        version: 1,
        source_path: src.display().to_string(),
        source_name: src.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
        detector: "single_html_bundle_sa".into(),
        slide_count: slide_entries.len(),
        extracted_assets: extracted,
        deduped_assets: 0,
        stripped_hud_nodes: total_stripped,
        fonts_status: if google_fonts.is_empty() { "none".into() } else { "pending".into() },
        google_fonts,
        needs_headless: false,
        headless_used: false,
    };
    write_import_meta(dest, &meta)?;
    Ok(Some(meta))
}

// ───────────── Detector 1B: OpenDeck Portable HTML Export ─────────────

static OD_FILE_TAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)<script\s+type\s*=\s*["']text/plain["']\s+id\s*=\s*["']f(\d+)["'][^>]*>(.*?)</script>"#).unwrap()
});

fn try_import_opendeck_export(html: &str, src: &Path, dest: &Path) -> Result<Option<ImportMeta>, DeckError> {
    if !html.contains(r#"id="f0""#) || !html.contains(r#"type="text/plain""#) {
        return Ok(None);
    }
    let marker = "})({";
    let Some(pos) = html.rfind(marker) else { return Ok(None) };
    let json_start = pos + 3;
    let Some(end_rel) = html[json_start..].rfind("})</script>") else { return Ok(None) };
    let json_raw = &html[json_start..json_start + end_rel + 1];
    let Ok(data) = serde_json::from_str::<Value>(json_raw) else { return Ok(None) };
    let Some(files_map) = data.get("files").and_then(Value::as_object) else { return Ok(None) };
    let Some(Value::Array(slides_arr)) = data.get("slides") else { return Ok(None) };

    let mut id_bodies: HashMap<usize, Vec<u8>> = HashMap::new();
    for cap in OD_FILE_TAG.captures_iter(html) {
        if let (Ok(id), Some(bytes)) = (cap[1].parse::<usize>(), decode_base64(&cap[2])) {
            id_bodies.insert(id, bytes);
        }
    }
    if id_bodies.is_empty() {
        return Ok(None);
    }
    std::fs::create_dir_all(dest).map_err(|e| DeckError::Io(dest.display().to_string(), e))?;
    let mut extracted = 0usize;
    for (rel_path, meta_val) in files_map {
        let Some(fid) = meta_val.get(0).and_then(Value::as_u64).map(|n| n as usize) else { continue };
        let Some(bytes) = id_bodies.get(&fid) else { continue };
        if rel_path.contains("..") || rel_path.starts_with('/') { continue; }
        let out_p = dest.join(rel_path);
        if let Some(par) = out_p.parent() {
            std::fs::create_dir_all(par).map_err(|e| DeckError::Io(par.display().to_string(), e))?;
        }
        std::fs::write(&out_p, bytes).map_err(|e| DeckError::Io(out_p.display().to_string(), e))?;
        extracted += 1;
    }
    let size = (
        data.get("size").and_then(|a| a.get(0)).and_then(Value::as_u64).unwrap_or(1920) as u32,
        data.get("size").and_then(|a| a.get(1)).and_then(Value::as_u64).unwrap_or(1080) as u32,
    );
    let title = data.get("title").and_then(Value::as_str).unwrap_or("Imported OpenDeck").to_string();
    let slides: Vec<(String, String)> = slides_arr
        .iter()
        .enumerate()
        .filter_map(|(i, s)| {
            let f = s.get("file").and_then(Value::as_str)?.to_string();
            let t = s.get("title").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| format!("Slide {}", i + 1));
            Some((f, t))
        })
        .collect();
    if slides.is_empty() {
        return Ok(None);
    }
    write_deck_json(dest, &title, size, &slides, false)?;
    let meta = ImportMeta {
        version: 1,
        source_path: src.display().to_string(),
        source_name: src.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
        detector: "opendeck_html_export".into(),
        slide_count: slides.len(),
        extracted_assets: extracted,
        deduped_assets: 0,
        stripped_hud_nodes: 0,
        google_fonts: Vec::new(),
        fonts_status: "none".into(),
        needs_headless: false,
        headless_used: false,
    };
    write_import_meta(dest, &meta)?;
    Ok(Some(meta))
}

// ───────────── Detector 2: Single-HTML Multi-Slide ─────────────

fn collect_multi_slides(body: &str) -> Vec<String> {
    let mut slides = Vec::new();
    let mut i = 0usize;
    // Ưu tiên 1: <section|div|article class="...slide..." hoặc [data-slide]>
    while i < body.len() {
        let Some(rel) = body[i..].find('<') else { break };
        let lt = i + rel;
        if body[lt..].starts_with("<!--") {
            i = body[lt + 4..].find("-->").map(|p| lt + 4 + p + 3).unwrap_or(body.len());
            continue;
        }
        let Some(end) = find_tag_end(body, lt) else { break };
        let tag_raw = &body[lt..end];
        let (is_close, name, sc) = parse_tag_name(tag_raw);
        if !is_close && !sc && matches!(name.as_str(), "section" | "div" | "article") {
            let is_slide = has_class(tag_raw, "slide") || tag_raw.to_ascii_lowercase().contains("data-slide=");
            if is_slide {
                if let Some(close_end) = find_matching_close_tag(body, lt, &name) {
                    slides.push(body[lt..close_end].to_string());
                    i = close_end;
                    continue;
                }
            }
        }
        i = end;
    }
    if slides.len() >= 2 {
        return slides;
    }
    // Ưu tiên 2: Reveal.js .reveal .slides > section
    let lo = body.to_ascii_lowercase();
    if let Some(pos) = lo.find("slides") {
        let win_start = pos.saturating_sub(30);
        if lo[win_start..pos + 6].contains("class") && lo.contains("reveal") {
            let mut rev = Vec::new();
            let mut j = body[pos..].find('>').map(|p| pos + p + 1).unwrap_or(body.len());
            while j < body.len() {
                let Some(rel) = body[j..].find('<') else { break };
                let lt = j + rel;
                let Some(end) = find_tag_end(body, lt) else { break };
                let (is_close, name, sc) = parse_tag_name(&body[lt..end]);
                if is_close && name == "div" {
                    break;
                }
                if !is_close && !sc && name == "section" {
                    if let Some(close_end) = find_matching_close_tag(body, lt, "section") {
                        rev.push(body[lt..close_end].to_string());
                        j = close_end;
                        continue;
                    }
                }
                j = end;
            }
            if rev.len() >= 2 {
                return rev;
            }
        }
    }
    Vec::new()
}

fn write_doc_compat_css(dest: &Path, sw: u32, sh: u32) -> Result<(), DeckError> {
    let assets = dest.join("assets/imported");
    std::fs::create_dir_all(&assets).map_err(|e| DeckError::Io(assets.display().to_string(), e))?;
    let css = format!(
        r##"/* OpenDeck doc-compat.css — chuẩn hoá tràn viền 16:9 cho HTML Document-Scroll */
html, body {{
  margin: 0 !important;
  padding: 0 !important;
  width: {sw}px !important;
  height: {sh}px !important;
  overflow: hidden !important;
  background: #fff !important;
}}
body > main, main.stage {{
  width: {sw}px !important;
  height: {sh}px !important;
  max-width: none !important;
  margin: 0 !important;
  padding: 0 !important;
  display: block !important;
  overflow: hidden !important;
  background: transparent !important;
}}
main::after, main::before {{
  content: none !important;
  display: none !important;
}}
[data-od-slide] {{
  margin: 0 !important;
  width: 100% !important;
  height: {sh}px !important;
  min-height: 0 !important;
  max-width: none !important;
  aspect-ratio: auto !important;
  border-radius: 0 !important;
  border-left: 0 !important;
  border-right: 0 !important;
  border-bottom: 0 !important;
  box-shadow: none !important;
  box-sizing: border-box !important;
  overflow: hidden !important;
  display: flex !important;
  flex-direction: column !important;
}}
figure[data-od-slide]:has(> img) {{
  background: #0f172a;
}}
figure[data-od-slide]:has(> img):has(> .slide-label) {{
  background: #fff;
}}
figure[data-od-slide] > img {{
  flex: 1 1 0 !important;
  min-height: 0 !important;
  width: 100% !important;
  height: 100% !important;
  object-fit: contain !important;
  display: block !important;
}}
figure[data-od-slide] > .slide-label {{
  flex: 0 0 auto !important;
}}
.case-body, .brief-content {{
  flex: 1 1 auto !important;
  min-height: 0 !important;
}}
.brief-source, figcaption.case-source {{
  flex: 0 0 auto !important;
}}
.od-doc-scroll-body {{
  overflow-y: auto !important;
  overscroll-behavior: contain;
}}
.od-missing-doc-link {{
  cursor: help !important;
  text-decoration-style: dotted !important;
}}
body.final .od-doc-scroll-body {{
  overflow: hidden !important;
}}
header.od-removed-hud, .hud-bar, .hud-controls, #bar, .presentation-controls {{
  display: none !important;
}}
body.final *, body.final *::before, body.final *::after {{
  animation-iteration-count: 1 !important;
  transition-duration: 0s !important;
}}
"##
    );
    std::fs::write(assets.join("compat.css"), css).map_err(|e| DeckError::Io("compat.css".into(), e))?;
    let fit_js = r##"(function(){
  function fit(){
    var stageH = document.documentElement.clientHeight || window.innerHeight || 810;
    var fig = document.querySelector('[data-od-slide]');
    if (!fig) return;
    if (fig.querySelector(':scope > img') && !fig.querySelector('.case-body,.brief-content')) return;
    var bodyEl = fig.querySelector('.case-body,.brief-content');
    fig.style.zoom = '';
    fig.style.height = stageH + 'px';
    if (bodyEl) bodyEl.classList.remove('od-doc-scroll-body');
    fig.classList.remove('od-doc-scroll-body');
    var needed = fig.scrollHeight;
    if (bodyEl && bodyEl.scrollHeight > bodyEl.clientHeight + 2) {
      needed = needed + (bodyEl.scrollHeight - bodyEl.clientHeight);
    }
    if (needed <= stageH + 2) return;
    var ratio = stageH / needed;
    var isFinal = document.body && document.body.classList.contains('final');
    if (ratio >= 0.82) {
      fig.style.zoom = ratio.toFixed(4);
      fig.style.height = Math.ceil(stageH / ratio) + 'px';
    } else if (isFinal) {
      var zf = Math.max(0.68, ratio);
      fig.style.zoom = zf.toFixed(4);
      fig.style.height = Math.ceil(stageH / zf) + 'px';
    } else {
      fig.style.zoom = '0.85';
      fig.style.height = Math.ceil(stageH / 0.85) + 'px';
      (bodyEl || fig).classList.add('od-doc-scroll-body');
    }
  }
  function schedule(){ requestAnimationFrame(fit); }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', schedule);
  else schedule();
  window.addEventListener('load', schedule);
  window.addEventListener('resize', schedule);
  if (document.fonts && document.fonts.ready) document.fonts.ready.then(schedule);
  if (window.MutationObserver && document.body) {
    new MutationObserver(schedule).observe(document.body, { attributes: true, attributeFilter: ['class'] });
  }
})();
"##;
    std::fs::write(assets.join("doc-fit.js"), fit_js).map_err(|e| DeckError::Io("doc-fit.js".into(), e))
}

fn collect_document_slides(body: &str, full_html: &str) -> Vec<String> {
    let lo = body.to_ascii_lowercase();
    let container_slice = if let Some(mp) = lo.find("<main") {
        if let Some(m_end) = find_matching_close_tag(body, mp, "main") {
            let open_end = find_tag_end(body, mp).unwrap_or(mp);
            let close_start = body[open_end..m_end].rfind('<').map(|p| open_end + p).unwrap_or(m_end);
            &body[open_end..close_start]
        } else {
            body
        }
    } else {
        body
    };

    let mut figs = Vec::new();
    let mut secs = Vec::new();
    let mut fig_signal = false;
    let mut sec_signal_count = 0usize;
    let mut i = 0usize;
    while i < container_slice.len() {
        let Some(rel) = container_slice[i..].find('<') else { break };
        let lt = i + rel;
        if container_slice[lt..].starts_with("<!--") {
            i = container_slice[lt + 4..].find("-->").map(|p| lt + 4 + p + 3).unwrap_or(container_slice.len());
            continue;
        }
        let Some(end) = find_tag_end(container_slice, lt) else { break };
        let tag_raw = &container_slice[lt..end];
        let (is_close, name, sc) = parse_tag_name(tag_raw);
        if is_close || sc {
            i = end;
            continue;
        }
        if let Some(close_end) = find_matching_close_tag(container_slice, lt, &name) {
            if name == "figure" {
                let id_l = get_attr(tag_raw, "id").unwrap_or_default().to_ascii_lowercase();
                let cls_l = get_attr(tag_raw, "class").unwrap_or_default().to_ascii_lowercase();
                if id_l.starts_with("trang-") || id_l.starts_with("page-") || id_l.starts_with("slide-") || cls_l.contains("slide") || cls_l.contains("page") {
                    fig_signal = true;
                }
                figs.push(container_slice[lt..close_end].to_string());
            } else if matches!(name.as_str(), "section" | "article") {
                let id_l = get_attr(tag_raw, "id").unwrap_or_default().to_ascii_lowercase();
                let cls_l = get_attr(tag_raw, "class").unwrap_or_default().to_ascii_lowercase();
                if id_l.starts_with("trang-") || id_l.starts_with("page-") || id_l.starts_with("slide-") || cls_l.contains("-slide") || cls_l.contains("_slide") || cls_l.contains("page-") {
                    sec_signal_count += 1;
                }
                secs.push(container_slice[lt..close_end].to_string());
            }
            i = close_end;
            continue;
        }
        i = end;
    }

    let html_l = full_html.to_lowercase();
    let has_doc_nav = (html_l.contains("<select") && (html_l.contains("id=\"pages\"") || html_l.contains("id=\"prev\"") || html_l.contains("điều hướng")))
        || html_l.contains("queryselectorall('figure')")
        || html_l.contains("queryselectorall(\"figure\")")
        || html_l.contains("scrollintoview");

    if figs.len() >= 2 && (fig_signal || has_doc_nav) {
        return figs;
    }
    if secs.len() >= 2 && sec_signal_count * 2 > secs.len() {
        return secs;
    }
    Vec::new()
}

fn try_import_multi_slide(html: &str, src: &Path, src_dir: Option<&Path>, dest: &Path, rel_asset_prefix: &str) -> Result<Option<ImportMeta>, DeckError> {
    let lo = html.to_ascii_lowercase();
    let body_range = if let Some(bp) = lo.find("<body") {
        let s = find_tag_end(html, bp).unwrap_or(bp);
        let e = lo.rfind("</body>").unwrap_or(html.len());
        &html[s..e]
    } else {
        html
    };
    let mut raw_slides = collect_multi_slides(body_range);
    let mut is_doc_scroll = false;
    if raw_slides.len() < 2 {
        let doc_slides = collect_document_slides(body_range, html);
        if doc_slides.len() >= 2 {
            raw_slides = doc_slides;
            is_doc_scroll = true;
        } else {
            return Ok(None);
        }
    }

    let select_titles = if is_doc_scroll { extract_select_page_titles(html) } else { Vec::new() };
    let assets_dir = dest.join("assets/imported");
    let slides_dir = dest.join("slides");
    std::fs::create_dir_all(&assets_dir).map_err(|e| DeckError::Io(assets_dir.display().to_string(), e))?;
    std::fs::create_dir_all(&slides_dir).map_err(|e| DeckError::Io(slides_dir.display().to_string(), e))?;

    let size = if is_doc_scroll { detect_doc_stage_size(html) } else { detect_stage_size(html) };
    let google_fonts = extract_google_fonts(html);
    let mut uri_cache = HashMap::new();
    let mut copied_docs = HashMap::new();
    let mut total_extracted = 0usize;
    let mut total_deduped = 0usize;

    // Tách <style> dùng chung & <link> stylesheet
    let mut theme_css = String::new();
    for cap in STYLE_RE.captures_iter(html) {
        theme_css.push_str(&cap[1]);
        theme_css.push('\n');
    }
    let (theme_css, ex, dd) = dedup_data_uris(&theme_css, &assets_dir, "./", 1024, &mut uri_cache)?;
    total_extracted += ex;
    total_deduped += dd;
    std::fs::write(assets_dir.join("theme.css"), theme_css.as_bytes()).map_err(|e| DeckError::Io("theme.css".into(), e))?;
    if is_doc_scroll {
        write_doc_compat_css(dest, size.0, size.1)?;
    } else {
        write_compat_css(dest, size.0, size.1)?;
    }

    let mut head_links = String::new();
    for m in LINK_RE.find_iter(html) {
        let tag = m.as_str();
        let tl = tag.to_ascii_lowercase();
        if tl.contains("stylesheet") || tl.contains("fonts.googleapis.com") || tl.contains("preconnect") {
            let rewritten = prefix_relative_assets(tag, rel_asset_prefix);
            head_links.push_str("  ");
            head_links.push_str(&rewritten);
            head_links.push('\n');
        }
    }
    let fit_script_tag = if is_doc_scroll {
        "  <script defer src=\"../assets/imported/doc-fit.js\"></script>\n"
    } else {
        ""
    };

    let (_, stripped_outer) = strip_hud_elements(body_range);
    let mut total_stripped = stripped_outer;
    let mut slide_entries = Vec::new();
    for (idx, raw_sl) in raw_slides.iter().enumerate() {
        let (no_hud, st_n) = strip_hud_elements(raw_sl);
        total_stripped += st_n;
        let no_shell = strip_shell_scripts(&no_hud);
        let (deduped_sl, ex, dd) = dedup_data_uris(&no_shell, &assets_dir, "../assets/imported/", 1024, &mut uri_cache)?;
        total_extracted += ex;
        total_deduped += dd;
        let linked_sl = if is_doc_scroll {
            let eager = force_eager_images(&tag_root_od_slide(&deduped_sl));
            resolve_local_doc_links(&eager, src_dir, dest, &mut copied_docs)
        } else {
            deduped_sl
        };
        let rewritten_sl = prefix_relative_assets(&linked_sl, rel_asset_prefix);
        let fallback_t = format!("Slide {}", idx + 1);
        let stitle = if select_titles.len() == raw_slides.len() {
            select_titles[idx].clone()
        } else {
            extract_title_from_html(&rewritten_sl, &fallback_t)
        };
        let doc = format!(
            r#"<!doctype html>
<html lang="vi">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width={sw}, initial-scale=1">
  <title>{title}</title>
{head_links}  <link rel="stylesheet" href="../assets/imported/theme.css">
  <link rel="stylesheet" href="../assets/imported/compat.css">
{fit_script_tag}</head>
<body>
  <main class="stage">
{content}
  </main>
</body>
</html>
"#,
            sw = size.0,
            title = stitle.replace('&', "&amp;").replace('<', "&lt;"),
            head_links = head_links,
            fit_script_tag = fit_script_tag,
            content = rewritten_sl
        );
        let rel = format!("slides/{:02}.html", idx + 1);
        let fp = dest.join(&rel);
        std::fs::write(&fp, doc.as_bytes()).map_err(|e| DeckError::Io(fp.display().to_string(), e))?;
        slide_entries.push((rel, stitle));
    }

    let deck_title = src
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| extract_title_from_html(html, "Imported Deck"));
    write_deck_json(dest, &deck_title, size, &slide_entries, false)?;
    let meta = ImportMeta {
        version: 1,
        source_path: src.display().to_string(),
        source_name: src.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
        detector: if is_doc_scroll {
            "single_html_document_slides".into()
        } else {
            "single_html_multi_slide".into()
        },
        slide_count: slide_entries.len(),
        extracted_assets: total_extracted,
        deduped_assets: total_deduped,
        stripped_hud_nodes: total_stripped,
        fonts_status: if google_fonts.is_empty() { "none".into() } else { "pending".into() },
        google_fonts,
        needs_headless: false,
        headless_used: false,
    };
    write_import_meta(dest, &meta)?;
    Ok(Some(meta))
}

// ───────────── Detector 4: Single-HTML 1 trang (+ NeedsHeadless) ─────────────

fn import_single_page(html: &str, src: &Path, dest: &Path, rel_asset_prefix: &str) -> Result<ImportMeta, DeckError> {
    let assets_dir = dest.join("assets/imported");
    let slides_dir = dest.join("slides");
    std::fs::create_dir_all(&assets_dir).map_err(|e| DeckError::Io(assets_dir.display().to_string(), e))?;
    std::fs::create_dir_all(&slides_dir).map_err(|e| DeckError::Io(slides_dir.display().to_string(), e))?;

    let needs_headless = detect_needs_headless(html);
    let google_fonts = extract_google_fonts(html);
    let size = detect_stage_size(html);
    let is_web = !html.to_ascii_lowercase().contains("1920") && !html.to_ascii_lowercase().contains("16/9") && !needs_headless;
    let (clean, stripped) = strip_hud_elements(html);
    let mut uri_cache = HashMap::new();
    let (deduped, extracted, deduped_n) = dedup_data_uris(&clean, &assets_dir, "../assets/imported/", 1024, &mut uri_cache)?;
    let rewritten = prefix_relative_assets(&deduped, rel_asset_prefix);
    let title = extract_title_from_html(&rewritten, &src.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Trang HTML".into()));
    let rel = "slides/01.html".to_string();
    std::fs::write(dest.join(&rel), rewritten.as_bytes()).map_err(|e| DeckError::Io(rel.clone(), e))?;
    write_deck_json(dest, &title, size, &[(rel, title.clone())], is_web)?;
    let meta = ImportMeta {
        version: 1,
        source_path: src.display().to_string(),
        source_name: src.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
        detector: if needs_headless { "spa_needs_headless".into() } else { "single_html_page".into() },
        slide_count: 1,
        extracted_assets: extracted,
        deduped_assets: deduped_n,
        stripped_hud_nodes: stripped,
        fonts_status: if google_fonts.is_empty() { "none".into() } else { "pending".into() },
        google_fonts,
        needs_headless,
        headless_used: false,
    };
    write_import_meta(dest, &meta)?;
    Ok(meta)
}

// ───────────── Cổng vào Tầng 1 ─────────────

/// Nhập 1 file `.html`/`.htm` độc lập vào thư mục cache `dest` (không chạm file gốc).
pub fn import_html_file(src: &Path, dest: &Path) -> Result<ImportMeta, DeckError> {
    let html = std::fs::read_to_string(src).map_err(|e| DeckError::Io(src.display().to_string(), e))?;
    let tmp = dest.with_extension("part");
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).map_err(|e| DeckError::Io(tmp.display().to_string(), e))?;
    let res = import_html_str(&html, src, src.parent(), &tmp, "../");
    match res {
        Ok(meta) => {
            let _ = std::fs::remove_dir_all(dest);
            std::fs::rename(&tmp, dest).map_err(|e| DeckError::Io(dest.display().to_string(), e))?;
            Ok(meta)
        }
        Err(e) => {
            let _ = std::fs::remove_dir_all(&tmp);
            Err(e)
        }
    }
}

fn import_html_str(html: &str, src: &Path, src_dir: Option<&Path>, dest: &Path, rel_asset_prefix: &str) -> Result<ImportMeta, DeckError> {
    if let Some(m) = try_import_opendeck_export(html, src, dest)? {
        return Ok(m);
    }
    if let Some(m) = try_import_bundle_sa(html, src, dest)? {
        return Ok(m);
    }
    if let Some(m) = try_import_multi_slide(html, src, src_dir, dest, rel_asset_prefix)? {
        return Ok(m);
    }
    import_single_page(html, src, dest, rel_asset_prefix)
}

fn is_junk_name(name: &str) -> bool {
    name == "__MACOSX" || name == ".DS_Store" || name.eq_ignore_ascii_case("Thumbs.db") || name.starts_with("._")
}

/// Kiểm tra nhanh thư mục có chứa file `.html`/`.htm` nào (bỏ qua `__MACOSX`) hay không.
pub fn dir_has_html(dir: &Path) -> bool {
    let Ok(rd) = std::fs::read_dir(dir) else { return false };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if is_junk_name(&name) { continue; }
        let p = e.path();
        if p.is_file() {
            if matches!(p.extension().and_then(|x| x.to_str()).map(str::to_ascii_lowercase).as_deref(), Some("html" | "htm")) {
                return true;
            }
        } else if p.is_dir() && dir_has_html(&p) {
            return true;
        }
    }
    false
}

/// Đi xuống tối đa 3 cấp nếu thư mục chỉ chứa 1 thư mục con duy nhất (bỏ qua `__MACOSX`).
fn unwrap_single_child_dir(root: &Path) -> PathBuf {
    let mut cur = root.to_path_buf();
    for _ in 0..3 {
        let Ok(rd) = std::fs::read_dir(&cur) else { break };
        let items: Vec<_> = rd
            .flatten()
            .filter(|e| !is_junk_name(&e.file_name().to_string_lossy()))
            .collect();
        if items.len() == 1 && items[0].path().is_dir() {
            cur = items[0].path();
        } else {
            break;
        }
    }
    cur
}

fn collect_html_files(base: &Path, cur: &Path, depth: usize, out: &mut Vec<String>) {
    if depth > 2 { return; }
    let Ok(rd) = std::fs::read_dir(cur) else { return };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if is_junk_name(&name) || name == "node_modules" { continue; }
        let p = e.path();
        if p.is_file() {
            if matches!(p.extension().and_then(|x| x.to_str()).map(str::to_ascii_lowercase).as_deref(), Some("html" | "htm")) {
                if let Ok(rel) = p.strip_prefix(base) {
                    out.push(rel.to_string_lossy().replace('\\', "/"));
                }
            }
        } else if p.is_dir() {
            collect_html_files(base, &p, depth + 1, out);
        }
    }
}

/// Sao chép đệ quy nội dung thư mục `src` sang `dst`, bỏ qua rác hệ thống (`__MACOSX`, `.DS_Store`...).
pub fn copy_dir_clean(src: &Path, dst: &Path) -> Result<(), DeckError> {
    std::fs::create_dir_all(dst).map_err(|e| DeckError::Io(dst.display().to_string(), e))?;
    let rd = std::fs::read_dir(src).map_err(|e| DeckError::Io(src.display().to_string(), e))?;
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if is_junk_name(&name) { continue; }
        let sp = e.path();
        let dp = dst.join(&name);
        if sp.is_dir() {
            copy_dir_clean(&sp, &dp)?;
        } else if sp.is_file() {
            std::fs::copy(&sp, &dp).map_err(|err| DeckError::Io(dp.display().to_string(), err))?;
        }
    }
    Ok(())
}

/// Chuẩn hoá thư mục đã giải nén từ `.zip` hoặc bản sao cache của thư mục ngoài chưa có `deck.json`.
pub fn normalize_extracted_dir(dir: &Path, src_hint: Option<&Path>) -> Result<ImportMeta, DeckError> {
    let content_root = unwrap_single_child_dir(dir);
    // Nếu dữ liệu nằm trong thư mục con duy nhất, chép phẳng lên `dir` để đường dẫn `../` luôn chuẩn
    if content_root != dir {
        let rd = std::fs::read_dir(&content_root).map_err(|e| DeckError::Io(content_root.display().to_string(), e))?;
        for e in rd.flatten() {
            let name = e.file_name();
            let sp = e.path();
            let dp = dir.join(&name);
            if !dp.exists() {
                let _ = std::fs::rename(&sp, &dp);
            }
        }
    }

    let mut htmls = Vec::new();
    collect_html_files(dir, dir, 0, &mut htmls);
    htmls.sort_by(|a, b| natural_cmp(a, b));
    if htmls.is_empty() {
        return Err(DeckError::Bad("Không tìm thấy file HTML nào trong gói.".into()));
    }
    let src_ref = src_hint.unwrap_or(dir);
    let src_name = src_ref.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();

    // Trường hợp A: chỉ có 1 file HTML (web export `index.html` + css/js/img hoặc single HTML bọc trong ZIP)
    if htmls.len() == 1 {
        let entry_rel = &htmls[0];
        let entry_abs = dir.join(entry_rel);
        let html = std::fs::read_to_string(&entry_abs).map_err(|e| DeckError::Io(entry_abs.display().to_string(), e))?;
        let entry_dir = Path::new(entry_rel).parent().and_then(|p| {
            let s = p.to_string_lossy().replace('\\', "/");
            (!s.is_empty()).then_some(format!("../{s}/"))
        }).unwrap_or_else(|| "../".into());
        let mut meta = import_html_str(&html, src_ref, Some(dir), dir, &entry_dir)?;
        if meta.detector == "single_html_page" {
            meta.detector = "zip_web_export".into();
            write_import_meta(dir, &meta)?;
        }
        return Ok(meta);
    }

    // Trường hợp B: nhiều file HTML (ví dụ `slide1.html..slide10.html`)
    let mut entries = Vec::new();
    let mut total_stripped = 0usize;
    let mut fonts_set = BTreeSet::new();
    let mut google_fonts = Vec::new();
    let mut size = (1920u32, 1080u32);
    for (idx, rel) in htmls.iter().enumerate() {
        let fp = dir.join(rel);
        let raw = std::fs::read_to_string(&fp).map_err(|e| DeckError::Io(fp.display().to_string(), e))?;
        if idx == 0 {
            size = detect_stage_size(&raw);
        }
        for f in extract_google_fonts(&raw) {
            if fonts_set.insert(f.to_ascii_lowercase()) {
                google_fonts.push(f);
            }
        }
        let (clean, st_n) = strip_hud_elements(&raw);
        total_stripped += st_n;
        if st_n > 0 {
            std::fs::write(&fp, clean.as_bytes()).map_err(|e| DeckError::Io(fp.display().to_string(), e))?;
        }
        let fallback_t = format!("Slide {}", idx + 1);
        let stitle = extract_title_from_html(&clean, &fallback_t);
        entries.push((rel.clone(), stitle));
    }
    let deck_title = src_ref.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Imported Deck".into());
    write_deck_json(dir, &deck_title, size, &entries, false)?;
    let meta = ImportMeta {
        version: 1,
        source_path: src_ref.display().to_string(),
        source_name: src_name,
        detector: "zip_multi_html".into(),
        slide_count: entries.len(),
        extracted_assets: 0,
        deduped_assets: 0,
        stripped_hud_nodes: total_stripped,
        fonts_status: if google_fonts.is_empty() { "none".into() } else { "pending".into() },
        google_fonts,
        needs_headless: false,
        headless_used: false,
    };
    write_import_meta(dir, &meta)?;
    Ok(meta)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_and_natural_sort_work() {
        let dec = decode_base64("SGVsbG8gV29ybGQ=").unwrap();
        assert_eq!(dec, b"Hello World");
        let mut names = vec!["slide10.html", "slide2.html", "slide1.html"];
        names.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(names, vec!["slide1.html", "slide2.html", "slide10.html"]);
    }

    #[test]
    fn detector_1a_bundle_sa_extracts_assets_and_strips_hud() {
        let tmp = std::env::temp_dir().join(format!("od-imp-1a-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let src = tmp.with_extension("html");
        let s1 = r#"<!doctype html><html><head><title>Trang 1</title></head><body><img src="@@A0@@"><div class="hud-controls"><button id="toggle-play">P</button></div><script>const p = document.getElementById('toggle-play'); if (p) p.addEventListener('click', ()=>{});</script></body></html>"#;
        let bundle = format!(
            r#"<!doctype html><html><body><div id="bar"></div><script>var S = {}; var A = ["data:image/png;base64,{}"];</script></body></html>"#,
            serde_json::to_string(&json!([{ "t": "Mở đầu", "h": s1 }])).unwrap(),
            "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII="
        );
        std::fs::write(&src, bundle).unwrap();
        let meta = import_html_file(&src, &tmp).unwrap();
        assert_eq!(meta.detector, "single_html_bundle_sa");
        assert_eq!(meta.slide_count, 1);
        assert_eq!(meta.extracted_assets, 1);
        assert!(meta.stripped_hud_nodes >= 1);
        assert!(tmp.join("assets/imported/a000.png").is_file());
        let sl = std::fs::read_to_string(tmp.join("slides/01.html")).unwrap();
        assert!(sl.contains("../assets/imported/a000.png"));
        assert!(!sl.contains("hud-controls"));
        assert!(sl.contains("data-od-hud-shim"));
        let _ = std::fs::remove_dir_all(&tmp);
        let _ = std::fs::remove_file(&src);
    }

    #[test]
    fn detector_2_multi_slide_dedups_base64_and_extracts_fonts() {
        let tmp = std::env::temp_dir().join(format!("od-imp-2-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let src = tmp.with_extension("html");
        let big_b64 = "A".repeat(1200);
        let img = format!("data:image/png;base64,{big_b64}");
        let html = format!(
            r#"<!doctype html><html><head><link href="https://fonts.googleapis.com/css2?family=Be+Vietnam+Pro:wght@400;700&display=swap" rel="stylesheet"><style>.stage{{width:1920px;height:1080px}}.slide{{display:none}}.slide.active{{display:block}}</style></head><body><main class="stage"><section class="slide" data-slide="1"><h1>Trụ cột 1</h1><img src="{img}"></section><section class="slide" data-slide="2"><h1>Trụ cột 2</h1><img src="{img}"></section></main><nav class="hud-bar"><button id="btnFull">F</button></nav><script>function rescaleStage(){{}} function showSlide(i){{}}</script></body></html>"#
        );
        std::fs::write(&src, html).unwrap();
        let meta = import_html_file(&src, &tmp).unwrap();
        assert_eq!(meta.detector, "single_html_multi_slide");
        assert_eq!(meta.slide_count, 2);
        assert_eq!(meta.extracted_assets, 1);
        assert_eq!(meta.deduped_assets, 1);
        assert_eq!(meta.google_fonts, vec!["Be Vietnam Pro"]);
        let s1 = std::fs::read_to_string(tmp.join("slides/01.html")).unwrap();
        assert!(s1.contains("compat.css"));
        assert!(s1.contains("theme.css"));
        assert!(!s1.contains("hud-bar"));
        let _ = std::fs::remove_dir_all(&tmp);
        let _ = std::fs::remove_file(&src);
    }

    #[test]
    fn detector_3_zip_nested_and_macos_junk() {
        let tmp = std::env::temp_dir().join(format!("od-imp-3-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let inner = tmp.join("my_deck");
        std::fs::create_dir_all(tmp.join("__MACOSX")).unwrap();
        std::fs::create_dir_all(&inner).unwrap();
        std::fs::write(inner.join("slide10.html"), "<html><body><h1>Slide Ten</h1></body></html>").unwrap();
        std::fs::write(inner.join("slide2.html"), "<html><body><h1>Slide Two</h1></body></html>").unwrap();
        let meta = normalize_extracted_dir(&tmp, None).unwrap();
        assert_eq!(meta.detector, "zip_multi_html");
        assert_eq!(meta.slide_count, 2);
        let deck_json = std::fs::read_to_string(tmp.join("deck.json")).unwrap();
        assert!(deck_json.find("slide2.html").unwrap() < deck_json.find("slide10.html").unwrap());
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn detects_spa_needs_headless() {
        let html = r#"<!doctype html><html><head><script src="https://cdn.tailwindcss.com"></script><script type="text/babel">ReactDOM.createRoot(document.getElementById('root')).render(<App/>);</script></head><body><div id="root"></div></body></html>"#;
        assert!(detect_needs_headless(html));
    }

    #[test]
    fn detector_2_document_scroll_figures_extracts_select_titles_woff2_and_doc_links() {
        let tmp = std::env::temp_dir().join(format!("od-imp-doc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let src_dir = tmp.join("src");
        let out_dir = tmp.join("out");
        std::fs::create_dir_all(&src_dir).unwrap();
        let pdf_path = src_dir.join("tai lieu.pdf");
        std::fs::write(&pdf_path, b"%PDF-1.4 sample").unwrap();
        let src = src_dir.join("doc_deck.html");
        let woff_b64 = "A".repeat(1200);
        let html = format!(
            r#"<!doctype html><html lang="vi"><head><style>
@font-face {{ font-family: 'Be Vietnam Pro'; src: url('data:font/woff2;base64,{woff_b64}') format('woff2'); }}
main {{ max-width: 1440px; margin: auto; }}
</style></head><body>
<header><div class="toolbar"><h1>29 Bài toán</h1><nav aria-label="Điều hướng tài liệu">
<button id="prev">←</button>
<select id="pages">
<option value="1">01 / 03 · Trang bìa ảnh</option>
<option value="2">02 / 03 · Phương án &amp; KPI</option>
<option value="3">03 / 03 · Bảng đối chiếu</option>
</select>
<button id="next">→</button>
</nav></div></header>
<main>
<figure id="trang-1"><img width="1920" height="1080" loading="lazy" src="data:image/png;base64,iVBORw0KGgo=" alt=""></figure>
<figure id="trang-2" class="case-slide"><div class="case-body"><div class="case-grid"><section class="case-panel"><h3>Mục A</h3><p>Nội dung A</p></section><section class="case-panel"><h3>Mục B</h3><p>Nội dung B</p></section></div></div><figcaption class="brief-source"><a href="tai%20lieu.pdf#page=2">Tài liệu thật</a> · <a href="thieu.pdf#page=4">File thiếu</a></figcaption></figure>
<figure id="trang-3" class="case-slide"><table><tr><td>01</td><td>Nội dung bảng</td></tr></table></figure>
</main>
<script>
const slides = Array.from(document.querySelectorAll('figure'));
function syncPage() {{}}
function updateScrollSpacing() {{}}
function goTo(n) {{ slides[n - 1].scrollIntoView(); }}
</script></body></html>"#
        );
        std::fs::write(&src, html).unwrap();
        let meta = import_html_file(&src, &out_dir).unwrap();
        assert_eq!(meta.detector, "single_html_document_slides");
        assert_eq!(meta.slide_count, 3);
        let deck_json = std::fs::read_to_string(out_dir.join("deck.json")).unwrap();
        assert!(deck_json.contains("\"size\": [\n    1440,\n    810\n  ]") || deck_json.contains("[1440, 810]"));
        assert!(deck_json.contains("Trang bìa ảnh"));
        assert!(deck_json.contains("Phương án & KPI"));
        assert!(deck_json.contains("Bảng đối chiếu"));
        assert!(out_dir.join("assets/imported/doc-fit.js").is_file());
        assert!(out_dir.join("assets/docs/tai lieu.pdf").is_file());
        let theme_css = std::fs::read_to_string(out_dir.join("assets/imported/theme.css")).unwrap();
        assert!(theme_css.contains(".woff2"));
        let s1 = std::fs::read_to_string(out_dir.join("slides/01.html")).unwrap();
        assert!(s1.contains("loading=\"eager\""));
        assert!(s1.contains("data-od-slide=\"1\""));
        assert!(s1.contains("doc-fit.js"));
        assert!(!s1.contains("<select"));
        let s2 = std::fs::read_to_string(out_dir.join("slides/02.html")).unwrap();
        assert!(s2.contains("../assets/docs/tai%20lieu.pdf#page=2"));
        assert!(s2.contains("od-missing-doc-link"));
        assert!(s2.contains("href=\"javascript:void(0)\""));
        assert!(!s2.contains("href=\"thieu.pdf"));
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
