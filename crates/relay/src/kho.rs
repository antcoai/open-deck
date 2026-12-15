//! Kho tài nguyên theo lĩnh vực: slide tương tác dựng sẵn (trò chơi, công thức có hình chuyển động,
//! mô phỏng, đồ thị…) do quản trị đưa lên. App và trợ lý AI tải về khi tạo slide.
//!
//! - Đọc (danh sách, HTML, ảnh xem trước): công khai, để app dùng được khi chưa đăng nhập.
//! - Thêm / sửa / xoá: token quản trị của máy chủ hoặc tài khoản workspace là quản trị.
//! - Lưu ở `<data>/kho/kho.json` và `<data>/kho/<id>/{slide.html, thumb}`.

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::{err, now_ms, Relay};

const HTML_MAX: usize = 4 * 1024 * 1024;
const THUMB_MAX: usize = 2 * 1024 * 1024;
const ID_CHARS: &[u8] = b"abcdefghijkmnpqrstuvwxyz23456789";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Item {
    pub id: String,
    pub title: String,
    /// lĩnh vực (môn): "Toán", "Vật lý"…; một tài nguyên có thể thuộc nhiều lĩnh vực
    pub fields: Vec<String>,
    /// loại: "Trò chơi", "Minh hoạ động", "Mô phỏng", "Câu hỏi"…
    pub kind: String,
    /// mức tương tác của slide: none | zones | full (như mục lục slide tương tác)
    pub mode: String,
    /// dùng khi nào
    pub about: String,
    /// sửa chỗ nào để thay nội dung
    pub edit: String,
    pub tags: Vec<String>,
    /// slide có code JS tự viết (trợ lý AI trong app không ghi được)
    pub script: bool,
    pub bytes: u64,
    /// kiểu ảnh xem trước ("image/jpeg"…), rỗng = chưa có
    pub thumb: String,
    pub created_ms: i64,
    pub updated_ms: i64,
    /// số lần tải HTML
    pub uses: u64,
}

#[derive(Default)]
pub struct Kho {
    items: Mutex<Vec<Item>>,
}

impl Kho {
    pub fn load(dir: &std::path::Path) -> Self {
        let items = std::fs::read(dir.join("kho").join("kho.json")).ok()
            .and_then(|b| serde_json::from_slice::<Vec<Item>>(&b).ok()).unwrap_or_default();
        Kho { items: Mutex::new(items) }
    }
}

impl Relay {
    fn kho_dir(&self) -> PathBuf { self.cfg.data_dir.join("kho") }

    fn kho_save(&self) {
        let list = self.kho.items.lock().unwrap().clone();
        let dir = self.kho_dir();
        let _ = std::fs::create_dir_all(&dir);
        let tmp = dir.join("kho.json.tmp");
        if std::fs::write(&tmp, serde_json::to_vec_pretty(&list).unwrap_or_default()).is_ok() {
            let _ = std::fs::rename(tmp, dir.join("kho.json"));
        }
    }

    /// Quản trị máy chủ hoặc tài khoản workspace là quản trị.
    fn kho_admin(&self, h: &HeaderMap) -> Result<(), Response> {
        if self.is_admin(h) { return Ok(()) }
        match self.me(h, true) {
            Ok(m) if m.user.admin => Ok(()),
            Ok(_) => Err(err(StatusCode::FORBIDDEN, "Chỉ quản trị được sửa kho tài nguyên.")),
            Err(e) => Err(e),
        }
    }

    fn kho_view(&self, it: &Item, h: &HeaderMap) -> Value {
        let b = self.base(h);
        let mut v = serde_json::to_value(it).unwrap_or(Value::Null);
        v["htmlUrl"] = json!(format!("{b}/api/kho/{}/slide.html", it.id));
        v["thumbUrl"] = if it.thumb.is_empty() { Value::Null } else { json!(format!("{b}/api/kho/{}/thumb?v={}", it.id, it.updated_ms)) };
        v
    }
}

pub fn routes() -> Router<Arc<Relay>> {
    Router::new()
        .route("/api/kho", get(list).post(create).layer(DefaultBodyLimit::max(HTML_MAX + 64 * 1024)))
        .route("/api/kho/{id}", get(get_one).patch(patch).delete(delete).layer(DefaultBodyLimit::max(HTML_MAX + 64 * 1024)))
        .route("/api/kho/{id}/slide.html", get(html).put(put_html).layer(DefaultBodyLimit::max(HTML_MAX)))
        .route("/api/kho/{id}/thumb", get(thumb).put(put_thumb).layer(DefaultBodyLimit::max(THUMB_MAX)))
}

fn clean(s: &str, max: usize) -> String { s.trim().chars().filter(|c| !c.is_control() || *c == '\n').take(max).collect() }

fn strs(v: &Value, max: usize) -> Option<Vec<String>> {
    let a = match v {
        Value::Array(a) => a.iter().filter_map(Value::as_str).map(str::to_string).collect::<Vec<_>>(),
        Value::String(s) => s.split(',').map(str::to_string).collect(),
        _ => return None,
    };
    let mut out: Vec<String> = vec![];
    for s in a {
        let s = clean(&s, 40);
        if !s.is_empty() && !out.iter().any(|o| o.to_lowercase() == s.to_lowercase()) { out.push(s) }
    }
    Some(out.into_iter().take(max).collect())
}

/// Slide có `<script>` chứa code (không tính script nạp file và khối dữ liệu JSON).
pub fn has_code(html: &str) -> bool {
    let low = html.to_ascii_lowercase();
    let mut at = 0;
    while let Some(i) = low[at..].find("<script") {
        let s = at + i;
        let Some(gt) = low[s..].find('>') else { return false };
        let attrs = &low[s..s + gt];
        let body_start = s + gt + 1;
        let end = low[body_start..].find("</script").map_or(low.len(), |e| body_start + e);
        if !attrs.contains("src=") && !attrs.contains("application/json") && !low[body_start..end].trim().is_empty() { return true }
        at = end.min(low.len());
        if at >= low.len() { break }
        at += 1;
    }
    false
}

fn valid_html(b: &[u8]) -> bool {
    let head = String::from_utf8_lossy(&b[..b.len().min(512)]).to_ascii_lowercase();
    let t = head.trim_start().trim_start_matches('\u{feff}');
    (t.starts_with("<!doctype html") || t.starts_with("<html")) && b.len() > 32
}

fn image_type(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(&[0xff, 0xd8, 0xff]) { Some("image/jpeg") }
    else if b.starts_with(b"\x89PNG\r\n\x1a\n") { Some("image/png") }
    else if b.len() > 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WEBP" { Some("image/webp") }
    else { None }
}

/// Áp các trường mô tả từ JSON (chỉ trường có mặt).
fn apply(it: &mut Item, v: &Value) {
    if let Some(s) = v.get("title").and_then(Value::as_str) { let s = clean(s, 120); if !s.is_empty() { it.title = s } }
    if let Some(a) = v.get("fields").and_then(|x| strs(x, 8)) { it.fields = a }
    if let Some(s) = v.get("kind").and_then(Value::as_str) { it.kind = clean(s, 40) }
    if let Some(s) = v.get("mode").and_then(Value::as_str) { if matches!(s, "none" | "zones" | "full") { it.mode = s.into() } }
    if let Some(s) = v.get("about").and_then(Value::as_str) { it.about = clean(s, 600) }
    if let Some(s) = v.get("edit").and_then(Value::as_str) { it.edit = clean(s, 800) }
    if let Some(a) = v.get("tags").and_then(|x| strs(x, 16)) { it.tags = a }
}

fn write_file(dir: &std::path::Path, name: &str, b: &[u8]) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("{name}.tmp"));
    std::fs::write(&tmp, b)?;
    std::fs::rename(tmp, dir.join(name))
}

fn matches(it: &Item, field: Option<&str>, q: &str) -> bool {
    if let Some(f) = field.filter(|f| !f.is_empty()) {
        if !it.fields.iter().any(|x| x.eq_ignore_ascii_case(f) || x.to_lowercase() == f.to_lowercase()) { return false }
    }
    if q.is_empty() { return true }
    let hay = format!("{} {} {} {} {}", it.title, it.kind, it.about, it.tags.join(" "), it.fields.join(" ")).to_lowercase();
    q.to_lowercase().split_whitespace().all(|w| hay.contains(w))
}

/// `GET /api/kho?field=&q=` → `{fields: [{name, count}], items: [...]}`; `fields` luôn đếm trên cả kho.
async fn list(State(r): State<Arc<Relay>>, h: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    let items = r.kho.items.lock().unwrap().clone();
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    for it in &items { for f in &it.fields { *count.entry(f.clone()).or_default() += 1 } }
    let mut fields: Vec<(String, usize)> = count.into_iter().collect();
    fields.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let query = q.get("q").map(|s| s.trim()).unwrap_or("");
    let list: Vec<Value> = items.iter().filter(|it| matches(it, q.get("field").map(String::as_str), query)).map(|it| r.kho_view(it, &h)).collect();
    Json(json!({
        "fields": fields.into_iter().map(|(name, count)| json!({ "name": name, "count": count })).collect::<Vec<_>>(),
        "total": items.len(),
        "items": list,
    })).into_response()
}

async fn get_one(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>) -> Response {
    match r.kho.items.lock().unwrap().iter().find(|x| x.id == id) {
        Some(it) => Json(r.kho_view(it, &h)).into_response(),
        None => err(StatusCode::NOT_FOUND, "Không có tài nguyên này."),
    }
}

/// `POST /api/kho` `{title, fields, kind, mode?, about?, edit?, tags?, html}`.
async fn create(State(r): State<Arc<Relay>>, h: HeaderMap, body: Bytes) -> Response {
    if let Err(e) = r.kho_admin(&h) { return e }
    let v: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let html = v.get("html").and_then(Value::as_str).unwrap_or("");
    if !valid_html(html.as_bytes()) { return err(StatusCode::BAD_REQUEST, "Trường html phải là một trang HTML (bắt đầu bằng <!doctype html>).") }
    let now = now_ms();
    let mut it = Item { mode: "zones".into(), created_ms: now, updated_ms: now, ..Default::default() };
    apply(&mut it, &v);
    if it.title.is_empty() { return err(StatusCode::BAD_REQUEST, "Thiếu tên tài nguyên.") }
    if it.fields.is_empty() { return err(StatusCode::BAD_REQUEST, "Cần ít nhất một lĩnh vực.") }
    it.script = has_code(html);
    it.bytes = html.len() as u64;
    // id: lấy từ yêu cầu nếu hợp lệ và chưa có, không thì sinh ngẫu nhiên
    let want: String = v.get("id").and_then(Value::as_str).unwrap_or("").chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(48).collect::<String>().to_lowercase();
    {
        let mut items = r.kho.items.lock().unwrap();
        it.id = if !want.is_empty() && !items.iter().any(|x| x.id == want) { want } else {
            use rand::Rng;
            let mut g = rand::thread_rng();
            loop {
                let id: String = (0..8).map(|_| ID_CHARS[g.gen_range(0..ID_CHARS.len())] as char).collect();
                if !items.iter().any(|x| x.id == id) { break id }
            }
        };
        if let Err(e) = write_file(&r.kho_dir().join(&it.id), "slide.html", html.as_bytes()) { return err(StatusCode::INTERNAL_SERVER_ERROR, &format!("Không ghi được: {e}")) }
        items.push(it.clone());
    }
    r.kho_save();
    (StatusCode::CREATED, Json(r.kho_view(&it, &h))).into_response()
}

async fn patch(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, body: Bytes) -> Response {
    if let Err(e) = r.kho_admin(&h) { return e }
    let v: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let it = {
        let mut items = r.kho.items.lock().unwrap();
        let Some(it) = items.iter_mut().find(|x| x.id == id) else { return err(StatusCode::NOT_FOUND, "Không có tài nguyên này.") };
        // áp vào bản sao, chỉ ghi khi hợp lệ
        let mut next = it.clone();
        apply(&mut next, &v);
        if next.fields.is_empty() { return err(StatusCode::BAD_REQUEST, "Cần ít nhất một lĩnh vực.") }
        next.updated_ms = now_ms();
        *it = next.clone();
        next
    };
    r.kho_save();
    Json(r.kho_view(&it, &h)).into_response()
}

async fn delete(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(e) = r.kho_admin(&h) { return e }
    let had = { let mut items = r.kho.items.lock().unwrap(); let n = items.len(); items.retain(|x| x.id != id); items.len() != n };
    if !had { return err(StatusCode::NOT_FOUND, "Không có tài nguyên này.") }
    let _ = std::fs::remove_dir_all(r.kho_dir().join(&id));
    r.kho_save();
    StatusCode::NO_CONTENT.into_response()
}

async fn html(State(r): State<Arc<Relay>>, Path(id): Path<String>) -> Response {
    if !r.kho.items.lock().unwrap().iter().any(|x| x.id == id) { return err(StatusCode::NOT_FOUND, "Không có tài nguyên này.") }
    let Ok(b) = std::fs::read(r.kho_dir().join(&id).join("slide.html")) else { return err(StatusCode::NOT_FOUND, "Thiếu file.") };
    if let Some(it) = r.kho.items.lock().unwrap().iter_mut().find(|x| x.id == id) { it.uses += 1 }
    r.kho_save();
    // trả dạng văn bản: trang không chạy trên tên miền của máy chủ
    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8"), (header::CACHE_CONTROL, "no-cache"), (header::X_CONTENT_TYPE_OPTIONS, "nosniff")], b).into_response()
}

async fn put_html(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, body: Bytes) -> Response {
    if let Err(e) = r.kho_admin(&h) { return e }
    if !valid_html(&body) { return err(StatusCode::BAD_REQUEST, "Nội dung phải là một trang HTML.") }
    let text = String::from_utf8_lossy(&body).into_owned();
    let it = {
        let mut items = r.kho.items.lock().unwrap();
        let Some(it) = items.iter_mut().find(|x| x.id == id) else { return err(StatusCode::NOT_FOUND, "Không có tài nguyên này.") };
        if let Err(e) = write_file(&r.kho_dir().join(&id), "slide.html", text.as_bytes()) { return err(StatusCode::INTERNAL_SERVER_ERROR, &format!("Không ghi được: {e}")) }
        it.script = has_code(&text);
        it.bytes = text.len() as u64;
        it.updated_ms = now_ms();
        it.clone()
    };
    r.kho_save();
    Json(r.kho_view(&it, &h)).into_response()
}

async fn thumb(State(r): State<Arc<Relay>>, Path(id): Path<String>) -> Response {
    let Some(t) = r.kho.items.lock().unwrap().iter().find(|x| x.id == id).map(|x| x.thumb.clone()).filter(|t| !t.is_empty()) else {
        return err(StatusCode::NOT_FOUND, "Chưa có ảnh xem trước.")
    };
    match std::fs::read(r.kho_dir().join(&id).join("thumb")) {
        Ok(b) => ([(header::CONTENT_TYPE, t), (header::CACHE_CONTROL, "public, max-age=86400".to_string())], b).into_response(),
        Err(_) => err(StatusCode::NOT_FOUND, "Chưa có ảnh xem trước."),
    }
}

async fn put_thumb(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, body: Bytes) -> Response {
    if let Err(e) = r.kho_admin(&h) { return e }
    let Some(t) = image_type(&body) else { return err(StatusCode::BAD_REQUEST, "Ảnh xem trước phải là JPEG, PNG hoặc WebP.") };
    let it = {
        let mut items = r.kho.items.lock().unwrap();
        let Some(it) = items.iter_mut().find(|x| x.id == id) else { return err(StatusCode::NOT_FOUND, "Không có tài nguyên này.") };
        if let Err(e) = write_file(&r.kho_dir().join(&id), "thumb", &body) { return err(StatusCode::INTERNAL_SERVER_ERROR, &format!("Không ghi được: {e}")) }
        it.thumb = t.into();
        it.updated_ms = now_ms();
        it.clone()
    };
    r.kho_save();
    Json(r.kho_view(&it, &h)).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nhan_ra_code() {
        assert!(!has_code(r#"<script src="../assets/od.js"></script><script type="application/json">{"a":1}</script>"#));
        assert!(has_code("<script>alert(1)</script>"));
        assert!(!has_code("<p>không có</p>"));
    }

    #[test]
    fn danh_sach_chuoi() {
        assert_eq!(strs(&json!("Toán, toán ,Vật lý"), 8).unwrap(), vec!["Toán", "Vật lý"]);
        assert_eq!(strs(&json!(["Hoá", ""]), 8).unwrap(), vec!["Hoá"]);
    }
}
