//! Xuất bộ slide ra PDF, PowerPoint, một file HTML, hoặc gói .zip (port src/export/*.js của bản Electron).
//!
//! PDF và PowerPoint cần chụp slide bằng Chrome chạy ẩn (crate `capture`); HTML và .zip thì không.

mod html;
mod pdf;
mod pptx;
mod zip;

pub use capture::{Cancel, Capturer, SlideShot};
pub use html::{html, html_public, strip_notes, used};
pub use pdf::{pdf, pdf_print, BLEED_MM};
pub use pptx::{pptx, PptxSlide};
pub use zip::{default_zip_path, export_zip};

use deck::Deck;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Pdf,
    Pptx,
    Html,
    /// PDF cho nhà in: đúng cỡ thật, lề xén 3 mm, dấu cắt (khổ in ấn)
    PdfPrint,
    /// ảnh PNG nét cao: một trang → .png, nhiều trang → .zip các ảnh
    Images,
}

impl Kind {
    pub fn ext(self) -> &'static str {
        match self {
            Kind::Pdf | Kind::PdfPrint => "pdf",
            Kind::Pptx => "pptx",
            Kind::Html => "html",
            Kind::Images => "png",
        }
    }
    /// Đuôi file cho bộ có `pages` trang (ảnh nhiều trang gói thành .zip).
    pub fn ext_for(self, pages: usize) -> &'static str {
        if self == Kind::Images && pages > 1 { "zip" } else { self.ext() }
    }
}

impl std::str::FromStr for Kind {
    type Err = ExportError;
    fn from_str(s: &str) -> Result<Self, ExportError> {
        match s {
            "pdf" => Ok(Kind::Pdf),
            "pptx" => Ok(Kind::Pptx),
            "html" => Ok(Kind::Html),
            "png" | "images" => Ok(Kind::Images),
            "pdf-print" => Ok(Kind::PdfPrint),
            _ => Err(ExportError::BadKind(s.to_string())),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    #[error("Không xuất được kiểu {0}")]
    BadKind(String),
    #[error("Đã dừng")]
    Stopped,
    #[error("Không tìm thấy Chrome hay Chromium trên máy. Cài Google Chrome để xuất PDF/PowerPoint.")]
    NoChrome,
    #[error("{0}")]
    Capture(capture::CaptureError),
    #[error("Không ghi được file: {0}")]
    Io(#[from] std::io::Error),
}

impl From<capture::CaptureError> for ExportError {
    fn from(e: capture::CaptureError) -> Self {
        match e {
            capture::CaptureError::Stopped => ExportError::Stopped,
            capture::CaptureError::NoChrome => ExportError::NoChrome,
            e => ExportError::Capture(e),
        }
    }
}

/// Tên file gợi ý: tên bộ (bỏ ký tự cấm, tối đa 100 ký tự) hoặc `bo-slide`, kèm đuôi.
pub fn file_name(deck: &Deck, kind: Kind) -> String {
    let clean: String = deck.title.chars().map(|c| if matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || (c as u32) < 0x20 { '-' } else { c }).collect();
    let units: Vec<u16> = clean.trim().encode_utf16().take(100).collect();
    let mut name = String::from_utf16_lossy(&units);
    if name.is_empty() {
        name = "bo-slide".into();
    }
    format!("{name}.{}", kind.ext_for(deck.slides.len()))
}

/// Hệ số phóng khi xuất ảnh: gấp 2 (in ấn ~300 dpi với khổ A), cạnh dài tối đa 4096 px.
pub fn image_scale(size: (u32, u32)) -> f64 {
    2f64.min(4096.0 / size.0.max(size.1).max(1) as f64)
}

/// Chụp mọi trang thành PNG nét cao (trạng thái cuối), đúng thứ tự.
async fn images(cap: &Capturer, deck: &Deck, cancel: &Cancel, progress: &(dyn Fn(usize, usize) + Send + Sync)) -> Result<Vec<Vec<u8>>, ExportError> {
    let total = deck.slides.len();
    let opts = capture::CaptureOpts { width: None, scale: image_scale(deck.size), final_state: true, format: capture::ImageFormat::Png, wait_ms: 300, settle: true };
    let out: std::sync::Mutex<Vec<Option<Result<Vec<u8>, capture::CaptureError>>>> = std::sync::Mutex::new((0..total).map(|_| None).collect());
    let done = std::sync::atomic::AtomicUsize::new(0);
    let all: Vec<usize> = (0..total).collect();
    cap.capture_slides(deck, &all, &opts, cancel, |i, r| {
        out.lock().unwrap()[i] = Some(r);
        progress(done.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1, total);
    })
    .await?;
    out.into_inner().unwrap().into_iter().map(|r| r.unwrap_or(Err(capture::CaptureError::Empty)).map_err(ExportError::from)).collect()
}

/// Gói ảnh từng trang vào .zip: `01-tieu-de.png`, `02-…`.
fn images_zip(deck: &Deck, pngs: &[Vec<u8>]) -> Result<Vec<u8>, ExportError> {
    use std::io::Write;
    let mut z = ::zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let opt = ::zip::write::SimpleFileOptions::default().compression_method(::zip::CompressionMethod::Stored);
    for (i, (png, s)) in pngs.iter().zip(&deck.slides).enumerate() {
        let stem: String = s.title.chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect::<String>().split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
        let stem: String = stem.chars().take(40).collect();
        let name = if stem.is_empty() { format!("{:02}.png", i + 1) } else { format!("{:02}-{stem}.png", i + 1) };
        z.start_file(name, opt).map_err(|e| std::io::Error::other(e.to_string()))?;
        z.write_all(png)?;
    }
    Ok(z.finish().map_err(|e| std::io::Error::other(e.to_string()))?.into_inner())
}

/// Xuất `deck` ra `out`. `capturer` cần cho PDF/PowerPoint (bỏ qua với HTML).
/// `progress(xong, tổng)` báo sau mỗi slide chụp xong. Ghi ra `out.dang-xuat` rồi đổi tên,
/// lỗi hay bị dừng thì không để lại file dở.
pub async fn export_deck(kind: Kind, deck: &Deck, out: &Path, capturer: Option<&Capturer>, cancel: &Cancel, progress: &(dyn Fn(usize, usize) + Send + Sync)) -> Result<(), ExportError> {
    let tmp = PathBuf::from(format!("{}.dang-xuat", out.display()));
    let r = async {
        match kind {
            Kind::Html => {
                let c = cancel.clone();
                html::html(deck, &tmp, &move || c.is_cancelled()).map_err(|e| if e.kind() == std::io::ErrorKind::Interrupted { ExportError::Stopped } else { e.into() })?;
                progress(deck.slides.len(), deck.slides.len());
            }
            Kind::Images => {
                let cap = capturer.ok_or(ExportError::NoChrome)?;
                let pngs = images(cap, deck, cancel, progress).await?;
                if cancel.is_cancelled() {
                    return Err(ExportError::Stopped);
                }
                if pngs.len() == 1 {
                    std::fs::write(&tmp, &pngs[0])?;
                } else {
                    std::fs::write(&tmp, images_zip(deck, &pngs)?)?;
                }
            }
            Kind::Pdf | Kind::Pptx | Kind::PdfPrint => {
                let cap = capturer.ok_or(ExportError::NoChrome)?;
                let pages = cap.capture_export(deck, kind == Kind::Pptx, cancel, progress).await?;
                if cancel.is_cancelled() {
                    return Err(ExportError::Stopped);
                }
                let bytes = if kind == Kind::PdfPrint {
                    let mm = deck.format().and_then(|f| f.mm).unwrap_or((deck.size.0 as f64 * 25.4 / 150.0, deck.size.1 as f64 * 25.4 / 150.0));
                    pdf::pdf_print(&pages, deck.size, mm, &deck.title)
                } else if kind == Kind::Pdf {
                    pdf::pdf(&pages, deck.size, &deck.title)
                } else {
                    let slides: Vec<PptxSlide> = pages.iter().zip(&deck.slides).map(|(p, s)| PptxSlide { jpeg: &p.jpeg, boxes: &p.text.boxes, notes: &s.notes }).collect();
                    pptx::pptx(&slides, deck.size, &deck.title)
                };
                std::fs::write(&tmp, bytes)?;
            }
        }
        if cancel.is_cancelled() {
            return Err(ExportError::Stopped);
        }
        std::fs::rename(&tmp, out)?;
        Ok(())
    }
    .await;
    let _ = std::fs::remove_file(&tmp);
    r
}
