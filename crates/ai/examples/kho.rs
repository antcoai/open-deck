//! Công cụ cho kho tài nguyên trên máy chủ OpenDeck.
//!
//! - `cargo run -p ai --example kho -- anh <thư mục kho>`: chụp ảnh xem trước (anh/<id>.jpg) cho mọi mục
//!   trong <thư mục kho>/kho.json (cần Chrome).
//! - `cargo run -p ai --example kho -- nap <máy chủ> <token quản trị> <thư mục kho> [--khong-kem-tuongtac]`:
//!   đưa mọi mục lên máy chủ (thêm mới hoặc cập nhật theo id), kèm ảnh xem trước nếu có. Mặc định nạp thêm
//!   các slide tương tác mẫu của app (deck/tuongtac, trừ mục có code JS) vào lĩnh vực tương ứng.

use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

#[derive(Deserialize, Clone)]
struct Muc {
    id: String,
    file: String,
    title: String,
    fields: Vec<String>,
    kind: String,
    mode: String,
    about: String,
    edit: String,
    #[serde(default)]
    tags: Vec<String>,
}

#[derive(Deserialize)]
struct Kho { tai_nguyen: Vec<Muc> }

fn doc(dir: &Path) -> Vec<Muc> {
    let b = std::fs::read(dir.join("kho.json")).expect("thiếu kho.json");
    serde_json::from_slice::<Kho>(&b).expect("kho.json sai").tai_nguyen
}

/// Đổi `mon` của slide tương tác mẫu sang tên lĩnh vực.
fn linh_vuc(mon: &str) -> String {
    match mon.to_lowercase().as_str() {
        "mọi môn" => "Dùng chung".into(),
        "toán" => "Toán".into(),
        "lý" | "vật lý" => "Vật lý".into(),
        "hoá" | "hóa" | "hoá học" => "Hoá học".into(),
        "sinh" | "sinh học" => "Sinh học".into(),
        s => { let mut c = s.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() }
    }
}

fn kieu(mode: &str, id: &str) -> String {
    if id.starts_with("game") { "Trò chơi".into() } else if mode == "zones" { "Tương tác".into() } else { "Slide mẫu".into() }
}

async fn anh(dir: PathBuf) {
    let ds = doc(&dir);
    let tmp = std::env::temp_dir().join(format!("kho-anh-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    ai::prompt::copy_template(&tmp).unwrap();
    for e in std::fs::read_dir(tmp.join("slides")).unwrap() { let _ = std::fs::remove_file(e.unwrap().path()); }
    // mục trong kho.json + slide tương tác mẫu sẽ nạp kèm
    let mut all: Vec<(String, String, String, String)> = ds.iter().map(|m| (m.id.clone(), m.file.clone(), m.title.clone(), std::fs::read_to_string(dir.join("slides").join(&m.file)).unwrap())).collect();
    for r in deck::od::recipes() {
        if r.can_script || r.id == "do-thi-tham-so" || all.iter().any(|x| x.0 == r.id) { continue }
        all.push((r.id.clone(), r.file.clone(), r.ten.clone(), deck::od::recipe_html(&r.id).unwrap().to_string()));
    }
    let mut list = vec![];
    for (_, file, title, html) in &all {
        // ảnh xem trước: hiệu ứng chạy một lần coi như đã xong, vòng lặp ở giữa chừng; mọi bước đã hiện
        let shot = html.replacen("</head>", "<style>*,*::before,*::after{animation-delay:-4.5s!important}</style></head>", 1)
            .replace(r#"data-od-init='{"ky":0}'"#, r#"data-od-init='{"ky":9}'"#)
            .replace(r#"data-od-init='{"buoc":0}'"#, r#"data-od-init='{"buoc":9}'"#);
        std::fs::write(tmp.join("slides").join(file), shot).unwrap();
        list.push(format!("{{ file: {}, title: {} }}", serde_json::to_string(file).unwrap(), serde_json::to_string(title).unwrap()));
    }
    std::fs::write(tmp.join("assets/config.js"), format!("window.DECK = {{ title: \"Kho\" }};\nwindow.SLIDES = [\n{}\n];\n", list.join(",\n"))).unwrap();
    let d = deck::load(&tmp).unwrap();
    deck::od::ensure_deck(&d).unwrap();
    let cap = capture::Capturer::launch(capture::LaunchOpts::default()).await.expect("không mở được Chrome");
    std::fs::create_dir_all(dir.join("anh")).unwrap();
    let out = dir.join("anh");
    let ids: Vec<String> = all.iter().map(|x| x.0.clone()).collect();
    cap.thumbnails(&d, 640, 82, &capture::Cancel::new(), |i, r| match r {
        Ok(b) => { std::fs::write(out.join(format!("{}.jpg", ids[i])), b).unwrap(); println!("ảnh {}", ids[i]) }
        Err(e) => eprintln!("lỗi {}: {e}", ids[i]),
    }).await.unwrap();
    cap.close().await;
    let _ = std::fs::remove_dir_all(&tmp);
}

async fn nap(server: String, token: String, dir: PathBuf, kem: bool) {
    let base = server.trim_end_matches('/').to_string();
    let c = reqwest::Client::new();
    let mut ds: Vec<(Muc, String, Option<Vec<u8>>)> = doc(&dir).into_iter().map(|m| {
        let html = std::fs::read_to_string(dir.join("slides").join(&m.file)).unwrap();
        let img = std::fs::read(dir.join("anh").join(format!("{}.jpg", m.id))).ok();
        (m, html, img)
    }).collect();
    if kem {
        for r in deck::od::recipes() {
            if r.can_script || ds.iter().any(|(m, _, _)| m.id == r.id || m.file == r.file) || r.id == "do-thi-tham-so" { continue }
            let fields: Vec<String> = r.mon.iter().map(|m| linh_vuc(m)).collect();
            let img = std::fs::read(dir.join("anh").join(format!("{}.jpg", r.id))).ok();
            ds.push((Muc { id: r.id.clone(), file: r.file.clone(), title: r.ten.clone(), fields, kind: kieu(&r.kieu, &r.id), mode: r.kieu.clone(), about: r.dung_khi.clone(), edit: r.sua.clone(), tags: vec![] },
                deck::od::recipe_html(&r.id).unwrap().to_string(), img));
        }
    }
    for (m, html, img) in ds {
        let meta = json!({ "id": m.id, "title": m.title, "fields": m.fields, "kind": m.kind, "mode": m.mode, "about": m.about, "edit": m.edit, "tags": m.tags });
        let exists = c.get(format!("{base}/api/kho/{}", m.id)).send().await.unwrap().status().is_success();
        let r = if exists {
            c.put(format!("{base}/api/kho/{}/slide.html", m.id)).bearer_auth(&token).body(html).send().await.unwrap().error_for_status().unwrap();
            c.patch(format!("{base}/api/kho/{}", m.id)).bearer_auth(&token).json(&meta).send().await.unwrap()
        } else {
            let mut body = meta.clone();
            body["html"] = Value::String(html);
            c.post(format!("{base}/api/kho")).bearer_auth(&token).json(&body).send().await.unwrap()
        };
        let st = r.status();
        if !st.is_success() { eprintln!("{}: {st} {}", m.id, r.text().await.unwrap_or_default()); continue }
        let v: Value = r.json().await.unwrap();
        let id = v["id"].as_str().unwrap_or(&m.id).to_string();
        if let Some(b) = img {
            c.put(format!("{base}/api/kho/{id}/thumb")).bearer_auth(&token).body(b).send().await.unwrap().error_for_status().unwrap();
        }
        println!("{} {id} · {}", if exists { "cập nhật" } else { "thêm" }, m.fields.join(", "));
    }
}

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(String::as_str) {
        Some("anh") if a.len() >= 2 => anh(PathBuf::from(&a[1])).await,
        Some("nap") if a.len() >= 4 => nap(a[1].clone(), a[2].clone(), PathBuf::from(&a[3]), !a.iter().any(|x| x == "--khong-kem-tuongtac")).await,
        _ => eprintln!("Dùng: kho anh <thư mục kho> | kho nap <máy chủ> <token quản trị> <thư mục kho> [--khong-kem-tuongtac]"),
    }
}
