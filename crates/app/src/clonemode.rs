//! Kiểu tạo slide ở ô "Tạo slide" trang chủ: clone ảnh, clone trang web, lấy phong cách, slide từ trang web.
//! Chọn kiểu thì đổi gợi ý trong ô và gửi kèm chỉ dẫn cho trợ lý (lời dặn hệ thống có mục "Clone và phong cách").

use regex::Regex;
use std::path::PathBuf;
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloneMode {
    Image,
    Web,
    Style,
    WebContent,
}

pub const ALL: [CloneMode; 4] = [CloneMode::Image, CloneMode::Web, CloneMode::Style, CloneMode::WebContent];

static URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bhttps?://[^\s<>]+|\b(?:[a-z0-9-]+\.)+[a-z]{2,}(?:/[^\s<>]*)?").unwrap());

const IMG: [&str; 5] = ["png", "jpg", "jpeg", "webp", "gif"];

impl CloneMode {
    pub fn label(self) -> &'static str {
        match self {
            CloneMode::Image => "Clone ảnh",
            CloneMode::Web => "Clone trang web",
            CloneMode::Style => "Lấy phong cách",
            CloneMode::WebContent => "Slide từ trang web",
        }
    }

    /// Mô tả ngắn trong popup "Tạo mới".
    pub fn desc(self) -> &'static str {
        match self {
            CloneMode::Image => "Dựng lại ảnh thành slide sửa được",
            CloneMode::Web => "Dựng lại giao diện từ đường link",
            CloneMode::Style => "Theo màu và font của mẫu",
            CloneMode::WebContent => "Tóm tắt nội dung trang thành bài",
        }
    }

    pub fn placeholder(self) -> &'static str {
        match self {
            CloneMode::Image => "Đính kèm ảnh slide, poster hoặc mẫu muốn làm y như vậy (mỗi ảnh một slide). Có thể ghi thêm: đổi chữ thành…",
            CloneMode::Web => "Dán link trang web muốn dựng lại thành slide. Vd: https://example.com, lấy 3 màn đầu",
            CloneMode::Style => "Dán link trang web hoặc đính kèm ảnh mẫu, rồi ghi nội dung bộ slide. Vd: 8 slide giới thiệu sản phẩm, theo màu và font của mẫu",
            CloneMode::WebContent => "Dán link bài viết hoặc trang sản phẩm. Vd: https://… làm 10 slide tóm tắt cho ban giám đốc",
        }
    }

    /// Kiểm đầu vào và dựng tin nhắn gửi trợ lý. Err = câu báo cho người dùng.
    pub fn prompt(self, text: &str, files: &[PathBuf]) -> Result<String, String> {
        let text = text.trim();
        let url = URL.find(text).map(|m| m.as_str().trim_end_matches(['.', ',', ')', ';']).to_string());
        let images = files.iter().filter(|p| p.extension().and_then(|e| e.to_str()).is_some_and(|e| IMG.contains(&e.to_lowercase().as_str()))).count();
        let rest = |u: &Option<String>| { let r = match u { Some(u) => text.replacen(u.as_str(), "", 1), None => text.to_string() }; r.trim().to_string() };
        let more = |r: String| if r.is_empty() { String::new() } else { format!("\nYêu cầu thêm: {r}") };
        match self {
            CloneMode::Image => {
                if images == 0 { return Err("Đính kèm ít nhất một ảnh để clone.".into()) }
                Ok(format!("[Clone ảnh] Dựng lại {images} ảnh đính kèm thành slide sao y bố cục (mỗi ảnh một slide, đúng vị trí, màu, font gần nhất, chữ sửa được).{}", more(text.to_string())))
            }
            CloneMode::Web => {
                let u = url.clone().ok_or("Dán link trang web cần clone vào ô.")?;
                Ok(format!("[Clone trang web] Sao y bố cục trang {u} thành slide.{}", more(rest(&url))))
            }
            CloneMode::WebContent => {
                let u = url.clone().ok_or("Dán link trang web vào ô.")?;
                Ok(format!("[Slide từ trang web] Làm bộ slide trình bày nội dung trang {u}, giao diện theo chuẩn của bộ.{}", more(rest(&url))))
            }
            CloneMode::Style => {
                let src = match (&url, images) {
                    (Some(u), _) => format!("trang {u}"),
                    (None, n) if n > 0 => "ảnh đính kèm".to_string(),
                    _ => return Err("Dán link trang web hoặc đính kèm ảnh mẫu để lấy phong cách.".into()),
                };
                let r = rest(&url);
                Ok(format!("[Lấy phong cách] Lấy màu và font từ {src}, áp cho bộ slide.{}", if r.is_empty() { "\nNội dung: làm vài slide mẫu để xem phong cách.".to_string() } else { format!("\nNội dung: {r}") }))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompts() {
        let none: Vec<PathBuf> = vec![];
        let img = vec![PathBuf::from("/a/Mẫu.PNG"), PathBuf::from("/a/b.pdf")];
        assert!(CloneMode::Image.prompt("", &none).is_err());
        assert!(CloneMode::Image.prompt("đổi tên công ty", &img).unwrap().contains("Dựng lại 1 ảnh") );
        let w = CloneMode::Web.prompt("https://rust-lang.org, lấy 2 màn", &none).unwrap();
        assert!(w.starts_with("[Clone trang web] Sao y bố cục trang https://rust-lang.org thành slide.") && w.contains("lấy 2 màn"), "{w}");
        assert!(CloneMode::Web.prompt("làm giống trang kia", &none).is_err());
        let c = CloneMode::WebContent.prompt("vnexpress.net/bai-viet-123.html làm 6 slide", &none).unwrap();
        assert!(c.contains("trang vnexpress.net/bai-viet-123.html") && c.contains("làm 6 slide"), "{c}");
        assert!(CloneMode::Style.prompt("8 slide về sản phẩm", &img).unwrap().contains("từ ảnh đính kèm"));
        assert!(CloneMode::Style.prompt("8 slide", &none).is_err());
    }
}
