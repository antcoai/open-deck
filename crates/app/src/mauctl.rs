//! Slide mẫu: bảng chọn 20 bố cục dựng sẵn (màn Sửa) và "Bộ slide mẫu" mở từ trang chủ.

use crate::app::{App, Msg, Page};
use crate::web;
use iced::widget::image;
use iced::Task;

#[derive(Debug, Clone)]
pub enum Mau {
    Open,
    Close,
    /// chèn mẫu (id) sau slide đang chọn
    Insert(String),
    /// tạo và mở bộ slide mẫu (cả 20 slide)
    NewDeck,
}

#[derive(Default)]
pub struct MauUi {
    pub open: bool,
    /// danh sách mẫu + ảnh xem trước, nạp lần đầu mở bảng
    pub items: Vec<(ai::mau::Mau, image::Handle)>,
}

impl App {
    pub(crate) fn mau_update(&mut self, m: Mau) -> Task<Msg> {
        match m {
            Mau::Open => {
                if self.mau.items.is_empty() {
                    let mut l = ai::mau::list();
                    // gom theo nhóm (giữ thứ tự nhóm xuất hiện đầu tiên)
                    let order: Vec<String> = l.iter().fold(vec![], |mut v, m| { if !v.contains(&m.group) { v.push(m.group.clone()) } v });
                    l.sort_by_key(|m| order.iter().position(|g| *g == m.group));
                    self.mau.items = l.into_iter().filter_map(|m| ai::mau::thumb(&m).map(|b| (m, image::Handle::from_bytes(b.to_vec())))).collect();
                }
                self.menu = None;
                self.kho.open = false;
                self.mau.open = true;
                self.sync()
            }
            Mau::Close => { self.mau.open = false; self.sync() }
            Mau::Insert(id) => {
                let Some(m) = ai::mau::find(&id) else { return Task::none() };
                let Some((root, near)) = self.deck.as_ref().and_then(|d| d.slides.get(self.idx).map(|s| (d.root.clone(), s.file.clone()))) else { return Task::none() };
                let (rel, html) = match ai::mau::prepare(&root, &near, &m) {
                    Ok(x) => x,
                    Err(e) => { self.toast(format!("Không chèn được slide mẫu: {e}")); return Task::none() }
                };
                self.save_notes();
                let ns = edit::NewSlide { rel, html, title: m.title.clone(), notes: Some(m.notes.clone()), transition: None };
                let r = web::EDITOR.lock().ok().and_then(|mut g| g.as_mut().map(|e| e.add_slides(self.idx + 1, &[ns])));
                match r {
                    Some(Ok(())) => {
                        self.mau.open = false;
                        self.idx += 1;
                        self.deck_from_editor();
                        self.ed.notes_file = None;
                        self.toast(format!("Đã thêm slide mẫu “{}”", m.title));
                        Task::batch([self.sync(), self.edit_load("")])
                    }
                    Some(Err(e)) => { self.toast(format!("Không chèn được slide mẫu: {e}")); Task::none() }
                    None => { self.toast("Mở màn Sửa để thêm slide mẫu"); Task::none() }
                }
            }
            Mau::NewDeck => match ai::mau::new_deck(&self.dirs.decks) {
                Ok(dir) => {
                    self.page = Page::Start;
                    self.open(dir)
                }
                Err(e) => { self.toast(format!("Không tạo được bộ slide mẫu: {e}")); Task::none() }
            },
        }
    }
}
