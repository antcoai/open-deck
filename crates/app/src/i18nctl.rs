//! Đa ngôn ngữ của bộ slide (`i18n/<mã>.json`), không chạm file gốc.
//! Thêm nhiều ngôn ngữ một lượt (AI dịch lần lượt hoặc chép chữ gốc để tự dịch), sửa bản dịch
//! ngay trong màn sửa, chọn ngôn ngữ để chiếu và cho khán giả chọn trên điện thoại.

use crate::app::{App, LeftTab, Msg, Page};
use edit::i18n::{build_template, delete_lang, label_for_lang, list_langs, load_lang, sanitize_lang_code, save_lang, DeckTranslation, LangSummary, SlideTranslation};
use edit::spell::{extract_slide_text_with, ExtractOpts, SlideText, TextScope};
use iced::widget::text_editor;
use iced::Task;
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

#[derive(Debug, Clone)]
pub enum I18nMsg {
    /// Mở tab Ngôn ngữ ở màn sửa.
    Open,
    /// Ngôn ngữ dùng khi xem trước và trình chiếu (`None` = gốc).
    SelectLang(Option<String>),
    ToggleAudienceOpen,
    ToggleAudienceLang(String),
    Adding(bool),
    Pick(String),
    Other(String),
    /// Thêm các ngôn ngữ đã chọn: `true` = AI dịch, `false` = chép chữ gốc để tự dịch.
    Add(bool),
    /// AI dịch lại một ngôn ngữ đã có (bấm hai lần để chắc).
    Translate(String),
    CancelAi,
    AiDone(Result<(DeckTranslation, usize, String), String>),
    /// Xoá một ngôn ngữ (bấm hai lần để chắc).
    Delete(String),
    /// Mở bảng dịch của một ngôn ngữ, `None` = về lại khung sửa slide.
    Edit(Option<String>),
    EditSlide(usize),
    EditText(usize, text_editor::Action),
    /// Slide gốc đã đổi nhưng bản dịch vẫn đúng.
    Reviewed,
}

/// Một đoạn chữ của slide đang dịch.
pub struct Line {
    pub id: String,
    pub kind: &'static str,
    pub source: String,
    pub text: text_editor::Content,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Confirm { Translate(String), Delete(String) }

pub struct I18nState {
    pub active_lang: Option<String>,
    /// Khán giả được tự chọn ngôn ngữ trên điện thoại (QR).
    pub audience_open: bool,
    pub audience_allowed: BTreeSet<String>,
    pub audience_configured: bool,
    pub langs: Vec<LangSummary>,
    /// số slide gốc đã sửa sau khi dịch, theo ngôn ngữ
    pub stale_counts: HashMap<String, usize>,
    /// (số đoạn đã dịch, tổng số đoạn) theo ngôn ngữ
    pub done: HashMap<String, (usize, usize)>,
    pub adding: bool,
    pub picked: BTreeSet<String>,
    pub other: String,
    pub confirm: Option<Confirm>,
    /// bảng dịch đang mở và thư mục bộ slide của nó
    pub editing: Option<DeckTranslation>,
    root: Option<PathBuf>,
    pub edit_slide: usize,
    pub lines: Vec<Line>,
    source: Vec<SlideText>,
    /// lần gõ gần nhất chưa ghi xuống file
    edited_at: Option<Instant>,
    pub busy: bool,
    pub queue: VecDeque<String>,
    pub cancel: Option<ai::CancellationToken>,
    pub ai_started: Option<Instant>,
    pub ai_target: String,
    ai_root: Option<PathBuf>,
    pub error: String,
}

impl Default for I18nState {
    fn default() -> Self {
        Self {
            active_lang: None, audience_open: true, audience_allowed: BTreeSet::new(), audience_configured: false, langs: vec![],
            stale_counts: HashMap::new(), done: HashMap::new(), adding: false, picked: BTreeSet::new(), other: String::new(), confirm: None,
            editing: None, root: None, edit_slide: 0, lines: vec![], source: vec![], edited_at: None, busy: false, queue: VecDeque::new(),
            cancel: None, ai_started: None, ai_target: String::new(), ai_root: None, error: String::new(),
        }
    }
}

/// Đoạn `src` coi như đã dịch khi bản dịch khác chữ gốc.
fn is_done(src: &str, tr: Option<&String>) -> bool {
    tr.is_some_and(|t| !t.trim().is_empty() && t.trim() != src.trim())
}

/// (đã dịch, tổng) của một slide, bỏ qua đoạn chỉ có số và ký hiệu.
fn count(s: &SlideText, tr: &DeckTranslation) -> (usize, usize) {
    let m = tr.slides.get(&s.file).map(|x| &x.blocks);
    s.blocks.iter().filter(|b| b.text.chars().any(char::is_alphabetic)).fold((0, 0), |(d, n), b| (d + is_done(&b.text, m.and_then(|m| m.get(&b.id))) as usize, n + 1))
}

impl I18nState {
    pub fn toggle_audience_lang(&mut self, code: &str) {
        if let Some(norm) = sanitize_lang_code(code) {
            self.audience_configured = true;
            if !self.audience_allowed.remove(&norm) && self.langs.iter().any(|l| l.lang == norm) {
                self.audience_allowed.insert(norm);
            }
        }
    }

    pub fn refresh(&mut self, root: &Path, slides: &[deck::Slide]) {
        self.langs = list_langs(root);
        self.stale_counts.clear();
        self.done.clear();
        if !self.langs.is_empty() {
            let src = extract(root, slides);
            for l in &self.langs {
                let Some(tr) = load_lang(root, &l.lang) else { continue };
                self.stale_counts.insert(l.lang.clone(), src.iter().filter(|s| tr.slides.get(&s.file).is_some_and(|t| t.hash != s.hash)).count());
                self.done.insert(l.lang.clone(), src.iter().map(|s| count(s, &tr)).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1)));
            }
        }
        if !self.audience_configured {
            self.audience_allowed = self.langs.iter().map(|l| l.lang.clone()).collect();
        } else {
            self.audience_allowed.retain(|c| self.langs.iter().any(|l| &l.lang == c));
        }
        if let Some(cur) = &self.active_lang {
            if !self.langs.iter().any(|l| &l.lang == cur) {
                self.active_lang = None;
                crate::web::set_active_lang(None);
            }
        }
    }

    /// Bỏ hết trạng thái của bộ slide cũ khi mở bộ khác (ghi nốt chữ đang sửa trước).
    pub fn reset_for_deck(&mut self) {
        self.flush();
        if let Some(c) = self.cancel.take() { c.cancel() }
        *self = Self::default();
        crate::web::set_active_lang(None);
    }

    /// Đang mở bảng dịch thay cho khung sửa slide.
    pub fn table_open(&self) -> bool { self.editing.is_some() }

    /// Slide thứ `i` trong bảng dịch đã dịch đủ chưa.
    pub fn slide_done(&self, i: usize) -> bool {
        match (&self.editing, self.source.get(i)) { (Some(tr), Some(s)) => { let (d, n) = count(s, tr); d == n } _ => true }
    }

    /// Slide đang mở có chữ gốc đã đổi sau khi dịch.
    pub fn slide_stale(&self) -> bool {
        match (&self.editing, self.source.get(self.edit_slide)) { (Some(tr), Some(s)) => tr.slides.get(&s.file).is_some_and(|t| t.hash != s.hash), _ => false }
    }

    fn load_lines(&mut self) {
        let map = self.source.get(self.edit_slide).and_then(|s| self.editing.as_ref()?.slides.get(&s.file)).map(|t| &t.blocks);
        self.lines = self.source.get(self.edit_slide).map(|s| s.blocks.iter().filter(|b| !b.text.trim().is_empty()).map(|b| Line {
            id: b.id.clone(),
            kind: if b.id.starts_with('s') { "Sơ đồ" } else { match b.scope { TextScope::Title => "Tiêu đề", TextScope::Body => "Nội dung", TextScope::Notes => "Ghi chú" } },
            source: b.text.clone(),
            text: text_editor::Content::with_text(map.and_then(|m| m.get(&b.id)).map(String::as_str).unwrap_or("")),
        }).collect()).unwrap_or_default();
    }

    /// Ghi bản dịch đang sửa xuống file. Trả về `true` nếu có ghi.
    fn flush(&mut self) -> bool {
        if self.edited_at.take().is_none() { return false }
        let (Some(tr), Some(root)) = (self.editing.as_mut(), self.root.as_ref()) else { return false };
        tr.updated_ms = now_ms();
        if let Err(e) = save_lang(root, tr) { self.error = e; return false }
        let n = self.source.iter().map(|s| count(s, tr)).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        self.done.insert(tr.lang.clone(), n);
        self.stale_counts.insert(tr.lang.clone(), self.source.iter().filter(|s| tr.slides.get(&s.file).is_some_and(|t| t.hash != s.hash)).count());
        if self.active_lang.as_deref() == Some(tr.lang.as_str()) { crate::web::set_active_translation(Some(tr.clone())) }
        true
    }
}

fn extract(root: &Path, slides: &[deck::Slide]) -> Vec<SlideText> {
    let opts = ExtractOpts { include_svg_text: true };
    slides.iter().enumerate().map(|(i, sl)| {
        let html = std::fs::read_to_string(root.join(&sl.file)).unwrap_or_default();
        let some = |s: &'_ str| !s.trim().is_empty();
        extract_slide_text_with(i + 1, &sl.file, &html, some(&sl.title).then_some(sl.title.as_str()), some(&sl.notes).then_some(sl.notes.as_str()), opts)
    }).collect()
}

/// Ghi nốt chữ đang sửa; nếu ngôn ngữ đó đang được chiếu thì tải lại khung xem.
pub fn flush(a: &mut App) -> Task<Msg> {
    if a.i18n.flush() && a.i18n.active_lang.is_some() && a.i18n.active_lang == a.i18n.editing.as_ref().map(|t| t.lang.clone()) { refresh_stage_iframes(a) } else { Task::none() }
}

/// Vào tab Ngôn ngữ: đọc lại danh sách và bảng đang mở (slide có thể vừa được sửa).
pub fn enter(a: &mut App) {
    let Some(d) = a.deck.clone() else { return };
    a.i18n.flush();
    a.i18n.refresh(&d.root, &d.slides);
    if let Some(code) = a.i18n.editing.as_ref().map(|t| t.lang.clone()) { open_table(a, &code) }
}

fn open_table(a: &mut App, code: &str) {
    let Some(d) = a.deck.clone() else { return };
    a.i18n.flush();
    a.i18n.editing = load_lang(&d.root, code);
    if a.i18n.editing.is_none() { a.i18n.error = format!("Không đọc được bản dịch {code}."); return }
    a.i18n.source = extract(&d.root, &d.slides);
    a.i18n.root = Some(d.root.clone());
    a.i18n.edit_slide = a.i18n.edit_slide.min(d.slides.len().saturating_sub(1));
    a.i18n.load_lines();
}

pub fn tick(a: &mut App) -> Task<Msg> {
    if a.i18n.edited_at.is_some_and(|t| t.elapsed() > Duration::from_millis(800)) { flush(a) } else { Task::none() }
}

/// Lấy ngôn ngữ kế tiếp trong hàng chờ và nhờ AI dịch.
fn next_ai(a: &mut App) -> Task<Msg> {
    if a.i18n.busy { return Task::none() }
    let Some(d) = a.deck.clone() else { a.i18n.queue.clear(); return Task::none() };
    let Some(code) = a.i18n.queue.pop_front() else { return Task::none() };
    let slides = extract(&d.root, &d.slides);
    let svc = a.ai.svc.clone();
    let acc = (!a.ai.account.is_empty()).then(|| a.ai.account.clone());
    let label = a.i18n.langs.iter().find(|l| l.lang == code).map(|l| l.label.clone()).unwrap_or_else(|| label_for_lang(&code));
    let cancel = ai::CancellationToken::new();
    let st = &mut a.i18n;
    st.busy = true;
    st.cancel = Some(cancel.clone());
    st.ai_started = Some(Instant::now());
    st.ai_target = code.clone();
    st.ai_root = Some(d.root.clone());
    Task::perform(async move { svc.translate_deck(acc.as_deref(), slides, code, Some(label), cancel).await }, |r| Msg::I18n(I18nMsg::AiDone(r)))
}

pub fn handle(a: &mut App, m: I18nMsg) -> Task<Msg> {
    if !matches!(m, I18nMsg::Translate(_) | I18nMsg::Delete(_) | I18nMsg::AiDone(_)) { a.i18n.confirm = None }
    match m {
        I18nMsg::Open => {
            if a.deck.is_none() || a.showing.is_some() { return Task::none() }
            a.menu = None;
            a.side = true;
            let t = if a.page == Page::Edit { Task::none() } else { a.update(Msg::EditOpen) };
            Task::batch([t, a.update(Msg::EditLeft(LeftTab::Langs))])
        }
        I18nMsg::SelectLang(lang) => {
            let norm = lang.and_then(|s| sanitize_lang_code(&s));
            a.i18n.flush();
            let tr = match (&norm, &a.deck) { (Some(code), Some(d)) => load_lang(&d.root, code), _ => None };
            a.i18n.active_lang = tr.as_ref().map(|t| t.lang.clone());
            let msg = match &tr { Some(t) => format!("Trình chiếu bằng {}.", t.label), None => "Trình chiếu bằng ngôn ngữ gốc.".into() };
            crate::web::set_active_translation(tr);
            a.i18n.error.clear();
            a.toast(msg);
            if matches!(a.ppop, Some(crate::app::PPop::I18n)) { a.ppop = None }
            a.ed.loaded = None;
            refresh_stage_iframes(a)
        }
        I18nMsg::ToggleAudienceOpen => { a.i18n.audience_open = !a.i18n.audience_open; a.sync() }
        I18nMsg::ToggleAudienceLang(code) => { a.i18n.toggle_audience_lang(&code); a.sync() }
        I18nMsg::Adding(on) => { a.i18n.adding = on; a.i18n.picked.clear(); a.i18n.other.clear(); a.i18n.error.clear(); Task::none() }
        I18nMsg::Pick(code) => { if !a.i18n.picked.remove(&code) { a.i18n.picked.insert(code); } Task::none() }
        I18nMsg::Other(s) => { a.i18n.other = s; Task::none() }
        I18nMsg::Add(with_ai) => {
            let Some(d) = a.deck.clone() else { return Task::none() };
            let mut codes: Vec<String> = a.i18n.picked.iter().cloned().collect();
            codes.extend(a.i18n.other.split([',', ' ', ';']).filter_map(sanitize_lang_code).filter(|c| !c.is_empty()));
            codes.retain(|c| !a.i18n.langs.iter().any(|l| &l.lang == c));
            let mut seen = BTreeSet::new();
            codes.retain(|c| seen.insert(c.clone()));
            if codes.is_empty() { a.i18n.error = "Chọn ít nhất một ngôn ngữ chưa có trong danh sách.".into(); return Task::none() }
            let src = extract(&d.root, &d.slides);
            if src.iter().all(|s| s.blocks.is_empty()) { a.i18n.error = "Bộ slide chưa có chữ để dịch.".into(); return Task::none() }
            // tạo sẵn bản chép chữ gốc để ngôn ngữ hiện ngay trong danh sách; AI dịch xong thì ghi đè
            for c in &codes {
                if let Err(e) = build_template(&src, c, None, now_ms()).and_then(|t| save_lang(&d.root, &t)) { a.i18n.error = e; return Task::none() }
                a.i18n.audience_allowed.insert(c.clone());
            }
            a.i18n.adding = false;
            a.i18n.picked.clear();
            a.i18n.other.clear();
            a.i18n.error.clear();
            a.i18n.refresh(&d.root, &d.slides);
            if with_ai {
                a.i18n.queue.extend(codes);
                return Task::batch([next_ai(a), a.sync()]);
            }
            a.i18n.edit_slide = a.idx;
            open_table(a, &codes[0]);
            a.sync()
        }
        I18nMsg::Translate(code) => {
            let has = a.i18n.done.get(&code).is_some_and(|d| d.0 > 0);
            if has && a.i18n.confirm != Some(Confirm::Translate(code.clone())) { a.i18n.confirm = Some(Confirm::Translate(code)); return Task::none() }
            a.i18n.confirm = None;
            a.i18n.error.clear();
            a.i18n.flush();
            if a.i18n.ai_target != code && !a.i18n.queue.contains(&code) || !a.i18n.busy { a.i18n.queue.push_back(code) }
            next_ai(a)
        }
        I18nMsg::CancelAi => {
            if let Some(c) = a.i18n.cancel.take() { c.cancel() }
            a.i18n.queue.clear();
            a.i18n.busy = false;
            a.i18n.ai_started = None;
            Task::none()
        }
        I18nMsg::AiDone(res) => {
            // lượt đã dừng hoặc thuộc bộ slide đã đóng
            if !a.i18n.busy || a.i18n.ai_root != a.deck.as_ref().map(|d| d.root.clone()) { return Task::none() }
            if let Ok((tr, _, _)) = &res { if tr.lang != a.i18n.ai_target { return Task::none() } }
            a.i18n.busy = false;
            a.i18n.cancel = None;
            a.i18n.ai_started = None;
            let code = a.i18n.ai_target.clone();
            let mut t = Task::none();
            match res.and_then(|(tr, n, _)| { let d = a.deck.as_ref().ok_or("Bộ slide đã đóng.")?; save_lang(&d.root, &tr)?; Ok((tr, n)) }) {
                Ok((tr, _)) => {
                    if let Some(d) = a.deck.clone() { a.i18n.refresh(&d.root, &d.slides) }
                    a.toast(format!("Đã dịch xong {}.", tr.label));
                    if a.i18n.editing.as_ref().is_some_and(|e| e.lang == code) { a.i18n.edited_at = None; open_table(a, &code) }
                    if a.i18n.active_lang.as_deref() == Some(code.as_str()) {
                        crate::web::set_active_translation(Some(tr));
                        t = refresh_stage_iframes(a);
                    }
                }
                // một ngôn ngữ lỗi thì dừng cả hàng: thường là do tài khoản AI
                Err(e) => { a.i18n.queue.clear(); a.i18n.error = format!("Chưa dịch được {}: {e}", label_for_lang(&code)) }
            }
            Task::batch([t, next_ai(a)])
        }
        I18nMsg::Delete(code) => {
            if a.i18n.confirm != Some(Confirm::Delete(code.clone())) { a.i18n.confirm = Some(Confirm::Delete(code)); return Task::none() }
            a.i18n.confirm = None;
            let Some(d) = a.deck.clone() else { return Task::none() };
            a.i18n.queue.retain(|c| *c != code);
            if a.i18n.busy && a.i18n.ai_target == code {
                if let Some(c) = a.i18n.cancel.take() { c.cancel() }
                a.i18n.busy = false;
            }
            if a.i18n.editing.as_ref().is_some_and(|e| e.lang == code) { a.i18n.edited_at = None; a.i18n.editing = None; a.i18n.lines.clear() }
            if let Err(e) = delete_lang(&d.root, &code) { a.i18n.error = e; return a.sync() }
            a.i18n.refresh(&d.root, &d.slides);
            a.toast(format!("Đã xoá {}.", label_for_lang(&code)));
            Task::batch([next_ai(a), refresh_stage_iframes(a)])
        }
        I18nMsg::Edit(None) => {
            let t = flush(a);
            a.i18n.editing = None;
            a.i18n.lines.clear();
            Task::batch([t, a.sync()])
        }
        I18nMsg::Edit(Some(code)) => {
            let t = flush(a);
            if a.i18n.editing.is_none() { a.i18n.edit_slide = a.idx }
            open_table(a, &code);
            Task::batch([t, a.sync()])
        }
        I18nMsg::EditSlide(i) => { let t = flush(a); a.i18n.edit_slide = i; a.i18n.load_lines(); t }
        I18nMsg::EditText(i, act) => {
            let typed = act.is_edit();
            let st = &mut a.i18n;
            let (Some(line), Some(s), Some(tr)) = (st.lines.get_mut(i), st.source.get(st.edit_slide), st.editing.as_mut()) else { return Task::none() };
            line.text.perform(act);
            if typed {
                tr.slides.entry(s.file.clone()).or_insert_with(|| SlideTranslation { hash: s.hash.clone(), blocks: Default::default() })
                    .blocks.insert(line.id.clone(), line.text.text().trim_end().to_string());
                st.edited_at = Some(Instant::now());
            }
            Task::none()
        }
        I18nMsg::Reviewed => {
            let st = &mut a.i18n;
            if let (Some(s), Some(tr)) = (st.source.get(st.edit_slide), st.editing.as_mut()) {
                if let Some(t) = tr.slides.get_mut(&s.file) { t.hash = s.hash.clone(); st.edited_at = Some(Instant::now()) }
            }
            flush(a)
        }
    }
}

/// Làm mới CHỈ các `iframe` slide bên trong `stage.html` (KHÔNG gọi `location.reload()`),
/// giữ nguyên cầu nối WASM, trạng thái `ready` và tránh chớp đen/giật trên màn diễn giả & khán giả.
fn refresh_stage_iframes(a: &mut App) -> Task<Msg> {
    const JS: &str = "document.querySelectorAll('iframe.sv-frame').forEach(f => { if (f.getAttribute('src')) { f.src = f.src; } })";
    let mut ts = vec![a.sync()];
    for s in [crate::web::Slot::Preview, crate::web::Slot::Cur, crate::web::Slot::Next] {
        ts.push(crate::web::with(a.main, s, Msg::Ignore, |v| {
            let _ = v.evaluate_script(JS);
        }));
    }
    if let Some(sh) = &a.showing {
        ts.push(crate::web::with(sh.audience, crate::web::Slot::Audience, Msg::Ignore, |v| {
            let _ = v.evaluate_script(JS);
        }));
    }
    Task::batch(ts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dem_doan_da_dich_bo_qua_so_va_ky_hieu() {
        let b = |id: &str, t: &str| edit::spell::TextBlock { id: id.into(), scope: TextScope::Body, text: t.into() };
        let s = SlideText { slide: 1, file: "a.html".into(), raw_bytes: 0, hash: "h".into(), blocks: vec![b("b1", "Xin chào"), b("b2", "Tạm biệt"), b("b3", "98,5%")] };
        let mut tr = build_template(std::slice::from_ref(&s), "en", None, 0).unwrap();
        assert_eq!(count(&s, &tr), (0, 2));
        tr.slides.get_mut("a.html").unwrap().blocks.insert("b1".into(), "Hello".into());
        assert_eq!(count(&s, &tr), (1, 2));
        tr.slides.get_mut("a.html").unwrap().blocks.insert("b2".into(), " ".into());
        assert_eq!(count(&s, &tr), (1, 2));
    }
}
