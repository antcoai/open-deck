//! Client của workspace đám mây (`/api/ws/*` trên máy chủ OpenDeck): đăng nhập email + mật khẩu,
//! danh sách thư mục / bộ slide, tải về, lưu phiên bản mới (có phát hiện xung đột), bình luận, ai đang mở.

use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Duration;

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct WsUser {
    pub id: String,
    pub email: String,
    pub name: String,
    pub admin: bool,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Person {
    pub id: String,
    pub name: String,
    pub email: String,
    pub editing: bool,
    pub slide: u32,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Member {
    pub email: String,
    pub role: String,
    pub name: Option<String>,
    pub has_account: bool,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct VersionInfo {
    pub n: u32,
    pub bytes: u64,
    pub by: Person,
    pub at_ms: i64,
    pub note: String,
    pub preview: bool,
    pub slides: u32,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct CloudDeck {
    pub id: String,
    pub title: String,
    pub owner: Person,
    pub folder: Option<String>,
    /// owner / edit / view
    pub role: String,
    pub version: u32,
    pub bytes: u64,
    pub slides: u32,
    pub updated_ms: i64,
    pub updated_by: Option<Person>,
    pub deleted_ms: Option<i64>,
    pub open_comments: u32,
    pub presence: Vec<Person>,
    pub preview: bool,
    pub preview_url: String,
    pub members: Vec<Member>,
    pub versions: Vec<VersionInfo>,
}

impl CloudDeck {
    pub fn can_edit(&self) -> bool { self.role == "owner" || self.role == "edit" }
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub owner: Person,
    pub role: String,
    pub decks: u32,
    pub members: Vec<Member>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct CommentInfo {
    pub id: String,
    pub slide: u32,
    pub parent: Option<String>,
    pub by: Person,
    pub text: String,
    pub at_ms: i64,
    pub version: u32,
    pub resolved: bool,
    pub mine: bool,
    pub can_delete: bool,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Presence {
    pub version: u32,
    pub others: Vec<Person>,
}

/// Một mẫu trong kho maket riêng trên máy chủ.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct MaketEntry {
    pub id: String,
    pub updated_ms: i64,
    pub deleted: bool,
}

/// Lỗi khi gọi máy chủ.
#[derive(Debug, Clone, PartialEq)]
pub enum CloudError {
    /// phiên hết hạn / chưa đăng nhập
    Auth(String),
    /// có người lưu phiên bản mới hơn
    Conflict { version: u32, by: String },
    Other(String),
}

impl std::fmt::Display for CloudError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CloudError::Auth(m) | CloudError::Other(m) => f.write_str(m),
            CloudError::Conflict { version, by } => write!(f, "{by} vừa lưu phiên bản {version}, mới hơn bản bạn đang sửa."),
        }
    }
}

type R<T> = Result<T, CloudError>;

/// Phiên làm việc với máy chủ.
#[derive(Debug, Clone)]
pub struct Cloud {
    pub server: String,
    pub token: String,
    http: reqwest::Client,
    big: reqwest::Client,
}

fn net(e: reqwest::Error) -> CloudError { CloudError::Other(if e.is_timeout() { "Máy chủ không trả lời kịp.".into() } else { format!("Không nối được máy chủ: {e}") }) }

async fn check(r: reqwest::Result<reqwest::Response>) -> R<reqwest::Response> {
    let r = r.map_err(net)?;
    let st = r.status();
    if st.is_success() { return Ok(r) }
    let v: Value = r.json().await.unwrap_or(Value::Null);
    let msg = v.get("error").and_then(Value::as_str).map(String::from).unwrap_or_else(|| format!("Máy chủ báo lỗi {st}"));
    Err(match st.as_u16() {
        401 => CloudError::Auth(msg),
        409 if v.get("conflict").and_then(Value::as_bool) == Some(true) => CloudError::Conflict {
            version: v.get("version").and_then(Value::as_u64).unwrap_or(0) as u32,
            by: v.pointer("/by/name").and_then(Value::as_str).unwrap_or("Ai đó").to_string(),
        },
        _ => CloudError::Other(msg),
    })
}

async fn parse<T: serde::de::DeserializeOwned>(r: reqwest::Result<reqwest::Response>) -> R<T> {
    check(r).await?.json::<T>().await.map_err(|e| CloudError::Other(format!("Máy chủ trả dữ liệu lạ: {e}")))
}

fn enc(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn clients() -> (reqwest::Client, reqwest::Client) {
    (reqwest::Client::builder().timeout(Duration::from_secs(20)).build().unwrap_or_default(),
     reqwest::Client::builder().timeout(Duration::from_secs(600)).build().unwrap_or_default())
}

/// Đăng nhập; trả về phiên và tài khoản.
pub async fn login(server: &str, email: &str, password: &str) -> R<(Cloud, WsUser)> {
    let server = crate::relay::norm_base(server);
    let (http, big) = clients();
    #[derive(Deserialize)]
    struct Out { token: String, user: WsUser }
    let o: Out = parse(http.post(format!("{server}/api/ws/login")).json(&json!({ "email": email, "password": password })).send().await).await?;
    Ok((Cloud { server, token: o.token, http, big }, o.user))
}

/// Đăng ký (người đầu tiên, hoặc kèm mã mời).
pub async fn signup(server: &str, email: &str, name: &str, password: &str, invite: &str) -> R<(Cloud, WsUser)> {
    let server = crate::relay::norm_base(server);
    let (http, big) = clients();
    #[derive(Deserialize)]
    struct Out { token: String, user: WsUser }
    let o: Out = parse(http.post(format!("{server}/api/ws/signup")).json(&json!({ "email": email, "name": name, "password": password, "invite": invite })).send().await).await?;
    Ok((Cloud { server, token: o.token, http, big }, o.user))
}

impl Cloud {
    /// Dùng lại token đã lưu.
    pub fn resume(server: &str, token: &str) -> Cloud {
        let (http, big) = clients();
        Cloud { server: crate::relay::norm_base(server), token: token.to_string(), http, big }
    }

    fn url(&self, p: &str) -> String { format!("{}{p}", self.server) }
    fn get(&self, p: &str) -> reqwest::RequestBuilder { self.http.get(self.url(p)).bearer_auth(&self.token) }
    fn send(&self, m: reqwest::Method, p: &str) -> reqwest::RequestBuilder { self.http.request(m, self.url(p)).bearer_auth(&self.token) }

    /// Kho maket riêng của tài khoản.
    pub async fn maket_list(&self) -> R<Vec<MaketEntry>> { parse(self.get("/api/ws/maket").send().await).await }
    pub async fn maket_get(&self, id: &str) -> R<Vec<u8>> {
        let r = check(self.big.get(self.url(&format!("/api/ws/maket/{}", enc(id)))).bearer_auth(&self.token).send().await).await?;
        Ok(r.bytes().await.map_err(net)?.to_vec())
    }
    pub async fn maket_put(&self, id: &str, updated_ms: i64, zip: Vec<u8>) -> R<()> {
        check(self.big.put(self.url(&format!("/api/ws/maket/{}?updated={updated_ms}", enc(id)))).bearer_auth(&self.token).body(zip).send().await).await.map(|_| ())
    }
    pub async fn maket_delete(&self, id: &str, updated_ms: i64) -> R<()> {
        check(self.send(reqwest::Method::DELETE, &format!("/api/ws/maket/{}?updated={updated_ms}", enc(id))).send().await).await.map(|_| ())
    }

    pub async fn me(&self) -> R<WsUser> { parse(self.get("/api/ws/me").send().await).await }
    pub async fn logout(&self) -> R<()> { check(self.send(reqwest::Method::POST, "/api/ws/logout").send().await).await.map(|_| ()) }

    pub async fn folders(&self) -> R<Vec<Folder>> { parse(self.get("/api/ws/folders").send().await).await }
    pub async fn create_folder(&self, name: &str) -> R<Folder> {
        parse(self.send(reqwest::Method::POST, "/api/ws/folders").json(&json!({ "name": name })).send().await).await
    }

    /// `folder`: None = mọi bộ; Some("") = ngoài thư mục; `trash` = thùng rác.
    pub async fn decks(&self, folder: Option<&str>, trash: bool) -> R<Vec<CloudDeck>> {
        let mut q = String::from("/api/ws/decks?");
        if let Some(f) = folder { q += &format!("folder={}&", if f.is_empty() { "root".into() } else { enc(f) }) }
        if trash { q += "trash=1" }
        parse(self.get(&q).send().await).await
    }

    pub async fn deck(&self, id: &str) -> R<CloudDeck> { parse(self.get(&format!("/api/ws/decks/{}", enc(id))).send().await).await }

    /// Tải gói .zip của phiên bản `v` (None = mới nhất); trả về (số phiên bản, nội dung).
    pub async fn download(&self, id: &str, v: Option<u32>) -> R<(u32, Vec<u8>)> {
        let q = v.map(|n| format!("?v={n}")).unwrap_or_default();
        let r = check(self.big.get(self.url(&format!("/api/ws/decks/{}/file{q}", enc(id)))).bearer_auth(&self.token).send().await).await?;
        let n = r.headers().get("x-od-version").and_then(|x| x.to_str().ok()).and_then(|x| x.parse().ok()).unwrap_or(0);
        Ok((n, r.bytes().await.map_err(net)?.to_vec()))
    }

    /// Đưa bộ slide mới lên.
    pub async fn upload(&self, title: &str, folder: Option<&str>, slides: u32, zip: Vec<u8>) -> R<CloudDeck> {
        let f = folder.map(|f| format!("&folder={}", enc(f))).unwrap_or_default();
        parse(self.big.post(self.url(&format!("/api/ws/decks?title={}&slides={slides}{f}", enc(title)))).bearer_auth(&self.token)
            .header("content-type", "application/zip").body(zip).send().await).await
    }

    /// Lưu phiên bản mới; `base` = phiên bản đang sửa. Có người lưu trước → `CloudError::Conflict`.
    pub async fn save(&self, id: &str, base: u32, note: &str, slides: u32, zip: Vec<u8>, force: bool) -> R<CloudDeck> {
        let force = if force { "&force=1" } else { "" };
        parse(self.big.put(self.url(&format!("/api/ws/decks/{}/file?base={base}&slides={slides}&note={}{force}", enc(id), enc(note)))).bearer_auth(&self.token)
            .header("content-type", "application/zip").body(zip).send().await).await
    }

    /// Bản xem trên web (HTML một file, đã bỏ ghi chú) cho phiên bản `v`.
    pub async fn put_preview(&self, id: &str, v: u32, html: Vec<u8>) -> R<()> {
        check(self.big.put(self.url(&format!("/api/ws/decks/{}/preview?v={v}", enc(id)))).bearer_auth(&self.token)
            .header("content-type", "text/html; charset=utf-8").body(html).send().await).await.map(|_| ())
    }

    pub async fn patch_deck(&self, id: &str, body: &Value) -> R<CloudDeck> {
        parse(self.send(reqwest::Method::PATCH, &format!("/api/ws/decks/{}", enc(id))).json(body).send().await).await
    }

    /// Chia sẻ theo email: danh sách (email, "view"/"edit") thay toàn bộ.
    pub async fn set_members(&self, id: &str, members: &[(String, String)]) -> R<CloudDeck> {
        let m: Vec<Value> = members.iter().map(|(e, r)| json!({ "email": e, "role": r })).collect();
        self.patch_deck(id, &json!({ "members": m })).await
    }

    pub async fn restore(&self, id: &str, v: u32) -> R<CloudDeck> {
        parse(self.send(reqwest::Method::POST, &format!("/api/ws/decks/{}/restore?v={v}", enc(id))).send().await).await
    }

    /// Xoá: lần đầu vào thùng rác, lần hai xoá hẳn. Trả về true nếu đã xoá hẳn.
    pub async fn delete(&self, id: &str) -> R<bool> {
        let v: Value = parse(self.send(reqwest::Method::DELETE, &format!("/api/ws/decks/{}", enc(id))).send().await).await?;
        Ok(v.get("purged").and_then(Value::as_bool).unwrap_or(false))
    }

    pub async fn comments(&self, id: &str, slide: Option<u32>) -> R<Vec<CommentInfo>> {
        let q = slide.map(|s| format!("?slide={s}")).unwrap_or_default();
        parse(self.get(&format!("/api/ws/decks/{}/comments{q}", enc(id))).send().await).await
    }

    pub async fn comment(&self, id: &str, slide: u32, text: &str, parent: Option<&str>) -> R<CommentInfo> {
        parse(self.send(reqwest::Method::POST, &format!("/api/ws/decks/{}/comments", enc(id))).json(&json!({ "slide": slide, "text": text, "parent": parent })).send().await).await
    }

    pub async fn resolve(&self, comment: &str, resolved: bool) -> R<CommentInfo> {
        parse(self.send(reqwest::Method::PATCH, &format!("/api/ws/comments/{}", enc(comment))).json(&json!({ "resolved": resolved })).send().await).await
    }

    pub async fn delete_comment(&self, comment: &str) -> R<()> {
        check(self.send(reqwest::Method::DELETE, &format!("/api/ws/comments/{}", enc(comment))).send().await).await.map(|_| ())
    }

    /// Báo "tôi đang mở / đang sửa"; trả về người khác đang mở và phiên bản mới nhất.
    pub async fn presence(&self, id: &str, editing: bool, slide: u32) -> R<Presence> {
        parse(self.send(reqwest::Method::POST, &format!("/api/ws/decks/{}/presence", enc(id))).json(&json!({ "editing": editing, "slide": slide })).send().await).await
    }

    pub async fn leave(&self, id: &str) -> R<()> {
        check(self.send(reqwest::Method::POST, &format!("/api/ws/decks/{}/presence", enc(id))).json(&json!({ "leave": true })).send().await).await.map(|_| ())
    }
}
