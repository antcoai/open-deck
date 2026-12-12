//! Biểu mẫu tương tác soạn sẵn trong gói slide (`deck.json` → `engage.forms`).
//!
//! Gói kiểu "Chợ số" (chỉ có assets/config.js) lưu vào `forms.json` cạnh đó, cùng cấu trúc `{"forms": [...]}`.
//! Định dạng cũ `engage.polls` (bình chọn 1 câu) vẫn đọc được và được chuyển sang `forms` khi ghi.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

pub const MAX_FORMS: usize = 50;
pub const MAX_QUESTIONS: usize = 20;
pub const MIN_OPTIONS: usize = 2;
pub const MAX_OPTIONS: usize = 8;
pub const MAX_QUESTION_LEN: usize = 200;
pub const MAX_OPTION_LEN: usize = 80;
pub const MAX_TEXT_LEN: usize = 300;
pub const MAX_WORD_LEN: usize = 25;
pub const MAX_WORDS: u32 = 3;
pub const MAX_TITLE_LEN: usize = 80;
/// Đố vui: giây mỗi câu.
pub const QUIZ_SECONDS: [u32; 5] = [10, 20, 30, 60, 90];
pub const QUIZ_DEFAULT_SECONDS: u32 = 20;
/// Điểm tối đa một câu đố.
pub const QUIZ_POINTS: u32 = 1000;
pub const MAX_CONSENT_LEN: usize = 400;
/// Trường ngắn (họ tên, email, SĐT).
pub const MAX_FIELD_LEN: usize = 120;

/// Loại biểu mẫu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FormKind {
    /// Khảo sát / bình chọn (đợt 1), kết quả có thể lên màn chiếu.
    #[default]
    Survey,
    /// Mini game đố vui: đáp án đúng, đếm giờ, điểm, bảng xếp hạng.
    Quiz,
    /// Thu thập thông tin (họ tên, email, SĐT…): gửi một lần, không lên màn chiếu.
    Collect,
}

impl FormKind {
    pub const ALL: [FormKind; 3] = [FormKind::Survey, FormKind::Quiz, FormKind::Collect];
    pub fn label(self) -> &'static str {
        match self { FormKind::Survey => "Khảo sát", FormKind::Quiz => "Đố vui", FormKind::Collect => "Thu thập thông tin" }
    }
    pub fn icon(self) -> &'static str {
        match self { FormKind::Survey => "📊", FormKind::Quiz => "🏆", FormKind::Collect => "📇" }
    }
    /// Loại câu dùng được trong loại biểu mẫu này.
    pub fn qtypes(self) -> &'static [QType] {
        match self {
            FormKind::Survey => &[QType::Single, QType::Multi, QType::Wordcloud, QType::Text, QType::Scale],
            FormKind::Quiz => &[QType::Single, QType::Multi],
            FormKind::Collect => &[QType::Name, QType::Email, QType::Phone, QType::Text, QType::Single, QType::Multi],
        }
    }
    pub fn is_survey(&self) -> bool { *self == FormKind::Survey }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QType {
    #[default]
    Single,
    Multi,
    Wordcloud,
    Text,
    Scale,
    /// Thu thập: họ tên.
    Name,
    /// Thu thập: email.
    Email,
    /// Thu thập: số điện thoại.
    Phone,
}

impl QType {
    pub const ALL: [QType; 8] = [QType::Single, QType::Multi, QType::Wordcloud, QType::Text, QType::Scale, QType::Name, QType::Email, QType::Phone];
    pub fn label(self) -> &'static str {
        match self {
            QType::Single => "Chọn một",
            QType::Multi => "Chọn nhiều",
            QType::Wordcloud => "Đám mây từ",
            QType::Text => "Trả lời tự do",
            QType::Scale => "Thang điểm",
            QType::Name => "Họ tên",
            QType::Email => "Email",
            QType::Phone => "Số điện thoại",
        }
    }
    pub fn label_en(self) -> &'static str {
        match self {
            QType::Single => "Single choice",
            QType::Multi => "Multiple choice",
            QType::Wordcloud => "Word cloud",
            QType::Text => "Open text",
            QType::Scale => "Rating scale",
            QType::Name => "Full name",
            QType::Email => "Email",
            QType::Phone => "Phone number",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            QType::Single => "◉",
            QType::Multi => "☑",
            QType::Wordcloud => "☁",
            QType::Text => "✎",
            QType::Scale => "★",
            QType::Name => "👤",
            QType::Email => "✉",
            QType::Phone => "☎",
        }
    }
    pub fn has_options(self) -> bool { matches!(self, QType::Single | QType::Multi) }
    /// Trường thông tin liên hệ (họ tên, email, SĐT).
    pub fn is_contact(self) -> bool { matches!(self, QType::Name | QType::Email | QType::Phone) }
    /// Câu hỏi mặc định khi thêm trường liên hệ.
    pub fn default_text(self) -> &'static str {
        match self { QType::Name => "Họ và tên", QType::Email => "Email", QType::Phone => "Số điện thoại", _ => "" }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FormQuestion {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: QType,
    pub text: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
    /// `multi`: số lựa chọn tối đa (0 = không giới hạn = số lựa chọn).
    #[serde(skip_serializing_if = "is_zero")]
    pub max_pick: u32,
    /// `wordcloud`: số từ mỗi người (1..=3; 0 = 1).
    #[serde(skip_serializing_if = "is_zero")]
    pub max_words: u32,
    /// `scale`: 0 hoặc 1.
    pub min: u32,
    /// `scale`: 5 hoặc 10.
    pub max: u32,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub min_label: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub max_label: String,
    /// Đố vui: chỉ số các lựa chọn đúng.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub correct: Vec<u32>,
    /// Đố vui: số giây trả lời (0 = mặc định).
    #[serde(skip_serializing_if = "is_zero")]
    pub seconds: u32,
    /// Thu thập: bắt buộc trả lời.
    #[serde(skip_serializing_if = "is_false")]
    pub required: bool,
}

fn is_false(v: &bool) -> bool { !*v }

fn is_zero(v: &u32) -> bool { *v == 0 }

impl Default for FormQuestion {
    fn default() -> Self {
        Self { id: String::new(), kind: QType::Single, text: String::new(), options: vec![], max_pick: 0, max_words: 0, min: 1, max: 5, min_label: String::new(), max_label: String::new(), correct: vec![], seconds: 0, required: false }
    }
}

impl FormQuestion {
    pub fn new(kind: QType) -> Self {
        let mut q = Self { id: new_id(3), kind, ..Default::default() };
        if kind.has_options() { q.options = vec![String::new(), String::new()]; }
        if kind == QType::Wordcloud { q.max_words = 1; }
        if kind.is_contact() { q.text = kind.default_text().into(); q.required = true; }
        q
    }
    /// Câu đố mới (chọn một, 4 lựa chọn, lựa chọn đầu đúng).
    pub fn new_quiz() -> Self {
        let mut q = Self::new(QType::Single);
        q.options = vec![String::new(); 4];
        q.correct = vec![0];
        q.seconds = QUIZ_DEFAULT_SECONDS;
        q
    }
    /// Số giây của câu đố (5..=120, mặc định 20).
    pub fn quiz_seconds(&self) -> u32 { if self.seconds == 0 { QUIZ_DEFAULT_SECONDS } else { self.seconds.clamp(5, 120) } }
    /// Lựa chọn `i` có đúng không (đố vui).
    pub fn is_correct(&self, i: usize) -> bool { self.correct.contains(&(i as u32)) }
    /// Số lựa chọn tối đa thực tế của câu `multi`.
    pub fn pick_limit(&self) -> usize {
        let n = self.options.len();
        if self.max_pick == 0 { n } else { (self.max_pick as usize).min(n).max(1) }
    }
    pub fn word_limit(&self) -> usize { self.max_words.clamp(1, MAX_WORDS) as usize }
    /// (min, max) của thang điểm, đã chuẩn hoá.
    pub fn scale_range(&self) -> (u32, u32) { (if self.min == 0 { 0 } else { 1 }, if self.max == 10 { 10 } else { 5 }) }

    /// Lỗi đầu tiên (tiếng Việt) hoặc None nếu câu dùng được.
    pub fn problem(&self) -> Option<String> {
        let t = self.text.trim();
        if t.is_empty() { return Some("Câu hỏi đang trống.".into()) }
        if t.chars().count() > MAX_QUESTION_LEN { return Some(format!("Câu hỏi dài quá {MAX_QUESTION_LEN} ký tự.")) }
        if self.kind.has_options() {
            let filled = self.options.iter().filter(|o| !o.trim().is_empty()).count();
            if filled < MIN_OPTIONS { return Some(format!("Cần ít nhất {MIN_OPTIONS} lựa chọn.")) }
            if self.options.len() > MAX_OPTIONS { return Some(format!("Tối đa {MAX_OPTIONS} lựa chọn.")) }
            if self.options.iter().any(|o| o.trim().chars().count() > MAX_OPTION_LEN) { return Some(format!("Lựa chọn dài quá {MAX_OPTION_LEN} ký tự.")) }
        }
        None
    }

    /// Lỗi theo loại biểu mẫu (gồm [`FormQuestion::problem`]).
    pub fn problem_in(&self, kind: FormKind) -> Option<String> {
        if !kind.qtypes().contains(&self.kind) { return Some(format!("Loại câu “{}” không dùng được trong {}.", self.kind.label(), kind.label().to_lowercase())) }
        if let Some(p) = self.problem() { return Some(p) }
        if kind == FormKind::Quiz {
            let filled: Vec<usize> = self.options.iter().enumerate().filter(|(_, o)| !o.trim().is_empty()).map(|(i, _)| i).collect();
            let ok = self.correct.iter().filter(|&&c| filled.contains(&(c as usize))).count();
            if ok == 0 { return Some("Chưa chọn đáp án đúng.".into()) }
            if self.kind == QType::Single && ok > 1 { return Some("Câu chọn một chỉ có một đáp án đúng.".into()) }
        }
        None
    }

    /// Bản dùng khi chạy: bỏ lựa chọn trống, chuẩn hoá giới hạn.
    pub fn cleaned(&self) -> FormQuestion {
        let mut q = self.clone();
        q.text = q.text.trim().to_string();
        // đáp án đúng theo chỉ số mới sau khi bỏ lựa chọn trống
        let mut correct = Vec::new();
        let mut opts = Vec::new();
        for (i, o) in q.options.iter().enumerate() {
            let o = o.trim();
            if o.is_empty() { continue }
            if q.correct.contains(&(i as u32)) { correct.push(opts.len() as u32) }
            opts.push(o.to_string());
        }
        q.options = opts;
        q.correct = correct;
        if !q.kind.has_options() { q.options.clear(); }
        if q.kind == QType::Multi && q.max_pick as usize >= q.options.len() { q.max_pick = 0; }
        if q.kind != QType::Multi { q.max_pick = 0; }
        q.max_words = if q.kind == QType::Wordcloud { q.word_limit() as u32 } else { 0 };
        let (a, b) = q.scale_range();
        (q.min, q.max) = (a, b);
        if !q.kind.has_options() { q.correct.clear(); }
        q
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Form {
    pub id: String,
    pub title: String,
    /// Slide gắn (1-based); 0 = không gắn.
    #[serde(skip_serializing_if = "is_zero_usize")]
    pub slide: usize,
    pub auto_open: bool,
    /// Loại biểu mẫu (thiếu = khảo sát).
    #[serde(skip_serializing_if = "FormKind::is_survey")]
    pub kind: FormKind,
    /// Thu thập: nội dung ô đồng ý (trống = không cần).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub consent: String,
    pub questions: Vec<FormQuestion>,
}

fn is_zero_usize(v: &usize) -> bool { *v == 0 }

impl Default for Form {
    fn default() -> Self { Self { id: String::new(), title: String::new(), slide: 0, auto_open: false, kind: FormKind::Survey, consent: String::new(), questions: vec![] } }
}

impl Form {
    pub fn new(title: &str) -> Self {
        Self { id: new_id(3), title: title.into(), questions: vec![FormQuestion::new(QType::Single)], ..Default::default() }
    }
    /// Biểu mẫu mới theo loại, có sẵn câu mẫu.
    pub fn new_kind(kind: FormKind, title: &str) -> Self {
        let questions = match kind {
            FormKind::Survey => vec![FormQuestion::new(QType::Single)],
            FormKind::Quiz => vec![FormQuestion::new_quiz()],
            FormKind::Collect => vec![FormQuestion::new(QType::Name), FormQuestion::new(QType::Email), FormQuestion::new(QType::Phone)],
        };
        let consent = if kind == FormKind::Collect { DEFAULT_CONSENT.into() } else { String::new() };
        Self { id: new_id(3), title: title.into(), kind, consent, questions, ..Default::default() }
    }
    /// Tên hiển thị (tên trống thì lấy câu đầu).
    pub fn display_title(&self) -> String {
        let t = self.title.trim();
        if !t.is_empty() { return t.to_string() }
        self.questions.first().map(|q| q.text.trim()).filter(|s| !s.is_empty()).map(str::to_string).unwrap_or_else(|| "Biểu mẫu chưa đặt tên".into())
    }
    /// Lỗi đầu tiên ("Câu 2: …") hoặc None nếu mở được.
    pub fn problem(&self) -> Option<String> {
        if self.questions.is_empty() { return Some("Biểu mẫu chưa có câu hỏi.".into()) }
        if self.questions.len() > MAX_QUESTIONS { return Some(format!("Tối đa {MAX_QUESTIONS} câu.")) }
        if self.consent.chars().count() > MAX_CONSENT_LEN { return Some(format!("Nội dung đồng ý dài quá {MAX_CONSENT_LEN} ký tự.")) }
        self.questions.iter().enumerate().find_map(|(i, q)| q.problem_in(self.kind).map(|p| format!("Câu {}: {p}", i + 1)))
    }
    /// Lần chạy có tên người tham gia (để quay số): đố vui (biệt danh) hoặc thu thập có trường họ tên.
    pub fn has_names(&self) -> bool {
        self.kind == FormKind::Quiz || (self.kind == FormKind::Collect && self.questions.iter().any(|q| q.kind == QType::Name))
    }
    pub fn cleaned(&self) -> Form {
        let mut f = self.clone();
        f.title = f.title.trim().to_string();
        f.consent = f.consent.trim().to_string();
        if f.kind != FormKind::Collect { f.consent.clear(); }
        f.questions = f.questions.iter().map(FormQuestion::cleaned).collect();
        f
    }
    /// Nhân bản với id mới.
    pub fn duplicate(&self) -> Form {
        let mut f = self.clone();
        f.id = new_id(3);
        f.title = format!("{} (bản sao)", self.display_title());
        f.auto_open = false;
        for q in &mut f.questions { q.id = new_id(3); }
        f
    }
}

/// Nội dung ô đồng ý mặc định của biểu mẫu thu thập.
pub const DEFAULT_CONSENT: &str = "Tôi đồng ý cho diễn giả lưu thông tin trên để liên hệ, gửi tài liệu sau buổi chia sẻ.";

/// Kiểm tra email dạng `a@b.c` (không khoảng trắng).
pub fn valid_email(s: &str) -> bool {
    let s = s.trim();
    let Some((a, b)) = s.split_once('@') else { return false };
    !a.is_empty() && !b.contains('@') && !s.chars().any(char::is_whitespace) && b.split('.').count() >= 2 && b.split('.').all(|p| !p.is_empty())
}

/// Chuẩn hoá số điện thoại: 8–15 chữ số, cho phép `+` đầu, dấu cách, `.`, `-`, `()`. Trả bản đã bỏ ký tự phân cách.
pub fn normalize_phone(s: &str) -> Option<String> {
    let s = s.trim();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        match c {
            '0'..='9' => out.push(c),
            '+' if i == 0 => out.push(c),
            ' ' | '.' | '-' | '(' | ')' => {}
            _ => return None,
        }
    }
    let digits = out.chars().filter(char::is_ascii_digit).count();
    (8..=15).contains(&digits).then_some(out)
}

/// Id ngẫu nhiên `bytes*2` ký tự hex (không cần crate rand).
pub fn new_id(bytes: usize) -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    let mut out = String::new();
    while out.len() < bytes * 2 {
        let mut h = RandomState::new().build_hasher();
        h.write_u64(N.fetch_add(1, Ordering::Relaxed));
        h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
        out.push_str(&format!("{:016x}", h.finish()));
    }
    out.truncate(bytes * 2);
    out
}

/// Đảm bảo mọi biểu mẫu/câu có id duy nhất.
fn fix_ids(forms: &mut [Form]) {
    let mut seen = std::collections::HashSet::new();
    for f in forms.iter_mut() {
        if f.id.trim().is_empty() || !seen.insert(f.id.clone()) {
            f.id = new_id(3);
            seen.insert(f.id.clone());
        }
        let mut qs = std::collections::HashSet::new();
        for q in &mut f.questions {
            if q.id.trim().is_empty() || !qs.insert(q.id.clone()) {
                q.id = new_id(3);
                qs.insert(q.id.clone());
            }
        }
    }
}

fn str_of(v: &Value) -> String {
    match v { Value::String(s) => s.clone(), Value::Null => String::new(), o => o.to_string() }
}

/// Chuyển `engage.polls` cũ thành biểu mẫu một câu chọn một.
fn from_legacy(polls: &[Value]) -> Vec<Form> {
    polls.iter().enumerate().map(|(i, p)| Form {
        id: format!("p{i}"),
        title: String::new(),
        slide: p["slide"].as_u64().unwrap_or(0) as usize,
        auto_open: false,
        questions: vec![FormQuestion {
            id: "q1".into(),
            kind: QType::Single,
            text: str_of(&p["question"]),
            options: p["options"].as_array().map(|a| a.iter().map(str_of).collect()).unwrap_or_default(),
            ..Default::default()
        }],
        ..Default::default()
    }).collect()
}

fn parse_forms(v: &Value) -> Vec<Form> {
    v.as_array().map(|a| a.iter().filter_map(|f| serde_json::from_value::<Form>(f.clone()).ok()).take(MAX_FORMS).collect()).unwrap_or_default()
}

fn sidecar(root: &Path) -> PathBuf { root.join("forms.json") }
fn deck_json(root: &Path) -> PathBuf { root.join("deck.json") }

/// Đọc biểu mẫu của gói (thư mục gốc đã giải). Không có thì trả rỗng.
pub fn read_forms(root: &Path) -> Vec<Form> {
    let read = |p: PathBuf| std::fs::read_to_string(p).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok());
    let mut forms = if deck_json(root).is_file() {
        let j = read(deck_json(root)).unwrap_or(Value::Null);
        let e = &j["engage"];
        if e.get("forms").is_some() { parse_forms(&e["forms"]) } else { from_legacy(e["polls"].as_array().map(Vec::as_slice).unwrap_or(&[])) }
    } else {
        read(sidecar(root)).map(|j| parse_forms(&j["forms"])).unwrap_or_default()
    };
    fix_ids(&mut forms);
    forms
}

/// Ghi biểu mẫu, giữ nguyên các khoá khác. `engage.polls` cũ bị bỏ.
pub fn write_forms(root: &Path, forms: &[Form]) -> std::io::Result<()> {
    let forms_v = serde_json::to_value(forms).unwrap_or(Value::Array(vec![]));
    let (path, out) = if deck_json(root).is_file() {
        let src = std::fs::read_to_string(deck_json(root))?;
        let mut j: Value = serde_json::from_str(&src).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("deck.json không đọc được: {e}")))?;
        let Some(obj) = j.as_object_mut() else { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "deck.json không phải object")) };
        let eng = obj.entry("engage").or_insert_with(|| Value::Object(Map::new()));
        if !eng.is_object() { *eng = Value::Object(Map::new()); }
        let e = eng.as_object_mut().unwrap();
        e.remove("polls");
        e.insert("forms".into(), forms_v);
        (deck_json(root), j)
    } else {
        let mut m = Map::new();
        m.insert("forms".into(), forms_v);
        (sidecar(root), Value::Object(m))
    };
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(&out).unwrap() + "\n")?;
    std::fs::rename(&tmp, &path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("od-forms-{name}-{}", new_id(4)));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn chuyen_polls_cu_va_giu_khoa_la() {
        let d = tmp("legacy");
        std::fs::write(d.join("deck.json"), r#"{"title":"T","slides":["a.html"],"x":1,"engage":{"qaPrep":[1],"polls":[{"slide":3,"question":"P?","options":["a","b"]}]}}"#).unwrap();
        let f = read_forms(&d);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].slide, 3);
        assert_eq!(f[0].questions[0].kind, QType::Single);
        assert_eq!(f[0].questions[0].options, vec!["a", "b"]);
        write_forms(&d, &f).unwrap();
        let j: Value = serde_json::from_str(&std::fs::read_to_string(d.join("deck.json")).unwrap()).unwrap();
        assert_eq!(j["x"], 1);
        assert_eq!(j["slides"][0], "a.html");
        assert_eq!(j["engage"]["qaPrep"][0], 1);
        assert!(j["engage"].get("polls").is_none());
        assert_eq!(j["engage"]["forms"][0]["questions"][0]["text"], "P?");
        assert_eq!(read_forms(&d), f);
    }

    #[test]
    fn goi_config_js_dung_forms_json() {
        let d = tmp("cfg");
        assert!(read_forms(&d).is_empty());
        let mut f = Form::new("Khảo sát");
        f.questions = vec![FormQuestion { text: "Đánh giá".into(), ..FormQuestion::new(QType::Scale) }];
        write_forms(&d, &[f.clone()]).unwrap();
        assert!(d.join("forms.json").is_file());
        assert!(!d.join("deck.json").exists());
        assert_eq!(read_forms(&d), vec![f]);
    }

    #[test]
    fn kiem_tra_loi() {
        let mut q = FormQuestion::new(QType::Single);
        assert!(q.problem().unwrap().contains("trống"));
        q.text = "Hỏi?".into();
        q.options = vec!["a".into(), " ".into()];
        assert!(q.problem().unwrap().contains("ít nhất"));
        q.options[1] = "b".into();
        assert_eq!(q.problem(), None);
        let w = FormQuestion { text: "Từ".into(), ..FormQuestion::new(QType::Wordcloud) };
        assert_eq!(w.problem(), None);
        let f = Form { questions: vec![w, FormQuestion::new(QType::Text)], ..Form::new("x") };
        assert_eq!(f.problem().unwrap(), "Câu 2: Câu hỏi đang trống.");
    }

    #[test]
    fn chuan_hoa_khi_chay() {
        let q = FormQuestion { text: " Hỏi ".into(), options: vec!["a".into(), "".into(), "b".into()], max_pick: 5, ..FormQuestion::new(QType::Multi) }.cleaned();
        assert_eq!(q.options, vec!["a", "b"]);
        assert_eq!(q.max_pick, 0);
        assert_eq!(q.pick_limit(), 2);
        let s = FormQuestion { min: 7, max: 9, ..FormQuestion::new(QType::Scale) }.cleaned();
        assert_eq!((s.min, s.max), (1, 5));
    }

    #[test]
    fn loai_bieu_mau_va_doc_ghi() {
        let d = tmp("kind");
        let mut quiz = Form::new_kind(FormKind::Quiz, "Đố vui");
        assert!(quiz.problem().unwrap().contains("trống"));
        quiz.questions[0].text = "2 + 2 = ?".into();
        quiz.questions[0].options = vec!["3".into(), "".into(), "4".into(), "5".into()];
        quiz.questions[0].correct = vec![1];
        assert!(quiz.problem().unwrap().contains("đáp án đúng"), "đáp án trỏ vào lựa chọn trống");
        quiz.questions[0].correct = vec![2];
        assert_eq!(quiz.problem(), None);
        let c = quiz.questions[0].cleaned();
        assert_eq!(c.options, vec!["3", "4", "5"]);
        assert_eq!(c.correct, vec![1]);
        assert_eq!(c.quiz_seconds(), 20);
        quiz.questions[0].correct = vec![0, 2];
        assert!(quiz.problem().unwrap().contains("một đáp án"));
        quiz.questions[0].correct = vec![2];
        quiz.questions.push(FormQuestion { text: "x".into(), ..FormQuestion::new(QType::Wordcloud) });
        assert!(quiz.problem().unwrap().contains("không dùng được"));
        quiz.questions.pop();
        let col = Form::new_kind(FormKind::Collect, "Đăng ký");
        assert_eq!(col.problem(), None);
        assert!(col.questions.iter().all(|q| q.required));
        assert!(col.has_names() && quiz.has_names() && !Form::new("x").has_names());
        std::fs::write(d.join("deck.json"), r#"{"slides":[]}"#).unwrap();
        write_forms(&d, &[quiz.clone(), col.clone()]).unwrap();
        let j: Value = serde_json::from_str(&std::fs::read_to_string(d.join("deck.json")).unwrap()).unwrap();
        assert_eq!(j["engage"]["forms"][0]["kind"], "quiz");
        assert_eq!(j["engage"]["forms"][1]["questions"][1]["type"], "email");
        assert_eq!(read_forms(&d), vec![quiz, col]);
    }

    #[test]
    fn email_va_sdt() {
        assert!(valid_email("a.b@cong-ty.vn"));
        for e in ["a@b", "@b.c", "a b@c.d", "a@@b.c", "a@b..c", ""] { assert!(!valid_email(e), "{e}") }
        assert_eq!(normalize_phone("+84 (912) 345-678").as_deref(), Some("+84912345678"));
        assert_eq!(normalize_phone("0912.345.678").as_deref(), Some("0912345678"));
        for p in ["1234567", "09a2345678", "12+3456789", "1234567890123456"] { assert!(normalize_phone(p).is_none(), "{p}") }
    }

    #[test]
    fn id_trung_duoc_sua() {
        let d = tmp("ids");
        std::fs::write(d.join("deck.json"), r#"{"slides":["a"],"engage":{"forms":[{"id":"a","questions":[{"id":"q","text":"x"},{"id":"q","text":"y"}]},{"id":"a"}]}}"#).unwrap();
        let f = read_forms(&d);
        assert_ne!(f[0].id, f[1].id);
        assert_ne!(f[0].questions[0].id, f[0].questions[1].id);
    }
}
