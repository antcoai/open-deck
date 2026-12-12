//! Công cụ clone cho trợ lý: clone trang web (bố cục / nội dung / phong cách), đo ảnh mẫu, so slide với ảnh gốc,
//! cắt ảnh mẫu, áp phong cách. Phần đo và dựng nằm ở crate `replica`.

use super::{text, Content, Tools, R};
use crate::util::{js, js_int};
use base64::Engine;
use serde_json::{json, Value};

fn b64(b: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(b)
}
fn png(b: Vec<u8>) -> Content {
    Content::Image { data: b64(&b), mime_type: "image/png".into() }
}
fn jpg(b: Vec<u8>) -> Content {
    Content::Image { data: b64(&b), mime_type: "image/jpeg".into() }
}
/// Ảnh màn gốc thu nhỏ (1100 rộng, JPEG) để gửi AI cho nhẹ.
fn small(png_bytes: &[u8]) -> Option<Content> {
    let im = replica::img::load(png_bytes).ok()?;
    Some(jpg(replica::img::jpeg(&replica::img::fit_width(&im, 1100))))
}

/// Tải font Google về bộ, trả chuỗi font-family; None nếu không tải được.
async fn font_stack(root: &std::path::Path, g: &Option<String>) -> Option<String> {
    let g = g.as_ref()?;
    let e = replica::fonts::embed(root, g).await.ok()?;
    Some(replica::fonts::stack(g, e.vietnamese))
}

impl Tools {
    /// Công cụ clone; None = không phải công cụ ở đây.
    pub(super) async fn clone_call(&self, name: &str, a: &Value) -> Option<R<Vec<Content>>> {
        Some(match name {
            "clone_web" => self.clone_web(a).await,
            "analyze_image" => self.analyze_image(a),
            "compare_slide" => self.compare_slide(a).await,
            "crop_image" => self.crop_image(a),
            "apply_style" => self.apply_style(a).await,
            _ => return None,
        })
    }

    fn image_attachment(&self, id: &str) -> R<(String, Vec<u8>)> {
        let at = self.attach.get(id)?;
        if at.kind != "image" { return Err("File này không phải ảnh.".into()) }
        let b = std::fs::read(&at.path).map_err(|e| e.to_string())?;
        Ok((at.name, b))
    }

    async fn clone_web(&self, a: &Value) -> R<Vec<Content>> {
        let d = self.deck_now()?;
        let url = js(a.get("url"));
        let mode = js(a.get("mode"));
        let screens = js_int(a.get("screens")).unwrap_or(4).clamp(1, 8) as usize;
        let cap = capture::Capturer::launch(capture::LaunchOpts::default()).await.map_err(|e| e.to_string())?;
        let page = replica::web::read(&cap, &url, if mode == "layout" { screens } else { 2 }).await;
        cap.close().await;
        let mut page = page?;
        let first_slide = d.slides.first().map(|s| s.file.clone()).ok_or("Bộ chưa có slide.")?;
        let shot = page.screens.first().and_then(|s| small(s));
        match mode.as_str() {
            "layout" => {
                let root = d.root.clone();
                let r = replica::pipeline::layout(&mut page, &root, screens, a.get("anim").and_then(Value::as_bool).unwrap_or(false), |name, b| {
                    self.tx(|touch| self.ops.upload(&first_slide, name, b, touch))
                })
                .await?;
                let after = js_int(a.get("after")).unwrap_or(d.slides.len() as i64);
                let slides: Vec<Value> = r.slides.iter().enumerate().map(|(i, s)| json!({ "name": format!("web-{}", i + 1), "title": s.title, "notes": s.notes, "html": s.html })).collect();
                let added = self.add_slides(&json!({ "after": after, "slides": slides }))?;
                let fonts: Vec<String> = r.fonts.iter().map(|(o, g, vi, ok)| {
                    if !ok { format!("{o} → không tải được, dùng font của bộ") }
                    else if o.eq_ignore_ascii_case(g) { format!("{g}{}", if *vi { "" } else { " (không có dấu tiếng Việt, chữ có dấu dùng font dự phòng)" }) }
                    else { format!("{o} → {g}") }
                }).collect();
                let mut out = vec![Content::text(format!(
                    "{} Trang: {} ({} màn, {} ảnh đã tải{}). Font: {}. Trang gốc (màn 1):",
                    added.first().and_then(|c| c.as_text()).unwrap_or(""), page.url, r.slides.len(), r.assets,
                    if r.failed_assets > 0 { format!(", {} ảnh không tải được", r.failed_assets) } else { String::new() },
                    if fonts.is_empty() { "-".into() } else { fonts.join(", ") },
                ))];
                out.extend(shot);
                out.push(Content::text("Xem lại bằng view_slides; chữ và ảnh là của trang gốc, đề nghị người dùng thay bằng nội dung của họ."));
                Ok(out)
            }
            "content" => {
                // tải ảnh đủ lớn về bộ, thay img:N bằng đường dẫn thật
                let cli = replica::web::client();
                let guard = capture::PublicGuard::new();
                let mut md = page.content.md.clone();
                let mut list = Vec::new();
                for (i, im) in page.content.images.iter().enumerate().take(12) {
                    let key = format!("(img:{})", i + 1);
                    let Some((b, ext)) = replica::web::fetch_asset(&cli, &guard, &im.url).await else { md = md.replace(&key, "(ảnh không tải được)"); continue };
                    let src = self.tx(|touch| self.ops.upload(&first_slide, &format!("web-{}{ext}", i + 1), &b, touch))?;
                    md = md.replace(&key, &format!("({src})"));
                    list.push(format!("{src} {}×{} {}", im.w, im.h, im.alt));
                }
                let c = &page.content;
                let mut out = vec![Content::text(format!(
                    "Trang: {}\nTiêu đề: {}\nMô tả: {}\nNguồn: {}\n\nẢnh đã tải về bộ (dùng đúng đường dẫn trong <img src>):\n{}\n\nNội dung chính:\n{}",
                    page.url, c.title, c.description, c.site, if list.is_empty() { "(không có)".into() } else { list.join("\n") }, md
                ))];
                if let Some(s) = shot { out.push(Content::text("Ảnh chụp trang (giao diện chỉ để tham khảo, slide theo phong cách của bộ):")); out.push(s) }
                Ok(out)
            }
            "style" => {
                let im = replica::img::load(page.screens.first().ok_or("Không chụp được trang.")?)?;
                let p = replica::img::palette(&im, 7);
                let (fonts, heading) = replica::web::fonts_used(&page.layout);
                let body = fonts.first().map(|f| f.google.clone());
                let mut out = vec![Content::text(format!(
                    "Phong cách trang {}:\n{}\nGợi ý apply_style: {}",
                    page.url,
                    serde_json::to_string(&json!({ "palette": p, "fonts": fonts, "background": page.layout.bg })).unwrap(),
                    serde_json::to_string(&json!({ "bg": p.bg, "ink": p.ink, "accent": p.accent, "accent2": p.accent2, "heading_font": heading, "body_font": body })).unwrap(),
                ))];
                out.extend(shot);
                Ok(out)
            }
            _ => Err("mode phải là layout, content hoặc style.".into()),
        }
    }

    fn analyze_image(&self, a: &Value) -> R<Vec<Content>> {
        let (name, b) = self.image_attachment(&js(a.get("id")))?;
        let im = replica::img::load(&b)?;
        let bl = replica::img::blocks(&im, 24, 18);
        let p = replica::img::palette(&im, 7);
        let fh = (1920.0 * im.height() as f64 / im.width().max(1) as f64).round();
        let lines: Vec<String> = bl.blocks.iter().enumerate().map(|(i, k)| format!("{:2}. {} {} {} {} · {} · {}", i + 1, k.x, k.y, k.w, k.h, k.color, k.kind)).collect();
        Ok(vec![
            Content::text(format!(
                "{name}: ảnh {}×{}, khung quy đổi 1920×{fh}. Nền {}. {} khối (x y w h · màu · loại):\n{}\n\nBảng màu: {}\nGợi ý: nền {} · chữ {} (tương phản {}) · nhấn {}{}\nẢnh đánh số khối:",
                im.width(), im.height(), bl.bg, bl.blocks.len(), lines.join("\n"),
                p.colors.iter().map(|c| format!("{} {:.0}%", c.hex, c.share * 100.0)).collect::<Vec<_>>().join(", "),
                p.bg, p.ink, p.ink_contrast, p.accent, p.accent2.as_ref().map(|x| format!(", {x}")).unwrap_or_default(),
            )),
            jpg(replica::img::jpeg(&replica::img::overlay(&im, &bl))),
        ])
    }

    async fn compare_slide(&self, a: &Value) -> R<Vec<Content>> {
        let s = self.at(a.get("slide"))?;
        let (_, b) = self.image_attachment(&js(a.get("id")))?;
        let goc = replica::img::load(&b)?;
        let d = self.deck_now()?;
        let shot = self.shots.shoot(&d, std::slice::from_ref(&s.file)).await.into_iter().next().flatten().ok_or("Không chụp được slide.")?;
        let ban = replica::img::load(&shot)?;
        let c = replica::img::compare(&goc, &ban);
        let sheet = replica::img::compare_sheet(&goc, &ban);
        Ok(vec![
            Content::text(format!(
                "Slide {}: giống {}/100{} · lệch nhiều nhất: {}",
                js(a.get("slide")), c.score, if c.score >= 90.0 { " (đã sát)" } else { "" },
                c.worst.iter().map(|(n, v)| format!("{n} ({v})")).collect::<Vec<_>>().join(", ")
            )),
            jpg(replica::img::jpeg(&sheet)),
        ])
    }

    fn crop_image(&self, a: &Value) -> R<Vec<Content>> {
        let (name, b) = self.image_attachment(&js(a.get("id")))?;
        let d = self.deck_now()?;
        let n = |k: &str| a.get(k).and_then(Value::as_f64).ok_or(format!("Thiếu {k}"));
        let im = replica::img::crop(&b, n("x")?, n("y")?, n("w")?, n("h")?)?;
        let out = replica::img::png(&im);
        // tên file: tên gợi ý hoặc "cat-<tên ảnh gốc>", luôn đuôi .png
        let stem = a.get("name").and_then(Value::as_str).filter(|s| !s.trim().is_empty()).map(str::to_string).unwrap_or_else(|| format!("cat-{name}"));
        let stem = stem.rsplit_once('.').map(|(a, _)| a.to_string()).unwrap_or(stem);
        let hint = format!("{}.png", stem.chars().take(40).collect::<String>());
        let src = self.tx(|touch| self.ops.upload(&d.slides[0].file, &hint, &out, touch))?;
        Ok(vec![Content::text(format!("Ảnh {}×{}: <img src=\"{src}\" alt=\"\"> (ảnh tạm lấy từ mẫu, nhắc người dùng thay)", im.width(), im.height())), png(out)])
    }

    async fn apply_style(&self, a: &Value) -> R<Vec<Content>> {
        let d = self.deck_now()?;
        let f = d.root.join("assets/deck.css");
        if !f.exists() { return Err("Bộ slide này không có assets/deck.css.".into()) }
        let opt = |k: &str| a.get(k).and_then(Value::as_str).map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty());
        let mut notes = Vec::new();
        let font = |k: &str| a.get(k).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(replica::fonts::google_name);
        let (hf, bf) = (font("heading_font"), font("body_font"));
        let heading = font_stack(&d.root, &hf).await;
        let body = font_stack(&d.root, &bf).await;
        for (want, got) in [(&hf, &heading), (&bf, &body)] {
            if let (Some(w), None) = (want, got) { notes.push(format!("không tải được font {w}, giữ font cũ")) }
        }
        let s = replica::style::Style {
            bg: opt("bg").unwrap_or_default(), ink: opt("ink").unwrap_or_default(), accent: opt("accent").unwrap_or_default(),
            accent2: opt("accent2"), dark: opt("dark"), heading, body,
            radius: js_int(a.get("radius")).map(|r| r.clamp(0, 80) as u32),
        };
        s.check()?;
        let css = std::fs::read_to_string(&f).map_err(|e| e.to_string())?;
        let out = format!("{}\n{}\n{}{}\n", replica::style::strip(&css).trim_end(), replica::style::BEGIN, s.css(), replica::style::END);
        self.tx(|touch| self.ops.write_file(&f, &out, touch))?;
        Ok(text(format!("Đã áp phong cách cho cả bộ: {}.{}", s.summary(), if notes.is_empty() { String::new() } else { format!(" Lưu ý: {}", notes.join("; ")) })))
    }
}
