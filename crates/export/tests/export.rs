//! Kiểm tra từng kiểu xuất. Bộ slide: OPENDECK_TEST_DECK nếu có, không thì một bộ nhỏ tự tạo.
//! Bài cần Chrome có #[ignore]: `cargo test -p export -- --ignored`.

use export::*;
use std::io::Read;
use std::path::{Path, PathBuf};

fn tmp(name: &str) -> PathBuf {
    let base = std::env::var_os("OPENDECK_TEST_TMP").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let d = base.join(format!("exp-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Bộ nhỏ: phông qua CSS url(), ảnh ghép đường dẫn bằng code, ảnh không dùng (không được nhúng).
fn mini_deck(dir: &Path) -> deck::Deck {
    for d in ["slides", "assets/img", "assets/fonts", ".hp-backup"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    std::fs::write(dir.join("deck.json"), r#"{"title":"Bộ thử: <xuất>","size":[800,450],"slides":[{"file":"slides/a.html","title":"Mở đầu","notes":"Chào mọi người\n\nDòng 3 & <b>"},{"file":"slides/b.html","title":"Hai"}]}"#).unwrap();
    std::fs::write(dir.join("assets/style.css"), "@font-face{font-family:X;src:url(fonts/x.woff2)}body{margin:0;font-family:X,sans-serif}").unwrap();
    std::fs::write(dir.join("assets/fonts/x.woff2"), b"wOF2fake").unwrap();
    std::fs::write(dir.join("assets/img/p1.png"), b"\x89PNGfake").unwrap();
    std::fs::write(dir.join("assets/img/unused.png"), b"\x89PNGfake").unwrap();
    std::fs::write(dir.join(".hp-backup/old.html"), "cũ").unwrap();
    std::fs::write(dir.join("slides/a.html"), "<!doctype html><html><head><link rel=stylesheet href=\"../assets/style.css\"></head><body><h1 style=\"position:absolute;left:40px;top:40px;margin:0;font:700 56px sans-serif\">Xin chào Việt Nam</h1><p style=\"position:absolute;left:40px;top:200px;margin:0;font:24px sans-serif\">Dòng thứ hai</p><aside class=notes>BÍ MẬT</aside><script>const n=1;const src='../assets/img/p'+n+'.png';console.log(location.pathname)</script></body></html>").unwrap();
    std::fs::write(dir.join("slides/b.html"), "<!doctype html><body style='background:#234'><div style='color:#fff;font:40px sans-serif;margin:40px'>Slide hai</div></body>").unwrap();
    deck::load(dir).unwrap()
}

fn test_deck(scratch: &Path) -> deck::Deck {
    match std::env::var_os("OPENDECK_TEST_DECK") {
        Some(p) => {
            // làm trên bản sao: không ghi gì vào bộ gốc
            let dst = scratch.join("deck");
            copy_dir(Path::new(&p), &dst);
            deck::load(&dst).unwrap()
        }
        None => mini_deck(&scratch.join("deck")),
    }
}

fn copy_dir(a: &Path, b: &Path) {
    std::fs::create_dir_all(b).unwrap();
    for e in std::fs::read_dir(a).unwrap().flatten() {
        let t = b.join(e.file_name());
        if e.file_type().unwrap().is_dir() { copy_dir(&e.path(), &t) } else { std::fs::copy(e.path(), t).unwrap(); }
    }
}

fn no_progress() -> impl Fn(usize, usize) + Send + Sync {
    |_, _| {}
}

// ───── kiểm định dạng ─────

fn check_pdf(bytes: &[u8], pages: usize, dir: &Path) -> String {
    let doc = lopdf::Document::load_mem(bytes).expect("PDF đọc được");
    assert_eq!(doc.get_pages().len(), pages, "số trang");
    let f = dir.join("check.pdf");
    std::fs::write(&f, bytes).unwrap();
    // chữ lấy ra được (lớp chữ vô hình)
    let mut out = std::process::Command::new("pdftotext").args(["-enc", "UTF-8"]).arg(&f).arg("-").output();
    #[cfg(windows)]
    if out.is_err() {
        let git_pdf = std::path::Path::new(r"C:\Program Files\Git\mingw64\bin\pdftotext.exe");
        if git_pdf.is_file() {
            out = std::process::Command::new(git_pdf).args(["-enc", "UTF-8"]).arg(&f).arg("-").output();
        }
    }
    match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).into_owned(),
        _ => {
            eprintln!("không có pdftotext, dùng lopdf");
            doc.extract_text(&(1..=pages as u32).collect::<Vec<_>>()).unwrap_or_default()
        }
    }
}

fn unzip(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut a = ::zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("zip đọc được");
    (0..a.len())
        .map(|i| {
            let mut f = a.by_index(i).unwrap();
            let mut b = Vec::new();
            f.read_to_end(&mut b).unwrap();
            (f.name().to_string(), b)
        })
        .collect()
}

fn well_formed(name: &str, b: &[u8]) {
    let mut r = quick_xml::Reader::from_reader(b);
    let mut buf = Vec::new();
    let mut depth = 0i32;
    loop {
        match r.read_event_into(&mut buf) {
            Ok(quick_xml::events::Event::Eof) => break,
            Ok(quick_xml::events::Event::Start(_)) => depth += 1,
            Ok(quick_xml::events::Event::End(_)) => depth -= 1,
            Ok(_) => {}
            Err(e) => panic!("{name}: XML hỏng: {e}"),
        }
        buf.clear();
    }
    assert_eq!(depth, 0, "{name}: thẻ không khép");
}

fn check_pptx(bytes: &[u8], deck: &deck::Deck) -> String {
    let files = unzip(bytes);
    assert_eq!(files[0].0, "[Content_Types].xml");
    for (n, b) in &files {
        if n.ends_with(".xml") || n.ends_with(".rels") {
            well_formed(n, b);
        }
    }
    let names: Vec<&str> = files.iter().map(|f| f.0.as_str()).collect();
    let slides = names.iter().filter(|n| n.starts_with("ppt/slides/slide") && n.ends_with(".xml")).count();
    assert_eq!(slides, deck.slides.len());
    assert_eq!(names.iter().filter(|n| n.starts_with("ppt/media/image")).count(), deck.slides.len());
    let ct = String::from_utf8_lossy(&files[0].1).into_owned();
    let pres = String::from_utf8_lossy(&files.iter().find(|f| f.0 == "ppt/presentation.xml").unwrap().1).into_owned();
    assert_eq!(pres.matches("<p:sldId ").count(), deck.slides.len());
    let mut all_text = String::new();
    for (i, s) in deck.slides.iter().enumerate() {
        let n = i + 1;
        assert!(ct.contains(&format!("/ppt/slides/slide{n}.xml")));
        let note = files.iter().find(|f| f.0 == format!("ppt/notesSlides/notesSlide{n}.xml"));
        assert_eq!(note.is_some(), !s.notes.is_empty(), "ghi chú slide {n}");
        if let Some(nf) = note {
            let x = String::from_utf8_lossy(&nf.1);
            let first = s.notes.lines().find(|l| !l.is_empty()).unwrap();
            let esc = first.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
            assert!(x.contains(&esc), "ghi chú slide {n} thiếu chữ");
        }
        let sx = String::from_utf8_lossy(&files.iter().find(|f| f.0 == format!("ppt/slides/slide{n}.xml")).unwrap().1).into_owned();
        all_text += &sx;
    }
    all_text
}

// ───── không cần Chrome ─────

fn fake_shot(text: &str) -> SlideShot {
    let line = capture::TextLine { text: text.into(), x: 40.0, y: 40.0, w: 400.0, h: 60.0 };
    let run = capture::TextRun { text: text.into(), font_size: 56.0, bold: true, italic: false, underline: false, strike: false, letter_spacing: 0.0, font: "Be Vietnam Pro".into(), color: capture::Color { hex: "1A1C1F".into(), alpha: 0.5 } };
    let b = capture::TextBox { x: 40.0, y: 40.0, w: 400.0, h: 67.2, align: "center".into(), line_height: 67.2, lines: vec![vec![run]] };
    SlideShot { jpeg: vec![0xFF, 0xD8, 0xFF, 0xD9], w: 1200, h: 675, text: capture::SlideText { lines: vec![line], boxes: vec![b] } }
}

#[test]
fn pdf_structure() {
    let d = tmp("pdf");
    let pages = vec![fake_shot("Xin chào Việt Nam"), fake_shot("Trang hai — số 2")];
    let b = pdf(&pages, (800, 450), "Tiêu đề: thử");
    assert!(b.starts_with(b"%PDF-1.7\n"));
    let doc = lopdf::Document::load_mem(&b).unwrap();
    assert_eq!(doc.get_pages().len(), 2);
    // trang = cỡ slide × 0,75
    let p1 = doc.get_pages()[&1];
    let mb = doc.get_object(p1).unwrap().as_dict().unwrap().get(b"MediaBox").unwrap().as_array().unwrap().clone();
    assert_eq!(mb[2].as_float().unwrap(), 600.0);
    assert_eq!(mb[3].as_float().unwrap(), 337.5);
    let text = check_pdf(&b, 2, &d);
    assert!(text.contains("Xin chào Việt Nam"), "{text}");
    assert!(text.contains("Trang hai — số 2"), "{text}");
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn pdf_in_an_dung_co_that_co_le_xen() {
    let d = tmp("pdfprint");
    let pages = vec![fake_shot("Poster")];
    let b = pdf_print(&pages, (1754, 2480), (297.0, 420.0), "Poster");
    let doc = lopdf::Document::load_mem(&b).unwrap();
    let pg = doc.get_object(doc.get_pages()[&1]).unwrap().as_dict().unwrap().clone();
    let r = |k: &[u8]| pg.get(k).unwrap().as_array().unwrap().iter().map(|x| x.as_float().unwrap() as f64).collect::<Vec<f64>>();
    let mm = |pt: f64| pt * 25.4 / 72.0;
    let (t, bl, m) = (r(b"TrimBox"), r(b"BleedBox"), r(b"MediaBox"));
    assert!((mm(t[2] - t[0]) - 297.0).abs() < 0.01 && (mm(t[3] - t[1]) - 420.0).abs() < 0.01, "{t:?}");
    assert!((mm(t[0] - bl[0]) - 3.0).abs() < 0.01, "lề xén 3 mm: {bl:?}");
    assert!((mm(m[2]) - (297.0 + 20.0)).abs() < 0.01, "giấy = xén + 2×(3+7) mm: {m:?}");
    let text = check_pdf(&b, 1, &d);
    assert!(text.contains("Poster"));
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn pptx_structure() {
    let d = tmp("pptx");
    let dk = mini_deck(&d.join("deck"));
    let shots = [fake_shot("Xin chào <Việt Nam> & bạn"), fake_shot("Hai")];
    let slides: Vec<PptxSlide> = shots.iter().zip(&dk.slides).map(|(p, s)| PptxSlide { jpeg: &p.jpeg, boxes: &p.text.boxes, notes: &s.notes }).collect();
    let b = pptx(&slides, dk.size, &dk.title);
    let xml = check_pptx(&b, &dk);
    assert!(xml.contains("Xin chào &lt;Việt Nam&gt; &amp; bạn"));
    assert!(xml.contains(r#"sz="4200" b="1""#), "cỡ chữ 56px → 42pt");
    assert!(xml.contains(r#"<a:alpha val="50000"/>"#));
    assert!(xml.contains(r#"algn="ctr""#));
    assert!(xml.contains(r#"<a:ext cx="7620000" cy="4286250"/>"#), "ảnh nền phủ cả slide 800×450");
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn no_notes_no_notes_master() {
    let shots = [fake_shot("A")];
    let b = pptx(&[PptxSlide { jpeg: &shots[0].jpeg, boxes: &shots[0].text.boxes, notes: "" }], (1920, 1080), "x");
    let names: Vec<String> = unzip(&b).into_iter().map(|f| f.0).collect();
    assert!(!names.iter().any(|n| n.contains("notes")));
}

#[tokio::test]
async fn html_self_contained() {
    let d = tmp("html");
    let dk = test_deck(&d);
    let out = d.join(file_name(&dk, Kind::Html));
    let seen = std::sync::Mutex::new(Vec::new());
    export_deck(Kind::Html, &dk, &out, None, &Cancel::new(), &|a, b| seen.lock().unwrap().push((a, b))).await.unwrap();
    assert_eq!(seen.into_inner().unwrap().last(), Some(&(dk.slides.len(), dk.slides.len())));
    let h = std::fs::read_to_string(&out).unwrap();
    let url = regex::Regex::new(r#"https?://[^\s"'<>)]+"#).unwrap();
    let ext = |s: &str| url.find_iter(s).map(|m| m.as_str().to_string()).filter(|u| !u.starts_with("http://www.w3.org/")).collect::<Vec<_>>();
    assert!(ext(&h).is_empty(), "còn địa chỉ ngoài: {:?}", ext(&h));
    // đọc bảng file nhúng
    let data_at = h.rfind("})({").unwrap() + 3;
    let json_end = h.rfind(")</script></body></html>").unwrap();
    let v: serde_json::Value = serde_json::from_str(&h[data_at..json_end]).unwrap();
    let files = v["files"].as_object().unwrap();
    let blob = regex::Regex::new(r#"<script type="text/plain" id="f(\d+)">([A-Za-z0-9+/=]*)</script>"#).unwrap();
    let bodies: std::collections::HashMap<usize, Vec<u8>> = blob.captures_iter(&h).map(|c| (c[1].parse().unwrap(), base64::Engine::decode(&base64::engine::general_purpose::STANDARD, &c[2]).unwrap())).collect();
    assert_eq!(bodies.len(), files.len());
    for s in &dk.slides {
        assert!(files.contains_key(&s.file), "thiếu {}", s.file);
    }
    // mọi url(...) tương đối trong CSS nhúng đều trỏ tới file đã nhúng; file nhúng không gọi ra ngoài
    let css_url = regex::Regex::new(r#"url\(\s*['"]?([^'")]+)['"]?\s*\)"#).unwrap();
    for (p, meta) in files {
        let body = &bodies[&(meta[0].as_u64().unwrap() as usize)];
        if p.ends_with(".css") || p.ends_with(".html") || p.ends_with(".js") {
            let t = String::from_utf8_lossy(body);
            assert!(ext(&t).is_empty(), "{p} còn địa chỉ ngoài: {:?}", ext(&t));
            assert!(!t.contains("location.pathname"), "{p}: location.pathname chưa đổi");
        }
        if p.ends_with(".css") {
            let t = String::from_utf8_lossy(body);
            let dir = p.rsplit_once('/').map(|x| x.0).unwrap_or("");
            for c in css_url.captures_iter(&t) {
                let u = &c[1];
                if u.starts_with("data:") || u.starts_with('#') || u.starts_with("%23") {
                    continue;
                }
                let mut parts: Vec<&str> = dir.split('/').filter(|s| !s.is_empty()).collect();
                for s in u.split(['?', '#']).next().unwrap().split('/') {
                    match s { ".." => { parts.pop(); } "." | "" => {} s => parts.push(s) }
                }
                assert!(files.contains_key(&parts.join("/")), "{p}: {u} chưa nhúng");
            }
        }
    }
    if std::env::var_os("OPENDECK_TEST_DECK").is_none() {
        assert!(files.contains_key("assets/img/p1.png"), "ảnh ghép đường dẫn bằng code phải được nhúng");
        assert!(!files.contains_key("assets/img/unused.png"));
    }
    eprintln!("HTML {} KB, {} file nhúng", h.len() / 1024, files.len());
    if std::env::var_os("OPENDECK_KEEP").is_none() {
        let _ = std::fs::remove_dir_all(d);
    }
}

#[tokio::test]
async fn cancel_leaves_nothing() {
    let d = tmp("cancel");
    let dk = mini_deck(&d.join("deck"));
    let c = Cancel::new();
    c.cancel();
    let out = d.join("x.html");
    let e = export_deck(Kind::Html, &dk, &out, None, &c, &no_progress()).await.unwrap_err();
    assert_eq!(e.to_string(), "Đã dừng");
    assert!(!out.exists() && !d.join("x.html.dang-xuat").exists());
    let e = export_deck(Kind::Pdf, &dk, &d.join("x.pdf"), None, &Cancel::new(), &no_progress()).await.unwrap_err();
    assert!(matches!(e, ExportError::NoChrome));
    assert_eq!("docx".parse::<Kind>().unwrap_err().to_string(), "Không xuất được kiểu docx");
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn names() {
    let d = tmp("names");
    let mut dk = mini_deck(&d.join("deck"));
    assert_eq!(file_name(&dk, Kind::Pdf), "Bộ thử- -xuất-.pdf");
    dk.title = "  ".into();
    assert_eq!(file_name(&dk, Kind::Pptx), "bo-slide.pptx");
    // ảnh: nhiều trang gói .zip, một trang là .png
    assert_eq!(file_name(&dk, Kind::Images), "bo-slide.zip");
    dk.slides.truncate(1);
    assert_eq!(file_name(&dk, Kind::Images), "bo-slide.png");
    assert_eq!(export::image_scale((1080, 1920)), 2.0);
    assert!((export::image_scale((900, 2400)) - 4096.0 / 2400.0).abs() < 1e-9);
    // băng rôn 0,8×5 m (3750×600): ~50 ppi ở cỡ thật = 9843 px
    let s = export::scale_for((3750, 600), Some((5000.0, 800.0)));
    assert!((3750.0 * s - 5000.0 / 25.4 * 50.0).abs() < 1.0, "{s}");
    assert_eq!(export::scale_for((1754, 2480), Some((297.0, 420.0))), export::image_scale((1754, 2480)));
    assert_eq!(default_zip_path(Path::new("/a/b/demo"), None), PathBuf::from("/a/b/demo.zip"));
    assert_eq!(default_zip_path(Path::new("/c/x"), Some(Path::new("/a/Bai.ZIP"))), PathBuf::from("/a/Bai-da-sua.zip"));
    assert_eq!(default_zip_path(Path::new("/c/x"), Some(Path::new("/a/b.hpdeck"))), PathBuf::from("/a/b-da-sua.zip"));
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn zip_round_trip() {
    let d = tmp("zip");
    let dk = test_deck(&d);
    std::fs::create_dir_all(dk.root.join(".hp-backup")).unwrap();
    std::fs::write(dk.root.join(".hp-backup/x.html"), "cũ").unwrap();
    std::fs::write(dk.root.join(".DS_Store"), "rác").unwrap();
    // đích nằm trong chính thư mục bộ: không được tự nén chính nó
    let dest = dk.root.join("goi.zip");
    std::fs::write(&dest, "cũ").unwrap();
    export_zip(&dk.root, &dest).unwrap();
    let names: Vec<String> = unzip(&std::fs::read(&dest).unwrap()).into_iter().map(|f| f.0).collect();
    assert!(!names.iter().any(|n| n.starts_with(".hp-backup") || n.ends_with(".DS_Store") || n == "goi.zip" || n.ends_with(".dang-xuat")), "{names:?}");
    let back = deck::open_package(&dest, &d.join("cache")).unwrap();
    assert_eq!(back.title, dk.title);
    assert_eq!(back.size, dk.size);
    assert_eq!(back.slides, dk.slides);
    for s in &dk.slides {
        assert_eq!(std::fs::read(back.root.join(&s.file)).unwrap(), std::fs::read(dk.root.join(&s.file)).unwrap());
    }
    let _ = std::fs::remove_dir_all(d);
}

// ───── cần Chrome ─────

async fn chrome(d: &Path) -> Capturer {
    let c = Capturer::launch(capture::LaunchOpts { user_data_dir: Some(d.join("profile")), ..Default::default() }).await.expect("mở Chrome");
    eprintln!("chrome pid {:?}", c.pid());
    c
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "cần Chrome"]
async fn pdf_and_pptx_from_chrome() {
    let d = tmp("chrome");
    let dk = test_deck(&d);
    let cap = chrome(&d).await;
    let n = dk.slides.len();
    let t0 = std::time::Instant::now();
    let pdf_out = d.join(file_name(&dk, Kind::Pdf));
    let steps = std::sync::Mutex::new(Vec::new());
    export_deck(Kind::Pdf, &dk, &pdf_out, Some(&cap), &Cancel::new(), &|a, b| steps.lock().unwrap().push((a, b))).await.unwrap();
    eprintln!("PDF {} trang trong {:?}, {} KB", n, t0.elapsed(), std::fs::metadata(&pdf_out).unwrap().len() / 1024);
    let steps = steps.into_inner().unwrap();
    assert_eq!(steps.len(), n);
    assert_eq!(steps.last(), Some(&(n, n)));
    let text = check_pdf(&std::fs::read(&pdf_out).unwrap(), n, &d);
    let first_line = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    eprintln!("chữ trong PDF: {} ký tự; dòng đầu: {first_line:?}", text.chars().count());
    assert!(text.chars().filter(|c| c.is_alphabetic()).count() > 20 * n.min(3), "PDF gần như không có chữ");
    assert!(!text.contains("BÍ MẬT"));

    let t0 = std::time::Instant::now();
    let pptx_out = d.join(file_name(&dk, Kind::Pptx));
    export_deck(Kind::Pptx, &dk, &pptx_out, Some(&cap), &Cancel::new(), &no_progress()).await.unwrap();
    eprintln!("PPTX trong {:?}, {} KB", t0.elapsed(), std::fs::metadata(&pptx_out).unwrap().len() / 1024);
    let xml = check_pptx(&std::fs::read(&pptx_out).unwrap(), &dk);
    let boxes = xml.matches("txBox=\"1\"").count();
    eprintln!("{boxes} ô chữ trong PPTX");
    assert!(boxes >= n, "mỗi slide phải có ô chữ");

    // dừng giữa chừng: báo "Đã dừng", không để lại file
    let c = Cancel::new();
    let c2 = c.clone();
    let out = d.join("dung.pdf");
    let e = export_deck(Kind::Pdf, &dk, &out, Some(&cap), &c, &move |done, _| if done >= 1 { c2.cancel() }).await.unwrap_err();
    assert_eq!(e.to_string(), "Đã dừng");
    assert!(!out.exists() && !d.join("dung.pdf.dang-xuat").exists());
    cap.close().await;
    if std::env::var_os("OPENDECK_KEEP").is_none() {
        let _ = std::fs::remove_dir_all(d);
    } else {
        eprintln!("giữ lại {}", d.display());
    }
}

#[test]
fn html_public_has_no_notes() {
    let d = tmp("htmlpub");
    std::fs::create_dir_all(d.join("slides")).unwrap();
    std::fs::write(d.join("deck.json"), r#"{"title":"T","slides":["slides/a.html"]}"#).unwrap();
    std::fs::write(d.join("slides/a.html"), r#"<html><body><h1>Chào</h1><aside class="notes">BÍ MẬT diễn giả</aside></body></html>"#).unwrap();
    let dk = deck::load(&d).unwrap();
    let decode = |p: &std::path::Path| {
        let h = std::fs::read_to_string(p).unwrap();
        let blob = regex::Regex::new(r#"<script type="text/plain" id="f\d+">([A-Za-z0-9+/=]*)</script>"#).unwrap();
        blob.captures_iter(&h).map(|c| String::from_utf8_lossy(&base64::Engine::decode(&base64::engine::general_purpose::STANDARD, &c[1]).unwrap()).into_owned()).collect::<String>()
    };
    let (a, b) = (d.join("a.html"), d.join("b.html"));
    export::html(&dk, &a, &|| false).unwrap();
    export::html_public(&dk, &b, &|| false).unwrap();
    assert!(decode(&a).contains("BÍ MẬT"));
    let pub_ = decode(&b);
    assert!(!pub_.contains("BÍ MẬT") && pub_.contains("Chào"));
    let _ = std::fs::remove_dir_all(d);
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "cần Chrome"]
async fn images_from_chrome() {
    let d = tmp("images");
    let mut dk = mini_deck(&d.join("deck"));
    let cap = chrome(&d).await;
    // nhiều trang → .zip có từng ảnh PNG đúng cỡ (gấp 2)
    let out = d.join(file_name(&dk, Kind::Images));
    export_deck(Kind::Images, &dk, &out, Some(&cap), &Cancel::new(), &no_progress()).await.unwrap();
    let files = unzip(&std::fs::read(&out).unwrap());
    assert_eq!(files.len(), 2);
    assert!(files[0].0.starts_with("01-") && files[0].0.ends_with(".png"), "{}", files[0].0);
    let png = &files[0].1;
    assert_eq!(&png[1..4], b"PNG");
    let (w, h) = (u32::from_be_bytes(png[16..20].try_into().unwrap()), u32::from_be_bytes(png[20..24].try_into().unwrap()));
    assert_eq!((w, h), (1600, 900));
    // một trang → .png
    dk.slides.truncate(1);
    let one = d.join(file_name(&dk, Kind::Images));
    export_deck(Kind::Images, &dk, &one, Some(&cap), &Cancel::new(), &no_progress()).await.unwrap();
    assert_eq!(&std::fs::read(&one).unwrap()[1..4], b"PNG");
    cap.close().await;
    let _ = std::fs::remove_dir_all(d);
}

/// Bộ trang web nhỏ: 3 mục, một mục mất data-id.
fn web_deck(dir: &Path) -> deck::Deck {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir.join("slides")).unwrap();
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    std::fs::write(dir.join("deck.json"), r#"{"title":"Trang thử","size":[1440,900],"format":"web-page","slides":[{"file":"slides/01-dau-trang.html","title":"Đầu trang","notes":"BÍ MẬT GHI CHÚ"},{"file":"slides/02-gioi-thieu.html","title":"Giới thiệu"},{"file":"slides/03-lien-he.html","title":"Liên hệ"}]}"#).unwrap();
    std::fs::write(dir.join("assets/web.css"), "body{margin:0}").unwrap();
    std::fs::write(dir.join("slides/01-dau-trang.html"), r##"<!doctype html><html><head><link rel="stylesheet" href="../assets/web.css"></head><body class="web" data-id="dau-trang"><a href="#lien-he">Liên hệ</a><aside class="notes">BÍ MẬT</aside></body></html>"##).unwrap();
    std::fs::write(dir.join("slides/02-gioi-thieu.html"), r#"<!doctype html><html><head><link rel="stylesheet" href="../assets/web.css"></head><body class="web"><h2>Giới thiệu</h2></body></html>"#).unwrap();
    std::fs::write(dir.join("slides/03-lien-he.html"), r#"<!doctype html><html><head></head><body class="web" data-id="lien-he"><p>0900</p></body></html>"#).unwrap();
    deck::load(dir).unwrap()
}

#[tokio::test]
async fn web_html_co_du_muc() {
    let d = tmp("web");
    let dk = web_deck(&d);
    assert!(dk.is_web());
    let out = d.join("trang.html");
    export::web_html(&dk, &out, &|| false, true).unwrap();
    let h = std::fs::read_to_string(&out).unwrap();
    assert!(h.contains(r#"name="viewport""#) && h.contains(r#"property="og:title" content="Trang thử""#));
    assert!(!h.contains("<nav>"), "trang web không có thanh chuyển slide");
    // vh trong mục tính theo màn hình người xem (--ovh), không theo khung tự giãn → không cao mãi
    assert!(h.contains("var(--ovh, 1vh)") && h.contains("deck: 'vh'"));
    let data_at = h.rfind("})({").unwrap() + 3;
    let json_end = h.rfind(")</script></body></html>").unwrap();
    let v: serde_json::Value = serde_json::from_str(&h[data_at..json_end]).unwrap();
    let ids: Vec<&str> = v["sections"].as_array().unwrap().iter().map(|s| s["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["dau-trang", "gioi-thieu", "lien-he"]);
    // ghi chú không đi theo (cả trong mục lẫn deck.json)
    let blob = regex::Regex::new(r#"<script type="text/plain" id="f(\d+)">([A-Za-z0-9+/=]*)</script>"#).unwrap();
    for c in blob.captures_iter(&h) {
        let b = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, &c[2]).unwrap();
        assert!(!String::from_utf8_lossy(&b).contains("BÍ MẬT"));
    }
    assert!(!h.contains("BÍ MẬT"));
    // Kind::Html với bộ trang web cũng ra trang web
    let out2 = d.join(file_name(&dk, Kind::Html));
    export_deck(Kind::Html, &dk, &out2, None, &Cancel::new(), &|_, _| {}).await.unwrap();
    assert!(std::fs::read_to_string(&out2).unwrap().contains(r#""sections":"#));
}

#[test]
fn section_id_khi_mat_data_id() {
    assert_eq!(export::section_id("slides/02-gioi-thieu.html", "<body class=\"web\">"), "gioi-thieu");
    assert_eq!(export::section_id("slides/02-gioi-thieu.html", "<body class='web' data-id='abc'>"), "abc");
    assert_eq!(export::section_id("slides/09.html", ""), "muc-09");
    // tên file có dấu, data-id chữ hoa: cùng quy tắc với máy chủ (chữ thường không dấu, số, gạch ngang)
    assert_eq!(export::section_id("slides/02-giới-thiệu.html", ""), "gioi-thieu");
    assert_eq!(export::section_id("x.html", "<body data-id=\"GioiThieu\">"), "gioithieu");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "cần Chrome và ffmpeg"]
async fn video_va_gif_tu_chrome() {
    let d = tmp("motion");
    let mut dk = mini_deck(&d.join("deck"));
    // hiệu ứng CSS 1 giây để có chuyển động thật
    std::fs::write(d.join("deck/slides/b.html"), "<!doctype html><style>@keyframes m{from{transform:translateX(0)}to{transform:translateX(500px)}}div{width:100px;height:100px;background:#e33;animation:m 1s linear both}</style><body style='margin:0;background:#fff'><div></div></body>").unwrap();
    dk.slides.remove(0);
    let cap = chrome(&d).await;
    for k in [Kind::Mp4, Kind::Gif] {
        let out = d.join(file_name(&dk, k));
        export_deck(k, &dk, &out, Some(&cap), &Cancel::new(), &no_progress()).await.unwrap();
        let b = std::fs::read(&out).unwrap();
        assert!(b.len() > 1000, "{k:?} quá nhỏ");
        if k == Kind::Gif { assert!(b.starts_with(b"GIF89a")) } else { assert_eq!(&b[4..8], b"ftyp") }
        assert!(!PathBuf::from(format!("{}.dang-xuat.khung", out.display())).exists());
    }
    // khung hình đầu và giữa khác nhau (có chuyển động), đúng số khung theo thời lượng tự tính (1 + 1,5 giây → 2,5 giây)
    let f = cap.record_frames(&dk, 0, 10, 400, None, &Cancel::new(), &|_, _| {}).await.unwrap();
    assert_eq!(f.len(), 25);
    assert_ne!(f[0], f[5]);
    assert_eq!(f[20], f[24]);
    // số tự nhảy chạy theo đồng hồ ảo: giữa chừng khác 0 và khác số cuối, cuối cùng đúng số cuối
    std::fs::write(d.join("deck/slides/b.html"), "<!doctype html><body style='margin:0;background:#fff;font:120px sans-serif'><span id=n>0</span><script>let run=0;function start(){const me=++run;let t0;document.getElementById('n').textContent=0;const tick=t=>{if(me!==run)return;t0??=t;const p=Math.min(1,(t-t0)/2000);document.getElementById('n').textContent=Math.round(p*100);if(p<1)requestAnimationFrame(tick)};setTimeout(()=>requestAnimationFrame(tick),300)}window.replay=start;start()</script></body>").unwrap();
    let f = cap.record_frames(&dk, 0, 10, 400, Some(3.0), &Cancel::new(), &|_, _| {}).await.unwrap();
    assert_eq!(f[0], f[2], "chưa tới 300 ms: vẫn là 0");
    assert_ne!(f[10], f[2]);
    assert_ne!(f[10], f[29]);
    assert_eq!(f[26], f[29], "sau 2,3 giây đã đứng ở số cuối");
    cap.close().await;
    let _ = std::fs::remove_dir_all(d);
}
