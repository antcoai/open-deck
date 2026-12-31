//! Thử tạo maket với tài khoản AI thật (tốn lượt): cargo run -p ai --example maket_thu -- <thư-mục-ra> <tài-khoản> <khổ> "<câu mô tả>"
//! In nội dung AI tách được, thời gian, mẫu được chọn; ảnh kết quả ở <thư-mục-ra>/<khổ>-<số>.jpg.
use ai::maket::{doan, Kho, Noi};
use ai::{AiConfig, AiService, FileDeck, NoScreens};
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (out, f, text) = (std::path::PathBuf::from(&a[1]), deck::format::find(&a[3]).expect("khổ không có"), &a[4]);
    std::fs::create_dir_all(&out).unwrap();
    let svc = AiService::new(AiConfig { data_dir: out.join("ai"), decks_dir: out.clone(), can_install: false, gemini_base: None, home_dir: None }, Arc::new(FileDeck::new()), Arc::new(NoScreens));
    let t = std::time::Instant::now();
    let n = svc.maket(text, f, None, Some(&a[2])).await.unwrap();
    println!("{:.1}s {n:#?}", t.elapsed().as_secs_f32());
    let n = Noi { loai: doan(text).unwrap_or(&n.loai).to_string(), ..n };
    let k = Kho::new(&out.join("kho"));
    let id = k.xep(f, Some(&n.loai))[0].id().to_string();
    let dir = k.tao(&out, f, &id, &n).unwrap();
    println!("mẫu {id} → {}", dir.display());
    let cap = capture::Capturer::launch(capture::LaunchOpts::default()).await.unwrap();
    let o = capture::CaptureOpts { width: Some(900), format: capture::ImageFormat::Jpeg(85), ..capture::CaptureOpts::thumbnail() };
    std::fs::write(dir.with_extension("jpg"), cap.capture_slide(&deck::load(&dir).unwrap(), 0, &o).await.unwrap()).unwrap();
    cap.close().await;
}
