//! Kỹ năng theo loại ấn phẩm (xem `deck::format`): mỗi loại có bản hướng dẫn thiết kế (kynang/*.md,
//! viết từ nghiên cứu: vùng an toàn của nền tảng, cỡ chữ theo khoảng cách nhìn, thể thức văn bản…)
//! và kho trang mẫu nhiều bố cục. Bộ trình chiếu dùng khuôn 5 slide chuẩn (chuan/template).
//!
//! Ký hiệu trong mẫu, đổi ra số thật khi lấy mẫu cho một khổ:
//! - `@N@` = N% cạnh ngắn của khung (px);
//! - `$T` `$R` `$B` `$L` = vùng an toàn trên/phải/dưới/trái của khổ (%), vd story chừa 14% trên, 35% dưới.

use deck::format::{Format, Layout};
use regex::Regex;
use std::sync::LazyLock;

/// Một trang mẫu của một loại ấn phẩm.
#[derive(Debug, Clone, Copy)]
pub struct Mau {
    pub id: &'static str,
    pub title: &'static str,
    /// khi nào dùng (một dòng, cho AI chọn)
    pub when: &'static str,
    css: &'static str,
    /// lớp thêm của .stage (" dark"…)
    cls: &'static str,
    body: &'static str,
    /// có trong bộ mới tạo theo khổ (thứ tự theo kho)
    start: bool,
    /// chỉ dùng cho các khổ này (rỗng = mọi khổ của loại)
    only: &'static [&'static str],
}

/// Một trang khởi đầu đã đổi ký hiệu: (tên file, tiêu đề, HTML).
pub struct Page {
    pub file: String,
    pub title: &'static str,
    pub html: String,
}

/// Mã kỹ năng (tên file kynang/*.md) của loại bố cục.
pub fn skill_id(l: Layout) -> Option<&'static str> {
    Some(match l {
        Layout::Slides => return None,
        Layout::Document => "tai-lieu",
        Layout::Trifold => "to-gap",
        Layout::Poster => "poster",
        Layout::Post => "bai-dang",
        Layout::Banner => "banner",
        Layout::Card => "danh-thiep",
        Layout::Certificate => "giay-khen",
        Layout::Bangron => "bang-ron",
    })
}

/// Bản hướng dẫn thiết kế của loại ấn phẩm.
pub fn guide(l: Layout) -> Option<&'static str> {
    Some(match skill_id(l)? {
        "tai-lieu" => include_str!("../kynang/tai-lieu.md"),
        "to-gap" => include_str!("../kynang/to-gap.md"),
        "poster" => include_str!("../kynang/poster.md"),
        "bai-dang" => include_str!("../kynang/bai-dang.md"),
        "banner" => include_str!("../kynang/banner.md"),
        "danh-thiep" => include_str!("../kynang/danh-thiep.md"),
        "bang-ron" => include_str!("../kynang/bang-ron.md"),
        _ => include_str!("../kynang/giay-khen.md"),
    })
}

/// Vùng an toàn (trên, phải, dưới, trái) theo % khung, từ hướng dẫn của từng nền tảng.
pub fn safe(f: &Format) -> (f64, f64, f64, f64) {
    match f.id {
        "story" => (15.0, 11.0, 36.0, 11.0),       // Meta: 14% trên, 35% dưới; TikTok: 120px hai bên
        "post-square" => (7.0, 13.0, 7.0, 13.0),   // lưới hồ sơ 3:4 chỉ thấy x 135–945
        "post-portrait" => (6.0, 7.0, 6.0, 7.0),
        "fb-cover" => (11.0, 18.0, 23.0, 18.0),    // chữ trong x 300–1340, y 70–480 (ảnh đại diện che góc dưới trái)
        "yt-thumb" => (7.0, 6.0, 13.0, 5.0),       // nhãn thời lượng che góc dưới phải
        "web-banner" => (10.0, 19.0, 10.0, 19.0),  // màn 1280–1366px chỉ thấy x 320–1600
        "ad-wide" => (7.0, 6.0, 7.0, 6.0),
        "standee" => (3.0, 5.0, 16.0, 5.0),        // 225–375px dưới chui vào hộp chân đế
        "flyer-a5" => (5.0, 6.0, 5.0, 6.0),
        "bang-ron" => (10.0, 3.0, 10.0, 3.0),      // 5 cm may viền, khoen ô-dê quanh mép (1 m × 5 m)
        "bang-ron-tay" => (10.0, 7.0, 10.0, 7.0),  // hai đầu bị tay cầm che
        "phuon-doc" => (7.0, 6.0, 7.0, 6.0),       // túi luồn cây ở hai đầu
        "phong-hoi-truong" => (6.0, 5.0, 33.0, 5.0), // 1/3 dưới bị bục, bàn chủ tọa che
        _ => (5.0, 5.0, 5.0, 5.0),
    }
}

/// Hình trang trí dùng chung (SVG vẽ lại, không chép ảnh có bản quyền), chèn bằng `{{tên}}` trong mẫu.
/// Màu theo `currentColor` để tô bằng `color:`. Cờ Đảng, Quốc huy, búa liềm không vẽ ở đây:
/// phải dùng đúng mẫu chuẩn (QĐ 99-QĐ/TW), để ô chèn ảnh.
pub const ASSETS: &[(&str, &str)] = &[
    // ngôi sao năm cánh
    ("{{sao}}", r#"<svg viewBox="0 0 100 95" aria-hidden="true"><polygon fill="currentColor" points="50,0 61.8,35.3 99,35.3 68.9,57.1 80.4,92.6 50,70.7 19.6,92.6 31.1,57.1 1,35.3 38.2,35.3"/></svg>"#),
    // cờ Tổ quốc: nền đỏ, sao vàng năm cánh ở giữa, rộng = 2/3 dài (Hiến pháp 2013, Điều 13)
    ("{{co}}", r##"<svg viewBox="0 0 30 20" aria-hidden="true"><rect width="30" height="20" fill="#da251d"/><polygon fill="#ffff00" points="15,4 16.76,9.03 22.13,9.03 17.79,12.18 19.45,17.27 15,14.12 10.55,17.27 12.21,12.18 7.87,9.03 13.24,9.03"/></svg>"##),
    // mặt trống đồng cách điệu: sao 14 cánh giữa, các vành tròn, vành răng
    ("{{trong}}", r#"<svg viewBox="-100 -100 200 200" aria-hidden="true" fill="none" stroke="currentColor"><polygon fill="currentColor" stroke="none" points="0,-30 4.2,-11.7 13,-27 9.7,-7.8 23.5,-18.7 12.2,-2.8 29.2,-6.7 12.2,2.8 29.2,6.7 9.7,7.8 23.5,18.7 4.2,11.7 13,27 0,12.5 -13,27 -4.2,11.7 -23.5,18.7 -9.7,7.8 -29.2,6.7 -12.2,2.8 -29.2,-6.7 -12.2,-2.8 -23.5,-18.7 -9.7,-7.8 -13,-27 -4.2,-11.7"/><circle r="36" stroke-width="2"/><circle r="44" stroke-width="1"/><circle r="52" stroke-width="5" stroke-dasharray="3 5"/><circle r="60" stroke-width="1"/><circle r="70" stroke-width="2"/><circle r="78" stroke-width="7" stroke-dasharray="2 4"/><circle r="88" stroke-width="1"/><circle r="96" stroke-width="3"/></svg>"#),
    // hoa sen cách điệu
    ("{{sen}}", r#"<svg viewBox="0 0 120 80" aria-hidden="true" fill="currentColor"><path d="M60 6c10 12 14 26 12 42-3 10-7 16-12 20-5-4-9-10-12-20-2-16 2-30 12-42z"/><path d="M28 22c14 4 24 14 28 30 1 8 0 14-2 18-10-2-19-8-24-18-5-11-5-21-2-30z" opacity=".85"/><path d="M92 22c3 9 3 19-2 30-5 10-14 16-24 18-2-4-3-10-2-18 4-16 14-26 28-30z" opacity=".85"/><path d="M4 42c14-2 28 4 38 16l8 12c-14 2-28-2-38-10C8 56 5 50 4 42z" opacity=".7"/><path d="M116 42c-1 8-4 14-8 18-10 8-24 12-38 10l8-12c10-12 24-18 38-16z" opacity=".7"/></svg>"#),
];

/// Đổi ký hiệu `@N@`, `$T`, `{{sao}}`… theo khổ.
pub fn fill(src: &str, f: &Format) -> String {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"@(\d+(?:\.\d+)?)@").unwrap());
    let u = f.unit();
    let s = RE.replace_all(src, |c: &regex::Captures| format!("{}px", (c[1].parse::<f64>().unwrap_or(0.0) * u).round() as i64));
    let s = ASSETS.iter().fold(s.into_owned(), |a, (k, v)| a.replace(k, v));
    let (t, r, b, l) = safe(f);
    s.replace("$T", &format!("{t}%")).replace("$R", &format!("{r}%")).replace("$B", &format!("{b}%")).replace("$L", &format!("{l}%"))
}

fn page(f: &Format, m: &Mau) -> String {
    let (css, body) = (fill(m.css, f), fill(m.body, f));
    format!(
        "<!doctype html>\n<html lang=\"vi\">\n<head>\n<meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n<title>{}</title>\n<link rel=\"stylesheet\" href=\"../assets/deck.css\">\n<script src=\"../assets/config.js\"></script><script src=\"../assets/deck.js\"></script>\n<style>{css}</style>\n</head>\n<body>\n<div id=\"fit\"><section class=\"stage{}\" data-nofoot>{body}</section></div>\n</body>\n</html>\n",
        m.title, m.cls
    )
}

/// Các trang mẫu dùng được cho khổ `f` (rỗng với bộ trình chiếu).
pub fn variants(f: &Format) -> Vec<&'static Mau> {
    let all: &[Mau] = match f.layout {
        Layout::Slides => &[],
        Layout::Document => DOC,
        Layout::Trifold => TRI,
        Layout::Poster => POSTER,
        Layout::Post => POST,
        Layout::Banner => BANNER,
        Layout::Card => CARD,
        Layout::Certificate => CERT,
        Layout::Bangron => BANGRON,
    };
    all.iter().filter(|m| m.only.is_empty() || m.only.contains(&f.id)).collect()
}

/// HTML của trang mẫu `id` cho khổ `f`.
pub fn variant_html(f: &Format, id: &str) -> Option<String> {
    variants(f).into_iter().find(|m| m.id == id).map(|m| page(f, m))
}

/// Các trang khởi đầu của bộ mới theo khổ `f`; rỗng với bộ trình chiếu (dùng khuôn chuẩn).
pub fn pages(f: &Format) -> Vec<Page> {
    variants(f)
        .into_iter()
        .filter(|m| m.start)
        .enumerate()
        .map(|(i, m)| Page { file: format!("{:02}-{}.html", i + 1, m.id), title: m.title, html: page(f, m) })
        .collect()
}

/// Kỹ năng đầy đủ cho AI (công cụ get_standard ở bộ không phải trình chiếu): hướng dẫn + danh sách mẫu.
pub fn skill_text(f: &Format) -> Option<String> {
    let g = guide(f.layout)?;
    let list: Vec<String> = variants(f).iter().map(|m| format!("- `{}` {}: {}", m.id, m.title, m.when)).collect();
    let (t, r, b, l) = safe(f);
    Some(format!(
        "# Kỹ năng: {}\nKhổ đang làm: {}\nVùng an toàn của khổ này (% khung): trên {t}, phải {r}, dưới {b}, trái {l}.\n\n{g}\n\n# Trang mẫu cho khổ này (get_standard với mau = id để lấy HTML, chép bố cục rồi thay nội dung)\n{}",
        f.name,
        f.describe(),
        list.join("\n")
    ))
}

const fn m(id: &'static str, title: &'static str, when: &'static str, cls: &'static str, css: &'static str, body: &'static str, start: bool) -> Mau {
    Mau { id, title, when, css, cls, body, start, only: &[] }
}
const fn only(mut x: Mau, ids: &'static [&'static str]) -> Mau {
    x.only = ids;
    x
}

// ───── tài liệu A4 (1240×1754; lề 142px, chữ thân 26–30px, theo kynang/tai-lieu.md) ─────

const DOC: &[Mau] = &[
    m("bia-khoi-mau", "Trang bìa", "bìa tài liệu, báo cáo, sổ tay", " dark", r#"
  .blk{position:absolute;left:0;right:0;top:0;height:1050px;background:var(--navy)}
  .ring{position:absolute;right:-300px;top:120px;width:900px;height:900px;border-radius:50%;border:3px solid rgba(127,220,193,.22);box-shadow:inset 0 0 0 110px rgba(127,220,193,.05)}
  .top{position:absolute;left:142px;right:142px;top:118px;display:flex;justify-content:space-between;font-size:21px;font-weight:700;letter-spacing:.14em;text-transform:uppercase;color:var(--mint-2)}
  .title{position:absolute;left:142px;right:200px;top:560px}
  .title h1{font-size:104px;line-height:1.04;font-weight:800;letter-spacing:-.02em}
  .title h1 em{font-style:normal;color:var(--mint)}
  .title p{font-size:32px;line-height:1.45;margin-top:34px;color:rgba(255,255,255,.75)}
  .low{position:absolute;left:0;right:0;top:1050px;bottom:0;background:var(--paper)}
  .meta{position:absolute;left:142px;right:142px;top:1180px;display:grid;grid-template-columns:1fr 1fr;gap:50px;font-size:22px;color:var(--muted)}
  .meta b{display:block;margin-top:8px;font-size:28px;color:var(--ink)}
  .yr{position:absolute;left:142px;bottom:130px;font-size:24px;font-weight:700;color:var(--teal)}
"#, r#"
  <div class="blk"></div><div class="ring"></div><div class="low"></div>
  <div class="top"><span data-cfg="org">Tên đơn vị</span><span>Tài liệu</span></div>
  <div class="title">
    <h1 data-a="up">Tên tài liệu<br><em>viết ở đây</em></h1>
    <p data-a="up" style="--d:2" data-cfg="subtitle">Một câu nói rõ tài liệu này dành cho ai và giúp họ điều gì.</p>
  </div>
  <div class="meta"><div>Đơn vị soạn<b data-cfg="org">Tên đơn vị</b></div><div>Liên hệ<b data-cfg="contact">Họ tên · Số điện thoại</b></div></div>
  <div class="yr" data-cfg="date">Tháng 12/2026</div>
"#, true),
    m("bia-hanh-chinh", "Bìa văn bản hành chính", "báo cáo, kế hoạch, đề án của cơ quan nhà nước (theo Nghị định 30/2020)", "", r#"
  .stage{background:#fff;font-family:'Noto Serif',Georgia,serif;color:#000}
  .cq{position:absolute;left:177px;top:118px;width:440px;text-align:center;font-size:27px;line-height:1.35}
  .cq b{display:block}
  .cq i{display:block;width:120px;height:2px;background:#000;margin:10px auto 0}
  .qh{position:absolute;left:640px;right:118px;top:118px;text-align:center;font-size:26px;line-height:1.4}
  .qh b{display:block;font-size:26px}
  .qh span{display:inline-block;font-weight:700;font-size:28px;border-bottom:2px solid #000;padding-bottom:4px}
  .t{position:absolute;left:177px;right:118px;top:640px;text-align:center}
  .t .k{font-size:34px;font-weight:700}
  .t h1{font-size:54px;line-height:1.3;font-weight:700;margin-top:24px;text-transform:uppercase}
  .t p{font-size:30px;font-style:italic;margin-top:24px}
  .d{position:absolute;left:177px;right:118px;bottom:160px;text-align:center;font-size:28px;font-style:italic;font-weight:700}
"#, r#"
  <div class="cq">TÊN CƠ QUAN CHỦ QUẢN<b data-cfg="org">TÊN CƠ QUAN BAN HÀNH</b><i></i></div>
  <div class="qh"><b>CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM</b><span>Độc lập - Tự do - Hạnh phúc</span></div>
  <div class="t"><div class="k">BÁO CÁO</div><h1>Tên báo cáo<br>viết in hoa</h1><p>(Kèm theo Quyết định số …/QĐ-… ngày … tháng … năm …)</p></div>
  <div class="d">[Địa danh], tháng … năm …</div>
"#, false),
    m("muc-luc", "Mục lục", "tài liệu từ 6 trang trở lên", "", r#"
  .k{position:absolute;left:142px;top:118px;font-size:21px;font-weight:700;letter-spacing:.14em;text-transform:uppercase;color:var(--teal-2)}
  .h{position:absolute;left:142px;top:170px;font-size:72px;font-weight:800;color:var(--navy)}
  .toc{position:absolute;left:142px;right:142px;top:340px;display:grid;gap:0}
  .toc div{display:grid;grid-template-columns:90px 1fr 80px;align-items:baseline;padding:30px 0;border-bottom:1px solid var(--line);font-size:30px;color:var(--ink)}
  .toc b{font-size:40px;color:var(--mint);font-weight:800}
  .toc small{display:block;font-size:22px;color:var(--muted);margin-top:6px}
  .toc span:last-child{text-align:right;font-weight:700;color:var(--teal)}
"#, r#"
  <div class="k">Mục lục</div>
  <h2 class="h">Nội dung chính</h2>
  <div class="toc" data-a="up" style="--d:1">
    <div><b>01</b><span>Tóm tắt<small>Những điều cần biết trong một trang</small></span><span>3</span></div>
    <div><b>02</b><span>Thực trạng<small>Số liệu và vấn đề đang gặp</small></span><span>4</span></div>
    <div><b>03</b><span>Giải pháp<small>Việc cần làm, ai làm, khi nào</small></span><span>6</span></div>
    <div><b>04</b><span>Kinh phí và tiến độ</span><span>8</span></div>
    <div><b>05</b><span>Kiến nghị</span><span>9</span></div>
  </div>
"#, true),
    m("noi-dung", "Trang nội dung", "trang chữ có tiêu đề, hai ý, chỉ số, ghi nhớ", "", r#"
  .k{position:absolute;left:142px;top:118px;font-size:21px;font-weight:700;letter-spacing:.14em;text-transform:uppercase;color:var(--teal-2)}
  .h{position:absolute;left:142px;right:142px;top:165px;font-size:62px;line-height:1.12;font-weight:800;letter-spacing:-.015em;color:var(--navy)}
  .lead{position:absolute;left:142px;right:142px;top:360px;font-size:30px;line-height:1.6;color:var(--body)}
  .cols{position:absolute;left:142px;right:142px;top:580px;display:grid;grid-template-columns:1fr 1fr;gap:44px}
  .cols h3{font-size:32px;color:var(--teal);margin-bottom:14px}
  .cols p{font-size:27px;line-height:1.6;color:var(--body)}
  .stats{position:absolute;left:142px;right:142px;top:1010px;display:grid;grid-template-columns:repeat(3,1fr);gap:30px}
  .stats div{background:#fff;border:1px solid var(--line);border-radius:22px;padding:34px 30px;box-shadow:var(--shadow-sm)}
  .stats b{display:block;font-size:68px;font-weight:800;color:var(--navy);letter-spacing:-.03em}
  .stats span{font-size:22px;color:var(--muted)}
  .note{position:absolute;left:142px;right:142px;top:1330px;background:var(--mint-soft);border-left:8px solid var(--mint);border-radius:14px;padding:32px 36px;font-size:27px;line-height:1.55;color:var(--ink)}
  .pg{position:absolute;left:142px;right:142px;bottom:50px;display:flex;justify-content:space-between;font-size:19px;color:var(--faint)}
"#, r#"
  <div class="k">Phần 1</div>
  <h2 class="h" data-a="up">Tiêu đề trang nêu luôn kết luận chính</h2>
  <p class="lead" data-a="up" style="--d:1">Đoạn mở đầu hai, ba câu: vấn đề là gì, vì sao quan trọng với người đọc, và trang này sẽ trả lời điều gì.</p>
  <div class="cols" data-a="up" style="--d:2">
    <div><h3>Ý thứ nhất</h3><p>Giải thích ngắn gọn, có ví dụ cụ thể. Mỗi đoạn chỉ nói một ý để người đọc lướt vẫn nắm được.</p></div>
    <div><h3>Ý thứ hai</h3><p>Số liệu hoặc dẫn chứng đi kèm nguồn. Chỗ chưa có số liệu thật thì ghi rõ cần điền.</p></div>
  </div>
  <div class="stats" data-a="up" style="--d:3">
    <div><b>[số]</b><span>Chỉ số thứ nhất</span></div>
    <div><b>[số]</b><span>Chỉ số thứ hai</span></div>
    <div><b>[số]</b><span>Chỉ số thứ ba</span></div>
  </div>
  <p class="note" data-a="up" style="--d:4"><b>Điều cần nhớ:</b> một câu tóm tắt điều quan trọng nhất của trang.</p>
  <div class="pg"><span data-cfg="title">Tên tài liệu</span><span>3</span></div>
"#, true),
    m("hai-cot", "Hai cột kiểu bản tin", "bản tin, sổ tay: nhiều đoạn ngắn, có cột lề ghi số liệu nổi bật", "", r#"
  .h{position:absolute;left:142px;right:142px;top:118px;font-size:58px;line-height:1.12;font-weight:800;color:var(--navy);padding-bottom:30px;border-bottom:4px solid var(--mint)}
  .side{position:absolute;left:142px;width:260px;top:380px;display:grid;gap:40px}
  .side b{display:block;font-size:64px;font-weight:800;color:var(--teal);letter-spacing:-.03em}
  .side span{font-size:21px;color:var(--muted);line-height:1.4}
  .main{position:absolute;left:446px;right:142px;top:380px;font-size:27px;line-height:1.62;color:var(--body);display:grid;gap:26px}
  .main h3{font-size:32px;color:var(--ink)}
  .img{position:absolute;left:446px;right:142px;top:1180px;height:400px;border-radius:20px;background:linear-gradient(135deg,var(--teal),var(--mint));display:grid;place-items:center;color:#fff;font-size:24px}
  .pg{position:absolute;left:142px;right:142px;bottom:50px;display:flex;justify-content:space-between;font-size:19px;color:var(--faint)}
"#, r#"
  <h2 class="h">Tiêu đề bài viết trong bản tin</h2>
  <div class="side"><div><b>[số]</b><span>Con số nổi bật thứ nhất</span></div><div><b>[số]</b><span>Con số nổi bật thứ hai</span></div></div>
  <div class="main">
    <p>Đoạn mở đầu nêu sự việc: ai, làm gì, ở đâu, khi nào. Mỗi đoạn không quá sáu dòng để mắt người đọc được nghỉ.</p>
    <h3>Đề mục ngắn</h3>
    <p>Đoạn tiếp theo giải thích chi tiết, dẫn lời người trong cuộc hoặc số liệu có nguồn rõ ràng.</p>
    <p>Đoạn kết nói điều người đọc cần làm hoặc nhớ.</p>
  </div>
  <div class="img">Ảnh minh hoạ</div>
  <div class="pg"><span data-cfg="title">Tên tài liệu</span><span>4</span></div>
"#, false),
    m("bang-so-lieu", "Bảng số liệu", "trang có bảng so sánh, kế hoạch, kinh phí", "", r#"
  .k{position:absolute;left:142px;top:118px;font-size:21px;font-weight:700;letter-spacing:.14em;text-transform:uppercase;color:var(--teal-2)}
  .h{position:absolute;left:142px;right:142px;top:165px;font-size:58px;line-height:1.12;font-weight:800;color:var(--navy)}
  table{position:absolute;left:142px;right:142px;top:400px;width:956px;border-collapse:collapse;font-size:25px}
  th{background:var(--navy);color:#fff;text-align:left;padding:22px 20px;font-weight:700}
  td{padding:22px 20px;border-bottom:1px solid var(--line);color:var(--body)}
  tr:nth-child(even) td{background:var(--soft)}
  td:last-child,th:last-child{text-align:right}
  .tot td{font-weight:800;color:var(--ink);border-top:3px solid var(--navy);background:#fff!important}
  .src{position:absolute;left:142px;right:142px;top:1180px;font-size:21px;color:var(--muted);font-style:italic}
  .pg{position:absolute;left:142px;right:142px;bottom:50px;display:flex;justify-content:space-between;font-size:19px;color:var(--faint)}
"#, r#"
  <div class="k">Phần 4</div>
  <h2 class="h">Kinh phí dự kiến theo hạng mục</h2>
  <table>
    <tr><th>Hạng mục</th><th>Thời gian</th><th>Kinh phí</th></tr>
    <tr><td>Hạng mục thứ nhất</td><td>Quý 1</td><td>[số]</td></tr>
    <tr><td>Hạng mục thứ hai</td><td>Quý 2</td><td>[số]</td></tr>
    <tr><td>Hạng mục thứ ba</td><td>Quý 3</td><td>[số]</td></tr>
    <tr><td>Hạng mục thứ tư</td><td>Quý 4</td><td>[số]</td></tr>
    <tr class="tot"><td>Tổng cộng</td><td></td><td>[số]</td></tr>
  </table>
  <p class="src">Nguồn: [ghi nguồn số liệu]</p>
  <div class="pg"><span data-cfg="title">Tên tài liệu</span><span>8</span></div>
"#, false),
];

// ───── tờ gấp 3 (1754×1240 ×2 trang; tấm gấp vào hẹp hơn 18px, theo kynang/to-gap.md) ─────

const TRI_CSS: &str = r#"
  .col{position:absolute;top:0;bottom:0;padding:70px 64px}
  .col.dark{background:var(--navy);color:#fff}
  .col.soft{background:var(--mint-soft)}
  .k{font-size:19px;font-weight:700;letter-spacing:.14em;text-transform:uppercase;color:var(--teal-2)}
  .dark .k{color:var(--mint-2)}
  h2{font-size:44px;line-height:1.12;font-weight:800;color:var(--navy);margin:18px 0 28px}
  .dark h2{color:#fff}
  h1{font-size:84px;line-height:1.02;font-weight:800;letter-spacing:-.02em}
  h1 em{font-style:normal;color:var(--mint)}
  p,li{font-size:22px;line-height:1.5;color:var(--body)}
  .dark p{color:rgba(255,255,255,.78)}
  ul{margin:0;padding:0;list-style:none;display:grid;gap:22px}
  li{padding-left:36px;position:relative}
  li::before{content:"";position:absolute;left:0;top:9px;width:16px;height:16px;border-radius:50%;background:var(--mint)}
  .n{font-size:96px;font-weight:800;color:var(--mint);line-height:1}
  .img{border-radius:20px;background:linear-gradient(135deg,var(--teal),var(--mint));display:grid;place-items:center;color:#fff;font-size:20px}
  .qr{width:160px;height:160px;border-radius:12px;border:4px solid var(--navy);display:grid;place-items:center;font-size:18px;color:var(--muted);margin-top:34px}
  .btn{display:inline-block;margin-top:34px;padding:14px 28px;border-radius:99px;background:var(--clay);color:#fff;font-weight:800;font-size:22px}
"#;

const TRI: &[Mau] = &[
    m("mat-ngoai", "Mặt ngoài (tấm gấp · mặt sau · bìa)", "trang 1 khi in: tấm gấp vào x 0–573, mặt sau x 573–1163, bìa x 1163–1754", "", TRI_CSS, r#"
  <div class="col soft" style="left:0;width:573px"><div class="k">Vì sao chọn chúng tôi</div><h2>Ba lý do nên bắt đầu ngay</h2>
    <ul><li>Lợi ích thứ nhất, nói bằng kết quả người đọc nhận được.</li><li>Lợi ích thứ hai, có con số nếu được.</li><li>Lợi ích thứ ba, khác biệt so với nơi khác.</li></ul></div>
  <div class="col" style="left:573px;width:590px"><div class="k">Liên hệ</div><h2>Gặp chúng tôi ở đâu?</h2>
    <p><b data-cfg="org">Tên đơn vị</b><br><span data-cfg="place">Địa chỉ</span><br><span data-cfg="contact">Số điện thoại · Email</span><br>Giờ làm việc: 7:30–17:00</p>
    <div class="qr">Mã QR</div></div>
  <div class="col dark" style="left:1163px;width:591px">
    <div class="img" style="height:600px;margin:-70px -64px 0">Ảnh bìa</div>
    <h1 style="margin-top:60px">Tên chương trình <em>hoặc sản phẩm</em></h1>
    <p style="margin-top:24px" data-cfg="subtitle">Một câu hứa hẹn ngắn gọn cho người cầm tờ gấp.</p>
    <div class="k" style="position:absolute;left:64px;bottom:60px" data-cfg="org">Tên đơn vị</div></div>
"#, true),
    m("mat-trong", "Mặt trong (ba cột)", "trang 2 khi in: x 0–591, 591–1181, 1181–1754 (cột phải hẹp)", "", TRI_CSS, r#"
  <div class="col" style="left:0;width:591px"><div class="n">01</div><h2>Bước hoặc phần thứ nhất</h2><p>Giải thích ngắn, mỗi đoạn một ý. Người đọc mở tờ gấp ra sẽ thấy ba cột này cùng lúc.</p><div class="img" style="height:340px;margin-top:40px">Ảnh minh hoạ</div></div>
  <div class="col soft" style="left:591px;width:590px"><div class="n">02</div><h2>Phần thứ hai</h2><p>Nội dung chính hoặc bảng giá, lịch trình. Có thể dùng danh sách:</p>
    <ul style="margin-top:24px"><li>Mục một</li><li>Mục hai</li><li>Mục ba</li></ul></div>
  <div class="col" style="left:1181px;width:573px"><div class="n">03</div><h2>Phần thứ ba</h2><p>Lời kêu gọi hành động: đăng ký ở đâu, hạn chót khi nào, ưu đãi gì.</p><span class="btn">Đăng ký ngay</span></div>
"#, true),
];

// ───── poster A3, tờ rơi A5, standee (theo kynang/poster.md) ─────

const POSTER: &[Mau] = &[
    only(m("tieu-de-anh", "Tiêu đề trên, hình giữa", "sự kiện, thông báo: tiêu đề → hình → khi nào/ở đâu → QR", "", r#"
  .hero{position:absolute;left:0;right:0;top:0;height:56%;background:linear-gradient(160deg,var(--navy),var(--teal) 70%,var(--mint));overflow:hidden}
  .hero::after{content:"";position:absolute;right:-@30@;bottom:-@30@;width:@90@;height:@90@;border-radius:50%;background:rgba(127,220,193,.18)}
  .tag{position:absolute;left:$L;top:$T;padding:@1.2@ @2.6@;border-radius:99px;background:var(--mint);color:var(--navy);font-weight:800;font-size:@2.4@;letter-spacing:.06em;text-transform:uppercase}
  .t{position:absolute;left:$L;right:$R;top:13%;color:#fff;font-size:@11@;line-height:.98;font-weight:800;letter-spacing:-.03em}
  .t em{font-style:normal;color:var(--mint-2)}
  .sub{position:absolute;left:$L;right:$R;top:42%;color:rgba(255,255,255,.88);font-size:@3.4@;line-height:1.35}
  .when{position:absolute;left:$L;right:$R;top:61%;display:grid;gap:@2.4@}
  .when div{display:flex;gap:@2.4@;align-items:center;font-size:@3.6@;font-weight:700;color:var(--ink)}
  .when i{flex:none;width:@6.5@;height:@6.5@;border-radius:@1.6@;background:var(--mint-soft);color:var(--teal);display:grid;place-items:center}
  .when i svg{width:60%;height:60%}
  .bot{position:absolute;left:$L;right:$R;bottom:$B;display:flex;justify-content:space-between;align-items:flex-end;padding-top:@3@;border-top:2px solid var(--line)}
  .bot .org{font-size:@2.6@;font-weight:700;color:var(--teal)}
  .qr{width:@14@;height:@14@;border:@0.5@ solid var(--navy);border-radius:@1.2@;display:grid;place-items:center;font-size:@1.8@;color:var(--muted)}
"#, r#"
  <div class="hero"></div>
  <span class="tag" data-a="pop">Sự kiện</span>
  <h1 class="t" data-a="up" style="--d:1">Tên sự kiện<br><em>thật lớn</em></h1>
  <p class="sub" data-a="up" style="--d:2" data-cfg="subtitle">Một câu nói người xem nhận được gì khi tham gia.</p>
  <div class="when" data-a="up" style="--d:3">
    <div><i data-i="check"></i><span data-cfg="date">Thứ Bảy, 20/12/2026 · 8:00</span></div>
    <div><i data-i="map"></i><span data-cfg="place">Địa điểm</span></div>
    <div><i data-i="users"></i>Miễn phí · Đăng ký trước</div>
  </div>
  <div class="bot"><span class="org" data-cfg="org">Đơn vị tổ chức</span><div class="qr">Mã QR</div></div>
"#, true), &["poster-a3", "flyer-a5"]),
    only(m("anh-tran", "Ảnh tràn + dải thông tin", "có ảnh đẹp (sản phẩm, địa điểm, người): ảnh phủ 70% trên, dải màu chứa thông tin", "", r#"
  .img{position:absolute;left:0;right:0;top:0;height:70%;background:linear-gradient(200deg,var(--mint-2),var(--teal) 60%,var(--navy));display:grid;place-items:center;color:rgba(255,255,255,.7);font-size:@3@}
  .shade{position:absolute;left:0;right:0;top:40%;height:30%;background:linear-gradient(transparent,rgba(10,38,41,.75))}
  .t{position:absolute;left:$L;right:$R;top:50%;color:#fff;font-size:@10@;line-height:1;font-weight:800;letter-spacing:-.03em}
  .band{position:absolute;left:0;right:0;top:70%;bottom:0;background:var(--navy);color:#fff}
  .info{position:absolute;left:$L;right:$R;top:74%;display:grid;grid-template-columns:1fr auto;gap:@4@;align-items:center}
  .info b{display:block;font-size:@4.6@;color:var(--mint)}
  .info span{display:block;font-size:@3@;margin-top:@1@;color:rgba(255,255,255,.85)}
  .qr{width:@15@;height:@15@;background:#fff;border-radius:@1.2@;display:grid;place-items:center;color:var(--muted);font-size:@1.8@}
  .org{position:absolute;left:$L;right:$R;bottom:$B;font-size:@2.4@;font-weight:700;color:rgba(255,255,255,.6)}
"#, r#"
  <div class="img">Ảnh lớn</div><div class="shade"></div>
  <h1 class="t" data-a="up">Tên sự kiện ngắn gọn</h1>
  <div class="band"></div>
  <div class="info" data-a="up" style="--d:2"><div><b data-cfg="date">Thứ Bảy, 20/12/2026</b><span data-cfg="place">Địa điểm tổ chức</span></div><div class="qr">Mã QR</div></div>
  <div class="org" data-cfg="org">Đơn vị tổ chức</div>
"#, false), &["poster-a3", "flyer-a5"]),
    only(m("chu-la-hinh", "Chữ là hình", "không có ảnh: tiêu đề cực lớn chiếm 40% chiều cao trên nền màu mạnh", " dark", r#"
  .stage.dark{background:var(--clay)}
  .t{position:absolute;left:$L;right:$R;top:8%;font-size:@18@;line-height:1.12;font-weight:800;letter-spacing:-.04em;color:#fff;text-transform:uppercase}
  .t em{font-style:normal;color:var(--navy)}
  .line{position:absolute;left:$L;right:$R;top:58%;height:@0.6@;background:#fff}
  .d{position:absolute;left:$L;right:$R;top:62%;font-size:@5@;font-weight:800;color:#fff}
  .p{position:absolute;left:$L;right:$R;top:70%;font-size:@3.2@;line-height:1.4;color:rgba(255,255,255,.88)}
  .org{position:absolute;left:$L;right:$R;bottom:$B;font-size:@2.6@;font-weight:700;color:var(--navy)}
"#, r#"
  <h1 class="t" data-a="mask">Một chữ<br><em>thật</em><br>to</h1>
  <div class="line" data-a="split" style="--d:2"></div>
  <div class="d" data-a="up" style="--d:3" data-cfg="date">20.12.2026</div>
  <p class="p" data-a="up" style="--d:4"><span data-cfg="place">Địa điểm</span> · Một dòng mô tả ngắn</p>
  <div class="org" data-cfg="org">Đơn vị tổ chức</div>
"#, false), &["poster-a3", "flyer-a5"]),
    only(m("standee-cot-doc", "Standee cột dọc", "standee: logo + tiêu đề ngang mắt (y 0–600), thông tin + QR giữa, hình dưới, 225px cuối để trống", " dark", r#"
  .stage.dark{background:linear-gradient(180deg,var(--navy) 0%,var(--teal) 60%,var(--teal-2))}
  .logo{position:absolute;left:0;right:0;top:70px;text-align:center;font-size:30px;font-weight:800;letter-spacing:.12em;text-transform:uppercase;color:var(--mint-2)}
  .t{position:absolute;left:45px;right:45px;top:170px;text-align:center;font-size:118px;line-height:1;font-weight:800;color:#fff;letter-spacing:-.03em}
  .t em{font-style:normal;color:var(--mint)}
  .sub{position:absolute;left:90px;right:90px;top:620px;text-align:center;font-size:40px;line-height:1.35;color:rgba(255,255,255,.85)}
  .pts{position:absolute;left:90px;right:90px;top:820px;display:grid;gap:34px}
  .pts div{background:rgba(255,255,255,.1);border-radius:24px;padding:30px 34px;font-size:40px;font-weight:700;color:#fff}
  .qr{position:absolute;left:300px;width:300px;top:1340px;height:300px;background:#fff;border-radius:20px;display:grid;place-items:center;color:var(--muted);font-size:26px}
  .qrt{position:absolute;left:0;right:0;top:1665px;text-align:center;font-size:34px;color:#fff}
  .img{position:absolute;left:45px;right:45px;top:1760px;height:390px;border-radius:30px;background:rgba(255,255,255,.12);display:grid;place-items:center;color:rgba(255,255,255,.6);font-size:28px}
"#, r#"
  <div class="logo" data-cfg="org">Tên đơn vị</div>
  <h1 class="t">Tên chương trình <em>ngắn</em></h1>
  <p class="sub" data-cfg="subtitle">Một câu giới thiệu ngắn</p>
  <div class="pts"><div>✓ Lợi ích thứ nhất</div><div>✓ Lợi ích thứ hai</div><div>✓ Lợi ích thứ ba</div></div>
  <div class="qr">Mã QR</div><div class="qrt">Quét để đăng ký</div>
  <div class="img">Ảnh sản phẩm / nhà tài trợ</div>
"#, true), &["standee"]),
];

// ───── bài đăng vuông, dọc 4:5, story (theo kynang/bai-dang.md; vùng an toàn $T…) ─────

const POST_CSS: &str = r#"
  .stage.dark{background:linear-gradient(150deg,var(--navy) 10%,var(--teal) 75%,var(--teal-2))}
  .dot{position:absolute;right:-@18@;top:-@18@;width:@56@;height:@56@;border-radius:50%;background:rgba(127,220,193,.16)}
  .box{position:absolute;left:$L;right:$R;top:$T;bottom:$B;display:flex;flex-direction:column;justify-content:center;gap:@4@}
  .k{font-size:@3.4@;font-weight:800;letter-spacing:.1em;text-transform:uppercase;color:var(--mint-2)}
  .t{font-size:@11@;line-height:1.05;font-weight:800;letter-spacing:-.03em}
  .t em{font-style:normal;color:var(--mint)}
  .s{font-size:@4@;line-height:1.35;color:rgba(255,255,255,.82)}
  .h{font-size:@7.4@;line-height:1.1;font-weight:800;color:var(--navy)}
  .p{font-size:@4@;line-height:1.4;color:var(--body)}
  .n{font-size:@22@;font-weight:800;line-height:1;color:var(--mint);letter-spacing:-.04em}
  .cta{align-self:flex-start;padding:@2@ @4.4@;border-radius:99px;background:var(--mint);color:var(--navy);font-weight:800;font-size:@4.2@}
  .row{display:flex;justify-content:space-between;align-items:center;font-size:@3.4@;font-weight:700;color:var(--teal)}
  .dark .row{color:rgba(255,255,255,.7)}
"#;

const POST: &[Mau] = &[
    m("loi-mo", "Ảnh 1: lời mở", "trang đầu (bìa carousel, story mở đầu): tối đa 8 chữ, có “Vuốt →” nếu nhiều ảnh", " dark", POST_CSS, r#"
  <div class="dot"></div>
  <div class="box">
    <div class="k" data-a="up" data-cfg="org">Tên trang</div>
    <h1 class="t" data-a="up" style="--d:1">Lời mở ngắn<br><em>gây tò mò</em></h1>
    <p class="s" data-a="up" style="--d:2">Câu phụ nói người xem được gì nếu xem tiếp.</p>
    <span class="cta" data-a="pop" style="--d:3">Vuốt →</span>
  </div>
"#, true),
    m("y-chinh", "Ảnh giữa: một ý", "trang giữa carousel: số thứ tự, một ý, tối đa 30 chữ", "", POST_CSS, r#"
  <div class="box">
    <div class="row"><span data-cfg="org">Tên trang</span><span>2/3</span></div>
    <div class="n" data-a="stamp">01</div>
    <h2 class="h" data-a="up" style="--d:1">Ý chính nói gọn trong một câu</h2>
    <p class="p" data-a="up" style="--d:2">Một hai câu giải thích, có ví dụ cụ thể.</p>
  </div>
"#, true),
    m("so-lieu", "Con số lớn", "một con số gây chú ý (200–280px) và nhãn ngắn", " dark", POST_CSS, r#"
  <div class="dot"></div>
  <div class="box">
    <div class="n" style="font-size:@26@" data-a="stamp"><span data-count="85">85</span>%</div>
    <div class="t" style="font-size:@6@;line-height:1.15;--d:2" data-a="up">nhãn ngắn giải thích con số</div>
    <p class="s" data-a="up" style="--d:3">Nguồn: [ghi nguồn]</p>
  </div>
"#, false),
    m("trich-dan", "Trích dẫn", "câu nói của khách hàng, người nổi tiếng, cảm nhận", "", POST_CSS, r#"
  <div class="box">
    <div class="n" style="font-size:@26@;line-height:.6">“</div>
    <p class="h" style="font-size:@6.4@;font-weight:700" data-a="up">Câu nói ngắn, chân thật, có cảm xúc của người thật.</p>
    <div class="row" data-a="up" style="--d:2">— Họ tên, vai trò</div>
  </div>
"#, false),
    m("loi-keu-goi", "Ảnh cuối: lời kêu gọi", "trang cuối: một lời kêu gọi rõ, liên hệ, logo", " dark", POST_CSS, r#"
  <div class="dot"></div>
  <div class="box">
    <h2 class="t" style="font-size:@9@" data-a="up">Bạn muốn thử ngay?</h2>
    <span class="cta" style="font-size:@4.6@;--d:2" data-a="pop">Nhắn tin để đặt chỗ</span>
    <p class="s" data-a="up" style="--d:3" data-cfg="contact">Số điện thoại · Địa chỉ</p>
    <div class="row"><span data-cfg="org">Tên trang</span></div>
  </div>
"#, true),
];

// ───── ảnh bìa, thumbnail, banner web, quảng cáo ngang (theo kynang/banner.md) ─────

const BANNER: &[Mau] = &[
    only(m("chu-trai", "Chữ trái, hình phải", "ảnh bìa, banner web, quảng cáo: khối chữ bên trái, hình bên phải", " dark", r#"
  .stage.dark{background:linear-gradient(110deg,var(--navy) 40%,var(--teal) 100%)}
  .txt{position:absolute;left:$L;top:$T;bottom:$B;width:44%;display:flex;flex-direction:column;justify-content:center;gap:@4@}
  .k{font-size:@5.5@;font-weight:800;letter-spacing:.1em;text-transform:uppercase;color:var(--mint-2)}
  .t{font-size:@14@;line-height:1.02;font-weight:800;letter-spacing:-.03em}
  .t em{font-style:normal;color:var(--mint)}
  .s{font-size:@6@;line-height:1.3;color:rgba(255,255,255,.82)}
  .cta{align-self:flex-start;padding:@2.8@ @6@;border-radius:99px;background:var(--mint);color:var(--navy);font-weight:800;font-size:@5.6@}
  .art{position:absolute;right:calc($R - 4%);top:50%;width:@76@;height:@76@;transform:translateY(-50%);border-radius:50%;background:radial-gradient(circle at 35% 35%,var(--mint-2),var(--teal) 70%);box-shadow:0 0 0 @6@ rgba(127,220,193,.15),0 0 0 @14@ rgba(127,220,193,.07);display:grid;place-items:center;color:rgba(255,255,255,.7);font-size:@4@}
"#, r#"
  <div class="art" data-a="zoom">Hình</div>
  <div class="txt">
    <div class="k" data-a="up" data-cfg="org">Tên thương hiệu</div>
    <h1 class="t" data-a="up" style="--d:1">Tiêu đề <em>nổi bật</em></h1>
    <p class="s" data-a="up" style="--d:2" data-cfg="subtitle">Một dòng mô tả ngắn.</p>
  </div>
"#, true), &["fb-cover", "web-banner", "ad-wide"]),
    only(m("giua", "Giữa cân đối", "sự kiện, ảnh chia sẻ liên kết: tiêu đề giữa, chủ thể giữa (an toàn khi bị cắt vuông)", " dark", r#"
  .stage.dark{background:radial-gradient(circle at 50% 40%,var(--teal-2),var(--navy) 75%)}
  .k{position:absolute;left:0;right:0;top:calc($T + 6%);text-align:center;font-size:@5@;font-weight:800;letter-spacing:.12em;text-transform:uppercase;color:var(--mint-2)}
  .t{position:absolute;left:$L;right:$R;top:32%;text-align:center;font-size:@15@;line-height:1;font-weight:800;letter-spacing:-.03em}
  .t em{font-style:normal;color:var(--mint)}
  .s{position:absolute;left:$L;right:$R;top:62%;text-align:center;font-size:@6@;color:rgba(255,255,255,.82)}
"#, r#"
  <div class="k" data-a="up" data-cfg="org">Tên đơn vị</div>
  <h1 class="t" data-a="up" style="--d:1">Tiêu đề <em>ở giữa</em></h1>
  <p class="s" data-a="up" style="--d:2" data-cfg="date">Ngày · Địa điểm</p>
"#, false), &["fb-cover", "web-banner", "ad-wide"]),
    only(m("chu-lon", "Mặt người + chữ lớn", "thumbnail YouTube: 2–4 chữ cực lớn có viền, mặt người biểu cảm ở một phía", " dark", r#"
  .stage.dark{background:linear-gradient(120deg,#ffd23f 0%,#ff7a00 55%,#d7263d 100%)}
  .face{position:absolute;right:$R;bottom:0;width:42%;height:92%;border-radius:@40@ @40@ 0 0;background:rgba(10,38,41,.25);display:grid;place-items:center;color:#fff;font-size:@5@}
  .t{position:absolute;left:$L;top:$T;width:54%;font-size:@19@;line-height:.95;font-weight:800;text-transform:uppercase;color:#fff;letter-spacing:-.02em;-webkit-text-stroke:@1@ var(--navy);paint-order:stroke fill;text-shadow:0 @1.2@ 0 var(--navy)}
  .tag{position:absolute;left:$L;bottom:$B;padding:@1.6@ @3.6@;background:var(--navy);color:#ffd23f;font-weight:800;font-size:@6@;border-radius:@1.6@;transform:rotate(-3deg)}
"#, r#"
  <div class="face">Ảnh mặt người</div>
  <h1 class="t">Ba chữ thật to</h1>
  <span class="tag">Mới!</span>
"#, true), &["yt-thumb"]),
];

// ───── danh thiếp 90×54mm (1050×630; vùng an toàn 47px, theo kynang/danh-thiep.md) ─────

const CARD: &[Mau] = &[
    m("mat-truoc", "Mặt trước", "logo trái, vạch đứng, họ tên + chức danh + liên hệ bên phải", "", r#"
  .stage{background:#fff}
  .logo{position:absolute;left:70px;top:0;bottom:0;width:250px;display:grid;place-items:center}
  .logo i{width:150px;height:150px;border-radius:36px;background:var(--navy);display:grid;place-items:center;color:var(--mint);font-size:30px;font-weight:800;font-style:normal}
  .bar{position:absolute;left:380px;top:110px;bottom:110px;width:3px;background:var(--mint)}
  .name{position:absolute;left:420px;right:60px;top:120px;font-size:56px;font-weight:800;color:var(--navy);letter-spacing:-.01em}
  .role{position:absolute;left:420px;right:60px;top:200px;font-size:34px;font-weight:600;color:var(--teal-2)}
  .info{position:absolute;left:420px;right:60px;top:330px;display:grid;gap:12px;font-size:31px;color:var(--body)}
"#, r#"
  <div class="logo"><i>LOGO</i></div>
  <div class="bar"></div>
  <div class="name">Họ và Tên</div>
  <div class="role">Chức danh · <span data-cfg="org">Tên đơn vị</span></div>
  <div class="info"><span>0900 000 000</span><span>ten@email.vn</span><span data-cfg="place">Địa chỉ</span></div>
"#, true),
    m("mat-sau", "Mặt sau", "logo lớn, tên đơn vị, khẩu hiệu trên nền màu chính", " dark", r#"
  .logo{position:absolute;left:0;right:0;top:190px;text-align:center;font-size:72px;font-weight:800;letter-spacing:-.02em}
  .slogan{position:absolute;left:0;right:0;top:330px;text-align:center;font-size:33px;color:rgba(255,255,255,.75)}
"#, r#"
  <div class="logo" data-cfg="org">Tên đơn vị</div>
  <div class="slogan" data-cfg="subtitle">Khẩu hiệu ngắn</div>
"#, true),
];

// ───── giấy khen, giấy chứng nhận A4 ngang (theo Nghị định 98/2023, kynang/giay-khen.md) ─────

const CERT_CSS: &str = r#"
  .stage{background:#fff;font-family:'Noto Serif',Georgia,serif;color:#000}
  .f1{position:absolute;inset:40px;border:14px solid #b8862b}
  .f2{position:absolute;inset:70px;border:3px solid #b8862b}
  .logo{position:absolute;left:802px;top:110px;width:150px;height:150px;border-radius:50%;border:3px solid #c8102e;display:grid;place-items:center;color:#c8102e;font-size:20px;font-family:var(--font)}
  .c{position:absolute;left:200px;right:200px;text-align:center}
  .l1{top:280px;font-size:30px;font-weight:700}
  .l2{top:322px;font-size:31px;font-weight:700}
  .l2 span{display:inline-block;border-bottom:2px solid #000;padding-bottom:4px}
  .l3{top:400px;font-size:42px;font-weight:700;color:#c8102e;text-transform:uppercase}
  .l4{top:480px;font-size:40px;font-weight:700}
  .l5{top:540px;font-size:96px;font-weight:700;color:#c8102e;letter-spacing:.04em}
  .l6{top:690px;font-size:56px;font-weight:700}
  .l7{top:780px;font-size:31px;font-style:italic;font-weight:700;line-height:1.45}
  .qd{position:absolute;left:200px;top:940px;width:560px;font-size:27px;font-style:italic;font-weight:700;line-height:1.5}
  .sg{position:absolute;left:960px;right:200px;top:900px;text-align:center;font-size:29px}
  .sg i{display:block;font-weight:700}
  .sg b{display:block;margin-top:6px}
  .sg .nm{margin-top:96px}
"#;

const CERT: &[Mau] = &[
    m("giay-khen", "Giấy khen", "giấy khen của thủ trưởng cơ quan, đơn vị (bố cục theo Nghị định 98/2023)", "", CERT_CSS, r#"
  <div class="f1"></div><div class="f2"></div>
  <div class="logo">Biểu tượng</div>
  <div class="c l1">CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM</div>
  <div class="c l2"><span>Độc lập - Tự do - Hạnh phúc</span></div>
  <div class="c l3">[Chức vụ người khen]</div>
  <div class="c l4">TẶNG</div>
  <div class="c l5">GIẤY KHEN</div>
  <div class="c l6">Họ và Tên</div>
  <div class="c l7">[Đơn vị]<br>Đã có thành tích xuất sắc trong [phong trào, nhiệm vụ] năm [năm]</div>
  <div class="qd">Quyết định số …/QĐ-…, ngày … tháng … năm …<br>Số sổ vàng: …</div>
  <div class="sg"><i>[Địa danh], ngày … tháng … năm …</i><b>[CHỨC VỤ NGƯỜI KÝ]</b><b class="nm">Họ và Tên</b></div>
"#, true),
    m("chung-nhan", "Giấy chứng nhận", "chứng nhận hoàn thành khoá học, tham gia sự kiện (hội, doanh nghiệp, trường học)", "", CERT_CSS, r#"
  <div class="f1"></div><div class="f2"></div>
  <div class="logo">Biểu tượng</div>
  <div class="c l1" style="top:290px;color:var(--teal);font-family:var(--font);letter-spacing:.08em" data-cfg="org">TÊN ĐƠN VỊ</div>
  <div class="c l4" style="top:400px">CHỨNG NHẬN</div>
  <div class="c l5" style="top:460px;font-size:88px">GIẤY CHỨNG NHẬN</div>
  <div class="c l6" style="top:620px">Họ và Tên</div>
  <div class="c l7" style="top:720px">Đã hoàn thành khoá học [tên khoá học]<br>từ ngày … đến ngày … năm …</div>
  <div class="qd">Số: …/GCN-…</div>
  <div class="sg"><i>[Địa danh], ngày … tháng … năm …</i><b>[CHỨC VỤ NGƯỜI KÝ]</b><b class="nm">Họ và Tên</b></div>
"#, false),
];

// ───── băng rôn, phướn, phông hội trường (theo kynang/bang-ron.md; chữ nén Roboto Condensed, data-fit tự co chữ) ─────

const BR_CSS: &str = r#"
  .stage{background:#da251d;color:#ffff00;font-family:'Roboto Condensed',var(--font)}
  .fr{position:absolute;left:@3@;right:@3@;top:@3@;bottom:@3@;border:@0.8@ solid #ffd200;outline:@0.3@ solid #ffd200;outline-offset:@1.2@}
  .box{position:absolute;top:$T;bottom:$B;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:@2@;text-align:center}
  .t{display:block;width:100%;font-weight:800;line-height:1.15;text-transform:uppercase;letter-spacing:.01em}
  .k{font-weight:700;text-transform:uppercase;letter-spacing:.06em;color:#fff}
  .star{position:absolute;top:$T;bottom:$B;display:flex;align-items:center;color:#ffff00}
  .star svg{width:100%;height:auto;display:block}
"#;

const BANGRON: &[Mau] = &[
    only(m("khau-hieu", "Khẩu hiệu nền đỏ", "khẩu hiệu tuyên truyền, mừng Đảng mừng Xuân, ngày lễ: nền đỏ chữ vàng, sao hai đầu, 1–2 dòng", "", BR_CSS, r#"
  <div class="fr"></div>
  <div class="star" style="left:calc($L + @4@);width:@56@" data-a="pop">{{sao}}</div>
  <div class="star" style="right:calc($R + @4@);width:@56@" data-a="pop">{{sao}}</div>
  <div class="box" style="left:calc($L + @68@);right:calc($R + @68@)">
    <h1 class="t" data-fit="230" data-a="up">Đảng Cộng sản Việt Nam<br>quang vinh muôn năm!</h1>
  </div>
"#, true), &["bang-ron"]),
    only(m("chao-mung", "Chào mừng sự kiện", "băng rôn chào mừng đại hội, hội nghị, lễ kỷ niệm, khai giảng: dòng “Nhiệt liệt chào mừng” + tên sự kiện", "", BR_CSS, r#"
  <div class="fr"></div>
  <div class="trong" style="position:absolute;left:calc($L - @20@);top:50%;width:@120@;transform:translateY(-50%);color:rgba(255,210,0,.16)">{{trong}}</div>
  <div class="trong" style="position:absolute;right:calc($R - @20@);top:50%;width:@120@;transform:translateY(-50%);color:rgba(255,210,0,.16)">{{trong}}</div>
  <div class="box" style="left:calc($L + @30@);right:calc($R + @30@)">
    <div class="k" style="font-size:@11@;color:#fff" data-a="up">Nhiệt liệt chào mừng</div>
    <h1 class="t" data-fit="160" data-a="up" style="--d:1">Đại hội đại biểu Đoàn TNCS Hồ Chí Minh xã …<br>lần thứ …, nhiệm kỳ 2027 – 2032</h1>
  </div>
"#, true), &["bang-ron"]),
    only(m("khai-truong", "Khai trương, khuyến mãi", "cửa hàng khai trương, giảm giá: chữ KHAI TRƯƠNG, ưu đãi lớn, tên tiệm, hotline", "", r#"
  .stage{background:#ffd60a;color:#c1121f;font-family:'Roboto Condensed',var(--font)}
  .l{position:absolute;left:$L;top:$T;bottom:$B;width:30%;background:#c1121f;color:#ffd60a;border-radius:@4@;display:flex;flex-direction:column;justify-content:center;align-items:center;gap:@1@;text-align:center}
  .l b{font-size:@20@;line-height:1;font-weight:900;text-transform:uppercase}
  .l span{font-size:@8@;font-weight:700;color:#fff}
  .c{position:absolute;left:calc($L + 32%);width:33%;top:$T;bottom:$B;display:flex;flex-direction:column;justify-content:center;align-items:center;gap:@2@;text-align:center}
  .c small{font-size:@9@;font-weight:800;text-transform:uppercase;color:#1d3557}
  .c .t{display:block;width:100%;font-weight:900;line-height:1.15;text-transform:uppercase}
  .r{position:absolute;right:$R;width:28%;top:$T;bottom:$B;display:flex;flex-direction:column;justify-content:center;gap:@2@;color:#1d3557}
  .r b{font-size:@10@;line-height:1.05;font-weight:900;text-transform:uppercase;color:#c1121f}
  .r span{font-size:@7@;font-weight:700}
"#, r#"
  <div class="l" data-a="pop"><b>Khai<br>trương</b><span>Ngày 01/01/2027</span></div>
  <div class="c"><small data-a="up">Ưu đãi 3 ngày đầu</small><h1 class="t" data-fit="300" data-a="stamp" style="--d:1">Giảm 30%</h1></div>
  <div class="r" data-a="up" style="--d:2"><b data-cfg="org">Tên cửa hàng</b><span data-cfg="contact">Hotline 09xx xxx xxx</span><span data-cfg="place">Số nhà, đường, xã/phường</span></div>
"#, false), &["bang-ron"]),
    only(m("tuyen-truyen", "Tuyên truyền, nhắc nhở", "an toàn giao thông, phòng cháy, vệ sinh môi trường, bầu cử: nền xanh, biểu tượng tròn, một lời nhắc", "", r#"
  .stage{background:#0b4ea2;color:#fff;font-family:'Roboto Condensed',var(--font)}
  .ic{position:absolute;left:$L;top:0;bottom:0;margin:auto 0;width:@64@;height:@64@;border-radius:50%;background:#ffd60a;color:#0b4ea2;display:grid;place-items:center}
  .ic svg{width:58%;height:58%}
  .box{position:absolute;left:calc($L + @74@);right:$R;top:$T;bottom:$B;display:flex;flex-direction:column;justify-content:center;gap:@2@}
  .k{font-size:@9@;font-weight:700;text-transform:uppercase;letter-spacing:.06em;color:#ffd60a}
  .t{display:block;width:100%;font-weight:800;line-height:1.15;text-transform:uppercase}
"#, r#"
  <div class="ic" data-a="pop"><i data-i="check"></i></div>
  <div class="box">
    <div class="k" data-a="up" data-cfg="org">Tên đơn vị</div>
    <h1 class="t" data-fit="230" data-a="up" style="--d:1">Đã uống rượu bia<br>thì không lái xe!</h1>
  </div>
"#, false), &["bang-ron"]),
    only(m("co-vu", "Cổ vũ", "băng rôn cầm tay cổ vũ đội, thần tượng, đón đoàn: 2–6 tiếng thật to, màu nổi", "", r#"
  .stage{background:linear-gradient(100deg,#da251d 0%,#ff6b00 100%);color:#fff;font-family:'Roboto Condensed',var(--font)}
  .box{position:absolute;left:$L;right:$R;top:$T;bottom:$B;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;gap:@3@}
  .k{font-size:@9@;font-weight:800;text-transform:uppercase;letter-spacing:.08em;color:#ffff00}
  .t{display:block;width:100%;font-weight:900;line-height:1.15;text-transform:uppercase;-webkit-text-stroke:@0.8@ #7a0b00;paint-order:stroke fill}
  .star{position:absolute;top:0;bottom:0;width:@22@;display:flex;align-items:center;color:#ffff00}
  .star svg{width:100%;height:auto;display:block}
"#, r#"
  <div class="star" style="left:@4@">{{sao}}</div><div class="star" style="right:@4@">{{sao}}</div>
  <div class="box">
    <div class="k" data-a="up">Việt Nam vô địch</div>
    <h1 class="t" data-fit="330" data-a="stamp" style="--d:1">Cố lên!</h1>
  </div>
"#, true), &["bang-ron-tay"]),
    only(m("chuc-mung", "Chúc mừng", "đón người thân ở sân bay, tốt nghiệp, lễ cưới, sinh nhật: lời chúc + tên người", "", r#"
  .stage{background:#fff7ec;color:#b5179e;font-family:'Roboto Condensed',var(--font)}
  .fr{position:absolute;inset:@3@;border:@1@ dashed #f4a261;border-radius:@6@}
  .box{position:absolute;left:$L;right:$R;top:$T;bottom:$B;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;gap:@3@}
  .k{font-size:@10@;font-weight:700;color:#e76f51;text-transform:uppercase;letter-spacing:.05em}
  .t{display:block;width:100%;font-weight:900;line-height:1.15;text-transform:uppercase}
"#, r#"
  <div class="fr"></div>
  <div class="box">
    <div class="k" data-a="up">Chúc mừng tốt nghiệp</div>
    <h1 class="t" data-fit="250" data-a="up" style="--d:1">Nguyễn Văn A</h1>
  </div>
"#, false), &["bang-ron-tay"]),
    only(m("phuon-co", "Phướn cờ đỏ sao vàng", "phướn treo cột đèn dịp lễ, Tết, đại hội: sao vàng trên, khẩu hiệu ngắn xếp dọc, năm ở dưới", "", BR_CSS, r#"
  <div class="fr" style="top:$T;bottom:$B"></div>
  <div class="star" style="left:0;right:0;margin:0 auto;top:calc($T + @8@);bottom:auto;width:@60@" data-a="pop">{{sao}}</div>
  <div class="box" style="left:calc($L + @5@);right:calc($R + @5@);top:calc($T + @80@);bottom:calc($B + @42@)">
    <h1 class="t" data-fit="150" data-a="up" style="--d:1">Mừng<br>Đảng<br>mừng<br>Xuân</h1>
  </div>
  <div style="position:absolute;left:0;right:0;margin:0 auto;bottom:calc($B + @10@);width:@46@;color:#ffd200" data-a="up">{{sen}}</div>
"#, true), &["phuon-doc"]),
    only(m("phuon-su-kien", "Phướn sự kiện", "phướn trường học, doanh nghiệp, lễ hội: logo, tên sự kiện, ngày, màu thương hiệu", " dark", r#"
  .stage.dark{background:linear-gradient(180deg,var(--navy),var(--teal) 70%,var(--teal-2));font-family:'Roboto Condensed',var(--font)}
  .logo{position:absolute;left:50%;top:calc($T + @6@);width:@40@;height:@40@;transform:translateX(-50%);border-radius:50%;background:#fff;color:var(--muted);display:grid;place-items:center;font-size:@4@}
  .box{position:absolute;left:$L;right:$R;top:calc($T + @56@);bottom:calc($B + @40@);display:flex;flex-direction:column;justify-content:center;align-items:center;text-align:center;gap:@4@}
  .t{display:block;width:100%;font-weight:900;line-height:1.15;text-transform:uppercase;color:#fff}
  .d{position:absolute;left:$L;right:$R;bottom:$B;height:@30@;display:grid;place-items:center;background:var(--mint);color:var(--navy);font-size:@8@;font-weight:800;border-radius:@3@}
"#, r#"
  <div class="logo" data-cfg="org">Logo</div>
  <div class="box"><h1 class="t" data-fit="130" data-a="up">Ngày<br>hội<br>đọc<br>sách</h1></div>
  <div class="d" data-a="up" style="--d:2" data-cfg="date">21.4.2027</div>
"#, false), &["phuon-doc"]),
    only(m("phong-dai-hoi", "Phông đại hội, hội nghị", "phông sân khấu đại hội, hội nghị của cơ quan, đoàn thể: 4 dòng căn giữa, chữ vàng nền đỏ; Đảng kỳ trái, Quốc kỳ phải (nhìn từ dưới lên, NĐ 145/2013)", "", BR_CSS, r#"
  <style>
  .stage{background:radial-gradient(ellipse at 50% 35%,#e8342a,#b3120c 75%)}
  .bg{position:absolute;left:50%;top:-@20@;width:@110@;transform:translateX(-50%);color:rgba(255,210,0,.12)}
  .logo{position:absolute;left:50%;top:$T;width:@11@;height:@11@;transform:translateX(-50%);border:@0.3@ dashed rgba(255,255,255,.6);border-radius:50%;display:grid;place-items:center;color:#fff;font-size:@1.6@;text-align:center}
  .base{position:absolute;left:0;right:0;bottom:0;height:$B;background:linear-gradient(transparent,rgba(80,0,0,.35));display:flex;justify-content:center;align-items:flex-start;gap:@10@;padding-top:@4@;color:rgba(255,210,0,.5)}
  .base span{width:@16@}
  .flag{position:absolute;top:$T;width:@21@;height:@14@;border:@0.3@ dashed rgba(255,255,255,.6);display:grid;place-items:center;color:#fff;font-size:@1.6@;text-align:center}
  .flag svg{width:100%;height:100%;display:block}
  </style>
  <div class="bg">{{trong}}</div>
  <div class="flag" style="left:$L">Đảng kỳ<br>(chèn ảnh chuẩn)</div>
  <div class="flag" style="right:$R;border:0">{{co}}</div>
  <div class="logo">Biểu trưng<br>(ảnh chuẩn)</div>
  <div class="box" style="left:$L;right:$R;top:calc($T + @14@)">
    <div class="k" style="font-size:@3.6@" data-a="up" data-cfg="org">Đảng bộ xã …</div>
    <h1 class="t" data-fit="150" data-a="up" style="--d:1">Đại hội đại biểu<br>lần thứ …</h1>
    <div class="k" style="font-size:@4.6@;color:#ffff00;--d:2" data-a="up">Nhiệm kỳ 2027 – 2032</div>
    <div style="font-size:@2.8@;font-style:italic;color:#fff;margin-top:@1.4@;--d:3" data-a="up">…, ngày … tháng … năm 2027</div>
  </div>
  <div class="base"><span>{{sen}}</span><span>{{sen}}</span><span>{{sen}}</span></div>
"#, true), &["phong-hoi-truong"]),
    only(m("phong-su-kien", "Phông sự kiện", "hội thảo, lễ ra mắt, tất niên của doanh nghiệp: logo, tên sự kiện, ngày giờ, dải logo nhà tài trợ (≤ 20% diện tích)", " dark", r#"
  .stage.dark{background:linear-gradient(120deg,var(--navy) 30%,var(--teal) 100%);font-family:'Roboto Condensed',var(--font)}
  .ring{position:absolute;right:-@30@;top:-@40@;width:@110@;height:@110@;border-radius:50%;border:@0.6@ solid rgba(127,220,193,.25);box-shadow:inset 0 0 0 @8@ rgba(127,220,193,.06)}
  .logo{position:absolute;left:$L;top:$T;font-size:@3.4@;font-weight:800;letter-spacing:.1em;text-transform:uppercase;color:var(--mint-2)}
  .box{position:absolute;left:$L;right:28%;top:calc($T + @10@);bottom:calc($B + @10@);display:flex;flex-direction:column;justify-content:center;gap:@2.4@}
  .k{font-size:@3.4@;font-weight:700;text-transform:uppercase;letter-spacing:.1em;color:var(--mint)}
  .t{display:block;width:100%;font-weight:900;line-height:1.15;text-transform:uppercase;color:#fff}
  .s{font-size:@3.6@;color:rgba(255,255,255,.85)}
  .sp{position:absolute;left:$L;right:$R;bottom:$B;height:@9@;display:flex;align-items:center;gap:@3@;border-top:@0.15@ solid rgba(255,255,255,.25);padding-top:@1.4@;font-size:@1.8@;color:rgba(255,255,255,.6)}
  .sp i{flex:1;height:@5@;border-radius:@0.8@;background:rgba(255,255,255,.1)}
"#, r#"
  <div class="ring"></div>
  <div class="logo" data-cfg="org">Tên doanh nghiệp</div>
  <div class="box">
    <div class="k" data-a="up">Hội thảo</div>
    <h1 class="t" data-fit="170" data-a="up" style="--d:1">Tên sự kiện<br>viết ở đây</h1>
    <p class="s" data-a="up" style="--d:2"><span data-cfg="date">Thứ Bảy, 16/01/2027</span> · <span data-cfg="place">Địa điểm</span></p>
  </div>
  <div class="sp"><span>Đồng hành</span><i></i><i></i><i></i><i></i></div>
"#, false), &["phong-hoi-truong"]),
];

#[cfg(test)]
mod tests {
    use super::*;
    use deck::format::FORMATS;

    #[test]
    fn moi_kho_co_ky_nang_va_trang_dung_chuan() {
        for f in FORMATS {
            let ps = pages(f);
            assert_eq!(ps.is_empty(), f.is_slides(), "{}", f.id);
            if f.is_slides() {
                assert!(skill_text(f).is_none());
                continue;
            }
            let sk = skill_text(f).unwrap();
            assert!(sk.contains("## Khung và vùng an toàn") && sk.contains("## Tự kiểm"), "{}", f.id);
            for m in variants(f) {
                let h = variant_html(f, m.id).unwrap();
                assert!(!Regex::new(r"@\d|\$[TRBL]\b").unwrap().is_match(&h), "{} {}: còn ký hiệu", f.id, m.id);
                assert!(h.contains("<section class=\"stage") && h.contains("../assets/deck.js") && h.contains("../assets/config.js"), "{}", m.id);
                assert!(sk.contains(&format!("`{}`", m.id)));
            }
        }
    }

    #[test]
    fn doi_ky_hieu() {
        let f = deck::format::find("post-square").unwrap();
        assert_eq!(fill("font-size:@10@;right:-@5@", f), "font-size:108px;right:-54px");
        let s = deck::format::find("story").unwrap();
        assert_eq!(fill("top:$T;bottom:$B", s), "top:15%;bottom:36%");
        // story có 3 trang khởi đầu, tên file đánh số liền
        let ps = pages(s);
        assert_eq!(ps.iter().map(|p| p.file.as_str()).collect::<Vec<_>>(), ["01-loi-mo.html", "02-y-chinh.html", "03-loi-keu-goi.html"]);
        assert_eq!(pages(deck::format::find("standee").unwrap()).len(), 1);
    }
}
