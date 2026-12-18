//! PDF: mỗi trang là ảnh chụp slide, phủ một lớp chữ vô hình để tìm và sao chép được (port src/export/pdf.js).
//! Ghi PDF trực tiếp (giống hệt bản JS, từng byte) — chỉ cần zlib cho luồng nén; `lopdf` dùng để kiểm thử.

use capture::{SlideShot, TextLine};
use flate2::{write::ZlibEncoder, Compression};
use std::io::Write;

/// Chuỗi → mã UTF-16 dạng hex (mã hoá Identity-H, ToUnicode ánh xạ thẳng).
fn hex(s: &str) -> String {
    s.encode_utf16().map(|u| format!("{u:04x}")).collect()
}

/// Số theo kiểu `String(n)` của JS (1440 → "1440", 1024.5 → "1024.5").
pub(crate) fn js_num(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 { format!("{}", v as i64) } else { format!("{v}") }
}

fn deflate(b: &[u8]) -> Vec<u8> {
    let mut e = ZlibEncoder::new(Vec::new(), Compression::default());
    e.write_all(b).unwrap();
    e.finish().unwrap()
}

fn text_layer(lines: &[TextLine], h: f64, k: f64, o: f64) -> String {
    lines
        .iter()
        .filter(|l| !l.text.trim().is_empty() && l.w > 0.0)
        .map(|l| {
            let n = l.text.encode_utf16().count() as f64;
            let fs = l.h * k * 0.8;
            let hz = l.w * k / (n * fs * 0.5) * 100.0; // mỗi chữ rộng 500/1000
            format!("{hz:.2} Tz /F {fs:.2} Tf 1 0 0 1 {:.2} {:.2} Tm <{}> Tj", o + l.x * k, o + (h - l.y - l.h * 0.78) * k, hex(&l.text))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `pages`: ảnh JPEG + dòng chữ của từng slide; `size`: cỡ slide (px). Trang PDF = cỡ slide × 0,75 điểm.
pub fn pdf(pages: &[SlideShot], size: (u32, u32), title: &str) -> Vec<u8> {
    write(pages, size, title, None)
}

/// Lề xén (mm) và vùng đặt dấu cắt ngoài lề xén (mm) của PDF in ấn.
pub const BLEED_MM: f64 = 3.0;
pub const MARKS_MM: f64 = 7.0;
const PT_PER_MM: f64 = 72.0 / 25.4;

/// PDF cho nhà in: trang đúng cỡ thật `mm` (TrimBox), thêm lề xén 3 mm kéo dài từ mép ảnh (BleedBox)
/// và dấu cắt ở bốn góc.
pub fn pdf_print(pages: &[SlideShot], size: (u32, u32), mm: (f64, f64), title: &str) -> Vec<u8> {
    write(pages, size, title, Some(mm))
}

/// Lệnh vẽ ảnh `/I` vào vùng cắt (x, y, rộng, cao) với ma trận (a, d, e, f).
fn clip_img(x: f64, y: f64, w: f64, h: f64, a: f64, d: f64, e: f64, f: f64) -> String {
    format!("q {x:.3} {y:.3} {w:.3} {h:.3} re W n {a:.3} 0 0 {d:.3} {e:.3} {f:.3} cm /I Do Q\n")
}

/// Nội dung trang in: ảnh ở vùng xén, mép ảnh kéo ra lề xén, dấu cắt. `o` = khoảng từ mép giấy tới vùng xén.
fn print_content(tw: f64, th: f64, b: f64, o: f64, iw: f64, ih: f64) -> String {
    let mut s = format!("q {tw:.3} 0 0 {th:.3} {o:.3} {o:.3} cm /I Do Q\n");
    // một cột/hàng điểm ảnh ở mép giãn ra phủ lề xén
    let (sw, sh) = (b * iw, b * ih);
    s += &clip_img(o - b, o, b, th, sw, th, o - b, o); // trái
    s += &clip_img(o + tw, o, b, th, sw, th, o + tw + b - sw, o); // phải
    s += &clip_img(o, o - b, tw, b, tw, sh, o, o - b); // dưới
    s += &clip_img(o, o + th, tw, b, tw, sh, o, o + th + b - sh); // trên
    s += &clip_img(o - b, o - b, b, b, sw, sh, o - b, o - b);
    s += &clip_img(o + tw, o - b, b, b, sw, sh, o + tw + b - sw, o - b);
    s += &clip_img(o - b, o + th, b, b, sw, sh, o - b, o + th + b - sh);
    s += &clip_img(o + tw, o + th, b, b, sw, sh, o + tw + b - sw, o + th + b - sh);
    // dấu cắt: nét 0,25 pt, bắt đầu ngoài lề xén
    let (pw, ph) = (tw + 2.0 * o, th + 2.0 * o);
    let gap = b + 1.0 * PT_PER_MM;
    s += "q 0.25 w 0 0 0 RG\n";
    for x in [o, o + tw] {
        s += &format!("{x:.3} 0 m {x:.3} {:.3} l S {x:.3} {:.3} m {x:.3} {ph:.3} l S\n", o - gap, o + th + gap);
    }
    for y in [o, o + th] {
        s += &format!("0 {y:.3} m {:.3} {y:.3} l S {:.3} {y:.3} m {pw:.3} {y:.3} l S\n", o - gap, o + tw + gap);
    }
    s + "Q\n"
}

fn write(pages: &[SlideShot], size: (u32, u32), title: &str, print: Option<(f64, f64)>) -> Vec<u8> {
    let (w, h) = (size.0 as f64, size.1 as f64);
    // in ấn: điểm theo cỡ thật; màn hình: 0,75 điểm mỗi px
    let (k, tw, th, b, o) = match print {
        Some((mw, mh)) => {
            let (tw, th) = (mw * PT_PER_MM, mh * PT_PER_MM);
            let b = BLEED_MM * PT_PER_MM;
            (tw / w, tw, th, b, b + MARKS_MM * PT_PER_MM)
        }
        None => (0.75, w * 0.75, h * 0.75, 0.0, 0.0),
    };
    let (pw, ph) = (tw + 2.0 * o, th + 2.0 * o);
    let mut out: Vec<u8> = b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut at: Vec<usize> = vec![0];
    let mut n = 0usize;
    let mut id = || {
        n += 1;
        n
    };
    let put = |out: &mut Vec<u8>, at: &mut Vec<usize>, i: usize, dict: &str, stream: Option<&[u8]>| {
        if at.len() <= i {
            at.resize(i + 1, 0);
        }
        at[i] = out.len();
        match stream {
            Some(s) => {
                out.extend_from_slice(format!("{i} 0 obj\n<<{dict}/Length {}>>\nstream\n", s.len()).as_bytes());
                out.extend_from_slice(s);
                out.extend_from_slice(b"\nendstream\nendobj\n");
            }
            None => out.extend_from_slice(format!("{i} 0 obj\n{dict}\nendobj\n").as_bytes()),
        }
    };
    let (cat, tree, info, font, cid, desc, uni) = (id(), id(), id(), id(), id(), id(), id());
    let mut kids = Vec::new();
    for p in pages {
        let (pg, im, ct) = (id(), id(), id());
        kids.push(pg);
        let text = text_layer(&p.text.lines, h, k, o);
        let boxes = if print.is_some() {
            format!("/TrimBox[{o:.3} {o:.3} {:.3} {:.3}]/BleedBox[{:.3} {:.3} {:.3} {:.3}]", o + tw, o + th, o - b, o - b, o + tw + b, o + th + b)
        } else {
            String::new()
        };
        let media = if print.is_some() { format!("{pw:.3} {ph:.3}") } else { format!("{} {}", js_num(pw), js_num(ph)) };
        put(&mut out, &mut at, pg, &format!("<</Type/Page/Parent {tree} 0 R/MediaBox[0 0 {media}]{boxes}/Resources<</XObject<</I {im} 0 R>>/Font<</F {font} 0 R>>>>/Contents {ct} 0 R>>"), None);
        put(&mut out, &mut at, im, &format!("/Type/XObject/Subtype/Image/Width {}/Height {}/ColorSpace/DeviceRGB/BitsPerComponent 8/Filter/DCTDecode", p.w, p.h), Some(&p.jpeg));
        let img = if print.is_some() { print_content(tw, th, b, o, p.w as f64, p.h as f64) } else { format!("q {} 0 0 {} 0 0 cm /I Do Q\n", js_num(tw), js_num(th)) };
        let content = format!("{img}BT 3 Tr\n{text}\nET");
        put(&mut out, &mut at, ct, "/Filter/FlateDecode", Some(&deflate(content.as_bytes())));
    }
    put(&mut out, &mut at, cat, &format!("<</Type/Catalog/Pages {tree} 0 R/ViewerPreferences<</DisplayDocTitle true>>/Lang(vi)>>"), None);
    let kid_refs: Vec<String> = kids.iter().map(|x| format!("{x} 0 R")).collect();
    put(&mut out, &mut at, tree, &format!("<</Type/Pages/Count {}/Kids[{}]>>", kids.len(), kid_refs.join(" ")), None);
    put(&mut out, &mut at, info, &format!("<</Title<feff{}>/Producer(HTML Presenter)>>", hex(title)), None);
    put(&mut out, &mut at, font, &format!("<</Type/Font/Subtype/Type0/BaseFont/Helvetica/Encoding/Identity-H/DescendantFonts[{cid} 0 R]/ToUnicode {uni} 0 R>>"), None);
    put(&mut out, &mut at, cid, &format!("<</Type/Font/Subtype/CIDFontType2/BaseFont/Helvetica/CIDSystemInfo<</Registry(Adobe)/Ordering(Identity)/Supplement 0>>/FontDescriptor {desc} 0 R/DW 500/CIDToGIDMap/Identity>>"), None);
    put(&mut out, &mut at, desc, "<</Type/FontDescriptor/FontName/Helvetica/Flags 4/FontBBox[0 -200 1000 900]/ItalicAngle 0/Ascent 800/Descent -200/CapHeight 700/StemV 80>>", None);
    let ranges: Vec<String> = (0..256).map(|i| format!("<{i:02x}00><{i:02x}ff><{i:02x}00>")).collect();
    let mut cm = String::from("/CIDInit /ProcSet findresource begin 12 dict begin begincmap /CMapName /U def /CMapType 2 def 1 begincodespacerange <0000><ffff> endcodespacerange\n");
    for r in ranges.chunks(100) {
        cm += &format!("{} beginbfrange\n{}\nendbfrange\n", r.len(), r.join("\n"));
    }
    cm += "endcmap end end";
    put(&mut out, &mut at, uni, "/Filter/FlateDecode", Some(&deflate(cm.as_bytes())));
    let pos = out.len();
    let mut x = format!("xref\n0 {}\n0000000000 65535 f \n", n + 1);
    for off in &at[1..=n] {
        x += &format!("{off:010} 00000 n \n");
    }
    x += &format!("trailer\n<</Size {}/Root {cat} 0 R/Info {info} 0 R>>\nstartxref\n{pos}\n%%EOF\n", n + 1);
    out.extend_from_slice(x.as_bytes());
    out
}
