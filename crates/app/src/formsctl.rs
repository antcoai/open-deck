//! Biểu mẫu tương tác: trình soạn (màn Sửa, thẻ "Biểu mẫu"), mở / điều khiển khi trình chiếu,
//! tự mở theo slide, lưu và xuất kết quả.

use crate::app::{App, Msg};
use crate::remotectl;
use deck::forms::{self, Form, FormKind, FormQuestion, QType, MAX_FORMS, MAX_OPTIONS, MAX_QUESTIONS};
use iced::Task;
use remote::FormRun;
use serde_json::json;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Sửa biểu mẫu trong trình soạn (chỉ số câu tính trong biểu mẫu đang chọn).
#[derive(Debug, Clone)]
pub enum FEd {
    New(FormKind),
    Select(usize),
    Dup(usize),
    Del(usize),
    Move(usize, i32),
    Title(String),
    Slide(usize),
    AutoOpen(bool),
    AddQ(QType),
    QText(usize, String),
    QKind(usize, QType),
    QOpt(usize, usize, String),
    QAddOpt(usize),
    QDelOpt(usize, usize),
    QMaxPick(usize, u32),
    QMaxWords(usize, u32),
    QScale(usize, u32, u32),
    QMinLabel(usize, String),
    QMaxLabel(usize, String),
    QDel(usize),
    QDup(usize),
    QMove(usize, i32),
    /// Đố vui: bật/tắt đáp án đúng (câu, lựa chọn).
    QCorrect(usize, usize),
    QSeconds(usize, u32),
    /// Thu thập: bắt buộc.
    QRequired(usize, bool),
    Consent(String),
    /// Mở / đóng danh sách kết quả đã lưu.
    Results(bool),
    ResultDel(PathBuf),
}

/// Câu hỏi nhanh trong popup "Tương tác".
#[derive(Debug, Clone)]
pub enum QuickEd {
    Toggle,
    Kind(QType),
    Text(String),
    Opt(usize, String),
    AddOpt,
    DelOpt(usize),
    /// Mở ngay; `true` = lưu vào bộ slide trước.
    Open(bool),
}

/// Trạng thái giao diện biểu mẫu của app.
#[derive(Default)]
pub struct FormsUi {
    /// Biểu mẫu đang chọn trong trình soạn.
    pub sel: usize,
    /// Danh sách kết quả đã lưu (Some = đang mở bảng kết quả).
    pub results: Option<Vec<(PathBuf, FormRun)>>,
    /// Lần sửa cuối chưa ghi xuống đĩa.
    pub save_at: Option<Instant>,
    /// Có câu trả lời mới chưa lưu.
    pub run_dirty_at: Option<Instant>,
    /// Slide đã xét tự mở lần cuối (trong lúc chiếu).
    pub last_slide: Option<usize>,
    /// Màn "Dữ liệu".
    pub data: DataUi,
}

/// Màn "Dữ liệu": mọi kết quả đã lưu của mọi bộ slide.
#[derive(Default)]
pub struct DataUi {
    pub runs: Vec<(PathBuf, FormRun)>,
    pub filter: Option<FormKind>,
    pub query: String,
    pub sel: Option<PathBuf>,
    /// Đang chờ bấm lần hai để xoá: (file, None = cả lần chạy / Some(voter) = một người).
    pub confirm: Option<(PathBuf, Option<String>)>,
}

impl DataUi {
    /// Các lần chạy khớp bộ lọc và ô tìm kiếm (tìm trong tên biểu mẫu, bộ slide, tên/biệt danh, câu trả lời chữ).
    pub fn visible(&self) -> Vec<&(PathBuf, FormRun)> {
        let q = self.query.trim().to_lowercase();
        self.runs.iter().filter(|(_, r)| self.filter.is_none_or(|k| r.form.kind == k)).filter(|(_, r)| {
            if q.is_empty() { return true }
            let hay = |t: &str| t.to_lowercase().contains(&q);
            hay(&r.form.display_title()) || hay(&r.deck_title) || r.players.values().any(|n| hay(n))
                || r.responses.iter().flatten().any(|x| x.value.as_str().is_some_and(hay))
        }).collect()
    }
    pub fn selected(&self) -> Option<&(PathBuf, FormRun)> { self.sel.as_ref().and_then(|p| self.runs.iter().find(|r| &r.0 == p)) }
}

/// Sửa trên màn "Dữ liệu".
#[derive(Debug, Clone)]
pub enum DEd {
    Refresh,
    Filter(Option<FormKind>),
    Query(String),
    Select(Option<PathBuf>),
    /// Bấm lần một: hỏi lại; lần hai: xoá.
    DelRun(PathBuf),
    DelVoter(PathBuf, String),
    /// Xuất gộp danh bạ (mọi biểu mẫu thu thập đang hiện).
    Contacts,
}

fn clamp_move(len: usize, i: usize, d: i32) -> Option<usize> {
    let j = i as i64 + d as i64;
    (i < len && j >= 0 && (j as usize) < len).then_some(j as usize)
}

impl App {
    /// Thư mục gốc chứa kết quả của mọi bộ slide.
    pub fn results_root(&self) -> PathBuf { self.dirs.data.join("results") }

    fn results_dir(&self) -> Option<PathBuf> { self.deck.as_ref().map(|d| remotectl::results_dir(&self.dirs.data, &d.root)) }

    /// Ghi biểu mẫu xuống gói slide nếu có thay đổi đang chờ.
    pub fn forms_flush(&mut self) {
        if self.forms.save_at.take().is_none() { return }
        let Some(d) = &self.deck else { return };
        if let Err(e) = forms::write_forms(&d.root, &self.engage.forms) { self.toast(format!("Không lưu được biểu mẫu: {e}")) }
    }

    /// Gọi mỗi nhịp: ghi biểu mẫu sau khi ngừng gõ, lưu kết quả đang chạy định kỳ.
    pub fn forms_tick(&mut self) -> Task<Msg> {
        let quiz = self.remote.audience.lock().map(|mut a| a.tick(remotectl::now_ms())).unwrap_or(false);
        if self.forms.save_at.is_some_and(|t| t.elapsed() > Duration::from_millis(450)) { self.forms_flush() }
        if self.forms.run_dirty_at.is_some_and(|t| t.elapsed() > Duration::from_secs(5)) { self.save_runs(true) }
        if quiz { self.forms.run_dirty_at.get_or_insert(Instant::now()); self.sync() } else { Task::none() }
    }

    /// Lưu các lần chạy đã kết thúc (và lần đang chạy nếu `current`).
    pub fn save_runs(&mut self, current: bool) {
        self.forms.run_dirty_at = None;
        let Some(dir) = self.results_dir() else { return };
        let (mut done, cur) = match self.remote.audience.lock() {
            Ok(mut a) => (a.drain_finished(), if current { a.run.clone() } else { None }),
            Err(_) => return,
        };
        done.extend(cur);
        let (title, root) = self.deck.as_ref().map(|d| (d.title.clone(), d.root.to_string_lossy().into_owned())).unwrap_or_default();
        for r in done.iter_mut() { r.deck_title = title.clone(); r.deck_root = root.clone(); }
        for r in done.iter().filter(|r| r.responders > 0 || !r.responses.iter().all(Vec::is_empty)) {
            if let Err(e) = remote::results::save_run(&dir, r) { eprintln!("Không lưu được kết quả biểu mẫu: {e}") }
        }
        if self.forms.results.is_some() { self.forms.results = Some(remote::results::list_runs(&dir)) }
    }

    /// Mở một biểu mẫu cho khán giả.
    pub fn form_open(&mut self, f: &Form) -> Task<Msg> {
        if !self.remote.running() {
            self.toast("Bật máy chủ QR (Điện thoại / QR) để khán giả trả lời được.");
            return Task::none();
        }
        let r = self.remote.audience.lock().map(|mut a| a.form_open(f)).unwrap_or(Ok(()));
        if let Err(e) = r { self.toast(format!("Chưa mở được: {e}")); return Task::none() }
        self.save_runs(false);
        // đố vui, thu thập: hiện mã QR trên màn chiếu để khán giả vào
        if f.kind != FormKind::Survey && self.remote.qr_mode == "hidden" { self.remote.qr_mode = "pill".into() }
        self.sync()
    }

    /// Tự mở biểu mẫu gắn với slide vừa chiếu tới (mỗi biểu mẫu một lần trong phiên trình chiếu).
    pub fn forms_auto(&mut self) {
        let Some(idx) = self.showing.as_ref().map(|s| s.show.index) else { self.forms.last_slide = None; return };
        if self.forms.last_slide == Some(idx) || !self.remote.running() { return }
        self.forms.last_slide = Some(idx);
        let opened = self.remote.audience.lock().map(|a| a.opened_ids.clone()).unwrap_or_default();
        let Some(f) = self.engage.forms.iter().find(|f| f.auto_open && f.slide == idx + 1 && !opened.contains(&f.id) && f.problem().is_none()).cloned() else { return };
        if self.remote.audience.lock().map(|mut a| a.form_open(&f).is_ok()).unwrap_or(false) {
            self.save_runs(false);
            self.toast(format!("Đã tự mở biểu mẫu “{}”", f.display_title()));
        }
    }

    /// Bắt đầu phiên trình chiếu: cho phép tự mở lại các biểu mẫu.
    pub fn forms_show_started(&mut self) {
        self.forms.last_slide = None;
        if let Ok(mut a) = self.remote.audience.lock() { a.opened_ids.clear() }
    }

    /// Ẩn / hiện mọi câu trả lời là một từ (đám mây từ) của câu `q`.
    pub fn form_hide_word(&mut self, q: usize, key: &str) -> Task<Msg> {
        if let Ok(mut a) = self.remote.audience.lock() {
            if let Some(r) = a.run.as_mut() {
                let ids: Vec<(String, bool)> = r.responses.get(q).map(|rs| rs.iter().filter(|x| remote::word_key(x.value.as_str().unwrap_or("")) == key).map(|x| (x.id.clone(), x.hidden)).collect()).unwrap_or_default();
                let hide = ids.iter().any(|(_, h)| !h);
                for (id, h) in ids { if h != hide { r.toggle_hidden(q, &id); } }
            }
        }
        self.sync()
    }

    /// Xuất kết quả: `None` = biểu mẫu đang chạy, `Some(file)` = lần chạy đã lưu.
    pub fn form_export(&mut self, from: Option<PathBuf>, csv: bool) -> Task<Msg> {
        let run = match &from {
            None => self.remote.run(),
            Some(p) => remote::results::read_run(p),
        };
        let Some(run) = run else { self.toast("Không có kết quả để xuất."); return Task::none() };
        let title = if from.is_some() { run.deck_title.clone() } else { self.deck.as_ref().map(|d| d.title.clone()).unwrap_or_default() };
        let body = if csv { remote::results::export_csv(&run) } else { remote::results::export_markdown(&run, &title) };
        let base: String = run.form.display_title().chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect::<String>().trim_matches('-').chars().take(40).collect();
        let name = format!("ket-qua-{}.{}", if base.is_empty() { "bieu-mau".into() } else { base }, if csv { "csv" } else { "md" });
        save_dialog(name, body, csv)
    }

    pub fn data_update(&mut self, e: DEd) -> Task<Msg> {
        let d = &mut self.forms.data;
        match e {
            DEd::Refresh => {
                self.save_runs(true);
                let runs = remote::results::list_all(&self.results_root());
                let d = &mut self.forms.data;
                if d.sel.as_ref().is_some_and(|p| !runs.iter().any(|r| &r.0 == p)) { d.sel = None }
                d.runs = runs;
                d.confirm = None;
            }
            DEd::Filter(k) => { d.filter = k; d.confirm = None }
            DEd::Query(q) => d.query = q,
            DEd::Select(p) => { d.sel = p; d.confirm = None }
            DEd::DelRun(p) => {
                if d.confirm.as_ref() != Some(&(p.clone(), None)) { d.confirm = Some((p, None)); return Task::none() }
                d.confirm = None;
                match std::fs::remove_file(&p) {
                    Ok(()) => { d.runs.retain(|r| r.0 != p); if d.sel.as_ref() == Some(&p) { d.sel = None } self.toast("Đã xoá lần chạy.") }
                    Err(e) => self.toast(format!("Không xoá được: {e}")),
                }
            }
            DEd::DelVoter(p, v) => {
                let key = (p.clone(), Some(v.clone()));
                if d.confirm.as_ref() != Some(&key) { d.confirm = Some(key); return Task::none() }
                d.confirm = None;
                match remote::results::remove_voter(&p, &v) {
                    Ok(_) => {
                        if let Some(r) = remote::results::read_run(&p) { if let Some(x) = self.forms.data.runs.iter_mut().find(|x| x.0 == p) { x.1 = r } }
                        self.toast("Đã xoá thông tin của người này.");
                    }
                    Err(e) => self.toast(format!("Không xoá được: {e}")),
                }
            }
            DEd::Contacts => {
                let runs: Vec<&FormRun> = d.visible().into_iter().map(|x| &x.1).filter(|r| r.form.kind == FormKind::Collect).collect();
                if runs.is_empty() { self.toast("Chưa có biểu mẫu thu thập nào."); return Task::none() }
                let body = remote::results::export_contacts(&runs);
                return save_dialog("danh-ba.csv".into(), body, true);
            }
        }
        Task::none()
    }

    /// Lệnh của diễn giả cho biểu mẫu đang chạy (app hoặc điện thoại).
    pub fn form_cmd(&mut self, name: &str, arg: &serde_json::Value) -> Task<Msg> {
        self.remote.apply(name, arg);
        if matches!(name, "formClose" | "formClear") { self.save_runs(true) }
        self.sync()
    }

    pub fn quick_update(&mut self, e: QuickEd) -> Task<Msg> {
        let q = &mut self.remote.quick;
        match e {
            QuickEd::Toggle => self.remote.quick_on = !self.remote.quick_on,
            QuickEd::Kind(k) => {
                let text = std::mem::take(&mut q.text);
                let opts = std::mem::take(&mut q.options);
                *q = remotectl::quick_blank(k);
                q.text = text;
                if k.has_options() && opts.len() >= 2 { q.options = opts }
            }
            QuickEd::Text(t) => q.text = t,
            QuickEd::Opt(i, t) => if let Some(o) = q.options.get_mut(i) { *o = t },
            QuickEd::AddOpt => if q.options.len() < MAX_OPTIONS { q.options.push(String::new()) },
            QuickEd::DelOpt(i) => if q.options.len() > 2 && i < q.options.len() { q.options.remove(i); },
            QuickEd::Open(save) => {
                let mut qq = q.clone();
                qq.id = forms::new_id(3);
                let slide = self.showing.as_ref().map(|s| s.show.index + 1).unwrap_or(self.idx + 1);
                let f = Form { id: forms::new_id(3), slide: if save { slide } else { 0 }, questions: vec![qq], ..Default::default() };
                if let Some(p) = f.problem() { self.toast(p.replace("Câu 1: ", "")); return Task::none() }
                if save {
                    if self.engage.forms.len() >= MAX_FORMS { self.toast(format!("Mỗi bộ slide tối đa {MAX_FORMS} biểu mẫu.")); return Task::none() }
                    self.engage.forms.push(f.clone());
                    self.forms.save_at = Some(Instant::now());
                    self.forms_flush();
                }
                let t = self.form_open(&f);
                if self.remote.run().is_some_and(|r| r.form.id == f.id) {
                    self.remote.quick = remotectl::quick_blank(f.questions[0].kind);
                    self.remote.quick_on = false;
                }
                return t;
            }
        }
        Task::none()
    }

    pub fn forms_update(&mut self, e: FEd) -> Task<Msg> {
        let n = self.engage.forms.len();
        let sel = self.forms.sel.min(n.saturating_sub(1));
        let mut changed = true;
        match e {
            FEd::New(kind) => {
                if n >= MAX_FORMS { self.toast(format!("Mỗi bộ slide tối đa {MAX_FORMS} biểu mẫu.")); return Task::none() }
                let mut f = Form::new_kind(kind, &format!("{} {}", kind.label(), n + 1));
                f.slide = self.idx + 1;
                if kind == FormKind::Survey { f.questions[0].options = vec!["Lựa chọn 1".into(), "Lựa chọn 2".into()]; }
                self.engage.forms.push(f);
                self.forms.sel = n;
                self.forms.results = None;
            }
            FEd::Select(i) => { self.forms.sel = i.min(n.saturating_sub(1)); self.forms.results = None; changed = false }
            FEd::Dup(i) => if i < n && n < MAX_FORMS {
                let f = self.engage.forms[i].duplicate();
                self.engage.forms.insert(i + 1, f);
                self.forms.sel = i + 1;
            },
            FEd::Del(i) => if i < n {
                let f = self.engage.forms.remove(i);
                self.forms.sel = sel.min(self.engage.forms.len().saturating_sub(1));
                self.toast(format!("Đã xoá “{}”", f.display_title()));
            },
            FEd::Move(i, d) => if let Some(j) = clamp_move(n, i, d) { self.engage.forms.swap(i, j); self.forms.sel = j },
            FEd::Results(on) => {
                changed = false;
                self.forms.results = if on { self.results_dir().map(|d| remote::results::list_runs(&d)) } else { None };
            }
            FEd::ResultDel(p) => {
                changed = false;
                let _ = std::fs::remove_file(&p);
                if let Some(d) = self.results_dir() { self.forms.results = Some(remote::results::list_runs(&d)) }
            }
            e => {
                let Some(f) = self.engage.forms.get_mut(sel) else { return Task::none() };
                match e {
                    FEd::Title(t) => f.title = t.chars().take(forms::MAX_TITLE_LEN).collect(),
                    FEd::Slide(s) => { f.slide = s; if s == 0 { f.auto_open = false } }
                    FEd::AutoOpen(b) => f.auto_open = b && f.slide > 0,
                    FEd::AddQ(k) => if f.questions.len() < MAX_QUESTIONS && f.kind.qtypes().contains(&k) {
                        let q = if f.kind == FormKind::Quiz {
                            let mut q = FormQuestion::new_quiz();
                            if k == QType::Multi { q.kind = k; q.correct = vec![0, 1] }
                            q
                        } else {
                            let mut q = FormQuestion::new(k);
                            if k.has_options() { q.options = vec!["Lựa chọn 1".into(), "Lựa chọn 2".into()] }
                            q
                        };
                        f.questions.push(q);
                    } else { changed = false },
                    FEd::QText(i, t) => if let Some(q) = f.questions.get_mut(i) { q.text = t.chars().take(forms::MAX_QUESTION_LEN).collect() },
                    FEd::QKind(i, k) => if let Some(q) = f.questions.get_mut(i) {
                        if q.kind != k {
                            let old = q.clone();
                            let keep_text = !(old.kind.is_contact() && old.text == old.kind.default_text());
                            *q = FormQuestion { id: old.id.clone(), ..FormQuestion::new(k) };
                            if keep_text && !old.text.is_empty() { q.text = old.text.clone() }
                            if k.has_options() { q.options = if old.options.len() >= 2 { old.options.clone() } else { vec!["Lựa chọn 1".into(), "Lựa chọn 2".into()] } }
                            if f.kind == FormKind::Quiz {
                                q.seconds = old.seconds;
                                q.correct = if k == QType::Single { old.correct.first().copied().into_iter().collect() } else { old.correct.clone() };
                                if q.correct.is_empty() { q.correct = vec![0] }
                            }
                            if f.kind == FormKind::Collect { q.required = old.required || k.is_contact() }
                        }
                    },
                    FEd::QOpt(i, j, t) => if let Some(o) = f.questions.get_mut(i).and_then(|q| q.options.get_mut(j)) { *o = t.chars().take(forms::MAX_OPTION_LEN).collect() },
                    FEd::QAddOpt(i) => if let Some(q) = f.questions.get_mut(i).filter(|q| q.options.len() < MAX_OPTIONS) { q.options.push(String::new()) },
                    FEd::QDelOpt(i, j) => if let Some(q) = f.questions.get_mut(i).filter(|q| q.options.len() > 2 && j < q.options.len()) {
                        q.options.remove(j);
                        let j = j as u32;
                        q.correct = q.correct.iter().filter(|&&c| c != j).map(|&c| if c > j { c - 1 } else { c }).collect();
                    },
                    FEd::QMaxPick(i, m) => if let Some(q) = f.questions.get_mut(i) { q.max_pick = m },
                    FEd::QMaxWords(i, m) => if let Some(q) = f.questions.get_mut(i) { q.max_words = m.clamp(1, forms::MAX_WORDS) },
                    FEd::QScale(i, lo, hi) => if let Some(q) = f.questions.get_mut(i) { q.min = lo; q.max = hi },
                    FEd::QMinLabel(i, t) => if let Some(q) = f.questions.get_mut(i) { q.min_label = t.chars().take(30).collect() },
                    FEd::QMaxLabel(i, t) => if let Some(q) = f.questions.get_mut(i) { q.max_label = t.chars().take(30).collect() },
                    FEd::QDel(i) => if i < f.questions.len() && f.questions.len() > 1 { f.questions.remove(i); } else { changed = false },
                    FEd::QDup(i) => if i < f.questions.len() && f.questions.len() < MAX_QUESTIONS {
                        let mut q = f.questions[i].clone();
                        q.id = forms::new_id(3);
                        f.questions.insert(i + 1, q);
                    },
                    FEd::QMove(i, d) => if let Some(j) = clamp_move(f.questions.len(), i, d) { f.questions.swap(i, j) },
                    FEd::QCorrect(i, j) => if let Some(q) = f.questions.get_mut(i) {
                        let j = j as u32;
                        if q.kind == QType::Single { q.correct = vec![j] }
                        else if q.correct.contains(&j) { q.correct.retain(|&c| c != j) }
                        else { q.correct.push(j); q.correct.sort_unstable() }
                    },
                    FEd::QSeconds(i, sec) => if let Some(q) = f.questions.get_mut(i) { q.seconds = sec },
                    FEd::QRequired(i, b) => if let Some(q) = f.questions.get_mut(i) { q.required = b },
                    FEd::Consent(t) => f.consent = t.chars().take(forms::MAX_CONSENT_LEN).collect(),
                    _ => changed = false,
                }
            }
        }
        if changed { self.forms.save_at = Some(Instant::now()) }
        Task::none()
    }

    /// Mở biểu mẫu soạn sẵn theo id (nút "▶ Mở" trong popup).
    pub fn form_open_id(&mut self, id: &str) -> Task<Msg> {
        self.forms_flush();
        match self.engage.forms.iter().find(|f| f.id == id).cloned() {
            Some(f) => self.form_open(&f),
            None => Task::none(),
        }
    }
}

/// Hộp thoại lưu file rồi ghi `body`.
fn save_dialog(name: String, body: String, csv: bool) -> Task<Msg> {
    Task::perform(async move {
        let dlg = rfd::AsyncFileDialog::new().set_title("Lưu kết quả").set_file_name(&name);
        let dlg = if csv { dlg.add_filter("CSV (Excel)", &["csv"]) } else { dlg.add_filter("Markdown", &["md"]) };
        match dlg.save_file().await {
            Some(h) => std::fs::write(h.path(), body).map(|_| true).map_err(|e| e.to_string()),
            None => Ok(false),
        }
    }, |r| match r { Ok(true) => Msg::Toast("Đã xuất file.".into()), Ok(false) => Msg::Ignore, Err(e) => Msg::Toast(format!("Không lưu được: {e}")) })
}

/// Biểu mẫu thử cho bước tự kiểm tra (đủ 5 loại câu).
pub fn sample_form() -> serde_json::Value {
    json!({ "id": "selftest", "title": "Khảo sát mở đầu", "questions": [
        { "id": "q1", "type": "single", "text": "Bạn biết đến buổi chia sẻ qua đâu?", "options": ["Facebook", "Bạn bè", "Email", "Khác"] },
        { "id": "q2", "type": "multi", "text": "Bạn quan tâm phần nào?", "options": ["Mở đầu", "Số liệu", "Kết luận"], "maxPick": 2 },
        { "id": "q3", "type": "wordcloud", "text": "Một từ mô tả hôm nay?", "maxWords": 2 },
        { "id": "q4", "type": "text", "text": "Góp ý cho diễn giả" },
        { "id": "q5", "type": "scale", "text": "Mức hài lòng", "min": 1, "max": 5, "minLabel": "Tệ", "maxLabel": "Tuyệt vời" }
    ] })
}

impl App {
    /// Tự kiểm tra: vài người xem giả trả lời biểu mẫu thử.
    pub fn selftest_answers(&mut self) {
        let Ok(mut a) = self.remote.audience.lock() else { return };
        let Some(rid) = a.run.as_ref().map(|r| r.run_id.clone()) else { return };
        let words = [["vui", "hào hứng"], ["Vui", "bổ ích"], ["mới mẻ", "vui"], ["bổ ích", "thực tế"], ["hào hứng", "vui"], ["thực tế", "rõ ràng"], ["vui", "ngắn gọn"]];
        let texts = ["Phần số liệu rất thuyết phục", "Nên thêm ví dụ thực tế hơn", "Slide đẹp, dễ theo dõi", "Mong có tài liệu gửi sau buổi"];
        for i in 0..7usize {
            let v = format!("demo{i}");
            let _ = a.form_answer(&rid, "q1", &json!([0, 1, 1, 2, 0, 1, 3][i]), &v);
            let multi = [json!([0, 1]), json!([1]), json!([1, 2]), json!([0]), json!([1, 2]), json!([2]), json!([0, 1])];
            let _ = a.form_answer(&rid, "q2", &multi[i], &v);
            let _ = a.form_answer(&rid, "q3", &json!(words[i]), &v);
            if i < texts.len() { let _ = a.form_answer(&rid, "q4", &json!(texts[i]), &v); }
            let _ = a.form_answer(&rid, "q5", &json!([5, 4, 4, 5, 3, 4, 5][i]), &v);
        }
        a.apply_cmd("formStage", &json!({ "q": 2 }));
    }
}

impl App {
    /// Tự kiểm tra: mở đố vui thử, 5 người chơi vào phòng chờ.
    pub fn selftest_quiz_open(&mut self) {
        let f: Form = serde_json::from_value(json!({ "id": "stquiz", "title": "Đố vui khởi động", "kind": "quiz", "questions": [
            { "id": "a", "type": "single", "text": "Thủ đô của Việt Nam là thành phố nào?", "options": ["TP. Hồ Chí Minh", "Hà Nội", "Đà Nẵng", "Huế"], "correct": [1], "seconds": 20 },
            { "id": "b", "type": "multi", "text": "Những số nào là số chẵn?", "options": ["3", "4", "7", "10"], "correct": [1, 3], "seconds": 30 }
        ] })).unwrap();
        let _ = self.form_open(&f);
        if let Ok(mut a) = self.remote.audience.lock() {
            let Some(rid) = a.run.as_ref().map(|r| r.run_id.clone()) else { return };
            for (i, n) in ["Mèo Mướp", "Cún Con", "Gà Tre", "Sóc Nâu", "Thỏ Trắng"].iter().enumerate() { let _ = a.form_join(&rid, n, &format!("demo{i}")); }
        }
    }

    pub fn selftest_quiz_answers(&mut self) {
        let Ok(mut a) = self.remote.audience.lock() else { return };
        let Some(rid) = a.run.as_ref().map(|r| r.run_id.clone()) else { return };
        for (i, v) in [1, 1, 0, 1].iter().enumerate() {
            std::thread::sleep(Duration::from_millis(30));
            let _ = a.form_answer(&rid, "a", &json!(v), &format!("demo{i}"));
        }
    }

    /// Tự kiểm tra: mở biểu mẫu thu thập, 3 người gửi thông tin.
    pub fn selftest_collect(&mut self) {
        let f = Form { id: "stcol".into(), ..Form::new_kind(FormKind::Collect, "Nhận tài liệu sau buổi") };
        let ids: Vec<String> = f.questions.iter().map(|q| q.id.clone()).collect();
        let _ = self.form_open(&f);
        let Ok(mut a) = self.remote.audience.lock() else { return };
        let Some(rid) = a.run.as_ref().map(|r| r.run_id.clone()) else { return };
        for (i, (n, e, p)) in [("Nguyễn Thu Lan", "lan@congty.vn", "0912 345 678"), ("Trần Minh Huy", "huy@congty.vn", "0987654321"), ("Lê Hà", "ha@truong.edu.vn", "")].iter().enumerate() {
            let mut ans = json!({ ids[0].clone(): n, ids[1].clone(): e });
            if !p.is_empty() { ans[ids[2].clone()] = json!(p) }
            let _ = a.form_submit(&rid, &ans, true, &format!("col{i}"));
        }
    }
}
