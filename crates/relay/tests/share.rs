//! Chia sẻ bộ slide qua link: đăng → xem → mật khẩu → tải → thống kê → cập nhật → thu hồi / hết hạn / gỡ.

use remote::relay::{delete_share, get_share, patch_share, publish_share, update_share};
use serde_json::json;
use std::time::Duration;

async fn start_relay(dir: &std::path::Path) -> String {
    let r = relay::Relay::new(relay::Config { data_dir: dir.to_path_buf(), admin_token: "admintok".into(), public: None, require_skill_approval: false });
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(relay::serve(r, l));
    format!("http://{addr}")
}

const DECK: &str = "<!doctype html>\n<html lang=\"vi\"><head><meta charset=\"utf-8\"><title>Họp quý</title></head><body><div id=\"st\"></div><nav></nav><script>/*player*/</script></body></html>";

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn share_flow() {
    let dir = tempfile::tempdir().unwrap();
    let base = start_relay(dir.path()).await;
    let c = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).cookie_store(true).build().unwrap();

    // cần quyền, nội dung phải là HTML
    assert!(publish_share(&base, "sai", "x", DECK.into(), "deck", &json!({})).await.is_err());
    assert!(publish_share(&base, "admintok", "x", b"hello".to_vec(), "deck", &json!({})).await.is_err());

    let s = publish_share(&base, "admintok", "Họp quý <1>", DECK.into(), "deck", &json!({})).await.unwrap();
    let key = s.key.clone().unwrap();
    assert_eq!(s.id.len(), 10);
    assert!(s.url.ends_with(&format!("/s/{}", s.id)) && s.title == "Họp quý <1>" && s.version == 1);
    assert!(s.embed.contains("<iframe"));

    // xem: trang đã đăng + thẻ xem trước link + đoạn đếm, chưa cho tải
    let r = c.get(&s.url).send().await.unwrap();
    assert_eq!(r.status(), 200);
    let h = r.text().await.unwrap();
    assert!(h.contains("og:title") && h.contains("Họp quý &lt;1&gt;") && h.contains("/beacon") && h.contains("/*player*/"));
    assert!(h.contains("dl=false"));
    assert_eq!(c.get(format!("{}?download", s.url)).send().await.unwrap().status(), 403);
    let qr = c.get(&s.qr_url).send().await.unwrap().text().await.unwrap();
    assert!(qr.starts_with("<svg"));

    // thống kê
    for b in [json!({"v": "visitorA1", "open": 1}), json!({"v": "visitorB2", "open": 1}), json!({"v": "visitorA1", "open": 1}),
              json!({"v": "visitorA1", "s": 0, "ms": 4000}), json!({"v": "visitorA1", "s": 2, "ms": 999_999})] {
        assert_eq!(c.post(format!("{}/beacon", s.url)).json(&b).send().await.unwrap().status(), 204);
    }
    let g = get_share(&base, &s.id, &key).await.unwrap();
    assert_eq!((g.stats.opens, g.stats.visitors), (3, 2));
    assert_eq!(g.stats.slide_ms, vec![4000, 0, 60_000], "mỗi lần gửi tối đa 60 giây");

    // mật khẩu: chưa nhập thì thấy ô mật khẩu, sai thì 401, đúng thì có cookie và xem được
    let g = patch_share(&base, &s.id, &key, &json!({"password": "bí mật 1", "download": true})).await.unwrap();
    assert!(g.has_password && g.download);
    let raw = std::fs::read_to_string(dir.path().join("shares.json")).unwrap();
    assert!(!raw.contains("bí mật 1"), "không lưu mật khẩu thô");
    let h = c.get(&s.url).send().await.unwrap().text().await.unwrap();
    assert!(h.contains("type=\"password\"") && !h.contains("/*player*/"));
    assert_eq!(c.post(format!("{}/beacon", s.url)).json(&json!({"v": "visitorC3", "open": 1})).send().await.unwrap().status(), 403);
    let r = c.post(&s.url).header("content-type", "application/x-www-form-urlencoded").body("pw=sai").send().await.unwrap();
    assert_eq!(r.status(), 401);
    let r = c.post(&s.url).header("content-type", "application/x-www-form-urlencoded").body("pw=b%C3%AD+m%E1%BA%ADt+1").send().await.unwrap();
    assert_eq!(r.status(), 303);
    let h = c.get(&s.url).send().await.unwrap().text().await.unwrap();
    assert!(h.contains("/*player*/") && h.contains("dl=true"));
    let r = c.get(format!("{}?download", s.url)).send().await.unwrap();
    assert_eq!(r.status(), 200);
    assert!(r.headers()["content-disposition"].to_str().unwrap().starts_with("attachment"));
    assert_eq!(r.text().await.unwrap(), DECK);
    // đổi mật khẩu: cookie cũ hết hiệu lực
    patch_share(&base, &s.id, &key, &json!({"password": "mới"})).await.unwrap();
    assert!(c.get(&s.url).send().await.unwrap().text().await.unwrap().contains("type=\"password\""));
    patch_share(&base, &s.id, &key, &json!({"password": null})).await.unwrap();

    // cập nhật nội dung: giữ link, tăng phiên bản, giữ thống kê
    let g = update_share(&base, &s.id, &key, DECK.replace("/*player*/", "/*v2*/").into(), "deck").await.unwrap();
    assert_eq!((g.version, g.url.clone(), g.stats.opens), (2, s.url.clone(), 3));
    assert!(c.get(&s.url).send().await.unwrap().text().await.unwrap().contains("/*v2*/"));

    // thu hồi / hết hạn
    patch_share(&base, &s.id, &key, &json!({"enabled": false})).await.unwrap();
    let r = c.get(&s.url).send().await.unwrap();
    assert_eq!(r.status(), 403);
    assert!(r.text().await.unwrap().contains("thu hồi"));
    patch_share(&base, &s.id, &key, &json!({"enabled": true, "ttlHours": 0.0000001})).await.unwrap();
    tokio::time::sleep(Duration::from_millis(30)).await;
    assert_eq!(c.get(&s.url).send().await.unwrap().status(), 410);
    patch_share(&base, &s.id, &key, &json!({"ttlHours": null})).await.unwrap();
    assert_eq!(c.get(&s.url).send().await.unwrap().status(), 200);

    // khoá phòng được đăng và chỉ thấy bản của mình; khoá sửa không đọc được bản khác
    let room = remote::relay::create_room(&base, "admintok", "P").await.unwrap();
    let rk = room.key.unwrap();
    let mine = publish_share(&base, &rk, "Của phòng", DECK.into(), "deck", &json!({"download": true})).await.unwrap();
    assert!(mine.download);
    let list: Vec<serde_json::Value> = c.get(format!("{base}/api/shares")).bearer_auth(&rk).send().await.unwrap().json().await.unwrap();
    assert_eq!(list.len(), 1);
    let all: Vec<serde_json::Value> = c.get(format!("{base}/api/shares")).bearer_auth("admintok").send().await.unwrap().json().await.unwrap();
    assert_eq!(all.len(), 2);
    assert!(get_share(&base, &mine.id, &key).await.is_err());

    // khởi động lại máy chủ: còn nguyên
    let base2 = start_relay(dir.path()).await;
    let g = get_share(&base2, &s.id, &key).await.unwrap();
    assert_eq!((g.version, g.stats.opens), (2, 3));

    // gỡ: link chết, file bị xoá
    delete_share(&base2, &s.id, &key).await.unwrap();
    assert_eq!(c.get(format!("{base2}/s/{}", s.id)).send().await.unwrap().status(), 404);
    assert!(!dir.path().join("shares").join(&s.id).exists());
}

const WEB: &str = "<!doctype html>\n<html lang=\"vi\"><head><meta charset=\"utf-8\"><title>Trang</title></head><body><main id=\"pg\"></main><script>/*web*/</script></body></html>";

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn web_share() {
    let dir = tempfile::tempdir().unwrap();
    let base = start_relay(dir.path()).await;
    let c = reqwest::Client::new();
    let s = publish_share(&base, "admintok", "Trang quán", WEB.into(), "web", &json!({"download": true})).await.unwrap();
    let key = s.key.clone().unwrap();
    assert_eq!(s.kind, "web");
    // trang xem: mô tả trang web, đếm theo mục, nút tải cố định góc dưới
    let h = c.get(&s.url).send().await.unwrap().text().await.unwrap();
    assert!(h.contains("Trang web chia sẻ qua OpenDeck") && h.contains("IntersectionObserver") && h.contains("data-sec") && h.contains("/*web*/"));
    assert!(!h.contains("location.hash"));
    // thống kê theo mã mục; mã lạ bị bỏ; beacon kiểu cũ (s số) vẫn vào slideMs
    for b in [json!({"v": "visitorA1", "open": 1}), json!({"v": "visitorA1", "sec": "gioi-thieu", "ms": 3000}),
              json!({"v": "visitorA1", "sec": "gioi-thieu", "ms": 2000}), json!({"v": "visitorA1", "sec": "lien-he", "ms": 90_000}),
              json!({"v": "visitorA1", "sec": "<script>", "ms": 1000}), json!({"v": "visitorA1", "sec": "a".repeat(65), "ms": 1000}),
              json!({"v": "visitorA1", "s": 1, "ms": 500})] {
        assert_eq!(c.post(format!("{}/beacon", s.url)).json(&b).send().await.unwrap().status(), 204);
    }
    let g = get_share(&base, &s.id, &key).await.unwrap();
    assert_eq!(g.stats.section_ms.len(), 2);
    assert_eq!(g.stats.section_ms["gioi-thieu"], 5000);
    assert_eq!(g.stats.section_ms["lien-he"], 60_000);
    assert_eq!(g.stats.slide_ms, vec![0, 500]);
    // cập nhật thành bộ slide: đổi kind, giữ link và thống kê
    let g = update_share(&base, &s.id, &key, DECK.into(), "deck").await.unwrap();
    assert_eq!((g.kind.as_str(), g.url.clone(), g.stats.section_ms["gioi-thieu"]), ("deck", s.url.clone(), 5000));
    assert!(c.get(&s.url).send().await.unwrap().text().await.unwrap().contains("location.hash"));
    // dữ liệu cũ không có kind / sectionMs vẫn đọc được, kind = deck
    let raw = std::fs::read_to_string(dir.path().join("shares.json")).unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&raw).unwrap();
    for sh in v.as_array_mut().unwrap().iter_mut() {
        let o = sh.as_object_mut().unwrap();
        o.remove("kind");
        o["stats"].as_object_mut().unwrap().remove("sectionMs");
    }
    let dir2 = tempfile::tempdir().unwrap();
    std::fs::write(dir2.path().join("shares.json"), serde_json::to_string(&v).unwrap()).unwrap();
    std::fs::create_dir_all(dir2.path().join("shares").join(&s.id)).unwrap();
    std::fs::write(dir2.path().join("shares").join(&s.id).join("deck.html"), DECK).unwrap();
    let base2 = start_relay(dir2.path()).await;
    let g = get_share(&base2, &s.id, &key).await.unwrap();
    assert_eq!(g.kind, "deck");
    assert!(g.stats.section_ms.is_empty());
}
