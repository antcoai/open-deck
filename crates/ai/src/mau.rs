//! 20 slide mẫu dựng sẵn (chuan/mau) theo design system của khuôn chuẩn: danh sách, ảnh xem trước,
//! chuẩn bị HTML để chèn vào một bộ slide bất kỳ, và tạo "Bộ slide mẫu" chứa cả 20 slide làm ví dụ.

use serde::Deserialize;
use std::path::{Path, PathBuf};

include!(concat!(env!("OUT_DIR"), "/mau.rs"));

/// Dấu nhận ra deck.css của khuôn chuẩn (đã có đủ class mà slide mẫu dùng).
pub(crate) const MARK: &str = "DESIGN SYSTEM dùng chung cho mọi slide";

#[derive(Debug, Clone, Deserialize)]
pub struct Mau {
    pub id: String,
    pub title: String,
    pub group: String,
    pub notes: String,
    /// tên file trong chuan/mau, vd "06-ba-the.html"
    pub file: String,
}

fn get(rel: &str) -> Option<&'static [u8]> {
    MAU.iter().find(|(p, _)| *p == rel).map(|(_, b)| *b)
}

/// Danh sách mẫu theo thứ tự.
pub fn list() -> Vec<Mau> {
    get("mau.json").and_then(|b| serde_json::from_slice(b).ok()).unwrap_or_default()
}

pub fn find(id: &str) -> Option<Mau> {
    list().into_iter().find(|m| m.id == id)
}

/// HTML gốc của mẫu (đường dẫn tài nguyên `../assets/`).
pub fn html(m: &Mau) -> String {
    get(&m.file).map(|b| String::from_utf8_lossy(b).into_owned()).unwrap_or_default()
}

/// Ảnh xem trước JPEG 640×360.
pub fn thumb(m: &Mau) -> Option<&'static [u8]> {
    get(&format!("anh/{}", m.file.trim_end_matches(".html").to_string() + ".jpg"))
}

fn template(rel: &str) -> Option<&'static [u8]> {
    crate::prompt::TEMPLATE.iter().find(|(p, _)| *p == rel).map(|(_, b)| *b)
}

/// Ghi tài nguyên của khuôn (deck.css, deck.js, fonts) vào `dir` nếu file chưa có.
fn install_assets(dir: &Path) -> std::io::Result<()> {
    for (rel, bytes) in crate::prompt::TEMPLATE {
        let Some(r) = rel.strip_prefix("assets/") else { continue };
        if r == "config.js" || r.starts_with("fonts/ns-") { continue }
        let p = dir.join(r);
        if p.exists() { continue }
        std::fs::create_dir_all(p.parent().unwrap())?;
        std::fs::write(p, bytes)?;
    }
    Ok(())
}

/// Chuẩn bị slide mẫu để chèn vào bộ slide ở `root`, cạnh slide `near` (đường dẫn tương đối của slide
/// đang chọn). Trả về (đường dẫn tương đối của file mới, HTML đã sửa đường dẫn tài nguyên).
pub fn prepare(root: &Path, near: &str, m: &Mau) -> std::io::Result<(String, String)> {
    prepare_html(root, near, &format!("mau-{}", m.id), &html(m))
}

/// Như `prepare` cho một slide HTML bất kỳ viết theo khuôn chuẩn (slide mẫu, tài nguyên trong kho):
/// tài nguyên ở `../assets/`. Bộ dùng deck.css của khuôn chuẩn → trỏ thẳng vào assets/ của bộ; bộ khác
/// → chép bộ tài nguyên của khuôn vào assets/mau/ (không đụng file sẵn có) để slide vẫn hiện đúng.
/// od.js và thư viện khối (assets/od.js, assets/lib/) luôn trỏ vào assets/ của bộ: trình sửa tự chép khi ghi.
pub fn prepare_html(root: &Path, near: &str, stem: &str, raw: &str) -> std::io::Result<(String, String)> {
    let dir = Path::new(near).parent().map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default();
    let depth = dir.split('/').filter(|s| !s.is_empty()).count();
    let up = "../".repeat(depth);
    let ours = std::fs::read_to_string(root.join("assets/deck.css")).is_ok_and(|c| c.contains(MARK));
    let mut html = raw.to_string();
    let cfg = r#"<script src="../assets/config.js"></script>"#;
    html = if root.join("assets/config.js").exists() { html.replace(cfg, &format!(r#"<script src="{up}assets/config.js"></script>"#)) } else { html.replace(cfg, "") };
    // giữ chỗ cho od.js / thư viện, rồi đổi phần còn lại
    const KEEP: &str = "\u{1}od-assets/";
    html = html.replace("../assets/od.js", &format!("{KEEP}od.js")).replace("../assets/lib/", &format!("{KEEP}lib/"));
    let uses_theme = html.contains("../assets/");
    let assets = if ours || !uses_theme { format!("{up}assets/") } else {
        install_assets(&root.join("assets/mau"))?;
        format!("{up}assets/mau/")
    };
    html = html.replace("../assets/", &assets).replace(KEEP, &format!("{up}assets/"));
    let stem: String = stem.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c.to_ascii_lowercase() } else { '-' }).collect();
    let pre = if dir.is_empty() { String::new() } else { format!("{dir}/") };
    let mut rel = format!("{pre}{stem}.html");
    let mut k = 1;
    while root.join(&rel).exists() {
        k += 1;
        rel = format!("{pre}{stem}-{k}.html");
    }
    Ok((rel, html))
}

fn js(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_default()
}

/// Tạo "Bộ slide mẫu" (cả 20 slide, có ghi chú) trong `parent`; trả về thư mục bộ mới.
pub fn new_deck(parent: &Path) -> std::io::Result<PathBuf> {
    let mut dir = parent.join("bo-slide-mau");
    let mut k = 1;
    while dir.exists() {
        k += 1;
        dir = parent.join(format!("bo-slide-mau-{k}"));
    }
    install_assets(&dir.join("assets"))?;
    if let Some(b) = template("index.html") { std::fs::write(dir.join("index.html"), b)?; }
    std::fs::create_dir_all(dir.join("slides"))?;
    let all = list();
    let mut slides = Vec::new();
    for m in &all {
        std::fs::write(dir.join("slides").join(&m.file), html(m))?;
        slides.push(format!("  {{ file: {}, title: {},\n    notes: {} }}", js(&m.file), js(&m.title), js(&m.notes)));
    }
    let cfg = format!(
        "/* Bộ slide mẫu của OpenDeck: 20 bố cục dựng sẵn. Sửa chữ, đổi màu hoặc chép slide sang bộ khác. */\nwindow.DECK = {{\n  title:    \"Bộ slide mẫu\",\n  subtitle: \"20 bố cục dựng sẵn\",\n  org:      \"[Tên đơn vị trình bày]\",\n  date:     \"Tháng 01/2027\",\n  place:    \"[Địa điểm]\",\n  contact:  \"[Họ tên] · [Số điện thoại] · [Email]\"\n}};\n\nwindow.SLIDES = [\n{}\n];\n",
        slides.join(",\n")
    );
    std::fs::write(dir.join("assets/config.js"), cfg)?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn du_20_mau_co_anh() {
        let l = list();
        assert_eq!(l.len(), 20);
        for m in &l {
            assert!(html(m).contains("<section class=\"stage"), "{}", m.file);
            assert!(thumb(m).is_some_and(|b| b.len() > 1000), "thiếu ảnh {}", m.file);
            assert!(!m.notes.is_empty());
        }
    }

    #[test]
    fn chen_vao_bo_khuon_chuan_va_bo_khac() {
        let t = std::env::temp_dir().join(format!("mau-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        // bộ dùng khuôn chuẩn
        crate::prompt::copy_template(&t.join("a")).unwrap();
        let m = find("ba-the").unwrap();
        let (rel, h) = prepare(&t.join("a"), "slides/03-ba-y-chinh.html", &m).unwrap();
        assert_eq!(rel, "slides/mau-ba-the.html");
        assert!(h.contains(r#"href="../assets/deck.css""#) && h.contains("../assets/config.js"));
        std::fs::write(t.join("a").join(&rel), &h).unwrap();
        assert_eq!(prepare(&t.join("a"), "slides/03-ba-y-chinh.html", &m).unwrap().0, "slides/mau-ba-the-2.html");
        // bộ tự làm, slide ở gốc, deck.css khác
        std::fs::create_dir_all(t.join("b/assets")).unwrap();
        std::fs::write(t.join("b/assets/deck.css"), "body{}").unwrap();
        let (rel, h) = prepare(&t.join("b"), "1.html", &m).unwrap();
        assert_eq!(rel, "mau-ba-the.html");
        assert!(h.contains(r#"href="assets/mau/deck.css""#) && !h.contains("config.js"), "{h}");
        assert!(t.join("b/assets/mau/deck.css").exists() && t.join("b/assets/mau/fonts/fonts.css").exists());
        assert_eq!(std::fs::read_to_string(t.join("b/assets/deck.css")).unwrap(), "body{}");
        // slide tương tác (kho): od.js, thư viện luôn ở assets/ của bộ
        let raw = r#"<link rel="stylesheet" href="../assets/deck.css"><script src="../assets/od.js"></script><img src="../assets/lib/x/a.js">"#;
        let (rel, h) = prepare_html(&t.join("b"), "1.html", "kho-parabol", raw).unwrap();
        assert_eq!(rel, "kho-parabol.html");
        assert!(h.contains(r#"href="assets/mau/deck.css""#) && h.contains(r#"src="assets/od.js""#) && h.contains(r#"src="assets/lib/x/a.js""#), "{h}");
        let (_, h) = prepare_html(&t.join("a"), "slides/1.html", "k", raw).unwrap();
        assert!(h.contains(r#"href="../assets/deck.css""#) && h.contains(r#"src="../assets/od.js""#), "{h}");
        // bộ slide mẫu mở được, đủ 20 slide
        let d = new_deck(&t).unwrap();
        let deck = deck::load(&d).unwrap();
        assert_eq!(deck.slides.len(), 20);
        assert_eq!(deck.slides[0].title, "Bìa chữ lớn");
        let _ = std::fs::remove_dir_all(&t);
    }
}
