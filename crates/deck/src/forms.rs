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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QType {
    #[default]
    Single,
    Multi,
    Wordcloud,
    Text,
    Scale,
}

impl QType {
    pub const ALL: [QType; 5] = [QType::Single, QType::Multi, QType::Wordcloud, QType::Text, QType::Scale];
    pub fn label(self) -> &'static str {
        match self {
            QType::Single => "Chọn một",
            QType::Multi => "Chọn nhiều",
            QType::Wordcloud => "Đám mây từ",
            QType::Text => "Trả lời tự do",
            QType::Scale => "Thang điểm",
        }
    }
    pub fn label_en(self) -> &'static str {
        match self {
            QType::Single => "Single choice",
            QType::Multi => "Multiple choice",
            QType::Wordcloud => "Word cloud",
            QType::Text => "Open text",
            QType::Scale => "Rating scale",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            QType::Single => "◉",
            QType::Multi => "☑",
            QType::Wordcloud => "☁",
            QType::Text => "✎",
            QType::Scale => "★",
        }
    }
    pub fn has_options(self) -> bool { matches!(self, QType::Single | QType::Multi) }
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
}

fn is_zero(v: &u32) -> bool { *v == 0 }

impl Default for FormQuestion {
    fn default() -> Self {
        Self { id: String::new(), kind: QType::Single, text: String::new(), options: vec![], max_pick: 0, max_words: 0, min: 1, max: 5, min_label: String::new(), max_label: String::new() }
    }
}

impl FormQuestion {
    pub fn new(kind: QType) -> Self {
        let mut q = Self { id: new_id(3), kind, ..Default::default() };
        if kind.has_options() { q.options = vec![String::new(), String::new()]; }
        if kind == QType::Wordcloud { q.max_words = 1; }
        q
    }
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

    /// Bản dùng khi chạy: bỏ lựa chọn trống, chuẩn hoá giới hạn.
    pub fn cleaned(&self) -> FormQuestion {
        let mut q = self.clone();
        q.text = q.text.trim().to_string();
        q.options = q.options.iter().map(|o| o.trim().to_string()).filter(|o| !o.is_empty()).collect();
        if !q.kind.has_options() { q.options.clear(); }
        if q.kind == QType::Multi && q.max_pick as usize >= q.options.len() { q.max_pick = 0; }
        if q.kind != QType::Multi { q.max_pick = 0; }
        q.max_words = if q.kind == QType::Wordcloud { q.word_limit() as u32 } else { 0 };
        let (a, b) = q.scale_range();
        (q.min, q.max) = (a, b);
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
    pub questions: Vec<FormQuestion>,
}

fn is_zero_usize(v: &usize) -> bool { *v == 0 }

impl Default for Form {
    fn default() -> Self { Self { id: String::new(), title: String::new(), slide: 0, auto_open: false, questions: vec![] } }
}

impl Form {
    pub fn new(title: &str) -> Self {
        Self { id: new_id(3), title: title.into(), questions: vec![FormQuestion::new(QType::Single)], ..Default::default() }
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
        self.questions.iter().enumerate().find_map(|(i, q)| q.problem().map(|p| format!("Câu {}: {p}", i + 1)))
    }
    pub fn cleaned(&self) -> Form {
        let mut f = self.clone();
        f.title = f.title.trim().to_string();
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
    fn id_trung_duoc_sua() {
        let d = tmp("ids");
        std::fs::write(d.join("deck.json"), r#"{"slides":["a"],"engage":{"forms":[{"id":"a","questions":[{"id":"q","text":"x"},{"id":"q","text":"y"}]},{"id":"a"}]}}"#).unwrap();
        let f = read_forms(&d);
        assert_ne!(f[0].id, f[1].id);
        assert_ne!(f[0].questions[0].id, f[0].questions[1].id);
    }
}
