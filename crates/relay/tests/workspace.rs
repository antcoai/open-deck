//! Workspace đám mây: đăng ký/mời, đăng nhập, quyền xem/sửa theo email và thư mục, phiên bản và xung đột,
//! bình luận, ai đang mở, xem trước trên web (cookie + chống CSRF), thùng rác, khởi động lại vẫn còn.

use remote::cloud::{self, CloudError};
use serde_json::{json, Value};

async fn start(dir: &std::path::Path) -> String {
    let r = relay::Relay::new(relay::Config { data_dir: dir.to_path_buf(), admin_token: "admintok".into(), public: None, require_skill_approval: false });
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(relay::serve(r, l));
    format!("http://{addr}")
}

fn zip(tag: &str) -> Vec<u8> { let mut v = b"PK\x03\x04".to_vec(); v.extend_from_slice(tag.as_bytes()); v }

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn workspace_flow() {
    std::env::set_var("RELAY_WS_PBKDF2_ROUNDS", "1000");
    let dir = tempfile::tempdir().unwrap();
    let base = start(dir.path()).await;
    let http = reqwest::Client::new();

    // người đầu tiên thành quản trị
    let cfg: Value = http.get(format!("{base}/api/ws/config")).send().await.unwrap().json().await.unwrap();
    assert_eq!(cfg["firstUser"], true);
    assert!(cloud::signup(&base, "an@vd.vn", "An", "ngan", "").await.is_err(), "mật khẩu quá ngắn");
    let (a, au) = cloud::signup(&base, "An@VD.vn", "An", "matkhau-an", "").await.unwrap();
    assert!(au.admin && au.email == "an@vd.vn");

    // người sau cần link mời đúng email
    assert!(matches!(cloud::signup(&base, "binh@vd.vn", "Bình", "matkhau-binh", "").await, Err(CloudError::Other(_))));
    let inv: Value = http.post(format!("{base}/api/ws/invites")).bearer_auth(&a.token).json(&json!({"email": "binh@vd.vn"})).send().await.unwrap().json().await.unwrap();
    let code = inv["code"].as_str().unwrap().to_string();
    assert!(inv["url"].as_str().unwrap().ends_with(&format!("/ws?invite={code}")));
    assert!(cloud::signup(&base, "khac@vd.vn", "Khác", "matkhau-khac", &code).await.is_err(), "mời cho email khác");
    let (b, bu) = cloud::signup(&base, "binh@vd.vn", "Bình", "matkhau-binh", &code).await.unwrap();
    assert!(!bu.admin);
    assert!(cloud::signup(&base, "chi@vd.vn", "Chi", "matkhau-chi", &code).await.is_err(), "mã mời dùng một lần");
    // quản trị bằng token máy chủ cũng tạo được lời mời
    let inv2: Value = http.post(format!("{base}/api/ws/invites")).bearer_auth("admintok").json(&json!({})).send().await.unwrap().json().await.unwrap();
    let (c, _) = cloud::signup(&base, "chi@vd.vn", "Chi", "matkhau-chi", inv2["code"].as_str().unwrap()).await.unwrap();
    // người thường không tạo lời mời
    assert_eq!(http.post(format!("{base}/api/ws/invites")).bearer_auth(&b.token).json(&json!({})).send().await.unwrap().status(), 403);

    // đăng nhập
    assert!(matches!(cloud::login(&base, "binh@vd.vn", "sai-roi-nhe").await, Err(CloudError::Auth(_))));
    let (b2, _) = cloud::login(&base, " BINH@vd.vn", "matkhau-binh").await.unwrap();
    assert_eq!(b2.me().await.unwrap().name, "Bình");
    assert!(matches!(cloud::Cloud::resume(&base, "token-bia").me().await, Err(CloudError::Auth(_))));

    // An đưa bộ slide lên; Bình chưa thấy
    let d = a.upload("Họp quý 4", None, 12, zip("v1")).await.unwrap();
    assert_eq!((d.version, d.slides, d.role.as_str()), (1, 12, "owner"));
    assert!(b.decks(None, false).await.unwrap().is_empty());
    assert!(b.deck(&d.id).await.is_err());
    assert!(a.upload("x", None, 0, b"khong phai zip".to_vec()).await.is_err());

    // chia sẻ quyền xem: Bình xem, bình luận được nhưng không lưu được
    let d1 = a.set_members(&d.id, &[("binh@vd.vn".into(), "view".into()), ("chua-co@vd.vn".into(), "edit".into())]).await.unwrap();
    assert_eq!(d1.members.len(), 2);
    assert!(d1.members.iter().any(|m| m.email == "chua-co@vd.vn" && !m.has_account));
    let bd = b.deck(&d.id).await.unwrap();
    assert_eq!(bd.role, "view");
    assert!(!bd.can_edit());
    assert_eq!(b.download(&d.id, None).await.unwrap(), (1, zip("v1")));
    assert!(matches!(b.save(&d.id, 1, "", 12, zip("b"), false).await, Err(CloudError::Other(_))));
    assert!(b.set_members(&d.id, &[]).await.is_err(), "chỉ chủ đổi quyền");
    let cm = b.comment(&d.id, 3, "Slide 4 thiếu số liệu", None).await.unwrap();
    assert!(cm.mine && cm.slide == 3);
    let rep = a.comment(&d.id, 0, "Đã bổ sung", Some(&cm.id)).await.unwrap();
    assert_eq!(rep.slide, 3, "trả lời theo slide của bình luận gốc");
    assert!(b.resolve(&cm.id, true).await.unwrap().resolved, "người viết tự đánh dấu xong");
    assert!(c.comments(&d.id, None).await.is_err(), "Chi chưa được chia sẻ");
    assert_eq!(a.comments(&d.id, Some(3)).await.unwrap().len(), 2);

    // quyền sửa: Bình lưu v2; An đang sửa từ v1 thì bị báo xung đột
    a.set_members(&d.id, &[("binh@vd.vn".into(), "edit".into())]).await.unwrap();
    let v2 = b.save(&d.id, 1, "Sửa slide 4", 13, zip("v2-binh"), false).await.unwrap();
    assert_eq!((v2.version, v2.slides), (2, 13));
    match a.save(&d.id, 1, "", 12, zip("v2-an"), false).await {
        Err(CloudError::Conflict { version, by }) => assert_eq!((version, by.as_str()), (2, "Bình")),
        x => panic!("cần xung đột, có {x:?}"),
    }
    assert_eq!(a.download(&d.id, None).await.unwrap(), (2, zip("v2-binh")));
    let v3 = a.save(&d.id, 2, "Gộp", 13, zip("v3"), false).await.unwrap();
    assert_eq!(v3.version, 3);
    assert_eq!(a.download(&d.id, Some(1)).await.unwrap(), (1, zip("v1")));
    let v4 = a.restore(&d.id, 1).await.unwrap();
    assert_eq!(v4.version, 4);
    assert_eq!(v4.versions[0].note, "Khôi phục từ phiên bản 1");
    assert_eq!(v4.versions.len(), 4);
    assert_eq!(a.download(&d.id, None).await.unwrap().1, zip("v1"));

    // ai đang mở
    let p = b.presence(&d.id, true, 5).await.unwrap();
    assert!(p.others.is_empty() && p.version == 4);
    let p = a.presence(&d.id, false, 0).await.unwrap();
    assert_eq!(p.others.len(), 1);
    assert!(p.others[0].name == "Bình" && p.others[0].editing && p.others[0].slide == 5);
    b.leave(&d.id).await.unwrap();
    assert!(a.presence(&d.id, false, 0).await.unwrap().others.is_empty());

    // thư mục chung: Chi được quyền xem thư mục → thấy bộ slide trong đó
    let f = a.create_folder("Phòng Kinh doanh").await.unwrap();
    let r = http.patch(format!("{base}/api/ws/folders/{}", f.id)).bearer_auth(&a.token).json(&json!({"members": [{"email": "chi@vd.vn", "role": "view"}]})).send().await.unwrap();
    assert_eq!(r.status(), 200);
    a.patch_deck(&d.id, &json!({"folder": f.id})).await.unwrap();
    assert_eq!(c.deck(&d.id).await.unwrap().role, "view");
    assert_eq!(c.folders().await.unwrap().len(), 1);
    assert_eq!(c.decks(Some(&f.id), false).await.unwrap().len(), 1);
    assert!(c.decks(Some(""), false).await.unwrap().is_empty());
    // Chi không đưa được bộ slide vào thư mục chỉ có quyền xem
    let r = http.post(format!("{base}/api/ws/decks?title=x&folder={}", f.id)).bearer_auth(&c.token).body(zip("c")).send().await.unwrap();
    assert_eq!(r.status(), 403);

    // trang web: cookie HttpOnly, chống CSRF, xem trước chạy trong sandbox
    a.put_preview(&d.id, 4, b"<!doctype html><title>xem</title><p>Slide</p>".to_vec()).await.unwrap();
    let web = reqwest::Client::builder().cookie_store(true).redirect(reqwest::redirect::Policy::none()).build().unwrap();
    let r = web.get(format!("{base}/ws/d/{}", d.id)).send().await.unwrap();
    assert_eq!(r.status(), 303, "chưa đăng nhập thì về trang đăng nhập");
    let r = web.post(format!("{base}/api/ws/login")).json(&json!({"email": "chi@vd.vn", "password": "matkhau-chi"})).send().await.unwrap();
    assert!(r.headers()["set-cookie"].to_str().unwrap().contains("HttpOnly"));
    let r = web.get(format!("{base}/ws/d/{}", d.id)).send().await.unwrap();
    assert_eq!(r.status(), 200);
    assert!(r.headers()["content-security-policy"].to_str().unwrap().starts_with("sandbox"));
    assert!(r.text().await.unwrap().contains("<p>Slide</p>"));
    let url = format!("{base}/api/ws/decks/{}/comments", d.id);
    assert_eq!(web.post(&url).json(&json!({"slide": 1, "text": "hi"})).send().await.unwrap().status(), 403, "thiếu X-OD");
    assert_eq!(web.post(&url).header("x-od", "1").json(&json!({"slide": 1, "text": "hi"})).send().await.unwrap().status(), 201);
    let page = web.get(format!("{base}/ws")).send().await.unwrap().text().await.unwrap();
    assert!(page.contains("OpenDeck"));

    // thùng rác: Bình (quyền sửa) không xoá được; An xoá → thùng rác → khôi phục → xoá hẳn
    assert!(b.delete(&d.id).await.is_err());
    assert!(!a.delete(&d.id).await.unwrap());
    assert!(c.decks(None, false).await.unwrap().is_empty());
    assert_eq!(a.decks(None, true).await.unwrap().len(), 1);
    a.patch_deck(&d.id, &json!({"deleted": false})).await.unwrap();
    assert_eq!(c.decks(None, false).await.unwrap().len(), 1);

    // quản trị: đặt lại mật khẩu, khoá tài khoản
    let r: Value = http.patch(format!("{base}/api/ws/users/{}", bu.id)).bearer_auth(&a.token).json(&json!({"resetPassword": true})).send().await.unwrap().json().await.unwrap();
    let temp = r["tempPassword"].as_str().unwrap().to_string();
    assert!(matches!(b.me().await, Err(CloudError::Auth(_))), "đặt lại mật khẩu thì phiên cũ hết");
    let (b3, _) = cloud::login(&base, "binh@vd.vn", &temp).await.unwrap();
    let r = http.patch(format!("{base}/api/ws/users/{}", au.id)).bearer_auth(&a.token).json(&json!({"admin": false})).send().await.unwrap();
    assert_eq!(r.status(), 409, "phải còn một quản trị");
    http.patch(format!("{base}/api/ws/users/{}", bu.id)).bearer_auth(&a.token).json(&json!({"disabled": true})).send().await.unwrap();
    assert!(b3.me().await.is_err());
    assert!(cloud::login(&base, "binh@vd.vn", &temp).await.is_err());

    // sai mật khẩu nhiều lần → khoá tạm
    for _ in 0..8 { let _ = cloud::login(&base, "chi@vd.vn", "sai-sai-sai").await; }
    match cloud::login(&base, "chi@vd.vn", "matkhau-chi").await { Err(e) => assert!(e.to_string().contains("thử lại sau")), Ok(_) => panic!("phải khoá tạm") }

    // không lưu mật khẩu hay token thô
    let raw = std::fs::read_to_string(dir.path().join("ws/state.json")).unwrap();
    assert!(!raw.contains("matkhau-an") && !raw.contains(&a.token));

    // tạo link chia sẻ bằng tài khoản workspace (không cần token quản trị)
    let html = b"<!doctype html><html><head><title>x</title></head><body><nav></nav></body></html>".to_vec();
    let sh = remote::relay::publish_share(&base, &a.token, "Từ workspace", html.clone(), "deck", &json!({"download": true})).await.unwrap();
    assert!(sh.download);
    let lst: Value = http.get(format!("{base}/api/shares")).bearer_auth(&a.token).send().await.unwrap().json().await.unwrap();
    assert_eq!(lst.as_array().unwrap().len(), 1, "chỉ thấy link của mình");
    let lst: Value = http.get(format!("{base}/api/shares")).bearer_auth(&c.token).send().await.unwrap().json().await.unwrap();
    assert!(lst.as_array().unwrap().is_empty());
    assert_eq!(http.delete(format!("{base}/api/shares/{}", sh.id)).bearer_auth(&c.token).send().await.unwrap().status(), 401, "người khác không gỡ được");
    assert!(remote::relay::publish_share(&base, "token-bia", "x", html, "deck", &json!({})).await.is_err());

    // khởi động lại: vẫn còn tài khoản, phiên, bộ slide, bình luận
    let base2 = start(dir.path()).await;
    let a2 = cloud::Cloud::resume(&base2, &a.token);
    assert_eq!(a2.me().await.unwrap().email, "an@vd.vn");
    let dd = a2.deck(&d.id).await.unwrap();
    assert_eq!((dd.version, dd.open_comments), (4, 1), "bình luận của Bình đã xong, còn của Chi");
    assert_eq!(a2.comments(&d.id, None).await.unwrap().len(), 3);

    // xoá hẳn
    assert!(!a2.delete(&d.id).await.unwrap());
    assert!(a2.delete(&d.id).await.unwrap());
    assert!(!dir.path().join(format!("ws/decks/{}", d.id)).exists());
    assert!(a2.deck(&d.id).await.is_err());
}
