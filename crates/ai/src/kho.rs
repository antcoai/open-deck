//! Kho tài nguyên theo lĩnh vực (trên máy chủ OpenDeck) cho công cụ `get_resources`.
//! App đặt địa chỉ máy chủ bằng `set_server` mỗi khi thiết lập máy chủ đổi.

use std::sync::RwLock;

static SERVER: RwLock<String> = RwLock::new(String::new());

pub fn set_server(url: &str) { *SERVER.write().unwrap() = url.trim().to_string() }

pub fn server() -> String { SERVER.read().unwrap().clone() }

/// Kết quả công cụ: không có id → mục lục (lọc theo lĩnh vực / từ khoá); có id → HTML slide.
pub async fn tool(field: Option<&str>, q: Option<&str>, id: Option<&str>) -> Result<String, String> {
    let s = server();
    if s.is_empty() { return Err("Chưa nối máy chủ OpenDeck nên không mở được kho tài nguyên. Dùng get_interactive thay thế.".into()) }
    if let Some(id) = id.filter(|x| !x.is_empty()) {
        let html = remote::kho::html(&s, id).await.map_err(|e| format!("Không lấy được tài nguyên \"{id}\": {e}"))?;
        return Ok(html);
    }
    let l = remote::kho::list(&s, field, q).await?;
    if l.items.is_empty() {
        let all = if l.fields.is_empty() { "Kho đang trống.".to_string() } else {
            format!("Các lĩnh vực đang có: {}.", l.fields.iter().map(|f| f.name.as_str()).collect::<Vec<_>>().join(", "))
        };
        return Ok(format!("Không có tài nguyên phù hợp. {all} Dùng get_interactive nếu không có lĩnh vực cần."));
    }
    Ok(remote::kho::index_text(&l))
}
