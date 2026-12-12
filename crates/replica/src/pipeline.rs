//! Ghép các bước clone trang web: tải ảnh/SVG về bộ slide, nhúng font Google, dựng slide.

use crate::build::{self, Built};
use crate::web::{self, WebPage};
use capture::PublicGuard;
use std::collections::HashMap;
use std::path::Path;

/// Số tài nguyên tối đa tải cho một lần clone.
pub const MAX_ASSETS: usize = 80;

pub struct LayoutResult {
    pub slides: Vec<Built>,
    /// font đã dùng: (tên gốc, font Google, có tiếng Việt, nhúng được không)
    pub fonts: Vec<(String, String, bool, bool)>,
    pub assets: usize,
    pub failed_assets: usize,
}

/// Dựng slide sao y bố cục từ trang đã đọc. `save(tên, bytes)` ghi tài nguyên vào bộ slide, trả đường dẫn dùng trong slide.
pub async fn layout(
    page: &mut WebPage,
    deck_root: &Path,
    screens: usize,
    anim: bool,
    mut save: impl FnMut(&str, &[u8]) -> Result<String, String>,
) -> Result<LayoutResult, String> {
    let lim = screens as f64 * 1080.0;
    let cli = web::client();
    let guard = PublicGuard::new();
    let mut by_url: HashMap<String, Option<String>> = HashMap::new();
    let (mut n, mut failed) = (0usize, 0usize);
    for e in page.layout.els.iter_mut() {
        if e.y >= lim || n >= MAX_ASSETS { continue }
        match e.t.as_str() {
            "img" => {
                let Some(u) = e.url.clone() else { continue };
                if let Some(v) = by_url.get(&u) { e.file = v.clone(); continue }
                let got = match web::fetch_asset(&cli, &guard, &u).await {
                    Some((b, ext)) => {
                        n += 1;
                        let b = if ext == ".svg" { web::clean_svg(&String::from_utf8_lossy(&b)).into_bytes() } else { b };
                        save(&format!("web-{n:03}{ext}"), &b).ok()
                    }
                    None => None,
                };
                if got.is_none() { failed += 1 }
                by_url.insert(u, got.clone());
                e.file = got;
            }
            "svg" => {
                let Some(s) = e.svg.take() else { continue };
                n += 1;
                e.file = save(&format!("web-{n:03}.svg"), web::clean_svg(&s).as_bytes()).ok();
            }
            _ => {}
        }
    }
    // font: mỗi chuỗi font-family gốc → font Google
    let mut fonts = Vec::new();
    let mut stacks: HashMap<String, String> = HashMap::new();
    let mut done: HashMap<String, Option<bool>> = HashMap::new();
    let fams: Vec<String> = page.layout.els.iter().filter(|e| e.t == "text").filter_map(|e| e.font.clone()).collect();
    for fam in fams {
        if stacks.contains_key(&fam) { continue }
        let g = crate::fonts::google_name(&fam);
        let vi = match done.get(&g) {
            Some(v) => *v,
            None => {
                let v = crate::fonts::embed(deck_root, &g).await.ok().map(|e| e.vietnamese);
                done.insert(g.clone(), v);
                fonts.push((crate::fonts::norm(fam.split(',').next().unwrap_or("")), g.clone(), v.unwrap_or(false), v.is_some()));
                v
            }
        };
        let st = match vi { Some(v) => crate::fonts::stack(&g, v), None => "var(--font)".into() };
        stacks.insert(fam, st);
    }
    let slides = build::slides(&page.layout, &stacks, &build::Opts { screens, anim, source: page.url.clone() });
    Ok(LayoutResult { slides, fonts, assets: n, failed_assets: failed })
}
