//! Phần tử đã đo trên trang web → slide HTML sửa được (toạ độ tuyệt đối trong khung 1920×1080, dùng deck.css).
//! Chuyển từ dung_html.py (skill thiet-ke-slide). Mỗi màn 1080 px của trang thành một slide.

use crate::web::{El, Layout};
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

pub struct Opts {
    /// số màn tối đa
    pub screens: usize,
    /// thêm hiệu ứng xuất hiện theo thứ tự đọc
    pub anim: bool,
    pub source: String,
}

pub struct Built {
    pub title: String,
    pub html: String,
    pub notes: String,
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Giá trị CSS lấy từ trang: bỏ ký tự có thể thoát khỏi thuộc tính style, bỏ url()/expression.
pub fn css_val(s: &str) -> String {
    let s: String = s.chars().filter(|c| !matches!(c, '"' | '<' | '>' | ';' | '{' | '}' | '\\')).collect();
    if s.to_lowercase().contains("url(") || s.to_lowercase().contains("expression") { String::new() } else { s }
}

static SPAN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^<span style="([^"<>]*)">"#).unwrap());
static ENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^&(amp|lt|gt|quot|#\d{1,6}|#x[0-9a-fA-F]{1,5});").unwrap());

/// Chữ có định dạng lấy từ trang: chỉ giữ chữ, <br>, <span style="…"> (style đã lọc). Mọi thứ khác bị thoát.
pub fn sanitize_inline(s: &str) -> String {
    let mut out = String::new();
    let mut open = 0usize;
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        if rest.starts_with("<br>") { out += "<br>"; i += 4; continue }
        if let Some(m) = SPAN.captures(rest) {
            let style: Vec<String> = m[1].split(';').filter_map(|d| {
                let (k, v) = d.split_once(':')?;
                let k = k.trim().to_lowercase();
                matches!(k.as_str(), "font-weight" | "font-style" | "font-size" | "color" | "background" | "text-decoration").then(|| format!("{k}:{}", css_val(v.trim())))
            }).collect();
            out += &format!("<span style=\"{}\">", style.join(";"));
            open += 1;
            i += m[0].len();
            continue;
        }
        if rest.starts_with("</span>") && open > 0 { out += "</span>"; open -= 1; i += 7; continue }
        if let Some(m) = ENT.find(rest) { out += m.as_str(); i += m.end(); continue }
        let c = rest.chars().next().unwrap();
        match c { '<' => out += "&lt;", '>' => out += "&gt;", '&' => out += "&amp;", '"' => out += "&quot;", _ => out.push(c) }
        i += c.len_utf8();
    }
    for _ in 0..open { out += "</span>" }
    out
}

/// So hai chuỗi z-index (từ lớp ngoài vào trong), thiếu = 0.
fn zcmp(a: &[f64], b: &[f64]) -> std::cmp::Ordering {
    for i in 0..a.len().max(b.len()) {
        let o = a.get(i).copied().unwrap_or(0.0).total_cmp(&b.get(i).copied().unwrap_or(0.0));
        if o.is_ne() { return o }
    }
    std::cmp::Ordering::Equal
}

fn same_color(a: &str, b: &str) -> bool {
    a.replace(' ', "") == b.replace(' ', "")
}

fn bx(e: &El, y0: f64) -> String {
    format!("left:{}px;top:{}px;width:{}px;height:{}px", e.x.round(), (e.y - y0).round(), e.w.round().max(1.0), e.h.round().max(1.0))
}

/// Dựng slide. `fonts`: chuỗi font-family gốc → chuỗi font-family Google sẽ dùng.
pub fn slides(l: &Layout, fonts: &HashMap<String, String>, o: &Opts) -> Vec<Built> {
    let page_h = l.height * l.k;
    let n = ((page_h / 1080.0).ceil() as usize).clamp(1, o.screens.max(1));
    let bg = css_val(&l.bg);
    let mut out = Vec::new();
    for i in 0..n {
        let y0 = i as f64 * 1080.0;
        let y1 = y0 + 1080.0;
        let mut body = Vec::new();
        let mut d = 0;
        let mut title: Option<(f64, String)> = None;
        // vẽ theo lớp z-index (giữ thứ tự trong trang khi cùng lớp): thanh đầu trang cố định không bị khối sau đè
        let mut order: Vec<&El> = l.els.iter().collect();
        order.sort_by(|a, b| zcmp(&a.z, &b.z));
        for e in order {
            if e.y + e.h <= y0 || e.y >= y1 || e.x >= 1920.0 || e.x + e.w <= 0.0 { continue }
            // chữ thuộc màn chứa dòng đầu của nó
            if e.t == "text" && e.y < y0 - 6.0 { continue }
            let mut op = e.opacity.map(|v| format!(";opacity:{v}")).unwrap_or_default();
            // khung cha có overflow:hidden cắt bớt phần tử
            if let Some([t, r, b, l]) = e.clip { op += &format!(";clip-path:inset({}px {}px {}px {}px)", t.round(), r.round(), b.round(), l.round()) }
            match e.t.as_str() {
                "shape" => {
                    let fill = e.fill.as_deref().map(css_val).unwrap_or_default();
                    // khối trùng màu nền, phủ gần hết bề ngang, không viền/bóng/bo: bỏ cho gọn
                    if e.grad.is_none() && e.border.is_none() && e.shadow.is_none() && same_color(&fill, &bg) && e.w > 1700.0 { continue }
                    let mut st = bx(e, y0);
                    if !fill.is_empty() { st += &format!(";background:{fill}") }
                    if let Some(g) = &e.grad { let g = css_val(g); if !g.is_empty() { st += &format!(";background:{g}") } }
                    if let Some(b) = &e.border { st += &format!(";border:{};box-sizing:border-box", css_val(b)) }
                    if let Some(r) = &e.radius { st += &format!(";border-radius:{}", css_val(r)) }
                    if let Some(s) = &e.shadow { st += &format!(";box-shadow:{}", css_val(s)) }
                    body.push(format!("  <div class=\"k\" style=\"{st}{op}\"></div>"));
                }
                "img" | "svg" => {
                    let Some(f) = &e.file else { continue };
                    let fit = match e.fit.as_deref() { Some("contain") => "contain", Some("fill") => "fill", Some("none") => "none", _ => "cover" };
                    let mut st = format!("{};object-fit:{fit}", bx(e, y0));
                    if let Some(p) = &e.pos { st += &format!(";object-position:{}", css_val(p)) }
                    if let Some(r) = &e.radius { st += &format!(";border-radius:{}", css_val(r)) }
                    let an = if o.anim && e.t == "img" && e.w * e.h > 40000.0 { d += 1; format!(" data-a=\"fade\"") } else { String::new() };
                    let dd = if an.is_empty() { String::new() } else { format!(";--d:{}", d.min(12)) };
                    body.push(format!("  <img class=\"k\" src=\"{}\" alt=\"{}\"{an} style=\"{st}{dd}{op};max-width:none\">", esc(f), esc(e.alt.as_deref().unwrap_or(""))));
                }
                "text" => {
                    let Some(h) = &e.html else { continue };
                    let size = e.size.unwrap_or(24.0);
                    let fam = e.font.as_deref().and_then(|f| fonts.get(f)).cloned().unwrap_or_else(|| "var(--font)".into());
                    let one = e.lines.unwrap_or(1) <= 1;
                    let mut st = format!(
                        "left:{}px;top:{}px;width:{}px;font-family:{};font-size:{}px;font-weight:{};color:{};text-align:{}",
                        e.x.round(), (e.y - y0).round(), e.w.round().max(1.0), fam, (size * 10.0).round() / 10.0,
                        e.weight.unwrap_or(400.0), css_val(e.color.as_deref().unwrap_or("inherit")), css_val(e.align.as_deref().unwrap_or("left")).replace("start", "left").replace("end", "right"),
                    );
                    st += &match e.lh { Some(v) if v > 0.0 => format!(";line-height:{v}px"), _ => ";line-height:1.25".into() };
                    if e.italic { st += ";font-style:italic" }
                    if e.upper == Some(true) { st += ";text-transform:uppercase" }
                    if let Some(ls) = &e.ls { st += &format!(";letter-spacing:{}", css_val(ls)) }
                    if let Some(dc) = &e.deco { st += &format!(";text-decoration:{}", css_val(dc)) }
                    st += if one { ";white-space:nowrap" } else { ";overflow-wrap:break-word" };
                    let an = if o.anim { d += 1; format!(" data-a=\"up\"") } else { String::new() };
                    let dd = if an.is_empty() { String::new() } else { format!(";--d:{}", d.min(12)) };
                    body.push(format!("  <div class=\"k t\"{an} style=\"{st}{dd}{op}\">{}</div>", sanitize_inline(h)));
                    let t = e.text.clone().unwrap_or_default().replace('\n', " ");
                    if !t.trim().is_empty() && title.as_ref().is_none_or(|(s, _)| size > *s) { title = Some((size, t)) }
                }
                _ => {}
            }
        }
        let title = title.map(|(_, t)| t.chars().take(60).collect::<String>()).unwrap_or_else(|| format!("Màn {}", i + 1));
        let notes = format!("Clone từ {} (màn {}). Ảnh và chữ lấy từ trang gốc: thay bằng nội dung của bạn trước khi phát hành.", o.source, i + 1);
        let html = format!(
            "<!doctype html>\n<html lang=\"vi\">\n<head>\n<meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n<title>{t}</title>\n<link rel=\"stylesheet\" href=\"../assets/deck.css\">\n<script src=\"../assets/config.js\"></script><script src=\"../assets/deck.js\"></script>\n<style>\n.stage{{background:{bg}}}\n.k{{position:absolute;margin:0}}\n.t p{{margin:0}}\n</style>\n</head>\n<body>\n<div id=\"fit\"><section class=\"stage\" data-nofoot>\n{body}\n  <aside class=\"notes\">{n}</aside>\n</section></div>\n</body>\n</html>\n",
            t = esc(&title), body = body.join("\n"), n = esc(&notes),
        );
        out.push(Built { title, html, notes });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes() {
        assert_eq!(sanitize_inline("a <b>x</b> &amp; <br>"), "a &lt;b&gt;x&lt;/b&gt; &amp; <br>");
        assert_eq!(sanitize_inline("<span style=\"color:red;position:fixed\">x</span>"), "<span style=\"color:red\">x</span>");
        assert_eq!(sanitize_inline("<span style=\"color:url(x)\">x"), "<span style=\"color:\">x</span>");
        assert_eq!(sanitize_inline("<script>alert(1)</script>"), "&lt;script&gt;alert(1)&lt;/script&gt;");
        assert_eq!(css_val("red\"><script>"), "redscript");
    }

    #[test]
    fn ve_theo_lop_z() {
        // thanh menu (z=10) đứng trước khối nội dung trắng trong trang nhưng phải vẽ đè lên nó
        let l = Layout {
            k: 1.0, width: 1920.0, height: 1080.0, bg: "rgb(240, 240, 240)".into(),
            els: vec![
                El { t: "text".into(), x: 100.0, y: 20.0, w: 300.0, h: 30.0, html: Some("Menu".into()), text: Some("Menu".into()), z: vec![10.0], ..Default::default() },
                El { t: "shape".into(), x: 0.0, y: 0.0, w: 1500.0, h: 1000.0, fill: Some("rgb(255, 255, 255)".into()), ..Default::default() },
            ],
            title: "T".into(),
        };
        let h = &slides(&l, &HashMap::new(), &Opts { screens: 1, anim: false, source: "x".into() })[0].html;
        assert!(h.find("rgb(255, 255, 255)").unwrap() < h.find("nowrap\">Menu<").unwrap(), "{h}");
        let mut l2 = l.clone();
        l2.els[1].clip = Some([0.0, 100.0, 50.0, 0.0]);
        assert!(slides(&l2, &HashMap::new(), &Opts { screens: 1, anim: false, source: "x".into() })[0].html.contains("clip-path:inset(0px 100px 50px 0px)"));
        use std::cmp::Ordering::*;
        assert_eq!(zcmp(&[], &[0.0, -1.0]), Greater);
        assert_eq!(zcmp(&[0.0, 1.0], &[0.0]), Greater);
        assert_eq!(zcmp(&[2.0], &[1.0, 50.0]), Greater);
        assert_eq!(zcmp(&[], &[0.0]), Equal);
    }

    #[test]
    fn splits_screens() {
        let t = |y: f64, s: &str, size: f64| El { t: "text".into(), x: 100.0, y, w: 800.0, h: 60.0, html: Some(s.into()), text: Some(s.into()), size: Some(size), font: Some("Arial".into()), lines: Some(1), ..Default::default() };
        let l = Layout {
            k: 1920.0 / 1440.0, width: 1440.0, height: 1500.0, bg: "rgb(255, 255, 255)".into(),
            els: vec![
                El { t: "shape".into(), x: 0.0, y: 0.0, w: 1920.0, h: 2000.0, fill: Some("rgb(255, 255, 255)".into()), ..Default::default() },
                El { t: "shape".into(), x: 0.0, y: 900.0, w: 1920.0, h: 400.0, fill: Some("rgb(10, 20, 30)".into()), ..Default::default() },
                t(100.0, "Tiêu đề lớn", 80.0),
                t(300.0, "Đoạn nhỏ", 20.0),
                t(1200.0, "Màn hai", 40.0),
                El { t: "img".into(), x: 1000.0, y: 200.0, w: 600.0, h: 400.0, file: Some("../assets/web/a.png".into()), ..Default::default() },
            ],
            title: "T".into(),
        };
        let mut f = HashMap::new();
        f.insert("Arial".to_string(), "'Arimo','Be Vietnam Pro',sans-serif".to_string());
        let b = slides(&l, &f, &Opts { screens: 6, anim: true, source: "https://x.vn".into() });
        assert_eq!(b.len(), 2);
        assert_eq!(b[0].title, "Tiêu đề lớn");
        assert!(!b[0].html.contains("height:2000px"), "khối nền trùng màu phải bị bỏ");
        assert!(b[0].html.contains("rgb(10, 20, 30)") && b[1].html.contains("rgb(10, 20, 30)"), "khối vắt qua hai màn có ở cả hai");
        assert!(b[1].html.contains("top:-180px"));
        assert!(b[1].html.contains("Màn hai") && !b[1].html.contains("Đoạn nhỏ"));
        assert!(b[0].html.contains("'Arimo'") && b[0].html.contains("data-a=\"up\""));
        assert!(b[0].html.contains("src=\"../assets/web/a.png\""));
    }
}
