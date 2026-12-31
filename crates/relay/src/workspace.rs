//! Workspace đám mây: tài khoản email + mật khẩu, thư mục chung, bộ slide có phiên bản,
//! chia sẻ quyền xem/sửa theo email, bình luận theo slide, ai đang mở/sửa.
//!
//! - App gửi `Authorization: Bearer <token>`; trang web `/ws` dùng cookie `odws` (HttpOnly) và mọi yêu cầu
//!   đổi dữ liệu bằng cookie phải có header `X-OD: 1` (chống CSRF).
//! - Dữ liệu ở `$RELAY_DATA/ws/state.json`; gói slide ở `ws/decks/<mã>/v<n>.zip`, bản xem trước `v<n>.html`.
//! - Lưu phiên bản mới phải nêu phiên bản gốc (`base`); có người lưu trước thì trả 409 kèm tên người đó.

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::{bearer, err, now_ms, Relay};

const WS_HTML: &str = include_str!("../assets/workspace.html");
const SESSION_MS: i64 = 30 * 24 * 3_600_000;
const INVITE_MS: i64 = 14 * 24 * 3_600_000;
const PRESENCE_MS: i64 = 60_000;
const MAX_VERSIONS: usize = 50;
const MIN_PASS: usize = 8;
const MAX_FAILS: u32 = 8;
const LOCK_MS: i64 = 5 * 60_000;
const ID_CHARS: &[u8] = b"abcdefghijkmnpqrstuvwxyz23456789";

/// Dung lượng tối đa một gói slide (đổi bằng `RELAY_WS_MAX_MB`).
pub fn max_bytes() -> usize {
    std::env::var("RELAY_WS_MAX_MB").ok().and_then(|s| s.parse::<usize>().ok()).unwrap_or(200) * 1024 * 1024
}

fn rounds() -> u32 {
    std::env::var("RELAY_WS_PBKDF2_ROUNDS").ok().and_then(|s| s.parse().ok()).filter(|n| *n >= 1).unwrap_or(120_000)
}

fn open_signup() -> bool { matches!(std::env::var("RELAY_WS_OPEN_SIGNUP").as_deref(), Ok("1" | "true" | "yes")) }

// ---------- dữ liệu ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role { View, Edit, Owner }

impl Role {
    fn parse(s: &str) -> Option<Role> { match s { "view" => Some(Role::View), "edit" => Some(Role::Edit), _ => None } }
    fn name(self) -> &'static str { match self { Role::View => "view", Role::Edit => "edit", Role::Owner => "owner" } }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: String,
    pub email: String,
    pub name: String,
    /// `pbkdf2$vòng$muối$băm`
    pub pass: String,
    #[serde(default)]
    pub admin: bool,
    #[serde(default)]
    pub disabled: bool,
    pub created_ms: i64,
    #[serde(default)]
    pub last_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Session { hash: String, user: String, created_ms: i64, expires_ms: i64, #[serde(default)] agent: String }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Invite { code: String, #[serde(default)] email: Option<String>, #[serde(default)] admin: bool, by: String, created_ms: i64, expires_ms: i64 }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Folder { id: String, name: String, owner: String, #[serde(default)] members: BTreeMap<String, Role>, created_ms: i64 }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Version { n: u32, bytes: u64, by: String, at_ms: i64, #[serde(default)] note: String, #[serde(default)] preview: bool, #[serde(default)] slides: u32 }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Deck {
    id: String,
    title: String,
    owner: String,
    #[serde(default)]
    folder: Option<String>,
    /// email → quyền
    #[serde(default)]
    members: BTreeMap<String, Role>,
    #[serde(default)]
    versions: Vec<Version>,
    created_ms: i64,
    updated_ms: i64,
    #[serde(default)]
    deleted_ms: Option<i64>,
}

impl Deck {
    fn latest(&self) -> Option<&Version> { self.versions.last() }
    fn version(&self) -> u32 { self.latest().map_or(0, |v| v.n) }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Comment {
    id: String,
    deck: String,
    slide: u32,
    #[serde(default)]
    parent: Option<String>,
    by: String,
    text: String,
    at_ms: i64,
    #[serde(default)]
    version: u32,
    #[serde(default)]
    resolved: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Data {
    users: Vec<User>,
    sessions: Vec<Session>,
    invites: Vec<Invite>,
    folders: Vec<Folder>,
    decks: Vec<Deck>,
    comments: Vec<Comment>,
}

#[derive(Clone, Copy)]
struct Seen { at: i64, editing: bool, slide: u32 }

#[derive(Default)]
pub struct Ws {
    data: Mutex<Data>,
    /// mã bộ slide → người dùng → lần cuối thấy
    presence: Mutex<HashMap<String, HashMap<String, Seen>>>,
    /// email → (số lần sai liên tiếp, khoá tới)
    fails: Mutex<HashMap<String, (u32, i64)>>,
}

impl Ws {
    pub fn load(dir: &std::path::Path) -> Self {
        let data = std::fs::read(dir.join("ws").join("state.json")).ok()
            .and_then(|b| serde_json::from_slice::<Data>(&b).ok()).unwrap_or_default();
        Ws { data: Mutex::new(data), ..Default::default() }
    }
}

// ---------- tiện ích ----------

fn rid(n: usize) -> String { let mut g = rand::thread_rng(); (0..n).map(|_| ID_CHARS[g.gen_range(0..ID_CHARS.len())] as char).collect() }
fn rhex(n: usize) -> String { let mut g = rand::thread_rng(); (0..n).map(|_| format!("{:02x}", g.gen::<u8>())).collect() }
fn sha_hex(s: &str) -> String { Sha256::digest(s.as_bytes()).iter().map(|b| format!("{b:02x}")).collect() }

fn eq_ct(a: &str, b: &str) -> bool { a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |x, (p, q)| x | (p ^ q)) == 0 }

pub fn hash_pass(pw: &str) -> String {
    let n = rounds();
    let salt = rhex(16);
    let mut out = [0u8; 32];
    pbkdf2::pbkdf2_hmac::<Sha256>(pw.as_bytes(), salt.as_bytes(), n, &mut out);
    format!("pbkdf2${n}${salt}${}", out.iter().map(|b| format!("{b:02x}")).collect::<String>())
}

pub fn check_pass(stored: &str, pw: &str) -> bool {
    let p: Vec<&str> = stored.split('$').collect();
    let [_, n, salt, want] = p.as_slice() else { return false };
    let Ok(n) = n.parse::<u32>() else { return false };
    let mut out = [0u8; 32];
    pbkdf2::pbkdf2_hmac::<Sha256>(pw.as_bytes(), salt.as_bytes(), n, &mut out);
    eq_ct(&out.iter().map(|b| format!("{b:02x}")).collect::<String>(), want)
}

pub fn norm_email(s: &str) -> Option<String> {
    let e = s.trim().to_lowercase();
    let (a, d) = e.split_once('@')?;
    (!a.is_empty() && d.contains('.') && !d.starts_with('.') && !d.ends_with('.') && e.len() <= 200 && !e.contains(char::is_whitespace)).then_some(e)
}

fn clean(s: &str, max: usize) -> String { s.trim().chars().filter(|c| !c.is_control()).take(max).collect() }

fn body_json(b: &Bytes) -> Value { serde_json::from_slice(b).unwrap_or(Value::Null) }
fn s<'a>(v: &'a Value, k: &str) -> &'a str { v.get(k).and_then(Value::as_str).unwrap_or("") }

fn cookie(h: &HeaderMap, name: &str) -> Option<String> {
    h.get_all(header::COOKIE).iter().filter_map(|v| v.to_str().ok()).flat_map(|v| v.split(';'))
        .filter_map(|kv| kv.trim().split_once('=')).find(|(k, _)| *k == name).map(|(_, v)| v.to_string())
}

fn user_view(u: &User) -> Value { json!({ "id": u.id, "email": u.email, "name": u.name, "admin": u.admin }) }

/// Người đang đăng nhập.
pub struct Me { pub user: User }

impl Relay {
    fn ws_dir(&self) -> PathBuf { self.cfg.data_dir.join("ws") }
    fn deck_dir(&self, id: &str) -> PathBuf { self.ws_dir().join("decks").join(id) }

    fn ws_save(&self) {
        let d = self.ws.data.lock().unwrap();
        let dir = self.ws_dir();
        let _ = std::fs::create_dir_all(&dir);
        let tmp = dir.join("state.json.tmp");
        if std::fs::write(&tmp, serde_json::to_vec(&*d).unwrap_or_default()).is_ok() {
            let _ = std::fs::rename(tmp, dir.join("state.json"));
        }
    }

    /// Đọc phiên từ Bearer hoặc cookie. `write` = yêu cầu đổi dữ liệu (cookie phải kèm `X-OD`).
    pub(crate) fn me(&self, h: &HeaderMap, write: bool) -> Result<Me, Response> {
        let (tok, by_cookie) = match bearer(h) { Some(b) => (b, false), None => match cookie(h, "odws") { Some(c) => (c, true), None => return Err(err(StatusCode::UNAUTHORIZED, "Cần đăng nhập.")) } };
        if by_cookie && write && h.get("x-od").is_none() { return Err(err(StatusCode::FORBIDDEN, "Thiếu header X-OD.")) }
        let hash = sha_hex(&tok);
        let now = now_ms();
        let mut d = self.ws.data.lock().unwrap();
        d.sessions.retain(|x| x.expires_ms > now);
        let Some(uid) = d.sessions.iter().find(|x| eq_ct(&x.hash, &hash)).map(|x| x.user.clone()) else { return Err(err(StatusCode::UNAUTHORIZED, "Phiên đăng nhập đã hết, hãy đăng nhập lại.")) };
        let Some(u) = d.users.iter_mut().find(|u| u.id == uid) else { return Err(err(StatusCode::UNAUTHORIZED, "Tài khoản không còn.")) };
        if u.disabled { return Err(err(StatusCode::FORBIDDEN, "Tài khoản đã bị khoá.")) }
        u.last_ms = Some(now);
        Ok(Me { user: u.clone() })
    }

    /// Quyền của `u` trên bộ slide: mức cao nhất trong chủ, quyền riêng, quyền thư mục.
    /// Quản trị chỉ quản lý tài khoản, không tự thấy bộ slide riêng của người khác.
    fn role_in(d: &Data, u: &User, deck: &Deck) -> Option<Role> {
        if deck.owner == u.id { return Some(Role::Owner) }
        let own = deck.members.get(&u.email).copied();
        let fol = deck.folder.as_ref().and_then(|f| d.folders.iter().find(|x| &x.id == f)).and_then(|f| Self::folder_role(f, u));
        own.max(fol)
    }

    fn folder_role(f: &Folder, u: &User) -> Option<Role> {
        if f.owner == u.id { Some(Role::Owner) } else { f.members.get(&u.email).copied() }
    }

    fn name_of(d: &Data, id: &str) -> Value {
        d.users.iter().find(|u| u.id == id).map(|u| json!({ "id": u.id, "name": u.name, "email": u.email })).unwrap_or(json!({ "id": id, "name": "(đã xoá)", "email": "" }))
    }

    fn deck_view(&self, d: &Data, deck: &Deck, role: Role, full: bool) -> Value {
        let now = now_ms();
        let pres: Vec<Value> = self.ws.presence.lock().unwrap().get(&deck.id).map(|m| m.iter().filter(|(_, s)| now - s.at < PRESENCE_MS)
            .map(|(u, s)| { let mut v = Self::name_of(d, u); v["editing"] = json!(s.editing); v["slide"] = json!(s.slide); v }).collect()).unwrap_or_default();
        let open = d.comments.iter().filter(|c| c.deck == deck.id && !c.resolved && c.parent.is_none()).count();
        let last = deck.latest();
        let mut v = json!({
            "id": deck.id, "title": deck.title, "owner": Self::name_of(d, &deck.owner), "folder": deck.folder, "role": role.name(),
            "version": deck.version(), "bytes": last.map_or(0, |x| x.bytes), "slides": last.map_or(0, |x| x.slides),
            "updatedMs": deck.updated_ms, "updatedBy": last.map(|x| Self::name_of(d, &x.by)), "createdMs": deck.created_ms,
            "deletedMs": deck.deleted_ms, "openComments": open, "presence": pres,
            "preview": last.is_some_and(|x| x.preview), "previewUrl": format!("/ws/d/{}", deck.id),
        });
        if full {
            v["members"] = json!(deck.members.iter().map(|(e, r)| {
                let u = d.users.iter().find(|u| &u.email == e);
                json!({ "email": e, "role": r.name(), "name": u.map(|u| u.name.clone()), "hasAccount": u.is_some() })
            }).collect::<Vec<_>>());
            v["versions"] = json!(deck.versions.iter().rev().map(|x| json!({ "n": x.n, "bytes": x.bytes, "by": Self::name_of(d, &x.by), "atMs": x.at_ms, "note": x.note, "preview": x.preview, "slides": x.slides })).collect::<Vec<_>>());
        }
        v
    }

    /// Bộ slide và quyền của tôi; `need` = quyền tối thiểu.
    fn deck_for(&self, me: &User, id: &str, need: Role) -> Result<(Deck, Role), Response> {
        let d = self.ws.data.lock().unwrap();
        let Some(deck) = d.decks.iter().find(|x| x.id == id).cloned() else { return Err(err(StatusCode::NOT_FOUND, "Không có bộ slide này.")) };
        let Some(role) = Self::role_in(&d, me, &deck) else { return Err(err(StatusCode::NOT_FOUND, "Không có bộ slide này.")) };
        if role < need { return Err(err(StatusCode::FORBIDDEN, match need { Role::Owner => "Chỉ chủ bộ slide làm được việc này.", _ => "Bạn chỉ có quyền xem bộ slide này." })) }
        Ok((deck, role))
    }

    fn write_version(&self, id: &str, n: u32, zip: &[u8]) -> std::io::Result<()> {
        let dir = self.deck_dir(id);
        std::fs::create_dir_all(&dir)?;
        let tmp = dir.join(format!("v{n}.zip.part"));
        std::fs::write(&tmp, zip)?;
        std::fs::rename(tmp, dir.join(format!("v{n}.zip")))
    }

    /// Giữ tối đa MAX_VERSIONS bản; xoá file của bản bị bỏ.
    fn prune(&self, deck: &mut Deck) {
        while deck.versions.len() > MAX_VERSIONS {
            let v = deck.versions.remove(0);
            let dir = self.deck_dir(&deck.id);
            let _ = std::fs::remove_file(dir.join(format!("v{}.zip", v.n)));
            let _ = std::fs::remove_file(dir.join(format!("v{}.html", v.n)));
        }
    }
}

fn is_zip(b: &[u8]) -> bool { b.len() >= 4 && &b[..4] == b"PK\x03\x04" }

fn session_cookie(r: &Relay, h: &HeaderMap, tok: &str, max_age: i64) -> HeaderValue {
    let secure = if r.base(h).starts_with("https://") { "; Secure" } else { "" };
    HeaderValue::from_str(&format!("odws={tok}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure}")).unwrap_or(HeaderValue::from_static(""))
}

// ---------- định tuyến ----------

pub fn routes() -> Router<Arc<Relay>> {
    let big = DefaultBodyLimit::max(max_bytes());
    Router::new()
        .route("/ws", get(|| async { ([(header::CONTENT_TYPE, "text/html; charset=utf-8"), (header::CACHE_CONTROL, "no-cache")], WS_HTML) }))
        .route("/ws/d/{id}", get(preview))
        .route("/api/ws/config", get(config))
        .route("/api/ws/signup", post(signup))
        .route("/api/ws/login", post(login))
        .route("/api/ws/logout", post(logout))
        .route("/api/ws/me", get(me_get).patch(me_patch))
        .route("/api/ws/invite/{code}", get(invite_info))
        .route("/api/ws/invites", get(invites_list).post(invites_create))
        .route("/api/ws/invites/{code}", axum::routing::delete(invites_delete))
        .route("/api/ws/users", get(users_list))
        .route("/api/ws/users/{id}", patch(users_patch).delete(users_delete))
        .route("/api/ws/folders", get(folders_list).post(folders_create))
        .route("/api/ws/folders/{id}", patch(folders_patch).delete(folders_delete))
        .route("/api/ws/decks", get(decks_list).post(decks_create).layer(big.clone()))
        .route("/api/ws/decks/{id}", get(deck_get).patch(deck_patch).delete(deck_delete))
        .route("/api/ws/decks/{id}/file", get(deck_file).put(deck_put).layer(big.clone()))
        .route("/api/ws/decks/{id}/preview", put(deck_preview_put).layer(big))
        .route("/api/ws/decks/{id}/restore", post(deck_restore))
        .route("/api/ws/decks/{id}/copy", post(deck_copy))
        .route("/api/ws/decks/{id}/comments", get(comments_list).post(comments_create))
        .route("/api/ws/decks/{id}/presence", post(presence))
        .route("/api/ws/comments/{id}", patch(comment_patch).delete(comment_delete))
}

async fn config(State(r): State<Arc<Relay>>) -> Response {
    let d = r.ws.data.lock().unwrap();
    Json(json!({ "firstUser": d.users.is_empty(), "openSignup": open_signup(), "minPassword": MIN_PASS })).into_response()
}

fn new_session(r: &Relay, uid: &str, agent: &str) -> String {
    let tok = rhex(32);
    let now = now_ms();
    r.ws.data.lock().unwrap().sessions.push(Session { hash: sha_hex(&tok), user: uid.into(), created_ms: now, expires_ms: now + SESSION_MS, agent: clean(agent, 60) });
    tok
}

fn logged_in(r: &Relay, h: &HeaderMap, u: &User, status: StatusCode) -> Response {
    let tok = new_session(r, &u.id, h.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or(""));
    r.ws_save();
    let mut res = (status, Json(json!({ "token": tok, "user": user_view(u) }))).into_response();
    res.headers_mut().insert(header::SET_COOKIE, session_cookie(r, h, &tok, SESSION_MS / 1000));
    res
}

async fn signup(State(r): State<Arc<Relay>>, h: HeaderMap, body: Bytes) -> Response {
    let v = body_json(&body);
    let Some(email) = norm_email(s(&v, "email")) else { return err(StatusCode::BAD_REQUEST, "Email không hợp lệ.") };
    let pw = s(&v, "password");
    if pw.chars().count() < MIN_PASS { return err(StatusCode::BAD_REQUEST, &format!("Mật khẩu cần ít nhất {MIN_PASS} ký tự.")) }
    let name = { let n = clean(s(&v, "name"), 80); if n.is_empty() { email.split('@').next().unwrap_or("").to_string() } else { n } };
    let code = s(&v, "invite").trim().to_string();
    let now = now_ms();
    let user = {
        let mut d = r.ws.data.lock().unwrap();
        if d.users.iter().any(|u| u.email == email) { return err(StatusCode::CONFLICT, "Email này đã có tài khoản.") }
        let first = d.users.is_empty();
        let mut admin = first;
        if !first {
            d.invites.retain(|i| i.expires_ms > now);
            match d.invites.iter().position(|i| eq_ct(&i.code, &code) && !code.is_empty()) {
                Some(p) => {
                    let inv = &d.invites[p];
                    if inv.email.as_ref().is_some_and(|e| e != &email) { return err(StatusCode::FORBIDDEN, "Lời mời này dành cho email khác.") }
                    admin = inv.admin;
                    d.invites.remove(p);
                }
                None if open_signup() => {}
                None => return err(StatusCode::FORBIDDEN, "Cần link mời của quản trị để đăng ký."),
            }
        }
        let u = User { id: rid(12), email, name, pass: hash_pass(pw), admin, disabled: false, created_ms: now, last_ms: Some(now) };
        d.users.push(u.clone());
        u
    };
    logged_in(&r, &h, &user, StatusCode::CREATED)
}

async fn login(State(r): State<Arc<Relay>>, h: HeaderMap, body: Bytes) -> Response {
    let v = body_json(&body);
    let email = norm_email(s(&v, "email")).unwrap_or_default();
    let now = now_ms();
    if let Some((_, until)) = r.ws.fails.lock().unwrap().get(&email) {
        if *until > now { return err(StatusCode::TOO_MANY_REQUESTS, &format!("Sai quá nhiều lần, thử lại sau {} phút.", (until - now) / 60_000 + 1)) }
    }
    let found = r.ws.data.lock().unwrap().users.iter().find(|u| u.email == email).cloned();
    let ok = match &found { Some(u) => check_pass(&u.pass, s(&v, "password")), None => { let _ = check_pass("pbkdf2$1000$x$y", ""); false } };
    let Some(u) = found.filter(|_| ok) else {
        let mut f = r.ws.fails.lock().unwrap();
        let e = f.entry(email).or_insert((0, 0));
        e.0 += 1;
        if e.0 >= MAX_FAILS { *e = (0, now + LOCK_MS) }
        return err(StatusCode::UNAUTHORIZED, "Sai email hoặc mật khẩu.");
    };
    if u.disabled { return err(StatusCode::FORBIDDEN, "Tài khoản đã bị khoá.") }
    r.ws.fails.lock().unwrap().remove(&u.email);
    logged_in(&r, &h, &u, StatusCode::OK)
}

async fn logout(State(r): State<Arc<Relay>>, h: HeaderMap) -> Response {
    if let Some(t) = bearer(&h).or_else(|| cookie(&h, "odws")) {
        let hash = sha_hex(&t);
        r.ws.data.lock().unwrap().sessions.retain(|x| x.hash != hash);
        r.ws_save();
    }
    let mut res = StatusCode::NO_CONTENT.into_response();
    res.headers_mut().insert(header::SET_COOKIE, session_cookie(&r, &h, "", 0));
    res
}

async fn me_get(State(r): State<Arc<Relay>>, h: HeaderMap) -> Response {
    match r.me(&h, false) { Ok(m) => Json(user_view(&m.user)).into_response(), Err(e) => e }
}

async fn me_patch(State(r): State<Arc<Relay>>, h: HeaderMap, body: Bytes) -> Response {
    let me = match r.me(&h, true) { Ok(m) => m, Err(e) => return e };
    let v = body_json(&body);
    let new_pw = s(&v, "password");
    if !new_pw.is_empty() {
        if !check_pass(&me.user.pass, s(&v, "oldPassword")) { return err(StatusCode::FORBIDDEN, "Mật khẩu hiện tại không đúng.") }
        if new_pw.chars().count() < MIN_PASS { return err(StatusCode::BAD_REQUEST, &format!("Mật khẩu cần ít nhất {MIN_PASS} ký tự.")) }
    }
    let hashed = (!new_pw.is_empty()).then(|| hash_pass(new_pw));
    let u = {
        let mut d = r.ws.data.lock().unwrap();
        let Some(u) = d.users.iter_mut().find(|u| u.id == me.user.id) else { return err(StatusCode::NOT_FOUND, "Không có tài khoản.") };
        let n = clean(s(&v, "name"), 80);
        if !n.is_empty() { u.name = n }
        if let Some(p) = hashed { u.pass = p }
        let u = u.clone();
        // đổi mật khẩu: đăng xuất mọi phiên khác
        if !new_pw.is_empty() {
            let keep = bearer(&h).or_else(|| cookie(&h, "odws")).map(|t| sha_hex(&t)).unwrap_or_default();
            d.sessions.retain(|x| x.user != u.id || x.hash == keep);
        }
        u
    };
    r.ws_save();
    Json(user_view(&u)).into_response()
}

// ---------- lời mời, người dùng (quản trị) ----------

/// Quản trị: người dùng quản trị, hoặc token quản trị của máy chủ.
fn ws_admin(r: &Relay, h: &HeaderMap, write: bool) -> Result<String, Response> {
    if r.is_admin(h) { return Ok(String::new()) }
    let me = r.me(h, write)?;
    if me.user.admin { Ok(me.user.id) } else { Err(err(StatusCode::FORBIDDEN, "Chỉ quản trị làm được việc này.")) }
}

fn invite_view(r: &Relay, h: &HeaderMap, i: &Invite) -> Value {
    json!({ "code": i.code, "email": i.email, "admin": i.admin, "createdMs": i.created_ms, "expiresMs": i.expires_ms,
        "url": format!("{}/ws?invite={}", r.base(h), i.code) })
}

async fn invite_info(State(r): State<Arc<Relay>>, Path(code): Path<String>) -> Response {
    let d = r.ws.data.lock().unwrap();
    match d.invites.iter().find(|i| eq_ct(&i.code, &code) && i.expires_ms > now_ms()) {
        Some(i) => Json(json!({ "valid": true, "email": i.email })).into_response(),
        None => err(StatusCode::NOT_FOUND, "Link mời không đúng hoặc đã hết hạn."),
    }
}

async fn invites_list(State(r): State<Arc<Relay>>, h: HeaderMap) -> Response {
    if let Err(e) = ws_admin(&r, &h, false) { return e }
    let now = now_ms();
    let list: Vec<Value> = r.ws.data.lock().unwrap().invites.iter().filter(|i| i.expires_ms > now).map(|i| invite_view(&r, &h, i)).collect();
    Json(list).into_response()
}

async fn invites_create(State(r): State<Arc<Relay>>, h: HeaderMap, body: Bytes) -> Response {
    let by = match ws_admin(&r, &h, true) { Ok(b) => b, Err(e) => return e };
    let v = body_json(&body);
    let email = match s(&v, "email").trim() { "" => None, e => match norm_email(e) { Some(e) => Some(e), None => return err(StatusCode::BAD_REQUEST, "Email không hợp lệ.") } };
    if let Some(e) = &email { if r.ws.data.lock().unwrap().users.iter().any(|u| &u.email == e) { return err(StatusCode::CONFLICT, "Email này đã có tài khoản.") } }
    let now = now_ms();
    let inv = Invite { code: rhex(12), email, admin: v.get("admin").and_then(Value::as_bool).unwrap_or(false), by, created_ms: now, expires_ms: now + INVITE_MS };
    r.ws.data.lock().unwrap().invites.push(inv.clone());
    r.ws_save();
    (StatusCode::CREATED, Json(invite_view(&r, &h, &inv))).into_response()
}

async fn invites_delete(State(r): State<Arc<Relay>>, h: HeaderMap, Path(code): Path<String>) -> Response {
    if let Err(e) = ws_admin(&r, &h, true) { return e }
    r.ws.data.lock().unwrap().invites.retain(|i| i.code != code);
    r.ws_save();
    StatusCode::NO_CONTENT.into_response()
}

/// Ai đăng nhập cũng xem được danh sách (để chia sẻ theo email); quản trị thấy thêm trạng thái.
async fn users_list(State(r): State<Arc<Relay>>, h: HeaderMap) -> Response {
    let admin = r.is_admin(&h);
    let me = if admin { None } else { match r.me(&h, false) { Ok(m) => Some(m.user), Err(e) => return e } };
    let full = admin || me.as_ref().is_some_and(|u| u.admin);
    let d = r.ws.data.lock().unwrap();
    let list: Vec<Value> = d.users.iter().map(|u| {
        let mut v = user_view(u);
        if full { v["disabled"] = json!(u.disabled); v["createdMs"] = json!(u.created_ms); v["lastMs"] = json!(u.last_ms); }
        v
    }).collect();
    Json(list).into_response()
}

async fn users_patch(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, body: Bytes) -> Response {
    let by = match ws_admin(&r, &h, true) { Ok(b) => b, Err(e) => return e };
    let v = body_json(&body);
    let reset = v.get("resetPassword").and_then(Value::as_bool).unwrap_or(false);
    let temp = reset.then(|| rid(12));
    let hashed = temp.as_deref().map(hash_pass);
    let out = {
        let mut d = r.ws.data.lock().unwrap();
        let admins = d.users.iter().filter(|u| u.admin && !u.disabled).count();
        let Some(u) = d.users.iter_mut().find(|u| u.id == id) else { return err(StatusCode::NOT_FOUND, "Không có người dùng này.") };
        let demote = v.get("admin").and_then(Value::as_bool) == Some(false) || v.get("disabled").and_then(Value::as_bool) == Some(true);
        if demote && u.admin && admins <= 1 { return err(StatusCode::CONFLICT, "Phải còn ít nhất một quản trị.") }
        if u.id == by && v.get("disabled").and_then(Value::as_bool) == Some(true) { return err(StatusCode::CONFLICT, "Không tự khoá chính mình được.") }
        if let Some(b) = v.get("admin").and_then(Value::as_bool) { u.admin = b }
        if let Some(b) = v.get("disabled").and_then(Value::as_bool) { u.disabled = b }
        let n = clean(s(&v, "name"), 80);
        if !n.is_empty() { u.name = n }
        if let Some(p) = hashed { u.pass = p }
        let u = u.clone();
        if reset || u.disabled { d.sessions.retain(|x| x.user != u.id) }
        u
    };
    r.ws_save();
    let mut v = user_view(&out);
    v["disabled"] = json!(out.disabled);
    if let Some(t) = temp { v["tempPassword"] = json!(t) }
    Json(v).into_response()
}

async fn users_delete(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>) -> Response {
    let by = match ws_admin(&r, &h, true) { Ok(b) => b, Err(e) => return e };
    if id == by { return err(StatusCode::CONFLICT, "Không tự xoá chính mình được.") }
    {
        let mut d = r.ws.data.lock().unwrap();
        let Some(u) = d.users.iter().find(|u| u.id == id).cloned() else { return err(StatusCode::NOT_FOUND, "Không có người dùng này.") };
        if u.admin && d.users.iter().filter(|x| x.admin).count() <= 1 { return err(StatusCode::CONFLICT, "Phải còn ít nhất một quản trị.") }
        // bộ slide/thư mục của người bị xoá chuyển cho người xoá (hoặc quản trị đầu tiên)
        let heir = if by.is_empty() { d.users.iter().find(|x| x.admin && x.id != id).map(|x| x.id.clone()).unwrap_or_default() } else { by.clone() };
        for k in d.decks.iter_mut().filter(|k| k.owner == id) { k.owner = heir.clone() }
        for f in d.folders.iter_mut().filter(|f| f.owner == id) { f.owner = heir.clone() }
        for k in d.decks.iter_mut() { k.members.remove(&u.email); }
        for f in d.folders.iter_mut() { f.members.remove(&u.email); }
        d.sessions.retain(|x| x.user != id);
        d.users.retain(|x| x.id != id);
    }
    // kho maket riêng đi theo tài khoản
    let _ = std::fs::remove_dir_all(r.maket_dir(&id));
    r.ws_save();
    StatusCode::NO_CONTENT.into_response()
}

// ---------- thư mục ----------

fn members_from(v: &Value) -> Result<Option<BTreeMap<String, Role>>, Response> {
    let Some(arr) = v.get("members") else { return Ok(None) };
    let Some(arr) = arr.as_array() else { return Err(err(StatusCode::BAD_REQUEST, "members phải là danh sách.")) };
    let mut m = BTreeMap::new();
    for x in arr.iter().take(500) {
        let Some(e) = norm_email(s(x, "email")) else { return Err(err(StatusCode::BAD_REQUEST, &format!("Email không hợp lệ: {}", s(x, "email")))) };
        let Some(role) = Role::parse(s(x, "role")) else { return Err(err(StatusCode::BAD_REQUEST, "Quyền phải là view hoặc edit.")) };
        m.insert(e, role);
    }
    Ok(Some(m))
}

fn folder_view(d: &Data, f: &Folder, role: Role) -> Value {
    json!({ "id": f.id, "name": f.name, "owner": Relay::name_of(d, &f.owner), "role": role.name(), "createdMs": f.created_ms,
        "decks": d.decks.iter().filter(|k| k.folder.as_deref() == Some(&f.id) && k.deleted_ms.is_none()).count(),
        "members": f.members.iter().map(|(e, r)| json!({ "email": e, "role": r.name(), "name": d.users.iter().find(|u| &u.email == e).map(|u| u.name.clone()), "hasAccount": d.users.iter().any(|u| &u.email == e) })).collect::<Vec<_>>() })
}

async fn folders_list(State(r): State<Arc<Relay>>, h: HeaderMap) -> Response {
    let me = match r.me(&h, false) { Ok(m) => m.user, Err(e) => return e };
    let d = r.ws.data.lock().unwrap();
    let mut list: Vec<(String, Value)> = d.folders.iter().filter_map(|f| Relay::folder_role(f, &me).map(|role| (f.name.to_lowercase(), folder_view(&d, f, role)))).collect();
    list.sort_by(|a, b| a.0.cmp(&b.0));
    Json(list.into_iter().map(|x| x.1).collect::<Vec<_>>()).into_response()
}

async fn folders_create(State(r): State<Arc<Relay>>, h: HeaderMap, body: Bytes) -> Response {
    let me = match r.me(&h, true) { Ok(m) => m.user, Err(e) => return e };
    let v = body_json(&body);
    let name = clean(s(&v, "name"), 80);
    if name.is_empty() { return err(StatusCode::BAD_REQUEST, "Cần tên thư mục.") }
    let members = match members_from(&v) { Ok(m) => m.unwrap_or_default(), Err(e) => return e };
    let f = Folder { id: rid(10), name, owner: me.id.clone(), members, created_ms: now_ms() };
    let out = { let mut d = r.ws.data.lock().unwrap(); d.folders.push(f.clone()); folder_view(&d, &f, Role::Owner) };
    r.ws_save();
    (StatusCode::CREATED, Json(out)).into_response()
}

async fn folders_patch(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, body: Bytes) -> Response {
    let me = match r.me(&h, true) { Ok(m) => m.user, Err(e) => return e };
    let v = body_json(&body);
    let members = match members_from(&v) { Ok(m) => m, Err(e) => return e };
    let out = {
        let mut d = r.ws.data.lock().unwrap();
        let Some(f) = d.folders.iter_mut().find(|f| f.id == id) else { return err(StatusCode::NOT_FOUND, "Không có thư mục này.") };
        let Some(role) = Relay::folder_role(f, &me) else { return err(StatusCode::NOT_FOUND, "Không có thư mục này.") };
        if role < Role::Owner { return err(StatusCode::FORBIDDEN, "Chỉ chủ thư mục đổi được tên và thành viên.") }
        let n = clean(s(&v, "name"), 80);
        if !n.is_empty() { f.name = n }
        if let Some(m) = members { f.members = m }
        let f = f.clone();
        folder_view(&d, &f, role)
    };
    r.ws_save();
    Json(out).into_response()
}

async fn folders_delete(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>) -> Response {
    let me = match r.me(&h, true) { Ok(m) => m.user, Err(e) => return e };
    {
        let mut d = r.ws.data.lock().unwrap();
        let Some(f) = d.folders.iter().find(|f| f.id == id) else { return err(StatusCode::NOT_FOUND, "Không có thư mục này.") };
        if Relay::folder_role(f, &me) != Some(Role::Owner) { return err(StatusCode::FORBIDDEN, "Chỉ chủ thư mục xoá được.") }
        // bộ slide trong thư mục ra ngoài, giữ nguyên chủ (thêm quyền thư mục cũ vào bộ để không ai mất quyền)
        let fm = f.members.clone();
        for k in d.decks.iter_mut().filter(|k| k.folder.as_deref() == Some(&id)) {
            k.folder = None;
            for (e, role) in &fm { let cur = k.members.get(e).copied(); k.members.insert(e.clone(), cur.max(Some(*role)).unwrap_or(*role)); }
        }
        d.folders.retain(|f| f.id != id);
    }
    r.ws_save();
    StatusCode::NO_CONTENT.into_response()
}

// ---------- bộ slide ----------

async fn decks_list(State(r): State<Arc<Relay>>, h: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    let me = match r.me(&h, false) { Ok(m) => m.user, Err(e) => return e };
    let trash = q.get("trash").is_some_and(|v| v == "1");
    let folder = q.get("folder").cloned();
    let needle = q.get("q").map(|s| s.to_lowercase()).unwrap_or_default();
    let d = r.ws.data.lock().unwrap();
    let mut list: Vec<&Deck> = d.decks.iter().filter(|k| k.deleted_ms.is_some() == trash)
        .filter(|k| match folder.as_deref() { None => true, Some("") | Some("root") => k.folder.is_none(), Some(f) => k.folder.as_deref() == Some(f) })
        .filter(|k| needle.is_empty() || k.title.to_lowercase().contains(&needle)).collect();
    list.sort_by_key(|k| -k.updated_ms);
    let out: Vec<Value> = list.into_iter().filter_map(|k| {
        let role = Relay::role_in(&d, &me, k)?;
        // thùng rác: chỉ chủ thấy
        if trash && role < Role::Owner { return None }
        Some(r.deck_view(&d, k, role, false))
    }).collect();
    Json(out).into_response()
}

fn q_u32(q: &HashMap<String, String>, k: &str) -> Option<u32> { q.get(k).and_then(|s| s.parse().ok()) }

async fn decks_create(State(r): State<Arc<Relay>>, h: HeaderMap, Query(q): Query<HashMap<String, String>>, body: Bytes) -> Response {
    let me = match r.me(&h, true) { Ok(m) => m.user, Err(e) => return e };
    if !is_zip(&body) { return err(StatusCode::BAD_REQUEST, "Cần gói slide dạng .zip.") }
    let title = { let t = clean(q.get("title").map(String::as_str).unwrap_or(""), 120); if t.is_empty() { "Bộ slide chưa đặt tên".to_string() } else { t } };
    let folder = q.get("folder").filter(|f| !f.is_empty()).cloned();
    if let Some(f) = &folder {
        let d = r.ws.data.lock().unwrap();
        let ok = d.folders.iter().find(|x| &x.id == f).and_then(|x| Relay::folder_role(x, &me)).is_some_and(|ro| ro >= Role::Edit);
        if !ok { return err(StatusCode::FORBIDDEN, "Bạn không có quyền thêm vào thư mục này.") }
    }
    let now = now_ms();
    let id = rid(10);
    if r.write_version(&id, 1, &body).is_err() { return err(StatusCode::INTERNAL_SERVER_ERROR, "Không ghi được file.") }
    let deck = Deck { id: id.clone(), title, owner: me.id.clone(), folder, members: BTreeMap::new(),
        versions: vec![Version { n: 1, bytes: body.len() as u64, by: me.id.clone(), at_ms: now, note: clean(q.get("note").map(String::as_str).unwrap_or(""), 200), preview: false, slides: q_u32(&q, "slides").unwrap_or(0) }],
        created_ms: now, updated_ms: now, deleted_ms: None };
    let out = { let mut d = r.ws.data.lock().unwrap(); d.decks.push(deck.clone()); r.deck_view(&d, &deck, Role::Owner, true) };
    r.ws_save();
    (StatusCode::CREATED, Json(out)).into_response()
}

async fn deck_get(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>) -> Response {
    let me = match r.me(&h, false) { Ok(m) => m.user, Err(e) => return e };
    let (deck, role) = match r.deck_for(&me, &id, Role::View) { Ok(x) => x, Err(e) => return e };
    let d = r.ws.data.lock().unwrap();
    Json(r.deck_view(&d, &deck, role, true)).into_response()
}

async fn deck_patch(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, body: Bytes) -> Response {
    let me = match r.me(&h, true) { Ok(m) => m.user, Err(e) => return e };
    let v = body_json(&body);
    let (_, role) = match r.deck_for(&me, &id, Role::Edit) { Ok(x) => x, Err(e) => return e };
    let members = match members_from(&v) { Ok(m) => m, Err(e) => return e };
    if (members.is_some() || v.get("folder").is_some() || v.get("deleted").is_some()) && role < Role::Owner {
        return err(StatusCode::FORBIDDEN, "Chỉ chủ bộ slide đổi được quyền, thư mục hoặc khôi phục.");
    }
    let out = {
        let mut d = r.ws.data.lock().unwrap();
        if let Some(fv) = v.get("folder") {
            if let Some(f) = fv.as_str().filter(|f| !f.is_empty()) {
                let ok = d.folders.iter().find(|x| x.id == f).and_then(|x| Relay::folder_role(x, &me)).is_some_and(|ro| ro >= Role::Edit);
                if !ok { return err(StatusCode::FORBIDDEN, "Bạn không có quyền thêm vào thư mục này.") }
            }
        }
        let Some(k) = d.decks.iter_mut().find(|k| k.id == id) else { return err(StatusCode::NOT_FOUND, "Không có bộ slide này.") };
        let t = clean(s(&v, "title"), 120);
        if !t.is_empty() { k.title = t }
        if let Some(m) = members { k.members = m }
        if let Some(fv) = v.get("folder") { k.folder = fv.as_str().filter(|f| !f.is_empty()).map(String::from) }
        if v.get("deleted").and_then(Value::as_bool) == Some(false) { k.deleted_ms = None }
        let k = k.clone();
        let role = Relay::role_in(&d, &me, &k).unwrap_or(role);
        r.deck_view(&d, &k, role, true)
    };
    r.ws_save();
    Json(out).into_response()
}

/// Lần đầu: vào thùng rác. Đã ở thùng rác: xoá hẳn (kèm file và bình luận).
async fn deck_delete(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>) -> Response {
    let me = match r.me(&h, true) { Ok(m) => m.user, Err(e) => return e };
    let (deck, _) = match r.deck_for(&me, &id, Role::Owner) { Ok(x) => x, Err(e) => return e };
    let purged = {
        let mut d = r.ws.data.lock().unwrap();
        if deck.deleted_ms.is_some() {
            d.decks.retain(|k| k.id != id);
            d.comments.retain(|c| c.deck != id);
            true
        } else {
            if let Some(k) = d.decks.iter_mut().find(|k| k.id == id) { k.deleted_ms = Some(now_ms()) }
            false
        }
    };
    if purged { let _ = std::fs::remove_dir_all(r.deck_dir(&id)); r.ws.presence.lock().unwrap().remove(&id); }
    r.ws_save();
    Json(json!({ "purged": purged })).into_response()
}

async fn deck_file(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, Query(q): Query<HashMap<String, String>>) -> Response {
    let me = match r.me(&h, false) { Ok(m) => m.user, Err(e) => return e };
    let (deck, _) = match r.deck_for(&me, &id, Role::View) { Ok(x) => x, Err(e) => return e };
    let n = q_u32(&q, "v").unwrap_or(deck.version());
    if !deck.versions.iter().any(|x| x.n == n) { return err(StatusCode::NOT_FOUND, "Không có phiên bản này.") }
    let Ok(bytes) = tokio::fs::read(r.deck_dir(&id).join(format!("v{n}.zip"))).await else { return err(StatusCode::NOT_FOUND, "Thiếu file của phiên bản này.") };
    let fname: String = deck.title.chars().map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' { c } else { '_' }).collect();
    let fname = format!("{} v{n}.zip", fname.trim());
    let mut res = bytes.into_response();
    let hs = res.headers_mut();
    hs.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/zip"));
    hs.insert("x-od-version", HeaderValue::from(n));
    let enc: String = fname.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
    if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"deck-v{n}.zip\"; filename*=UTF-8''{enc}")) { hs.insert(header::CONTENT_DISPOSITION, v); }
    res
}

/// Lưu phiên bản mới; `base` = phiên bản người sửa bắt đầu từ đó.
async fn deck_put(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, Query(q): Query<HashMap<String, String>>, body: Bytes) -> Response {
    let me = match r.me(&h, true) { Ok(m) => m.user, Err(e) => return e };
    if !is_zip(&body) { return err(StatusCode::BAD_REQUEST, "Cần gói slide dạng .zip.") }
    let (deck, _) = match r.deck_for(&me, &id, Role::Edit) { Ok(x) => x, Err(e) => return e };
    if deck.deleted_ms.is_some() { return err(StatusCode::CONFLICT, "Bộ slide đang ở thùng rác.") }
    let force = q.get("force").is_some_and(|v| v == "1");
    let base = q_u32(&q, "base");
    if !force && base != Some(deck.version()) {
        let d = r.ws.data.lock().unwrap();
        let last = deck.latest();
        return (StatusCode::CONFLICT, Json(json!({ "error": "Đã có phiên bản mới hơn.", "conflict": true, "version": deck.version(),
            "by": last.map(|x| Relay::name_of(&d, &x.by)), "atMs": last.map(|x| x.at_ms) }))).into_response();
    }
    let n = deck.version() + 1;
    if r.write_version(&id, n, &body).is_err() { return err(StatusCode::INTERNAL_SERVER_ERROR, "Không ghi được file.") }
    let out = {
        let mut d = r.ws.data.lock().unwrap();
        let Some(k) = d.decks.iter_mut().find(|k| k.id == id) else { return err(StatusCode::NOT_FOUND, "Không có bộ slide này.") };
        // hai người lưu gần như cùng lúc: người sau bị từ chối
        if k.version() + 1 != n { let _ = std::fs::remove_file(r.deck_dir(&id).join(format!("v{n}.zip"))); return err(StatusCode::CONFLICT, "Vừa có người lưu trước, hãy thử lại.") }
        let now = now_ms();
        k.versions.push(Version { n, bytes: body.len() as u64, by: me.id.clone(), at_ms: now, note: clean(q.get("note").map(String::as_str).unwrap_or(""), 200), preview: false, slides: q_u32(&q, "slides").unwrap_or(0) });
        k.updated_ms = now;
        let t = clean(q.get("title").map(String::as_str).unwrap_or(""), 120);
        if !t.is_empty() { k.title = t }
        r.prune(k);
        let k = k.clone();
        let role = Relay::role_in(&d, &me, &k).unwrap_or(Role::Edit);
        r.deck_view(&d, &k, role, true)
    };
    r.ws_save();
    Json(out).into_response()
}

async fn deck_preview_put(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, Query(q): Query<HashMap<String, String>>, body: Bytes) -> Response {
    let me = match r.me(&h, true) { Ok(m) => m.user, Err(e) => return e };
    let (deck, _) = match r.deck_for(&me, &id, Role::Edit) { Ok(x) => x, Err(e) => return e };
    let n = q_u32(&q, "v").unwrap_or(deck.version());
    if !deck.versions.iter().any(|x| x.n == n) { return err(StatusCode::NOT_FOUND, "Không có phiên bản này.") }
    let dir = r.deck_dir(&id);
    let _ = std::fs::create_dir_all(&dir);
    if std::fs::write(dir.join(format!("v{n}.html")), &body).is_err() { return err(StatusCode::INTERNAL_SERVER_ERROR, "Không ghi được file.") }
    {
        let mut d = r.ws.data.lock().unwrap();
        if let Some(v) = d.decks.iter_mut().find(|k| k.id == id).and_then(|k| k.versions.iter_mut().find(|x| x.n == n)) { v.preview = true }
    }
    r.ws_save();
    StatusCode::NO_CONTENT.into_response()
}

/// Trang xem trước trên web. Chạy trong sandbox (CSP) để script trong slide không đụng được phiên đăng nhập.
async fn preview(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, Query(q): Query<HashMap<String, String>>) -> Response {
    let me = match r.me(&h, false) { Ok(m) => m.user, Err(_) => return Redirect::to(&format!("/ws?next=/ws/d/{id}")).into_response() };
    let (deck, _) = match r.deck_for(&me, &id, Role::View) { Ok(x) => x, Err(_) => return crate::page(StatusCode::NOT_FOUND, "Không xem được", "Bộ slide không tồn tại hoặc bạn chưa được chia sẻ.", false) };
    let n = q_u32(&q, "v").or_else(|| deck.versions.iter().rev().find(|x| x.preview).map(|x| x.n)).unwrap_or(0);
    let Ok(html) = tokio::fs::read(r.deck_dir(&id).join(format!("v{n}.html"))).await else {
        return crate::page(StatusCode::NOT_FOUND, "Chưa có bản xem trước", "Phiên bản này chưa có bản xem trên web. Hãy mở bằng app OpenDeck.", false);
    };
    let mut res = html.into_response();
    let hs = res.headers_mut();
    hs.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"));
    hs.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-cache"));
    hs.insert("content-security-policy", HeaderValue::from_static("sandbox allow-scripts allow-popups allow-forms allow-modals"));
    hs.insert("x-frame-options", HeaderValue::from_static("SAMEORIGIN"));
    res
}

async fn deck_restore(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, Query(q): Query<HashMap<String, String>>) -> Response {
    let me = match r.me(&h, true) { Ok(m) => m.user, Err(e) => return e };
    let (deck, _) = match r.deck_for(&me, &id, Role::Edit) { Ok(x) => x, Err(e) => return e };
    let Some(src) = q_u32(&q, "v").and_then(|n| deck.versions.iter().find(|x| x.n == n)).cloned() else { return err(StatusCode::NOT_FOUND, "Không có phiên bản này.") };
    let dir = r.deck_dir(&id);
    let Ok(bytes) = std::fs::read(dir.join(format!("v{}.zip", src.n))) else { return err(StatusCode::NOT_FOUND, "Thiếu file của phiên bản này.") };
    let n = deck.version() + 1;
    if r.write_version(&id, n, &bytes).is_err() { return err(StatusCode::INTERNAL_SERVER_ERROR, "Không ghi được file.") }
    let preview = std::fs::copy(dir.join(format!("v{}.html", src.n)), dir.join(format!("v{n}.html"))).is_ok();
    let out = {
        let mut d = r.ws.data.lock().unwrap();
        let Some(k) = d.decks.iter_mut().find(|k| k.id == id) else { return err(StatusCode::NOT_FOUND, "Không có bộ slide này.") };
        let now = now_ms();
        k.versions.push(Version { n, bytes: src.bytes, by: me.id.clone(), at_ms: now, note: format!("Khôi phục từ phiên bản {}", src.n), preview, slides: src.slides });
        k.updated_ms = now;
        r.prune(k);
        let k = k.clone();
        let role = Relay::role_in(&d, &me, &k).unwrap_or(Role::Edit);
        r.deck_view(&d, &k, role, true)
    };
    r.ws_save();
    Json(out).into_response()
}

/// Tạo bản sao (của tôi) từ phiên bản mới nhất.
async fn deck_copy(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, Query(q): Query<HashMap<String, String>>) -> Response {
    let me = match r.me(&h, true) { Ok(m) => m.user, Err(e) => return e };
    let (deck, _) = match r.deck_for(&me, &id, Role::View) { Ok(x) => x, Err(e) => return e };
    let Some(src) = deck.latest().cloned() else { return err(StatusCode::NOT_FOUND, "Bộ slide trống.") };
    let from = r.deck_dir(&id);
    let Ok(bytes) = std::fs::read(from.join(format!("v{}.zip", src.n))) else { return err(StatusCode::NOT_FOUND, "Thiếu file.") };
    let nid = rid(10);
    if r.write_version(&nid, 1, &bytes).is_err() { return err(StatusCode::INTERNAL_SERVER_ERROR, "Không ghi được file.") }
    let preview = std::fs::copy(from.join(format!("v{}.html", src.n)), r.deck_dir(&nid).join("v1.html")).is_ok();
    let now = now_ms();
    let title = { let t = clean(q.get("title").map(String::as_str).unwrap_or(""), 120); if t.is_empty() { format!("{} (bản sao)", deck.title) } else { t } };
    let copy = Deck { id: nid, title, owner: me.id.clone(), folder: None, members: BTreeMap::new(),
        versions: vec![Version { n: 1, bytes: src.bytes, by: me.id.clone(), at_ms: now, note: format!("Sao từ \"{}\" v{}", deck.title, src.n), preview, slides: src.slides }],
        created_ms: now, updated_ms: now, deleted_ms: None };
    let out = { let mut d = r.ws.data.lock().unwrap(); d.decks.push(copy.clone()); r.deck_view(&d, &copy, Role::Owner, true) };
    r.ws_save();
    (StatusCode::CREATED, Json(out)).into_response()
}

// ---------- bình luận ----------

fn comment_view(d: &Data, c: &Comment, me: &User, role: Role) -> Value {
    json!({ "id": c.id, "slide": c.slide, "parent": c.parent, "by": Relay::name_of(d, &c.by), "text": c.text, "atMs": c.at_ms,
        "version": c.version, "resolved": c.resolved, "mine": c.by == me.id, "canDelete": c.by == me.id || role == Role::Owner })
}

async fn comments_list(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, Query(q): Query<HashMap<String, String>>) -> Response {
    let me = match r.me(&h, false) { Ok(m) => m.user, Err(e) => return e };
    let (_, role) = match r.deck_for(&me, &id, Role::View) { Ok(x) => x, Err(e) => return e };
    let slide = q_u32(&q, "slide");
    let d = r.ws.data.lock().unwrap();
    let list: Vec<Value> = d.comments.iter().filter(|c| c.deck == id && slide.is_none_or(|s| c.slide == s)).map(|c| comment_view(&d, c, &me, role)).collect();
    Json(list).into_response()
}

/// Ai xem được cũng bình luận được (như "người bình luận" của Google Slides).
async fn comments_create(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, body: Bytes) -> Response {
    let me = match r.me(&h, true) { Ok(m) => m.user, Err(e) => return e };
    let (deck, role) = match r.deck_for(&me, &id, Role::View) { Ok(x) => x, Err(e) => return e };
    let v = body_json(&body);
    let text: String = v.get("text").and_then(Value::as_str).unwrap_or("").trim().chars().take(4000).collect();
    if text.is_empty() { return err(StatusCode::BAD_REQUEST, "Bình luận trống.") }
    let out = {
        let mut d = r.ws.data.lock().unwrap();
        let parent = v.get("parent").and_then(Value::as_str).map(String::from);
        let slide = match &parent {
            Some(p) => match d.comments.iter().find(|c| &c.id == p && c.deck == id) { Some(c) => c.slide, None => return err(StatusCode::NOT_FOUND, "Không có bình luận gốc.") },
            None => v.get("slide").and_then(Value::as_u64).unwrap_or(0) as u32,
        };
        let c = Comment { id: rid(10), deck: id.clone(), slide, parent, by: me.id.clone(), text, at_ms: now_ms(), version: deck.version(), resolved: false };
        d.comments.push(c.clone());
        comment_view(&d, &c, &me, role)
    };
    r.ws_save();
    (StatusCode::CREATED, Json(out)).into_response()
}

fn comment_for(r: &Relay, me: &User, cid: &str) -> Result<(Comment, Role), Response> {
    let deck_id = r.ws.data.lock().unwrap().comments.iter().find(|c| c.id == cid).map(|c| c.deck.clone());
    let Some(did) = deck_id else { return Err(err(StatusCode::NOT_FOUND, "Không có bình luận này.")) };
    let (_, role) = r.deck_for(me, &did, Role::View)?;
    let c = r.ws.data.lock().unwrap().comments.iter().find(|c| c.id == cid).cloned();
    c.map(|c| (c, role)).ok_or_else(|| err(StatusCode::NOT_FOUND, "Không có bình luận này."))
}

async fn comment_patch(State(r): State<Arc<Relay>>, h: HeaderMap, Path(cid): Path<String>, body: Bytes) -> Response {
    let me = match r.me(&h, true) { Ok(m) => m.user, Err(e) => return e };
    let (c, role) = match comment_for(&r, &me, &cid) { Ok(x) => x, Err(e) => return e };
    let v = body_json(&body);
    let text: String = v.get("text").and_then(Value::as_str).unwrap_or("").trim().chars().take(4000).collect();
    if !text.is_empty() && c.by != me.id { return err(StatusCode::FORBIDDEN, "Chỉ người viết sửa được bình luận.") }
    // đánh dấu xong: người viết hoặc người có quyền sửa
    if v.get("resolved").is_some() && c.by != me.id && role < Role::Edit { return err(StatusCode::FORBIDDEN, "Cần quyền sửa để đánh dấu xong.") }
    let out = {
        let mut d = r.ws.data.lock().unwrap();
        let Some(x) = d.comments.iter_mut().find(|x| x.id == cid) else { return err(StatusCode::NOT_FOUND, "Không có bình luận này.") };
        if !text.is_empty() { x.text = text }
        if let Some(b) = v.get("resolved").and_then(Value::as_bool) { x.resolved = b }
        let x = x.clone();
        comment_view(&d, &x, &me, role)
    };
    r.ws_save();
    Json(out).into_response()
}

async fn comment_delete(State(r): State<Arc<Relay>>, h: HeaderMap, Path(cid): Path<String>) -> Response {
    let me = match r.me(&h, true) { Ok(m) => m.user, Err(e) => return e };
    let (c, role) = match comment_for(&r, &me, &cid) { Ok(x) => x, Err(e) => return e };
    if c.by != me.id && role < Role::Owner { return err(StatusCode::FORBIDDEN, "Chỉ người viết hoặc chủ bộ slide xoá được.") }
    r.ws.data.lock().unwrap().comments.retain(|x| x.id != cid && x.parent.as_deref() != Some(&cid));
    r.ws_save();
    StatusCode::NO_CONTENT.into_response()
}

// ---------- ai đang mở ----------

/// App/web gọi mỗi ~30 giây khi đang mở bộ slide; trả về những người khác đang mở.
async fn presence(State(r): State<Arc<Relay>>, h: HeaderMap, Path(id): Path<String>, body: Bytes) -> Response {
    let me = match r.me(&h, true) { Ok(m) => m.user, Err(e) => return e };
    let (deck, _) = match r.deck_for(&me, &id, Role::View) { Ok(x) => x, Err(e) => return e };
    let v = body_json(&body);
    let now = now_ms();
    {
        let mut p = r.ws.presence.lock().unwrap();
        let m = p.entry(id.clone()).or_default();
        if v.get("leave").and_then(Value::as_bool) == Some(true) { m.remove(&me.id); }
        else { m.insert(me.id.clone(), Seen { at: now, editing: v.get("editing").and_then(Value::as_bool).unwrap_or(false), slide: v.get("slide").and_then(Value::as_u64).unwrap_or(0) as u32 }); }
        m.retain(|_, s| now - s.at < PRESENCE_MS);
    }
    let d = r.ws.data.lock().unwrap();
    let others: Vec<Value> = r.ws.presence.lock().unwrap().get(&id).map(|m| m.iter().filter(|(u, _)| **u != me.id)
        .map(|(u, s)| { let mut x = Relay::name_of(&d, u); x["editing"] = json!(s.editing); x["slide"] = json!(s.slide); x }).collect()).unwrap_or_default();
    Json(json!({ "version": deck.version(), "others": others })).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pass_roundtrip() {
        std::env::set_var("RELAY_WS_PBKDF2_ROUNDS", "1000");
        let h = hash_pass("mật khẩu dài");
        assert!(h.starts_with("pbkdf2$1000$"));
        assert!(check_pass(&h, "mật khẩu dài"));
        assert!(!check_pass(&h, "mat khau dai"));
        assert!(!check_pass("rác", "x"));
    }

    #[test]
    fn email_norm() {
        assert_eq!(norm_email("  An@Example.COM ").as_deref(), Some("an@example.com"));
        assert!(norm_email("khong-co-a-cong").is_none());
        assert!(norm_email("a@b").is_none());
        assert!(norm_email("a b@c.vn").is_none());
    }

    #[test]
    fn role_order() { assert!(Role::Owner > Role::Edit && Role::Edit > Role::View); assert_eq!(Some(Role::View).max(Some(Role::Edit)), Some(Role::Edit)); }
}
