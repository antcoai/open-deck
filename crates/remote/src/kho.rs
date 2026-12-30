//! Client của kho tài nguyên trên máy chủ OpenDeck (`/api/kho`): danh sách theo lĩnh vực,
//! HTML slide và ảnh xem trước. Đọc không cần đăng nhập; đưa lên cần token quản trị.

use serde::Deserialize;
use serde_json::Value;
use std::time::Duration;

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct KhoItem {
    pub id: String,
    pub title: String,
    pub fields: Vec<String>,
    pub kind: String,
    pub mode: String,
    pub about: String,
    pub edit: String,
    pub tags: Vec<String>,
    pub script: bool,
    pub bytes: u64,
    pub uses: u64,
    pub updated_ms: i64,
    pub thumb_url: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct KhoField {
    pub name: String,
    pub count: usize,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct KhoList {
    pub fields: Vec<KhoField>,
    pub total: usize,
    pub items: Vec<KhoItem>,
}

fn client() -> reqwest::Client {
    reqwest::Client::builder().timeout(Duration::from_secs(20)).build().unwrap_or_default()
}

fn base(server: &str) -> Result<String, String> {
    let s = server.trim().trim_end_matches('/');
    if s.is_empty() { return Err("Chưa đặt địa chỉ máy chủ OpenDeck (Kết nối → Máy chủ phòng).".into()) }
    Ok(if s.starts_with("http://") || s.starts_with("https://") { s.to_string() } else { format!("https://{s}") })
}

fn net(e: reqwest::Error) -> String {
    if e.is_timeout() { "Máy chủ không trả lời kịp.".into() } else { format!("Không nối được máy chủ: {e}") }
}

async fn ok(r: reqwest::Result<reqwest::Response>) -> Result<reqwest::Response, String> {
    let r = r.map_err(net)?;
    if r.status().is_success() { return Ok(r) }
    let st = r.status();
    let v: Value = r.json().await.unwrap_or(Value::Null);
    Err(v.get("error").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| format!("Máy chủ báo lỗi {st}")))
}

fn enc(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Danh sách tài nguyên, lọc theo lĩnh vực (`field`) và từ khoá (`q`) nếu có.
pub async fn list(server: &str, field: Option<&str>, q: Option<&str>) -> Result<KhoList, String> {
    let mut url = format!("{}/api/kho", base(server)?);
    let mut qs = vec![];
    if let Some(f) = field.filter(|s| !s.is_empty()) { qs.push(format!("field={}", enc(f))) }
    if let Some(q) = q.map(str::trim).filter(|s| !s.is_empty()) { qs.push(format!("q={}", enc(q))) }
    if !qs.is_empty() { url = format!("{url}?{}", qs.join("&")) }
    ok(client().get(url).send().await).await?.json().await.map_err(|e| format!("Máy chủ trả dữ liệu lạ: {e}"))
}

/// Một tài nguyên (mô tả).
pub async fn item(server: &str, id: &str) -> Result<KhoItem, String> {
    let url = format!("{}/api/kho/{}", base(server)?, enc(id));
    ok(client().get(url).send().await).await?.json().await.map_err(|e| format!("Máy chủ trả dữ liệu lạ: {e}"))
}

/// HTML slide của tài nguyên.
pub async fn html(server: &str, id: &str) -> Result<String, String> {
    let url = format!("{}/api/kho/{}/slide.html", base(server)?, enc(id));
    ok(client().get(url).send().await).await?.text().await.map_err(net)
}

/// Ảnh xem trước (theo `thumb_url` của tài nguyên).
pub async fn thumb(url: &str) -> Result<Vec<u8>, String> {
    Ok(ok(client().get(url).send().await).await?.bytes().await.map_err(net)?.to_vec())
}

/// Mục lục cho trợ lý AI: mỗi dòng một tài nguyên, gom theo lĩnh vực.
pub fn index_text(l: &KhoList) -> String {
    let mut s = format!("Kho tài nguyên trên máy chủ ({} mục). Lĩnh vực: {}.\n", l.total,
        l.fields.iter().map(|f| format!("{} ({})", f.name, f.count)).collect::<Vec<_>>().join(", "));
    for it in &l.items {
        let code = if it.script { " (CÓ CODE JS: chỉ tham khảo, trợ lý trong app không ghi được <script>)" } else { "" };
        s += &format!("- {} [{} · {} · {}] {}{code}: {} Sửa: {}\n", it.id, it.fields.join("/"), it.kind, it.mode, it.title, it.about, it.edit);
    }
    s
}
