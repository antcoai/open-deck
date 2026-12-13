//! Thử clone trang web ngoài app: cargo run -p replica --example clone_web -- <url> <thư-mục-ra> [số màn]
//! Chép khuôn bộ slide, dựng slide, chụp lại và chấm điểm giống từng màn.
use std::path::{Path, PathBuf};

fn copy_dir(a: &Path, b: &Path) {
    std::fs::create_dir_all(b).unwrap();
    for e in std::fs::read_dir(a).unwrap().flatten() {
        let t = b.join(e.file_name());
        if e.path().is_dir() { copy_dir(&e.path(), &t) } else { std::fs::copy(e.path(), t).unwrap(); }
    }
}

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (url, out) = (&a[1], PathBuf::from(&a[2]));
    let screens: usize = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(3);
    let tpl = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ai/chuan/template");
    let _ = std::fs::remove_dir_all(&out);
    copy_dir(&tpl, &out);
    for e in std::fs::read_dir(out.join("slides")).unwrap().flatten() { std::fs::remove_file(e.path()).unwrap() }
    let cap = capture::Capturer::launch(capture::LaunchOpts::default()).await.unwrap();
    let t = std::time::Instant::now();
    let mut page = replica::web::read(&cap, url, screens).await.unwrap();
    println!("đọc trang: {:?}, {} phần tử, cao {}", t.elapsed(), page.layout.els.len(), page.layout.height);
    std::fs::create_dir_all(out.join("assets/web")).unwrap();
    let o2 = out.clone();
    let r = replica::pipeline::layout(&mut page, &out, screens, false, |name, b| {
        std::fs::write(o2.join("assets/web").join(name), b).map_err(|e| e.to_string())?;
        Ok(format!("../assets/web/{name}"))
    }).await.unwrap();
    println!("tài nguyên {} (hỏng {}), font {:?}", r.assets, r.failed_assets, r.fonts);
    let mut list = String::new();
    for (i, s) in r.slides.iter().enumerate() {
        let f = format!("{:02}-web.html", i + 1);
        std::fs::write(out.join("slides").join(&f), &s.html).unwrap();
        std::fs::write(out.join(format!("goc-{:02}.png", i + 1)), &page.screens[i]).unwrap();
        list += &format!("  {{ file: {:?}, title: {:?} }},\n", f, s.title);
    }
    let cfg = std::fs::read_to_string(out.join("assets/config.js")).unwrap();
    let start = cfg.find("window.SLIDES = [").unwrap();
    std::fs::write(out.join("assets/config.js"), format!("{}window.SLIDES = [\n{list}];\n", &cfg[..start])).unwrap();
    let deck = deck::load(&out).unwrap();
    for i in 0..deck.slides.len() {
        let opts = capture::CaptureOpts { width: Some(1920), final_state: true, format: capture::ImageFormat::Png, wait_ms: 1500, ..capture::CaptureOpts::thumbnail() };
        let shot = cap.capture_slide(&deck, i, &opts).await.unwrap();
        std::fs::write(out.join(format!("ban-{:02}.png", i + 1)), &shot).unwrap();
        let (g, b) = (replica::img::load(&page.screens[i]).unwrap(), replica::img::load(&shot).unwrap());
        let c = replica::img::compare(&g, &b);
        std::fs::write(out.join(format!("so-{:02}.png", i + 1)), replica::img::png(&replica::img::compare_sheet(&g, &b))).unwrap();
        println!("màn {}: giống {} · lệch {:?}", i + 1, c.score, c.worst);
    }
    cap.close().await;
}
