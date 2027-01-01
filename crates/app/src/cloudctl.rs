//! Workspace đám mây trong app: đăng nhập email + mật khẩu, danh sách bộ slide của nhóm, mở bộ slide
//! từ máy chủ, đưa bộ đang mở lên, lưu phiên bản mới (báo xung đột nếu người khác lưu trước),
//! bình luận theo slide, ai đang mở cùng.

use crate::app::{App, Msg, Page};
use crate::prefs::CloudRef;
use iced::Task;
use remote::cloud::{Cloud, CloudDeck, CloudError, CommentInfo, Folder, Person, WsUser};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Gửi "đang mở" bao lâu một lần.
const PRESENCE_EVERY: Duration = Duration::from_secs(30);

/// Việc làm tiếp sau khi đăng nhập xong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum After { Page, Panel, Share }

#[derive(Debug, Clone)]
pub enum Cl {
    /// mở popup đăng nhập
    LoginOpen(After),
    LoginClose,
    ShowPass,
    EditServer,
    Server(String),
    Email(String),
    Pass(String),
    Name(String),
    Invite(String),
    /// true = hộp tạo tài khoản
    Signup(bool),
    Login,
    /// (máy chủ, token, tài khoản)
    Auth(Result<(String, String, WsUser), String>),
    Logout,
    /// tài khoản đọc từ `/me` (mở app với phiên đã lưu)
    Me(Result<WsUser, CloudError>),
    /// như `Me` nhưng đọc lúc mở app: phiên hết hạn thì chỉ về trạng thái chưa đăng nhập, không bật popup
    Boot(Result<WsUser, CloudError>),
    Refresh,
    Listed(Result<(Vec<CloudDeck>, Vec<Folder>), CloudError>),
    Filter(Option<String>),
    Search(String),
    /// mở bộ slide trên đám mây (tải về rồi mở)
    Open(String),
    Opened(Result<(CloudDeck, PathBuf), String>),
    PanelOpen,
    PanelClose,
    /// đưa bộ đang mở lên (thư mục)
    Upload(Option<String>),
    UploadFolder(Option<String>),
    Save,
    /// lưu đè dù có bản mới hơn
    Force,
    /// bỏ bản ở máy, tải bản mới nhất
    TakeTheirs,
    /// lưu bản ở máy thành bộ slide riêng
    SaveCopy,
    Saved(Result<CloudDeck, CloudError>, &'static str),
    Info(Result<CloudDeck, CloudError>),
    Note(String),
    Text(String),
    Comment,
    Comments(Result<Vec<CommentInfo>, CloudError>),
    Resolve(String, bool),
    Pres(Result<remote::cloud::Presence, CloudError>),
    /// mở trang workspace trên trình duyệt (None = trang chính)
    Web(Option<String>),
}

#[derive(Default)]
pub struct CloudUi {
    pub server: String,
    pub email: String,
    pub pass: String,
    pub name: String,
    pub invite: String,
    pub signup: bool,
    /// popup đăng nhập đang mở (và việc làm tiếp)
    pub login: Option<After>,
    pub show_pass: bool,
    pub edit_server: bool,
    pub busy: Option<&'static str>,
    pub err: Option<String>,
    pub user: Option<WsUser>,
    pub decks: Vec<CloudDeck>,
    pub folders: Vec<Folder>,
    /// None = tất cả; Some("") = ngoài thư mục; Some(id) = thư mục
    pub filter: Option<String>,
    pub search: String,
    pub loaded: bool,
    /// hộp "Đám mây" của bộ slide đang mở
    pub panel: bool,
    pub info: Option<CloudDeck>,
    pub comments: Vec<CommentInfo>,
    pub text: String,
    pub note: String,
    pub upload_folder: Option<String>,
    /// (phiên bản trên máy chủ, người lưu)
    pub conflict: Option<(u32, String)>,
    pub others: Vec<Person>,
    pub remote_version: u32,
    pub(crate) pres_at: Option<Instant>,
}

impl CloudUi {
    pub fn shown(&self) -> Vec<&CloudDeck> {
        let q = self.search.trim().to_lowercase();
        self.decks.iter().filter(|d| match self.filter.as_deref() { None => true, Some("") => d.folder.is_none(), Some(f) => d.folder.as_deref() == Some(f) })
            .filter(|d| q.is_empty() || d.title.to_lowercase().contains(&q)).collect()
    }
    pub fn folder_name(&self, id: &str) -> Option<&str> { self.folders.iter().find(|f| f.id == id).map(|f| f.name.as_str()) }
}

fn msg_of(e: CloudError) -> String { e.to_string() }

/// Nén thư mục bộ slide và tạo bản xem trên web (không kèm ghi chú).
fn pack(deck: std::sync::Arc<deck::Deck>, cache: PathBuf) -> impl std::future::Future<Output = Result<(Vec<u8>, Vec<u8>, u32), String>> {
    async move {
        tokio::task::spawn_blocking(move || {
            std::fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
            let stamp = format!("{}-{}", std::process::id(), crate::remotectl::now_ms());
            let z = cache.join(format!("{stamp}.zip"));
            let h = cache.join(format!("{stamp}.html"));
            export::export_zip(&deck.root, &z).map_err(|e| format!("Không nén được bộ slide: {e}"))?;
            let zip = std::fs::read(&z).map_err(|e| e.to_string());
            let _ = std::fs::remove_file(&z);
            let html = export::html_public(&deck, &h, &|| false).ok().and_then(|_| std::fs::read(&h).ok()).unwrap_or_default();
            let _ = std::fs::remove_file(&h);
            Ok((zip?, html, deck.slides.len() as u32))
        }).await.map_err(|e| e.to_string())?
    }
}

impl App {
    pub fn cloud_client(&self) -> Option<Cloud> {
        let (s, _, t) = self.prefs.cloud();
        (!s.trim().is_empty() && !t.trim().is_empty()).then(|| Cloud::resume(&s, &t))
    }

    /// (tên, email) của người đang đăng nhập; chưa tải được tên thì dùng email.
    pub fn cloud_who(&self) -> Option<(String, String)> {
        let (s, em, t) = self.prefs.cloud();
        if s.trim().is_empty() || t.trim().is_empty() { return None }
        let u = self.cloud.user.as_ref();
        let email = u.map(|u| u.email.clone()).filter(|e| !e.is_empty()).unwrap_or(em);
        let name = u.map(|u| u.name.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| email.clone());
        Some((name, email))
    }

    /// Mở app với phiên đã lưu: đọc tên để hiện avatar.
    pub fn cloud_boot(&self) -> Task<Msg> {
        let Some(c) = self.cloud_client() else { return Task::none() };
        Task::perform(async move { c.me().await }, |r| Msg::Cloud(Cl::Boot(r)))
    }

    fn cloud_key(&self) -> Option<String> { self.deck_path.as_ref().map(|p| p.to_string_lossy().into_owned()) }

    /// Bộ slide đang mở có gắn với đám mây (cùng máy chủ đang đăng nhập) không.
    pub fn cloud_ref(&self) -> Option<CloudRef> {
        let r = self.cloud_key().and_then(|k| self.prefs.cloud_of(&k))?;
        let (s, _, _) = self.prefs.cloud();
        (remote::relay::norm_base(&s) == remote::relay::norm_base(&r.server)).then_some(r)
    }

    fn cloud_dir(&self, id: &str) -> PathBuf { self.dirs.decks.join("Đám mây").join(id) }

    fn cloud_busy(&mut self, label: &'static str) { self.cloud.busy = Some(label); self.cloud.err = None; }

    fn cloud_fail(&mut self, e: CloudError) {
        self.cloud.busy = None;
        if let CloudError::Auth(m) = &e {
            // phiên hết hạn: về hộp đăng nhập
            let (s, em, _) = self.prefs.cloud();
            self.prefs.set_cloud(&s, &em, "");
            self.save_prefs();
            self.maket_refresh();
            self.cloud.user = None;
            self.cloud.panel = false;
            self.cloud.login = Some(After::Page);
            self.cloud.err = Some(format!("{m} Hãy đăng nhập lại."));
            return;
        }
        self.cloud.err = Some(msg_of(e));
    }

    fn cloud_list(&mut self) -> Task<Msg> {
        let Some(c) = self.cloud_client() else { return Task::none() };
        self.cloud_busy("Đang tải danh sách…");
        Task::perform(async move { Ok((c.decks(None, false).await?, c.folders().await?)) }, |r| Msg::Cloud(Cl::Listed(r)))
    }

    fn cloud_comments(&self) -> Task<Msg> {
        let (Some(c), Some(r)) = (self.cloud_client(), self.cloud_ref()) else { return Task::none() };
        Task::perform(async move { c.comments(&r.id, None).await }, |r| Msg::Cloud(Cl::Comments(r)))
    }

    fn cloud_info(&self) -> Task<Msg> {
        let (Some(c), Some(r)) = (self.cloud_client(), self.cloud_ref()) else { return Task::none() };
        Task::perform(async move { c.deck(&r.id).await }, |r| Msg::Cloud(Cl::Info(r)))
    }

    /// Gọi trong tick: báo đang mở bộ slide, mỗi 30 giây.
    pub fn cloud_tick(&mut self) -> Task<Msg> {
        if !matches!(self.page, Page::Deck | Page::Edit) && self.showing.is_none() { return Task::none() }
        if self.cloud.pres_at.is_some_and(|t| t.elapsed() < PRESENCE_EVERY) { return Task::none() }
        let (Some(c), Some(r)) = (self.cloud_client(), self.cloud_ref()) else { return Task::none() };
        self.cloud.pres_at = Some(Instant::now());
        let editing = self.page == Page::Edit;
        let slide = self.idx as u32;
        Task::perform(async move { c.presence(&r.id, editing, slide).await }, |r| Msg::Cloud(Cl::Pres(r)))
    }

    fn cloud_send(&mut self, force: bool) -> Task<Msg> {
        let (Some(c), Some(r), Some(d)) = (self.cloud_client(), self.cloud_ref(), self.deck.clone()) else { return Task::none() };
        self.cloud_busy("Đang lưu lên đám mây…");
        let note = std::mem::take(&mut self.cloud.note).trim().to_string();
        let p = pack(d, self.dirs.cache.join("cloud"));
        Task::perform(async move {
            let (zip, html, n) = p.await.map_err(CloudError::Other)?;
            let info = c.save(&r.id, r.version, &note, n, zip, force).await?;
            if !html.is_empty() { let _ = c.put_preview(&info.id, info.version, html).await; }
            Ok(info)
        }, |r| Msg::Cloud(Cl::Saved(r, "Đã lưu phiên bản mới lên đám mây")))
    }

    fn cloud_upload(&mut self, folder: Option<String>, title: Option<String>) -> Task<Msg> {
        let (Some(c), Some(d)) = (self.cloud_client(), self.deck.clone()) else { return Task::none() };
        self.cloud_busy("Đang đưa lên đám mây…");
        let title = title.unwrap_or_else(|| d.title.clone());
        let p = pack(d, self.dirs.cache.join("cloud"));
        Task::perform(async move {
            let (zip, html, n) = p.await.map_err(CloudError::Other)?;
            let info = c.upload(&title, folder.as_deref(), n, zip).await?;
            if !html.is_empty() { let _ = c.put_preview(&info.id, info.version, html).await; }
            Ok(info)
        }, |r| Msg::Cloud(Cl::Saved(r, "Đã đưa bộ slide lên đám mây")))
    }

    fn cloud_open(&mut self, id: String) -> Task<Msg> {
        let Some(c) = self.cloud_client() else { return Task::none() };
        self.cloud_busy("Đang tải bộ slide…");
        let dest = self.cloud_dir(&id);
        let dest_key = std::fs::canonicalize(&dest).unwrap_or(dest.clone()).to_string_lossy().into_owned();
        let have = self.prefs.cloud_of(&dest_key).map(|r| r.version).filter(|_| dest.join("deck.json").is_file() || dest.is_dir());
        let cache = self.dirs.cache.join("cloud");
        Task::perform(async move {
            let info = c.deck(&id).await.map_err(msg_of)?;
            if have == Some(info.version) && dest.is_dir() { return Ok((info, dest)) }
            let (_, bytes) = c.download(&id, None).await.map_err(msg_of)?;
            tokio::task::spawn_blocking(move || {
                std::fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
                // bản cũ ở máy (có thể đang sửa dở): cất vào thư mục đệm, không xoá mất
                if dest.is_dir() {
                    let bak = cache.join(format!("ban-cu-{}-{}", info.id, crate::remotectl::now_ms()));
                    let _ = std::fs::rename(&dest, &bak);
                }
                let z = cache.join(format!("{}.zip", info.id));
                std::fs::write(&z, &bytes).map_err(|e| e.to_string())?;
                if let Some(p) = dest.parent() { std::fs::create_dir_all(p).map_err(|e| e.to_string())? }
                let r = deck::extract_zip(&z, &dest).map_err(|e| e.to_string());
                let _ = std::fs::remove_file(&z);
                r.map(|_| (info, dest))
            }).await.map_err(|e| e.to_string())?
        }, |r| Msg::Cloud(Cl::Opened(r)))
    }

    pub fn cloud_update(&mut self, m: Cl) -> Task<Msg> {
        match m {
            Cl::LoginOpen(after) => {
                self.menu = None;
                let (s, em, _) = self.prefs.cloud();
                if self.cloud.server.trim().is_empty() { self.cloud.server = if s.is_empty() { self.prefs.relay_url() } else { s } }
                if self.cloud.email.is_empty() { self.cloud.email = em }
                self.cloud.edit_server = self.cloud.server.trim().is_empty();
                self.cloud.login = Some(after);
                self.cloud.err = None;
                self.sync()
            }
            Cl::LoginClose => { self.cloud.login = None; self.cloud.busy = None; self.cloud.err = None; self.sync() }
            Cl::ShowPass => { self.cloud.show_pass = !self.cloud.show_pass; Task::none() }
            Cl::EditServer => { self.cloud.edit_server = !self.cloud.edit_server; Task::none() }
            Cl::Server(s) => { self.cloud.server = s; Task::none() }
            Cl::Email(s) => { self.cloud.email = s; Task::none() }
            Cl::Pass(s) => { self.cloud.pass = s; Task::none() }
            Cl::Name(s) => { self.cloud.name = s; Task::none() }
            Cl::Invite(s) => { self.cloud.invite = s; Task::none() }
            Cl::Signup(b) => {
                self.cloud.signup = b;
                self.cloud.err = None;
                if self.cloud.login.is_none() { return self.cloud_update(Cl::LoginOpen(After::Page)) }
                Task::none()
            }
            Cl::Login => {
                let (server, email, pass) = (self.cloud.server.trim().to_string(), self.cloud.email.trim().to_string(), self.cloud.pass.clone());
                if server.is_empty() || email.is_empty() || pass.is_empty() { self.cloud.err = Some("Nhập địa chỉ máy chủ, email và mật khẩu.".into()); return Task::none() }
                self.cloud_busy(if self.cloud.signup { "Đang tạo tài khoản…" } else { "Đang đăng nhập…" });
                let (signup, name, invite) = (self.cloud.signup, self.cloud.name.trim().to_string(), self.cloud.invite.trim().to_string());
                Task::perform(async move {
                    let (c, u) = if signup { remote::cloud::signup(&server, &email, &name, &pass, &invite).await } else { remote::cloud::login(&server, &email, &pass).await }.map_err(msg_of)?;
                    Ok((c.server.clone(), c.token.clone(), u))
                }, |r| Msg::Cloud(Cl::Auth(r)))
            }
            Cl::Auth(r) => {
                self.cloud.busy = None;
                match r {
                    Ok((server, token, user)) => {
                        self.prefs.set_cloud(&server, &user.email, &token);
                        self.save_prefs();
                        self.cloud.pass.clear();
                        self.cloud.invite.clear();
                        self.cloud.signup = false;
                        self.maket_refresh();
                        self.toast(format!("Đã đăng nhập: {}", user.name));
                        self.cloud.user = Some(user);
                        self.cloud.pres_at = None;
                        self.cloud.show_pass = false;
                        let after = self.cloud.login.take();
                        let next = match after {
                            Some(After::Panel) => self.cloud_update(Cl::PanelOpen),
                            Some(After::Share) => self.share_update(crate::sharectl::Sh::Open),
                            _ => Task::none(),
                        };
                        Task::batch([self.cloud_list(), next, self.sync()])
                    }
                    Err(e) => { self.cloud.err = Some(e); Task::none() }
                }
            }
            Cl::Logout => {
                self.menu = None;
                let c = self.cloud_client();
                let (s, em, _) = self.prefs.cloud();
                self.prefs.set_cloud(&s, &em, "");
                self.save_prefs();
                self.cloud = CloudUi { server: s, email: em, ..Default::default() };
                self.maket_refresh();
                self.toast("Đã đăng xuất khỏi đám mây");
                let out = match c { Some(c) => Task::perform(async move { let _ = c.logout().await; }, |_| Msg::Ignore), None => Task::none() };
                Task::batch([out, self.sync()])
            }
            Cl::Boot(r) => {
                match r {
                    Ok(u) => self.cloud.user = Some(u),
                    // người dùng vừa đăng nhập lại trong lúc chờ thì bỏ qua
                    Err(CloudError::Auth(_)) if self.cloud.user.is_none() => {
                        let (s, em, _) = self.prefs.cloud();
                        self.prefs.set_cloud(&s, &em, "");
                        self.save_prefs();
                        self.maket_refresh();
                    }
                    // mất mạng: giữ phiên, tạm hiện email
                    Err(_) => {}
                }
                Task::none()
            }
            Cl::Me(r) => { match r { Ok(u) => self.cloud.user = Some(u), Err(e) => self.cloud_fail(e) } Task::none() }
            Cl::Refresh => self.cloud_list(),
            Cl::Listed(r) => {
                self.cloud.busy = None;
                self.cloud.loaded = true;
                match r {
                    Ok((d, f)) => {
                        self.cloud.decks = d;
                        self.cloud.folders = f;
                        if self.cloud.user.is_none() {
                            let (_, em, _) = self.prefs.cloud();
                            self.cloud.user = Some(WsUser { email: em, ..Default::default() });
                            if let Some(c) = self.cloud_client() { return Task::perform(async move { c.me().await }, |r| Msg::Cloud(Cl::Me(r))) }
                        }
                        Task::none()
                    }
                    Err(e) => { self.cloud_fail(e); Task::none() }
                }
            }
            Cl::Filter(f) => { self.cloud.filter = f; Task::none() }
            Cl::Search(s) => { self.cloud.search = s; Task::none() }
            Cl::Open(id) => self.cloud_open(id),
            Cl::Opened(r) => {
                self.cloud.busy = None;
                match r {
                    Ok((info, dir)) => {
                        let key = std::fs::canonicalize(&dir).unwrap_or(dir.clone()).to_string_lossy().into_owned();
                        let (server, _, _) = self.prefs.cloud();
                        self.prefs.set_cloud_ref(&key, Some(&CloudRef { server, id: info.id.clone(), version: info.version }));
                        self.save_prefs();
                        self.cloud.conflict = None;
                        self.cloud.remote_version = info.version;
                        self.cloud.others = info.presence.clone();
                        self.cloud.info = Some(info);
                        self.cloud.pres_at = None;
                        let t = self.open(dir);
                        Task::batch([t, self.cloud_comments()])
                    }
                    Err(e) => { self.cloud.err = Some(e); self.toast("Không mở được bộ slide trên đám mây"); Task::none() }
                }
            }
            Cl::PanelOpen => {
                self.menu = None;
                if self.cloud_client().is_none() { return self.cloud_update(Cl::LoginOpen(After::Panel)) }
                self.cloud.panel = true;
                self.cloud.err = None;
                let (s, em, _) = self.prefs.cloud();
                if self.cloud.server.is_empty() { self.cloud.server = if s.is_empty() { self.prefs.relay_url() } else { s } }
                if self.cloud.email.is_empty() { self.cloud.email = em }
                let mut t = vec![self.sync(), self.cloud_info(), self.cloud_comments()];
                if self.cloud_client().is_some() && !self.cloud.loaded { t.push(self.cloud_list()) }
                Task::batch(t)
            }
            Cl::PanelClose => { self.cloud.panel = false; self.cloud.busy = None; self.sync() }
            Cl::Upload(f) => self.cloud_upload(f, None),
            Cl::UploadFolder(f) => { self.cloud.upload_folder = f; Task::none() }
            Cl::Save => self.cloud_send(false),
            Cl::Force => { self.cloud.conflict = None; self.cloud_send(true) }
            Cl::TakeTheirs => {
                self.cloud.conflict = None;
                match self.cloud_ref() { Some(r) => self.cloud_open(r.id), None => Task::none() }
            }
            Cl::SaveCopy => {
                self.cloud.conflict = None;
                let who = self.cloud.user.as_ref().map(|u| u.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| "tôi".into());
                let title = self.deck.as_ref().map(|d| format!("{} (bản của {who})", d.title));
                let folder = self.cloud.info.as_ref().and_then(|i| i.folder.clone());
                self.cloud_upload(folder, title)
            }
            Cl::Saved(r, ok) => {
                self.cloud.busy = None;
                match r {
                    Ok(info) => {
                        if let Some(k) = self.cloud_key() {
                            let (server, _, _) = self.prefs.cloud();
                            self.prefs.set_cloud_ref(&k, Some(&CloudRef { server, id: info.id.clone(), version: info.version }));
                            self.save_prefs();
                        }
                        self.cloud.conflict = None;
                        self.cloud.remote_version = info.version;
                        self.cloud.info = Some(info);
                        self.toast(ok);
                        self.cloud.loaded = false;
                        self.cloud_comments()
                    }
                    Err(CloudError::Conflict { version, by }) => { self.cloud.remote_version = version; self.cloud.conflict = Some((version, by)); self.cloud_info() }
                    Err(e) => { self.cloud_fail(e); Task::none() }
                }
            }
            Cl::Info(r) => {
                match r {
                    Ok(i) => { self.cloud.remote_version = i.version; self.cloud.others = i.presence.iter().filter(|p| Some(&p.email) != self.cloud.user.as_ref().map(|u| &u.email)).cloned().collect(); self.cloud.info = Some(i) }
                    Err(CloudError::Auth(m)) => self.cloud_fail(CloudError::Auth(m)),
                    Err(_) => {}
                }
                Task::none()
            }
            Cl::Note(s) => { self.cloud.note = s; Task::none() }
            Cl::Text(s) => { self.cloud.text = s; Task::none() }
            Cl::Comment => {
                let text = self.cloud.text.trim().to_string();
                let (Some(c), Some(r)) = (self.cloud_client(), self.cloud_ref()) else { return Task::none() };
                if text.is_empty() { return Task::none() }
                self.cloud.text.clear();
                let slide = self.idx as u32;
                Task::perform(async move { c.comment(&r.id, slide, &text, None).await?; c.comments(&r.id, None).await }, |r| Msg::Cloud(Cl::Comments(r)))
            }
            Cl::Comments(r) => {
                match r { Ok(v) => self.cloud.comments = v, Err(CloudError::Auth(m)) => self.cloud_fail(CloudError::Auth(m)), Err(_) => {} }
                Task::none()
            }
            Cl::Resolve(id, b) => {
                let (Some(c), Some(r)) = (self.cloud_client(), self.cloud_ref()) else { return Task::none() };
                Task::perform(async move { c.resolve(&id, b).await?; c.comments(&r.id, None).await }, |r| Msg::Cloud(Cl::Comments(r)))
            }
            Cl::Pres(r) => {
                if let Ok(p) = r {
                    self.cloud.others = p.others;
                    if p.version > self.cloud.remote_version { self.cloud.remote_version = p.version }
                }
                Task::none()
            }
            Cl::Web(id) => {
                let (s, _, _) = self.prefs.cloud();
                let url = match id { Some(id) => format!("{}/ws/d/{id}", remote::relay::norm_base(&s)), None => format!("{}/ws", remote::relay::norm_base(&s)) };
                if let Err(e) = open::that_detached(&url) { self.toast(format!("Không mở được trình duyệt: {e}")) }
                Task::none()
            }
        }
    }

    /// Vào trang Đám mây: đã có phiên thì tải danh sách.
    pub fn cloud_enter(&mut self) -> Task<Msg> {
        let (s, em, _) = self.prefs.cloud();
        if self.cloud.server.is_empty() { self.cloud.server = if s.is_empty() { self.prefs.relay_url() } else { s } }
        if self.cloud.email.is_empty() { self.cloud.email = em }
        if self.cloud_client().is_some() { self.cloud_list() } else { Task::none() }
    }
}

/// "3 phút trước" từ mốc ms.
pub fn ago(ms: i64) -> String {
    let s = (crate::remotectl::now_ms() - ms).max(0) / 1000;
    match s { 0..=59 => "vừa xong".into(), 60..=3599 => format!("{} phút trước", s / 60), 3600..=86_399 => format!("{} giờ trước", s / 3600), _ => format!("{} ngày trước", s / 86_400) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loc_theo_thu_muc_va_tu_khoa() {
        let d = |id: &str, t: &str, f: Option<&str>| CloudDeck { id: id.into(), title: t.into(), folder: f.map(String::from), ..Default::default() };
        let mut ui = CloudUi { decks: vec![d("a", "Báo cáo quý", None), d("b", "Kế hoạch", Some("f1")), d("c", "Báo cáo năm", Some("f1"))], ..Default::default() };
        assert_eq!(ui.shown().len(), 3);
        ui.filter = Some(String::new());
        assert_eq!(ui.shown().iter().map(|d| d.id.as_str()).collect::<Vec<_>>(), ["a"]);
        ui.filter = Some("f1".into());
        ui.search = "báo".into();
        assert_eq!(ui.shown().iter().map(|d| d.id.as_str()).collect::<Vec<_>>(), ["c"]);
        assert_eq!(ago(crate::remotectl::now_ms() - 120_000), "2 phút trước");
    }
}
