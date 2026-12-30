//! Dịch vụ tạo & quản lý video thuyết trình (port `src/video/service.js`).
//! Tương thích 100% cấu trúc `<videosDir>/<12-hex-id>/meta.json` của bản Electron để `library::videos()` đọc thẳng.

use crate::blaze::{chunks, BlazeClient, DEFAULT_VOICE, MAX_CHUNK};
use crate::plan::{build_plan_with_subs, format_extra_vtt, format_vtt, PlanInput};
use crate::render::{decode_pcm, find_ffmpeg, render_video, RenderOpts, RenderSlide, SAMPLE_RATE};
use capture::Cancel;
use deck::Deck;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_SCRIPT_CHARS: usize = 6000;

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Một gói phụ đề ngôn ngữ bổ sung xuất kèm (`phu-de-<lang>.vtt`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExtraSubtitle {
    pub lang: String,
    pub slides: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlideScript {
    pub file: String,
    pub title: String,
    pub text: String,
    /// Phụ đề ghi đè (ví dụ song ngữ 2 dòng `dòng1\ndòng2` hoặc phụ đề cho video không tiếng).
    #[serde(default)]
    pub sub_text: String,
    #[serde(default)]
    pub transition: String,
    #[serde(default, rename = "transitionDuration")]
    pub transition_duration: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoMeta {
    pub id: String,
    pub title: String,
    pub deck_title: String,
    pub deck_path: String,
    pub root: String,
    pub size: [u32; 2],
    pub voice: String,
    pub speed: f64,
    pub subtitles: bool,
    /// Mã ngôn ngữ áp từ `i18n/<lang>.json` (rỗng = giữ ngôn ngữ gốc của bộ slide).
    #[serde(default)]
    pub lang: String,
    /// Các ngôn ngữ phụ đề WebVTT bổ sung xuất kèm.
    #[serde(default)]
    pub extra_vtts: Vec<ExtraSubtitle>,
    pub slides: Vec<SlideScript>,
    pub status: String, // "wait" | "run" | "done" | "error"
    pub progress: f64,
    #[serde(default)]
    pub stage: String,
    #[serde(default)]
    pub error: String,
    pub created_at: u64,
    #[serde(default)]
    pub done_at: u64,
    #[serde(default)]
    pub duration: f64,
    #[serde(default)]
    pub bytes: u64,
    #[serde(default)]
    pub has_poster: bool,
}

#[derive(Debug, Clone)]
pub struct CreateVideoReq {
    pub title: String,
    pub voice: String,
    pub speed: f64,
    pub subtitles: bool,
    pub lang: String,
    pub extra_vtts: Vec<ExtraSubtitle>,
    pub slides: Vec<SlideScript>,
}

#[derive(Debug, Clone)]
pub enum VideoEvent {
    Updated(VideoMeta),
    Removed(String),
}

pub struct VideoService {
    videos_dir: PathBuf,
    pub blaze: Arc<BlazeClient>,
    jobs: Mutex<HashMap<String, Cancel>>,
    queue: Arc<tokio::sync::Mutex<()>>,
}

fn copy_dir_skip_backup(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == ".hp-backup" {
            continue;
        }
        let ft = entry.file_type()?;
        if ft.is_symlink() {
            continue;
        }
        let from = entry.path();
        let to = dst.join(name);
        if ft.is_dir() {
            copy_dir_skip_backup(&from, &to)?;
        } else if ft.is_file() {
            std::fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

fn valid_id(id: &str) -> bool {
    id.len() == 12 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

impl VideoService {
    pub fn new(data_dir: &Path, videos_dir: &Path) -> Arc<Self> {
        let svc = Arc::new(Self {
            videos_dir: videos_dir.to_path_buf(),
            blaze: Arc::new(BlazeClient::new(data_dir)),
            jobs: Mutex::new(HashMap::new()),
            queue: Arc::new(tokio::sync::Mutex::new(())),
        });
        // Đánh dấu các tác vụ còn dang dở từ lần chạy trước
        if let Ok(rd) = std::fs::read_dir(&svc.videos_dir) {
            for e in rd.flatten() {
                let id = e.file_name().to_string_lossy().into_owned();
                if let Ok(mut m) = svc.load_meta(&id) {
                    if m.status == "run" || m.status == "wait" {
                        m.status = "error".into();
                        m.error = "App đã tắt khi đang làm video này. Bấm “Làm lại”.".into();
                        let _ = svc.save_meta(&m);
                    }
                }
            }
        }
        svc
    }

    pub fn dir_of(&self, id: &str) -> Result<PathBuf, String> {
        if !valid_id(id) {
            return Err("Mã video không hợp lệ.".into());
        }
        Ok(self.videos_dir.join(id))
    }

    pub fn load_meta(&self, id: &str) -> Result<VideoMeta, String> {
        let path = self.dir_of(id)?.join("meta.json");
        let raw = std::fs::read_to_string(path).map_err(|_| "Không tìm thấy video này.".to_string())?;
        serde_json::from_str(&raw).map_err(|e| format!("meta.json lỗi: {e}"))
    }

    pub fn save_meta(&self, m: &VideoMeta) -> Result<(), String> {
        let dir = self.dir_of(&m.id)?;
        if !dir.is_dir() {
            return Ok(());
        }
        let tmp = dir.join("meta.json.tmp");
        let data = serde_json::to_vec_pretty(m).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, data).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, dir.join("meta.json")).map_err(|e| e.to_string())
    }

    /// Huỷ toàn bộ tác vụ xuất video đang chạy (khi người dùng đóng ứng dụng).
    pub fn cancel_all(&self) {
        if let Ok(g) = self.jobs.lock() {
            for c in g.values() {
                c.cancel();
            }
        }
    }

    /// Tạo job mới và xếp hàng kết xuất nền. Chế độ không lời đọc (tất cả `text` rỗng) không cần khoá Blaze TTS.
    pub fn start_create(
        self: &Arc<Self>,
        deck: &Deck,
        deck_path: &Path,
        req: CreateVideoReq,
        on_event: impl Fn(VideoEvent) + Send + Sync + 'static,
    ) -> Result<VideoMeta, String> {
        let ffmpeg = find_ffmpeg().ok_or_else(|| "Máy này chưa có ffmpeg. Trên Windows cài qua `winget install Gyan.FFmpeg`.".to_string())?;
        if req.slides.is_empty() {
            return Err("Chọn ít nhất một slide để tạo video.".into());
        }
        let need_tts = req.slides.iter().any(|s| !s.text.trim().is_empty());
        if need_tts && self.blaze.key().is_none() {
            return Err("Chưa có khoá Blaze TTS (hoặc để trống lời đọc để xuất video không tiếng).".into());
        }
        let active = self.jobs.lock().map(|g| g.len()).unwrap_or(0);
        if active >= 5 {
            return Err("Đang có 5 video chờ làm. Chờ bớt rồi thử lại.".into());
        }

        let slides: Vec<SlideScript> = req
            .slides
            .into_iter()
            .take(300)
            .map(|mut s| {
                s.text = s.text.replace('\r', "").trim().chars().take(MAX_SCRIPT_CHARS).collect();
                s
            })
            .collect();
        let id = format!("{:012x}", rand::random::<u64>() & 0x0000_ffff_ffff_ffff);
        let title = {
            let t = req.title.trim();
            if t.is_empty() { deck.title.clone() } else { t.chars().take(120).collect() }
        };
        let voice = if req.voice.trim().is_empty() { DEFAULT_VOICE.into() } else { req.voice.trim().chars().take(80).collect() };
        let meta = VideoMeta {
            id,
            title,
            deck_title: deck.title.clone(),
            deck_path: deck_path.to_string_lossy().into_owned(),
            root: deck.root.to_string_lossy().into_owned(),
            size: [deck.size.0, deck.size.1],
            voice,
            speed: req.speed.clamp(0.6, 1.5),
            subtitles: req.subtitles,
            lang: req.lang.trim().to_string(),
            extra_vtts: req.extra_vtts,
            slides,
            status: "wait".into(),
            progress: 0.0,
            stage: "Đang chờ lượt…".into(),
            error: String::new(),
            created_at: now_ms(),
            done_at: 0,
            duration: 0.0,
            bytes: 0,
            has_poster: false,
        };
        self.spawn_job(meta, ffmpeg, Arc::new(on_event))
    }

    pub fn retry(self: &Arc<Self>, id: &str, on_event: impl Fn(VideoEvent) + Send + Sync + 'static) -> Result<VideoMeta, String> {
        if self.jobs.lock().map(|g| g.contains_key(id)).unwrap_or(false) {
            return Err("Video này đang được làm.".into());
        }
        let ffmpeg = find_ffmpeg().ok_or_else(|| "Máy này chưa có ffmpeg.".to_string())?;
        let mut meta = self.load_meta(id)?;
        meta.status = "wait".into();
        meta.progress = 0.0;
        meta.stage = "Đang chờ lượt…".into();
        meta.error.clear();
        self.spawn_job(meta, ffmpeg, Arc::new(on_event))
    }

    pub fn cancel(&self, id: &str) {
        if let Ok(g) = self.jobs.lock() {
            if let Some(c) = g.get(id) {
                c.cancel();
            }
        }
    }

    pub fn remove(&self, id: &str, on_event: impl Fn(VideoEvent)) -> Result<(), String> {
        self.cancel(id);
        let dir = self.dir_of(id)?;
        if dir.exists() {
            let _ = std::fs::remove_dir_all(&dir);
        }
        on_event(VideoEvent::Removed(id.to_string()));
        Ok(())
    }

    fn spawn_job(
        self: &Arc<Self>,
        meta: VideoMeta,
        ffmpeg: PathBuf,
        on_event: Arc<dyn Fn(VideoEvent) + Send + Sync>,
    ) -> Result<VideoMeta, String> {
        let root = PathBuf::from(&meta.root);
        if !root.is_dir() {
            return Err("Không tìm thấy thư mục bộ slide gốc.".into());
        }
        let dir = self.dir_of(&meta.id)?;
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let snap = std::env::temp_dir().join(format!("opendeck-vid-snap-{}", meta.id));
        let _ = std::fs::remove_dir_all(&snap);
        copy_dir_skip_backup(&root, &snap).map_err(|e| format!("Sao lưu bộ slide tạm lỗi: {e}"))?;
        self.save_meta(&meta)?;

        let cancel = Cancel::new();
        if let Ok(mut g) = self.jobs.lock() {
            g.insert(meta.id.clone(), cancel.clone());
        }
        on_event(VideoEvent::Updated(meta.clone()));

        let svc = self.clone();
        let out_meta = meta.clone();
        let mut work_meta = meta;
        tokio::spawn(async move {
            let _guard = svc.queue.lock().await;
            let tmp_mp4 = std::env::temp_dir().join(format!("opendeck-vid-{}.mp4", work_meta.id));
            let res: Result<(), String> = async {
                // Nếu chọn ngôn ngữ i18n, áp bản dịch lên bản sao tạm (tuyệt đối không sửa bộ slide gốc)
                if !work_meta.lang.is_empty() {
                    if let Some(tr) = edit::i18n::load_lang(&snap, &work_meta.lang) {
                        for s in &work_meta.slides {
                            if let Some(st) = tr.slides.get(&s.file) {
                                let p_slide = snap.join(&s.file);
                                if let Ok(raw_html) = std::fs::read_to_string(&p_slide) {
                                    let (translated, applied, _) = edit::i18n::apply_translation_to_html(&raw_html, &s.file, Some(&s.title), st);
                                    if applied > 0 {
                                        let _ = std::fs::write(&p_slide, translated);
                                    }
                                }
                            }
                        }
                    }
                }
                let mut render_slides = Vec::with_capacity(work_meta.slides.len());
                let mut plan_inputs = Vec::with_capacity(work_meta.slides.len());
                let n = work_meta.slides.len().max(1);
                for (i, s) in work_meta.slides.iter().enumerate() {
                    if cancel.is_cancelled() {
                        return Err("Đã dừng".into());
                    }
                    work_meta.status = "run".into();
                    work_meta.progress = 0.25 * (i as f64 / n as f64);
                    work_meta.stage = format!("Đọc lời slide {}/{n}", i + 1);
                    let _ = svc.save_meta(&work_meta);
                    on_event(VideoEvent::Updated(work_meta.clone()));

                    let mut pcm_all: Vec<u8> = Vec::new();
                    for part in chunks(&s.text, MAX_CHUNK) {
                        if !pcm_all.is_empty() {
                            // nghỉ 0,3s giữa hai đoạn dài
                            pcm_all.resize(pcm_all.len() + (SAMPLE_RATE as usize * 3 / 10) * 2, 0);
                        }
                        let wav = svc.blaze.say(&part, &work_meta.voice, work_meta.speed, &cancel).await?;
                        let pcm = decode_pcm(&ffmpeg, &wav, &cancel).await?;
                        pcm_all.extend_from_slice(&pcm);
                    }
                    let audio_secs = if pcm_all.is_empty() {
                        0.0
                    } else {
                        pcm_all.len() as f64 / 2.0 / SAMPLE_RATE as f64
                    };
                    plan_inputs.push(PlanInput { text: s.text.clone(), audio_secs });
                    render_slides.push(RenderSlide {
                        file: s.file.clone(),
                        transition: s.transition.clone(),
                        transition_duration: s.transition_duration,
                        pcm: (!pcm_all.is_empty()).then_some(pcm_all),
                    });
                }

                let sub_overrides: Vec<Option<String>> = work_meta
                    .slides
                    .iter()
                    .map(|s| (!s.sub_text.trim().is_empty()).then(|| s.sub_text.clone()))
                    .collect();
                let plan = build_plan_with_subs(&plan_inputs, &sub_overrides);
                let poster_path = dir.join("poster.jpg");
                let last_emit = Mutex::new(std::time::Instant::now());
                let meta_prog = Mutex::new(work_meta.clone());
                let ev_cb = on_event.clone();
                let svc_cb = svc.clone();
                render_video(
                    RenderOpts {
                        ffmpeg: &ffmpeg,
                        root: &snap,
                        size: (work_meta.size[0], work_meta.size[1]),
                        slides: &render_slides,
                        plan: &plan,
                        subtitles: work_meta.subtitles,
                        out_mp4: &tmp_mp4,
                        poster_jpg: Some(&poster_path),
                        cancel: &cancel,
                    },
                    |p| {
                        let mut t = last_emit.lock().unwrap();
                        if t.elapsed().as_millis() < 450 && p < 1.0 {
                            return;
                        }
                        *t = std::time::Instant::now();
                        let mut m = meta_prog.lock().unwrap();
                        m.progress = 0.25 + 0.74 * p;
                        m.stage = format!("Quay slide ({:.0}%)", p * 100.0);
                        let _ = svc_cb.save_meta(&m);
                        ev_cb(VideoEvent::Updated(m.clone()));
                    },
                )
                .await?;

                let dst_tmp = dir.join("video.mp4.tmp");
                std::fs::copy(&tmp_mp4, &dst_tmp).map_err(|e| e.to_string())?;
                std::fs::rename(&dst_tmp, dir.join("video.mp4")).map_err(|e| e.to_string())?;
                std::fs::write(dir.join("phu-de.vtt"), format_vtt(&plan)).map_err(|e| e.to_string())?;
                for ex in &work_meta.extra_vtts {
                    if let Some(code) = edit::i18n::sanitize_lang_code(&ex.lang) {
                        let _ = std::fs::write(dir.join(format!("phu-de-{code}.vtt")), format_extra_vtt(&plan, &ex.slides));
                    }
                }
                work_meta.duration = plan.iter().map(|p| p.dur).sum();
                work_meta.bytes = std::fs::metadata(dir.join("video.mp4")).map(|m| m.len()).unwrap_or(0);
                work_meta.has_poster = poster_path.is_file();
                work_meta.done_at = now_ms();
                work_meta.progress = 1.0;
                work_meta.stage.clear();
                work_meta.status = "done".into();
                Ok(())
            }
            .await;

            if let Err(e) = res {
                work_meta.status = "error".into();
                work_meta.error = e;
                work_meta.progress = 0.0;
                work_meta.stage.clear();
            }
            let _ = svc.save_meta(&work_meta);
            on_event(VideoEvent::Updated(work_meta.clone()));
            if let Ok(mut g) = svc.jobs.lock() {
                g.remove(&work_meta.id);
            }
            let _ = std::fs::remove_file(&tmp_mp4);
            let _ = std::fs::remove_dir_all(&snap);
        });

        Ok(out_meta)
    }
}
