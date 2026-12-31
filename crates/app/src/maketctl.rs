//! Maket sự kiện ở trang chủ (khổ phông, băng rôn, phướn): chọn một mẫu (hoặc để app chọn) + một câu mô tả.
//! AI chỉ tách câu đó thành vài dòng chữ, app ghép vào mẫu. Yêu cầu vượt ra ngoài chữ và màu thì trợ lý
//! làm tiếp trên bản vừa tạo. Xuất hoặc lưu xong thì mẫu vào kho riêng / tăng lượt dùng.

use crate::app::{Ac, App, Msg, RightTab};
use ai::maket::{self, Goc, Kho, Luot, Muc, Noi, UngVien};
use deck::format::Format;
use iced::widget::{image, text_editor};
use iced::Task;
use remote::cloud::CloudError;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum Mk {
    /// chọn mẫu (bấm lại để bỏ chọn, app tự chọn)
    Pick(String),
    All,
    AskRemove(Option<String>),
    Remove(String),
    /// AI đã tách xong nội dung (khổ, câu mô tả, kết quả)
    Filled(&'static Format, String, Result<Noi, String>),
    /// lưu trang đang mở vào kho riêng
    Save,
    /// đồng bộ xong: (kho đã đồng bộ, số mẫu đổi)
    Synced(PathBuf, Result<usize, CloudError>),
}

#[derive(Default)]
pub struct MaketUi {
    pub kho: Kho,
    pub sel: Option<String>,
    pub all: bool,
    pub busy: bool,
    pub confirm: Option<String>,
    pub mine: Vec<Muc>,
    pub luot: BTreeMap<String, Luot>,
    pub thumbs: HashMap<String, (i64, image::Handle)>,
    pub(crate) want_sync: bool,
    syncing: bool,
}

impl App {
    /// Trang chủ đang ở chế độ maket (khổ phông/băng rôn/phướn, không clone, không Gamma).
    pub fn maket_on(&self) -> bool { maket::dang(self.format).is_some() && self.clone_mode.is_none() && !self.gm.selected }

    /// Loại sự kiện đoán từ câu đang gõ.
    pub fn maket_loai(&self) -> Option<&'static str> { maket::doan(&self.ai_text.text()) }

    pub fn maket_list(&self) -> Vec<UngVien> { maket::xep(&self.maket.mine, &self.maket.luot, self.format, self.maket_loai()) }

    /// Đọc lại kho của người đang dùng: đăng nhập thì mỗi tài khoản một thư mục, không thì kho của máy.
    pub fn maket_refresh(&mut self) {
        let root = self.dirs.data.join("maket");
        let may = Kho::new(&root.join("may"));
        let kho = if self.cloud_client().is_some() {
            let (s, em, _) = self.prefs.cloud();
            let key: String = format!("{}_{}", remote::relay::norm_base(&s), em.trim().to_lowercase()).chars().map(|c| if c.is_ascii_alphanumeric() || "._".contains(c) { c } else { '-' }).collect();
            let k = Kho::new(&root.join(key));
            if let Err(e) = k.nhap(&may) { eprintln!("Kho maket: {e}") }
            k
        } else { may };
        if kho.dir != self.maket.kho.dir {
            self.maket.thumbs.clear();
            self.maket.sel = None;
            self.maket.want_sync = true;
            maket::set_dir(&kho.dir);
            self.maket.kho = kho;
        }
        self.maket.mine = self.maket.kho.list();
        self.maket.luot = self.maket.kho.luot();
        if self.maket.thumbs.is_empty() {
            for m in maket::CHUNG { self.maket.thumbs.insert(m.id.into(), (0, image::Handle::from_bytes(m.anh().to_vec()))); }
        }
        for m in &self.maket.mine {
            let p = self.maket.kho.anh(&m.id);
            let at = std::fs::metadata(&p).and_then(|x| x.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as i64);
            if self.maket.thumbs.get(&m.id).is_some_and(|t| t.0 == at) { continue }
            if let Ok(b) = std::fs::read(p) { self.maket.thumbs.insert(m.id.clone(), (at, image::Handle::from_bytes(b))); }
        }
    }

    /// Bấm Tạo ở chế độ maket.
    pub(crate) fn maket_go(&mut self) -> Task<Msg> {
        let t = self.ai_text.text().trim().to_string();
        if self.maket.busy { return Task::none() }
        if t.is_empty() { self.ai.home_err = Some("Gõ một câu: sự kiện gì, của đơn vị nào, khi nào.".into()); return Task::none() }
        if self.ai.svc.running() { self.ai.home_err = Some("Trợ lý đang làm việc ở bộ khác, chờ xong đã.".into()); return Task::none() }
        let any = self.ai.accounts.iter().any(|a| self.ai.conn.usable(a));
        let pending = self.ai.accounts.iter().any(|a| a["status"]["pending"].as_bool().unwrap_or(false));
        if !any && !pending && !self.ai.accounts.is_empty() { return self.update(Msg::Ac(Ac::Open)) }
        self.maket.busy = true;
        let (svc, f, acc) = (self.ai.svc.clone(), self.format, self.ai.account.clone());
        let mau = self.maket.sel.as_ref().and_then(|id| self.maket_list().into_iter().find(|u| u.id() == id)).map(|u| (u.ten().to_string(), u.loai().to_string()));
        Task::perform(async move {
            let r = svc.maket(&t, f, mau.as_ref().map(|(a, b)| (a.as_str(), b.as_str())), Some(&acc)).await;
            (t, r)
        }, move |(t, r)| Msg::Maket(Mk::Filled(f, t, r)))
    }

    fn maket_filled(&mut self, f: &'static Format, text: String, n: Noi) -> Task<Msg> {
        // mẫu người dùng chọn; không chọn thì mẫu đứng đầu cho loại sự kiện (đúng thứ tự đang hiện)
        let loai = maket::doan(&text).unwrap_or(&n.loai).to_string();
        let list = maket::xep(&self.maket.mine, &self.maket.luot, f, Some(&loai));
        let Some(u) = self.maket.sel.as_ref().and_then(|id| list.iter().find(|u| u.id() == id)).or(list.first()).cloned() else { return Task::none() };
        let n = Noi { loai, ..n };
        let dir = match self.maket.kho.tao(&self.dirs.decks, f, u.id(), &n) {
            Ok(d) => d,
            Err(e) => { self.ai.home_err = Some(e); return Task::none() }
        };
        // việc còn lại cho trợ lý: yêu cầu ngoài 4 ô, file đính kèm, chữ của sự kiện cũ còn trong mẫu riêng
        let html = self.maket.kho.html(u.id(), f).unwrap_or_default();
        let mut viec: Vec<String> = vec![];
        if !n.them.is_empty() { viec.push(n.them.clone()) }
        if u.rieng() {
            if !maket::co_o(&html) { viec.push("Mẫu này chưa có ô chữ: thay toàn bộ chữ cũ bằng nội dung của sự kiện mới, giữ nguyên bố cục.".into()) }
            else {
                let cu = maket::chu_ngoai(&html);
                if !cu.is_empty() { viec.push(format!("Mẫu còn chữ của sự kiện cũ: “{}”. Chỗ nào không đúng với sự kiện mới thì sửa hoặc bỏ.", cu.chars().take(400).collect::<String>())) }
            }
        }
        let files = std::mem::take(&mut self.ai_files);
        if !files.is_empty() { viec.push("Đọc file đính kèm: ảnh, logo thì đưa vào chỗ hợp lý; tài liệu thì lấy đúng tên, ngày, nơi cho các dòng chữ.".into()) }
        self.maket.sel = None;
        self.ai_text = text_editor::Content::new();
        let mut t = vec![self.open(dir)];
        self.ed.right = RightTab::Ai;
        t.push(self.update(Msg::EditOpen));
        if !viec.is_empty() {
            self.ai.files = files.iter().filter_map(|p| {
                let b = std::fs::read(p).ok()?;
                self.ai.svc.attach(&p.file_name()?.to_string_lossy(), &b).ok().map(|i| serde_json::to_value(i).unwrap_or_default())
            }).collect();
            t.push(self.ai_send(format!("Yêu cầu ban đầu: {text}\n\nMaket đã dựng từ mẫu “{}”, chữ chính đã điền. Giữ bố cục và các ô chữ, chỉ làm thêm:\n- {}", u.ten(), viec.join("\n- ")), false));
        } else if n.thieu() {
            self.toast("Còn chỗ [cần điền] trên maket: bấm vào chữ để sửa, hoặc nhắn trợ lý");
        } else {
            self.toast(format!("Đã tạo từ mẫu “{}”. Muốn đổi gì thì nhắn trợ lý", u.ten()));
        }
        Task::batch(t)
    }

    /// Khổ và trang (trang đầu) của maket đang mở.
    fn maket_page(&self) -> Option<(PathBuf, String, &'static Format, String)> {
        let d = self.deck.as_ref()?;
        let f = d.format().filter(|f| maket::dang(f).is_some())?;
        Some((d.root.clone(), d.slides.first()?.file.clone(), f, d.title.clone()))
    }

    pub fn maket_open(&self) -> bool { self.maket_page().is_some() }

    fn maket_saved(&mut self, m: &Muc) {
        if let Some(d) = self.deck.clone() { crate::jobs::maket_thumb(d, self.maket.kho.anh(&m.id), self.jobs_sender()) }
        self.maket_refresh();
    }

    /// Xuất file xong: tính lượt dùng, hoặc lưu thành mẫu riêng nếu bố cục đã sửa.
    pub(crate) fn maket_exported(&mut self) {
        let Some((root, rel, f, title)) = self.maket_page() else { return };
        match self.maket.kho.da_xuat(&root, &rel, f, &title) {
            Ok(Some(m)) => { self.maket_saved(&m); self.toast("Đã lưu mẫu này vào kho maket của bạn") }
            Ok(None) => { self.maket_refresh(); self.maket.want_sync = true }
            Err(e) => eprintln!("Kho maket: {e}"),
        }
    }

    /// Gọi trong tick: đồng bộ kho với tài khoản khi có thay đổi.
    pub(crate) fn maket_tick(&mut self) -> Task<Msg> {
        if !self.maket.want_sync || self.maket.syncing { return Task::none() }
        self.maket.want_sync = false;
        let Some(c) = self.cloud_client() else { return Task::none() };
        self.maket.syncing = true;
        let k = self.maket.kho.clone();
        Task::perform(async move { let r = maket::dong_bo(&k, &c).await; (k.dir, r) }, |(d, r)| Msg::Maket(Mk::Synced(d, r)))
    }

    pub(crate) fn maket_update(&mut self, m: Mk) -> Task<Msg> {
        match m {
            Mk::Pick(id) => { self.maket.sel = if self.maket.sel.as_ref() == Some(&id) { None } else { Some(id) }; self.maket.confirm = None }
            Mk::All => self.maket.all = !self.maket.all,
            Mk::AskRemove(id) => self.maket.confirm = id,
            Mk::Remove(id) => {
                self.maket.confirm = None;
                if self.maket.sel.as_ref() == Some(&id) { self.maket.sel = None }
                match self.maket.kho.xoa(&id) { Ok(()) => self.toast("Đã bỏ mẫu khỏi kho"), Err(e) => self.toast(format!("Không bỏ được: {e}")) }
                self.maket_refresh();
                self.maket.want_sync = true;
            }
            Mk::Filled(f, text, r) => {
                self.maket.busy = false;
                match r {
                    Ok(n) => return self.maket_filled(f, text, n),
                    Err(e) => self.ai.home_err = Some(e),
                }
            }
            Mk::Save => {
                self.menu = None;
                let Some((root, rel, f, title)) = self.maket_page() else { return self.sync() };
                let lai = !Goc::doc(&root).luu.is_empty();
                match self.maket.kho.luu(&root, &rel, f, &title) {
                    Ok(m) => { self.maket_saved(&m); self.toast(if lai { "Đã cập nhật mẫu trong kho maket của bạn" } else { "Đã lưu vào kho maket của bạn" }) }
                    Err(e) => self.toast(e),
                }
                return self.sync();
            }
            Mk::Synced(dir, r) => {
                self.maket.syncing = false;
                match r {
                    Ok(n) => if n > 0 && dir == self.maket.kho.dir { self.maket_refresh() },
                    // mất mạng hoặc máy chủ đời cũ: kho trên máy vẫn dùng bình thường, lần sau đồng bộ lại
                    Err(e) => eprintln!("Đồng bộ kho maket: {e}"),
                }
            }
        }
        Task::none()
    }
}
