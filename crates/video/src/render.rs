//! Quay bộ slide thành video MP4 1080p bằng Chrome/Edge headless + đồng hồ ảo (`clock.js`) + `ffmpeg`.
//! Port trung thực `src/video/render.js`: chặn mọi kết nối Internet/LAN khi quay, giữ đúng hiệu ứng
//! CSS/WAAPI/SVG/video và không lệch tiếng nhờ căn mẫu PCM chính xác `frames * (48000 / 30)`.

use crate::plan::{SlidePlan, FPS};
use capture::{encode_component, Cancel};
use chromiumoxide::cdp::browser_protocol::emulation::{SetDeviceMetricsOverrideParams, SetFocusEmulationEnabledParams};
use chromiumoxide::cdp::browser_protocol::fetch::{
    self, ContinueRequestParams, EventRequestPaused, FailRequestParams, RequestPattern,
};
use chromiumoxide::cdp::browser_protocol::network::ErrorReason;
use chromiumoxide::cdp::browser_protocol::page::{
    AddScriptToEvaluateOnNewDocumentParams, CaptureScreenshotFormat, CaptureScreenshotParams,
    EventLoadEventFired, NavigateParams, Viewport,
};
use chromiumoxide::cdp::browser_protocol::target::CreateTargetParams;
use chromiumoxide::cdp::js_protocol::runtime::EvaluateParams;
use chromiumoxide::{Browser, BrowserConfig};
use futures::StreamExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncSeekExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::process::Command;

pub const SAMPLE_RATE: u32 = 48_000;
const CLOCK_JS: &str = include_str!("clock.js");
const HIDE_NOTES_CSS: &str = "<style data-hp>aside.notes{display:none!important}</style>";

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn no_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let _ = cmd;
}

/// Tìm `ffmpeg` trên máy: biến `OPENDECK_FFMPEG`/`HP_FFMPEG`, cạnh file chạy, `PATH`, hoặc thư mục chuẩn.
pub fn find_ffmpeg() -> Option<PathBuf> {
    let exe_name = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
    for env_key in ["OPENDECK_FFMPEG", "HP_FFMPEG"] {
        if let Some(p) = std::env::var_os(env_key).map(PathBuf::from) {
            if p.is_file() {
                return Some(p);
            }
        }
    }
    if let Ok(cur) = std::env::current_exe() {
        if let Some(dir) = cur.parent() {
            for cand in [dir.join(exe_name), dir.join("ffmpeg").join(exe_name)] {
                if cand.is_file() {
                    return Some(cand);
                }
            }
        }
    }
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            let p = dir.join(exe_name);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    #[cfg(unix)]
    for fixed in ["/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg", "/usr/bin/ffmpeg"] {
        let p = PathBuf::from(fixed);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

/// Chuyển file âm thanh bất kỳ (`.wav`, `.mp3`…) thành PCM 16-bit mono `48 kHz`.
pub async fn decode_pcm(ffmpeg: &Path, audio_file: &Path, cancel: &Cancel) -> Result<Vec<u8>, String> {
    if cancel.is_cancelled() {
        return Err("Đã dừng".into());
    }
    let mut cmd = Command::new(ffmpeg);
    no_window(&mut cmd);
    cmd.args(["-hide_banner", "-loglevel", "error", "-nostdin", "-y", "-i"])
        .arg(audio_file)
        .args(["-f", "s16le", "-ac", "1", "-ar", &SAMPLE_RATE.to_string(), "-"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::null());
    let child = cmd.spawn().map_err(|e| format!("Không chạy được ffmpeg: {e}"))?;
    let out = child.wait_with_output().await.map_err(|e| format!("ffmpeg lỗi: {e}"))?;
    if cancel.is_cancelled() {
        return Err("Đã dừng".into());
    }
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("ffmpeg giải mã âm thanh lỗi: {}", err.lines().last().unwrap_or("không rõ")));
    }
    Ok(out.stdout)
}

fn stage_html(w: u32, h: u32) -> String {
    format!(
        r#"<!doctype html><meta charset="utf-8"><style>html,body{{margin:0;background:#000;overflow:hidden}}iframe{{position:fixed;left:0;top:0;width:{w}px;height:{h}px;border:0;background:#fff}}
#sub{{position:fixed;left:8%;right:8%;bottom:{sub_b}px;z-index:9;text-align:center;pointer-events:none}}
#sub span{{display:inline-block;max-width:100%;white-space:pre-line;padding:.28em .7em;border-radius:.35em;background:rgba(10,12,16,.82);color:#fff;font:600 {sub_fs}px/1.35 "Be Vietnam Pro","Inter","Noto Sans","Segoe UI",system-ui,sans-serif}}</style>
<div id="sub"></div><script>
let cur=null,nu=null;const sleep=ms=>new Promise(r=>setTimeout(r,ms));
addEventListener('message',e=>{{if(nu&&e.source===nu.contentWindow&&e.data&&e.data.deck==='ready')nu._ready=true}});
const clock=f=>f&&f.contentWindow&&f.contentWindow.__hp;
async function hpLoad(url){{nu=document.createElement('iframe');nu.style.opacity=0;nu.src=url;const f=nu;
  await new Promise(r=>{{f.onload=r;setTimeout(r,15000);document.body.insertBefore(f,document.getElementById('sub'))}});
  const t0=performance.now();
  while(!f._ready&&performance.now()-t0<2500){{await sleep(16);if(!clock(f))break;if(performance.now()-t0>500){{if(!f._own)try{{f._own=/deck['"]?\s*:\s*['"]ready/.test(f.contentDocument.documentElement.innerHTML)||[...f.contentDocument.scripts].some(s=>s.src)}}catch{{}}if(!f._own)break;await clock(f).step(16)}}}}
  try{{await Promise.race([f.contentDocument.fonts.ready,sleep(3000)]);await Promise.race([Promise.all([...f.contentDocument.images].map(i=>i.decode().catch(()=>{{}}))),sleep(3000)])}}catch{{}}
  try{{f.contentWindow.postMessage({{deck:'play'}},'*')}}catch{{}}
  await sleep(30);if(clock(f))await clock(f).step(0)}}
async function hpFrame(dt,k,mode,sub){{let busy=false;
  if(nu){{const e=1-Math.pow(1-k,3),r=1-e;
    let op=k,tf='',cp='',fl='';
    if(k<1){{
      switch(mode){{
        case 'none': op=1;break;
        case 'fade-black': op=e;fl='brightness('+e+')';break;
        case 'slide': op=1;tf='translateX('+(r*100)+'%)';break;
        case 'slide-right': op=1;tf='translateX('+(-r*100)+'%)';break;
        case 'slide-up': op=1;tf='translateY('+(r*100)+'%)';break;
        case 'slide-down': op=1;tf='translateY('+(-r*100)+'%)';break;
        case 'push': op=1;tf='translateY('+(r*100)+'%)';break;
        case 'push-left': op=1;tf='translateX('+(r*100)+'%)';break;
        case 'cover': op=1;tf='translateX('+(r*100)+'%)';break;
        case 'zoom': op=e;tf='scale('+(1.12-.12*e)+')';break;
        case 'zoom-in': op=e;tf='scale('+(.82+.18*e)+')';break;
        case 'blur': op=e;tf='scale('+(1.03-.03*e)+')';fl='blur('+(22*r)+'px)';break;
        case 'wipe': op=1;cp='polygon(0 0,'+(125*e)+'% 0,'+(125*e-25)+'% 100%,-25% 100%)';break;
        case 'wipe-right': op=1;cp='inset(0 '+(r*100)+'% 0 0)';break;
        case 'wipe-up': op=1;cp='inset('+(r*100)+'% 0 0 0)';break;
        case 'iris': op=1;cp='circle('+(75*e)+'% at 50% 50%)';break;
        case 'curtain': op=1;cp='inset(0 '+(50*r)+'% 0 '+(50*r)+'%)';break;
        case 'flip-x': op=e;tf='perspective(1600px) rotateY('+(75*r)+'deg) scale('+(.92+.08*e)+')';break;
        case 'cube': op=.2+.8*e;tf='perspective(1800px) translateX('+(48*r)+'%) rotateY('+(55*r)+'deg) scale('+(.9+.1*e)+')';break;
        default: op=e;break;
      }}
    }}else{{op=1;}}
    nu.style.opacity=op;nu.style.transform=tf;nu.style.clipPath=cp;nu.style.filter=fl;
    if(k>=1){{if(cur)cur.remove();cur=nu;nu=null;cur.style.opacity=1;cur.style.transform='';cur.style.clipPath='';cur.style.filter=''}}busy=true}}
  const c=clock(nu||cur);if(c)busy=(await c.step(dt))||busy;
  const s=document.getElementById('sub');if((s._t||'')!==sub){{s._t=sub;s.textContent='';if(sub){{const x=document.createElement('span');x.textContent=sub;s.append(x)}}busy=true}}
  return busy}}
</script>"#,
        sub_b = (h as f64 * 0.035).round() as u32,
        sub_fs = (h as f64 * 0.03).round() as u32,
    )
}

struct StageServer {
    base: String,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for StageServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl StageServer {
    async fn start(root: &Path, size: (u32, u32)) -> std::io::Result<Self> {
        let real = std::fs::canonicalize(root)?;
        let token: String = (0..16).map(|_| format!("{:02x}", rand::random::<u8>())).collect();
        let ln = TcpListener::bind("127.0.0.1:0").await?;
        let port = ln.local_addr()?.port();
        let base = format!("http://127.0.0.1:{port}/{token}/");
        let st = Arc::new((real, format!("/{token}/"), format!("/{token}/d/"), stage_html(size.0, size.1)));
        let task = tokio::spawn(async move {
            loop {
                let Ok((sock, _)) = ln.accept().await else { continue };
                let st = st.clone();
                tokio::spawn(async move {
                    let _ = handle_http(sock, &st.0, &st.1, &st.2, &st.3).await;
                });
            }
        });
        Ok(Self { base, task })
    }

    fn url(&self, file: &str) -> String {
        let enc: Vec<String> = file.split('/').map(encode_component).collect();
        format!("{}d/{}", self.base, enc.join("/"))
    }
}

async fn handle_http(sock: TcpStream, real: &Path, root_path: &str, deck_prefix: &str, stage: &str) -> std::io::Result<()> {
    let mut r = BufReader::new(sock);
    let mut line = String::new();
    r.read_line(&mut line).await?;
    let mut range = None;
    loop {
        let mut h = String::new();
        if r.read_line(&mut h).await? == 0 || h == "\r\n" || h == "\n" {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            if k.eq_ignore_ascii_case("range") {
                range = Some(v.trim().to_string());
            }
        }
    }
    let mut sock = r.into_inner();
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("");
    let path = target.split(['?', '#']).next().unwrap_or("");
    if method == "GET" && path == root_path {
        let hdr = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
            stage.len()
        );
        sock.write_all(hdr.as_bytes()).await?;
        sock.write_all(stage.as_bytes()).await?;
        return Ok(());
    }
    let file = if method == "GET" || method == "HEAD" {
        path.strip_prefix(deck_prefix).and_then(|rest| {
            let f = deck::resolve(real, rest)?;
            let c = std::fs::canonicalize(&f).ok()?;
            (c.starts_with(real) && c.is_file()).then_some(c)
        })
    } else {
        None
    };
    let Some(f) = file else {
        return sock.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await;
    };
    let ty = deck::mime(&f);
    if ty.starts_with("text/html") {
        let raw = tokio::fs::read(&f).await?;
        let text = String::from_utf8_lossy(&raw);
        let lower = text.to_ascii_lowercase();
        let body = match lower.find("</head>") {
            Some(i) => format!("{}{HIDE_NOTES_CSS}{}", &text[..i], &text[i..]),
            None => format!("{HIDE_NOTES_CSS}{text}"),
        };
        let hdr = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: {ty}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
            body.len()
        );
        sock.write_all(hdr.as_bytes()).await?;
        if method != "HEAD" {
            sock.write_all(body.as_bytes()).await?;
        }
        return Ok(());
    }
    let meta = tokio::fs::metadata(&f).await?;
    let size = meta.len();
    let (mut start, mut end, partial) = (0u64, size.saturating_sub(1), false);
    if let Some(rng) = range.and_then(|s| s.strip_prefix("bytes=").map(str::to_string)) {
        if let Some((a, b)) = rng.split_once('-') {
            if let Ok(s0) = a.trim().parse::<u64>() {
                if s0 < size {
                    let e0 = b.trim().parse::<u64>().ok().map(|v| v.min(size - 1)).unwrap_or(size - 1);
                    if e0 >= s0 {
                        start = s0;
                        end = e0;
                        return send_slice(&mut sock, &f, ty, size, start, end, true, method == "HEAD").await;
                    }
                }
            }
        }
    }
    send_slice(&mut sock, &f, ty, size, start, end, partial, method == "HEAD").await
}

#[allow(clippy::too_many_arguments)]
async fn send_slice(
    sock: &mut TcpStream,
    f: &Path,
    ty: &str,
    total: u64,
    start: u64,
    end: u64,
    partial: bool,
    head: bool,
) -> std::io::Result<()> {
    let len = if total == 0 { 0 } else { end - start + 1 };
    let hdr = if partial {
        format!(
            "HTTP/1.1 206 Partial Content\r\nContent-Type: {ty}\r\nContent-Length: {len}\r\nAccept-Ranges: bytes\r\nContent-Range: bytes {start}-{end}/{total}\r\nConnection: close\r\n\r\n"
        )
    } else {
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: {ty}\r\nContent-Length: {len}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n"
        )
    };
    sock.write_all(hdr.as_bytes()).await?;
    if head || len == 0 {
        return Ok(());
    }
    let mut file = tokio::fs::File::open(f).await?;
    file.seek(std::io::SeekFrom::Start(start)).await?;
    let mut limited = file.take(len);
    tokio::io::copy(&mut limited, sock).await?;
    Ok(())
}

pub struct RenderSlide {
    pub file: String,
    pub transition: String,
    pub transition_duration: Option<f64>,
    pub pcm: Option<Vec<u8>>,
}

pub struct RenderOpts<'a> {
    pub ffmpeg: &'a Path,
    pub root: &'a Path,
    pub size: (u32, u32),
    pub slides: &'a [RenderSlide],
    pub plan: &'a [SlidePlan],
    pub subtitles: bool,
    pub out_mp4: &'a Path,
    pub poster_jpg: Option<&'a Path>,
    pub cancel: &'a Cancel,
}

/// Kết xuất toàn bộ slide theo [`SlidePlan`] thành file MP4 (H.264 `yuv420p` bt709 + AAC 160k + `faststart`).
pub async fn render_video<F>(opts: RenderOpts<'_>, on_progress: F) -> Result<(), String>
where
    F: Fn(f64) + Send + Sync,
{
    let chrome_exe = capture::pick_working_chrome().await.map_err(|e| format!("Không tìm thấy Chrome hay Edge chụp được slide: {e}"))?;
    let (w, h) = opts.size;
    let k = (1920.0 / w.max(h) as f64).min(1.0);
    let ow = (((w as f64 * k) / 2.0).round() as u32 * 2).max(2);
    let oh = (((h as f64 * k) / 2.0).round() as u32 * 2).max(2);

    // Ghi luồng âm thanh PCM căn chính xác từng khung hình
    let pcm_path = opts.out_mp4.with_extension("mp4.pcm");
    {
        let mut f = std::fs::File::create(&pcm_path).map_err(|e| format!("Không tạo được file PCM tạm: {e}"))?;
        use std::io::Write;
        for (p, s) in opts.plan.iter().zip(opts.slides.iter()) {
            let seg_bytes = (p.frames as usize) * (SAMPLE_RATE as usize / FPS as usize) * 2;
            let mut seg = vec![0u8; seg_bytes];
            if let Some(v) = &s.pcm {
                let offset = ((p.voice_at * SAMPLE_RATE as f64).round() as usize) * 2;
                if offset < seg.len() {
                    let take = v.len().min(seg.len() - offset);
                    seg[offset..offset + take].copy_from_slice(&v[..take]);
                }
            }
            f.write_all(&seg).map_err(|e| format!("Ghi PCM lỗi: {e}"))?;
        }
    }

    let total_frames: u64 = opts.plan.iter().map(|p| p.frames as u64).sum::<u64>().max(1);
    let srv = StageServer::start(opts.root, opts.size).await.map_err(|e| e.to_string())?;

    let profile_dir = std::env::temp_dir().join(format!("opendeck-vid-chrome-{}-{:08x}", std::process::id(), rand::random::<u32>()));
    std::fs::create_dir_all(&profile_dir).map_err(|e| e.to_string())?;

    let res: Result<(), String> = async {
        let cfg = BrowserConfig::builder()
            .chrome_executable(&chrome_exe)
            .new_headless_mode()
            .user_data_dir(&profile_dir)
            .viewport(None)
            .launch_timeout(Duration::from_secs(30))
            .request_timeout(Duration::from_secs(30))
            .arg(("autoplay-policy", "no-user-gesture-required"))
            .arg("disable-gpu-sandbox")
            .arg("no-default-browser-check")
            .build()
            .map_err(|e| format!("Cấu hình Chrome lỗi: {e}"))?;
        let (mut browser, mut handler) = Browser::launch(cfg).await.map_err(|e| format!("Không mở được Chrome: {e}"))?;
        if let Some(err) = browser.get_mut_child().and_then(|c| c.stderr.take()) {
            let mut e = err.into_inner();
            tokio::spawn(async move {
                let _ = tokio::io::copy(&mut e, &mut tokio::io::sink()).await;
            });
        }
        let htask = tokio::spawn(async move { while handler.next().await.is_some() {} });

        let target = CreateTargetParams::builder().url("about:blank").new_window(true).build().map_err(|e| e.to_string())?;
        let page = browser.new_page(target).await.map_err(|e| e.to_string())?;
        page.execute(SetDeviceMetricsOverrideParams::new(w as i64, h as i64, 1.0, false)).await.map_err(|e| e.to_string())?;
        page.execute(SetFocusEmulationEnabledParams::new(true)).await.map_err(|e| e.to_string())?;
        page.execute(AddScriptToEvaluateOnNewDocumentParams::new(CLOCK_JS)).await.map_err(|e| e.to_string())?;

        // Chỉ cho tải tài nguyên từ chính bộ slide
        let mut paused = page.event_listener::<EventRequestPaused>().await.map_err(|e| e.to_string())?;
        let pg_guard = page.clone();
        let base_allow = srv.base.clone();
        let guard_task = tokio::spawn(async move {
            while let Some(ev) = paused.next().await {
                if ev.request.url.starts_with(&base_allow) {
                    let _ = pg_guard.execute(ContinueRequestParams::new(ev.request_id.clone())).await;
                } else {
                    let _ = pg_guard.execute(FailRequestParams::new(ev.request_id.clone(), ErrorReason::BlockedByClient)).await;
                }
            }
        });
        page.execute(fetch::EnableParams::builder().pattern(RequestPattern::builder().url_pattern("*").build()).build())
            .await
            .map_err(|e| e.to_string())?;

        let mut loaded = page.event_listener::<EventLoadEventFired>().await.map_err(|e| e.to_string())?;
        page.execute(NavigateParams::new(&srv.base)).await.map_err(|e| e.to_string())?;
        let _ = tokio::time::timeout(Duration::from_secs(10), loaded.next()).await;

        let has_voice = opts.slides.iter().any(|s| s.pcm.is_some());
        let mut ff = Command::new(opts.ffmpeg);
        no_window(&mut ff);
        ff.args([
            "-hide_banner", "-loglevel", "error", "-nostdin", "-y",
            "-f", "image2pipe", "-framerate", &FPS.to_string(), "-c:v", "mjpeg", "-i", "-",
            "-f", "s16le", "-ar", &SAMPLE_RATE.to_string(), "-ac", "1", "-i",
        ])
        .arg(&pcm_path)
        .args([
            "-vf", &format!("scale={ow}:{oh}:flags=lanczos:in_range=full:out_range=tv:out_color_matrix=bt709,format=yuv420p"),
            "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv",
            "-c:v", "libx264", "-preset", "veryfast", "-crf", "19",
        ]);
        if has_voice {
            ff.args(["-af", "loudnorm=I=-16:TP=-1.5:LRA=11"]);
        }
        ff.args(["-ar", &SAMPLE_RATE.to_string(), "-c:a", "aac", "-b:a", "160k", "-movflags", "+faststart", "-f", "mp4"])
            .arg(opts.out_mp4)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());

        let mut child = ff.spawn().map_err(|e| format!("Không chạy được ffmpeg: {e}"))?;
        let mut stdin = child.stdin.take().ok_or_else(|| "Không mở được stdin của ffmpeg.".to_string())?;
        let stderr_handle = child.stderr.take().map(|mut s| {
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let _ = s.read_to_end(&mut buf).await;
                String::from_utf8_lossy(&buf).into_owned()
            })
        });

        let shot_params = CaptureScreenshotParams::builder()
            .format(CaptureScreenshotFormat::Jpeg)
            .quality(90)
            .clip(Viewport { x: 0.0, y: 0.0, width: w as f64, height: h as f64, scale: 1.0 })
            .build();

        let mut last_jpeg: Vec<u8> = Vec::new();
        let mut done_frames: u64 = 0;

        let loop_res: Result<(), String> = async {
            for (i, (p, s)) in opts.plan.iter().zip(opts.slides.iter()).enumerate() {
                if opts.cancel.is_cancelled() {
                    return Err("Đã dừng".into());
                }
                let mode = if s.transition.is_empty() { "fade" } else { s.transition.as_str() };
                let default_dur = if mode == "fade" { 0.45 } else { 0.6 };
                let dur = s.transition_duration.filter(|d| *d > 0.0).unwrap_or(default_dur);
                let tf = if i == 0 || mode == "none" {
                    1u32
                } else {
                    p.frames.min(((dur * FPS as f64).round() as u32).max(2))
                };

                let load_js = format!("hpLoad({})", serde_json::to_string(&srv.url(&s.file)).unwrap_or_default());
                let ev = EvaluateParams::builder().expression(load_js).await_promise(true).return_by_value(true).build().map_err(|e| e.to_string())?;
                page.execute(ev).await.map_err(|e| format!("Nạp slide {} lỗi: {e}", i + 1))?;

                for f in 0..p.frames {
                    if opts.cancel.is_cancelled() {
                        return Err("Đã dừng".into());
                    }
                    let t = f as f64 / FPS as f64;
                    let sub = if opts.subtitles {
                        p.cues.iter().find(|c| t >= c.from && t < c.to).map(|c| c.text.as_str()).unwrap_or("")
                    } else {
                        ""
                    };
                    let dt = if f == 0 { 0.0 } else { 1000.0 / FPS as f64 };
                    let k_tr = ((f + 1) as f64 / tf as f64).min(1.0);
                    let frame_js = format!(
                        "hpFrame({dt},{k_tr},{},{})",
                        serde_json::to_string(mode).unwrap_or_default(),
                        serde_json::to_string(sub).unwrap_or_default(),
                    );
                    let ev = EvaluateParams::builder().expression(frame_js).await_promise(true).return_by_value(true).build().map_err(|e| e.to_string())?;
                    let r = page.execute(ev).await.map_err(|e| e.to_string())?;
                    let busy = r.result.result.value.as_ref().and_then(|v| v.as_bool()).unwrap_or(true);
                    if busy || last_jpeg.is_empty() || f < 4 {
                        last_jpeg = page.screenshot(shot_params.clone()).await.map_err(|e| format!("Chụp khung hình lỗi: {e}"))?;
                    }
                    stdin.write_all(&last_jpeg).await.map_err(|e| format!("Ghi khung hình sang ffmpeg lỗi: {e}"))?;
                    if i == 0 && f == (p.frames.saturating_sub(1)).min(80) {
                        if let Some(poster) = opts.poster_jpg {
                            let _ = std::fs::write(poster, &last_jpeg);
                        }
                    }
                    done_frames += 1;
                    if done_frames % 10 == 0 || done_frames == total_frames {
                        on_progress(done_frames as f64 / total_frames as f64);
                    }
                }
            }
            Ok(())
        }
        .await;

        drop(stdin);
        let status = if loop_res.is_ok() {
            child.wait().await.map_err(|e| format!("ffmpeg lỗi: {e}"))?
        } else {
            let _ = child.kill().await;
            let _ = child.wait().await;
            guard_task.abort();
            let _ = browser.close().await;
            htask.abort();
            return loop_res;
        };
        guard_task.abort();
        let _ = browser.close().await;
        htask.abort();
        if !status.success() {
            let err = match stderr_handle {
                Some(h) => h.await.unwrap_or_default(),
                None => String::new(),
            };
            return Err(format!("ffmpeg xuất video lỗi: {}", err.lines().last().unwrap_or("không rõ")));
        }
        Ok(())
    }
    .await;

    let _ = std::fs::remove_file(&pcm_path);
    let _ = std::fs::remove_dir_all(&profile_dir);
    res
}

/// Kiểm thử khói `ffmpeg`: tạo nhanh file MP4 1 giây từ 30 khung đen (dùng trong unit test).
#[cfg(test)]
pub async fn smoke_encode_black_mp4(ffmpeg: &Path, out: &Path) -> Result<(), String> {
    let mut cmd = Command::new(ffmpeg);
    no_window(&mut cmd);
    cmd.args([
        "-hide_banner", "-loglevel", "error", "-nostdin", "-y",
        "-f", "lavfi", "-i", "color=c=black:s=320x180:r=30:d=0.5",
        "-f", "lavfi", "-i", "anullsrc=r=48000:cl=mono",
        "-t", "0.5", "-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p",
        "-c:a", "aac", "-shortest", "-movflags", "+faststart",
    ])
    .arg(out);
    let st = cmd.status().await.map_err(|e| e.to_string())?;
    if !st.success() {
        return Err(format!("ffmpeg smoke exit={st}"));
    }
    Ok(())
}
