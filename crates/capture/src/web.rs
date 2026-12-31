//! Mở trang web công khai trong Chrome ẩn (cho clone web). Khác với chụp slide: được ra Internet, nhưng mọi yêu cầu
//! tới máy này hoặc mạng nội bộ (127/8, 10/8, 172.16/12, 192.168/16, 169.254/16, 100.64/10, ::1, fc00::/7, fe80::/10)
//! đều bị chặn, kể cả tên miền trỏ về địa chỉ nội bộ.

use crate::{cdp, Capturer, CaptureError, Result};
use chromiumoxide::cdp::browser_protocol::dom::Rgba;
use chromiumoxide::cdp::browser_protocol::emulation::{SetDefaultBackgroundColorOverrideParams, SetDeviceMetricsOverrideParams};
use chromiumoxide::cdp::browser_protocol::fetch::{self, ContinueRequestParams, EventRequestPaused, FailRequestParams, RequestPattern};
use chromiumoxide::cdp::browser_protocol::network::ErrorReason;
use chromiumoxide::cdp::browser_protocol::page::{CaptureScreenshotFormat, CaptureScreenshotParams, EventLoadEventFired, NavigateParams, Viewport};
use chromiumoxide::cdp::browser_protocol::target::CreateTargetParams;
use chromiumoxide::cdp::js_protocol::runtime::EvaluateParams;
use chromiumoxide::Page;
use futures::StreamExt;
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::task::JoinHandle;

/// Địa chỉ IP có phải ngoài Internet công khai không.
pub fn ip_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            let o = v.octets();
            !(v.is_loopback() || v.is_private() || v.is_link_local() || v.is_unspecified() || v.is_broadcast() || v.is_multicast()
                || o[0] == 0 || (o[0] == 100 && (64..128).contains(&o[1])) || (o[0] == 198 && (o[1] == 18 || o[1] == 19)) || o[0] >= 240)
        }
        IpAddr::V6(v) => {
            if let Some(m) = v.to_ipv4_mapped() { return ip_public(IpAddr::V4(m)) }
            let s = v.segments()[0];
            !(v.is_loopback() || v.is_unspecified() || v.is_multicast() || (s & 0xfe00) == 0xfc00 || (s & 0xffc0) == 0xfe80)
        }
    }
}

/// Tách (scheme, host) từ URL tuyệt đối.
fn scheme_host(url: &str) -> Option<(String, String)> {
    let (scheme, rest) = url.split_once("://")?;
    let auth = rest.split(['/', '?', '#']).next()?;
    let auth = auth.rsplit('@').next()?;
    let host = if let Some(h) = auth.strip_prefix('[') { h.split(']').next()?.to_string() } else { auth.split(':').next()?.to_string() };
    Some((scheme.to_ascii_lowercase(), host.to_ascii_lowercase()))
}

/// Bộ kiểm địa chỉ có nhớ kết quả phân giải tên miền.
#[derive(Clone, Default)]
pub struct PublicGuard(Arc<Mutex<HashMap<String, bool>>>);

impl PublicGuard {
    pub fn new() -> Self { Self::default() }

    /// URL http(s) có trỏ ra Internet công khai không (phân giải DNS, mọi địa chỉ đều phải công khai).
    pub async fn allowed(&self, url: &str) -> bool {
        if url.starts_with("data:") || url.starts_with("blob:") || url == "about:blank" { return true }
        let Some((scheme, host)) = scheme_host(url) else { return false };
        if scheme != "http" && scheme != "https" { return false }
        if host.is_empty() || host == "localhost" || host.ends_with(".localhost") || host.ends_with(".local") || host.ends_with(".internal") { return false }
        if let Some(v) = self.0.lock().unwrap().get(&host) { return *v }
        let ok = match host.parse::<IpAddr>() {
            Ok(ip) => ip_public(ip),
            Err(_) => match tokio::time::timeout(Duration::from_secs(8), tokio::net::lookup_host((host.as_str(), 443))).await {
                Ok(Ok(it)) => { let v: Vec<_> = it.collect(); !v.is_empty() && v.iter().all(|a| ip_public(a.ip())) }
                _ => false,
            },
        };
        self.0.lock().unwrap().insert(host, ok);
        ok
    }
}

/// Một tab đang mở trang web.
pub struct WebTab {
    page: Page,
    guard: JoinHandle<()>,
    pub width: u32,
    pub height: u32,
}

impl Capturer {
    /// Mở `url` trong cửa sổ `w`×`h` (px CSS), đợi tải xong và thêm `wait_ms`. Chỉ cho tải từ Internet công khai.
    pub async fn open_web(&self, url: &str, w: u32, h: u32, wait_ms: u64, check: PublicGuard) -> Result<WebTab> {
        if !check.allowed(url).await {
            return Err(CaptureError::Script("Chỉ mở được trang web công khai (http/https), không mở được địa chỉ trong máy hay mạng nội bộ.".into()));
        }
        let target = CreateTargetParams::builder().url("about:blank").new_window(true).build().map_err(CaptureError::Cdp)?;
        let page = self.browser.new_page(target).await.map_err(cdp)?;
        page.execute(SetDeviceMetricsOverrideParams::new(w as i64, h as i64, 1.0, false)).await.map_err(cdp)?;
        let _ = page.set_user_agent(crate::web::UA).await;
        let mut paused = page.event_listener::<EventRequestPaused>().await.map_err(cdp)?;
        let p2 = page.clone();
        let guard = tokio::spawn(async move {
            while let Some(ev) = paused.next().await {
                let (p, c, ev) = (p2.clone(), check.clone(), ev.clone());
                // kiểm song song: một tên miền chậm không chặn cả trang
                tokio::spawn(async move {
                    let id = ev.request_id.clone();
                    if c.allowed(&ev.request.url).await {
                        let _ = p.execute(ContinueRequestParams::new(id)).await;
                    } else {
                        let _ = p.execute(FailRequestParams::new(id, ErrorReason::BlockedByClient)).await;
                    }
                });
            }
        });
        page.execute(fetch::EnableParams::builder().pattern(RequestPattern::builder().url_pattern("*").build()).build()).await.map_err(cdp)?;
        let tab = WebTab { page, guard, width: w, height: h };
        let mut loaded = tab.page.event_listener::<EventLoadEventFired>().await.map_err(cdp)?;
        let nav = tab.page.execute(NavigateParams::new(url)).await.map_err(cdp)?;
        // trang không tải được (mạng, tên miền sai, bị chặn): báo lỗi, đừng dựng slide từ trang báo lỗi của Chrome
        if let Some(e) = nav.result.error_text.clone().filter(|e| !e.is_empty()) {
            tab.close().await;
            return Err(CaptureError::Load(e));
        }
        let _ = tokio::time::timeout(Duration::from_secs(25), loaded.next()).await;
        if wait_ms > 0 { tokio::time::sleep(Duration::from_millis(wait_ms)).await }
        // yêu cầu bị chặn ở tầng Fetch thì Chrome không báo lỗi lúc điều hướng mà hiện trang lỗi riêng
        let href = tab.eval("location.href").await.ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
        if href.starts_with("chrome-error:") {
            tab.close().await;
            return Err(CaptureError::Load("không tải được hoặc địa chỉ bị chặn".into()));
        }
        Ok(tab)
    }

    /// Mở URL cục bộ (`http://127.0.0.1:<port>/...`) để chụp DOM snapshot Tầng 2 (SPA/React/Babel/Tailwind).
    /// Bắt buộc loopback `127.0.0.1` để đảm bảo an toàn tuyệt đối.
    pub async fn open_local_page(&self, url: &str, w: u32, h: u32, wait_ms: u64) -> Result<WebTab> {
        if !url.starts_with("http://127.0.0.1:") {
            return Err(CaptureError::Script("open_local_page chỉ cho phép địa chỉ loopback 127.0.0.1.".into()));
        }
        let target = CreateTargetParams::builder().url("about:blank").new_window(true).build().map_err(CaptureError::Cdp)?;
        let page = self.browser.new_page(target).await.map_err(cdp)?;
        page.execute(SetDeviceMetricsOverrideParams::new(w as i64, h as i64, 1.0, false)).await.map_err(cdp)?;
        let guard = tokio::spawn(async {});
        let tab = WebTab { page, guard, width: w, height: h };
        let mut loaded = tab.page.event_listener::<EventLoadEventFired>().await.map_err(cdp)?;
        let nav = tab.page.execute(NavigateParams::new(url)).await.map_err(cdp)?;
        if let Some(e) = nav.result.error_text.clone().filter(|e| !e.is_empty()) {
            tab.close().await;
            return Err(CaptureError::Load(e));
        }
        let _ = tokio::time::timeout(Duration::from_secs(20), loaded.next()).await;
        if wait_ms > 0 {
            tokio::time::sleep(Duration::from_millis(wait_ms)).await;
        }
        let _ = tab.eval("document.fonts && document.fonts.ready ? document.fonts.ready.then(() => 1) : 1").await;
        Ok(tab)
    }
}

pub const UA: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0 Safari/537.36";

impl WebTab {
    pub async fn eval(&self, expr: &str) -> Result<serde_json::Value> {
        let p = EvaluateParams::builder().expression(expr).await_promise(true).return_by_value(true).build().map_err(CaptureError::Script)?;
        let r = self.page.execute(p).await.map_err(cdp)?.result.clone();
        if let Some(ex) = r.exception_details {
            let msg = ex.exception.as_ref().and_then(|e| e.description.clone()).unwrap_or(ex.text);
            return Err(CaptureError::Script(msg));
        }
        Ok(r.result.value.unwrap_or(serde_json::Value::Null))
    }

    /// Chụp PNG vùng (x, y, w, h) theo px CSS của trang (kể cả ngoài màn hình), phóng `scale`.
    pub async fn shot(&self, x: f64, y: f64, w: f64, h: f64, scale: f64) -> Result<Vec<u8>> {
        let mut p = CaptureScreenshotParams::builder().format(CaptureScreenshotFormat::Png).clip(Viewport { x, y, width: w, height: h, scale }).build();
        p.capture_beyond_viewport = Some(true);
        let r = self.page.execute(p).await.map_err(cdp)?;
        use base64::Engine;
        let b = base64::engine::general_purpose::STANDARD.decode(AsRef::<str>::as_ref(&r.result.data)).map_err(cdp)?;
        if b.is_empty() { return Err(CaptureError::Empty) }
        Ok(b)
    }

    /// Bật/tắt nền trong suốt khi chụp (để chụp riêng canvas/video mà không dính nền trắng).
    pub async fn transparent(&self, on: bool) -> Result<()> {
        let mut p = SetDefaultBackgroundColorOverrideParams::default();
        if on { p.color = Some(Rgba { r: 0, g: 0, b: 0, a: Some(0.0) }) }
        self.page.execute(p).await.map_err(cdp)?;
        Ok(())
    }

    pub async fn close(self) {
        self.guard.abort();
        let _ = tokio::time::timeout(Duration::from_secs(5), self.page.close()).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_ips_blocked() {
        for s in ["127.0.0.1", "10.1.2.3", "172.20.0.1", "192.168.1.1", "169.254.169.254", "100.100.1.1", "0.0.0.0", "::1", "fd00::1", "fe80::1", "::ffff:127.0.0.1"] {
            assert!(!ip_public(s.parse().unwrap()), "{s}");
        }
        for s in ["8.8.8.8", "142.250.1.1", "2606:4700::1111"] {
            assert!(ip_public(s.parse().unwrap()), "{s}");
        }
    }

    #[test]
    fn host_parsing() {
        assert_eq!(scheme_host("https://user@Example.com:8080/a?b").unwrap(), ("https".into(), "example.com".into()));
        assert_eq!(scheme_host("http://[::1]:80/").unwrap().1, "::1");
    }

    #[tokio::test]
    async fn guard_rejects_local() {
        let g = PublicGuard::new();
        assert!(!g.allowed("http://localhost:3000/").await);
        assert!(!g.allowed("http://127.0.0.1/").await);
        assert!(!g.allowed("file:///etc/passwd").await);
        assert!(!g.allowed("http://192.168.0.1/").await);
        assert!(g.allowed("data:image/png;base64,AAAA").await);
    }
}
