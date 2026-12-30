//! Kho tài nguyên: quản trị đưa lên, app đọc công khai theo lĩnh vực, ảnh xem trước, sửa, xoá, lưu lại khi khởi động lại.

use serde_json::{json, Value};

fn relay(dir: &std::path::Path) -> std::sync::Arc<relay::Relay> {
    relay::Relay::new(relay::Config { data_dir: dir.to_path_buf(), admin_token: "admintok".into(), public: None, require_skill_approval: false })
}

async fn start(dir: &std::path::Path) -> String {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(relay::serve(relay(dir), l));
    base
}

const SLIDE: &str = "<!doctype html><html><head><script src=\"../assets/od.js\"></script></head><body><od-math>a^2+b^2=c^2</od-math></body></html>";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn kho_flow() {
    let dir = tempfile::tempdir().unwrap();
    let base = start(dir.path()).await;
    let c = reqwest::Client::new();
    let post = |body: Value, tok: Option<&str>| {
        let mut r = c.post(format!("{base}/api/kho")).json(&body);
        if let Some(t) = tok { r = r.bearer_auth(t) }
        r.send()
    };

    // thêm cần quyền quản trị
    let item = json!({ "id": "pytago", "title": "Định lý Py-ta-go", "fields": ["Toán"], "kind": "Minh hoạ động", "about": "Tam giác vuông", "tags": "hình học, tam giác", "html": SLIDE });
    assert_eq!(post(item.clone(), None).await.unwrap().status(), 401);
    assert_eq!(post(item.clone(), Some("sai")).await.unwrap().status(), 401);
    let r = post(item.clone(), Some("admintok")).await.unwrap();
    assert_eq!(r.status(), 201);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["id"], "pytago");
    assert_eq!(v["script"], false);
    assert_eq!(v["tags"], json!(["hình học", "tam giác"]));
    assert!(v["thumbUrl"].is_null());
    // trùng id → id mới; HTML không hợp lệ, thiếu lĩnh vực → 400
    let v2: Value = post(json!({ "id": "pytago", "title": "Trò chơi phân số", "fields": ["Toán", "Dùng chung"], "kind": "Trò chơi", "html": "<!doctype html><script>let a=1</script>" }), Some("admintok")).await.unwrap().json().await.unwrap();
    assert_ne!(v2["id"], "pytago");
    assert_eq!(v2["script"], true);
    assert_eq!(post(json!({ "title": "x", "fields": ["Toán"], "html": "xin chào" }), Some("admintok")).await.unwrap().status(), 400);
    assert_eq!(post(json!({ "title": "x", "html": SLIDE }), Some("admintok")).await.unwrap().status(), 400);
    post(json!({ "title": "Con lắc đơn", "fields": ["Vật lý"], "kind": "Mô phỏng", "html": SLIDE }), Some("admintok")).await.unwrap();

    // đọc công khai qua client của app
    let all = remote::kho::list(&base, None, None).await.unwrap();
    assert_eq!(all.total, 3);
    assert_eq!(all.fields[0], remote::kho::KhoField { name: "Toán".into(), count: 2 });
    let toan = remote::kho::list(&base, Some("Toán"), None).await.unwrap();
    assert_eq!(toan.items.len(), 2);
    assert_eq!(toan.fields.len(), 3, "lĩnh vực luôn đếm trên cả kho");
    let tim = remote::kho::list(&base, None, Some("tam giác")).await.unwrap();
    assert_eq!(tim.items.iter().map(|i| i.id.as_str()).collect::<Vec<_>>(), ["pytago"]);
    assert!(remote::kho::index_text(&all).contains("pytago [Toán · Minh hoạ động"));
    assert_eq!(remote::kho::html(&base, "pytago").await.unwrap(), SLIDE);
    assert!(remote::kho::html(&base, "khong-co").await.unwrap_err().contains("Không có"));
    assert_eq!(remote::kho::item(&base, "pytago").await.unwrap().uses, 1);

    // ảnh xem trước
    let png = b"\x89PNG\r\n\x1a\n0000000000000000".to_vec();
    assert_eq!(c.put(format!("{base}/api/kho/pytago/thumb")).body(png.clone()).send().await.unwrap().status(), 401);
    assert_eq!(c.put(format!("{base}/api/kho/pytago/thumb")).bearer_auth("admintok").body("abc").send().await.unwrap().status(), 400);
    let v: Value = c.put(format!("{base}/api/kho/pytago/thumb")).bearer_auth("admintok").body(png.clone()).send().await.unwrap().json().await.unwrap();
    let url = v["thumbUrl"].as_str().unwrap().to_string();
    assert_eq!(remote::kho::thumb(&url).await.unwrap(), png);

    // sửa mô tả, thay HTML, xoá
    let v: Value = c.patch(format!("{base}/api/kho/pytago")).bearer_auth("admintok").json(&json!({ "fields": ["Toán", "Vật lý"] })).send().await.unwrap().json().await.unwrap();
    assert_eq!(v["fields"], json!(["Toán", "Vật lý"]));
    assert_eq!(c.patch(format!("{base}/api/kho/pytago")).bearer_auth("admintok").json(&json!({ "fields": [] })).send().await.unwrap().status(), 400);
    let v: Value = c.put(format!("{base}/api/kho/pytago/slide.html")).bearer_auth("admintok").body("<!doctype html><script>x()</script>").send().await.unwrap().json().await.unwrap();
    assert_eq!(v["script"], true);
    let id2 = v2["id"].as_str().unwrap();
    assert_eq!(c.delete(format!("{base}/api/kho/{id2}")).send().await.unwrap().status(), 401);
    assert_eq!(c.delete(format!("{base}/api/kho/{id2}")).bearer_auth("admintok").send().await.unwrap().status(), 204);
    assert!(!dir.path().join("kho").join(id2).exists());

    // khởi động lại máy chủ: kho còn nguyên
    let base2 = start(dir.path()).await;
    let l = remote::kho::list(&base2, None, None).await.unwrap();
    assert_eq!(l.total, 2);
    assert!(l.items.iter().any(|i| i.id == "pytago" && i.thumb_url.is_some() && i.fields.len() == 2));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn kho_quan_tri_workspace() {
    let dir = tempfile::tempdir().unwrap();
    let base = start(dir.path()).await;
    // người đăng ký đầu tiên là quản trị; người sau (mời) thì không
    let (admin, _) = remote::cloud::signup(&base, "a@x.vn", "An", "matkhau123", "").await.unwrap();
    let c = reqwest::Client::new();
    let body = json!({ "title": "Bảng tuần hoàn", "fields": ["Hoá học"], "html": SLIDE });
    let r = c.post(format!("{base}/api/kho")).bearer_auth(&admin.token).json(&body).send().await.unwrap();
    assert_eq!(r.status(), 201);
    let inv: Value = c.post(format!("{base}/api/ws/invites")).bearer_auth("admintok").json(&json!({})).send().await.unwrap().json().await.unwrap();
    let code = inv["code"].as_str().unwrap();
    let (user, _) = remote::cloud::signup(&base, "b@x.vn", "Bình", "matkhau123", code).await.unwrap();
    assert_eq!(c.post(format!("{base}/api/kho")).bearer_auth(&user.token).json(&body).send().await.unwrap().status(), 403);
}
