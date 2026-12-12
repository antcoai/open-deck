//! Áp phong cách lấy từ mẫu (màu nền/chữ/nhấn, font tiêu đề/thân) cho cả bộ slide:
//! một khối CSS có đánh dấu ở cuối deck.css, chạy lại thì thay khối cũ, không chồng.

use crate::img::{contrast, lum, parse_hex};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const BEGIN: &str = "/* phong-cach:bat-dau */";
pub const END: &str = "/* phong-cach:het */";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Style {
    /// nền slide (#rrggbb)
    pub bg: String,
    /// chữ chính
    pub ink: String,
    /// màu nhấn chính
    pub accent: String,
    /// màu nhấn phụ (không có thì dùng màu nhấn chính)
    #[serde(default)]
    pub accent2: Option<String>,
    /// nền slide tối (bìa, chuyển phần); không có thì tự chọn
    #[serde(default)]
    pub dark: Option<String>,
    /// font tiêu đề (chuỗi font-family đầy đủ)
    #[serde(default)]
    pub heading: Option<String>,
    /// font thân
    #[serde(default)]
    pub body: Option<String>,
    /// bo góc thẻ (px)
    #[serde(default)]
    pub radius: Option<u32>,
}

fn is_hex(s: &str) -> bool {
    Regex::new(r"^#[0-9a-fA-F]{6}$").unwrap().is_match(s)
}

fn font_ok(s: &str) -> bool {
    !s.is_empty() && s.len() < 300 && !s.contains(['{', '}', ';', '<', '>', '\\'])
}

impl Style {
    pub fn check(&self) -> Result<(), String> {
        for (k, v) in [("bg", &self.bg), ("ink", &self.ink), ("accent", &self.accent)] {
            if !is_hex(v) { return Err(format!("Màu {k} phải dạng #rrggbb: {v}")) }
        }
        for v in [&self.accent2, &self.dark].into_iter().flatten() {
            if !is_hex(v) { return Err(format!("Màu phải dạng #rrggbb: {v}")) }
        }
        for v in [&self.heading, &self.body].into_iter().flatten() {
            if !font_ok(v) { return Err(format!("Tên font không hợp lệ: {v}")) }
        }
        Ok(())
    }

    /// Khối CSS (không gồm dấu bắt đầu/kết thúc).
    pub fn css(&self) -> String {
        let (bg, ink) = (parse_hex(&self.bg), parse_hex(&self.ink));
        let acc2 = self.accent2.clone().unwrap_or_else(|| self.accent.clone());
        // nền tối: màu do mẫu đưa, không thì lấy chữ (nếu chữ tối) hoặc nền (nếu nền tối)
        let dark = self.dark.clone().unwrap_or_else(|| if lum(bg) < 0.2 { self.bg.clone() } else if lum(ink) < 0.2 { self.ink.clone() } else { "#111827".into() });
        let light_bg = lum(bg) > 0.4;
        let mut v = vec![
            format!("--paper:{}", self.bg),
            format!("--ink:{}", self.ink),
            format!("--body:color-mix(in srgb,{} 82%,{})", self.ink, self.bg),
            format!("--muted:color-mix(in srgb,{} 58%,{})", self.ink, self.bg),
            format!("--faint:color-mix(in srgb,{} 40%,{})", self.ink, self.bg),
            format!("--line:color-mix(in srgb,{} 12%,{})", self.ink, self.bg),
            format!("--soft:color-mix(in srgb,{} 5%,{})", self.ink, self.bg),
            format!("--navy:{dark}"),
            format!("--navy-2:color-mix(in srgb,{dark} 85%,#fff)"),
            format!("--teal:{}", self.accent),
            format!("--teal-2:{}", self.accent),
            format!("--mint:{acc2}"),
            format!("--mint-2:color-mix(in srgb,{acc2} 60%,#fff)"),
            format!("--mint-soft:color-mix(in srgb,{} 12%,{})", self.accent, if light_bg { &self.bg } else { "#fff" }),
        ];
        if let Some(b) = &self.body { v.push(format!("--font:{b}")) }
        if let Some(r) = self.radius { v.push(format!("--r:{r}px")) }
        let mut css = format!(":root{{{}}}\n.stage{{background:var(--paper);color:var(--ink)}}\n", v.join(";"));
        if !light_bg { css += ".stage:not(.dark){color:var(--ink)}\n" }
        if let Some(h) = &self.heading {
            css += &format!("h1,h2,h3,.h1,.h2,.h3,.display,.big-num,.kicker-title{{font-family:{h}}}\n");
        }
        css
    }

    /// Tóm tắt cho người dùng/AI.
    pub fn summary(&self) -> String {
        format!(
            "nền {} · chữ {} (tương phản {:.1}) · nhấn {}{}{}{}",
            self.bg, self.ink, contrast(parse_hex(&self.ink), parse_hex(&self.bg)), self.accent,
            self.accent2.as_ref().map(|a| format!(", {a}")).unwrap_or_default(),
            self.heading.as_ref().map(|h| format!(" · tiêu đề {h}")).unwrap_or_default(),
            self.body.as_ref().map(|b| format!(" · thân {b}")).unwrap_or_default(),
        )
    }
}

/// Ghi khối phong cách vào cuối deck.css (thay khối cũ nếu có).
pub fn apply(deck_root: &Path, s: &Style) -> Result<(), String> {
    s.check()?;
    let f = deck_root.join("assets/deck.css");
    let css = std::fs::read_to_string(&f).map_err(|_| "Bộ slide này không có assets/deck.css.".to_string())?;
    let out = format!("{}\n{BEGIN}\n{}{END}\n", strip(&css).trim_end(), s.css());
    std::fs::write(&f, out).map_err(|e| e.to_string())
}

/// Bỏ khối phong cách đã áp.
pub fn strip(css: &str) -> String {
    match (css.find(BEGIN), css.find(END)) {
        (Some(a), Some(b)) if b > a => format!("{}{}", &css[..a], css[b + END.len()..].trim_start_matches('\n')),
        _ => css.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_replaces_block() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("assets")).unwrap();
        std::fs::write(d.path().join("assets/deck.css"), ":root{--paper:#fff}\n.x{}\n").unwrap();
        let mut s = Style { bg: "#fdf6ec".into(), ink: "#1f2937".into(), accent: "#e4572e".into(), heading: Some("'Playfair Display',serif".into()), ..Default::default() };
        apply(d.path(), &s).unwrap();
        s.accent = "#2563eb".into();
        apply(d.path(), &s).unwrap();
        let css = std::fs::read_to_string(d.path().join("assets/deck.css")).unwrap();
        assert_eq!(css.matches(BEGIN).count(), 1);
        assert!(css.contains("--teal:#2563eb") && !css.contains("#e4572e"));
        assert!(css.starts_with(":root{--paper:#fff}\n.x{}"));
        assert!(css.contains("--navy:#1f2937"));
    }

    #[test]
    fn rejects_bad_values() {
        let s = Style { bg: "red".into(), ink: "#000000".into(), accent: "#ffffff".into(), ..Default::default() };
        assert!(s.check().is_err());
        let s = Style { bg: "#ffffff".into(), ink: "#000000".into(), accent: "#ff0000".into(), body: Some("x}body{display:none".into()), ..Default::default() };
        assert!(s.check().is_err());
    }
}
