//! Lời dặn hệ thống cho AI, chuẩn slide, và tạo bộ slide mới từ khuôn (chuyển từ src/ai/prompt.js).
//! Khuôn chuan/template được nhúng vào thư viện lúc biên dịch (build.rs).

use crate::util::slug;
use std::path::{Path, PathBuf};

include!(concat!(env!("OUT_DIR"), "/template.rs"));

/// Lời dặn hệ thống, y nguyên bản JS.
pub const SYSTEM: &str = include_str!("system_prompt.txt");
const REFERENCE: &str = include_str!("../chuan/reference.md");

fn slide(f: &str) -> String {
    let rel = format!("slides/{f}");
    TEMPLATE.iter().find(|(p, _)| *p == rel).map(|(_, b)| String::from_utf8_lossy(b).into_owned()).unwrap_or_default()
}

/// Chuẩn slide HTML: tài liệu + mã nguồn các slide mẫu (công cụ get_standard).
pub fn standard() -> String {
    [
        REFERENCE.to_string(),
        format!("# Slide mẫu: nội dung 3 thẻ\n{}", slide("03-ba-y-chinh.html")),
        format!("# Slide mẫu: số liệu + tiến độ\n{}", slide("04-so-lieu.html")),
        format!("# Slide mẫu: bìa\n{}", slide("01-bia.html")),
        format!("# Slide mẫu: cảm ơn\n{}", slide("05-cam-on.html")),
        mau_list(),
    ]
    .join("\n\n")
}

/// Danh sách 20 slide mẫu dựng sẵn (lấy mã nguồn: get_standard với mau = id).
fn mau_list() -> String {
    let rows: Vec<String> = crate::mau::list().iter().map(|m| format!("- `{}` ({}): {}", m.id, m.group, m.title)).collect();
    format!("# Slide mẫu dựng sẵn (gọi get_standard với mau = id để lấy mã nguồn, chép bố cục rồi thay nội dung)\n{}", rows.join("\n"))
}

/// Chép khuôn ra thư mục `dst`.
pub fn copy_template(dst: &Path) -> std::io::Result<()> {
    for (rel, bytes) in TEMPLATE {
        let p = dst.join(rel);
        std::fs::create_dir_all(p.parent().unwrap())?;
        std::fs::write(p, bytes)?;
    }
    Ok(())
}

/// Thư mục bộ slide mới (tên không trùng) trong `parent`, đã chép khuôn chuẩn 5 slide.
pub fn new_deck_dir(parent: &Path, name: &str) -> std::io::Result<PathBuf> {
    new_deck_dir_in(parent, name, deck::format::default())
}

/// Như `new_deck_dir` nhưng theo khổ `f`: ghi khổ vào config.js (DECK.size, DECK.format);
/// khổ không phải trình chiếu thì thay 5 slide mẫu bằng các trang khởi đầu của khổ đó.
pub fn new_deck_dir_in(parent: &Path, name: &str, f: &deck::format::Format) -> std::io::Result<PathBuf> {
    let dir = new_dir(parent, name)?;
    // phông có chân Noto Serif (~1 MB) chỉ giữ cho văn bản, giấy khen
    if !matches!(f.layout, deck::format::Layout::Document | deck::format::Layout::Certificate) {
        for e in std::fs::read_dir(dir.join("assets/fonts"))?.flatten() {
            if e.file_name().to_string_lossy().starts_with("ns-") {
                std::fs::remove_file(e.path())?;
            }
        }
    }
    let cfg_path = dir.join("assets/config.js");
    let cfg = std::fs::read_to_string(&cfg_path)?.replace("\r\n", "\n");
    if f.id == deck::format::default().id {
        return Ok(dir);
    }
    let cfg = cfg.replacen("window.DECK = {\n", &format!("window.DECK = {{\n  size:     [{}, {}],\n  format:   {},\n", f.w, f.h, serde_json::to_string(f.id).unwrap_or_default()), 1);
    let pages = crate::khuon::pages(f);
    let cfg = if pages.is_empty() {
        cfg
    } else {
        std::fs::remove_dir_all(dir.join("slides"))?;
        std::fs::create_dir_all(dir.join("slides"))?;
        let mut list = Vec::new();
        for p in &pages {
            std::fs::write(dir.join("slides").join(&p.file), &p.html)?;
            list.push(format!("  {{ file: {}, title: {} }}", serde_json::to_string(&p.file).unwrap_or_default(), serde_json::to_string(p.title).unwrap_or_default()));
        }
        let at = cfg.find("window.SLIDES").unwrap_or(cfg.len());
        format!("{}window.SLIDES = [\n{}\n];\n", &cfg[..at], list.join(",\n"))
    };
    std::fs::write(&cfg_path, cfg)?;
    if f.is_web() { std::fs::write(dir.join("assets/web.css"), crate::khuon::WEB_CSS)? }
    Ok(dir)
}

fn new_dir(parent: &Path, name: &str) -> std::io::Result<PathBuf> {
    let base = Some(slug(name)).filter(|s| !s.is_empty()).unwrap_or_else(|| "bo-slide".into());
    let mut dir = parent.join(&base);
    let mut k = 1;
    while dir.exists() {
        k += 1;
        dir = parent.join(format!("{base}-{k}"));
    }
    copy_template(&dir)?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn khuon_va_chuan() {
        assert!(SYSTEM.starts_with("Bạn là trợ lý làm slide ngay trong app HTML Presenter."));
        assert!(SYSTEM.contains("bắt chước đúng cấu trúc slide sẵn có của bộ đó."));
        assert!(SYSTEM.trim_end().ends_with("giữ cảm giác của mẫu (bo góc, mật độ, cách dùng màu nhấn)."));
        let s = standard();
        assert!(s.contains("# Slide mẫu: bìa\n<!") || s.contains("# Slide mẫu: bìa\n"));
        assert!(TEMPLATE.iter().any(|(p, _)| *p == "assets/fonts/bvp-1.woff2"));
        let d = tempfile::tempdir().unwrap();
        let a = new_deck_dir(d.path(), "Bộ thử").unwrap();
        let b = new_deck_dir(d.path(), "Bộ thử").unwrap();
        let c = new_deck_dir(d.path(), "!!!").unwrap();
        // khổ dọc: config.js có size + format, trang khởi đầu thay slide mẫu
        let s = new_deck_dir_in(d.path(), "Poster", deck::format::find("poster-a3").unwrap()).unwrap();
        let dk = deck::load(&s).unwrap();
        assert_eq!(dk.size, (1754, 2480));
        assert_eq!(dk.format().unwrap().id, "poster-a3");
        assert_eq!(dk.slides.len(), 1);
        assert!(!dk.is_slides());
        let b3 = new_deck_dir_in(d.path(), "Gấp", deck::format::find("brochure-3").unwrap()).unwrap();
        assert_eq!(deck::load(&b3).unwrap().format().unwrap().id, "brochure-3");
        let v = crate::deckops::load_view(&b3).unwrap();
        assert_eq!((v.size, v.format.as_deref()), ((1754, 1240), Some("brochure-3")));
        // trình chiếu vẫn là khuôn 5 slide, không ghi khổ
        let s169 = new_deck_dir_in(d.path(), "Trình chiếu", deck::format::default()).unwrap();
        assert_eq!(deck::load(&s169).unwrap().slides.len(), 5);
        assert!(!s169.join("assets/fonts/ns-1.woff2").exists());
        let gk = new_deck_dir_in(d.path(), "Giấy khen", deck::format::find("certificate").unwrap()).unwrap();
        assert!(gk.join("assets/fonts/ns-1.woff2").exists());
        // trang web: 5 mục + assets/web.css
        let w = new_deck_dir_in(d.path(), "Trang", deck::format::find("web-page").unwrap()).unwrap();
        let dw = deck::load(&w).unwrap();
        assert!(dw.is_web() && dw.slides.len() == 5 && w.join("assets/web.css").is_file());
        assert_eq!(a, d.path().join("bo-thu"));
        assert_eq!(b, d.path().join("bo-thu-2"));
        assert_eq!(c, d.path().join("bo-slide"));
        assert!(a.join("assets/config.js").is_file() && a.join("slides/05-cam-on.html").is_file());
    }
}
