//! Chụp slide bằng Chrome/Chromium chạy ẩn (headless), thay cho cửa sổ ẩn của Electron:
//! ảnh thu nhỏ (src/main.js makeThumbsNow), ảnh cho trợ lý AI (aiShoot), và chụp để xuất file
//! (src/export/service.js `capture`, chữ đọc bằng src/export/extract.js).
//!
//! Cách đưa file bộ slide cho Chrome: một máy chủ HTTP tạm trên 127.0.0.1, cổng ngẫu nhiên, đường dẫn
//! có mã bí mật, chỉ phục vụ file nằm trong thư mục bộ (qua `deck::resolve` + kiểm tra đường dẫn thật).
//! Mỗi trang còn bật `Fetch` (chặn yêu cầu) như `openStage` bản gốc: chỉ cho tải từ máy chủ đó,
//! mọi địa chỉ khác (Internet, mạng nội bộ, cổng khác trên máy) đều bị chặn.

mod chrome;
mod server;
mod web;

pub use chrome::{find_chrome, find_chromes};
pub use server::{encode_component, DeckServer};
pub use web::{ip_public, PublicGuard, WebTab, UA};

use chromiumoxide::cdp::browser_protocol::emulation::{SetDeviceMetricsOverrideParams, SetFocusEmulationEnabledParams};
use chromiumoxide::cdp::browser_protocol::target::CreateTargetParams;
use chromiumoxide::cdp::browser_protocol::fetch::{self, ContinueRequestParams, EventRequestPaused, FailRequestParams, RequestPattern};
use chromiumoxide::cdp::browser_protocol::network::ErrorReason;
use chromiumoxide::cdp::browser_protocol::page::{CaptureScreenshotFormat, CaptureScreenshotParams, EventLoadEventFired, NavigateParams, Viewport};
use chromiumoxide::cdp::js_protocol::runtime::EvaluateParams;
use chromiumoxide::handler::HandlerConfig;
use chromiumoxide::{Browser, Page};
use deck::Deck;
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};
use tokio::task::JoinHandle;

static VERIFIED_BROWSERS: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
static BROKEN_BROWSERS: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
static ACTIVE_PROFILES: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();

fn verified_set() -> &'static Mutex<HashSet<PathBuf>> {
    VERIFIED_BROWSERS.get_or_init(|| Mutex::new(HashSet::new()))
}
fn broken_set() -> &'static Mutex<HashSet<PathBuf>> {
    BROKEN_BROWSERS.get_or_init(|| Mutex::new(HashSet::new()))
}
fn active_profiles() -> &'static Mutex<HashSet<PathBuf>> {
    ACTIVE_PROFILES.get_or_init(|| Mutex::new(HashSet::new()))
}

fn register_active_profile(dir: &Path) {
    active_profiles().lock().unwrap().insert(dir.to_path_buf());
}

fn unregister_active_profile(dir: &Path) {
    active_profiles().lock().unwrap().remove(dir);
}

fn profile_key(name: &str) -> String {
    if cfg!(windows) { name.to_ascii_lowercase() } else { name.to_string() }
}

/// Kết quả dọn các tiến trình Chrome/Edge ẩn và thư mục hồ sơ tạm mồ côi do OpenDeck tạo ra.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CleanupReport {
    pub killed_pids: usize,
    pub removed_dirs: usize,
}

pub(crate) fn is_opendeck_profile_name(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    low.starts_with("opendeck-chrome-") || low.starts_with("opendeck-vid-chrome-")
}

pub(crate) fn extract_owner_pid(name: &str) -> Option<u32> {
    let low = name.to_ascii_lowercase();
    let rest = low
        .strip_prefix("opendeck-vid-chrome-")
        .or_else(|| low.strip_prefix("opendeck-chrome-"))?;
    let pid_str = rest.split('-').next()?;
    let pid: u32 = pid_str.parse().ok()?;
    if pid > 0 { Some(pid) } else { None }
}

#[cfg_attr(not(unix), allow(dead_code))]
pub(crate) fn extract_opendeck_profile_from_cmdline(cmdline: &str) -> Option<String> {
    let low = cmdline.to_ascii_lowercase();
    let mut search_from = 0;
    while let Some(rel) = low[search_from..].find("--user-data-dir=") {
        let start = search_from + rel + "--user-data-dir=".len();
        let rest = &cmdline[start..];
        let value = if let Some(after_q) = rest.strip_prefix('"') {
            after_q.split('"').next().unwrap_or("")
        } else {
            rest.split_whitespace().next().unwrap_or("")
        };
        for seg in value.split(['/', '\\']) {
            let seg = seg.trim_matches('"');
            if is_opendeck_profile_name(seg) {
                return Some(seg.to_string());
            }
        }
        search_from = start;
    }
    None
}

#[cfg_attr(not(unix), allow(dead_code))]
pub(crate) fn is_chromium_process_name(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    let base = low.rsplit(['/', '\\']).next().unwrap_or(&low);
    matches!(
        base,
        "chrome"
            | "chrome.exe"
            | "chromium"
            | "chromium.exe"
            | "chromium-browser"
            | "google-chrome"
            | "google-chrome-stable"
            | "msedge"
            | "msedge.exe"
            | "microsoft-edge"
            | "microsoft-edge-stable"
            | "microsoft edge"
            | "google chrome"
    )
}

#[cfg(windows)]
fn kill_matching_profiles(
    target_folder: Option<&str>,
    active_folders: &HashSet<String>,
    force_all_inactive: bool,
) -> (usize, Option<HashSet<u32>>) {
    use std::os::windows::process::CommandExt;
    const PS_CLEANUP: &str = r#"$procs = Get-CimInstance Win32_Process -ErrorAction SilentlyContinue
$live = @{}
foreach ($p in $procs) { $live[[int]$p.ProcessId] = $true }
$active = @{}
if ($env:OD_ACTIVE) {
    foreach ($a in ($env:OD_ACTIVE -split '\|')) {
        if ($a) { $active[$a.ToLowerInvariant()] = $true }
    }
}
$target = if ($env:OD_TARGET) { $env:OD_TARGET.ToLowerInvariant() } else { '' }
$force = ($env:OD_FORCE -eq '1')
$killed = 0
foreach ($p in $procs) {
    $name = if ($p.Name) { $p.Name.ToLowerInvariant() } else { '' }
    if ($name -notin @('chrome.exe','msedge.exe','chromium.exe')) { continue }
    $cl = $p.CommandLine
    if (-not $cl) { continue }
    if ($cl -notmatch '(?i)--user-data-dir=(?:"[^"]*|[^\s]*?)[\\/](opendeck-(?:vid-)?chrome-[0-9a-zA-Z_-]+)') { continue }
    $tag = $Matches[1].ToLowerInvariant()
    if ($target -and $tag -ne $target) { continue }
    if ($active.ContainsKey($tag)) { continue }
    if (-not $force -and $tag -match '^opendeck-(?:vid-)?chrome-(\d+)-') {
        $owner = [int]$Matches[1]
        if ($live.ContainsKey($owner)) { continue }
    }
    Stop-Process -Id $p.ProcessId -Force -ErrorAction SilentlyContinue
    $killed++
}
Write-Output ("KILLED=" + $killed)
Write-Output ("LIVE=" + (($live.Keys) -join ','))"#;

    let active_joined = active_folders.iter().cloned().collect::<Vec<_>>().join("|");
    let mut cmd = std::process::Command::new("powershell.exe");
    cmd.creation_flags(CREATE_NO_WINDOW)
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", PS_CLEANUP])
        .env("OD_TARGET", target_folder.unwrap_or(""))
        .env("OD_ACTIVE", active_joined)
        .env("OD_FORCE", if force_all_inactive { "1" } else { "0" })
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let Ok(out) = cmd.output() else {
        return (0, None);
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut killed = 0usize;
    let mut live = HashSet::new();
    let mut got_live = false;
    for line in text.lines() {
        let line = line.trim();
        if let Some(v) = line.strip_prefix("KILLED=") {
            killed = v.parse().unwrap_or(0);
        } else if let Some(v) = line.strip_prefix("LIVE=") {
            got_live = true;
            for part in v.split(',') {
                if let Ok(pid) = part.trim().parse::<u32>() {
                    live.insert(pid);
                }
            }
        }
    }
    (killed, if got_live { Some(live) } else { None })
}

#[cfg(unix)]
fn send_kill_pids(pids: &[u32]) {
    if pids.is_empty() {
        return;
    }
    for pid in pids {
        let _ = std::process::Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    std::thread::sleep(Duration::from_millis(150));
    for pid in pids {
        let _ = std::process::Command::new("kill")
            .args(["-KILL", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

#[cfg(target_os = "linux")]
fn kill_matching_profiles(
    target_folder: Option<&str>,
    active_folders: &HashSet<String>,
    force_all_inactive: bool,
) -> (usize, Option<HashSet<u32>>) {
    let mut live = HashSet::new();
    let mut candidates: Vec<(u32, String)> = Vec::new();
    let Ok(rd) = std::fs::read_dir("/proc") else {
        return (0, None);
    };
    for entry in rd.flatten() {
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        live.insert(pid);
        let Ok(raw) = std::fs::read(entry.path().join("cmdline")) else {
            continue;
        };
        if raw.is_empty() {
            continue;
        }
        let parts: Vec<String> = raw
            .split(|&b| b == 0)
            .filter(|s| !s.is_empty())
            .map(|s| String::from_utf8_lossy(s).into_owned())
            .collect();
        let Some(arg0) = parts.first() else {
            continue;
        };
        if !is_chromium_process_name(arg0) {
            continue;
        }
        let cmdline = parts.join(" ");
        if let Some(tag) = extract_opendeck_profile_from_cmdline(&cmdline) {
            candidates.push((pid, tag));
        }
    }
    let mut to_kill = Vec::new();
    for (pid, tag) in candidates {
        let key = profile_key(&tag);
        if let Some(t) = target_folder {
            if key != profile_key(t) {
                continue;
            }
        }
        if active_folders.contains(&key) {
            continue;
        }
        if !force_all_inactive {
            if let Some(owner) = extract_owner_pid(&tag) {
                if live.contains(&owner) {
                    continue;
                }
            }
        }
        to_kill.push(pid);
    }
    send_kill_pids(&to_kill);
    (to_kill.len(), Some(live))
}

#[cfg(all(unix, not(target_os = "linux")))]
fn kill_matching_profiles(
    target_folder: Option<&str>,
    active_folders: &HashSet<String>,
    force_all_inactive: bool,
) -> (usize, Option<HashSet<u32>>) {
    let Ok(out) = std::process::Command::new("ps")
        .args(["-axo", "pid=,command="])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    else {
        return (0, None);
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut live = HashSet::new();
    let mut candidates: Vec<(u32, String)> = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim_start();
        let Some((pid_s, cmdline)) = trimmed.split_once(char::is_whitespace) else {
            continue;
        };
        let Ok(pid) = pid_s.trim().parse::<u32>() else {
            continue;
        };
        live.insert(pid);
        let cmdline = cmdline.trim();
        let low = cmdline.to_ascii_lowercase();
        let is_browser = low.contains("/contents/macos/google chrome")
            || low.contains("/contents/macos/microsoft edge")
            || low.contains("/contents/macos/chromium")
            || cmdline.split_whitespace().next().is_some_and(is_chromium_process_name);
        if !is_browser {
            continue;
        }
        if let Some(tag) = extract_opendeck_profile_from_cmdline(cmdline) {
            candidates.push((pid, tag));
        }
    }
    let mut to_kill = Vec::new();
    for (pid, tag) in candidates {
        let key = profile_key(&tag);
        if let Some(t) = target_folder {
            if key != profile_key(t) {
                continue;
            }
        }
        if active_folders.contains(&key) {
            continue;
        }
        if !force_all_inactive {
            if let Some(owner) = extract_owner_pid(&tag) {
                if live.contains(&owner) {
                    continue;
                }
            }
        }
        to_kill.push(pid);
    }
    send_kill_pids(&to_kill);
    (to_kill.len(), Some(live))
}

#[cfg(not(any(windows, unix)))]
fn kill_matching_profiles(
    _target_folder: Option<&str>,
    _active_folders: &HashSet<String>,
    _force_all_inactive: bool,
) -> (usize, Option<HashSet<u32>>) {
    (0, None)
}

fn kill_by_profile_dir(dir: &Path) -> usize {
    let Some(name) = dir.file_name().and_then(|s| s.to_str()) else {
        return 0;
    };
    if !is_opendeck_profile_name(name) {
        return 0;
    }
    kill_matching_profiles(Some(name), &HashSet::new(), true).0
}

fn cleanup_stale_temp_dirs_in(
    root: &Path,
    active_folders: &HashSet<String>,
    live_pids: Option<&HashSet<u32>>,
    force_all_inactive: bool,
) -> usize {
    let Ok(rd) = std::fs::read_dir(root) else {
        return 0;
    };
    let mut removed = 0usize;
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if !is_opendeck_profile_name(&name) {
            continue;
        }
        let key = profile_key(&name);
        if active_folders.contains(&key) {
            continue;
        }
        if !force_all_inactive {
            if let (Some(live), Some(owner)) = (live_pids, extract_owner_pid(&name)) {
                if live.contains(&owner) {
                    continue;
                }
            }
        }
        if std::fs::remove_dir_all(&path).is_ok() {
            removed += 1;
        } else {
            std::thread::sleep(Duration::from_millis(150));
            if std::fs::remove_dir_all(&path).is_ok() {
                removed += 1;
            }
        }
    }
    removed
}

fn active_folder_keys() -> HashSet<String> {
    active_profiles()
        .lock()
        .unwrap()
        .iter()
        .filter_map(|p| p.file_name().and_then(|s| s.to_str()).map(profile_key))
        .collect()
}

/// Dọn an toàn các tiến trình Chrome/Edge ẩn và thư mục tạm mồ côi do OpenDeck tạo ra.
/// Không bao giờ chạm tới cửa sổ Chrome/Edge thường của người dùng.
/// Khi `force_all_inactive = false` (tự chạy lúc mở app), giữ lại hồ sơ thuộc phiên OpenDeck khác đang sống.
pub fn cleanup_orphaned_browsers(force_all_inactive: bool) -> CleanupReport {
    let active_names = active_folder_keys();
    let (killed_pids, live_pids) = kill_matching_profiles(None, &active_names, force_all_inactive);
    if killed_pids > 0 {
        std::thread::sleep(Duration::from_millis(250));
    }
    let removed_dirs = cleanup_stale_temp_dirs_in(&std::env::temp_dir(), &active_names, live_pids.as_ref(), force_all_inactive);
    CleanupReport { killed_pids, removed_dirs }
}

/// Tắt toàn bộ tiến trình Chrome/Edge ẩn đang thuộc phiên OpenDeck hiện tại (khi đóng app).
pub fn kill_active_browsers() -> CleanupReport {
    let dirs: Vec<PathBuf> = active_profiles().lock().unwrap().drain().collect();
    let mut killed_pids = 0usize;
    let mut removed_dirs = 0usize;
    for d in dirs {
        killed_pids += kill_by_profile_dir(&d);
        if std::fs::remove_dir_all(&d).is_ok() {
            removed_dirs += 1;
        }
    }
    CleanupReport { killed_pids, removed_dirs }
}

/// Mã chạy trong slide: `hpSettle()` đợi slide yên, `hpText(W,H,giấu)` đọc chữ.
pub const EXTRACT_JS: &str = include_str!("extract.js");
/// Số trang chụp song song (như bản gốc).
pub const PARALLEL: usize = 3;

#[derive(Debug, thiserror::Error)]
pub enum CaptureError {
    #[error("Không tìm thấy Chrome hay Chromium trên máy. Cài Google Chrome, hoặc đặt biến OPENDECK_CHROME trỏ tới nó.")]
    NoChrome,
    #[error("Không mở được Chrome: {0}")]
    Launch(String),
    #[error("Lỗi điều khiển Chrome: {0}")]
    Cdp(String),
    #[error("Lỗi trong slide: {0}")]
    Script(String),
    #[error("Không có slide số {0}")]
    BadIndex(usize),
    #[error("Không chụp được slide")]
    Empty,
    #[error("Không mở được trang ({0}). Kiểm tra lại link hoặc mạng rồi thử lại.")]
    Load(String),
    #[error("Đã dừng")]
    Stopped,
    #[error("{0}")]
    Io(#[from] std::io::Error),
}
pub type Result<T, E = CaptureError> = std::result::Result<T, E>;

fn cdp(e: impl std::fmt::Display) -> CaptureError {
    CaptureError::Cdp(e.to_string())
}

/// Nút dừng dùng chung (như AbortController).
#[derive(Clone, Default, Debug)]
pub struct Cancel(Arc<AtomicBool>);
impl Cancel {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst)
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
    fn check(&self) -> Result<()> {
        if self.is_cancelled() { Err(CaptureError::Stopped) } else { Ok(()) }
    }
}

#[derive(Debug, Clone, Default)]
pub struct LaunchOpts {
    /// Đường dẫn Chrome; bỏ trống thì tự tìm (xem [`find_chrome`]).
    pub chrome: Option<PathBuf>,
    /// Thư mục hồ sơ riêng cho Chrome; bỏ trống thì tạo thư mục tạm và xoá khi đóng.
    pub user_data_dir: Option<PathBuf>,
    /// Thêm `--no-sandbox` (máy chủ/CI chạy bằng root).
    pub no_sandbox: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ImageFormat {
    Jpeg(u8),
    Png,
}

#[derive(Debug, Clone)]
pub struct CaptureOpts {
    /// Bề ngang ảnh ra (px); `None` thì dùng `scale`.
    pub width: Option<u32>,
    /// Hệ số phóng so với cỡ slide khi `width` là None.
    pub scale: f64,
    /// Mở slide với `?final` (hiệu ứng ở trạng thái cuối).
    pub final_state: bool,
    pub format: ImageFormat,
    /// Đợi thêm sau khi trang tải xong (ms).
    pub wait_ms: u64,
    /// Chạy `hpSettle()` (đợi phông, ảnh, chữ tự gõ, tua hết hiệu ứng) trước khi chụp.
    pub settle: bool,
}

impl CaptureOpts {
    /// Ảnh thu nhỏ: rộng 480, JPEG 82, đợi 2,2 giây (makeThumbsNow).
    pub fn thumbnail() -> Self {
        Self { width: Some(480), scale: 1.0, final_state: false, format: ImageFormat::Jpeg(82), wait_ms: 2200, settle: false }
    }
    /// Ảnh cho trợ lý AI xem lại: rộng 1100, JPEG 85, trạng thái cuối (aiShoot).
    pub fn ai_still() -> Self {
        Self { width: Some(1100), scale: 1.0, final_state: true, format: ImageFormat::Jpeg(85), wait_ms: 1300, settle: false }
    }
}

/// Một dòng chữ hiển thị (cho lớp chữ vô hình của PDF).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TextLine {
    #[serde(rename = "t")]
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Color {
    /// "RRGGBB"
    pub hex: String,
    #[serde(rename = "a")]
    pub alpha: f64,
}

/// Một đoạn chữ cùng kiểu trong một dòng.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TextRun {
    #[serde(rename = "t")]
    pub text: String,
    /// cỡ chữ (px)
    #[serde(rename = "s")]
    pub font_size: f64,
    #[serde(rename = "b")]
    pub bold: bool,
    #[serde(rename = "i")]
    pub italic: bool,
    #[serde(rename = "u")]
    pub underline: bool,
    #[serde(rename = "k")]
    pub strike: bool,
    /// giãn chữ (px)
    #[serde(rename = "ls")]
    pub letter_spacing: f64,
    #[serde(rename = "f")]
    pub font: String,
    #[serde(rename = "c")]
    pub color: Color,
}

/// Ô chữ (cho PowerPoint): vị trí theo px của slide, các dòng giữ đúng chỗ ngắt.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TextBox {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    /// text-align của CSS: left/center/right/start/end/justify
    #[serde(rename = "al")]
    pub align: String,
    /// chiều cao dòng (px)
    #[serde(rename = "lh")]
    pub line_height: f64,
    pub lines: Vec<Vec<TextRun>>,
}

impl TextBox {
    /// Chữ thuần, mỗi dòng một hàng.
    pub fn text(&self) -> String {
        self.lines.iter().map(|l| l.iter().map(|r| r.text.as_str()).collect::<String>()).collect::<Vec<_>>().join("\n")
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SlideText {
    pub lines: Vec<TextLine>,
    pub boxes: Vec<TextBox>,
}

/// Một slide đã chụp để xuất file.
#[derive(Debug, Clone)]
pub struct SlideShot {
    pub jpeg: Vec<u8>,
    /// cỡ ảnh (px)
    pub w: u32,
    pub h: u32,
    pub text: SlideText,
}

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Đọc URL WebSocket DevTools từ `<user-data-dir>/DevToolsActivePort`.
/// Trên Windows, bootstrapper của Microsoft Edge (`msedge.exe`) có thể khởi chạy tiến trình con
/// rồi thoát ngay với `ExitStatus(0)` và `stderr` rỗng; khi đó URL chỉ nằm ở file này.
pub(crate) fn parse_devtools_active_port(dir: &Path) -> Option<String> {
    let raw = std::fs::read_to_string(dir.join("DevToolsActivePort")).ok()?;
    let mut lines = raw.lines().map(|l| l.trim_end_matches('\r').trim());
    let port: u16 = lines.next()?.parse().ok()?;
    if port == 0 {
        return None;
    }
    let path = lines.next()?;
    if !path.starts_with('/') {
        return None;
    }
    Some(format!("ws://127.0.0.1:{port}{path}"))
}

fn parse_ws_from_stderr_line(line: &str) -> Option<String> {
    let low = line.to_ascii_lowercase();
    if !low.contains("devtools") {
        return None;
    }
    let idx = line.find("ws://").or_else(|| line.find("wss://"))?;
    let rest = &line[idx..];
    let url = rest.split_whitespace().next()?;
    if url.len() > 8 { Some(url.to_string()) } else { None }
}

fn spawn_chromium(exe: &Path, dir: &Path, no_sandbox: bool) -> Result<Child> {
    let mut cmd = Command::new(exe);
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut user_data_arg = OsString::from("--user-data-dir=");
    user_data_arg.push(dir.as_os_str());
    cmd.args([
        "--headless=new",
        "--hide-scrollbars",
        "--mute-audio",
        "--remote-debugging-port=0",
    ])
    .arg(user_data_arg)
    .args([
        "--autoplay-policy=no-user-gesture-required",
        "--disable-gpu-sandbox",
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-extensions",
        "--disable-background-networking",
        "--disable-background-timer-throttling",
        "--disable-backgrounding-occluded-windows",
        "--disable-renderer-backgrounding",
        "--disable-sync",
        "--disable-default-apps",
        "--disable-popup-blocking",
        "--disable-prompt-on-repost",
        "--metrics-recording-only",
        "--force-color-profile=srgb",
        "--enable-automation",
        "--disable-dev-shm-usage",
        "--disable-breakpad",
        // không hỏi kho mật khẩu của hệ thống (gnome-keyring, KWallet, Keychain): chờ kho này thì mọi lần mở trang đều quá giờ
        "--password-store=basic",
        "--use-mock-keychain",
    ]);
    if no_sandbox {
        cmd.args(["--no-sandbox", "--disable-setuid-sandbox"]);
    }
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    cmd.spawn().map_err(|e| CaptureError::Launch(format!("Không chạy được {:?}: {e}", exe)))
}

async fn remove_dir_retry(dir: &Path) {
    if std::fs::remove_dir_all(dir).is_err() {
        tokio::time::sleep(Duration::from_millis(200)).await;
        let _ = std::fs::remove_dir_all(dir);
    }
}

pub struct Capturer {
    browser: Browser,
    handler: JoinHandle<()>,
    child: Option<Child>,
    temp_dir: Option<PathBuf>,
    pid: Option<u32>,
}

/// Tìm trình duyệt nhân Chromium chụp được slide thật (tự thử và fallback nếu Chrome lỗi CDP).
/// Lưu bộ nhớ đệm trong tiến trình để các lần gọi sau trả về ngay.
pub async fn pick_working_chrome() -> Result<PathBuf> {
    let cands = find_chromes();
    if cands.is_empty() {
        return Err(CaptureError::NoChrome);
    }
    if cands.len() == 1 {
        return Ok(cands[0].clone());
    }
    let (verified, broken) = {
        let v = verified_set().lock().unwrap().clone();
        let b = broken_set().lock().unwrap().clone();
        (v, b)
    };
    if let Some(hit) = cands.iter().find(|e| verified.contains(*e)) {
        return Ok(hit.clone());
    }
    let mut ordered = Vec::with_capacity(cands.len());
    ordered.extend(cands.iter().filter(|e| !broken.contains(*e)).cloned());
    ordered.extend(cands.iter().filter(|e| broken.contains(*e)).cloned());
    let mut last_err = None;
    for exe in ordered {
        let cap = match Capturer::launch_exe(exe.clone(), None, false).await {
            Ok(c) => c,
            Err(e) => {
                broken_set().lock().unwrap().insert(exe);
                last_err = Some(e);
                continue;
            }
        };
        let probe = cap.probe_screenshot().await;
        cap.close().await;
        match probe {
            Ok(()) => {
                verified_set().lock().unwrap().insert(exe.clone());
                return Ok(exe);
            }
            Err(e) => {
                eprintln!("[capture] {:?} lỗi chụp ({e}), chuyển sang trình duyệt dự phòng...", exe);
                broken_set().lock().unwrap().insert(exe);
                last_err = Some(e);
            }
        }
    }
    Err(last_err.unwrap_or(CaptureError::NoChrome))
}

impl Capturer {
    async fn launch_exe(exe: PathBuf, user_data_dir: Option<PathBuf>, no_sandbox: bool) -> Result<Self> {
        let (dir, temp_dir) = match user_data_dir {
            Some(d) => (d, None),
            None => {
                let d = std::env::temp_dir().join(format!("opendeck-chrome-{}-{:08x}", std::process::id(), rand::random::<u32>()));
                (d.clone(), Some(d))
            }
        };
        std::fs::create_dir_all(&dir)?;
        // Xoá file cổng cũ để không kết nối nhầm phiên trước (khi dùng lại user_data_dir)
        let _ = std::fs::remove_file(dir.join("DevToolsActivePort"));
        if temp_dir.is_some() {
            register_active_profile(&dir);
        }

        let mut child = match spawn_chromium(&exe, &dir, no_sandbox) {
            Ok(c) => c,
            Err(e) => {
                if let Some(d) = temp_dir {
                    unregister_active_profile(&d);
                    let _ = std::fs::remove_dir_all(d);
                }
                return Err(e);
            }
        };
        let pid = child.id();
        let ws_from_stderr: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
        let stderr_tail: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
        // Đọc liên tục stderr (kể cả byte không phải UTF-8) để ống không đầy và bắt URL DevTools nếu có
        if let Some(err) = child.stderr.take() {
            let ws_slot = ws_from_stderr.clone();
            let tail_slot = stderr_tail.clone();
            tokio::spawn(async move {
                let mut reader = BufReader::new(err);
                let mut buf = Vec::new();
                loop {
                    buf.clear();
                    match reader.read_until(b'\n', &mut buf).await {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {
                            let line = String::from_utf8_lossy(&buf);
                            if ws_slot.lock().unwrap().is_none() {
                                if let Some(url) = parse_ws_from_stderr_line(&line) {
                                    *ws_slot.lock().unwrap() = Some(url);
                                }
                            }
                            let mut t = tail_slot.lock().unwrap();
                            t.push_str(&line);
                            if t.len() > 1024 {
                                let mut cut = t.len() - 1024;
                                while cut < t.len() && !t.is_char_boundary(cut) {
                                    cut += 1;
                                }
                                t.drain(..cut);
                            }
                        }
                    }
                }
            });
        }

        let start = Instant::now();
        let max_deadline = start + Duration::from_secs(25);
        let mut exit_status: Option<std::process::ExitStatus> = None;
        let mut post_exit_deadline: Option<Instant> = None;
        let mut ws_url: Option<String> = None;

        while Instant::now() < max_deadline {
            if let Some(u) = parse_devtools_active_port(&dir) {
                ws_url = Some(u);
                break;
            }
            if let Some(u) = ws_from_stderr.lock().unwrap().clone() {
                ws_url = Some(u);
                break;
            }
            if exit_status.is_none() {
                if let Ok(Some(st)) = child.try_wait() {
                    exit_status = Some(st);
                    if st.success() {
                        // Bootstrapper Edge thoát mã 0 trong khi tiến trình headless thật vẫn đang ghi DevToolsActivePort
                        post_exit_deadline = Some((Instant::now() + Duration::from_secs(10)).min(max_deadline));
                    } else {
                        // Chờ thêm 250ms phòng trường hợp file cổng vừa được flush ngay lúc thoát
                        tokio::time::sleep(Duration::from_millis(250)).await;
                        if let Some(u) = parse_devtools_active_port(&dir) {
                            ws_url = Some(u);
                        } else if let Some(u) = ws_from_stderr.lock().unwrap().clone() {
                            ws_url = Some(u);
                        }
                        break;
                    }
                }
            }
            if let Some(dl) = post_exit_deadline {
                if Instant::now() >= dl {
                    break;
                }
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }

        let Some(ws_url) = ws_url else {
            let tail = stderr_tail.lock().unwrap().trim().to_string();
            if exit_status.is_none() {
                let _ = child.start_kill();
                let _ = tokio::time::timeout(Duration::from_secs(2), child.wait()).await;
            }
            if let Some(d) = temp_dir {
                let d_kill = d.clone();
                let _ = tokio::task::spawn_blocking(move || kill_by_profile_dir(&d_kill)).await;
                unregister_active_profile(&d);
                remove_dir_retry(&d).await;
            }
            let detail = match exit_status {
                Some(st) => format!("Tiến trình trình duyệt thoát ({st}) trước khi sẵn sàng DevTools. stderr: {tail}"),
                None => format!("Quá thời gian chờ cổng DevTools từ {:?}. stderr: {tail}", exe),
            };
            return Err(CaptureError::Launch(detail));
        };

        let mut last_conn_err = None;
        let mut connected = None;
        for attempt in 0..3 {
            let cfg = HandlerConfig {
                viewport: None,
                request_timeout: Duration::from_secs(30),
                ..Default::default()
            };
            match Browser::connect_with_config(ws_url.clone(), cfg).await {
                Ok(pair) => {
                    connected = Some(pair);
                    break;
                }
                Err(e) => {
                    last_conn_err = Some(e);
                    if attempt < 2 {
                        tokio::time::sleep(Duration::from_millis(150)).await;
                    }
                }
            }
        }
        let Some((browser, mut handler)) = connected else {
            if exit_status.is_none() {
                let _ = child.start_kill();
                let _ = tokio::time::timeout(Duration::from_secs(2), child.wait()).await;
            }
            if let Some(d) = temp_dir {
                let d_kill = d.clone();
                let _ = tokio::task::spawn_blocking(move || kill_by_profile_dir(&d_kill)).await;
                unregister_active_profile(&d);
                remove_dir_retry(&d).await;
            }
            return Err(CaptureError::Launch(format!(
                "Không kết nối được DevTools ({ws_url}): {}",
                last_conn_err.map(|e| e.to_string()).unwrap_or_default()
            )));
        };

        let handler = tokio::spawn(async move { while handler.next().await.is_some() {} });
        let child = if exit_status.is_none() { Some(child) } else { None };
        Ok(Self { browser, handler, child, temp_dir, pid })
    }

    async fn probe_screenshot(&self) -> Result<()> {
        let target = CreateTargetParams::builder().url("about:blank").new_window(true).build().map_err(CaptureError::Cdp)?;
        let page = self.browser.new_page(target).await.map_err(cdp)?;
        let res = async {
            page.execute(SetDeviceMetricsOverrideParams::new(320, 180, 1.0, false)).await.map_err(cdp)?;
            page.execute(SetFocusEmulationEnabledParams::new(true)).await.map_err(cdp)?;
            let mut loaded = page.event_listener::<EventLoadEventFired>().await.map_err(cdp)?;
            page.execute(NavigateParams::new("data:text/html,<body style='margin:0;background:%230d3;color:%23fff'>ok</body>")).await.map_err(cdp)?;
            let _ = tokio::time::timeout(Duration::from_secs(5), loaded.next()).await;
            tokio::time::sleep(Duration::from_millis(120)).await;
            let mut p = CaptureScreenshotParams::builder()
                .format(CaptureScreenshotFormat::Jpeg)
                .clip(Viewport { x: 0.0, y: 0.0, width: 320.0, height: 180.0, scale: 1.0 })
                .build();
            p.quality = Some(60);
            let r = tokio::time::timeout(Duration::from_secs(10), page.execute(p)).await
                .map_err(|_| CaptureError::Cdp("Quá thời gian kiểm tra chụp ảnh.".into()))?
                .map_err(cdp)?;
            if AsRef::<str>::as_ref(&r.result.data).is_empty() {
                return Err(CaptureError::Empty);
            }
            Ok(())
        }
        .await;
        let _ = tokio::time::timeout(Duration::from_secs(3), page.close()).await;
        res
    }

    pub async fn launch(opts: LaunchOpts) -> Result<Self> {
        if let Some(exe) = opts.chrome {
            return Self::launch_exe(exe, opts.user_data_dir, opts.no_sandbox).await;
        }
        let cands = find_chromes();
        if cands.is_empty() {
            return Err(CaptureError::NoChrome);
        }
        let (verified, broken) = {
            let v = verified_set().lock().unwrap().clone();
            let b = broken_set().lock().unwrap().clone();
            (v, b)
        };
        let mut ordered = Vec::with_capacity(cands.len());
        ordered.extend(cands.iter().filter(|e| verified.contains(*e)).cloned());
        ordered.extend(cands.iter().filter(|e| !verified.contains(*e) && !broken.contains(*e)).cloned());
        ordered.extend(cands.iter().filter(|e| broken.contains(*e)).cloned());
        let multi = ordered.len() > 1;
        let mut last_err = None;
        for (idx, exe) in ordered.into_iter().enumerate() {
            // Chỉ dùng user_data_dir truyền vào cho lần thử đầu để tránh hồ sơ Chrome bị lỗi làm kẹt Edge
            let profile = if idx == 0 { opts.user_data_dir.clone() } else { None };
            let cap = match Self::launch_exe(exe.clone(), profile, opts.no_sandbox).await {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("[capture] Không mở được {:?}: {e}", exe);
                    broken_set().lock().unwrap().insert(exe);
                    last_err = Some(e);
                    continue;
                }
            };
            if !multi || verified.contains(&exe) {
                return Ok(cap);
            }
            match cap.probe_screenshot().await {
                Ok(()) => {
                    verified_set().lock().unwrap().insert(exe);
                    return Ok(cap);
                }
                Err(e) => {
                    eprintln!("[capture] {:?} lỗi chụp ({e}), chuyển sang trình duyệt dự phòng...", exe);
                    cap.close().await;
                    broken_set().lock().unwrap().insert(exe);
                    last_err = Some(e);
                }
            }
        }
        Err(last_err.unwrap_or(CaptureError::NoChrome))
    }

    /// Truy cập đối tượng `Browser` bên trong (dùng cho crate `video` tái sử dụng launcher).
    pub fn browser(&self) -> &Browser {
        &self.browser
    }

    /// PID tiến trình Chrome chính (để theo dõi/dọn).
    pub fn pid(&self) -> Option<u32> {
        self.pid
    }

    /// Đóng Chrome qua CDP `Browser.close`, đợi/dừng tiến trình con, xoá hồ sơ tạm.
    pub async fn close(mut self) {
        let cdp_ok = tokio::time::timeout(Duration::from_secs(5), self.browser.close()).await.is_ok();
        if let Some(mut c) = self.child.take() {
            if tokio::time::timeout(Duration::from_secs(5), c.wait()).await.is_err() {
                let _ = c.kill().await;
                let _ = tokio::time::timeout(Duration::from_secs(2), c.wait()).await;
            }
        }
        self.handler.abort();
        if let Some(d) = self.temp_dir.take() {
            tokio::time::sleep(Duration::from_millis(120)).await;
            if !cdp_ok || std::fs::remove_dir_all(&d).is_err() {
                let d_kill = d.clone();
                let _ = tokio::task::spawn_blocking(move || kill_by_profile_dir(&d_kill)).await;
                tokio::time::sleep(Duration::from_millis(150)).await;
                remove_dir_retry(&d).await;
            }
            unregister_active_profile(&d);
        }
    }

    async fn stage(&self, srv: &DeckServer, size: (u32, u32)) -> Result<Stage> {
        // mỗi trang một cửa sổ riêng: tab nằm sau không được vẽ, requestAnimationFrame không chạy
        // (slide dùng rAF để bắt đầu hiệu ứng, chụp sẽ ra trang trống)
        let target = CreateTargetParams::builder().url("about:blank").new_window(true).build().map_err(CaptureError::Cdp)?;
        let page = self.browser.new_page(target).await.map_err(cdp)?;
        let st = Stage { page, guard: None };
        st.page.execute(SetDeviceMetricsOverrideParams::new(size.0 as i64, size.1 as i64, 1.0, false)).await.map_err(cdp)?;
        st.page.execute(SetFocusEmulationEnabledParams::new(true)).await.map_err(cdp)?;
        // chỉ cho tải file của chính bộ slide
        let mut paused = st.page.event_listener::<EventRequestPaused>().await.map_err(cdp)?;
        let page = st.page.clone();
        let base = srv.base.clone();
        let guard = tokio::spawn(async move {
            while let Some(ev) = paused.next().await {
                let id = ev.request_id.clone();
                if ev.request.url.starts_with(&base) {
                    let _ = page.execute(ContinueRequestParams::new(id)).await;
                } else {
                    let _ = page.execute(FailRequestParams::new(id, ErrorReason::BlockedByClient)).await;
                }
            }
        });
        let st = Stage { guard: Some(guard), ..st };
        st.page
            .execute(fetch::EnableParams::builder().pattern(RequestPattern::builder().url_pattern("*").build()).build())
            .await
            .map_err(cdp)?;
        Ok(st)
    }

    /// Chụp một slide.
    pub async fn capture_slide(&self, deck: &Deck, idx: usize, opts: &CaptureOpts) -> Result<Vec<u8>> {
        let slide = deck.slides.get(idx).ok_or(CaptureError::BadIndex(idx))?;
        let srv = DeckServer::start(&deck.root).await?;
        let st = self.stage(&srv, deck.size).await?;
        let r = st.shoot(&srv, &slide.file, deck.size, opts).await;
        st.close().await;
        r
    }

    /// Chụp nhiều slide, `PARALLEL` trang cùng lúc; `on(số slide, kết quả)` gọi ngay khi từng ảnh xong.
    pub async fn capture_slides<F>(&self, deck: &Deck, idx: &[usize], opts: &CaptureOpts, cancel: &Cancel, on: F) -> Result<()>
    where
        F: Fn(usize, Result<Vec<u8>>) + Send + Sync,
    {
        if let Some(&bad) = idx.iter().find(|&&i| i >= deck.slides.len()) {
            return Err(CaptureError::BadIndex(bad));
        }
        let srv = DeckServer::start(&deck.root).await?;
        let next = AtomicUsize::new(0);
        let worker = || async {
            cancel.check()?;
            let st = self.stage(&srv, deck.size).await?;
            let r: Result<()> = async {
                loop {
                    let k = next.fetch_add(1, Ordering::SeqCst);
                    let Some(&i) = idx.get(k) else { return Ok(()) };
                    cancel.check()?;
                    on(i, st.shoot(&srv, &deck.slides[i].file, deck.size, opts).await);
                }
            }
            .await;
            st.close().await;
            r
        };
        let n = PARALLEL.min(idx.len()).max(1);
        let rs = futures::future::join_all((0..n).map(|_| worker())).await;
        rs.into_iter().collect()
    }

    /// Ảnh thu nhỏ của mọi slide (rộng `width`, JPEG chất lượng `quality`).
    pub async fn thumbnails<F>(&self, deck: &Deck, width: u32, quality: u8, cancel: &Cancel, on: F) -> Result<()>
    where
        F: Fn(usize, Result<Vec<u8>>) + Send + Sync,
    {
        let opts = CaptureOpts { width: Some(width), format: ImageFormat::Jpeg(quality), ..CaptureOpts::thumbnail() };
        let all: Vec<usize> = (0..deck.slides.len()).collect();
        self.capture_slides(deck, &all, &opts, cancel, on).await
    }

    /// Ghi chuyển động của một trang thành các khung PNG (`fps` hình/giây, rộng `width` px).
    /// Cách làm: chạy lại hiệu ứng (`replay()` của deck.js), dừng mọi hiệu ứng CSS rồi tua tới từng
    /// thời điểm và chụp, nên kết quả đều đặn dù máy chậm. `secs` = None: tự tính theo hiệu ứng dài
    /// nhất + 1,5 giây đứng yên (2–10 giây).
    pub async fn record_frames(&self, deck: &Deck, idx: usize, fps: u32, width: u32, secs: Option<f64>, cancel: &Cancel, on: &(dyn Fn(usize, usize) + Send + Sync)) -> Result<Vec<Vec<u8>>> {
        let slide = deck.slides.get(idx).ok_or(CaptureError::BadIndex(idx))?;
        let srv = DeckServer::start(&deck.root).await?;
        let st = self.stage(&srv, deck.size).await?;
        let r = async {
            st.open(&srv, &slide.file, false).await?;
            let end = st.eval(RECORD_JS).await?.as_f64().unwrap_or(0.0);
            let secs = secs.unwrap_or_else(|| (end / 1000.0 + 1.5).clamp(2.0, 10.0));
            let n = ((secs * fps as f64).round() as usize).max(1);
            let scale = width as f64 / deck.size.0 as f64;
            let mut out = Vec::with_capacity(n);
            for i in 0..n {
                cancel.check()?;
                st.eval(&format!("__odSeek({})", i as f64 * 1000.0 / fps as f64)).await?;
                out.push(st.screenshot(deck.size.0, deck.size.1, scale, ImageFormat::Png).await?);
                on(i + 1, n);
            }
            Ok(out)
        }
        .await;
        st.close().await;
        r
    }

    /// Đọc chữ trên slide (trạng thái cuối): dòng chữ và ô chữ, theo px của slide.
    pub async fn extract_text_boxes(&self, deck: &Deck, idx: usize) -> Result<SlideText> {
        let slide = deck.slides.get(idx).ok_or(CaptureError::BadIndex(idx))?;
        let srv = DeckServer::start(&deck.root).await?;
        let st = self.stage(&srv, deck.size).await?;
        let r = async {
            st.open(&srv, &slide.file, true).await?;
            st.eval(&format!("{EXTRACT_JS};hpSettle()")).await?;
            let v = st.eval(&format!("hpText({},{},false)", deck.size.0, deck.size.1)).await?;
            serde_json::from_value(v).map_err(|e| CaptureError::Script(e.to_string()))
        }
        .await;
        st.close().await;
        r
    }

    /// Chụp mọi slide để xuất PDF/PowerPoint (service.js `capture`): trạng thái cuối, đọc chữ,
    /// `hide` giấu chữ đã đọc được khỏi ảnh (PowerPoint dùng ô chữ thật thay vào).
    /// Ảnh JPEG 88, phóng 1,5 lần (tối đa rộng 3840).
    pub async fn capture_export(&self, deck: &Deck, hide: bool, cancel: &Cancel, progress: &(dyn Fn(usize, usize) + Send + Sync)) -> Result<Vec<SlideShot>> {
        let (w, h) = deck.size;
        let total = deck.slides.len();
        let k = 1.5f64.min(3840.0 / w as f64);
        let srv = DeckServer::start(&deck.root).await?;
        let next = AtomicUsize::new(0);
        let done = AtomicUsize::new(0);
        let failed = AtomicBool::new(false);
        let out: std::sync::Mutex<Vec<Option<SlideShot>>> = std::sync::Mutex::new(vec![None; total]);
        let worker = || async {
            cancel.check()?;
            let st = self.stage(&srv, deck.size).await?;
            let r: Result<()> = async {
                loop {
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    if i >= total || failed.load(Ordering::SeqCst) {
                        return Ok(());
                    }
                    cancel.check()?;
                    st.open(&srv, &deck.slides[i].file, true).await?;
                    st.eval(&format!("{EXTRACT_JS};hpSettle()")).await?;
                    let v = st.eval(&format!("hpText({w},{h},{hide})")).await?;
                    let text: SlideText = serde_json::from_value(v).map_err(|e| CaptureError::Script(e.to_string()))?;
                    let jpeg = st.screenshot(w, h, k, ImageFormat::Jpeg(88)).await?;
                    let (iw, ih) = jpeg_size(&jpeg).ok_or(CaptureError::Empty)?;
                    out.lock().unwrap()[i] = Some(SlideShot { jpeg, w: iw, h: ih, text });
                    progress(done.fetch_add(1, Ordering::SeqCst) + 1, total);
                }
            }
            .await;
            if r.is_err() {
                failed.store(true, Ordering::SeqCst);
            }
            st.close().await;
            r
        };
        // đợi mọi luồng dừng hẳn rồi mới báo lỗi, không để sót trang
        let rs = futures::future::join_all((0..PARALLEL.min(total).max(1)).map(|_| worker())).await;
        rs.into_iter().collect::<Result<()>>()?;
        out.into_inner().unwrap().into_iter().map(|s| s.ok_or(CaptureError::Empty)).collect()
    }
}

impl Drop for Capturer {
    fn drop(&mut self) {
        // quên gọi close(): vẫn không để Chrome chạy mồ côi
        if let Some(mut c) = self.child.take() {
            let _ = c.start_kill();
        }
        self.handler.abort();
        if let Some(d) = self.temp_dir.take() {
            let _ = kill_by_profile_dir(&d);
            let _ = std::fs::remove_dir_all(&d);
            unregister_active_profile(&d);
        }
    }
}

/// Chuẩn bị ghi: đợi phông/ảnh, chạy lại hiệu ứng, dừng hết; `__odSeek(ms)` tua mọi hiệu ứng tới `ms`
/// tính từ lúc bắt đầu. Trả về thời điểm kết thúc của hiệu ứng dài nhất (ms, bỏ qua hiệu ứng lặp mãi).
const RECORD_JS: &str = r#"(async () => {
  const realST = window.setTimeout.bind(window), realRaf = window.requestAnimationFrame.bind(window);
  const sleep = ms => new Promise(r => realST(r, ms));
  const frame = () => new Promise(r => realRaf(() => realRaf(r)));
  await Promise.race([Promise.all([document.fonts.ready, ...[...document.images].map(i => i.decode().catch(() => {}))]), sleep(5000)]);
  await sleep(200);
  // đồng hồ ảo: hẹn giờ, khung hình, performance.now/Date.now của trang chạy theo thời điểm đang tua
  // (số tự nhảy, chữ tự gõ… khớp với hiệu ứng CSS dù chụp chậm)
  let V = 0, seq = 0, timers = [], rafs = [];
  const d0 = Date.now();
  performance.now = () => V;
  Date.now = () => d0 + V;
  window.setTimeout = (fn, ms, ...a) => { const id = ++seq; timers.push({ id, at: V + Math.max(0, +ms || 0), fn: () => typeof fn === 'function' && fn(...a) }); return id; };
  window.setInterval = (fn, ms, ...a) => { const id = ++seq, step = Math.max(4, +ms || 0); const t = { id, at: V + step, fn: () => { t.at = V + step; timers.push(t); fn(...a); } }; timers.push(t); return id; };
  window.clearTimeout = window.clearInterval = id => { timers = timers.filter(t => t.id !== id); };
  window.requestAnimationFrame = fn => { const id = ++seq; rafs.push({ id, fn }); return id; };
  window.cancelAnimationFrame = id => { rafs = rafs.filter(r => r.id !== id); };
  const run = () => {
    for (let k = 0; k < 1000; k++) {
      const due = timers.filter(t => t.at <= V).sort((a, b) => a.at - b.at)[0];
      if (!due) break;
      timers = timers.filter(t => t !== due);
      try { due.fn(); } catch (e) {}
    }
    const r = rafs; rafs = [];
    for (const x of r) { try { x.fn(V); } catch (e) {} }
  };
  const advance = to => { while (V < to) { V = Math.min(to, V + 1000 / 60); run(); } run(); };
  if (typeof window.replay === 'function') window.replay();
  run();
  await frame();
  const list = document.getAnimations().map(a => { a.pause(); return [a, a.currentTime || 0]; });
  window.__odSeek = async ms => {
    if (ms > V) advance(ms);
    for (const [a, base] of list) { try { a.currentTime = base + ms; } catch (e) {} }
    // hiệu ứng mới sinh ra sau đó (đổi lớp lúc chạy) cũng dừng ở cùng thời điểm
    for (const a of document.getAnimations()) if (!list.some(x => x[0] === a)) { a.pause(); list.push([a, (a.currentTime || 0) - ms]); }
    await frame();
  };
  let end = 0;
  for (const [a] of list) { const t = a.effect && a.effect.getComputedTiming().endTime; if (Number.isFinite(t)) end = Math.max(end, t); }
  // số tự nhảy: tính cả thời gian đếm (data-start/data-delay + data-dur)
  for (const el of document.querySelectorAll('[data-count]')) {
    const ds = el.dataset;
    const delay = ds.start ? (+ds.start || 0) * 1000 : (+(ds.delay || 0)) * 90 + 350;
    end = Math.max(end, delay + (ds.dur ? (+ds.dur || 0) * 1000 : 1600));
  }
  await window.__odSeek(0);
  return end;
})()"#;

struct Stage {
    page: Page,
    guard: Option<JoinHandle<()>>,
}

impl Stage {
    async fn close(self) {
        if let Some(g) = &self.guard {
            g.abort();
        }
        let _ = tokio::time::timeout(Duration::from_secs(5), self.page.close()).await;
    }

    /// Mở slide và đợi sự kiện tải xong (tối đa 10 giây).
    async fn open(&self, srv: &DeckServer, file: &str, final_state: bool) -> Result<()> {
        let mut loaded = self.page.event_listener::<EventLoadEventFired>().await.map_err(cdp)?;
        let url = srv.url(file) + if final_state { "?final" } else { "" };
        self.page.execute(NavigateParams::new(url)).await.map_err(cdp)?;
        let _ = tokio::time::timeout(Duration::from_secs(10), loaded.next()).await;
        Ok(())
    }

    async fn eval(&self, expr: &str) -> Result<serde_json::Value> {
        let p = EvaluateParams::builder().expression(expr).await_promise(true).return_by_value(true).build().map_err(CaptureError::Script)?;
        let r = self.page.execute(p).await.map_err(cdp)?.result.clone();
        if let Some(ex) = r.exception_details {
            let msg = ex.exception.as_ref().and_then(|e| e.description.clone()).unwrap_or(ex.text);
            return Err(CaptureError::Script(msg));
        }
        Ok(r.result.value.unwrap_or(serde_json::Value::Null))
    }

    async fn screenshot(&self, w: u32, h: u32, scale: f64, format: ImageFormat) -> Result<Vec<u8>> {
        let (fmt, q) = match format {
            ImageFormat::Jpeg(q) => (CaptureScreenshotFormat::Jpeg, Some(q.min(100) as i64)),
            ImageFormat::Png => (CaptureScreenshotFormat::Png, None),
        };
        let mut p = CaptureScreenshotParams::builder()
            .format(fmt)
            .clip(Viewport { x: 0.0, y: 0.0, width: w as f64, height: h as f64, scale })
            .build();
        p.quality = q;
        let r = self.page.execute(p).await.map_err(cdp)?;
        use base64::Engine;
        let b = base64::engine::general_purpose::STANDARD.decode(AsRef::<str>::as_ref(&r.result.data)).map_err(cdp)?;
        if b.is_empty() {
            return Err(CaptureError::Empty);
        }
        Ok(b)
    }

    async fn shoot(&self, srv: &DeckServer, file: &str, size: (u32, u32), o: &CaptureOpts) -> Result<Vec<u8>> {
        self.open(srv, file, o.final_state).await?;
        if o.settle {
            self.eval(&format!("{EXTRACT_JS};hpSettle()")).await?;
        }
        if o.wait_ms > 0 {
            tokio::time::sleep(Duration::from_millis(o.wait_ms)).await;
        }
        let scale = match o.width {
            Some(px) => px as f64 / size.0 as f64,
            None => o.scale,
        };
        self.screenshot(size.0, size.1, scale, o.format).await
    }
}

/// Cỡ ảnh JPEG (rộng, cao) đọc từ khung SOF.
pub fn jpeg_size(b: &[u8]) -> Option<(u32, u32)> {
    let mut i = 2;
    while i + 9 <= b.len() {
        if b[i] != 0xFF {
            return None;
        }
        let m = b[i + 1];
        let n = u16::from_be_bytes([b[i + 2], b[i + 3]]) as usize;
        if (0xC0..=0xC3).contains(&m) {
            let h = u16::from_be_bytes([b[i + 5], b[i + 6]]) as u32;
            let w = u16::from_be_bytes([b[i + 7], b[i + 8]]) as u32;
            return Some((w, h));
        }
        i += 2 + n;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn devtools_active_port_parses_lf_and_crlf() {
        let dir = std::env::temp_dir().join(format!("opendeck-dtap-test-{:08x}", rand::random::<u32>()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("DevToolsActivePort");

        std::fs::write(&f, "50461\n/devtools/browser/f8095bdc-1234\n").unwrap();
        assert_eq!(parse_devtools_active_port(&dir).as_deref(), Some("ws://127.0.0.1:50461/devtools/browser/f8095bdc-1234"));

        std::fs::write(&f, "57048\r\n/devtools/browser/abc-def\r\n").unwrap();
        assert_eq!(parse_devtools_active_port(&dir).as_deref(), Some("ws://127.0.0.1:57048/devtools/browser/abc-def"));

        std::fs::write(&f, "0\n/devtools/browser/bad\n").unwrap();
        assert_eq!(parse_devtools_active_port(&dir), None);

        std::fs::write(&f, "57048\nno-leading-slash\n").unwrap();
        assert_eq!(parse_devtools_active_port(&dir), None);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn stderr_ws_parser_extracts_devtools_url() {
        assert_eq!(
            parse_ws_from_stderr_line("DevTools listening on ws://127.0.0.1:9222/devtools/browser/1234\r\n").as_deref(),
            Some("ws://127.0.0.1:9222/devtools/browser/1234")
        );
        assert_eq!(parse_ws_from_stderr_line("unrelated log ws://example.com/foo"), None);
    }

    #[test]
    fn owner_pid_and_profile_name_parsing() {
        assert!(is_opendeck_profile_name("opendeck-chrome-9536-31ba850d"));
        assert!(is_opendeck_profile_name("opendeck-vid-chrome-42-abcd1234"));
        assert!(!is_opendeck_profile_name("Default"));
        assert!(!is_opendeck_profile_name("User Data"));
        assert_eq!(extract_owner_pid("opendeck-chrome-9536-31ba850d"), Some(9536));
        assert_eq!(extract_owner_pid("opendeck-vid-chrome-42-abcd1234"), Some(42));
        assert_eq!(extract_owner_pid("opendeck-chrome-0-abcd"), None);
        assert_eq!(extract_owner_pid("opendeck-chrome-bad-abcd"), None);
    }

    #[test]
    fn cmdline_matcher_isolates_opendeck_profiles_only() {
        // Hồ sơ thường của người dùng: tuyệt đối không khớp
        assert_eq!(
            extract_opendeck_profile_from_cmdline(r#""C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe" --user-data-dir="C:\Users\Me\AppData\Local\Microsoft\Edge\User Data""#),
            None
        );
        assert_eq!(
            extract_opendeck_profile_from_cmdline("/usr/bin/google-chrome --user-data-dir=/home/me/.config/google-chrome"),
            None
        );
        // Hồ sơ OpenDeck (Windows có khoảng trắng + dấu ngoặc kép, Unix, video)
        assert_eq!(
            extract_opendeck_profile_from_cmdline(r#"msedge.exe --headless=new --user-data-dir="C:\Users\A B\AppData\Local\Temp\opendeck-chrome-9536-31ba850d" --remote-debugging-port=0"#).as_deref(),
            Some("opendeck-chrome-9536-31ba850d")
        );
        assert_eq!(
            extract_opendeck_profile_from_cmdline("chrome --user-data-dir=/tmp/opendeck-vid-chrome-123-ff00aa11").as_deref(),
            Some("opendeck-vid-chrome-123-ff00aa11")
        );
        assert!(is_chromium_process_name("/usr/bin/microsoft-edge-stable"));
        assert!(is_chromium_process_name(r"C:\Program Files\Microsoft\Edge\Application\msedge.exe"));
        assert!(!is_chromium_process_name("firefox.exe"));
    }

    #[test]
    fn cleanup_stale_temp_dirs_preserves_active_and_live_owners() {
        let root = std::env::temp_dir().join(format!("opendeck-cleanup-test-{:08x}", rand::random::<u32>()));
        let active_dir = root.join("opendeck-chrome-100-active");
        let live_other = root.join("opendeck-chrome-200-live");
        let stale_dead = root.join("opendeck-chrome-300-dead");
        let unrelated = root.join("keep-me-dir");
        for d in [&active_dir, &live_other, &stale_dead, &unrelated] {
            std::fs::create_dir_all(d).unwrap();
        }
        let mut active = HashSet::new();
        active.insert(profile_key("opendeck-chrome-100-active"));
        let mut live = HashSet::new();
        live.insert(200u32);

        let removed = cleanup_stale_temp_dirs_in(&root, &active, Some(&live), false);
        assert_eq!(removed, 1);
        assert!(active_dir.exists());
        assert!(live_other.exists());
        assert!(!stale_dead.exists());
        assert!(unrelated.exists());

        let removed2 = cleanup_stale_temp_dirs_in(&root, &active, Some(&live), true);
        assert_eq!(removed2, 1);
        assert!(active_dir.exists());
        assert!(!live_other.exists());
        assert!(unrelated.exists());

        let _ = std::fs::remove_dir_all(&root);
    }
}
