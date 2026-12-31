//! Kho maket riêng của từng tài khoản workspace: app đẩy lên / tải về để các máy của cùng một người giống nhau.
//! Chỉ chủ tài khoản đọc và ghi được kho của mình (quản trị cũng không xem được qua API).
//!
//! - `GET /api/ws/maket` → `[{id, updatedMs, deleted}]`
//! - `GET /api/ws/maket/{id}` → gói .zip
//! - `PUT /api/ws/maket/{id}?updated=<ms>` (gói .zip) · `DELETE /api/ws/maket/{id}?updated=<ms>`; bản cũ hơn bản đang có → 409
//! - Lưu ở `<data>/ws/maket/<người dùng>/{index.json, <id>.zip}`.

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::{err, now_ms, Relay};

const MAX: usize = 80 * 1024 * 1024;
const MAX_ITEMS: usize = 500;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry { updated_ms: i64, #[serde(default)] deleted: bool }
type Index = BTreeMap<String, Entry>;

/// Đọc–sửa–ghi index.json phải tuần tự.
static LOCK: Mutex<()> = Mutex::new(());

pub fn routes() -> Router<Arc<Relay>> {
    Router::new()
        .route("/api/ws/maket", get(list))
        .route("/api/ws/maket/{id}", get(download).put(put).delete(remove).layer(DefaultBodyLimit::max(MAX)))
}

impl Relay {
    pub(crate) fn maket_dir(&self, user: &str) -> PathBuf { self.cfg.data_dir.join("ws").join("maket").join(user) }
}

fn id_ok(s: &str) -> bool { !s.is_empty() && s.len() <= 40 && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') }

fn index(dir: &std::path::Path) -> Index { std::fs::read(dir.join("index.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }

fn write(dir: &std::path::Path, name: &str, b: &[u8]) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("{name}.part"));
    std::fs::write(&tmp, b)?;
    std::fs::rename(tmp, dir.join(name))
}

async fn list(State(r): State<Arc<Relay>>, h: HeaderMap) -> Response {
    let me = match r.me(&h, false) { Ok(m) => m.user, Err(e) => return e };
    let v: Vec<_> = index(&r.maket_dir(&me.id)).into_iter().map(|(id, e)| serde_json::json!({ "id": id, "updatedMs": e.updated_ms, "deleted": e.deleted })).collect();
    Json(v).into_response()
}

async fn download(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>) -> Response {
    let me = match r.me(&h, false) { Ok(m) => m.user, Err(e) => return e };
    if !id_ok(&id) { return err(StatusCode::NOT_FOUND, "Không có mẫu này.") }
    match std::fs::read(r.maket_dir(&me.id).join(format!("{id}.zip"))) {
        Ok(b) => ([(header::CONTENT_TYPE, "application/zip"), (header::X_CONTENT_TYPE_OPTIONS, "nosniff")], b).into_response(),
        Err(_) => err(StatusCode::NOT_FOUND, "Không có mẫu này."),
    }
}

fn change(r: &Relay, h: &HeaderMap, id: &str, q: &HashMap<String, String>, body: Option<&[u8]>) -> Response {
    let me = match r.me(h, true) { Ok(m) => m.user, Err(e) => return e };
    if !id_ok(id) { return err(StatusCode::BAD_REQUEST, "Mã mẫu không hợp lệ.") }
    if body.is_some_and(|b| !b.starts_with(b"PK\x03\x04")) { return err(StatusCode::BAD_REQUEST, "Nội dung phải là gói .zip.") }
    // giờ máy khách chạy nhanh không được "khoá" mẫu tới tương lai
    let at = q.get("updated").and_then(|s| s.parse::<i64>().ok()).unwrap_or_else(now_ms).min(now_ms() + 86_400_000);
    let dir = r.maket_dir(&me.id);
    let _g = LOCK.lock().unwrap();
    let mut ix = index(&dir);
    if ix.get(id).is_some_and(|e| e.updated_ms > at) { return err(StatusCode::CONFLICT, "Trên máy chủ có bản mới hơn.") }
    if body.is_some() && !ix.contains_key(id) && ix.values().filter(|e| !e.deleted).count() >= MAX_ITEMS { return err(StatusCode::CONFLICT, "Kho maket đã đầy (500 mẫu).") }
    let file = format!("{id}.zip");
    let w = match body { Some(b) => write(&dir, &file, b), None => { let _ = std::fs::remove_file(dir.join(&file)); Ok(()) } };
    ix.insert(id.into(), Entry { updated_ms: at, deleted: body.is_none() });
    match w.and_then(|_| write(&dir, "index.json", &serde_json::to_vec(&ix).unwrap_or_default())) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &format!("Không ghi được: {e}")),
    }
}

async fn put(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, Query(q): Query<HashMap<String, String>>, body: Bytes) -> Response {
    change(&r, &h, &id, &q, Some(&body))
}

async fn remove(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, Query(q): Query<HashMap<String, String>>) -> Response {
    change(&r, &h, &id, &q, None)
}
