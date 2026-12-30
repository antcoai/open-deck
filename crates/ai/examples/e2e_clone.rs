//! Chạy trọn trợ lý với tài khoản AI thật (tốn lượt): cargo run -p ai --example e2e_clone -- <thư-mục-ra> <tài-khoản> <kiểu> [ảnh]
//! kiểu: anh | web | phongcach | noidung | kho:<khổ> (vd kho:story, kho:poster-a3: tạo ấn phẩm theo khổ). Mỗi lần một bộ slide mới trong <thư-mục-ra>, in lời trợ lý và công cụ đã gọi.
use ai::deckops::{DeckView, FileDeck, Screenshotter};
use ai::prompt::new_deck_dir;
use ai::{AiConfig, AiService};
use serde_json::json;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

type BoxFut<'a, T> = std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>>;

/// Giống app/src/aictl.rs: chụp slide bằng Chrome ẩn.
struct Shots;
impl Screenshotter for Shots {
    fn shoot<'a>(&'a self, dv: &'a DeckView, files: &'a [String]) -> BoxFut<'a, Vec<Option<Vec<u8>>>> {
        Box::pin(async move {
            let none = vec![None; files.len()];
            let Ok(d) = deck::load(&dv.root) else { return none };
            let idx: Vec<usize> = files.iter().filter_map(|f| d.slides.iter().position(|s| &s.file == f)).collect();
            let Ok(cap) = capture::Capturer::launch(capture::LaunchOpts::default()).await else { return none };
            let out = Arc::new(Mutex::new(none));
            let (o2, f2, d2) = (out.clone(), files.to_vec(), d.clone());
            let _ = cap.capture_slides(&d, &idx, &capture::CaptureOpts::ai_still(), &capture::Cancel::new(), move |i, r| {
                if let (Ok(b), Some(f)) = (r, d2.slides.get(i).map(|s| s.file.clone())) {
                    if let Some(k) = f2.iter().position(|x| *x == f) { out_set(&o2, k, b) }
                }
            }).await;
            cap.close().await;
            let v = out.lock().unwrap().clone();
            v
        })
    }
}
fn out_set(o: &Arc<Mutex<Vec<Option<Vec<u8>>>>>, k: usize, b: Vec<u8>) { o.lock().unwrap()[k] = Some(b) }

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (out, acc, kind) = (PathBuf::from(&a[1]), a[2].clone(), a[3].as_str());
    std::fs::create_dir_all(&out).unwrap();
    let ops = Arc::new(FileDeck::new());
    let dir = match kind.strip_prefix("kho:") {
        Some(id) => ai::prompt::new_deck_dir_in(&out, id, deck::format::find(id).expect("khổ không có")).unwrap(),
        None => new_deck_dir(&out, kind).unwrap(),
    };
    ops.open_dir(&dir).unwrap();
    let cfg = AiConfig { data_dir: out.join("ai"), decks_dir: out.clone(), can_install: false, gemini_base: None, home_dir: None };
    let ai = AiService::new(cfg, ops.clone(), Arc::new(Shots));
    let mut files = vec![];
    if let Some(p) = a.get(4) {
        let i = ai.attach(&PathBuf::from(p).file_name().unwrap().to_string_lossy(), &std::fs::read(p).unwrap()).unwrap();
        files.push(json!({ "id": i.id, "name": i.name, "kind": i.kind }));
    }
    // câu giống clonemode.rs của app
    let text = match kind {
        "anh" => "[Clone ảnh] Dựng lại 1 ảnh đính kèm thành slide sao y bố cục (mỗi ảnh một slide, đúng vị trí, màu, font gần nhất, chữ sửa được).".to_string(),
        "web" => "[Clone trang web] Sao y bố cục trang https://www.rust-lang.org thành slide.\nYêu cầu thêm: lấy 2 màn đầu".to_string(),
        "phongcach" => "[Lấy phong cách] Lấy màu và font từ trang https://stripe.com, áp cho bộ slide.\nNội dung: 3 slide giới thiệu ứng dụng ghi chú cho học sinh".to_string(),
        k if k.starts_with("kho:") => "Làm ấn phẩm quảng bá cho lớp học bơi mùa hè cho trẻ 6–12 tuổi ở Hồ Tây, Hà Nội: khai giảng 15/6, học phí 1.200.000đ/10 buổi, giảm 10% cho người đăng ký trước 1/6, hotline 0912 345 678. Viết tiếng Việt.".to_string(),
        _ => "[Slide từ trang web] Làm bộ slide trình bày nội dung trang https://en.wikipedia.org/wiki/Ha_Long_Bay, giao diện theo chuẩn của bộ.\nYêu cầu thêm: 5 slide, tiếng Việt".to_string(),
    };
    let t = Instant::now();
    ai.api("send", vec![json!({ "text": text, "accountId": acc, "files": files })]).await.unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    while ai.running() || ai.queue_len() > 0 {
        tokio::time::sleep(Duration::from_millis(200)).await;
        if t.elapsed() > Duration::from_secs(1500) { println!("QUÁ GIỜ"); ai.stop(); break }
    }
    println!("xong sau {:?}, bộ: {}", t.elapsed(), dir.display());
    for m in ai.state()["messages"].as_array().unwrap() {
        for p in m["parts"].as_array().into_iter().flatten() {
            match p["t"].as_str() {
                Some("text") => println!("[{}] {}", m["role"], p["text"].as_str().unwrap_or("").chars().take(600).collect::<String>()),
                Some(t) => println!("  ({t}) {}", p.to_string().chars().take(300).collect::<String>()),
                None => {}
            }
        }
    }
}
