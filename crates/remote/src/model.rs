//! Trạng thái trình chiếu gửi cho điện thoại (giống `snapshot()` trong main.js) và phần tương tác
//! của khán giả (hỏi đáp, biểu mẫu) — phần này dùng chung giữa app và máy chủ.

use serde::{Deserialize, Serialize};
use deck::forms::{Form, QType, MAX_TEXT_LEN, MAX_WORD_LEN};
use serde_json::{json, Value};
use std::collections::HashSet;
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
}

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
    #[serde(skip)]
    who: HashSet<String>,
    #[serde(skip)]
    answered: HashSet<(String, usize)>,
}

/// Số người tối đa hiện ở danh sách trả lời tự do / đám mây cho khán giả.
pub const AUDIENCE_TEXTS: usize = 30;
pub const AUDIENCE_WORDS: usize = 40;

/// Chuẩn hoá một từ của đám mây: bỏ khoảng trắng thừa, khoá so sánh không phân biệt hoa thường.
pub fn word_key(w: &str) -> String { w.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase() }

impl FormRun {
    pub fn new(form: &Form) -> Self {
        let form = form.cleaned();
        let n = form.questions.len();
        Self { run_id: rand_hex(4), form, open: true, stage_q: Some(0).filter(|_| n > 0), started_at: now_ms(), ended_at: 0,
            responses: vec![Vec::new(); n], responders: 0, who: HashSet::new(), answered: HashSet::new() }
    }

    pub fn question_index(&self, qid: &str) -> Option<usize> { self.form.questions.iter().position(|q| q.id == qid) }

    /// Kiểm tra và ghi câu trả lời. Lỗi trả chuỗi tiếng Việt cho điện thoại.
    pub fn answer(&mut self, qid: &str, value: &Value, voter: &str) -> Result<(), String> {
        if !self.open { return Err("Biểu mẫu đã đóng nhận trả lời.".into()) }
        let qi = self.question_index(qid).ok_or("Câu hỏi không tồn tại.")?;
        if self.answered.contains(&(voter.to_string(), qi)) { return Err("Bạn đã trả lời câu này rồi.".into()) }
        let q = &self.form.questions[qi];
        let bad = || "Câu trả lời không hợp lệ.".to_string();
        let idx = |v: &Value| v.as_f64().filter(|f| f.fract() == 0.0 && *f >= 0.0).map(|f| f as usize);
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
        }
        let at = now_ms();
        for v in out {
            self.responses[qi].push(Response { id: rand_hex(4), voter: voter.into(), at, value: v, hidden: false });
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
            QType::Text => {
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

    /// Kết quả câu đang chiếu (cho màn chiếu và điện thoại khán giả).
    pub fn stage_view(&self) -> Option<Value> {
        let qi = self.stage_q?;
        let mut v = self.summary(qi, if self.form.questions.get(qi)?.kind == QType::Text { AUDIENCE_TEXTS } else { AUDIENCE_WORDS });
        v["count"] = json!(self.form.questions.len());
        v["open"] = json!(self.open);
        v["responders"] = json!(self.responders);
        Some(v)
    }

    /// Bản cho khán giả: câu hỏi + kết quả câu đang chiếu; không có câu trả lời thô.
    pub fn audience_view(&self) -> Value {
        json!({
            "runId": self.run_id,
            "id": self.form.id,
            "title": self.form.display_title(),
            "open": self.open,
            "stageQ": self.stage_q,
            "responders": self.responders,
            "questions": self.form.questions,
            "result": self.stage_view(),
        })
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
        let q = Question { id: rand_hex(4), author: author.into(), text: text.into(), at: now_ms(), answered: false, spotlight: false };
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
        if let Some(r) = &mut self.run { r.stage_q = q.filter(|&i| i < r.form.questions.len()); }
    }
    fn form_stage_step(&mut self, d: isize) {
        if let Some(r) = &mut self.run {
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
}
