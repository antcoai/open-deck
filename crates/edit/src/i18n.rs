//! Đa ngôn ngữ slide không phá huỷ file gốc (`i18n/<lang>.json`).
//! Tái sử dụng trực tiếp địa chỉ `(slide.file, block_id)` (`t1`/`t2`/`b*`/`n0`/`n1`) và bộ vá byte-exact
//! của [`crate::spell`] — giữ nguyên 100% HTML, CSS, SVG và bình luận gốc khi đổi ngôn ngữ hiển thị.

use crate::spell::{apply_text_patches_with, extract_slide_text_with, ExtractOpts, SlideText, TextPatch};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Danh sách ngôn ngữ gợi ý phổ biến.
pub const PRESET_LANGS: &[(&str, &str)] = &[
    ("en", "English"),
    ("vi", "Tiếng Việt"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("zh", "中文"),
    ("fr", "Français"),
    ("de", "Deutsch"),
    ("es", "Español"),
    ("pt", "Português"),
    ("ru", "Русский"),
    ("id", "Bahasa Indonesia"),
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlideTranslation {
    /// Hash HTML gốc lúc tạo/cập nhật bản dịch để phát hiện slide đã sửa ngoài.
    pub hash: String,
    /// Ánh xạ `block_id` (`t1`, `t2`, `b1`..., `n0`, `n1`...) → nội dung đã dịch.
    pub blocks: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeckTranslation {
    pub lang: String,
    pub label: String,
    pub updated_ms: i64,
    /// Key là đường dẫn tương đối của slide (vd `"slides/01.html"`).
    pub slides: BTreeMap<String, SlideTranslation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LangSummary {
    pub lang: String,
    pub label: String,
    pub slide_count: usize,
    pub block_count: usize,
}

/// Chuẩn hoá mã ngôn ngữ an toàn (chống path traversal, chỉ giữ `[a-z0-9-]`).
pub fn sanitize_lang_code(raw: &str) -> Option<String> {
    let clean: String = raw
        .trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .take(16)
        .collect();
    let trimmed = clean.trim_matches('-').to_string();
    (!trimmed.is_empty()).then_some(trimmed)
}

pub fn label_for_lang(code: &str) -> String {
    PRESET_LANGS
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, l)| (*l).to_string())
        .unwrap_or_else(|| code.to_ascii_uppercase())
}

pub fn lang_dir(deck_root: &Path) -> PathBuf {
    deck_root.join("i18n")
}

pub fn lang_path(deck_root: &Path, lang: &str) -> Option<PathBuf> {
    let code = sanitize_lang_code(lang)?;
    Some(lang_dir(deck_root).join(format!("{code}.json")))
}

/// Liệt kê tất cả gói ngôn ngữ `i18n/<lang>.json` đang có trong bộ slide.
pub fn list_langs(deck_root: &Path) -> Vec<LangSummary> {
    let dir = lang_dir(deck_root);
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut out = Vec::new();
    for entry in rd.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(raw) = std::fs::read_to_string(&p) else { continue };
        let Ok(tr) = serde_json::from_str::<DeckTranslation>(&raw) else { continue };
        let block_count = tr.slides.values().map(|s| s.blocks.len()).sum();
        out.push(LangSummary {
            lang: tr.lang,
            label: tr.label,
            slide_count: tr.slides.len(),
            block_count,
        });
    }
    out.sort_by(|a, b| a.lang.cmp(&b.lang));
    out
}

pub fn load_lang(deck_root: &Path, lang: &str) -> Option<DeckTranslation> {
    let p = lang_path(deck_root, lang)?;
    let raw = std::fs::read_to_string(p).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn save_lang(deck_root: &Path, tr: &DeckTranslation) -> Result<PathBuf, String> {
    let p = lang_path(deck_root, &tr.lang).ok_or("Mã ngôn ngữ không hợp lệ.")?;
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Không tạo được thư mục i18n: {e}"))?;
    }
    let tmp = p.with_extension("json.tmp");
    let body = serde_json::to_vec_pretty(tr).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, body).map_err(|e| format!("Không ghi được file dịch: {e}"))?;
    std::fs::rename(&tmp, &p).map_err(|e| format!("Không lưu được file dịch: {e}"))?;
    Ok(p)
}

pub fn delete_lang(deck_root: &Path, lang: &str) -> Result<(), String> {
    let p = lang_path(deck_root, lang).ok_or("Mã ngôn ngữ không hợp lệ.")?;
    if p.is_file() {
        std::fs::remove_file(&p).map_err(|e| format!("Không xoá được gói ngôn ngữ: {e}"))?;
    }
    Ok(())
}

/// Tạo khung bản dịch rỗng/chép chữ gốc (0 token) để người dùng tự dịch hoặc gửi AI dịch hàng loạt.
pub fn build_template(slides: &[SlideText], lang: &str, label: Option<&str>, now_ms: i64) -> Result<DeckTranslation, String> {
    let code = sanitize_lang_code(lang).ok_or("Mã ngôn ngữ không hợp lệ.")?;
    let mut map = BTreeMap::new();
    for s in slides {
        let mut blocks = BTreeMap::new();
        for b in &s.blocks {
            if !b.text.trim().is_empty() {
                blocks.insert(b.id.clone(), b.text.clone());
            }
        }
        map.insert(s.file.clone(), SlideTranslation { hash: s.hash.clone(), blocks });
    }
    Ok(DeckTranslation {
        label: label
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| label_for_lang(&code)),
        lang: code,
        updated_ms: now_ms,
        slides: map,
    })
}

/// Áp bản dịch tạm lên HTML slide trong RAM (không sửa file gốc) với tuỳ chọn `ExtractOpts`.
/// Trả `(html_đã_dịch, số_khối_đã_vá, slide_gốc_đã_đổi_hash)`.
pub fn apply_translation_to_html_with(
    html: &str,
    rel_file: &str,
    meta_title: Option<&str>,
    slide_tr: &SlideTranslation,
    opts: ExtractOpts,
) -> (String, usize, bool) {
    let extracted = extract_slide_text_with(1, rel_file, html, meta_title, None, opts);
    let stale = extracted.hash != slide_tr.hash;
    let mut patches = Vec::new();
    for b in &extracted.blocks {
        if b.id == "t1" || b.id == "n0" {
            continue;
        }
        if let Some(target) = slide_tr.blocks.get(&b.id) {
            if !target.trim().is_empty() && target != &b.text {
                patches.push(TextPatch {
                    block_id: b.id.clone(),
                    find: b.text.clone(),
                    replace: target.clone(),
                });
            }
        }
    }
    if patches.is_empty() {
        return (html.to_string(), 0, stale);
    }
    let (out, applied, _) = apply_text_patches_with(html, meta_title, &patches, opts);
    (out, applied, stale)
}

/// Áp bản dịch tạm lên HTML slide trong RAM với cấu hình mặc định (bật quét chữ `<svg><text>`/`<tspan>`).
pub fn apply_translation_to_html(
    html: &str,
    rel_file: &str,
    meta_title: Option<&str>,
    slide_tr: &SlideTranslation,
) -> (String, usize, bool) {
    apply_translation_to_html_with(html, rel_file, meta_title, slide_tr, ExtractOpts::default())
}

const OVERFLOW_GUARD_CSS: &str = r##"<style id="od-i18n-guard-css">
.od-mq-line{display:block;width:100%;max-width:100%;overflow:hidden;box-sizing:border-box}
.od-mq-wrap{display:inline-block;max-width:100%;overflow:hidden;vertical-align:bottom;white-space:nowrap}
.od-mq-track{display:inline-block;white-space:nowrap;will-change:transform}
.od-mq-wrap:hover .od-mq-track{animation-play-state:paused !important}
body.final .od-mq-track{animation:none !important;transform:none !important}
body.final .od-mq-wrap{text-overflow:ellipsis}
</style>"##;

const OVERFLOW_GUARD_JS: &str = r##"<script id="od-i18n-guard-js">
(function(){
  if (window.__odI18nGuard) return;
  window.__odI18nGuard = true;
  var MIN_SCALE = 0.70, READ_SCALE = 0.85, SPEED_PX_S = 48.0, PAUSE_START = 0.6, PAUSE_END = 1.5;
  var dynStyle = null, seq = 0, timer = 0;

  function ensureDyn() {
    if (!dynStyle) {
      dynStyle = document.createElement('style');
      dynStyle.id = 'od-i18n-mq-kf';
      (document.head || document.documentElement).appendChild(dynStyle);
    }
    dynStyle.textContent = '';
    seq = 0;
  }

  function addAnim(track, dist) {
    var tScroll = Math.max(2.5, dist / SPEED_PX_S);
    var tTotal = PAUSE_START + tScroll + PAUSE_END;
    var p1 = (PAUSE_START / tTotal * 100).toFixed(2);
    var p2 = ((PAUSE_START + tScroll) / tTotal * 100).toFixed(2);
    var name = 'od-mq-k' + (++seq);
    dynStyle.textContent += '@keyframes ' + name + '{0%,' + p1 + '%{transform:translate3d(0,0,0)}' + p2 + '%,99.98%{transform:translate3d(-' + dist + 'px,0,0)}100%{transform:translate3d(0,0,0)}}';
    track.style.animation = name + ' ' + tTotal.toFixed(2) + 's linear infinite';
  }

  function unwrapOld() {
    document.querySelectorAll('.od-mq-wrap').forEach(function(w){
      var tr = w.querySelector('.od-mq-track');
      if (!tr) return;
      while (tr.firstChild) w.parentNode.insertBefore(tr.firstChild, w);
      w.remove();
    });
    document.querySelectorAll('[data-od-orig-fs]').forEach(function(el){
      el.style.fontSize = el.dataset.odOrigFsVal || '';
    });
  }

  function splitBrLines(el) {
    if (el.dataset.odLinesReady === '1') return;
    var hasBr = false;
    for (var i = 0; i < el.childNodes.length; i++) {
      var n = el.childNodes[i];
      if (n.nodeType === 1 && n.tagName === 'BR') { hasBr = true; break; }
    }
    var ws = getComputedStyle(el).whiteSpace || '';
    var hasPreNl = (ws === 'pre' || ws === 'pre-line' || ws === 'pre-wrap') && el.textContent && el.textContent.indexOf('\n') >= 0;
    if (!hasBr && !hasPreNl) return;
    var groups = [[]];
    if (hasBr) {
      Array.prototype.slice.call(el.childNodes).forEach(function(n){
        if (n.nodeType === 1 && n.tagName === 'BR') groups.push([]);
        else groups[groups.length - 1].push(n);
      });
    } else {
      el.textContent.split('\n').forEach(function(line, idx){
        if (idx > 0) groups.push([]);
        groups[groups.length - 1].push(document.createTextNode(line));
      });
    }
    el.innerHTML = '';
    groups.forEach(function(g){
      var sp = document.createElement('span');
      sp.className = 'od-mq-line';
      g.forEach(function(node){ sp.appendChild(node); });
      if (!sp.textContent && sp.children.length === 0) sp.appendChild(document.createTextNode('\u00a0'));
      el.appendChild(sp);
    });
    el.dataset.odLinesReady = '1';
  }

  function wrapMarquee(node, maxW) {
    if (node.querySelector('.od-mq-wrap')) return;
    var wrap = document.createElement('span');
    wrap.className = 'od-mq-wrap';
    wrap.style.width = '100%';
    var track = document.createElement('span');
    track.className = 'od-mq-track';
    while (node.firstChild) track.appendChild(node.firstChild);
    wrap.appendChild(track);
    node.appendChild(wrap);
    var avail = Math.min(wrap.clientWidth || maxW || 0, maxW || wrap.clientWidth || 0);
    var need = track.scrollWidth || 0;
    var dist = Math.ceil(need - avail + 24);
    if (avail > 8 && dist > 6) addAnim(track, dist);
  }

  function checkBlock(el) {
    var cs = getComputedStyle(el);
    if (cs.display === 'none' || cs.visibility === 'hidden') return;
    if (el.clientWidth < 12 || el.clientHeight < 8) return;
    if (!el.dataset.odOrigFs) {
      el.dataset.odOrigFs = String(parseFloat(cs.fontSize) || 16);
      el.dataset.odOrigFsVal = el.style.fontSize || '';
    }
    var orig = parseFloat(el.dataset.odOrigFs) || 16;
    // Khoá bề rộng thực trước khi đo nowrap để không làm bung cột flex/grid đẩy lệch ảnh bên cạnh
    var boxAvailW = el.clientWidth;
    var lines = el.querySelectorAll(':scope > .od-mq-line');
    if (lines.length > 0) {
      el.style.maxWidth = '100%';
      el.style.width = boxAvailW + 'px';
      el.style.overflow = 'hidden';
      var minRatio = 1;
      lines.forEach(function(ln){
        ln.style.whiteSpace = 'nowrap';
        ln.style.overflow = 'visible';
        ln.style.width = 'max-content';
        var needW = ln.scrollWidth;
        var r = (boxAvailW > 8 && needW > boxAvailW + 1) ? (boxAvailW / needW) : 1;
        if (r < minRatio) minRatio = r;
      });
      if (minRatio >= 0.99) {
        lines.forEach(function(ln){ ln.style.whiteSpace = ''; ln.style.overflow = ''; ln.style.width = ''; });
        el.style.width = '';
        el.style.overflow = '';
      } else if (minRatio >= MIN_SCALE) {
        el.style.fontSize = Math.max(orig * minRatio, orig * MIN_SCALE).toFixed(2) + 'px';
        lines.forEach(function(ln){ ln.style.overflow = 'hidden'; ln.style.width = '100%'; });
      } else {
        el.style.fontSize = Math.max(orig * READ_SCALE, orig * MIN_SCALE).toFixed(2) + 'px';
        lines.forEach(function(ln){
          var needAfter = ln.scrollWidth;
          ln.style.overflow = 'hidden';
          ln.style.width = '100%';
          if (needAfter > boxAvailW + 2) wrapMarquee(ln, boxAvailW);
          else ln.style.whiteSpace = '';
        });
      }
      return;
    }
    var hasClip = cs.overflowX === 'hidden' || cs.overflowY === 'hidden' || cs.overflow === 'hidden' || cs.whiteSpace === 'nowrap' || cs.textOverflow === 'ellipsis';
    var fixedH = hasClip || (cs.maxHeight && cs.maxHeight !== 'none');
    var overW = el.scrollWidth > el.clientWidth + 2;
    var overH = fixedH && el.scrollHeight > el.clientHeight + 2;
    if (!overW && !overH) return;
    var rw = overW ? (el.clientWidth / el.scrollWidth) : 1;
    var rh = overH ? Math.sqrt(el.clientHeight / el.scrollHeight) : 1;
    var ratio = Math.min(rw, rh);
    if (ratio >= MIN_SCALE) {
      el.style.fontSize = Math.max(orig * ratio, orig * MIN_SCALE).toFixed(2) + 'px';
    } else {
      el.style.fontSize = Math.max(orig * READ_SCALE, orig * MIN_SCALE).toFixed(2) + 'px';
      if (el.scrollWidth > boxAvailW + 2) {
        wrapMarquee(el, boxAvailW);
      } else if (el.scrollHeight > el.clientHeight + 2) {
        el.style.whiteSpace = 'nowrap';
        wrapMarquee(el, boxAvailW);
      }
    }
  }

  function checkSvgText() {
    document.querySelectorAll('svg text').forEach(function(t){
      var svg = t.ownerSVGElement;
      if (!svg || !t.getComputedTextLength) return;
      var vb = svg.viewBox && svg.viewBox.baseVal;
      var boxW = (vb && vb.width > 0) ? vb.width : (svg.clientWidth || 0);
      if (boxW <= 16) return;
      var x = parseFloat(t.getAttribute('x')) || 0;
      var anchor = t.getAttribute('text-anchor') || 'start';
      var avail = anchor === 'middle' ? Math.min(x, boxW - x) * 1.9 : anchor === 'end' ? x * 0.96 : (boxW - x) * 0.96;
      if (avail <= 16) return;
      var len = t.getComputedTextLength();
      if (len <= avail + 1) return;
      var ratio = avail / len;
      if (ratio >= MIN_SCALE) {
        t.setAttribute('textLength', Math.floor(avail).toString());
        t.setAttribute('lengthAdjust', 'spacingAndGlyphs');
      } else {
        t.setAttribute('textLength', Math.floor(len * READ_SCALE).toString());
        t.setAttribute('lengthAdjust', 'spacingAndGlyphs');
      }
    });
  }

  function run() {
    unwrapOld();
    ensureDyn();
    var cands = document.querySelectorAll('h1,h2,h3,h4,h5,h6,p,li,th,td,dt,dd,button,a,label,span,div');
    cands.forEach(function(el){
      if (el.classList && (el.classList.contains('od-mq-wrap') || el.classList.contains('od-mq-track') || el.classList.contains('od-mq-line'))) return;
      if (el.closest('svg,script,style,aside.notes')) return;
      if (el.children.length > 0) {
        var onlyInline = true;
        for (var i = 0; i < el.children.length; i++) {
          var tag = el.children[i].tagName;
          if (!/^(BR|B|STRONG|I|EM|U|S|SMALL|SPAN|A|SUP|SUB|MARK|CODE)$/.test(tag)) { onlyInline = false; break; }
        }
        if (!onlyInline) return;
      }
      if (!el.textContent || !el.textContent.trim()) return;
      splitBrLines(el);
      checkBlock(el);
    });
    checkSvgText();
  }

  function schedule() {
    clearTimeout(timer);
    timer = setTimeout(run, 120);
  }
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', function(){
      (document.fonts && document.fonts.ready ? document.fonts.ready : Promise.resolve()).then(run);
    });
  } else {
    (document.fonts && document.fonts.ready ? document.fonts.ready : Promise.resolve()).then(run);
  }
  window.addEventListener('resize', schedule);
})();
</script>"##;

/// Tiêm thuộc tính `data-od-lang` + `Overflow Guard & Marquee` theo từng hàng vào bản HTML đã dịch trong RAM.
/// - Không bao giờ ghi xuống file gốc.
/// - Giữ nguyên cấu trúc `<br>` / xuống dòng gốc; từng hàng bị tràn >30% chạy marquee trái→phải độc lập và dừng 1.5s cuối phải.
/// - Tự đứng yên sạch sẽ khi `body.final` (xuất PDF/PNG/thumbnail).
pub fn inject_overflow_guard(html: &str, lang: &str) -> String {
    if html.contains("od-i18n-guard-js") {
        return html.to_string();
    }
    let safe_lang = sanitize_lang_code(lang).unwrap_or_else(|| "tr".into());
    let mut out = html.to_string();
    // Gắn data-od-lang trên thẻ <html> nếu chưa có
    let lo = out.to_ascii_lowercase();
    if let Some(pos) = lo.find("<html") {
        let after = pos + 5;
        let next_ch = out.as_bytes().get(after).copied();
        if matches!(next_ch, Some(b' ' | b'>' | b'\t' | b'\r' | b'\n')) {
            if let Some(end_rel) = out[after..].find('>') {
                let tag_inner = &out[after..after + end_rel];
                if !tag_inner.to_ascii_lowercase().contains("data-od-lang") {
                    out.insert_str(after + end_rel, &format!(r#" data-od-lang="{safe_lang}""#));
                }
            }
        }
    }
    let payload = format!("\n{OVERFLOW_GUARD_CSS}\n{OVERFLOW_GUARD_JS}\n");
    let lo2 = out.to_ascii_lowercase();
    if let Some(pos) = lo2.rfind("</body>") {
        out.insert_str(pos, &payload);
    } else if let Some(pos) = lo2.rfind("</html>") {
        out.insert_str(pos, &payload);
    } else {
        out.push_str(&payload);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    struct TmpDir(PathBuf);
    impl TmpDir {
        fn new(tag: &str) -> Self {
            let p = std::env::temp_dir().join(format!("opendeck-i18n-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(&p).unwrap();
            Self(p)
        }
    }
    impl Drop for TmpDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn roundtrip_save_list_and_apply_without_touching_markup() {
        let dir = TmpDir::new("rt");
        let html = r##"<!doctype html><html><head><title>Báo cáo quý</title><style>.h{color:#fff}</style></head>
<body><section class="stage"><h1>Xin chào thế giới</h1><svg><text>SVG_KEEP</text></svg><p>Doanh thu tăng 20%</p></section>
<aside class="notes">Lời mở đầu ngắn gọn</aside></body></html>"##;
        let opts_no_svg = ExtractOpts { include_svg_text: false };
        let st = extract_slide_text_with(1, "slides/01.html", html, None, None, opts_no_svg);
        let mut tr = build_template(&[st.clone()], "en", Some("English"), 1_700_000_000_000).unwrap();
        let entry = tr.slides.get_mut("slides/01.html").unwrap();
        for b in &st.blocks {
            match b.text.as_str() {
                "Báo cáo quý" => { entry.blocks.insert(b.id.clone(), "Quarterly Report".into()); }
                "Xin chào thế giới" => { entry.blocks.insert(b.id.clone(), "Hello World".into()); }
                "Doanh thu tăng 20%" => { entry.blocks.insert(b.id.clone(), "Revenue up 20%".into()); }
                "Lời mở đầu ngắn gọn" => { entry.blocks.insert(b.id.clone(), "Brief opening note".into()); }
                _ => {}
            }
        }
        save_lang(&dir.0, &tr).unwrap();
        assert_eq!(list_langs(&dir.0).len(), 1);
        let loaded = load_lang(&dir.0, "../en").unwrap(); // sanitize chặn traversal -> "en"
        assert_eq!(loaded.lang, "en");

        let (translated, applied, stale) = apply_translation_to_html_with(html, "slides/01.html", None, &loaded.slides["slides/01.html"], opts_no_svg);
        assert!(!stale);
        assert_eq!(applied, 4);
        assert!(translated.contains("Hello World"));
        assert!(translated.contains("Revenue up 20%"));
        assert!(translated.contains("Quarterly Report"));
        assert!(translated.contains("Brief opening note"));
        assert!(translated.contains("<svg><text>SVG_KEEP</text></svg>"), "Không được chạm vào SVG khi tắt include_svg_text");
        assert!(translated.contains(".h{color:#fff}"), "Không được chạm vào CSS");

        // Khi bật include_svg_text (mặc định): dịch được cả chữ SVG (s1) mà không xô lệch b*
        let st_svg = extract_slide_text_with(1, "slides/01.html", html, None, None, ExtractOpts::default());
        let mut tr_svg = build_template(&[st_svg.clone()], "en", Some("English"), 1_700_000_000_000).unwrap();
        tr_svg.slides.get_mut("slides/01.html").unwrap().blocks.insert("s1".into(), "SVG_TRANSLATED".into());
        let (tr_out, applied_svg, _) = apply_translation_to_html(html, "slides/01.html", None, &tr_svg.slides["slides/01.html"]);
        assert_eq!(applied_svg, 1);
        assert!(tr_out.contains("<svg><text>SVG_TRANSLATED</text></svg>"));

        // Phát hiện slide gốc đổi hash
        let changed = html.replace("Doanh thu tăng 20%", "Doanh thu tăng 30%");
        let (_, _, stale_after) = apply_translation_to_html_with(&changed, "slides/01.html", None, &loaded.slides["slides/01.html"], opts_no_svg);
        assert!(stale_after);

        delete_lang(&dir.0, "en").unwrap();
        assert!(list_langs(&dir.0).is_empty());
    }

    #[test]
    fn overflow_guard_and_br_line_preservation() {
        let html = r#"<!doctype html><html lang="vi"><head><title>T</title></head><body><h1>Dòng một<br>Dòng hai</h1></body></html>"#;
        let st = extract_slide_text_with(1, "slides/01.html", html, None, None, ExtractOpts::default());
        let mut tr = build_template(&[st.clone()], "en", Some("English"), 1).unwrap();
        let entry = tr.slides.get_mut("slides/01.html").unwrap();
        for b in &st.blocks {
            if b.text == "Dòng một" { entry.blocks.insert(b.id.clone(), "Line one first".into()); }
            if b.text == "Dòng hai" { entry.blocks.insert(b.id.clone(), "Line two very very long text".into()); }
        }
        let (patched, applied, _) = apply_translation_to_html(html, "slides/01.html", None, entry);
        assert_eq!(applied, 2);
        assert!(patched.contains("Line one first<br>Line two very very long text"), "Phải giữ nguyên thẻ <br>");
        let guarded = inject_overflow_guard(&patched, "en");
        assert!(guarded.contains(r#"data-od-lang="en""#));
        assert!(guarded.contains("body.final .od-mq-track"));
        assert!(guarded.contains("od-mq-line"));
        assert!(guarded.contains("PAUSE_END = 1.5"));
        // Gọi lại không tiêm trùng
        assert_eq!(inject_overflow_guard(&guarded, "en"), guarded);
    }
}
