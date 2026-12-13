//! Gói hiệu ứng thêm cho bộ slide kiểu deck.css: kiểu xuất hiện mask, grow, growx, flip, tilt, stamp, split, slidein;
//! .seq (con tự xếp lượt); chuyển động lặp m-float, m-shine, m-orbit, m-marquee, m-grain, m-underline.
//! Bộ cũ chưa có gói: khi một slide dùng kiểu mới thì nối gói vào cuối deck.css (một lần, có đánh dấu).

use regex::Regex;
use std::sync::LazyLock;

pub const CSS: &str = include_str!("fx.css");
pub const BEGIN: &str = "/* chuyen-dong:bat-dau */";
pub const END: &str = "/* chuyen-dong:het */";

/// Kiểu xuất hiện có trong gói (ngoài các kiểu sẵn có của deck.css).
pub const ANIMS: [&str; 8] = ["mask", "grow", "growx", "flip", "tilt", "stamp", "split", "slidein"];
/// Chuyển động lặp có trong gói.
pub const LOOPS: [&str; 6] = ["m-float", "m-shine", "m-orbit", "m-marquee", "m-grain", "m-underline"];

static USES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"data-a\s*=\s*["']?(mask|grow|growx|flip|tilt|stamp|split|slidein)\b|class\s*=\s*["'][^"']*\b(m-float|m-shine|m-orbit|m-marquee|m-grain|m-underline|seq)\b"#).unwrap()
});

/// HTML có dùng hiệu ứng của gói không.
pub fn uses(html: &str) -> bool {
    USES.is_match(html)
}

/// deck.css đã có gói chưa; chưa thì trả bản deck.css có thêm gói.
pub fn with_pack(css: &str) -> Option<String> {
    if css.contains(BEGIN) { return None }
    Some(format!("{}\n{BEGIN}\n{}\n{END}\n", css.trim_end(), CSS.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_and_appends_once() {
        assert!(uses(r#"<h2 data-a="mask">x</h2>"#));
        assert!(uses(r#"<div class="card m-float">x</div>"#));
        assert!(uses(r#"<ul class="ticks seq">"#));
        assert!(!uses(r#"<h2 data-a="up">x</h2><div class="sequence">"#));
        let css = with_pack(":root{}").unwrap();
        assert!(css.contains("[data-a=mask]") && css.contains(END));
        assert!(with_pack(&css).is_none());
    }
}
