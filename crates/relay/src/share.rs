//! Chia sẻ bộ slide qua link cố định `/s/<mã>`: app đăng một file HTML (đã bỏ ghi chú diễn giả),
//! máy chủ phục vụ trang xem kể cả khi app đã tắt.
//!
//! - Đăng / cập nhật / liệt kê: token quản trị hoặc khoá của một phòng (người đăng). Mỗi bản đăng
//!   có khoá sửa riêng (`key`) để app cập nhật nội dung mà giữ nguyên link.
//! - Quyền xem: bật/tắt (thu hồi), hạn dùng, mật khẩu (lưu băm sha256 có muối), cho tải file.
//! - Thống kê ẩn danh: lượt mở, người xem khác nhau (mã ngẫu nhiên trong trình duyệt),
//!   tổng thời gian trên từng slide.

use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::{bearer, err, hex, now_ms, page, ttl, Relay};

/// Dung lượng tối đa một bản đăng (đổi bằng `RELAY_SHARE_MAX_MB`).
pub fn max_bytes() -> usize {
    std::env::var("RELAY_SHARE_MAX_MB").ok().and_then(|s| s.parse::<usize>().ok()).unwrap_or(80) * 1024 * 1024
}
const ID_CHARS: &[u8] = b"abcdefghijkmnpqrstuvwxyz23456789";
const ID_LEN: usize = 10;
/// giữ tối đa bấy nhiêu mã người xem cho mỗi bản đăng
const MAX_VISITORS: usize = 20_000;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Stats {
    pub opens: u64,
    pub visitors: HashSet<String>,
    /// tổng mili giây xem từng slide (chỉ số 0)
    pub slide_ms: Vec<u64>,
    /// trang web: tổng mili giây xem theo mã mục
    pub section_ms: std::collections::BTreeMap<String, u64>,
    pub last_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Share {
    pub id: String,
    pub title: String,
    /// khoá sửa của bản đăng
    pub key: String,
    /// phòng đã đăng (khoá phòng), rỗng = quản trị
    #[serde(default)]
    pub owner: String,
    pub enabled: bool,
    pub created_ms: i64,
    pub updated_ms: i64,
    pub expires_ms: Option<i64>,
    #[serde(default)]
    pub download: bool,
    /// `muối:băm` của mật khẩu
    #[serde(default)]
    pub pass: Option<String>,
    /// giá trị cookie sau khi nhập đúng mật khẩu (đổi khi đổi mật khẩu)
    #[serde(default)]
    pub pass_token: String,
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub bytes: u64,
    #[serde(default)]
    pub stats: Stats,
    /// "deck" (bộ slide) hoặc "web" (trang web)
    #[serde(default = "deck_kind")]
    pub kind: String,
}

fn deck_kind() -> String { "deck".into() }

/// `?kind=` hợp lệ.
fn kind_of(q: &HashMap<String, String>) -> Option<String> {
    q.get("kind").map(String::as_str).filter(|k| matches!(*k, "deck" | "web")).map(str::to_string)
}

/// Mã mục gửi từ trang xem: chữ thường, số, gạch ngang, tối đa 64 ký tự.
fn valid_sec(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

impl Share {
    fn active(&self, now: i64) -> bool { self.enabled && self.expires_ms.is_none_or(|e| now < e) }
}

#[derive(Default)]
pub struct Shares {
    pub(crate) map: Mutex<HashMap<String, Share>>,
    saved_at: Mutex<i64>,
}

fn hash_pw(salt: &str, pw: &str) -> String {
    let mut h = Sha256::new();
    h.update(salt.as_bytes());
    h.update([0u8]);
    h.update(pw.as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn check_pw(stored: &str, pw: &str) -> bool {
    let Some((salt, want)) = stored.split_once(':') else { return false };
    // so sánh không sớm thoát
    let got = hash_pw(salt, pw);
    got.len() == want.len() && got.bytes().zip(want.bytes()).fold(0u8, |a, (x, y)| a | (x ^ y)) == 0
}

impl Shares {
    pub fn load(dir: &std::path::Path) -> Self {
        let map = std::fs::read(dir.join("shares.json")).ok()
            .and_then(|b| serde_json::from_slice::<Vec<Share>>(&b).ok()).unwrap_or_default()
            .into_iter().map(|s| (s.id.clone(), s)).collect();
        Shares { map: Mutex::new(map), saved_at: Mutex::new(0) }
    }
}

impl Relay {
    fn share_dir(&self, id: &str) -> PathBuf { self.cfg.data_dir.join("shares").join(id) }

    pub(crate) fn save_shares(&self) {
        let list: Vec<Share> = self.shares.map.lock().unwrap().values().cloned().collect();
        let dir = &self.cfg.data_dir;
        let _ = std::fs::create_dir_all(dir);
        let tmp = dir.join("shares.json.tmp");
        if std::fs::write(&tmp, serde_json::to_vec(&list).unwrap_or_default()).is_ok() {
            let _ = std::fs::rename(tmp, dir.join("shares.json"));
        }
        *self.shares.saved_at.lock().unwrap() = now_ms();
    }

    /// Lưu thống kê không quá 5 giây một lần.
    fn save_shares_soon(&self) {
        if now_ms() - *self.shares.saved_at.lock().unwrap() > 5_000 { self.save_shares() }
    }

    /// Người đăng: "" = quản trị, khoá phòng = phòng đó; None = không có quyền.
    fn publisher(&self, h: &HeaderMap) -> Option<String> {
        if self.is_admin(h) { return Some(String::new()) }
        let b = bearer(h)?;
        if self.rooms.lock().unwrap().values().any(|r| r.key == b) { return Some(b) }
        // tài khoản workspace đang đăng nhập
        self.me(h, false).ok().map(|m| format!("ws:{}", m.user.id))
    }

    /// Quản trị, người đăng (khoá phòng) hoặc khoá sửa của bản đăng.
    fn share_auth(&self, h: &HeaderMap, id: &str) -> Result<Share, Response> {
        let Some(s) = self.shares.map.lock().unwrap().get(id).cloned() else { return Err(err(StatusCode::NOT_FOUND, "Không có bản chia sẻ này.")) };
        let b = bearer(h).unwrap_or_default();
        let ws_owner = s.owner.strip_prefix("ws:").is_some_and(|u| self.me(h, false).is_ok_and(|m| m.user.id == u));
        if self.is_admin(h) || ws_owner || (!b.is_empty() && (b == s.key || b == s.owner)) { Ok(s) } else { Err(err(StatusCode::UNAUTHORIZED, "Sai khoá chia sẻ.")) }
    }

    fn share_view(&self, s: &Share, h: &HeaderMap, with_key: bool) -> Value {
        let b = self.base(h);
        let url = format!("{b}/s/{}", s.id);
        json!({
            "id": s.id, "title": s.title, "enabled": s.enabled, "active": s.active(now_ms()),
            "createdMs": s.created_ms, "updatedMs": s.updated_ms, "expiresMs": s.expires_ms,
            "download": s.download, "hasPassword": s.pass.is_some(), "version": s.version, "bytes": s.bytes,
            "url": url, "qrUrl": format!("{b}/api/shares/{}/qr.svg", s.id),
            "embed": format!(r#"<iframe src="{url}" width="960" height="540" style="border:0" allow="fullscreen" allowfullscreen></iframe>"#),
            "stats": { "opens": s.stats.opens, "visitors": s.stats.visitors.len(), "slideMs": s.stats.slide_ms, "sectionMs": s.stats.section_ms, "lastMs": s.stats.last_ms },
            "kind": s.kind,
            "key": if with_key { Some(s.key.clone()) } else { None },
        })
    }
}

/// Áp các thiết lập JSON `{title?, enabled?, download?, password? (chuỗi; "" hoặc null = bỏ), ttlHours?}`.
fn apply_settings(s: &mut Share, v: &Value) {
    if let Some(t) = v.get("title").and_then(Value::as_str) { let t: String = t.trim().chars().take(120).collect(); if !t.is_empty() { s.title = t } }
    if let Some(b) = v.get("enabled").and_then(Value::as_bool) { s.enabled = b }
    if let Some(b) = v.get("download").and_then(Value::as_bool) { s.download = b }
    match v.get("password") {
        Some(Value::String(p)) if !p.is_empty() => {
            let salt = hex(8);
            s.pass = Some(format!("{salt}:{}", hash_pw(&salt, p)));
            s.pass_token = hex(16);
        }
        Some(Value::String(_)) | Some(Value::Null) => { s.pass = None; s.pass_token.clear() }
        _ => {}
    }
    if let Some(t) = ttl(v) { s.expires_ms = t }
}

fn new_share_id(taken: &HashMap<String, Share>) -> String {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    loop {
        let id: String = (0..ID_LEN).map(|_| ID_CHARS[rng.gen_range(0..ID_CHARS.len())] as char).collect();
        if !taken.contains_key(&id) { return id }
    }
}

/// Nội dung phải là trang HTML một file do OpenDeck xuất.
fn valid_deck(b: &[u8]) -> bool {
    let head = String::from_utf8_lossy(&b[..b.len().min(512)]).to_ascii_lowercase();
    head.trim_start().starts_with("<!doctype html") && b.len() > 64
}

fn write_deck(r: &Relay, id: &str, body: &[u8]) -> std::io::Result<()> {
    let dir = r.share_dir(id);
    std::fs::create_dir_all(&dir)?;
    let tmp = dir.join("deck.html.tmp");
    std::fs::write(&tmp, body)?;
    std::fs::rename(tmp, dir.join("deck.html"))
}

pub async fn list(State(r): State<Arc<Relay>>, h: HeaderMap) -> Response {
    let Some(who) = r.publisher(&h) else { return err(StatusCode::UNAUTHORIZED, "Cần token quản trị hoặc khoá phòng.") };
    let mut list: Vec<Share> = r.shares.map.lock().unwrap().values().filter(|s| who.is_empty() || s.owner == who).cloned().collect();
    list.sort_by_key(|s| -s.updated_ms);
    Json(list.iter().map(|s| r.share_view(s, &h, true)).collect::<Vec<_>>()).into_response()
}

/// `POST /api/shares?title=…` thân là file HTML; thiết lập thêm qua PATCH.
pub async fn create(State(r): State<Arc<Relay>>, h: HeaderMap, Query(q): Query<HashMap<String, String>>, body: Bytes) -> Response {
    let Some(who) = r.publisher(&h) else { return err(StatusCode::UNAUTHORIZED, "Cần token quản trị hoặc khoá phòng để đăng.") };
    if !valid_deck(&body) { return err(StatusCode::BAD_REQUEST, "Nội dung không phải trang HTML của OpenDeck.") }
    let now = now_ms();
    let mut s = {
        let map = r.shares.map.lock().unwrap();
        Share { id: new_share_id(&map), title: "Bộ slide".into(), key: hex(16), owner: who, enabled: true, created_ms: now, updated_ms: now,
            expires_ms: None, download: false, pass: None, pass_token: String::new(), version: 1, bytes: body.len() as u64, stats: Stats::default(), kind: kind_of(&q).unwrap_or_else(deck_kind) }
    };
    let v: Value = q.iter().map(|(k, v)| {
        let val = match k.as_str() { "download" | "enabled" => json!(v == "1" || v == "true"), "ttlHours" => v.parse::<f64>().map(|x| json!(x)).unwrap_or(Value::Null), _ => json!(v) };
        (k.clone(), val)
    }).collect::<serde_json::Map<_, _>>().into();
    apply_settings(&mut s, &v);
    if let Err(e) = write_deck(&r, &s.id, &body) { return err(StatusCode::INTERNAL_SERVER_ERROR, &format!("Không lưu được: {e}")) }
    r.shares.map.lock().unwrap().insert(s.id.clone(), s.clone());
    r.save_shares();
    (StatusCode::CREATED, Json(r.share_view(&s, &h, true))).into_response()
}

pub async fn get_one(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>) -> Response {
    match r.share_auth(&h, &id) { Ok(s) => Json(r.share_view(&s, &h, true)).into_response(), Err(e) => e }
}

/// `PUT /api/shares/<mã>`: thay nội dung, giữ link (và thống kê).
/// `?kind=` đổi kiểu bản đăng (bộ slide ↔ trang web).
pub async fn replace(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, Query(q): Query<HashMap<String, String>>, body: Bytes) -> Response {
    if let Err(e) = r.share_auth(&h, &id) { return e }
    if !valid_deck(&body) { return err(StatusCode::BAD_REQUEST, "Nội dung không phải trang HTML của OpenDeck.") }
    if let Err(e) = write_deck(&r, &id, &body) { return err(StatusCode::INTERNAL_SERVER_ERROR, &format!("Không lưu được: {e}")) }
    let s = {
        let mut map = r.shares.map.lock().unwrap();
        let Some(s) = map.get_mut(&id) else { return err(StatusCode::NOT_FOUND, "Không có bản chia sẻ này.") };
        s.version += 1;
        s.updated_ms = now_ms();
        if let Some(k) = kind_of(&q) { s.kind = k }
        s.bytes = body.len() as u64;
        s.clone()
    };
    r.save_shares();
    Json(r.share_view(&s, &h, true)).into_response()
}

pub async fn patch(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, body: Bytes) -> Response {
    if let Err(e) = r.share_auth(&h, &id) { return e }
    let v: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let s = {
        let mut map = r.shares.map.lock().unwrap();
        let Some(s) = map.get_mut(&id) else { return err(StatusCode::NOT_FOUND, "Không có bản chia sẻ này.") };
        apply_settings(s, &v);
        if v.get("resetStats").and_then(Value::as_bool) == Some(true) { s.stats = Stats::default() }
        s.clone()
    };
    r.save_shares();
    Json(r.share_view(&s, &h, true)).into_response()
}

pub async fn delete(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(e) = r.share_auth(&h, &id) { return e }
    r.shares.map.lock().unwrap().remove(&id);
    let _ = std::fs::remove_dir_all(r.share_dir(&id));
    r.save_shares();
    StatusCode::NO_CONTENT.into_response()
}

pub async fn qr(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>) -> Response {
    if !r.shares.map.lock().unwrap().contains_key(&id) { return err(StatusCode::NOT_FOUND, "Không có bản chia sẻ này.") }
    let svg = remote::qr_svg(&format!("{}/s/{id}", r.base(&h)));
    ([(header::CONTENT_TYPE, "image/svg+xml"), (header::CACHE_CONTROL, "no-cache")], svg).into_response()
}

fn cookie_name(id: &str) -> String { format!("ods_{id}") }

fn has_cookie(h: &HeaderMap, name: &str, val: &str) -> bool {
    !val.is_empty() && h.get_all(header::COOKIE).iter().filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';')).any(|c| c.trim().split_once('=').is_some_and(|(k, v)| k == name && v == val))
}

fn esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

/// Kiểm tra quyền xem; Ok(bản đăng) hoặc trang báo.
fn gate(r: &Relay, h: &HeaderMap, id: &str) -> Result<Share, Response> {
    let Some(s) = r.shares.map.lock().unwrap().get(id).cloned() else {
        return Err(page(StatusCode::NOT_FOUND, "Không tìm thấy", "Link không đúng hoặc bộ slide đã bị gỡ.", false));
    };
    if !s.enabled { return Err(page(StatusCode::FORBIDDEN, "Link đã bị thu hồi", "Người chia sẻ đã tắt link này.", false)) }
    if !s.active(now_ms()) { return Err(page(StatusCode::GONE, "Link đã hết hạn", "Hãy xin người chia sẻ link mới.", false)) }
    if s.pass.is_some() && !has_cookie(h, &cookie_name(id), &s.pass_token) { return Err(pass_page(&s, false)) }
    Ok(s)
}

fn pass_page(s: &Share, wrong: bool) -> Response {
    let body = format!(r##"<!doctype html><html lang="vi"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="robots" content="noindex"><title>{t} · OpenDeck</title>
<style>body{{margin:0;min-height:100vh;display:flex;align-items:center;justify-content:center;background:#0f172a;color:#e2e8f0;font:16px/1.5 system-ui,-apple-system,"Segoe UI",sans-serif}}form{{width:min(340px,88vw);padding:28px 24px;border-radius:20px;background:#111c33;border:1px solid #1e293b}}h1{{margin:0 0 4px;font-size:19px;color:#fff}}p{{margin:0 0 16px;color:#94a3b8;font-size:14px}}input{{box-sizing:border-box;width:100%;padding:12px 14px;border-radius:12px;border:1px solid #334155;background:#0b1325;color:#fff;font-size:16px}}button{{margin-top:12px;width:100%;padding:12px;border:0;border-radius:12px;background:#2dd4a8;color:#06251c;font-weight:700;font-size:16px}}.e{{color:#fca5a5;margin:10px 0 0;font-size:14px}}</style></head>
<body><form method="post"><h1>🔒 {t}</h1><p>Bộ slide này cần mật khẩu.</p><input type="password" name="pw" placeholder="Mật khẩu" autofocus required><button>Xem slide</button>{e}</form></body></html>"##,
        t = esc(&s.title), e = if wrong { r#"<p class="e">Sai mật khẩu.</p>"# } else { "" });
    let mut res = (if wrong { StatusCode::UNAUTHORIZED } else { StatusCode::OK }, body).into_response();
    res.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"));
    res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    res
}

/// `POST /s/<mã>` (form `pw=`): đúng mật khẩu thì đặt cookie rồi quay lại trang xem.
pub async fn unlock(State(r): State<Arc<Relay>>, Path(id): Path<String>, body: Bytes) -> Response {
    let Some(s) = r.shares.map.lock().unwrap().get(&id).cloned() else { return page(StatusCode::NOT_FOUND, "Không tìm thấy", "Link không đúng.", false) };
    let pw = url_form(&body, "pw").unwrap_or_default();
    match &s.pass {
        Some(p) if check_pw(p, &pw) => {
            let mut res = (StatusCode::SEE_OTHER, [(header::LOCATION, format!("/s/{id}"))]).into_response();
            let c = format!("{}={}; Path=/s/{id}; HttpOnly; SameSite=Lax; Max-Age=2592000", cookie_name(&id), s.pass_token);
            if let Ok(v) = HeaderValue::from_str(&c) { res.headers_mut().insert(header::SET_COOKIE, v); }
            res
        }
        Some(_) => pass_page(&s, true),
        None => (StatusCode::SEE_OTHER, [(header::LOCATION, format!("/s/{id}"))]).into_response(),
    }
}

fn url_form(body: &[u8], key: &str) -> Option<String> {
    String::from_utf8_lossy(body).split('&').find_map(|kv| {
        let (k, v) = kv.split_once('=')?;
        (k == key).then(|| percent_decode(&v.replace('+', " ")))
    })
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(x) = u8::from_str_radix(&s[i + 1..i + 3], 16) { out.push(x); i += 3; continue }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Trang xem: file HTML đã đăng + thẻ xem trước link + đoạn đếm lượt xem và nút tải.
pub async fn view(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, Query(q): Query<HashMap<String, String>>) -> Response {
    let s = match gate(&r, &h, &id) { Ok(s) => s, Err(e) => return e };
    let Ok(html) = tokio::fs::read(r.share_dir(&id).join("deck.html")).await else {
        return page(StatusCode::NOT_FOUND, "Không tìm thấy", "Bộ slide chưa được tải lên.", false);
    };
    if q.contains_key("download") {
        if !s.download { return page(StatusCode::FORBIDDEN, "Không cho tải", "Người chia sẻ chưa cho tải bộ slide.", false) }
        let mut res = (StatusCode::OK, html).into_response();
        let name: String = s.title.chars().map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' { c } else { '_' }).collect();
        res.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"));
        let enc: String = name.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
        if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"{}.html\"; filename*=UTF-8''{enc}.html", if s.kind == "web" { "trang-web" } else { "slides" })) { res.headers_mut().insert(header::CONTENT_DISPOSITION, v); }
        return res;
    }
    let mut page_html = String::from_utf8_lossy(&html).into_owned();
    let base = r.base(&h);
    let meta = format!(r#"<meta property="og:type" content="website"><meta property="og:title" content="{t}"><meta property="og:url" content="{base}/s/{id}"><meta property="og:description" content="{desc}"><meta name="twitter:card" content="summary"><meta name="robots" content="noindex">"#, t = esc(&s.title), desc = if s.kind == "web" { "Trang web chia sẻ qua OpenDeck" } else { "Bộ slide chia sẻ qua OpenDeck" });
    if let Some(i) = page_html.find("<head>").map(|i| i + 6) { page_html.insert_str(i, &meta) }
    let tail = if s.kind == "web" { web_tail(&id, s.download) } else {
        format!(r#"<script>(()=>{{const id={id:?},dl={dl};let v=localStorage.getItem('od_v');if(!v){{v=Math.random().toString(36).slice(2)+Date.now().toString(36);localStorage.setItem('od_v',v)}}
const cur=()=>(parseInt(location.hash.slice(1),10)||1)-1;let s=cur(),t=Date.now();
const send=(o)=>{{const b=JSON.stringify(Object.assign({{v}},o));if(navigator.sendBeacon)navigator.sendBeacon('/s/'+id+'/beacon',new Blob([b],{{type:'application/json'}}));else fetch('/s/'+id+'/beacon',{{method:'POST',body:b,keepalive:true}})}};
const flush=()=>{{const n=Date.now();if(!document.hidden)send({{s,ms:n-t}});t=n}};send({{open:1}});
addEventListener('hashchange',()=>{{flush();s=cur()}});setInterval(flush,15000);document.addEventListener('visibilitychange',()=>{{if(document.hidden){{const n=Date.now();send({{s,ms:n-t}});t=n}}else t=Date.now()}});
if(dl){{const a=document.createElement('a');a.href='/s/'+id+'?download';a.textContent='⬇';a.title='Tải bộ slide';a.setAttribute('aria-label','Tải bộ slide');a.style.cssText='display:inline-grid;place-items:center;width:34px;height:34px;color:#fff;text-decoration:none;font-size:16px;border-radius:9px';const n=document.querySelector('nav');if(n)n.append(a)}}}})()</script>"#,
        dl = s.download)
    };
    match page_html.rfind("</body>") { Some(i) => page_html.insert_str(i, &tail), None => page_html.push_str(&tail) }
    let mut res = (StatusCode::OK, page_html).into_response();
    res.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"));
    res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    res
}

/// `POST /s/<mã>/beacon` `{v, open?} | {v, s, ms}` từ trang xem.
pub async fn beacon(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, body: Bytes) -> Response {
    if gate(&r, &h, &id).is_err() { return StatusCode::FORBIDDEN.into_response() }
    let v: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let visitor: String = v.get("v").and_then(Value::as_str).unwrap_or("").chars().filter(|c| c.is_ascii_alphanumeric()).take(32).collect();
    if visitor.len() < 6 { return StatusCode::BAD_REQUEST.into_response() }
    {
        let mut map = r.shares.map.lock().unwrap();
        let Some(s) = map.get_mut(&id) else { return StatusCode::NOT_FOUND.into_response() };
        let st = &mut s.stats;
        st.last_ms = Some(now_ms());
        if v.get("open").is_some() {
            st.opens += 1;
            if st.visitors.len() < MAX_VISITORS { st.visitors.insert(visitor); }
        } else if let (Some(sec), Some(ms)) = (v.get("sec").and_then(Value::as_str), v.get("ms").and_then(Value::as_u64)) {
            if valid_sec(sec) && (st.section_ms.contains_key(sec) || st.section_ms.len() < 500) {
                *st.section_ms.entry(sec.to_string()).or_default() += ms.min(60_000);
            }
        } else if let (Some(i), Some(ms)) = (v.get("s").and_then(Value::as_u64), v.get("ms").and_then(Value::as_u64)) {
            let i = i as usize;
            if i < 500 {
                if st.slide_ms.len() <= i { st.slide_ms.resize(i + 1, 0) }
                st.slide_ms[i] += ms.min(60_000);
            }
        }
    }
    r.save_shares_soon();
    StatusCode::NO_CONTENT.into_response()
}

/// Đoạn đếm cho trang web: mục chiếm nhiều màn hình nhất (IntersectionObserver trên `iframe[data-sec]`) được tính giờ.
fn web_tail(id: &str, dl: bool) -> String {
    format!(r#"<script>(()=>{{const id={id:?},dl={dl};let v=localStorage.getItem('od_v');if(!v){{v=Math.random().toString(36).slice(2)+Date.now().toString(36);localStorage.setItem('od_v',v)}}
const send=(o)=>{{const b=JSON.stringify(Object.assign({{v}},o));if(navigator.sendBeacon)navigator.sendBeacon('/s/'+id+'/beacon',new Blob([b],{{type:'application/json'}}));else fetch('/s/'+id+'/beacon',{{method:'POST',body:b,keepalive:true}})}};
send({{open:1}});const vis=new Map();let sec=null,t=Date.now();
const flush=()=>{{const n=Date.now();if(sec&&!document.hidden)send({{sec,ms:n-t}});t=n}};
const pick=()=>{{let best=null,bv=0;for(const [k,r] of vis)if(r>bv){{bv=r;best=k}}if(best!==sec){{flush();sec=best}}}};
const io=new IntersectionObserver(l=>{{for(const e of l)vis.set(e.target.dataset.sec,e.isIntersecting?e.intersectionRect.height:0);pick()}},{{threshold:[0,.1,.25,.5,.75,1]}});
const watch=()=>document.querySelectorAll('iframe[data-sec]').forEach(f=>{{if(!f._od){{f._od=1;io.observe(f)}}}});watch();setTimeout(watch,1500);
setInterval(flush,15000);document.addEventListener('visibilitychange',()=>{{if(document.hidden){{const n=Date.now();if(sec)send({{sec,ms:n-t}});t=n}}else t=Date.now()}});
if(dl){{const a=document.createElement('a');a.href='/s/'+id+'?download';a.textContent='⬇';a.title='Tải trang web';a.setAttribute('aria-label','Tải trang web');a.style.cssText='position:fixed;right:14px;bottom:14px;z-index:99;display:grid;place-items:center;width:40px;height:40px;border-radius:50%;background:rgba(20,20,22,.72);color:#fff;text-decoration:none;font:16px system-ui;opacity:.55';document.body.append(a)}}}})()</script>"#)
}
