//! Trang khởi đầu theo khổ (xem `deck::format`): tài liệu A4, tờ gấp 3, poster, bài đăng mạng xã hội,
//! banner, danh thiếp, giấy khen. Bộ trình chiếu dùng khuôn 5 slide chuẩn (chuan/template).
//!
//! Kích thước trong mẫu viết bằng ký hiệu `@N@` = N% cạnh ngắn của khung (đổi ra px khi tạo bộ),
//! vị trí dọc viết bằng % nên một mẫu dùng được cho nhiều khổ cùng kiểu.

use deck::format::{Format, Layout};
use regex::Regex;
use std::sync::LazyLock;

/// Một trang khởi đầu: (tên file, tiêu đề, HTML).
pub struct Page {
    pub file: &'static str,
    pub title: &'static str,
    pub html: String,
}

/// Đổi `@N@` thành px theo đơn vị của khổ.
fn px(src: &str, f: &Format) -> String {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"@(\d+(?:\.\d+)?)@").unwrap());
    let u = f.unit();
    RE.replace_all(src, |c: &regex::Captures| format!("{}px", (c[1].parse::<f64>().unwrap_or(0.0) * u).round() as i64)).into_owned()
}

fn page(f: &Format, title: &str, css: &str, cls: &str, body: &str) -> String {
    let css = px(css, f);
    let body = px(body, f);
    format!(
        "<!doctype html>\n<html lang=\"vi\">\n<head>\n<meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n<title>{title}</title>\n<link rel=\"stylesheet\" href=\"../assets/deck.css\">\n<script src=\"../assets/config.js\"></script><script src=\"../assets/deck.js\"></script>\n<style>{css}</style>\n</head>\n<body>\n<div id=\"fit\"><section class=\"stage{cls}\" data-nofoot>{body}</section></div>\n</body>\n</html>\n"
    )
}

/// Các trang khởi đầu cho khổ `f`; rỗng với bộ trình chiếu (dùng khuôn chuẩn).
pub fn pages(f: &Format) -> Vec<Page> {
    let p = |file: &'static str, title: &'static str, css: &str, cls: &str, body: &str| Page { file, title, html: page(f, title, css, cls, body) };
    match f.layout {
        Layout::Slides => vec![],
        Layout::Document => vec![
            p("01-bia.html", "Trang bìa", DOC_COVER_CSS, " dark", DOC_COVER),
            p("02-noi-dung.html", "Nội dung", DOC_BODY_CSS, "", DOC_BODY),
        ],
        Layout::Trifold => vec![
            p("01-mat-ngoai.html", "Mặt ngoài", TRI_CSS, "", TRI_OUT),
            p("02-mat-trong.html", "Mặt trong", TRI_CSS, "", TRI_IN),
        ],
        Layout::Poster => vec![p("01-poster.html", "Poster", POSTER_CSS, "", POSTER)],
        Layout::Post => vec![
            p("01-bai-dang.html", "Ảnh 1: thông điệp chính", POST_CSS, " dark", POST_1),
            p("02-bai-dang.html", "Ảnh 2: chi tiết", POST_CSS, "", POST_2),
        ],
        Layout::Banner => vec![p("01-banner.html", "Banner", BANNER_CSS, " dark", BANNER)],
        Layout::Card => vec![
            p("01-mat-truoc.html", "Mặt trước", CARD_CSS, "", CARD_FRONT),
            p("02-mat-sau.html", "Mặt sau", CARD_CSS, " dark", CARD_BACK),
        ],
        Layout::Certificate => vec![p("01-giay-khen.html", "Giấy khen", CERT_CSS, "", CERT)],
        Layout::Web => WEB.iter().map(|(file, title, id, body)| Page { file, title, html: web_page(title, id, body) }).collect(),
    }
}

// ───── trang web: mỗi trang là một mục co giãn ─────

/// `assets/web.css` của bộ trang web.
pub const WEB_CSS: &str = include_str!("../chuan/web.css");

fn web_page(title: &str, id: &str, body: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=\"vi\">\n<head>\n<meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n<title>{title}</title>\n<link rel=\"stylesheet\" href=\"../assets/web.css\">\n<script src=\"../assets/config.js\"></script><script src=\"../assets/deck.js\"></script>\n</head>\n<body class=\"web\" data-id=\"{id}\">\n{body}\n</body>\n</html>\n"
    )
}

/// Mã mục từ tiêu đề: bỏ dấu, chữ thường, nối bằng gạch ngang ("Liên hệ" → "lien-he").
pub fn slug_id(title: &str) -> String {
    let s = crate::util::slug(title);
    if s.is_empty() { "muc".into() } else { s }
}

/// Mã của một mục: `data-id` trên `<body>`, nếu thiếu thì lấy tên file bỏ số đầu
/// (`slides/02-gioi-thieu.html` → `gioi-thieu`, `07.html` → `muc-07`).
pub fn section_id(file: &str, html: &str) -> String {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)<body\b[^>]*\bdata-id\s*=\s*["']([a-z0-9][a-z0-9-]{0,63})["']"#).unwrap());
    if let Some(c) = RE.captures(html) { return c[1].to_string() }
    let stem = file.rsplit('/').next().unwrap_or(file);
    let stem = stem.rsplit_once('.').map(|(a, _)| a).unwrap_or(stem);
    let rest = stem.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start_matches(['-', '_']);
    let id = crate::util::slug(rest);
    if id.is_empty() { format!("muc-{}", crate::util::slug(stem)) } else { id }
}

/// (file, tiêu đề, mã mục, thân).
const WEB: [(&str, &str, &str, &str); 5] = [
    ("01-dau-trang.html", "Đầu trang", "dau-trang", WEB_HERO),
    ("02-gioi-thieu.html", "Giới thiệu", "gioi-thieu", WEB_ABOUT),
    ("03-tinh-nang.html", "Tính năng", "tinh-nang", WEB_FEATURES),
    ("04-so-lieu.html", "Số liệu", "so-lieu", WEB_STATS),
    ("05-lien-he.html", "Liên hệ", "lien-he", WEB_CONTACT),
];

const WEB_HERO: &str = r##"<header class="nav"><div class="wrap">
  <a class="logo" href="#dau-trang" data-cfg="org">Tên đơn vị</a>
  <input type="checkbox" id="menu" hidden><label for="menu" class="burger" aria-label="Mở menu">☰</label>
  <nav><a href="#gioi-thieu">Giới thiệu</a><a href="#tinh-nang">Tính năng</a><a href="#so-lieu">Số liệu</a><a href="#lien-he" class="btn sm">Liên hệ</a></nav>
</div></header>
<section class="hero"><div class="wrap cols-2">
  <div>
    <p class="eyebrow">Giới thiệu ngắn</p>
    <h1>Một câu nói rõ <em>bạn mang lại điều gì</em></h1>
    <p class="lead">Hai dòng mô tả cho người lần đầu ghé trang: sản phẩm, dịch vụ hay sự kiện này là gì, dành cho ai.</p>
    <p class="actions"><a class="btn" href="#lien-he">Liên hệ ngay</a><a class="btn ghost" href="#tinh-nang">Xem thêm</a></p>
  </div>
  <div class="art" aria-hidden="true"><div class="blob"></div><div class="card float"><b>4.9★</b><span>khách hàng hài lòng</span></div></div>
</div></section>"##;

const WEB_ABOUT: &str = r##"<section class="block"><div class="wrap cols-2 mid">
  <div class="photo" role="img" aria-label="Ảnh minh hoạ"></div>
  <div>
    <p class="eyebrow">Về chúng tôi</p>
    <h2>Câu chuyện ngắn về đơn vị của bạn</h2>
    <p>Ba đến bốn câu: bạn là ai, bắt đầu từ đâu, điều gì làm bạn khác biệt. Viết như đang nói chuyện với khách hàng.</p>
    <ul class="ticks"><li>Điểm mạnh thứ nhất</li><li>Điểm mạnh thứ hai</li><li>Điểm mạnh thứ ba</li></ul>
  </div>
</div></section>"##;

const WEB_FEATURES: &str = r##"<section class="block soft"><div class="wrap">
  <p class="eyebrow center">Tính năng</p>
  <h2 class="center">Ba lý do để chọn chúng tôi</h2>
  <div class="cols-3">
    <div class="card"><i data-i="spark"></i><h3>Lý do thứ nhất</h3><p>Một hai câu giải thích lợi ích cụ thể cho khách hàng.</p></div>
    <div class="card"><i data-i="shield"></i><h3>Lý do thứ hai</h3><p>Một hai câu giải thích lợi ích cụ thể cho khách hàng.</p></div>
    <div class="card"><i data-i="users"></i><h3>Lý do thứ ba</h3><p>Một hai câu giải thích lợi ích cụ thể cho khách hàng.</p></div>
  </div>
</div></section>"##;

const WEB_STATS: &str = r##"<section class="block dark"><div class="wrap">
  <h2 class="center">Những con số nói lên tất cả</h2>
  <div class="cols-3 stats">
    <div><b>1.200+</b><span>khách hàng</span></div>
    <div><b>15</b><span>năm kinh nghiệm</span></div>
    <div><b>98%</b><span>quay lại lần sau</span></div>
  </div>
  <blockquote>“Một lời nhận xét thật của khách hàng, ngắn gọn và cụ thể.”<cite>Tên khách hàng, nghề nghiệp</cite></blockquote>
</div></section>"##;

const WEB_CONTACT: &str = r##"<section class="block"><div class="wrap cta">
  <h2>Sẵn sàng bắt đầu?</h2>
  <p class="lead">Một câu mời gọi: gọi điện, nhắn tin hay ghé thăm.</p>
  <p class="actions center"><a class="btn" href="tel:0900000000">Gọi 0900 000 000</a><a class="btn ghost" href="mailto:lienhe@example.com">Gửi email</a></p>
  <div class="cols-3 info">
    <div><i data-i="pin"></i><b>Địa chỉ</b><span>Số nhà, đường, phường, tỉnh</span></div>
    <div><i data-i="phone"></i><b>Điện thoại</b><span>0900 000 000</span></div>
    <div><i data-i="globe"></i><b>Giờ mở cửa</b><span>8:00 – 17:30, thứ Hai – thứ Bảy</span></div>
  </div>
</div></section>
<footer class="foot"><div class="wrap"><span data-cfg="org">Tên đơn vị</span><span>© 2026</span></div></footer>"##;

// ───── tài liệu A4 ─────

const DOC_COVER_CSS: &str = r#"
  .top{position:absolute;left:@9@;right:@9@;top:5%;display:flex;justify-content:space-between;font-size:@1.7@;font-weight:700;letter-spacing:.14em;text-transform:uppercase;color:var(--mint-2)}
  .ring{position:absolute;right:-@24@;top:8%;width:@72@;height:@72@;border-radius:50%;border:@0.25@ solid rgba(127,220,193,.25);box-shadow:inset 0 0 0 @9@ rgba(127,220,193,.05)}
  .title{position:absolute;left:@9@;right:@12@;top:34%}
  .title h1{font-size:@8.5@;line-height:1.04;font-weight:800;letter-spacing:-.02em}
  .title h1 em{font-style:normal;color:var(--mint)}
  .title p{font-size:@2.5@;line-height:1.45;margin-top:@3@;color:rgba(255,255,255,.75)}
  .band{position:absolute;left:0;right:0;bottom:0;height:19%;background:var(--teal)}
  .meta{position:absolute;left:@9@;right:@9@;bottom:6%;display:flex;gap:@7@;font-size:@1.6@;color:rgba(255,255,255,.65)}
  .meta b{display:block;margin-top:@0.6@;font-size:@2.1@;color:#fff}
"#;
const DOC_COVER: &str = r#"
  <div class="ring"></div>
  <div class="top"><span data-cfg="org">Tên đơn vị</span><span data-cfg="date">Tháng 12/2026</span></div>
  <div class="title">
    <h1 data-a="up">Tên tài liệu<br><em>viết ở đây</em></h1>
    <p data-a="up" style="--d:2" data-cfg="subtitle">Một câu nói rõ tài liệu này dành cho ai và giúp họ điều gì.</p>
  </div>
  <div class="band"></div>
  <div class="meta"><div>Soạn bởi<b data-cfg="org">Tên đơn vị</b></div><div>Liên hệ<b data-cfg="contact">Họ tên · Số điện thoại</b></div></div>
"#;
const DOC_BODY_CSS: &str = r#"
  .k{position:absolute;left:@9@;top:5%;font-size:@1.6@;font-weight:700;letter-spacing:.14em;text-transform:uppercase;color:var(--teal-2)}
  .h{position:absolute;left:@9@;right:@9@;top:9%;font-size:@5.4@;line-height:1.1;font-weight:800;letter-spacing:-.015em;color:var(--navy)}
  .lead{position:absolute;left:@9@;right:@9@;top:20%;font-size:@2.3@;line-height:1.55;color:var(--body)}
  .cols{position:absolute;left:@9@;right:@9@;top:33%;display:grid;grid-template-columns:1fr 1fr;gap:@5@}
  .cols h3{font-size:@2.4@;color:var(--teal);margin-bottom:@1.2@}
  .cols p{font-size:@2@;line-height:1.6;color:var(--body)}
  .stats{position:absolute;left:@9@;right:@9@;top:58%;display:grid;grid-template-columns:repeat(3,1fr);gap:@2.5@}
  .stats div{background:#fff;border:1px solid var(--line);border-radius:@2@;padding:@3@ @2.6@;box-shadow:var(--shadow-sm)}
  .stats b{display:block;font-size:@5.5@;font-weight:800;color:var(--navy);letter-spacing:-.03em}
  .stats span{font-size:@1.7@;color:var(--muted)}
  .note{position:absolute;left:@9@;right:@9@;top:76%;background:var(--mint-soft);border-left:@0.6@ solid var(--mint);border-radius:@1.2@;padding:@2.6@ @3@;font-size:@2@;line-height:1.55;color:var(--ink)}
  .pg{position:absolute;left:@9@;right:@9@;bottom:3%;display:flex;justify-content:space-between;font-size:@1.4@;color:var(--faint)}
"#;
const DOC_BODY: &str = r#"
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
  <div class="pg"><span data-cfg="title">Tên tài liệu</span><span>2</span></div>
"#;

// ───── tờ gấp 3 ─────

const TRI_CSS: &str = r#"
  .col{position:absolute;top:0;bottom:0;width:585px;padding:@6@ @5@}
  .c1{left:0}.c2{left:585px;border-left:1px dashed var(--line);border-right:1px dashed var(--line)}.c3{left:1170px}
  .col.dark{background:var(--navy);color:#fff;border:0}
  .col.soft{background:var(--mint-soft)}
  .k{font-size:@1.4@;font-weight:700;letter-spacing:.14em;text-transform:uppercase;color:var(--teal-2)}
  .dark .k{color:var(--mint-2)}
  h2{font-size:@3.6@;line-height:1.12;font-weight:800;color:var(--navy);margin:@1.6@ 0 @2.4@}
  .dark h2{color:#fff}
  h1{font-size:@6.4@;line-height:1.02;font-weight:800;letter-spacing:-.02em;margin-top:@24@}
  h1 em{font-style:normal;color:var(--mint)}
  p,li{font-size:@1.75@;line-height:1.55;color:var(--body)}
  .dark p{color:rgba(255,255,255,.75)}
  ul{margin:0;padding:0;list-style:none;display:grid;gap:@2@}
  li{padding-left:@3@;position:relative}
  li::before{content:"";position:absolute;left:0;top:@0.7@;width:@1.4@;height:@1.4@;border-radius:50%;background:var(--mint)}
  .n{font-size:@6@;font-weight:800;color:var(--mint);line-height:1}
  .box{margin-top:@3@;height:@22@;border-radius:@2@;background:linear-gradient(135deg,var(--teal),var(--mint));display:grid;place-items:center;color:#fff;font-size:@1.6@}
  .qr{width:@16@;height:@16@;border-radius:@1.2@;border:@0.3@ solid var(--navy);display:grid;place-items:center;font-size:@1.3@;color:var(--muted);margin-top:@3@}
  .pill{display:inline-block;margin-top:@3@;padding:@1@ @2.2@;border-radius:99px;background:var(--mint);color:var(--navy);font-weight:700;font-size:@1.6@}
"#;
const TRI_OUT: &str = r#"
  <div class="col c1 soft"><div class="k">Vì sao chọn chúng tôi</div><h2>Ba lý do nên bắt đầu ngay</h2>
    <ul><li>Lợi ích thứ nhất, nói bằng kết quả người đọc nhận được.</li><li>Lợi ích thứ hai, có con số nếu được.</li><li>Lợi ích thứ ba, khác biệt so với nơi khác.</li></ul></div>
  <div class="col c2"><div class="k">Liên hệ</div><h2>Gặp chúng tôi ở đâu?</h2>
    <p><b data-cfg="org">Tên đơn vị</b><br><span data-cfg="place">Địa chỉ</span><br><span data-cfg="contact">Số điện thoại · Email</span></p>
    <div class="qr">Mã QR</div></div>
  <div class="col c3 dark"><div class="k" data-cfg="org">Tên đơn vị</div>
    <h1>Tên chương trình<br><em>hoặc sản phẩm</em></h1>
    <p data-cfg="subtitle">Một câu hứa hẹn ngắn gọn cho người cầm tờ gấp.</p></div>
"#;
const TRI_IN: &str = r#"
  <div class="col c1"><div class="n">01</div><h2>Bước hoặc phần thứ nhất</h2><p>Giải thích ngắn, mỗi đoạn một ý. Người đọc mở tờ gấp ra sẽ thấy ba cột này cùng lúc.</p><div class="box">Ảnh minh hoạ</div></div>
  <div class="col c2 soft"><div class="n">02</div><h2>Phần thứ hai</h2><p>Nội dung chính hoặc bảng giá, lịch trình. Có thể dùng danh sách:</p>
    <ul style="margin-top:@2@"><li>Mục một</li><li>Mục hai</li><li>Mục ba</li></ul></div>
  <div class="col c3"><div class="n">03</div><h2>Phần thứ ba</h2><p>Lời kêu gọi hành động: đăng ký ở đâu, hạn chót khi nào, ưu đãi gì.</p><span class="pill">Đăng ký ngay</span></div>
"#;

// ───── poster, tờ rơi, standee ─────

const POSTER_CSS: &str = r#"
  .hero{position:absolute;left:0;right:0;top:0;height:58%;background:linear-gradient(160deg,var(--navy),var(--teal) 70%,var(--mint));overflow:hidden}
  .hero::after{content:"";position:absolute;right:-@30@;bottom:-@30@;width:@90@;height:@90@;border-radius:50%;background:rgba(127,220,193,.18)}
  .tag{position:absolute;left:@8@;top:5%;padding:@1.2@ @2.6@;border-radius:99px;background:var(--mint);color:var(--navy);font-weight:800;font-size:@2.2@;letter-spacing:.06em;text-transform:uppercase}
  .t{position:absolute;left:@8@;right:@8@;top:14%;color:#fff;font-size:@12@;line-height:.98;font-weight:800;letter-spacing:-.03em}
  .t em{font-style:normal;color:var(--mint-2)}
  .sub{position:absolute;left:@8@;right:@8@;top:44%;color:rgba(255,255,255,.85);font-size:@3.4@;line-height:1.35}
  .pts{position:absolute;left:@8@;right:@8@;top:63%;display:grid;gap:@2.6@}
  .pts div{display:flex;gap:@2.6@;align-items:center;font-size:@3.2@;font-weight:600;color:var(--ink)}
  .pts i{flex:none;width:@6@;height:@6@;border-radius:@1.6@;background:var(--mint-soft);color:var(--teal);display:grid;place-items:center}
  .pts i svg{width:60%;height:60%}
  .bot{position:absolute;left:0;right:0;bottom:0;height:12%;background:var(--navy);color:#fff;display:flex;align-items:center;justify-content:space-between;padding:0 @8@;font-size:@2.6@}
  .bot b{color:var(--mint);font-size:@3.4@}
"#;
const POSTER: &str = r#"
  <div class="hero"></div>
  <span class="tag" data-a="pop">Sự kiện</span>
  <h1 class="t" data-a="up" style="--d:1">Tên sự kiện<br><em>thật lớn</em></h1>
  <p class="sub" data-a="up" style="--d:2" data-cfg="subtitle">Một câu nói người xem nhận được gì khi tham gia.</p>
  <div class="pts" data-a="up" style="--d:3">
    <div><i data-i="check"></i>Điểm hấp dẫn thứ nhất</div>
    <div><i data-i="users"></i>Điểm hấp dẫn thứ hai</div>
    <div><i data-i="spark"></i>Điểm hấp dẫn thứ ba</div>
  </div>
  <div class="bot"><b data-cfg="date">Ngày giờ</b><span data-cfg="place">Địa điểm</span></div>
"#;

// ───── bài đăng mạng xã hội ─────

const POST_CSS: &str = r#"
  .stage.dark{background:linear-gradient(150deg,var(--navy) 10%,var(--teal) 75%,var(--teal-2))}
  .k{position:absolute;left:@8@;top:12%;font-size:@3@;font-weight:800;letter-spacing:.12em;text-transform:uppercase;color:var(--mint-2)}
  .t{position:absolute;left:@8@;right:@8@;top:22%;font-size:@11@;line-height:1;font-weight:800;letter-spacing:-.03em}
  .t em{font-style:normal;color:var(--mint)}
  .s{position:absolute;left:@8@;right:@12@;top:58%;font-size:@4@;line-height:1.35;color:rgba(255,255,255,.8)}
  .cta{position:absolute;left:@8@;bottom:16%;padding:@2@ @4@;border-radius:99px;background:var(--mint);color:var(--navy);font-weight:800;font-size:@3.6@}
  .dot{position:absolute;right:-@18@;top:-@18@;width:@56@;height:@56@;border-radius:50%;background:rgba(127,220,193,.16)}
  .n{position:absolute;left:@8@;top:12%;font-size:@26@;font-weight:800;line-height:1;color:var(--mint);letter-spacing:-.04em}
  .h{position:absolute;left:@8@;right:@8@;top:42%;font-size:@7@;line-height:1.08;font-weight:800;color:var(--navy)}
  .p{position:absolute;left:@8@;right:@8@;top:64%;font-size:@3.8@;line-height:1.4;color:var(--body)}
  .brand{position:absolute;left:@8@;right:@8@;bottom:12%;display:flex;justify-content:space-between;font-size:@3@;font-weight:700;color:var(--teal)}
"#;
const POST_1: &str = r#"
  <div class="dot"></div>
  <div class="k" data-a="up" data-cfg="org">Tên trang</div>
  <h1 class="t" data-a="up" style="--d:1">Một thông điệp<br><em>thật ngắn</em></h1>
  <p class="s" data-a="up" style="--d:2">Câu phụ giải thích vì sao người xem nên dừng lại đọc.</p>
  <span class="cta" data-a="pop" style="--d:3">Xem thêm →</span>
"#;
const POST_2: &str = r#"
  <div class="n" data-a="stamp">[số]</div>
  <h2 class="h" data-a="up" style="--d:1">Con số hoặc chi tiết đáng chú ý</h2>
  <p class="p" data-a="up" style="--d:2">Một hai câu giải thích. Bài nhiều ảnh: mỗi ảnh một ý, ảnh cuối là lời kêu gọi.</p>
  <div class="brand"><span data-cfg="org">Tên trang</span><span>2/2</span></div>
"#;

// ───── banner, ảnh bìa, thumbnail ─────

const BANNER_CSS: &str = r#"
  .stage.dark{background:linear-gradient(110deg,var(--navy) 35%,var(--teal) 100%)}
  .txt{position:absolute;left:8%;top:0;bottom:0;width:56%;display:flex;flex-direction:column;justify-content:center;gap:@4@}
  .k{font-size:@5@;font-weight:800;letter-spacing:.12em;text-transform:uppercase;color:var(--mint-2)}
  .t{font-size:@15@;line-height:1;font-weight:800;letter-spacing:-.03em}
  .t em{font-style:normal;color:var(--mint)}
  .s{font-size:@5.6@;line-height:1.3;color:rgba(255,255,255,.8)}
  .cta{align-self:flex-start;padding:@3@ @6@;border-radius:99px;background:var(--mint);color:var(--navy);font-weight:800;font-size:@5.4@}
  .art{position:absolute;right:6%;top:50%;width:@78@;height:@78@;transform:translateY(-50%);border-radius:50%;background:radial-gradient(circle at 35% 35%,var(--mint-2),var(--teal) 70%);box-shadow:0 0 0 @6@ rgba(127,220,193,.15),0 0 0 @14@ rgba(127,220,193,.07)}
"#;
const BANNER: &str = r#"
  <div class="art" data-a="zoom"></div>
  <div class="txt">
    <div class="k" data-a="up" data-cfg="org">Tên thương hiệu</div>
    <h1 class="t" data-a="up" style="--d:1">Tiêu đề <em>nổi bật</em></h1>
    <p class="s" data-a="up" style="--d:2" data-cfg="subtitle">Một dòng mô tả ngắn.</p>
  </div>
"#;

// ───── danh thiếp ─────

const CARD_CSS: &str = r#"
  .bar{position:absolute;left:0;top:0;bottom:0;width:3%;background:var(--mint)}
  .name{position:absolute;left:@11@;top:16%;font-size:@9@;font-weight:800;color:var(--navy);letter-spacing:-.01em}
  .role{position:absolute;left:@11@;top:36%;font-size:@4.2@;font-weight:600;color:var(--teal-2)}
  .info{position:absolute;left:@11@;bottom:13%;display:grid;gap:@1.6@;font-size:@3.8@;color:var(--body)}
  .logo{position:absolute;left:0;right:0;top:30%;text-align:center;font-size:@11@;font-weight:800;letter-spacing:-.02em}
  .logo em{font-style:normal;color:var(--mint)}
  .slogan{position:absolute;left:0;right:0;top:60%;text-align:center;font-size:@4.2@;color:rgba(255,255,255,.7)}
"#;
const CARD_FRONT: &str = r#"
  <div class="bar"></div>
  <div class="name">Họ và Tên</div>
  <div class="role">Chức danh · <span data-cfg="org">Tên đơn vị</span></div>
  <div class="info"><span>0900 000 000</span><span>ten@email.vn</span><span data-cfg="place">Địa chỉ</span></div>
"#;
const CARD_BACK: &str = r#"
  <div class="logo" data-cfg="org">Tên đơn vị</div>
  <div class="slogan" data-cfg="subtitle">Khẩu hiệu ngắn</div>
"#;

// ───── giấy khen ─────

const CERT_CSS: &str = r#"
  .stage{background:#fffdf6}
  .f1{position:absolute;inset:@3@;border:@0.8@ solid var(--gold)}
  .f2{position:absolute;inset:@5@;border:@0.25@ solid var(--gold)}
  .org{position:absolute;left:0;right:0;top:11%;text-align:center;font-size:@2.4@;font-weight:700;letter-spacing:.1em;text-transform:uppercase;color:var(--teal)}
  .t{position:absolute;left:0;right:0;top:22%;text-align:center;font-size:@11@;font-weight:800;letter-spacing:.06em;color:var(--clay)}
  .to{position:absolute;left:0;right:0;top:44%;text-align:center;font-size:@2.6@;color:var(--body)}
  .who{position:absolute;left:0;right:0;top:51%;text-align:center;font-size:@7@;font-weight:800;color:var(--navy)}
  .why{position:absolute;left:18%;right:18%;top:66%;text-align:center;font-size:@2.6@;line-height:1.5;color:var(--body)}
  .sign{position:absolute;right:14%;bottom:12%;text-align:center;font-size:@2.2@;color:var(--body)}
  .sign b{display:block;margin-top:@9@;font-size:@2.4@;color:var(--ink)}
  .date{position:absolute;left:14%;bottom:12%;font-size:@2.2@;font-style:italic;color:var(--muted)}
"#;
const CERT: &str = r#"
  <div class="f1"></div><div class="f2"></div>
  <div class="org" data-cfg="org">Tên đơn vị</div>
  <h1 class="t">Giấy khen</h1>
  <div class="to">Trân trọng trao tặng</div>
  <div class="who">Họ và Tên</div>
  <p class="why">Đã có thành tích xuất sắc trong [nội dung khen thưởng], góp phần vào [kết quả chung].</p>
  <div class="date" data-cfg="date">Ngày … tháng … năm …</div>
  <div class="sign">Thủ trưởng đơn vị<b>Họ và Tên</b></div>
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use deck::format::FORMATS;

    #[test]
    fn moi_kho_co_trang_dung_chuan() {
        for f in FORMATS {
            let ps = pages(f);
            assert_eq!(ps.is_empty(), f.is_slides(), "{}", f.id);
            for p in ps {
                if f.is_web() {
                    assert!(p.html.contains("<body class=\"web\" data-id=\"") && p.html.contains("../assets/web.css") && p.html.contains("../assets/deck.js"), "{}", p.file);
                    assert!(!p.html.contains("class=\"stage") && !p.html.contains("id=\"fit\""), "{}", p.file);
                    continue;
                }
                assert!(!Regex::new(r"@\d").unwrap().is_match(&p.html), "{} {}: còn ký hiệu @N@", f.id, p.file);
                assert!(p.html.contains("<section class=\"stage") && p.html.contains("../assets/deck.js") && p.html.contains("../assets/config.js"), "{}", p.file);
            }
        }
    }

    #[test]
    fn trang_web_5_muc() {
        let ps = pages(deck::format::find("web-page").unwrap());
        let ids: Vec<String> = ps.iter().map(|p| section_id(p.file, &p.html)).collect();
        assert_eq!(ids, ["dau-trang", "gioi-thieu", "tinh-nang", "so-lieu", "lien-he"]);
        // menu đầu trang trỏ tới các mục
        for id in &ids[1..] { assert!(ps[0].html.contains(&format!("href=\"#{id}\"")), "{id}") }
        assert!(ps[2].html.contains("cols-3"));
        assert!(WEB_CSS.contains("@media (max-width:720px)") && WEB_CSS.contains("fonts/fonts.css"));
    }

    #[test]
    fn ma_muc() {
        assert_eq!(section_id("slides/02-gioi-thieu.html", "<body class=\"web\">"), "gioi-thieu");
        assert_eq!(section_id("02-gioi-thieu.html", "<body class=\"web\" data-id=\"x-1\">"), "x-1");
        assert_eq!(section_id("slides/07.html", ""), "muc-07");
        assert_eq!(slug_id("Liên hệ"), "lien-he");
        assert_eq!(slug_id("!!!"), "muc");
    }

    #[test]
    fn doi_don_vi() {
        let f = deck::format::find("post-square").unwrap();
        assert_eq!(px("font-size:@10@;right:-@5@", f), "font-size:108px;right:-54px");
    }
}
