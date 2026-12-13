//! Đọc trang web công khai trong Chrome ẩn: đo phần tử (cho clone bố cục), rút nội dung (cho slide từ trang web),
//! chụp từng màn 1920×1080 (để so và lấy màu). Tải tài nguyên chỉ từ Internet công khai.

use capture::{Capturer, PublicGuard};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

pub const JS: &str = include_str!("web.js");
/// Cửa sổ trình duyệt (px CSS): bố cục máy tính thường gặp.
pub const VIEW_W: u32 = 1440;
pub const VIEW_H: u32 = 900;
/// Một màn slide (1080 px khung 1920) tính theo px CSS của trang.
pub const SCREEN_CSS: f64 = 1080.0 * VIEW_W as f64 / 1920.0;

/// Một phần tử đã đo (toạ độ khung 1920 rộng, tính từ đầu trang).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct El {
    pub t: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub html: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub font: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub size: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub weight: Option<f64>,
    #[serde(default)] pub italic: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub ls: Option<String>,
    #[serde(default)] pub upper: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub align: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub lh: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub lines: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub deco: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub tw: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub alt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub fit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub pos: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub svg: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub fill: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub grad: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub radius: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub border: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub shadow: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub opacity: Option<f64>,
    /// lớp vẽ: các z-index số của tổ tiên tạo lớp, từ ngoài vào trong (rỗng = lớp thường)
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub z: Vec<f64>,
    /// phần bị khung cha cắt (trên, phải, dưới, trái; đơn vị khung 1920)
    #[serde(default, skip_serializing_if = "Option::is_none")] pub clip: Option<[f64; 4]>,
    /// số thứ tự canvas/video cần chụp riêng (t = "snap"), đổi thành ảnh trong `read`
    #[serde(default, skip_serializing_if = "Option::is_none")] pub snap: Option<u32>,
    /// file tài nguyên đã tải (tên trong thư mục tạm), điền sau khi tải
    #[serde(default, skip_serializing_if = "Option::is_none")] pub file: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Layout {
    pub k: f64,
    pub width: f64,
    pub height: f64,
    pub bg: String,
    pub els: Vec<El>,
    pub title: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WebImage {
    pub url: String,
    pub w: u32,
    pub h: u32,
    pub alt: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Content {
    pub title: String,
    pub description: String,
    pub site: String,
    pub lang: String,
    /// nội dung chính dạng markdown; ảnh ghi là ![alt](img:N), N đếm từ 1 trong `images`
    pub md: String,
    pub images: Vec<WebImage>,
}

/// Trang đã đọc.
pub struct WebPage {
    pub url: String,
    pub layout: Layout,
    pub content: Content,
    /// ảnh PNG 1920×1080 của từng màn, từ đầu trang
    pub screens: Vec<Vec<u8>>,
}

/// Font dùng trên trang, xếp theo lượng chữ; `heading` = font của chữ to nhất.
#[derive(Debug, Clone, Serialize)]
pub struct FontUse {
    pub family: String,
    pub google: String,
    pub chars: usize,
    pub max_size: f64,
}

pub fn fonts_used(l: &Layout) -> (Vec<FontUse>, Option<String>) {
    let mut m: HashMap<String, (usize, f64)> = HashMap::new();
    for e in l.els.iter().filter(|e| e.t == "text") {
        let fam = crate::fonts::norm(e.font.as_deref().unwrap_or("").split(',').next().unwrap_or(""));
        let x = m.entry(fam).or_default();
        x.0 += e.text.as_deref().map(|t| t.chars().count()).unwrap_or(0);
        x.1 = x.1.max(e.size.unwrap_or(0.0));
    }
    let mut v: Vec<FontUse> = m.into_iter().map(|(f, (c, s))| FontUse { google: crate::fonts::google_name(&f), family: f, chars: c, max_size: s }).collect();
    v.sort_by(|a, b| b.chars.cmp(&a.chars));
    let heading = v.iter().max_by(|a, b| a.max_size.partial_cmp(&b.max_size).unwrap()).map(|f| f.google.clone());
    (v, heading)
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Mở `url`, cuộn hết trang (ảnh tải chậm), đo và chụp tối đa `max_screens` màn.
pub async fn read(cap: &Capturer, url: &str, max_screens: usize) -> Result<WebPage, String> {
    let url = normalize_url(url)?;
    let tab = cap.open_web(&url, VIEW_W, VIEW_H, 2000, PublicGuard::new()).await.map_err(err)?;
    let r = async {
        tab.eval(JS).await.map_err(err)?;
        tab.eval("window.__odScroll()").await.map_err(err)?;
        let layout: Layout = serde_json::from_value(tab.eval("window.__odCollect()").await.map_err(err)?).map_err(err)?;
        let content: Content = serde_json::from_value(tab.eval("window.__odContent()").await.map_err(err)?).map_err(err)?;
        let mut layout = layout;
        snap_media(&tab, &mut layout).await;
        let n = ((layout.height / SCREEN_CSS).ceil() as usize).clamp(1, max_screens.max(1));
        let mut screens = Vec::new();
        for i in 0..n {
            let y = i as f64 * SCREEN_CSS;
            let h = SCREEN_CSS.min((layout.height - y).max(1.0));
            let png = tab.shot(0.0, y, VIEW_W as f64, h, 1920.0 / VIEW_W as f64).await.map_err(err)?;
            screens.push(pad_screen(&png));
        }
        Ok::<_, String>(WebPage { url: url.clone(), layout, content, screens })
    }
    .await;
    tab.close().await;
    r
}

/// Chụp riêng từng canvas/video (ẩn mọi thứ khác, nền trong suốt) thành ảnh PNG data: URL. Hỏng thì bỏ khối đó.
async fn snap_media(tab: &capture::WebTab, l: &mut Layout) {
    use base64::Engine;
    if !l.els.iter().any(|e| e.t == "snap") { return }
    let k = if l.k > 0.0 { l.k } else { 1920.0 / VIEW_W as f64 };
    let _ = tab.transparent(true).await;
    for e in l.els.iter_mut().filter(|e| e.t == "snap") {
        let Some(n) = e.snap else { continue };
        let css = format!(
            "(()=>{{let s=document.getElementById('od-snap')||document.head.appendChild(Object.assign(document.createElement('style'),{{id:'od-snap'}}));\
             s.textContent='*{{visibility:hidden!important}}html,body{{background:transparent!important}}[data-od-snap=\"{n}\"]{{visibility:visible!important}}';return 1}})()"
        );
        if tab.eval(&css).await.is_err() { continue }
        tokio::time::sleep(std::time::Duration::from_millis(120)).await;
        if let Ok(png) = tab.shot(e.x / k, e.y / k, e.w / k, e.h / k, k).await {
            e.url = Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(&png)));
            e.t = "img".into();
            e.fit = Some("fill".into());
        }
    }
    let _ = tab.eval("(()=>{const s=document.getElementById('od-snap');if(s)s.remove();return 1})()").await;
    let _ = tab.transparent(false).await;
    l.els.retain(|e| e.t != "snap");
}

/// Màn cuối ngắn hơn 1080: đệm nền trắng cho đủ khung (để so với slide).
fn pad_screen(png: &[u8]) -> Vec<u8> {
    let Ok(im) = crate::img::load(png) else { return png.to_vec() };
    if im.height() >= 1080 { return png.to_vec() }
    let mut c = image::RgbImage::from_pixel(1920, 1080, image::Rgb([255, 255, 255]));
    image::imageops::replace(&mut c, &im, 0, 0);
    crate::img::png(&c)
}

/// Thêm https:// nếu thiếu, chỉ nhận http/https.
pub fn normalize_url(s: &str) -> Result<String, String> {
    let s = s.trim();
    let s = if s.contains("://") { s.to_string() } else { format!("https://{s}") };
    let u = url::Url::parse(&s).map_err(|_| format!("Link không hợp lệ: {s}"))?;
    if u.scheme() != "http" && u.scheme() != "https" { return Err("Chỉ nhận link http hoặc https.".into()) }
    if u.host_str().is_none_or(|h| h.is_empty()) { return Err(format!("Link không hợp lệ: {s}")) }
    Ok(u.to_string())
}

/// Tải một tài nguyên (ảnh) từ Internet công khai hoặc data: URL. Trả (bytes, đuôi file).
pub async fn fetch_asset(cli: &reqwest::Client, guard: &PublicGuard, u: &str) -> Option<(Vec<u8>, &'static str)> {
    let (bytes, ct) = if let Some(d) = u.strip_prefix("data:") {
        let (head, body) = d.split_once(',')?;
        let b = if head.ends_with(";base64") {
            use base64::Engine;
            base64::engine::general_purpose::STANDARD.decode(body.trim()).ok()?
        } else {
            percent_decode(body)
        };
        (b, head.split(';').next().unwrap_or("").to_string())
    } else {
        if !guard.allowed(u).await { return None }
        let r = cli.get(u).send().await.ok()?;
        // chuyển hướng cũng phải ra Internet công khai
        if !guard.allowed(r.url().as_str()).await || !r.status().is_success() { return None }
        let ct = r.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        if r.content_length().is_some_and(|n| n > 15 << 20) { return None }
        let b = r.bytes().await.ok()?;
        if b.len() > 15 << 20 { return None }
        (b.to_vec(), ct)
    };
    let ext = match ct.split(';').next().unwrap_or("").trim() {
        "image/png" => ".png",
        "image/jpeg" | "image/jpg" => ".jpg",
        "image/webp" => ".webp",
        "image/gif" => ".gif",
        "image/svg+xml" => ".svg",
        "image/avif" => ".avif",
        _ => sniff(&bytes)?,
    };
    Some((bytes, ext))
}

fn sniff(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(&[0x89, b'P', b'N', b'G']) { Some(".png") }
    else if b.starts_with(&[0xFF, 0xD8]) { Some(".jpg") }
    else if b.len() > 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WEBP" { Some(".webp") }
    else if b.starts_with(b"GIF8") { Some(".gif") }
    else if b.len() > 12 && &b[4..12] == b"ftypavif" { Some(".avif") }
    else {
        let head = String::from_utf8_lossy(&b[..b.len().min(400)]).to_lowercase();
        if head.contains("<svg") { Some(".svg") } else { None }
    }
}

fn percent_decode(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) { out.push(v); i += 3; continue }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

/// SVG lấy từ trang: bỏ script, thuộc tính on*, liên kết javascript: (ảnh <img> không chạy script, nhưng vẫn dọn cho sạch).
pub fn clean_svg(s: &str) -> String {
    let re_script = regex::Regex::new(r"(?is)<script[\s\S]*?</script>|<foreignObject[\s\S]*?</foreignObject>").unwrap();
    let re_on = regex::Regex::new(r#"(?i)\son[a-z]+\s*=\s*("[^"]*"|'[^']*'|[^\s>]+)"#).unwrap();
    let re_js = regex::Regex::new(r#"(?i)(href\s*=\s*["'])\s*javascript:[^"']*"#).unwrap();
    let s = re_script.replace_all(s, "");
    let s = re_on.replace_all(&s, "");
    re_js.replace_all(&s, "$1#").into_owned()
}

pub fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(capture::UA)
        .timeout(std::time::Duration::from_secs(25))
        .redirect(reqwest::redirect::Policy::limited(5))
        .build()
        .expect("reqwest client")
}

/// Bỏ trường nặng trước khi đưa cho AI.
pub fn layout_brief(l: &Layout) -> Value {
    let (fonts, heading) = fonts_used(l);
    serde_json::json!({ "pageHeight": (l.height * l.k).round(), "background": l.bg, "fonts": fonts, "headingFont": heading, "elements": l.els.len() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls() {
        assert_eq!(normalize_url("example.com/a").unwrap(), "https://example.com/a");
        assert!(normalize_url("file:///etc/passwd").is_err());
        assert!(normalize_url("javascript:alert(1)").is_err());
    }

    #[test]
    fn svg_cleaned() {
        let s = clean_svg(r#"<svg onload="x()"><script>alert(1)</script><a href="javascript:y()"><path d="M0"/></a></svg>"#);
        assert!(!s.contains("script") && !s.contains("onload") && !s.contains("javascript"), "{s}");
    }

    #[test]
    fn data_url_decode() {
        assert_eq!(percent_decode("%3Csvg%3E"), b"<svg>");
        assert_eq!(sniff(b"<?xml version='1.0'?><svg>"), Some(".svg"));
    }

    #[test]
    fn heading_font() {
        let l = Layout {
            els: vec![
                El { t: "text".into(), font: Some("\"Poppins\", sans-serif".into()), size: Some(96.0), text: Some("Big".into()), ..Default::default() },
                El { t: "text".into(), font: Some("Arial".into()), size: Some(20.0), text: Some("body text that is long".into()), ..Default::default() },
            ],
            ..Default::default()
        };
        let (f, h) = fonts_used(&l);
        assert_eq!(f[0].google, "Arimo");
        assert_eq!(h.as_deref(), Some("Poppins"));
    }
}
