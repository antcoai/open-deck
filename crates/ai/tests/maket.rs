//! Kho maket: đồng bộ theo tài khoản (mỗi người một kho) và công cụ get_maket.

use ai::maket::{dong_bo, Kho, Noi};
use remote::cloud;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn moi_nguoi_mot_kho() {
    std::env::set_var("RELAY_WS_PBKDF2_ROUNDS", "1000");
    let t = tempfile::tempdir().unwrap();
    let r = relay::Relay::new(relay::Config { data_dir: t.path().join("relay"), admin_token: "tok".into(), public: None, require_skill_approval: false });
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(relay::serve(r, l));
    let (an, _) = cloud::signup(&base, "an@vd.vn", "An", "matkhau-an", "").await.unwrap();
    let inv: serde_json::Value = reqwest::Client::new().post(format!("{base}/api/ws/invites")).bearer_auth("tok").json(&serde_json::json!({})).send().await.unwrap().json().await.unwrap();
    let (binh, bu) = cloud::signup(&base, "binh@vd.vn", "Bình", "matkhau-binh", inv["code"].as_str().unwrap()).await.unwrap();

    let f = deck::format::find("phong-hoi-truong").unwrap();
    let (m1, m2, kb) = (Kho::new(&t.path().join("may1")), Kho::new(&t.path().join("may2")), Kho::new(&t.path().join("binh")));
    let n = Noi { loai: "tet".into(), ten: "Tất niên".into(), ..Default::default() };
    let d = m1.tao(t.path(), f, "phong-tet", &n).unwrap();
    let a = m1.luu(&d, "slides/01-maket.html", f, "").unwrap();

    // máy 2 của An nhận được mẫu; Bình không thấy
    assert_eq!(dong_bo(&m1, &an).await.unwrap(), 0);
    assert_eq!(dong_bo(&m2, &an).await.unwrap(), 1);
    assert_eq!(m2.list(), m1.list());
    assert_eq!(dong_bo(&kb, &binh).await.unwrap(), 0);
    assert!(kb.list().is_empty());
    assert!(binh.maket_get(&a.id).await.is_err());
    // chưa đăng nhập thì không đọc được
    assert_eq!(reqwest::get(format!("{base}/api/ws/maket")).await.unwrap().status(), 401);
    assert!(an.maket_put("../x", 1, b"PK\x03\x04".to_vec()).await.is_err());
    assert!(an.maket_put("abc", 1, b"khong phai zip".to_vec()).await.is_err());

    // máy 2 dùng thêm một lần → máy 1 thấy số mới; bản cũ không đè bản mới
    m2.dem(&a.id).unwrap();
    dong_bo(&m2, &an).await.unwrap();
    assert!(an.maket_put(&a.id, a.updated_ms, m1.goi(&a.id).unwrap()).await.is_err());
    assert_eq!(dong_bo(&m1, &an).await.unwrap(), 1);
    assert_eq!(m1.get(&a.id).unwrap().dung, 2);

    // bỏ ở máy 1 → máy 2 cũng bỏ, không sống lại
    m1.xoa(&a.id).unwrap();
    dong_bo(&m1, &an).await.unwrap();
    assert_eq!(dong_bo(&m2, &an).await.unwrap(), 1);
    dong_bo(&m1, &an).await.unwrap();
    assert!(m1.list().is_empty() && m2.list().is_empty());

    // xoá tài khoản thì xoá luôn kho
    let b = kb.tao(t.path(), f, "phong-tet", &n).unwrap();
    kb.luu(&b, "slides/01-maket.html", f, "").unwrap();
    dong_bo(&kb, &binh).await.unwrap();
    let dir = t.path().join("relay/ws/maket").join(&bu.id);
    assert!(dir.is_dir());
    reqwest::Client::new().delete(format!("{base}/api/ws/users/{}", bu.id)).bearer_auth(&an.token).send().await.unwrap();
    assert!(!dir.exists());
}

#[test]
fn cong_cu_xep_mau_hop_len_dau() {
    let t = tempfile::tempdir().unwrap();
    let k = Kho::new(&t.path().join("kho"));
    let f = deck::format::find("bang-ron").unwrap();
    let l = ai::maket::tool(&k, f, t.path(), "khai trương quán phở", None).unwrap();
    assert!(l.lines().nth(1).unwrap().contains("ngang-khai-truong"), "{l}");
    assert!(ai::maket::tool(&k, f, t.path(), "", Some("ngang-tet")).unwrap().contains("data-o=\"ten\""));
    assert!(ai::maket::tool(&k, f, t.path(), "", Some("phong-tet")).is_err());
    assert!(ai::maket::tool(&k, deck::format::default(), t.path(), "", None).unwrap_err().contains("create_deck"));
}
