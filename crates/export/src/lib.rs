//! Xuất bộ slide ra PDF, PowerPoint, một file HTML, hoặc gói .zip (port src/export/*.js của bản Electron).
//!
//! PDF và PowerPoint cần chụp slide bằng Chrome chạy ẩn (crate `capture`); HTML và .zip thì không.

mod html;
mod pdf;
mod pptx;
mod zip;

pub use capture::{Cancel, Capturer, SlideShot};
pub use html::{html, html_public, section_id, strip_notes, used, web_html};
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
    /// video MP4 ngắn có hiệu ứng chuyển động (các trang nối tiếp)
    Mp4,
    /// ảnh động GIF (các trang nối tiếp)
    Gif,
}

impl Kind {
    pub fn ext(self) -> &'static str {
        match self {
            Kind::Pdf | Kind::PdfPrint => "pdf",
            Kind::Pptx => "pptx",
            Kind::Html => "html",
            Kind::Images => "png",
            Kind::Mp4 => "mp4",
            Kind::Gif => "gif",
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
            "mp4" => Ok(Kind::Mp4),
            "gif" => Ok(Kind::Gif),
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
    #[error("Không tìm thấy ffmpeg trên máy. Cài ffmpeg để xuất video và ảnh động.")]
    NoFfmpeg,
    #[error("ffmpeg lỗi: {0}")]
    Ffmpeg(String),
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

/// Hệ số phóng theo khổ: khổ in từ 1 m trở lên (băng rôn, phông) lấy ~50 ppi ở cỡ thật
/// (bạt xem từ xa cần 50–100 ppi), cạnh dài tối đa 10000 px; khổ khác như `image_scale`.
pub fn scale_for(size: (u32, u32), mm: Option<(f64, f64)>) -> f64 {
    let base = image_scale(size);
    let long = size.0.max(size.1).max(1) as f64;
    match mm {
        Some((a, b)) if a.max(b) >= 1000.0 => base.max((a.max(b) / 25.4 * 50.0).min(10000.0) / long),
        _ => base,
    }
}

/// Chụp mọi trang thành PNG nét cao (trạng thái cuối), đúng thứ tự.
async fn images(cap: &Capturer, deck: &Deck, cancel: &Cancel, progress: &(dyn Fn(usize, usize) + Send + Sync)) -> Result<Vec<Vec<u8>>, ExportError> {
    let total = deck.slides.len();
    let opts = capture::CaptureOpts { width: None, scale: scale_for(deck.size, deck.format().and_then(|f| f.mm)), final_state: true, format: capture::ImageFormat::Png, wait_ms: 300, settle: true };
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

/// ffmpeg: biến OPENDECK_FFMPEG, cạnh file chạy của app, hoặc trong PATH.
pub fn find_ffmpeg() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("OPENDECK_FFMPEG").map(PathBuf::from).filter(|p| p.is_file()) {
        return Some(p);
    }
    let exe = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
    if let Some(p) = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join(exe))).filter(|p| p.is_file()) {
        return Some(p);
    }
    std::env::var_os("PATH").and_then(|ps| std::env::split_paths(&ps).map(|d| d.join(exe)).find(|p| p.is_file()))
}

/// Số hình/giây và bề ngang khung khi ghi chuyển động.
pub fn motion_spec(kind: Kind, size: (u32, u32)) -> (u32, u32) {
    match kind {
        Kind::Gif => (15, size.0.min(720)),
        _ => (30, size.0.min(1920)),
    }
}

/// Ghi chuyển động từng trang rồi ghép thành MP4/GIF bằng ffmpeg (các trang nối tiếp nhau).
async fn motion(cap: &Capturer, ff: &Path, kind: Kind, deck: &Deck, out: &Path, cancel: &Cancel, progress: &(dyn Fn(usize, usize) + Send + Sync)) -> Result<(), ExportError> {
    let (fps, width) = motion_spec(kind, deck.size);
    let dir = PathBuf::from(format!("{}.khung", out.display()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)?;
    let r = async {
        let total = deck.slides.len();
        let mut k = 0usize;
        for i in 0..total {
            let frames = cap.record_frames(deck, i, fps, width, None, cancel, &|_, _| {}).await?;
            for f in frames {
                std::fs::write(dir.join(format!("{k:05}.png")), f)?;
                k += 1;
            }
            progress(i + 1, total);
        }
        if cancel.is_cancelled() {
            return Err(ExportError::Stopped);
        }
        let input = dir.join("%05d.png");
        let mut c = std::process::Command::new(ff);
        c.args(["-y", "-loglevel", "error", "-framerate", &fps.to_string(), "-i"]).arg(&input);
        match kind {
            Kind::Gif => c.args(["-vf", "split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=4", "-loop", "0", "-f", "gif"]),
            _ => c.args(["-vf", "scale=trunc(iw/2)*2:trunc(ih/2)*2", "-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "18", "-movflags", "+faststart", "-f", "mp4"]),
        };
        let o = c.arg(out).output()?;
        if !o.status.success() {
            return Err(ExportError::Ffmpeg(String::from_utf8_lossy(&o.stderr).lines().last().unwrap_or("").to_string()));
        }
        Ok(())
    }
    .await;
    let _ = std::fs::remove_dir_all(&dir);
    r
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
                let stop = move || c.is_cancelled();
                if deck.is_web() { html::web_html(deck, &tmp, &stop, false) } else { html::html(deck, &tmp, &stop) }.map_err(|e| if e.kind() == std::io::ErrorKind::Interrupted { ExportError::Stopped } else { e.into() })?;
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
            Kind::Mp4 | Kind::Gif => {
                let cap = capturer.ok_or(ExportError::NoChrome)?;
                let ff = find_ffmpeg().ok_or(ExportError::NoFfmpeg)?;
                motion(cap, &ff, kind, deck, &tmp, cancel, progress).await?;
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
