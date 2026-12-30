//! Tìm Chrome/Chromium/Edge trên máy (có hỗ trợ danh sách dự phòng khi một trình duyệt lỗi chụp ảnh).

use std::collections::HashSet;
use std::path::{Path, PathBuf};

fn dedup_key(p: &Path) -> String {
    let s = p.to_string_lossy().into_owned();
    if cfg!(windows) { s.to_ascii_lowercase() } else { s }
}

/// Trả về toàn bộ trình duyệt nhân Chromium có trên máy theo thứ tự ưu tiên:
/// biến `OPENDECK_CHROME`, `PATH`, rồi đường dẫn cài chuẩn trên Windows / macOS / Linux.
pub fn find_chromes() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut push = |p: PathBuf| {
        if p.is_file() && seen.insert(dedup_key(&p)) {
            out.push(p);
        }
    };
    if let Some(p) = std::env::var_os("OPENDECK_CHROME").map(PathBuf::from) {
        push(p);
    }
    let names: &[&str] = if cfg!(windows) {
        &["chrome.exe", "msedge.exe"]
    } else {
        &["google-chrome", "google-chrome-stable", "chromium", "chromium-browser", "chrome", "microsoft-edge", "microsoft-edge-stable"]
    };
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            for n in names {
                push(dir.join(n));
            }
        }
    }
    if cfg!(windows) {
        for var in ["PROGRAMFILES", "PROGRAMFILES(X86)", "LOCALAPPDATA"] {
            if let Some(base) = std::env::var_os(var).map(PathBuf::from) {
                push(base.join(r"Google\Chrome\Application\chrome.exe"));
                push(base.join(r"Chromium\Application\chrome.exe"));
                push(base.join(r"Microsoft\Edge\Application\msedge.exe"));
            }
        }
    } else if cfg!(target_os = "macos") {
        let apps = [
            "Google Chrome.app/Contents/MacOS/Google Chrome",
            "Chromium.app/Contents/MacOS/Chromium",
            "Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
        ];
        for a in apps {
            push(Path::new("/Applications").join(a));
            if let Some(h) = std::env::var_os("HOME") {
                push(Path::new(&h).join("Applications").join(a));
            }
        }
    } else {
        for p in [
            "/usr/bin/google-chrome",
            "/usr/bin/chromium",
            "/usr/bin/chromium-browser",
            "/snap/bin/chromium",
            "/opt/google/chrome/chrome",
            "/usr/bin/microsoft-edge",
            "/usr/bin/microsoft-edge-stable",
            "/opt/microsoft/msedge/msedge",
        ] {
            push(PathBuf::from(p));
        }
    }
    out
}

/// Trình duyệt nhân Chromium ưu tiên đầu tiên trên máy.
pub fn find_chrome() -> Option<PathBuf> {
    find_chromes().into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_chromes_has_no_duplicates() {
        let list = find_chromes();
        let keys: HashSet<String> = list.iter().map(|p| dedup_key(p)).collect();
        assert_eq!(list.len(), keys.len());
    }
}
