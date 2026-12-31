//! Chụp ảnh xem trước cho mẫu maket chung: `cargo run -p ai --example maket_anh` → crates/ai/maket/anh/<id>.jpg (cần Chrome).
//! Thêm mẫu mới thì tạo sẵn file ảnh rỗng để biên dịch được, rồi chạy lệnh này. Tham số: thư mục ảnh, bề ngang (mặc định 480).

use ai::maket::{chung_html, dang, CHUNG};

#[tokio::main]
async fn main() {
    let mut a = std::env::args().skip(1);
    let out = a.next().map(std::path::PathBuf::from).unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("maket/anh"));
    let width: u32 = a.next().and_then(|s| s.parse().ok()).unwrap_or(480);
    std::fs::create_dir_all(&out).unwrap();
    let cap = capture::Capturer::launch(capture::LaunchOpts::default()).await.expect("không mở được Chrome");
    for id in ["phong-hoi-truong", "bang-ron", "phuon-doc"] {
        let f = deck::format::find(id).unwrap();
        let tmp = std::env::temp_dir().join(format!("maket-anh-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let root = ai::prompt::new_deck_dir_in(&tmp, id, f).unwrap();
        let ms: Vec<_> = CHUNG.iter().filter(|m| dang(f) == Some(m.dang)).collect();
        let mut list = vec![];
        for m in &ms {
            std::fs::write(root.join("slides").join(format!("{}.html", m.id)), chung_html(m, f)).unwrap();
            list.push(format!("{{ file: \"{}.html\", title: \"x\" }}", m.id));
        }
        std::fs::write(root.join("assets/config.js"), format!("window.DECK = {{ size: [{}, {}], format: \"{id}\", title: \"Maket\" }};\nwindow.SLIDES = [{}];\n", f.w, f.h, list.join(","))).unwrap();
        let d = deck::load(&root).unwrap();
        let w = if f.h > f.w { width / 2 } else { width };
        cap.thumbnails(&d, w, 82, &capture::Cancel::new(), |i, r| match r {
            Ok(b) => { std::fs::write(out.join(format!("{}.jpg", ms[i].id)), b).unwrap(); println!("ảnh {}", ms[i].id) }
            Err(e) => eprintln!("lỗi {}: {e}", ms[i].id),
        }).await.unwrap();
        let _ = std::fs::remove_dir_all(&tmp);
    }
    cap.close().await;
}
