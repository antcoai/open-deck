//! Kho tài nguyên theo lĩnh vực (trên máy chủ OpenDeck): bảng chọn ở màn Sửa, lọc theo lĩnh vực và
//! từ khoá, bấm một tài nguyên là tải HTML về và chèn thành slide sau slide đang chọn.

use crate::app::{App, Msg};
use crate::web;
use iced::widget::image;
use iced::Task;
use remote::kho::{KhoItem, KhoList};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum Kho {
    Open,
    Close,
    /// chọn lĩnh vực (None = tất cả)
    Field(Option<String>),
    Query(String),
    Search,
    Listed(u64, Result<KhoList, String>),
    Thumb(String, Vec<u8>),
    Insert(String),
    Got(String, Result<String, String>),
}

#[derive(Default)]
pub struct KhoUi {
    pub open: bool,
    pub loading: bool,
    pub err: Option<String>,
    pub server: String,
    /// lĩnh vực của cả kho (đếm số mục), giữ nguyên khi lọc
    pub fields: Vec<remote::kho::KhoField>,
    pub total: usize,
    pub items: Vec<KhoItem>,
    pub field: Option<String>,
    pub q: String,
    pub thumbs: HashMap<String, image::Handle>,
    /// tài nguyên đang tải để chèn
    pub busy: Option<String>,
    gen: u64,
}

impl App {
    fn kho_fetch(&mut self) -> Task<Msg> {
        self.kho.gen += 1;
        self.kho.loading = true;
        self.kho.err = None;
        let (g, s, f, q) = (self.kho.gen, self.kho.server.clone(), self.kho.field.clone(), self.kho.q.clone());
        Task::perform(async move { remote::kho::list(&s, f.as_deref(), Some(&q)).await }, move |r| Msg::Kho(Kho::Listed(g, r)))
    }

    pub(crate) fn kho_update(&mut self, m: Kho) -> Task<Msg> {
        match m {
            Kho::Open => {
                self.menu = None;
                self.mau.open = false;
                self.kho.open = true;
                let s = self.prefs.kho_server();
                if s != self.kho.server { self.kho.thumbs.clear(); self.kho.server = s }
                Task::batch([self.sync(), self.kho_fetch()])
            }
            Kho::Close => { self.kho.open = false; self.sync() }
            Kho::Field(f) => { self.kho.field = f; self.kho_fetch() }
            Kho::Query(q) => { self.kho.q = q; Task::none() }
            Kho::Search => self.kho_fetch(),
            Kho::Listed(g, r) => {
                if g != self.kho.gen { return Task::none() }
                self.kho.loading = false;
                match r {
                    Ok(l) => {
                        self.kho.fields = l.fields;
                        self.kho.total = l.total;
                        self.kho.items = l.items;
                        // ảnh xem trước còn thiếu
                        let need: Vec<(String, String)> = self.kho.items.iter()
                            .filter(|i| !self.kho.thumbs.contains_key(&i.id))
                            .filter_map(|i| i.thumb_url.clone().map(|u| (i.id.clone(), u))).collect();
                        Task::batch(need.into_iter().map(|(id, u)| Task::perform(async move { remote::kho::thumb(&u).await }, move |r| match r {
                            Ok(b) => Msg::Kho(Kho::Thumb(id.clone(), b)),
                            Err(_) => Msg::Ignore,
                        })))
                    }
                    Err(e) => { self.kho.err = Some(e); Task::none() }
                }
            }
            Kho::Thumb(id, b) => { self.kho.thumbs.insert(id, image::Handle::from_bytes(b)); Task::none() }
            Kho::Insert(id) => {
                if self.kho.busy.is_some() { return Task::none() }
                if web::EDITOR.lock().ok().is_none_or(|g| g.is_none()) { self.toast("Mở màn Sửa để thêm tài nguyên vào bộ slide"); return Task::none() }
                self.kho.busy = Some(id.clone());
                let s = self.kho.server.clone();
                Task::perform(async move { let r = remote::kho::html(&s, &id).await; (id, r) }, |(id, r)| Msg::Kho(Kho::Got(id, r)))
            }
            Kho::Got(id, r) => {
                self.kho.busy = None;
                let html = match r { Ok(h) => h, Err(e) => { self.toast(format!("Không tải được tài nguyên: {e}")); return Task::none() } };
                let title = self.kho.items.iter().find(|i| i.id == id).map(|i| i.title.clone()).unwrap_or_else(|| id.clone());
                let notes = self.kho.items.iter().find(|i| i.id == id).map(|i| i.edit.clone()).filter(|s| !s.is_empty()).map(|s| format!("Từ kho tài nguyên. Sửa: {s}"));
                let Some((root, near)) = self.deck.as_ref().and_then(|d| d.slides.get(self.idx).map(|s| (d.root.clone(), s.file.clone()))) else { return Task::none() };
                let (rel, html) = match ai::mau::prepare_html(&root, &near, &format!("kho-{id}"), &html) {
                    Ok(x) => x,
                    Err(e) => { self.toast(format!("Không chèn được tài nguyên: {e}")); return Task::none() }
                };
                self.save_notes();
                let ns = edit::NewSlide { rel, html, title: title.clone(), notes, transition: None };
                let r = web::EDITOR.lock().ok().and_then(|mut g| g.as_mut().map(|e| e.add_slides(self.idx + 1, &[ns])));
                match r {
                    Some(Ok(())) => {
                        self.kho.open = false;
                        self.idx += 1;
                        self.deck_from_editor();
                        self.ed.notes_file = None;
                        self.toast(format!("Đã thêm “{title}” từ kho tài nguyên"));
                        Task::batch([self.sync(), self.edit_load("")])
                    }
                    Some(Err(e)) => { self.toast(format!("Không chèn được tài nguyên: {e}")); Task::none() }
                    None => { self.toast("Mở màn Sửa để thêm tài nguyên vào bộ slide"); Task::none() }
                }
            }
        }
    }
}
