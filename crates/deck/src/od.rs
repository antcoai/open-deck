//! Bộ API cho slide tương tác (`assets/od.js`, `window.od`): slide nói chuyện với sân khấu qua postMessage.
//! Giao thức đầy đủ: docs/superpowers/specs/2026-12-15-slide-tuong-tac-design.md.
//! File nằm trong chính bộ slide nên chạy được ở mọi nơi slide hiện ra (app, điện thoại, file xuất).
//! Slide dùng `od.js` mà bộ chưa có, hoặc có bản cũ hơn, thì chép bản của app vào.

use crate::{resolve, Deck};
use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;

pub const JS: &str = include_str!("od.js");
/// Đường dẫn trong gói.
pub const PATH: &str = "assets/od.js";

static USES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<script[^>]*\bsrc\s*=\s*["']?[^"'\s>]*\bod\.js\b"#).unwrap());
static REV: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/\*! od\.js r(\d+) \*/").unwrap());

/// Số bản sửa ghi ở dòng đầu (`/*! od.js rN */`); không có thì 0.
pub fn revision(js: &str) -> u32 {
    REV.captures(js).and_then(|c| c[1].parse().ok()).unwrap_or(0)
}

/// HTML có nhúng od.js không.
pub fn uses(html: &str) -> bool {
    USES.is_match(html)
}

/// Ghi od.js vào bộ nếu chưa có hoặc bản trong bộ cũ hơn. Trả về true nếu đã ghi.
pub fn update(root: &Path) -> std::io::Result<bool> {
    let p = root.join(PATH);
    if let Ok(old) = std::fs::read_to_string(&p) {
        if revision(&old) >= revision(JS) { return Ok(false) }
    }
    std::fs::create_dir_all(p.parent().unwrap())?;
    std::fs::write(&p, JS)?;
    Ok(true)
}

/// Sau khi ghi một slide: slide nhúng od.js thì bảo đảm bộ có bản mới.
pub fn ensure_for(root: &Path, html: &str) -> std::io::Result<bool> {
    if uses(html) { update(root) } else { Ok(false) }
}

/// Lúc mở bộ: có od.js thì nâng cấp; chưa có mà slide nào nhúng thì chép vào.
pub fn ensure_deck(d: &Deck) -> std::io::Result<bool> {
    if d.root.join(PATH).is_file() { return update(&d.root) }
    let used = d.slides.iter().any(|s| resolve(&d.root, &s.file).and_then(|p| std::fs::read_to_string(p).ok()).is_some_and(|h| uses(&h)));
    if used { update(&d.root) } else { Ok(false) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_script() {
        assert!(uses(r#"<script src="../assets/od.js"></script>"#));
        assert!(uses(r#"<script defer src='/assets/od.js?v=2'></script>"#));
        assert!(!uses(r#"<script src="../assets/deck.js"></script>"#));
        assert!(!uses("od.js nằm trong chữ"));
    }

    #[test]
    fn revision_of_bundled() {
        assert!(revision(JS) >= 1);
        assert_eq!(revision("/* khác */"), 0);
    }

    #[test]
    fn update_writes_only_when_newer() {
        let d = std::env::temp_dir().join(format!("od-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        assert!(update(&d).unwrap());
        assert!(!update(&d).unwrap());
        std::fs::write(d.join(PATH), "/*! od.js r0 */ cũ").unwrap();
        assert!(update(&d).unwrap());
        assert_eq!(std::fs::read_to_string(d.join(PATH)).unwrap(), JS);
        std::fs::write(d.join(PATH), "/*! od.js r999 */ mới hơn").unwrap();
        assert!(!update(&d).unwrap());
        let _ = std::fs::remove_dir_all(&d);
    }
}
