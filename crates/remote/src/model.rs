//! Trạng thái trình chiếu gửi cho điện thoại (giống `snapshot()` trong main.js) và phần tương tác
//! của khán giả (hỏi đáp, biểu mẫu) — phần này dùng chung giữa app và máy chủ.

use serde::{Deserialize, Serialize};
use deck::forms::{Form, FormKind, FormQuestion, QType, MAX_FIELD_LEN, MAX_TEXT_LEN, MAX_WORD_LEN, QUIZ_POINTS};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// Số câu hỏi giữ lại tối đa (câu mới nhất ở đầu danh sách).
pub const QA_MAX: usize = 200;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Timer {
    pub running: bool,
    /// ms kể từ epoch
    pub started_at: i64,
    pub acc: i64,
    pub target_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Draw {
    /// "laser" | "pen" | null
    pub mode: Option<String>,
    pub color: String,
}
impl Default for Draw {
    fn default() -> Self { Self { mode: None, color: "#ff3b30".into() } }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Question {
    pub id: String,
    pub author: String,
    pub text: String,
    /// ms kể từ epoch
    pub at: i64,
    pub answered: bool,
    pub spotlight: bool,
    /// Số slide (1-indexed) khán giả đang xem lúc gửi câu hỏi (CHỈ dùng nội bộ cho diễn giả & AI).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slide: Option<usize>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LangOption {
    pub code: String,
    pub label: String,
}

/// Giống `snapshot()` của main.js (JSON camelCase).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Snapshot {
    pub index: usize,
    /// "black" | "white" | "end" | null
    pub screen: Option<String>,
    pub showing: bool,
    pub single: bool,
    pub view: String,
    pub timer: Timer,
    pub step: u32,
    pub step_total: u32,
    pub draw: Draw,
    pub max_reached: usize,
    /// "hidden" | "pill" | "card"
    pub audience_qr: String,
    pub qa_open: bool,
    pub reactions_on: bool,
    /// Khán giả được xem mọi slide (không chỉ tới slide đã chiếu).
    pub share_all: bool,
    /// Khán giả được tải bộ slide (file do app đặt qua `RemoteServer::set_download`).
    pub download: bool,
    pub qa_list: Vec<Question>,
    /// Biểu mẫu đang chạy (bản đầy đủ cho diễn giả; khán giả nhận bản lọc).
    pub form: Option<FormRun>,
    pub total: usize,
    pub digits: String,
    pub lang: String,
    /// Bật/tắt chế độ cho phép khán giả tự chọn ngôn ngữ xem slide trên điện thoại.
    #[serde(default)]
    pub i18n_open: bool,
    /// Danh sách ngôn ngữ được diễn giả MỞ cho khán giả (hiển thị trong `watch.html`).
    #[serde(default)]
    pub i18n_langs: Vec<LangOption>,
    /// Toàn bộ gói ngôn ngữ có sẵn trong bộ slide (CHỈ gửi trong `presenter_payload`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub i18n_all_langs: Vec<LangOption>,
    /// Trạng thái AI Co-pilot (CHỈ gửi trong `presenter_payload`, tuyệt đối không lộ ra khán giả).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copilot: Option<Value>,
}

impl Default for Snapshot {
    fn default() -> Self {
        Self {
            index: 0,
            screen: None,
            showing: false,
            single: false,
            view: "audience".into(),
            timer: Timer::default(),
            step: 0,
            step_total: 0,
            draw: Draw::default(),
            max_reached: 0,
            audience_qr: "hidden".into(),
            qa_open: true,
            reactions_on: true,
            share_all: false,
            download: false,
            qa_list: Vec::new(),
            form: None,
            total: 0,
            digits: String::new(),
            lang: "vi".into(),
            i18n_open: false,
            i18n_langs: Vec::new(),
            i18n_all_langs: Vec::new(),
            copilot: None,
        }
    }
}

/// Bộ slide mà máy chủ được phép phục vụ (file đọc từ `root`).
#[derive(Debug, Clone, Default)]
pub struct RemoteDeck {
    /// Mã bộ slide trong URL `/watch/<k>/deck/<id>/…`; rỗng thì không kiểm tra.
    pub id: String,
    pub title: String,
    pub size: (u32, u32),
    pub root: PathBuf,
    pub slides: Vec<RemoteSlide>,
}

#[derive(Debug, Clone, Default)]
pub struct RemoteSlide {
    /// Đường dẫn tương đối trong `root`, ví dụ "slides/01.html".
    pub file: String,
    pub title: String,
    pub notes: String,
}

/// Một câu trả lời thô. Đám mây từ: mỗi từ là một câu trả lời riêng (để ẩn từng từ).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Response {
    pub id: String,
    pub voter: String,
    pub at: i64,
    /// `single`/`multi`: mảng chỉ số; `wordcloud`/`text`: chuỗi; `scale`: số.
    pub value: Value,
    #[serde(default)]
    pub hidden: bool,
    /// Đố vui: điểm của câu trả lời (0 = sai).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub points: Option<u32>,
}

/// Nhịp của đố vui (diễn giả bấm "Tiếp" để sang bước sau).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QuizPhase {
    /// Phòng chờ: người chơi đặt biệt danh.
    #[default]
    Lobby,
    /// Đang hỏi câu `stage_q`, có đếm giờ.
    Question,
    /// Lộ đáp án câu `stage_q`.
    Reveal,
    /// Bảng xếp hạng sau câu `stage_q`.
    Board,
    /// Kết quả cuối.
    Final,
}

/// Dời hạn trả lời (bù độ trễ mạng), ms.
pub const QUIZ_GRACE_MS: i64 = 1000;
pub const MAX_NICK: usize = 20;
/// Số người hiện ở bảng xếp hạng trên màn chiếu.
pub const BOARD_TOP: usize = 5;

/// Một lần mở biểu mẫu. Gửi nguyên cho diễn giả; khán giả nhận [`FormRun::audience_view`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormRun {
    pub run_id: String,
    pub form: Form,
    pub open: bool,
    /// Câu đang hiện kết quả trên màn chiếu (None = ẩn).
    pub stage_q: Option<usize>,
    pub started_at: i64,
    #[serde(default)]
    pub ended_at: i64,
    /// Theo từng câu (cùng thứ tự `form.questions`).
    pub responses: Vec<Vec<Response>>,
    /// Số người đã gửi ít nhất một câu.
    pub responders: usize,
    /// Người tham gia có tên: biệt danh (đố vui) hoặc họ tên (thu thập). voter → tên.
    #[serde(default)]
    pub players: BTreeMap<String, String>,
    #[serde(default)]
    pub phase: QuizPhase,
    /// Đố vui: lúc bắt đầu / hạn trả lời câu hiện tại (ms kể từ epoch).
    #[serde(default)]
    pub q_started: i64,
    #[serde(default)]
    pub q_deadline: i64,
    /// Quay số: những người đã trúng (voter), người đang hiện trên màn chiếu.
    #[serde(default)]
    pub drawn: Vec<String>,
    #[serde(default)]
    pub winner: Option<String>,
    /// Bộ slide của lần chạy (app điền khi lưu, để màn Dữ liệu hiển thị).
    #[serde(default)]
    pub deck_title: String,
    #[serde(default)]
    pub deck_root: String,
    #[serde(skip)]
    who: HashSet<String>,
    #[serde(skip)]
    answered: HashSet<(String, usize)>,
}

/// Dòng bảng xếp hạng.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Rank { pub voter: String, pub name: String, pub score: u32, pub correct: usize }

/// Số người tối đa hiện ở danh sách trả lời tự do / đám mây cho khán giả.
pub const AUDIENCE_TEXTS: usize = 30;
pub const AUDIENCE_WORDS: usize = 40;

/// Chuẩn hoá một từ của đám mây: bỏ khoảng trắng thừa, khoá so sánh không phân biệt hoa thường.
pub fn word_key(w: &str) -> String { w.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase() }

/// Kiểm tra giá trị trả lời một câu; trả các giá trị sẽ lưu (đám mây từ: mỗi từ một giá trị).
pub fn check_value(q: &FormQuestion, value: &Value) -> Result<Vec<Value>, String> {
    let bad = || "Câu trả lời không hợp lệ.".to_string();
    let idx = |v: &Value| v.as_f64().filter(|f| f.fract() == 0.0 && *f >= 0.0).map(|f| f as usize);
    let short = |v: &Value| -> Result<String, String> {
        let t = v.as_str().ok_or_else(bad)?.split_whitespace().collect::<Vec<_>>().join(" ");
        if t.is_empty() { return Err("Đang trống.".into()) }
        if t.chars().count() > MAX_FIELD_LEN { return Err(format!("Tối đa {MAX_FIELD_LEN} ký tự.")) }
        Ok(t)
    };
    let mut out: Vec<Value> = Vec::new();
    match q.kind {
        QType::Single => {
            let i = idx(value).or_else(|| value.as_array().filter(|a| a.len() == 1).and_then(|a| idx(&a[0]))).ok_or_else(bad)?;
            if i >= q.options.len() { return Err(bad()) }
            out.push(json!([i]));
        }
        QType::Multi => {
            let arr = value.as_array().ok_or_else(bad)?;
            let mut picks: Vec<usize> = arr.iter().map(idx).collect::<Option<Vec<_>>>().ok_or_else(bad)?;
            picks.sort_unstable();
            picks.dedup();
            if picks.is_empty() { return Err("Hãy chọn ít nhất một lựa chọn.".into()) }
            if picks.len() > q.pick_limit() { return Err(format!("Chỉ được chọn tối đa {}.", q.pick_limit())) }
            if picks.iter().any(|&i| i >= q.options.len()) { return Err(bad()) }
            out.push(json!(picks));
        }
        QType::Wordcloud => {
            let words: Vec<String> = match value {
                Value::String(s) => vec![s.clone()],
                Value::Array(a) => a.iter().map(|v| v.as_str().unwrap_or("").to_string()).collect(),
                _ => return Err(bad()),
            };
            let mut seen = HashSet::new();
            let words: Vec<String> = words.iter()
                .map(|w| w.split_whitespace().collect::<Vec<_>>().join(" "))
                .filter(|w| !w.is_empty())
                .filter(|w| seen.insert(word_key(w)))
                .collect();
            if words.is_empty() { return Err("Hãy nhập ít nhất một từ.".into()) }
            if words.len() > q.word_limit() { return Err(format!("Chỉ được nhập tối đa {} từ.", q.word_limit())) }
            if words.iter().any(|w| w.chars().count() > MAX_WORD_LEN) { return Err(format!("Mỗi từ tối đa {MAX_WORD_LEN} ký tự.")) }
            out.extend(words.into_iter().map(Value::String));
        }
        QType::Text => {
            let t = value.as_str().ok_or_else(bad)?.trim();
            if t.is_empty() { return Err("Câu trả lời đang trống.".into()) }
            if t.chars().count() > MAX_TEXT_LEN { return Err(format!("Tối đa {MAX_TEXT_LEN} ký tự.")) }
            out.push(Value::String(t.to_string()));
        }
        QType::Scale => {
            let (lo, hi) = q.scale_range();
            let v = idx(value).ok_or_else(bad)? as u32;
            if v < lo || v > hi { return Err(bad()) }
            out.push(json!(v));
        }
        QType::Name => out.push(Value::String(short(value)?)),
        QType::Email => {
            let t = short(value)?;
            if !deck::forms::valid_email(&t) { return Err("Email chưa đúng dạng (vd: ten@congty.vn).".into()) }
            out.push(Value::String(t.to_lowercase()));
        }
        QType::Phone => {
            let t = short(value)?;
            out.push(Value::String(deck::forms::normalize_phone(&t).ok_or("Số điện thoại chưa đúng (8–15 chữ số).")?));
        }
    }
    Ok(out)
}

impl FormRun {
    pub fn new(form: &Form) -> Self {
        let form = form.cleaned();
        let n = form.questions.len();
        let stage_q = if form.kind == FormKind::Quiz { None } else { Some(0).filter(|_| n > 0) };
        Self { run_id: rand_hex(4), form, open: true, stage_q, started_at: now_ms(), ended_at: 0,
            responses: vec![Vec::new(); n], responders: 0, players: BTreeMap::new(), phase: QuizPhase::Lobby, q_started: 0, q_deadline: 0,
            drawn: Vec::new(), winner: None, deck_title: String::new(), deck_root: String::new(), who: HashSet::new(), answered: HashSet::new() }
    }

    pub fn kind(&self) -> FormKind { self.form.kind }

    /// Dựng lại các tập phụ (sau khi đọc từ file hoặc xoá một người).
    pub fn rebuild(&mut self) {
        self.who.clear();
        self.answered.clear();
        for (qi, rs) in self.responses.iter().enumerate() {
            for r in rs { self.who.insert(r.voter.clone()); self.answered.insert((r.voter.clone(), qi)); }
        }
        if self.form.kind == FormKind::Quiz { for v in self.players.keys() { self.who.insert(v.clone()); } }
        self.responders = self.who.len();
    }

    /// Xoá mọi dữ liệu của một người (quyền xoá dữ liệu cá nhân).
    pub fn remove_voter(&mut self, voter: &str) -> bool {
        let before: usize = self.responses.iter().map(Vec::len).sum::<usize>() + self.players.len();
        for rs in &mut self.responses { rs.retain(|r| r.voter != voter) }
        self.players.remove(voter);
        self.drawn.retain(|v| v != voter);
        if self.winner.as_deref() == Some(voter) { self.winner = None }
        self.rebuild();
        before != self.responses.iter().map(Vec::len).sum::<usize>() + self.players.len()
    }

    /// Những người đã tham gia theo thứ tự lần đầu xuất hiện: (voter, thời điểm đầu tiên).
    pub fn voters(&self) -> Vec<(String, i64)> {
        let mut first: BTreeMap<String, i64> = BTreeMap::new();
        for r in self.responses.iter().flatten() { first.entry(r.voter.clone()).and_modify(|t| *t = (*t).min(r.at)).or_insert(r.at); }
        for v in self.players.keys() { first.entry(v.clone()).or_insert(i64::MAX); }
        let mut v: Vec<(String, i64)> = first.into_iter().collect();
        v.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        v
    }

    /// Tên hiển thị của một người (biệt danh / họ tên), trống nếu ẩn danh.
    pub fn name_of(&self, voter: &str) -> String { self.players.get(voter).cloned().unwrap_or_default() }

    // ───── đố vui ─────

    /// Đặt / đổi biệt danh (đố vui). Không phân biệt hoa thường khi kiểm tra trùng.
    pub fn join(&mut self, voter: &str, name: &str) -> Result<String, String> {
        if self.form.kind != FormKind::Quiz { return Err("Biểu mẫu này không cần biệt danh.".into()) }
        if !self.open || self.phase == QuizPhase::Final { return Err("Trò chơi đã kết thúc.".into()) }
        let name: String = name.split_whitespace().collect::<Vec<_>>().join(" ");
        let n = name.chars().count();
        if n == 0 { return Err("Hãy nhập biệt danh.".into()) }
        if n > MAX_NICK { return Err(format!("Biệt danh tối đa {MAX_NICK} ký tự.")) }
        let key = name.to_lowercase();
        if self.players.iter().any(|(v, x)| v != voter && x.to_lowercase() == key) { return Err("Biệt danh này đã có người dùng, chọn tên khác nhé.".into()) }
        self.players.insert(voter.to_string(), name.clone());
        if self.who.insert(voter.to_string()) { self.responders = self.who.len(); }
        Ok(name)
    }

    /// Bắt đầu câu đố `qi` (đếm giờ từ bây giờ).
    pub fn quiz_start(&mut self, qi: usize) {
        let Some(q) = self.form.questions.get(qi) else { return };
        let now = now_ms();
        self.stage_q = Some(qi);
        self.phase = QuizPhase::Question;
        self.q_started = now;
        self.q_deadline = now + q.quiz_seconds() as i64 * 1000;
        self.winner = None;
    }

    /// Nút "Tiếp" của diễn giả: phòng chờ → câu 1 → đáp án → bảng xếp hạng → câu 2 … → kết quả cuối.
    pub fn quiz_next(&mut self) {
        if self.form.kind != FormKind::Quiz { return }
        let n = self.form.questions.len();
        match self.phase {
            QuizPhase::Lobby => if n > 0 { self.quiz_start(0) },
            QuizPhase::Question => self.quiz_reveal(),
            QuizPhase::Reveal => self.phase = if self.stage_q.map(|q| q + 1 >= n).unwrap_or(true) { QuizPhase::Final } else { QuizPhase::Board },
            QuizPhase::Board => match self.stage_q.map(|q| q + 1).filter(|&q| q < n) {
                Some(q) => self.quiz_start(q),
                None => self.phase = QuizPhase::Final,
            },
            QuizPhase::Final => {}
        }
    }

    /// Lộ đáp án câu hiện tại (khoá nhận trả lời).
    pub fn quiz_reveal(&mut self) {
        if self.phase != QuizPhase::Question { return }
        self.phase = QuizPhase::Reveal;
        self.q_deadline = self.q_deadline.min(now_ms());
    }

    /// Gọi định kỳ: hết giờ hoặc mọi người đã trả lời thì lộ đáp án. Trả true nếu có đổi.
    pub fn quiz_tick(&mut self, now: i64) -> bool {
        if self.form.kind != FormKind::Quiz || self.phase != QuizPhase::Question { return false }
        let Some(qi) = self.stage_q else { return false };
        let all = !self.players.is_empty() && self.answered_count(qi) >= self.players.len();
        if now > self.q_deadline || all { self.quiz_reveal(); return true }
        false
    }

    /// Bảng xếp hạng (điểm cao trước; bằng điểm thì ai đúng nhiều hơn, rồi theo tên).
    pub fn leaderboard(&self) -> Vec<Rank> {
        let mut m: BTreeMap<&str, (u32, usize)> = self.players.keys().map(|v| (v.as_str(), (0, 0))).collect();
        for r in self.responses.iter().flatten() {
            let e = m.entry(r.voter.as_str()).or_insert((0, 0));
            let p = r.points.unwrap_or(0);
            e.0 += p;
            if p > 0 { e.1 += 1 }
        }
        let mut v: Vec<Rank> = m.into_iter().map(|(voter, (score, correct))| Rank { voter: voter.into(), name: self.name_of(voter), score, correct }).collect();
        v.sort_by(|a, b| b.score.cmp(&a.score).then(b.correct.cmp(&a.correct)).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
        v
    }

    /// Thông tin riêng của một người (điện thoại hỏi qua `/watch/me`).
    pub fn me(&self, voter: &str) -> Value {
        let mut v = json!({ "runId": self.run_id, "name": self.players.get(voter), "submitted": self.who.contains(voter) });
        if self.form.kind == FormKind::Quiz {
            let board = self.leaderboard();
            if let Some(i) = board.iter().position(|r| r.voter == voter) {
                v["score"] = json!(board[i].score);
                v["rank"] = json!(i + 1);
                v["of"] = json!(board.len());
            }
            if let Some(qi) = self.stage_q {
                let mine = self.responses.get(qi).and_then(|rs| rs.iter().find(|r| r.voter == voter));
                let reveal = matches!(self.phase, QuizPhase::Reveal | QuizPhase::Board | QuizPhase::Final);
                v["last"] = json!({ "q": qi, "answered": mine.is_some(),
                    "value": mine.map(|r| r.value.clone()),
                    "points": if reveal { mine.map(|r| r.points.unwrap_or(0)) } else { None },
                    "correct": if reveal { mine.map(|r| r.points.unwrap_or(0) > 0) } else { None } });
            }
        }
        if self.winner.as_deref() == Some(voter) { v["winner"] = json!(true) }
        v
    }

    // ───── quay số ─────

    /// Chọn ngẫu nhiên một người có tên chưa trúng. None nếu hết người.
    pub fn draw(&mut self) -> Option<String> {
        use rand::seq::SliceRandom;
        let pool: Vec<&String> = self.players.iter().filter(|(v, n)| !n.trim().is_empty() && !self.drawn.contains(v)).map(|(v, _)| v).collect();
        let pick = pool.choose(&mut rand::thread_rng()).map(|v| (*v).clone())?;
        self.drawn.push(pick.clone());
        self.winner = Some(pick.clone());
        Some(pick)
    }

    // ───── thu thập ─────

    /// Gửi cả biểu mẫu thu thập một lần. `answers`: { qid: giá trị }.
    pub fn submit(&mut self, answers: &Value, consent: bool, voter: &str) -> Result<(), String> {
        if self.form.kind != FormKind::Collect { return Err("Biểu mẫu này trả lời từng câu.".into()) }
        if !self.open { return Err("Biểu mẫu đã đóng nhận thông tin.".into()) }
        if self.who.contains(voter) { return Err("Bạn đã gửi thông tin rồi.".into()) }
        if !self.form.consent.is_empty() && !consent { return Err("Hãy đánh dấu ô đồng ý trước khi gửi.".into()) }
        let mut out: Vec<(usize, Vec<Value>)> = Vec::new();
        for (qi, q) in self.form.questions.iter().enumerate() {
            let v = answers.get(&q.id).cloned().unwrap_or(Value::Null);
            let empty = match &v { Value::Null => true, Value::String(s) => s.trim().is_empty(), Value::Array(a) => a.is_empty(), _ => false };
            if empty {
                if q.required { return Err(format!("Vui lòng điền “{}”.", q.text)) }
                continue;
            }
            let vals = check_value(q, &v).map_err(|e| format!("{}: {e}", q.text))?;
            out.push((qi, vals));
        }
        if out.is_empty() { return Err("Bạn chưa điền thông tin nào.".into()) }
        let at = now_ms();
        for (qi, vals) in out {
            if self.form.questions[qi].kind == QType::Name {
                if let Some(n) = vals.first().and_then(Value::as_str) { self.players.entry(voter.to_string()).or_insert_with(|| n.to_string()); }
            }
            for v in vals { self.responses[qi].push(Response { id: rand_hex(4), voter: voter.into(), at, value: v, hidden: false, points: None }); }
            self.answered.insert((voter.to_string(), qi));
        }
        if self.who.insert(voter.to_string()) { self.responders = self.who.len(); }
        Ok(())
    }

    pub fn question_index(&self, qid: &str) -> Option<usize> { self.form.questions.iter().position(|q| q.id == qid) }

    /// Kiểm tra và ghi câu trả lời. Lỗi trả chuỗi tiếng Việt cho điện thoại.
    pub fn answer(&mut self, qid: &str, value: &Value, voter: &str) -> Result<(), String> {
        if !self.open { return Err("Biểu mẫu đã đóng nhận trả lời.".into()) }
        if self.form.kind == FormKind::Collect { return Err("Biểu mẫu này gửi một lần.".into()) }
        let qi = self.question_index(qid).ok_or("Câu hỏi không tồn tại.")?;
        if self.answered.contains(&(voter.to_string(), qi)) { return Err("Bạn đã trả lời câu này rồi.".into()) }
        let now = now_ms();
        let quiz = self.form.kind == FormKind::Quiz;
        if quiz {
            if !self.players.contains_key(voter) { return Err("Hãy đặt biệt danh để tham gia.".into()) }
            if self.stage_q != Some(qi) || self.phase != QuizPhase::Question || now > self.q_deadline + QUIZ_GRACE_MS { return Err("Đã hết giờ trả lời câu này.".into()) }
        }
        let q = &self.form.questions[qi];
        let out = check_value(q, value)?;
        let points = quiz.then(|| {
            let picks: Vec<u32> = out.first().and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_u64).map(|x| x as u32).collect()).unwrap_or_default();
            let mut want = q.correct.clone();
            want.sort_unstable();
            if picks != want { return 0 }
            let limit = (q.quiz_seconds() as f64) * 1000.0;
            let el = ((now - self.q_started) as f64).clamp(0.0, limit);
            (QUIZ_POINTS as f64 * (1.0 - 0.5 * el / limit)).round() as u32
        });
        for v in out {
            self.responses[qi].push(Response { id: rand_hex(4), voter: voter.into(), at: now, value: v, hidden: false, points });
        }
        self.answered.insert((voter.to_string(), qi));
        if self.who.insert(voter.to_string()) { self.responders = self.who.len(); }
        Ok(())
    }

    /// Đảo ẩn/hiện một câu trả lời.
    pub fn toggle_hidden(&mut self, qi: usize, rid: &str) -> bool {
        match self.responses.get_mut(qi).and_then(|r| r.iter_mut().find(|x| x.id == rid)) {
            Some(r) => { r.hidden = !r.hidden; true }
            None => false,
        }
    }

    /// Số người đã trả lời câu `qi`.
    pub fn answered_count(&self, qi: usize) -> usize {
        let mut v: Vec<&str> = self.responses.get(qi).map(|r| r.iter().map(|x| x.voter.as_str()).collect()).unwrap_or_default();
        v.sort_unstable();
        v.dedup();
        v.len()
    }

    /// Tổng hợp kết quả một câu (không tính câu đã ẩn). `limit` giới hạn số từ / câu trả lời tự do.
    pub fn summary(&self, qi: usize, limit: usize) -> Value {
        let Some(q) = self.form.questions.get(qi) else { return Value::Null };
        let rs: Vec<&Response> = self.responses[qi].iter().filter(|r| !r.hidden).collect();
        let total = self.answered_count(qi);
        let mut v = json!({ "q": qi, "id": q.id, "type": q.kind, "text": q.text, "total": total });
        match q.kind {
            QType::Single | QType::Multi => {
                let mut counts = vec![0u32; q.options.len()];
                for r in &rs { for i in r.value.as_array().into_iter().flatten().filter_map(Value::as_u64) { if let Some(c) = counts.get_mut(i as usize) { *c += 1 } } }
                v["options"] = json!(q.options);
                v["counts"] = json!(counts);
                if q.kind == QType::Multi { v["maxPick"] = json!(q.pick_limit()); }
                if self.form.kind == FormKind::Quiz { v["correct"] = json!(q.correct); }
            }
            QType::Wordcloud => {
                let mut map: Vec<(String, String, u32)> = Vec::new();
                for r in &rs {
                    let w = r.value.as_str().unwrap_or("");
                    let k = word_key(w);
                    match map.iter_mut().find(|e| e.0 == k) { Some(e) => e.2 += 1, None => map.push((k, w.to_string(), 1)) }
                }
                map.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
                map.truncate(limit);
                v["words"] = json!(map.iter().map(|e| json!({ "text": e.1, "count": e.2 })).collect::<Vec<_>>());
            }
            QType::Text | QType::Name | QType::Email | QType::Phone => {
                let items: Vec<Value> = rs.iter().rev().take(limit).map(|r| json!({ "id": r.id, "text": r.value, "at": r.at })).collect();
                v["items"] = json!(items);
            }
            QType::Scale => {
                let (lo, hi) = q.scale_range();
                let mut counts = vec![0u32; (hi - lo + 1) as usize];
                let mut sum = 0u64;
                for r in &rs { if let Some(x) = r.value.as_u64() { if let Some(c) = counts.get_mut((x as u32).saturating_sub(lo) as usize) { *c += 1; sum += x; } } }
                let n: u32 = counts.iter().sum();
                v["min"] = json!(lo);
                v["max"] = json!(hi);
                v["minLabel"] = json!(q.min_label);
                v["maxLabel"] = json!(q.max_label);
                v["counts"] = json!(counts);
                v["avg"] = if n > 0 { json!((sum as f64 / n as f64 * 10.0).round() / 10.0) } else { Value::Null };
            }
        }
        v
    }

    /// Kết quả câu đang chiếu (khảo sát).
    fn survey_stage(&self) -> Option<Value> {
        let qi = self.stage_q?;
        let mut v = self.summary(qi, if self.form.questions.get(qi)?.kind == QType::Text { AUDIENCE_TEXTS } else { AUDIENCE_WORDS });
        v["count"] = json!(self.form.questions.len());
        v["open"] = json!(self.open);
        v["responders"] = json!(self.responders);
        Some(v)
    }

    /// Câu đố hiện tại cho khán giả: không có đáp án trước khi lộ.
    fn quiz_question(&self, qi: usize) -> Value {
        let q = &self.form.questions[qi];
        json!({ "id": q.id, "type": q.kind, "text": q.text, "options": q.options, "maxPick": if q.kind == QType::Multi { q.correct.len() } else { 1 }, "seconds": q.quiz_seconds() })
    }

    fn board_json(&self, top: usize) -> Value {
        json!(self.leaderboard().into_iter().take(top).map(|r| json!({ "name": r.name, "score": r.score, "correct": r.correct })).collect::<Vec<_>>())
    }

    /// Trạng thái đố vui dùng chung cho màn chiếu và điện thoại (không lộ đáp án khi đang hỏi).
    /// `now` = None: không kèm `remainMs` (màn chiếu tự đếm theo `deadline`, cùng đồng hồ với app).
    fn quiz_view(&self, now: Option<i64>, board_top: usize) -> Value {
        let n = self.form.questions.len();
        let mut v = json!({ "type": "quiz", "title": self.form.display_title(), "phase": self.phase, "players": self.players.len(), "count": n, "open": self.open });
        if self.phase == QuizPhase::Lobby {
            let mut names: Vec<&String> = self.players.values().collect();
            names.reverse();
            v["names"] = json!(names.into_iter().take(40).collect::<Vec<_>>());
        }
        if let Some(qi) = self.stage_q.filter(|&q| q < n) {
            v["q"] = json!(qi);
            v["question"] = self.quiz_question(qi);
            v["answered"] = json!(self.answered_count(qi));
            if self.phase == QuizPhase::Question {
                v["deadline"] = json!(self.q_deadline);
                if let Some(now) = now { v["remainMs"] = json!((self.q_deadline - now).max(0)); }
            } else {
                let s = self.summary(qi, 0);
                v["counts"] = s["counts"].clone();
                v["correct"] = json!(self.form.questions[qi].correct);
            }
        }
        if matches!(self.phase, QuizPhase::Board | QuizPhase::Final) { v["board"] = self.board_json(board_top) }
        v
    }

    /// Thẻ trên màn chiếu (None = không hiện gì).
    pub fn stage_view(&self) -> Option<Value> {
        if let Some(w) = &self.winner {
            return Some(json!({ "type": "draw", "title": self.form.display_title(), "name": self.name_of(w), "count": self.drawn.len(), "pool": self.players.len() }));
        }
        match self.form.kind {
            FormKind::Survey => self.survey_stage(),
            FormKind::Quiz => Some(self.quiz_view(None, BOARD_TOP)),
            FormKind::Collect => self.stage_q.map(|_| json!({ "type": "collect", "title": self.form.display_title(), "total": self.responders, "open": self.open })),
        }
    }

    /// Bản cho khán giả: không có câu trả lời thô, không lộ đáp án đố vui trước khi lộ.
    pub fn audience_view(&self) -> Value {
        let mut v = json!({
            "runId": self.run_id,
            "id": self.form.id,
            "kind": self.form.kind,
            "title": self.form.display_title(),
            "open": self.open,
            "responders": self.responders,
            "winner": self.winner.as_ref().map(|w| self.name_of(w)),
        });
        match self.form.kind {
            FormKind::Survey => {
                v["stageQ"] = json!(self.stage_q);
                v["questions"] = json!(self.form.questions);
                v["result"] = json!(self.survey_stage());
            }
            FormKind::Quiz => { v["quiz"] = self.quiz_view(Some(now_ms()), 10); }
            FormKind::Collect => {
                v["consent"] = json!(self.form.consent);
                v["questions"] = json!(self.form.questions.iter().map(|q| json!({ "id": q.id, "type": q.kind, "text": q.text, "options": q.options, "maxPick": q.max_pick, "required": q.required })).collect::<Vec<_>>());
            }
        }
        v
    }
}

/// Hỏi đáp + biểu mẫu. App và máy chủ dùng chung qua [`SharedAudience`]:
/// máy chủ thêm câu hỏi / câu trả lời (kiểm tra ngay để trả lời điện thoại), app xử lý lệnh của diễn giả.
#[derive(Debug, Default)]
pub struct AudienceState {
    pub qa_list: Vec<Question>,
    pub run: Option<FormRun>,
    /// Các lần chạy đã kết thúc, chờ app lưu ([`AudienceState::drain_finished`]).
    finished: Vec<FormRun>,
    /// Id biểu mẫu đã mở trong phiên này (để tự mở theo slide chỉ một lần).
    pub opened_ids: HashSet<String>,
}

pub type SharedAudience = Arc<Mutex<AudienceState>>;

pub(crate) fn rand_hex(bytes: usize) -> String {
    use rand::RngCore;
    let mut b = vec![0u8; bytes];
    rand::thread_rng().fill_bytes(&mut b);
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

impl AudienceState {
    pub fn shared() -> SharedAudience { Arc::new(Mutex::new(Self::default())) }

    /// Câu hỏi mới lên đầu; giữ tối đa [`QA_MAX`] câu.
    pub fn submit_question(&mut self, author: &str, text: &str) -> Question {
        self.submit_question_at(author, text, None)
    }

    /// Như [`submit_question`] nhưng kèm `slide` (1-indexed) khán giả đang xem lúc đặt câu hỏi (chỉ lưu hậu trường).
    pub fn submit_question_at(&mut self, author: &str, text: &str, slide: Option<usize>) -> Question {
        let q = Question {
            id: rand_hex(4), author: author.into(), text: text.into(),
            at: now_ms(), answered: false, spotlight: false, slide: slide.filter(|&n| n >= 1),
        };
        self.qa_list.insert(0, q.clone());
        self.qa_list.truncate(QA_MAX);
        q
    }

    /// Đảo "đã trả lời"; đã trả lời thì thôi chiếu.
    pub fn qa_answer(&mut self, id: &str) -> bool {
        match self.qa_list.iter_mut().find(|q| q.id == id) {
            Some(q) => {
                q.answered = !q.answered;
                if q.answered { q.spotlight = false; }
                true
            }
            None => false,
        }
    }

    /// Chiếu / thôi chiếu một câu (chỉ một câu được chiếu một lúc).
    pub fn qa_spotlight(&mut self, id: &str) {
        let on = self.qa_list.iter().find(|q| q.id == id).map(|q| !q.spotlight).unwrap_or(false);
        for q in &mut self.qa_list { q.spotlight = q.id == id && on; }
    }

    /// Đánh dấu nhiều câu hỏi là đã trả lời (nhóm Co-pilot) và tắt spotlight của các câu đó.
    pub fn qa_answer_batch(&mut self, ids: &[String]) {
        if ids.is_empty() { return; }
        for q in &mut self.qa_list {
            if ids.iter().any(|id| id == &q.id) {
                q.answered = true;
                q.spotlight = false;
            }
        }
    }

    pub fn qa_delete(&mut self, id: &str) { self.qa_list.retain(|q| q.id != id); }

    /// Mở biểu mẫu (biểu mẫu đang chạy được kết thúc và chờ lưu). Biểu mẫu sai thì không làm gì, trả lỗi.
    pub fn form_open(&mut self, form: &Form) -> Result<(), String> {
        if let Some(p) = form.problem() { return Err(p) }
        self.form_clear();
        self.opened_ids.insert(form.id.clone());
        self.run = Some(FormRun::new(form));
        Ok(())
    }

    /// Ghi câu trả lời của khán giả vào biểu mẫu đang chạy (`run_id` phải khớp).
    pub fn form_answer(&mut self, run_id: &str, qid: &str, value: &Value, voter: &str) -> Result<(), String> {
        let Some(r) = self.run.as_mut().filter(|r| r.run_id == run_id) else { return Err("Biểu mẫu này đã kết thúc.".into()) };
        r.answer(qid, value, voter)
    }

    pub fn form_join(&mut self, run_id: &str, name: &str, voter: &str) -> Result<String, String> {
        let Some(r) = self.run.as_mut().filter(|r| r.run_id == run_id) else { return Err("Trò chơi này đã kết thúc.".into()) };
        r.join(voter, name)
    }
    pub fn form_submit(&mut self, run_id: &str, answers: &Value, consent: bool, voter: &str) -> Result<(), String> {
        let Some(r) = self.run.as_mut().filter(|r| r.run_id == run_id) else { return Err("Biểu mẫu này đã kết thúc.".into()) };
        r.submit(answers, consent, voter)
    }
    pub fn form_me(&self, run_id: &str, voter: &str) -> Value {
        self.run.as_ref().filter(|r| r.run_id == run_id).map(|r| r.me(voter)).unwrap_or(Value::Null)
    }
    /// Gọi định kỳ (app): đố vui hết giờ thì lộ đáp án. Trả true nếu cần phát lại trạng thái.
    pub fn tick(&mut self, now: i64) -> bool { self.run.as_mut().map(|r| r.quiz_tick(now)).unwrap_or(false) }

    pub fn form_close(&mut self) { if let Some(r) = &mut self.run { r.open = false; r.ended_at = now_ms(); } }
    pub fn form_reopen(&mut self) { if let Some(r) = &mut self.run { r.open = true; } }
    /// Kết thúc biểu mẫu đang chạy và đưa vào hàng chờ lưu.
    pub fn form_clear(&mut self) {
        if let Some(mut r) = self.run.take() {
            if r.ended_at == 0 { r.ended_at = now_ms(); }
            r.open = false;
            self.finished.push(r);
        }
    }
    pub fn form_stage(&mut self, q: Option<usize>) {
        if let Some(r) = self.run.as_mut().filter(|r| r.form.kind != FormKind::Quiz) { r.stage_q = q.filter(|&i| i < r.form.questions.len()); }
    }
    fn form_stage_step(&mut self, d: isize) {
        if let Some(r) = self.run.as_mut().filter(|r| r.form.kind != FormKind::Quiz) {
            let n = r.form.questions.len() as isize;
            if n == 0 { return }
            let cur = r.stage_q.map(|i| i as isize).unwrap_or(if d > 0 { -1 } else { n });
            r.stage_q = Some((cur + d).clamp(0, n - 1) as usize);
        }
    }

    /// Lấy các lần chạy đã kết thúc để lưu.
    pub fn drain_finished(&mut self) -> Vec<FormRun> { std::mem::take(&mut self.finished) }

    /// Xử lý các lệnh qa*/form* (của app hoặc điện thoại diễn giả). Trả true nếu là lệnh của phần này
    /// (app nên phát lại trạng thái sau đó).
    pub fn apply_cmd(&mut self, name: &str, arg: &Value) -> bool {
        let id = arg.as_str().unwrap_or("");
        match name {
            "qaAnswer" => { self.qa_answer(id); }
            "qaAnswerBatch" => {
                if let Some(arr) = arg.as_array() {
                    let ids: Vec<String> = arr.iter().filter_map(Value::as_str).map(str::to_string).collect();
                    self.qa_answer_batch(&ids);
                }
            }
            "qaSpotlight" => self.qa_spotlight(id),
            "qaDelete" => self.qa_delete(id),
            "formOpen" => {
                if let Some(f) = arg.get("form").and_then(|f| serde_json::from_value::<Form>(f.clone()).ok()) {
                    let _ = self.form_open(&f);
                }
            }
            "formClose" => self.form_close(),
            "formReopen" => self.form_reopen(),
            "formClear" => self.form_clear(),
            "formStage" => self.form_stage(arg.get("q").and_then(Value::as_u64).map(|x| x as usize)),
            "formStageNext" => self.form_stage_step(1),
            "formStagePrev" => self.form_stage_step(-1),
            "quizNext" => if let Some(r) = &mut self.run { r.quiz_next() },
            "quizReveal" => if let Some(r) = &mut self.run { r.quiz_reveal() },
            "quizGoto" => if let (Some(r), Some(q)) = (&mut self.run, arg.get("q").and_then(Value::as_u64)) { if r.form.kind == FormKind::Quiz { r.quiz_start(q as usize) } },
            "formDraw" => if let Some(r) = &mut self.run { r.draw(); },
            "formDrawHide" => if let Some(r) = &mut self.run { r.winner = None },
            "formDrawReset" => if let Some(r) = &mut self.run { r.drawn.clear(); r.winner = None },
            "formHide" => {
                let (q, rid) = (arg.get("q").and_then(Value::as_u64).unwrap_or(u64::MAX) as usize, arg.get("id").and_then(Value::as_str).unwrap_or(""));
                if let Some(r) = &mut self.run { r.toggle_hidden(q, rid); }
            }
            _ => return false,
        }
        true
    }

    /// Chép hỏi đáp + biểu mẫu vào snapshot.
    pub fn fill(&self, s: &mut Snapshot) {
        s.qa_list = self.qa_list.clone();
        s.form = self.run.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use deck::forms::FormQuestion;

    fn form() -> Form {
        let q = |kind: QType, text: &str, opts: &[&str]| FormQuestion { id: text.into(), kind, text: text.into(), options: opts.iter().map(|s| s.to_string()).collect(), ..FormQuestion::new(kind) };
        Form { id: "f1".into(), title: "KS".into(), questions: vec![
            q(QType::Single, "s", &["a", "b", "c"]),
            FormQuestion { max_pick: 2, ..q(QType::Multi, "m", &["a", "b", "c"]) },
            FormQuestion { max_words: 2, ..q(QType::Wordcloud, "w", &[]) },
            q(QType::Text, "t", &[]),
            q(QType::Scale, "r", &[]),
        ], ..Default::default() }
    }

    #[test]
    fn tra_loi_tung_loai() {
        let mut a = AudienceState::default();
        a.form_open(&form()).unwrap();
        let rid = a.run.as_ref().unwrap().run_id.clone();
        assert!(a.form_answer(&rid, "s", &json!(1), "u1").is_ok());
        assert!(a.form_answer(&rid, "s", &json!(0), "u1").unwrap_err().contains("rồi"));
        assert!(a.form_answer(&rid, "s", &json!(3), "u2").is_err());
        assert!(a.form_answer(&rid, "m", &json!([0, 1, 2]), "u1").unwrap_err().contains("tối đa 2"));
        assert!(a.form_answer(&rid, "m", &json!([2, 0, 2]), "u1").is_ok());
        assert!(a.form_answer(&rid, "w", &json!(["Vui ", "vui"]), "u1").is_ok());
        assert!(a.form_answer(&rid, "w", &json!(["VUI", "mệt"]), "u2").is_ok());
        assert!(a.form_answer(&rid, "w", &json!(["a", "b", "c"]), "u3").is_err());
        assert!(a.form_answer(&rid, "t", &json!("  "), "u1").is_err());
        assert!(a.form_answer(&rid, "t", &json!(" hay "), "u1").is_ok());
        assert!(a.form_answer(&rid, "r", &json!(6), "u1").is_err());
        assert!(a.form_answer(&rid, "r", &json!(4), "u1").is_ok());
        assert!(a.form_answer(&rid, "r", &json!(5), "u2").is_ok());
        assert!(a.form_answer("khac", "r", &json!(5), "u3").is_err());
        let r = a.run.as_ref().unwrap();
        assert_eq!(r.responders, 2);
        assert_eq!(r.summary(0, 10)["counts"], json!([0, 1, 0]));
        assert_eq!(r.summary(1, 10)["counts"], json!([1, 0, 1]));
        assert_eq!(r.summary(2, 10)["words"], json!([{ "text": "Vui", "count": 2 }, { "text": "mệt", "count": 1 }]));
        assert_eq!(r.summary(3, 10)["items"][0]["text"], "hay");
        assert_eq!(r.summary(4, 10)["avg"], json!(4.5));
        assert_eq!(r.summary(4, 10)["counts"], json!([0, 0, 0, 1, 1]));
    }

    #[test]
    fn an_cau_tra_loi_va_chieu() {
        let mut a = AudienceState::default();
        a.form_open(&form()).unwrap();
        let rid = a.run.as_ref().unwrap().run_id.clone();
        a.form_answer(&rid, "t", &json!("bậy"), "u1").unwrap();
        let resp = a.run.as_ref().unwrap().responses[3][0].id.clone();
        assert!(a.apply_cmd("formHide", &json!({ "q": 3, "id": resp })));
        assert_eq!(a.run.as_ref().unwrap().summary(3, 10)["items"], json!([]));
        assert_eq!(a.run.as_ref().unwrap().stage_q, Some(0));
        a.apply_cmd("formStageNext", &json!(null));
        a.apply_cmd("formStageNext", &json!(null));
        a.apply_cmd("formStageNext", &json!(null));
        let v = a.run.as_ref().unwrap().audience_view();
        assert_eq!(v["stageQ"], 3);
        assert_eq!(v["result"]["items"], json!([]));
        assert!(!v.to_string().contains("bậy"));
        a.apply_cmd("formStage", &json!({ "q": null }));
        assert!(a.run.as_ref().unwrap().audience_view()["result"].is_null());
        a.apply_cmd("formStagePrev", &json!(null));
        assert_eq!(a.run.as_ref().unwrap().stage_q, Some(4));
    }

    #[test]
    fn dong_mo_va_hang_cho_luu() {
        let mut a = AudienceState::default();
        let bad = Form { questions: vec![FormQuestion::new(QType::Single)], ..form() };
        assert!(a.form_open(&bad).is_err());
        a.form_open(&form()).unwrap();
        let rid = a.run.as_ref().unwrap().run_id.clone();
        a.apply_cmd("formClose", &json!(null));
        assert!(a.form_answer(&rid, "s", &json!(0), "u").unwrap_err().contains("đóng"));
        a.apply_cmd("formReopen", &json!(null));
        assert!(a.form_answer(&rid, "s", &json!(0), "u").is_ok());
        a.form_open(&form()).unwrap();
        let done = a.drain_finished();
        assert_eq!(done.len(), 1);
        assert_eq!(done[0].run_id, rid);
        assert!(!done[0].open && done[0].ended_at > 0);
        a.apply_cmd("formClear", &json!(null));
        assert!(a.run.is_none());
        assert_eq!(a.drain_finished().len(), 1);
        assert!(a.opened_ids.contains("f1"));
    }

    fn quiz() -> Form {
        let mut a = FormQuestion::new_quiz();
        a.id = "a".into(); a.text = "2+2?".into(); a.options = vec!["3".into(), "4".into(), "5".into(), "".into()]; a.correct = vec![1];
        let b = FormQuestion { id: "b".into(), text: "Số chẵn?".into(), options: vec!["1".into(), "2".into(), "4".into()], correct: vec![1, 2], seconds: 30, ..FormQuestion::new(QType::Multi) };
        Form { id: "qz".into(), title: "Đố".into(), kind: FormKind::Quiz, questions: vec![a, b], ..Default::default() }
    }

    #[test]
    fn do_vui_nhip_va_cham_diem() {
        let mut a = AudienceState::default();
        a.form_open(&quiz()).unwrap();
        let rid = a.run.as_ref().unwrap().run_id.clone();
        assert_eq!(a.run.as_ref().unwrap().stage_q, None);
        assert!(a.form_answer(&rid, "a", &json!(1), "u1").unwrap_err().contains("biệt danh"));
        assert_eq!(a.form_join(&rid, "  Mèo   con ", "u1").unwrap(), "Mèo con");
        assert!(a.form_join(&rid, "mèo CON", "u2").unwrap_err().contains("đã có"));
        a.form_join(&rid, "Cún", "u2").unwrap();
        a.form_join(&rid, "Gà", "u3").unwrap();
        assert!(a.form_answer(&rid, "a", &json!(1), "u1").unwrap_err().contains("hết giờ"), "chưa bắt đầu");
        // phòng chờ: điện thoại không thấy câu hỏi
        let v = a.run.as_ref().unwrap().audience_view();
        assert_eq!(v["quiz"]["phase"], "lobby");
        assert!(v["quiz"]["question"].is_null());
        assert!(v.get("questions").is_none());
        a.apply_cmd("quizNext", &json!(null));
        let v = a.run.as_ref().unwrap().audience_view();
        assert_eq!(v["quiz"]["phase"], "question");
        assert_eq!(v["quiz"]["question"]["options"], json!(["3", "4", "5"]));
        assert!(v["quiz"].get("correct").is_none() && !v.to_string().contains("\"correct\""), "không lộ đáp án: {v}");
        assert!(v["quiz"]["remainMs"].as_i64().unwrap() > 19_000);
        a.form_answer(&rid, "a", &json!(1), "u1").unwrap();
        a.form_answer(&rid, "a", &json!(0), "u2").unwrap();
        assert!(a.form_answer(&rid, "b", &json!([1, 2]), "u1").unwrap_err().contains("hết giờ"), "câu chưa tới");
        let p1 = a.run.as_ref().unwrap().responses[0][0].points.unwrap();
        assert!(p1 > 950 && p1 <= 1000, "{p1}");
        assert_eq!(a.run.as_ref().unwrap().responses[0][1].points, Some(0));
        assert!(!a.tick(now_ms()), "còn giờ, còn người chưa trả lời");
        a.form_answer(&rid, "a", &json!(1), "u3").unwrap();
        assert!(a.tick(now_ms()), "mọi người đã trả lời → lộ đáp án");
        let r = a.run.as_ref().unwrap();
        assert_eq!(r.phase, QuizPhase::Reveal);
        assert_eq!(r.audience_view()["quiz"]["correct"], json!([1]));
        assert_eq!(r.audience_view()["quiz"]["counts"], json!([1, 2, 0]));
        assert_eq!(r.me("u2")["last"]["correct"], json!(false));
        assert_eq!(r.me("u2")["rank"], json!(3), "sai thì cuối bảng");
        a.apply_cmd("quizNext", &json!(null));
        assert_eq!(a.run.as_ref().unwrap().phase, QuizPhase::Board);
        assert_eq!(a.run.as_ref().unwrap().stage_view().unwrap()["board"][2]["name"], "Cún");
        a.apply_cmd("quizNext", &json!(null));
        let r = a.run.as_ref().unwrap();
        assert_eq!((r.phase, r.stage_q), (QuizPhase::Question, Some(1)));
        assert!(a.form_answer(&rid, "b", &json!([1]), "u2").is_ok());
        assert!(a.form_answer(&rid, "b", &json!([2, 1]), "u3").is_ok());
        let r = a.run.as_ref().unwrap();
        assert_eq!(r.responses[1][0].points, Some(0), "chọn thiếu là sai");
        assert!(r.responses[1][1].points.unwrap() > 0);
        // hết giờ
        let dl = r.q_deadline;
        assert!(a.tick(dl + 1));
        a.apply_cmd("quizNext", &json!(null));
        assert_eq!(a.run.as_ref().unwrap().phase, QuizPhase::Final);
        let b = a.run.as_ref().unwrap().leaderboard();
        assert_eq!(b[0].name, "Gà");
        assert_eq!(b[0].correct, 2);
        assert_eq!(b.len(), 3);
    }

    #[test]
    fn tra_loi_tre_bi_tu_choi() {
        let mut a = AudienceState::default();
        a.form_open(&quiz()).unwrap();
        let rid = a.run.as_ref().unwrap().run_id.clone();
        a.form_join(&rid, "A", "u1").unwrap();
        a.apply_cmd("quizNext", &json!(null));
        a.run.as_mut().unwrap().q_deadline = now_ms() - QUIZ_GRACE_MS - 10;
        assert!(a.form_answer(&rid, "a", &json!(1), "u1").unwrap_err().contains("hết giờ"));
    }

    fn collect() -> Form {
        let mut f = Form::new_kind(FormKind::Collect, "Đăng ký");
        f.questions.push(FormQuestion { id: "c".into(), text: "Công ty".into(), ..FormQuestion::new(QType::Text) });
        f.questions[2].required = false;
        f
    }

    #[test]
    fn thu_thap_gui_mot_lan() {
        let f = collect();
        let ids: Vec<String> = f.questions.iter().map(|q| q.id.clone()).collect();
        let mut a = AudienceState::default();
        a.form_open(&f).unwrap();
        let rid = a.run.as_ref().unwrap().run_id.clone();
        let ans = |n: &str, e: &str, p: &str| json!({ ids[0].clone(): n, ids[1].clone(): e, ids[2].clone(): p });
        assert!(a.form_submit(&rid, &ans("Lan", "lan@x.vn", ""), false, "u1").unwrap_err().contains("đồng ý"));
        assert!(a.form_submit(&rid, &ans("", "lan@x.vn", ""), true, "u1").unwrap_err().contains("Họ và tên"));
        assert!(a.form_submit(&rid, &ans("Lan", "lan@x", ""), true, "u1").unwrap_err().contains("Email"));
        assert!(a.form_submit(&rid, &ans("Lan", "lan@x.vn", "12ab"), true, "u1").unwrap_err().contains("điện thoại"));
        a.form_submit(&rid, &ans("Nguyễn  Lan", "Lan@X.vn", "0912 345 678"), true, "u1").unwrap();
        assert!(a.form_submit(&rid, &ans("Lan", "lan@x.vn", ""), true, "u1").unwrap_err().contains("rồi"));
        assert!(a.form_answer(&rid, &ids[0], &json!("x"), "u2").is_err(), "không gửi từng câu");
        let r = a.run.as_ref().unwrap();
        assert_eq!(r.responders, 1);
        assert_eq!(r.responses[0][0].value, json!("Nguyễn Lan"));
        assert_eq!(r.responses[1][0].value, json!("lan@x.vn"));
        assert_eq!(r.responses[2][0].value, json!("0912345678"));
        assert!(r.responses[3].is_empty());
        assert_eq!(r.name_of("u1"), "Nguyễn Lan");
        // khán giả và màn chiếu không thấy thông tin cá nhân
        assert!(!r.audience_view().to_string().contains("lan@x.vn"));
        assert!(!r.stage_view().unwrap().to_string().contains("Lan"));
        assert_eq!(r.stage_view().unwrap()["total"], 1);
    }

    #[test]
    fn quay_so_va_xoa_nguoi() {
        let f = collect();
        let ids: Vec<String> = f.questions.iter().map(|q| q.id.clone()).collect();
        let mut a = AudienceState::default();
        a.form_open(&f).unwrap();
        let rid = a.run.as_ref().unwrap().run_id.clone();
        for (i, n) in ["An", "Bình", "Chi"].iter().enumerate() {
            a.form_submit(&rid, &json!({ ids[0].clone(): n, ids[1].clone(): format!("{i}@x.vn") }), true, &format!("u{i}")).unwrap();
        }
        let mut seen = HashSet::new();
        for _ in 0..3 {
            a.apply_cmd("formDraw", &json!(null));
            let r = a.run.as_ref().unwrap();
            let w = r.winner.clone().unwrap();
            assert!(seen.insert(w.clone()), "không trúng hai lần");
            assert_eq!(r.stage_view().unwrap()["type"], "draw");
            assert_eq!(r.me(&w)["winner"], true);
        }
        assert!(a.run.as_mut().unwrap().draw().is_none(), "hết người");
        a.apply_cmd("formDrawHide", &json!(null));
        assert_eq!(a.run.as_ref().unwrap().stage_view().unwrap()["type"], "collect");
        let r = a.run.as_mut().unwrap();
        assert!(r.remove_voter("u1"));
        assert_eq!(r.responders, 2);
        assert!(!serde_json::to_string(r).unwrap().contains("Bình"));
        assert!(!r.remove_voter("u1"));
    }
}
