//! Chia sẻ bộ slide qua link (máy chủ phòng `/s/<mã>`): tạo link, cập nhật nội dung, đổi quyền, thống kê.

use crate::app::{App, Msg};
use crate::prefs::ShareRef;
use iced::Task;
use remote::relay::ShareInfo;
use serde_json::{json, Value};

/// Hạn dùng chọn được.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ttl { Never, Day, Week, Month }

impl Ttl {
    pub const ALL: [Ttl; 4] = [Ttl::Never, Ttl::Day, Ttl::Week, Ttl::Month];
    pub fn hours(self) -> Option<f64> { match self { Ttl::Never => None, Ttl::Day => Some(24.0), Ttl::Week => Some(168.0), Ttl::Month => Some(720.0) } }
}

impl std::fmt::Display for Ttl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self { Ttl::Never => "Không hết hạn", Ttl::Day => "1 ngày", Ttl::Week => "7 ngày", Ttl::Month => "30 ngày" })
    }
}

#[derive(Debug, Clone)]
pub enum Sh {
    /// Nạp lại thông tin link cho tab Chia sẻ ở màn sửa.
    Load,
    Open,
    Close,
    /// đăng lần đầu
    Create,
    /// đăng lại nội dung mới, giữ link
    Republish,
    Refresh,
    Download(bool),
    Enabled(bool),
    Pass(String),
    SetPass,
    ClearPass,
    Ttl(Ttl),
    Copy(String),
    OpenUrl,
    Delete,
    Server(String),
    Token(String),
    /// hiện ô token quản trị (nâng cao)
    Advanced,
    SaveServer,
    /// kết quả gọi máy chủ (thông báo khi thành công)
    Done(Result<ShareInfo, String>, &'static str),
    Deleted(Result<(), String>),
}

#[derive(Default)]
pub struct ShareUi {
    pub open: bool,
    pub busy: Option<&'static str>,
    pub err: Option<String>,
    pub info: Option<ShareInfo>,
    /// thiết lập trước khi tạo link
    pub download: bool,
    pub ttl: Option<Ttl>,
    pub pass: String,
    /// sửa địa chỉ máy chủ ngay trong hộp
    pub server: String,
    pub token: String,
    pub advanced: bool,
    /// trang web: (mã mục, tiêu đề) của bản đang mở, để hiện thống kê theo mục
    pub sections: Vec<(String, String)>,
}

impl ShareUi {
    pub fn ttl(&self) -> Ttl { self.ttl.unwrap_or(Ttl::Never) }
}

impl App {
    fn deck_key(&self) -> Option<String> { self.deck_path.as_ref().map(|p| p.to_string_lossy().into_owned()) }

    /// Máy chủ + quyền đăng: tài khoản đám mây nếu đã đăng nhập; không thì khoá phòng / token quản trị.
    pub(crate) fn share_cred(&self) -> Option<(String, String)> {
        let (cs, _, ct) = self.prefs.cloud();
        if !cs.trim().is_empty() && !ct.trim().is_empty() { return Some((cs, ct)) }
        let url = self.prefs.relay_url().trim().to_string();
        if url.is_empty() { return None }
        let tok = self.prefs.relay_room().filter(|r| r.server == url).map(|r| r.key).unwrap_or_else(|| self.prefs.relay_token());
        (!tok.trim().is_empty()).then_some((url, tok))
    }

    pub fn share_ref(&self) -> Option<ShareRef> { self.deck_key().and_then(|k| self.prefs.share_of(&k)) }

    /// Tạo file HTML không kèm ghi chú (chạy nền) rồi trả về nội dung.
    fn public_html(&self) -> Option<impl std::future::Future<Output = Result<Vec<u8>, String>>> {
        let d = self.deck.clone()?;
        let out = self.dirs.cache.join("share").join(format!("{}-pub.html", std::process::id()));
        Some(async move {
            tokio::task::spawn_blocking(move || {
                if let Some(p) = out.parent() { std::fs::create_dir_all(p).map_err(|e| e.to_string())? }
                let r = if d.is_web() { export::web_html(&d, &out, &|| false, true) } else { export::html_public(&d, &out, &|| false) };
                r.map_err(|e| format!("Không tạo được file: {e}"))?;
                let b = std::fs::read(&out).map_err(|e| e.to_string());
                let _ = std::fs::remove_file(&out);
                b
            }).await.map_err(|e| e.to_string())?
        })
    }

    fn share_call(&mut self, label: &'static str, ok: &'static str, f: impl std::future::Future<Output = Result<ShareInfo, String>> + Send + 'static) -> Task<Msg> {
        self.share.busy = Some(label);
        self.share.err = None;
        Task::perform(f, move |r| Msg::Share(Sh::Done(r, ok)))
    }

    fn share_patch(&mut self, label: &'static str, ok: &'static str, v: Value) -> Task<Msg> {
        let Some(r) = self.share_ref() else { return Task::none() };
        self.share_call(label, ok, async move { remote::relay::patch_share(&r.server, &r.id, &r.key, &v).await })
    }

    /// "web" với trang web, "deck" với bộ slide.
    fn share_kind(&self) -> &'static str { if self.deck.as_ref().is_some_and(|d| d.is_web()) { "web" } else { "deck" } }

    /// Mã và tiêu đề các mục của trang web đang mở.
    fn web_sections(&self) -> Vec<(String, String)> {
        let Some(d) = self.deck.as_ref().filter(|d| d.is_web()) else { return vec![] };
        deck::web::sections(d).into_iter().map(|(id, _, title)| (id, title)).collect()
    }

    pub fn share_update(&mut self, m: Sh) -> Task<Msg> {
        match m {
            Sh::Load => {
                self.share.err = None;
                self.share.server = self.prefs.relay_url();
                self.share.token = self.prefs.relay_token();
                self.share.info = None;
                if self.share_ref().is_some() { self.share_update(Sh::Refresh) } else { Task::none() }
            }
            Sh::Open if self.page == crate::app::Page::Edit && self.showing.is_none() => {
                self.menu = None;
                self.side = true;
                self.update(Msg::EditLeft(crate::app::LeftTab::Share))
            }
            Sh::Open => {
                self.menu = None;
                // chưa có tài khoản / máy chủ: hỏi đăng nhập bằng popup trước
                if self.share_cred().is_none() && self.share_ref().is_none() {
                    return self.cloud_update(crate::cloudctl::Cl::LoginOpen(crate::cloudctl::After::Share));
                }
                self.share.open = true;
                self.share.err = None;
                self.share.server = self.prefs.relay_url();
                self.share.token = self.prefs.relay_token();
                self.share.info = None;
                let t = if self.share_ref().is_some() { self.share_update(Sh::Refresh) } else { Task::none() };
                Task::batch([t, self.sync()])
            }
            Sh::Close => { self.share.open = false; self.share.busy = None; self.sync() }
            Sh::Refresh => {
                let Some(r) = self.share_ref() else { return Task::none() };
                self.share_call("Đang tải…", "", async move { remote::relay::get_share(&r.server, &r.id, &r.key).await })
            }
            Sh::Create => {
                let Some((server, tok)) = self.share_cred() else { self.share.err = Some("Chưa có máy chủ phòng. Nhập địa chỉ và token ở dưới.".into()); return Task::none() };
                let Some(html) = self.public_html() else { return Task::none() };
                let title = self.deck.as_ref().map(|d| d.title.clone()).unwrap_or_default();
                let mut set = serde_json::Map::new();
                if self.share.download { set.insert("download".into(), json!(true)); }
                if let Some(h) = self.share.ttl().hours() { set.insert("ttlHours".into(), json!(h)); }
                if !self.share.pass.trim().is_empty() { set.insert("password".into(), json!(self.share.pass.trim())); }
                self.share.pass.clear();
                let set = Value::Object(set);
                let kind = self.share_kind();
                self.share_call("Đang đăng…", "Đã tạo link chia sẻ", async move {
                    let b = html.await?;
                    remote::relay::publish_share(&server, &tok, &title, b, kind, &set).await
                })
            }
            Sh::Republish => {
                let (Some(r), Some(html)) = (self.share_ref(), self.public_html()) else { return Task::none() };
                let title = self.deck.as_ref().map(|d| d.title.clone()).unwrap_or_default();
                let kind = self.share_kind();
                self.share_call("Đang cập nhật…", "Đã cập nhật nội dung, link giữ nguyên", async move {
                    let b = html.await?;
                    let s = remote::relay::update_share(&r.server, &r.id, &r.key, b, kind).await?;
                    if s.title != title { return remote::relay::patch_share(&r.server, &r.id, &r.key, &json!({"title": title})).await }
                    Ok(s)
                })
            }
            Sh::Download(b) => {
                if self.share_ref().is_none() { self.share.download = b; return Task::none() }
                self.share_patch("Đang lưu…", if b { "Người xem tải được bộ slide" } else { "Đã tắt tải về" }, json!({"download": b}))
            }
            Sh::Enabled(b) => self.share_patch("Đang lưu…", if b { "Đã mở lại link" } else { "Đã thu hồi link" }, json!({"enabled": b})),
            Sh::Ttl(t) => {
                self.share.ttl = Some(t);
                if self.share_ref().is_none() { return Task::none() }
                self.share_patch("Đang lưu…", "Đã đổi hạn dùng", json!({"ttlHours": t.hours()}))
            }
            Sh::Pass(p) => { self.share.pass = p; Task::none() }
            Sh::SetPass => {
                let p = self.share.pass.trim().to_string();
                if p.is_empty() || self.share_ref().is_none() { return Task::none() }
                self.share.pass.clear();
                self.share_patch("Đang lưu…", "Đã đặt mật khẩu", json!({"password": p}))
            }
            Sh::ClearPass => self.share_patch("Đang lưu…", "Đã bỏ mật khẩu", json!({"password": null})),
            Sh::Copy(s) => { self.toast("Đã chép"); iced::clipboard::write(s) }
            Sh::OpenUrl => {
                if let Some(i) = &self.share.info { if let Err(e) = open::that_detached(&i.url) { self.toast(format!("Không mở được: {e}")) } }
                Task::none()
            }
            Sh::Delete => {
                let Some(r) = self.share_ref() else { return Task::none() };
                self.share.busy = Some("Đang gỡ…");
                Task::perform(async move { remote::relay::delete_share(&r.server, &r.id, &r.key).await }, |r| Msg::Share(Sh::Deleted(r)))
            }
            Sh::Deleted(r) => {
                self.share.busy = None;
                match r {
                    Ok(()) => {
                        if let Some(k) = self.deck_key() { self.prefs.set_share(&k, None); self.save_prefs(); }
                        self.share.info = None;
                        self.toast("Đã gỡ link, người xem không mở được nữa");
                    }
                    Err(e) => self.share.err = Some(e),
                }
                Task::none()
            }
            Sh::Advanced => { self.share.advanced = !self.share.advanced; Task::none() }
            Sh::Server(s) => { self.share.server = s; Task::none() }
            Sh::Token(s) => { self.share.token = s; Task::none() }
            Sh::SaveServer => {
                let (u, t) = (self.share.server.trim().to_string(), self.share.token.trim().to_string());
                self.prefs.set_relay(&u, &t);
                self.save_prefs();
                self.remote.relay_url = u;
                self.remote.relay_token = t;
                self.share.err = None;
                self.toast("Đã lưu máy chủ");
                Task::none()
            }
            Sh::Done(r, ok) => {
                self.share.busy = None;
                self.share.sections = self.web_sections();
                match r {
                    Ok(info) => {
                        // lần đầu: nhớ khoá sửa cho bộ slide này
                        if let (Some(k), Some(key)) = (self.deck_key(), info.key.clone()) {
                            if self.share_ref().is_none_or(|r| r.id != info.id || r.key != key) {
                                let server = self.share_ref().map(|r| r.server).or_else(|| self.share_cred().map(|c| c.0)).unwrap_or_default();
                                self.prefs.set_share(&k, Some(&ShareRef { server, id: info.id.clone(), key }));
                                self.save_prefs();
                            }
                        }
                        self.share.download = info.download;
                        self.share.info = Some(info);
                        if !ok.is_empty() { self.toast(ok) }
                    }
                    Err(e) => self.share.err = Some(e),
                }
                Task::none()
            }
        }
    }
}

/// Số ms → "1 phút 5 giây".
pub fn dur(ms: u64) -> String {
    let s = ms / 1000;
    match s { 0..=59 => format!("{s} giây"), 60..=3599 => format!("{} phút {} giây", s / 60, s % 60), _ => format!("{} giờ {} phút", s / 3600, s % 3600 / 60) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dur_vi() {
        assert_eq!(dur(4_000), "4 giây");
        assert_eq!(dur(65_000), "1 phút 5 giây");
        assert_eq!(dur(3_720_000), "1 giờ 2 phút");
        assert_eq!(Ttl::Week.hours(), Some(168.0));
        assert_eq!(Ttl::Never.to_string(), "Không hết hạn");
    }
}
