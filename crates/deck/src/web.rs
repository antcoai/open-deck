//! Trang web (khổ `web-page`): mã mục, dùng chung cho xuất file, chia sẻ (thống kê theo mục) và trợ lý AI.
//! Mã mục chỉ gồm chữ thường không dấu, số và gạch ngang, tối đa 64 ký tự (máy chủ phòng nhận đúng dạng này).

use crate::Deck;
use regex::Regex;
use std::sync::LazyLock;

/// Độ dài tối đa của mã mục.
pub const MAX_ID: usize = 64;

/// Chuỗi → mã: bỏ dấu tiếng Việt, chữ thường, ký tự khác thành gạch ngang, tối đa 64 ký tự.
pub fn slug_id(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars().flat_map(fold) {
        if c.is_ascii_alphanumeric() { out.push(c.to_ascii_lowercase()) } else if !out.ends_with('-') { out.push('-') }
    }
    let out = out.trim_matches('-');
    out[..out.len().min(MAX_ID)].trim_end_matches('-').to_string()
}

/// Bỏ dấu một ký tự tiếng Việt (không cần bảng Unicode đầy đủ: chữ Latin có dấu thường gặp).
fn fold(c: char) -> Vec<char> {
    const MAP: [(&str, char); 14] = [
        ("àáảãạăằắẳẵặâầấẩẫậ", 'a'), ("ÀÁẢÃẠĂẰẮẲẴẶÂẦẤẨẪẬ", 'a'), ("èéẻẽẹêềếểễệ", 'e'), ("ÈÉẺẼẸÊỀẾỂỄỆ", 'e'),
        ("ìíỉĩị", 'i'), ("ÌÍỈĨỊ", 'i'), ("òóỏõọôồốổỗộơờớởỡợ", 'o'), ("ÒÓỎÕỌÔỒỐỔỖỘƠỜỚỞỠỢ", 'o'),
        ("ùúủũụưừứửữự", 'u'), ("ÙÚỦŨỤƯỪỨỬỮỰ", 'u'), ("ỳýỷỹỵ", 'y'), ("ỲÝỶỸỴ", 'y'), ("đ", 'd'), ("Đ", 'd'),
    ];
    MAP.iter().find(|(s, _)| s.contains(c)).map(|(_, r)| vec![*r]).unwrap_or_else(|| vec![c])
}

/// Mã của một mục: `data-id` trên `<body>` (chuẩn hoá về dạng mã), thiếu thì lấy tên file bỏ số đầu
/// (`slides/02-gioi-thieu.html` → `gioi-thieu`, `09.html` → `muc-09`).
pub fn section_id(file: &str, html: &str) -> String {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)<body\b[^>]*\bdata-id\s*=\s*["']([^"']{1,200})["']"#).unwrap());
    if let Some(id) = RE.captures(html).map(|c| slug_id(&c[1])).filter(|s| !s.is_empty()) { return id }
    let stem = file.rsplit('/').next().unwrap_or(file);
    let stem = stem.rsplit_once('.').map(|(a, _)| a).unwrap_or(stem);
    let id = slug_id(stem.trim_start_matches(|c: char| c.is_ascii_digit()));
    if id.is_empty() { slug_id(&format!("muc-{stem}")) } else { id }
}

/// (mã, file, tiêu đề) của mọi mục theo thứ tự; mã trùng thì thêm `-2`, `-3`…
pub fn sections(deck: &Deck) -> Vec<(String, String, String)> {
    let mut out: Vec<(String, String, String)> = Vec::new();
    for s in &deck.slides {
        let html = std::fs::read_to_string(deck.root.join(&s.file)).unwrap_or_default();
        let base = section_id(&s.file, &html);
        let mut id = base.clone();
        let mut k = 1;
        while out.iter().any(|(x, _, _)| *x == id) {
            k += 1;
            let tail = format!("-{k}");
            id = format!("{}{tail}", &base[..base.len().min(MAX_ID - tail.len())]);
        }
        out.push((id, s.file.clone(), if s.title.is_empty() { deck.title.clone() } else { s.title.clone() }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ma_muc() {
        assert_eq!(section_id("slides/02-gioi-thieu.html", "<body class=\"web\">"), "gioi-thieu");
        assert_eq!(section_id("slides/02-giới-thiệu.html", ""), "gioi-thieu");
        assert_eq!(section_id("x.html", "<body class='web' data-id='GioiThieu'>"), "gioithieu");
        assert_eq!(section_id("x.html", "<body data-id=\"gioi_thieu\">"), "gioi-thieu");
        assert_eq!(section_id("slides/09.html", ""), "muc-09");
        assert_eq!(slug_id("Liên hệ — Đặt bàn"), "lien-he-dat-ban");
        let long = section_id(&format!("slides/01-{}.html", "a".repeat(100)), "");
        assert!(long.len() <= MAX_ID && long.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'));
    }

    #[test]
    fn ma_trung_them_so() {
        let d = std::env::temp_dir().join(format!("od-web-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("slides")).unwrap();
        std::fs::write(d.join("deck.json"), r#"{"title":"T","size":[1440,900],"format":"web-page","slides":[{"file":"slides/a.html","title":"A"},{"file":"slides/b.html","title":""}]}"#).unwrap();
        std::fs::write(d.join("slides/a.html"), "<body data-id=\"x\">").unwrap();
        std::fs::write(d.join("slides/b.html"), "<body data-id=\"x\">").unwrap();
        let dk = crate::load(&d).unwrap();
        let s = sections(&dk);
        assert_eq!(s.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["x", "x-2"]);
        assert_eq!(s[1].2, "Slide 2");
        let _ = std::fs::remove_dir_all(&d);
    }
}
