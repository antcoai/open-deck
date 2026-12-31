//! Maket sự kiện (phông sân khấu, băng rôn, phướn): mẫu dựng sẵn + kho riêng của từng người.
//!
//! Mỗi mẫu là một trang HTML có tối đa 4 ô chữ `data-o` (đơn vị, dòng mở, tên sự kiện, dòng phụ) và một
//! bộ màu `data-mau` trên .stage. Tạo maket mới = chọn mẫu (hoặc để app chọn mẫu hợp và hay dùng) + một câu
//! mô tả: AI chỉ tách câu đó thành 4 ô (`parse_fill`), app tự ghép vào mẫu nên bố cục luôn đúng.
//!
//! Kho riêng: `<dir>/<id>/{maket.json, trang.html, anh.jpg, assets/…}`; lượt dùng mẫu chung ở `<dir>/dung.json`.

use crate::khuon;
use deck::format::{Format, Layout};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, RwLock};

// ───── loại sự kiện ─────

/// (mã, tên, từ khoá nhận ra trong câu mô tả, cách viết nội dung cho AI)
pub const LOAI: &[(&str, &str, &[&str], &str)] = &[
    ("dai-hoi", "Đại hội", &["đại hội"], "mo: để trống hoặc khẩu hiệu người dùng đưa. ten: tên đại hội đầy đủ, số lần bằng số La Mã. phu: nhiệm kỳ; ngày, nơi."),
    ("tet", "Tết, tất niên", &["tết", "tất niên", "đầu xuân", "mừng xuân", "tân niên", "year end", "năm mới", "hội xuân"], "mo: \"Xuân <can chi> <năm>\" hoặc \"Chúc mừng năm mới\". ten: Tiệc tất niên / Gặp mặt đầu xuân… phu: chủ đề hoặc ngày, nơi."),
    ("khai-truong", "Khai trương", &["khai trương", "khuyến mãi", "giảm giá", "ưu đãi", "khánh thành"], "mo: \"Tưng bừng khai trương\" / \"Lễ khai trương\". ten: tên cửa hàng hoặc ưu đãi lớn nhất. phu: ngày; địa chỉ, hotline."),
    ("vinh-danh", "Vinh danh, trao giải", &["vinh danh", "trao giải", "khen thưởng", "gala", "trao thưởng", "tuyên dương", "chúc mừng", "chung kết"], "mo: \"Lễ vinh danh\" / \"Lễ trao giải\". ten: tên giải hoặc đối tượng được vinh danh. phu: chủ đề hoặc ngày, nơi."),
    ("truong-hoc", "Trường học, tri ân", &["khai giảng", "bế giảng", "tốt nghiệp", "tổng kết năm học", "nhà giáo", "20/11", "20-11", "tri ân", "tri ơn", "ra trường"], "mo: \"Lễ khai giảng\" / \"Lễ kỷ niệm\"… ten: tên buổi lễ. phu: năm học; ngày, nơi."),
    ("ky-niem", "Kỷ niệm", &["kỷ niệm", "kỉ niệm", "thành lập", "ngày truyền thống", "quốc khánh", "30/4", "2/9"], "mo: \"Lễ kỷ niệm\". ten: \"<số> năm Ngày …\". phu: mốc thời gian (ngày xưa - ngày nay) hoặc ngày, nơi."),
    ("ra-mat", "Ra mắt sản phẩm", &["ra mắt", "giới thiệu sản phẩm", "launch", "mở bán", "công bố"], "mo: \"Lễ ra mắt\". ten: tên sản phẩm, dự án. phu: câu định vị hoặc ngày, nơi."),
    ("hoi-thao", "Hội thảo, tập huấn", &["hội thảo", "tập huấn", "toạ đàm", "tọa đàm", "workshop", "diễn đàn", "đào tạo", "seminar"], "mo: \"Hội thảo\" / \"Tập huấn\". ten: tên chủ đề. phu: ngày, nơi."),
    ("hoi-nghi", "Hội nghị", &["hội nghị", "tổng kết", "sơ kết", "họp", "ký kết", "triển khai"], "mo: \"Hội nghị\". ten: nội dung hội nghị. phu: ngày, nơi."),
    ("chao-mung", "Chào mừng", &["chào mừng", "đón đoàn", "chào đón", "đón tiếp", "welcome", "thăm"], "mo: \"Nhiệt liệt chào mừng\". ten: tên đoàn, khách hoặc sự kiện được chào mừng (không lặp chữ chào mừng). phu: việc họ đến làm, hoặc ngày, nơi."),
];

pub fn loai_ten(id: &str) -> &'static str { LOAI.iter().find(|l| l.0 == id).map_or("Sự kiện", |l| l.1) }

/// Chữ thường, đưa về dạng dựng sẵn (NFC) để so từ khoá.
fn norm(s: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    s.nfc().collect::<String>().to_lowercase()
}

/// `w` có mặt trong `s` như một cụm trọn chữ ("tết" không khớp "tiết", "họp" không khớp "họpmặt").
fn has_word(s: &str, w: &str) -> bool {
    s.match_indices(w).any(|(i, _)| {
        !s[..i].chars().next_back().is_some_and(char::is_alphanumeric) && !s[i + w.len()..].chars().next().is_some_and(char::is_alphanumeric)
    })
}

/// Đoán loại sự kiện từ câu mô tả; LOAI xếp từ cụ thể tới chung nên lấy loại khớp đầu tiên.
pub fn doan(text: &str) -> Option<&'static str> {
    let t = norm(text);
    LOAI.iter().find(|l| l.2.iter().any(|w| has_word(&t, w))).map(|l| l.0)
}

// ───── bộ màu ─────

/// (mã, tên cho AI, từ khoá, nền trong/giữa/ngoài, chữ chính sáng/đậm, dòng mở, dòng phụ, hoạ tiết, bóng chữ)
type Mau9 = (&'static str, &'static str, [&'static str; 9]);
const MAU: &[Mau9] = &[
    ("do", "đỏ cờ, chữ vàng nhũ", ["#e3261c", "#c8161d", "#8e0b10", "#fff2b0", "#ffc928", "#ffffff", "#ffe680", "#ffd200", "#5a0a0a"]),
    ("xanh", "xanh dương đậm, chữ trắng", ["#1769c9", "#0d47a1", "#06245a", "#ffffff", "#d9ebff", "#ffd84a", "#ffffff", "#9fd0ff", "#031a44"]),
    ("la", "xanh lá, chữ trắng", ["#1f9152", "#11703a", "#063d1d", "#ffffff", "#eaffd9", "#ffe680", "#ffffff", "#c4f5d0", "#04301a"]),
    ("cam", "vàng cam, chữ đỏ", ["#ffe04d", "#ffbf0f", "#fb8c00", "#d0121c", "#a80d14", "#8e0b10", "#6b0a0e", "#ffffff", "#ffe9a8"]),
    ("tim", "tím đậm, chữ trắng", ["#6d35d6", "#471b94", "#220b52", "#ffffff", "#eadcff", "#ffd84a", "#ffffff", "#d3b5ff", "#16063a"]),
    ("kem", "nền kem sáng, chữ đỏ đô", ["#fffdf7", "#fdf3dc", "#f3dcae", "#c0141c", "#930d13", "#8a5a14", "#5c3a10", "#d59b35", "#fff6e0"]),
    ("den", "đen sang trọng, chữ vàng", ["#34323a", "#19181d", "#08080a", "#fff2b0", "#e0a92e", "#ffffff", "#ecdca8", "#d9a441", "#000000"]),
];

fn mau_css() -> String {
    MAU.iter().map(|(id, _, c)| format!("  .stage[data-mau=\"{id}\"]{{--n1:{};--n2:{};--n3:{};--c1:{};--c2:{};--mo:{};--phu:{};--ve:{};--bg:{}}}\n",
        c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], c[8])).collect()
}

// ───── mẫu dựng sẵn ─────

/// Dáng của khổ: mẫu chung chia theo dáng.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dang { Phong, Ngang, Doc }

pub fn dang(f: &Format) -> Option<Dang> {
    (f.layout == Layout::Bangron).then(|| if f.h > f.w { Dang::Doc } else if f.w > f.h * 3 { Dang::Ngang } else { Dang::Phong })
}

#[derive(Debug, Clone, Copy)]
pub struct MauChung {
    pub id: &'static str,
    pub ten: &'static str,
    pub dang: Dang,
    /// các loại sự kiện hợp mẫu, loại đầu là chính
    pub loai: &'static [&'static str],
    mau: &'static str,
    css: &'static str,
    /// phần trang trí (sau chữ)
    ve: &'static str,
    /// khối chữ
    chu: &'static str,
    /// nội dung mẫu: đơn vị, dòng mở, tên, dòng phụ
    vd: [&'static str; 4],
    anh: &'static [u8],
}

impl MauChung {
    /// Ảnh xem trước JPEG (sinh bằng `cargo run -p ai --example maket_anh`).
    pub fn anh(&self) -> &'static [u8] { self.anh }
}

const CSS: &str = r#"
  .stage{background:radial-gradient(ellipse at 50% 40%,var(--n1) 0%,var(--n2) 52%,var(--n3) 100%);color:var(--mo);font-family:'Roboto Condensed',var(--font)}
  .v{position:absolute;pointer-events:none;color:var(--ve)}
  .v svg{width:100%;height:100%;display:block}
  .box{position:absolute;left:$L;right:$R;top:$T;bottom:$B;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:@2.2@;text-align:center}
  .don,.mo,.ten,.phu{width:100%;line-height:1.2;white-space:nowrap}
  .ten{font-size:@4@}
  .don{font-weight:700;text-transform:uppercase;letter-spacing:.05em;color:var(--phu)}
  .mo{font-weight:700;text-transform:uppercase;letter-spacing:.05em;color:var(--mo)}
  .ten{font-weight:900;line-height:1.18;text-transform:uppercase;letter-spacing:0;margin:0;background:linear-gradient(180deg,var(--c1) 18%,var(--c2) 78%) 0 0/100% 1.18em;-webkit-background-clip:text;background-clip:text;color:transparent;filter:drop-shadow(0 @0.45@ 0 var(--bg))}
  .phu{font-weight:600;color:var(--phu)}
"#;

/// Dải lụa ở chân phông, theo màu của bộ.
const LUA: &str = r#"<div class="v" style="left:0;right:0;bottom:0;height:27%"><svg viewBox="0 0 1000 200" preserveAspectRatio="none" aria-hidden="true"><path style="fill:var(--n3)" d="M0 90C220 10 420 40 600 90S880 130 1000 40V200H0Z"/><path style="fill:var(--ve)" d="M0 96C220 18 420 46 600 96S880 136 1000 48V58C880 148 780 148 600 108S220 34 0 112Z"/><path style="fill:var(--n2)" d="M0 150C240 80 420 110 620 145S880 170 1000 110V200H0Z"/><path style="fill:var(--ve);opacity:.55" d="M0 154C240 84 420 114 620 149S880 174 1000 114V119C880 181 800 181 620 156S240 92 0 162Z"/></svg></div>"#;

const TRO: &str = r#"<div class="v" style="left:0;right:0;top:-@30@;bottom:0;opacity:.16">{{tia-sang}}</div>
  <div class="v" style="left:0;right:0;margin:0 auto;top:-@14@;width:@106@;height:@106@;opacity:.15">{{trong-dong}}</div>
  [[LUA]]"#;
const KHUNG: &str = r#"<div class="v" style="left:-@34@;bottom:-@16@;width:@88@;height:@88@;opacity:.15">{{trong-dong}}</div>
  <div class="v" style="right:-@34@;bottom:-@16@;width:@88@;height:@88@;opacity:.15">{{trong-dong}}</div>
  <div class="v" style="left:0;right:0;top:@1.4@;height:@3@">{{hoi-van}}</div>
  <div class="v" style="left:0;right:0;bottom:@1.4@;height:@3@">{{hoi-van}}</div>
  <div class="v" style="left:0;right:0;margin:0 auto;bottom:@7@;width:@38@;height:@22@;opacity:.9">{{sen}}</div>"#;
const PHAO: &str = r#"<div class="v" style="left:-10%;right:-10%;top:-@40@;bottom:-@10@;opacity:.34">{{tia-sang}}</div>
  <div class="v" style="left:@3@;top:@5@;width:@40@;height:@26@;opacity:.85">{{phao-hoa}}</div>
  <div class="v" style="right:@3@;top:@5@;width:@40@;height:@26@;opacity:.85;transform:scaleX(-1)">{{phao-hoa}}</div>
  [[LUA]]"#;

const GIUA: &str = r#"<div class="box">
    <div class="don" data-o="don" data-fit="[[D]]" style="font-size:[[D]]px" data-a="up">[[don]]</div>
    <div class="mo" data-o="mo" data-fit="[[M]]" style="font-size:[[M]]px" data-a="up">[[mo]]</div>
    <h1 class="ten" data-o="ten" data-fit="[[T]]" data-a="up">[[ten]]</h1>
    <div class="phu" data-o="phu" data-fit="[[P]]" style="font-size:[[P]]px" data-a="up">[[phu]]</div>
  </div>"#;

macro_rules! mc {
    ($dang:ident, $pre:literal, $id:literal, $ten:literal, $loai:expr, $mau:literal, $css:expr, $ve:expr, $chu:expr, $vd:expr) => {
        MauChung { id: concat!($pre, $id), ten: $ten, dang: Dang::$dang, loai: $loai, mau: $mau, css: $css, ve: $ve, chu: $chu, vd: $vd,
            anh: include_bytes!(concat!("../maket/anh/", $pre, $id, ".jpg")) }
    };
}

const LECH_CSS: &str = "\n  .box{right:34%;align-items:flex-start;text-align:left}\n  .mo{color:var(--mo)}\n  .gach{width:@16@;height:@1@;background:var(--mo);flex:none}\n";
const LECH: &str = r#"<div class="box">
    <div class="don" data-o="don" data-fit="[[D]]" style="font-size:[[D]]px" data-a="up">[[don]]</div>
    <div class="gach"></div>
    <div class="mo" data-o="mo" data-fit="[[M]]" style="font-size:[[M]]px" data-a="up">[[mo]]</div>
    <h1 class="ten" data-o="ten" data-fit="[[T]]" data-a="up">[[ten]]</h1>
    <div class="phu" data-o="phu" data-fit="[[P]]" style="font-size:[[P]]px" data-a="up">[[phu]]</div>
  </div>"#;
const KHOI_CSS: &str = "\n  .manh{position:absolute;left:0;top:0;bottom:0;width:38%;background:linear-gradient(160deg,var(--n1),var(--n3));clip-path:polygon(0 0,100% 0,78% 100%,0 100%)}\n  .manh2{position:absolute;left:0;top:0;bottom:0;width:40%;background:var(--ve);clip-path:polygon(0 0,100% 0,78% 100%,0 100%)}\n  .stage{background:linear-gradient(120deg,#fff 40%,#e9eef6 100%)}\n  .trai{position:absolute;left:$L;width:25%;top:$T;bottom:$B;display:flex;flex-direction:column;justify-content:center;gap:@4@}\n  .box{left:42%;align-items:flex-start;text-align:left}\n  .ten{background:none;color:var(--n2);filter:none}\n  .phu{color:#2b3444}\n  .trai .don{color:#fff}\n";
const KHOI: &str = r#"<div class="trai"><div class="don" data-o="don" data-fit="[[D]]" style="font-size:[[D]]px" data-a="up">[[don]]</div><div class="mo" data-o="mo" data-fit="[[M2]]" style="font-size:[[M2]]px" data-a="up">[[mo]]</div></div>
  <div class="box">
    <h1 class="ten" data-o="ten" data-fit="[[T]]" data-a="up">[[ten]]</h1>
    <div class="phu" data-o="phu" data-fit="[[P]]" style="font-size:[[P]]px" data-a="up">[[phu]]</div>
  </div>"#;
const KHOI_VE: &str = r#"<div class="manh2"></div><div class="manh"></div>
  <div class="v" style="right:-@26@;bottom:-@40@;width:@92@;height:@92@;color:var(--n2);opacity:.07">{{trong-dong}}</div>"#;

/// Mẫu chung. Thứ tự là thứ tự hiện khi chưa có lượt dùng nào.
pub const CHUNG: &[MauChung] = &[
    // ── phông sân khấu ──
    mc!(Phong, "phong-", "chao-mung", "Chào mừng trang trọng", &["chao-mung", "hoi-nghi"], "do", "\n  .box{bottom:36%}\n", KHUNG, GIUA,
        ["Trường THPT Nguyễn Trãi", "Nhiệt liệt chào mừng", "Đoàn công tác\nSở Giáo dục và Đào tạo", "Về thăm và làm việc với nhà trường"]),
    mc!(Phong, "phong-", "hoi-nghi", "Hội nghị xanh", &["hoi-nghi", "chao-mung"], "xanh", "", TRO, GIUA,
        ["Công ty Cổ phần An Phát", "Hội nghị", "Tổng kết năm 2026\nTriển khai kế hoạch 2027", "Hà Nội, ngày 15 tháng 01 năm 2027"]),
    mc!(Phong, "phong-", "dai-hoi", "Đại hội, cờ hai bên", &["dai-hoi"], "do", "\n  .box{top:19%}\n  .co{position:absolute;top:$T;width:@21@;height:@14@}\n  .cho{display:grid;place-items:center;text-align:center;font-size:@1.7@;color:#fff;border:@0.3@ dashed rgba(255,255,255,.7)}\n", concat!(r#"<div class="v" style="left:0;right:0;top:-@30@;bottom:0;opacity:.16">{{tia-sang}}</div>
  <div class="v" style="left:0;right:0;margin:0 auto;top:-@14@;width:@106@;height:@106@;opacity:.15">{{trong-dong}}</div>
  [[LUA]]
  <div class="co cho" style="left:$L">Đảng kỳ hoặc cờ Đoàn, Hội<br>(chèn ảnh chuẩn)</div>
  <div class="v co" style="right:$R">{{co-bay}}</div>"#), GIUA,
        ["Đảng bộ xã Tân Tiến", "", "Đại hội đại biểu\nlần thứ XXV", "Nhiệm kỳ 2025 – 2030"]),
    mc!(Phong, "phong-", "ky-niem", "Kỷ niệm trống đồng", &["ky-niem", "dai-hoi", "chao-mung"], "do", "", TRO, GIUA,
        ["Công đoàn Công ty Hoà Bình", "Lễ kỷ niệm", "20 năm\nngày thành lập", "15/01/2007 – 15/01/2027"]),
    mc!(Phong, "phong-", "khai-truong", "Khai trương rực rỡ", &["khai-truong", "ra-mat"], "cam", "", PHAO, GIUA,
        ["Siêu thị Minh Tâm", "Tưng bừng khai trương", "Chi nhánh\nCầu Giấy", "Ngày 20/01/2027 · 125 Cầu Giấy, Hà Nội"]),
    mc!(Phong, "phong-", "hoi-thao", "Hội thảo lệch trái", &["hoi-thao", "ra-mat", "hoi-nghi"], "xanh", LECH_CSS, r#"<div class="v" style="right:-@34@;top:-@16@;width:@118@;height:@118@;opacity:.2">{{trong-dong}}</div>
  <div class="v" style="left:0;right:0;bottom:@3@;height:@8@;opacity:.35">{{song}}</div>"#, LECH,
        ["Hiệp hội Doanh nghiệp trẻ", "Hội thảo", "Chuyển đổi số\ncho doanh nghiệp nhỏ", "Đà Nẵng, 08/03/2027"]),
    mc!(Phong, "phong-", "ra-mat", "Ra mắt hai mảng", &["ra-mat", "hoi-thao", "khai-truong"], "tim", KHOI_CSS, KHOI_VE, KHOI,
        ["Công ty\nSao Việt", "Lễ\nra mắt", "Ứng dụng\nSổ tay số", "TP. Hồ Chí Minh, 12/02/2027"]),
    mc!(Phong, "phong-", "vinh-danh", "Vinh danh đen vàng", &["vinh-danh", "ky-niem"], "den", "\n  .box{top:15%}\n", concat!(r#"<div class="v" style="left:-10%;right:-10%;top:-@40@;bottom:-@10@;opacity:.26">{{tia-sang}}</div>
  <div class="v" style="left:0;right:0;margin:0 auto;top:@4@;width:@10@;height:@9.5@">{{sao-khoi}}</div>
  [[LUA]]"#), GIUA,
        ["Tập đoàn Đại Dương", "Gala vinh danh", "Gương mặt\nxuất sắc 2026", "Cùng nhau toả sáng"]),
    mc!(Phong, "phong-", "tri-an", "Hoa sen nền sáng", &["truong-hoc", "ky-niem", "hoi-nghi"], "kem", "", r#"<div class="v" style="left:-@6@;bottom:-@4@;width:@56@;height:@36@">{{sen-hong}}</div>
  <div class="v" style="right:-@6@;bottom:-@4@;width:@56@;height:@36@;transform:scaleX(-1)">{{sen-hong}}</div>
  <div class="v" style="left:0;right:0;bottom:0;height:@8@;opacity:.6">{{song}}</div>
  <div class="v" style="left:0;right:0;top:@1.2@;height:@2.6@;opacity:.8">{{vien-trong}}</div>"#, GIUA,
        ["Trường THCS Lê Quý Đôn", "Lễ kỷ niệm", "Ngày Nhà giáo\nViệt Nam 20/11", "Năm học 2026 – 2027"]),
    mc!(Phong, "phong-", "tet", "Tết đào và đèn lồng", &["tet"], "do", "\n  .box{left:30%}\n", r#"<div class="v" style="left:-@6@;top:-@8@;width:@72@;height:@37@">{{canh-dao}}</div>
  <div class="v" style="left:@6@;top:@25@;width:@13@;height:@24@">{{den-long}}</div>
  <div class="v" style="left:@23@;top:@20@;width:@10@;height:@18@">{{den-long}}</div>
  <div class="v" style="right:-@4@;bottom:@12@;width:@60@;height:@24@;opacity:.18">{{may}}</div>
  [[LUA]]"#, GIUA,
        ["Công ty Cổ phần Hưng Thịnh", "Xuân Đinh Mùi 2027", "Gặp mặt\nđầu xuân", "Đoàn kết – Bứt phá – Thành công"]),
    // ── băng rôn ngang ──
    mc!(Ngang, "ngang-", "chao-mung", "Chào mừng trống đồng", &["chao-mung", "dai-hoi", "hoi-nghi"], "do", "\n  .box{left:9%;right:9%;top:13%;bottom:13%;gap:@1.5@}\n", r#"<div class="v" style="left:-@40@;top:-@20@;width:@140@;height:@140@;opacity:.16">{{trong-dong}}</div>
  <div class="v" style="right:-@40@;top:-@20@;width:@140@;height:@140@;opacity:.16">{{trong-dong}}</div>
  <div class="v" style="left:0;right:0;top:@2@;height:@6@">{{hoi-van}}</div>
  <div class="v" style="left:0;right:0;bottom:@2@;height:@6@">{{hoi-van}}</div>"#, GIUA,
        ["", "Nhiệt liệt chào mừng", "Đoàn công tác Sở Giáo dục và Đào tạo", "Về thăm và làm việc với Trường THPT Nguyễn Trãi"]),
    mc!(Ngang, "ngang-", "ky-niem", "Kỷ niệm sao vàng", &["ky-niem", "vinh-danh", "dai-hoi"], "do", "\n  .box{left:15%;right:15%;gap:@1.5@}\n", r#"<div class="v" style="left:0;right:0;top:-@60@;bottom:-@60@;opacity:.2">{{tia-sang}}</div>
  <div class="v" style="left:@14@;top:@24@;width:@54@;height:@52@">{{sao-khoi}}</div>
  <div class="v" style="right:@14@;top:@24@;width:@54@;height:@52@">{{sao-khoi}}</div>"#, GIUA,
        ["", "Nhiệt liệt chào mừng", "20 năm ngày thành lập Công ty", "15/01/2007 – 15/01/2027"]),
    mc!(Ngang, "ngang-", "khai-truong", "Khai trương pháo hoa", &["khai-truong", "ra-mat"], "cam", "\n  .box{left:16%;right:16%;gap:@1.5@}\n", r#"<div class="v" style="left:0;right:0;top:-@60@;bottom:-@60@;opacity:.4">{{tia-sang}}</div>
  <div class="v" style="left:@6@;top:@20@;width:@70@;height:@60@">{{phao-hoa}}</div>
  <div class="v" style="right:@6@;top:@20@;width:@70@;height:@60@;transform:scaleX(-1)">{{phao-hoa}}</div>"#, GIUA,
        ["", "Tưng bừng khai trương", "Siêu thị Minh Tâm", "Ngày 20/01/2027 · 125 Cầu Giấy, Hà Nội"]),
    mc!(Ngang, "ngang-", "hai-mang", "Hai mảng màu", &["hoi-thao", "hoi-nghi", "ra-mat"], "xanh", concat!("\n  .manh{position:absolute;left:0;top:0;bottom:0;width:30%;background:linear-gradient(160deg,var(--n1),var(--n3));clip-path:polygon(0 0,100% 0,90% 100%,0 100%)}\n  .manh2{position:absolute;left:0;top:0;bottom:0;width:31%;background:var(--ve);clip-path:polygon(0 0,100% 0,90% 100%,0 100%)}\n  .stage{background:linear-gradient(120deg,#fff 40%,#e9eef6 100%)}\n  .trai{position:absolute;left:$L;width:23%;top:$T;bottom:$B;display:flex;flex-direction:column;justify-content:center;gap:@4@}\n  .box{left:33%;align-items:flex-start;text-align:left}\n  .ten{background:none;color:var(--n2);filter:none}\n  .phu{color:#2b3444}\n  .trai .don{color:#fff}\n"), KHOI_VE, KHOI,
        ["Hiệp hội\nDoanh nghiệp trẻ", "Hội thảo", "Chuyển đổi số\ncho doanh nghiệp nhỏ", "Đà Nẵng, 08/03/2027"]),
    mc!(Ngang, "ngang-", "tri-an", "Hoa sen nền sáng", &["truong-hoc", "ky-niem"], "kem", "\n  .box{left:19%;right:19%;gap:@1.5@}\n", r#"<div class="v" style="left:-@4@;bottom:-@6@;width:@110@;height:@78@">{{sen-hong}}</div>
  <div class="v" style="right:-@4@;bottom:-@6@;width:@110@;height:@78@;transform:scaleX(-1)">{{sen-hong}}</div>
  <div class="v" style="left:0;right:0;top:@2@;height:@6@;opacity:.8">{{vien-trong}}</div>"#, GIUA,
        ["", "Chào mừng", "Ngày Nhà giáo Việt Nam 20/11", "Trường THCS Lê Quý Đôn"]),
    mc!(Ngang, "ngang-", "tet", "Tết đào mai", &["tet"], "do", "\n  .box{left:23%;right:23%;gap:@1.5@}\n", r#"<div class="v" style="left:-@6@;top:-@8@;width:@120@;height:@62@">{{canh-dao}}</div>
  <div class="v" style="right:-@6@;top:-@8@;width:@120@;height:@62@;transform:scaleX(-1)">{{canh-mai}}</div>
  <div class="v" style="left:@12@;top:@44@;width:@26@;height:@48@">{{den-long}}</div>
  <div class="v" style="right:@12@;top:@44@;width:@26@;height:@48@">{{den-long}}</div>"#, GIUA,
        ["", "Xuân Đinh Mùi 2027", "Chúc mừng năm mới", "An khang – Thịnh vượng"]),
    // ── phướn dọc ──
    mc!(Doc, "doc-", "chao-mung", "Phướn sao vàng", &["chao-mung", "dai-hoi", "ky-niem", "hoi-nghi"], "do", "\n  .box{top:30%;bottom:20%}\n", r#"<div class="v" style="left:-@30@;top:-@30@;width:@160@;height:@160@;opacity:.15">{{trong-dong}}</div>
  <div class="v" style="left:0;right:0;margin:0 auto;top:@22@;width:@44@;height:@42@">{{sao-khoi}}</div>
  <div class="v" style="left:0;right:0;margin:0 auto;bottom:@20@;width:@50@;height:@28@">{{sen}}</div>"#, GIUA,
        ["", "Chào mừng", "Đại hội\nđại biểu\nlần thứ\nXXV", "Nhiệm kỳ 2025 – 2030"]),
    mc!(Doc, "doc-", "khai-truong", "Phướn khai trương", &["khai-truong", "ra-mat", "vinh-danh"], "cam", "\n  .box{top:26%;bottom:12%}\n", r#"<div class="v" style="left:-60%;right:-60%;top:-10%;bottom:0;opacity:.4">{{tia-sang}}</div>
  <div class="v" style="left:0;right:0;margin:0 auto;top:@20@;width:@84@;height:@44@">{{phao-hoa}}</div>"#, GIUA,
        ["Siêu thị Minh Tâm", "Tưng bừng", "Khai\ntrương", "20/01/2027\n125 Cầu Giấy"]),
    mc!(Doc, "doc-", "su-kien", "Phướn sự kiện xanh", &["hoi-thao", "truong-hoc", "hoi-nghi", "ra-mat"], "xanh", "\n  .box{top:12%;bottom:24%}\n", r#"<div class="v" style="left:-@20@;bottom:-@40@;width:@140@;height:@140@;opacity:.25">{{trong-dong}}</div>
  <div class="v" style="left:0;right:0;bottom:@18@;height:@12@;opacity:.5">{{song}}</div>"#, GIUA,
        ["Trường ĐH Phương Đông", "Ngày hội", "Tư vấn\ntuyển sinh\n2027", "14/03/2027"]),
    mc!(Doc, "doc-", "tet", "Phướn Tết", &["tet"], "do", "\n  .box{top:34%;bottom:14%}\n", r#"<div class="v" style="left:-@8@;top:@16@;width:@116@;height:@58@">{{canh-mai}}</div>
  <div class="v" style="left:@8@;top:@54@;width:@16@;height:@30@">{{den-long}}</div>
  <div class="v" style="right:@8@;top:@54@;width:@16@;height:@30@">{{den-long}}</div>"#, GIUA,
        ["", "Đinh Mùi 2027", "Chúc\nmừng\nnăm mới", "An khang – Thịnh vượng"]),
];

/// HTML một mẫu chung cho khổ `f`, chữ là nội dung mẫu.
pub fn chung_html(m: &MauChung, f: &Format) -> String {
    let short = f.w.min(f.h) as f64;
    // cỡ chữ lớn nhất (% cạnh ngắn) theo dáng: đơn vị, dòng mở, dòng mở ở mảng trái, tên, dòng phụ
    let (d, mo, mo2, t, p) = match m.dang { Dang::Phong => (4.6, 7.0, 11.0, 22.0, 5.4), Dang::Ngang => (11.0, 15.0, 17.0, 46.0, 12.0), Dang::Doc => (8.0, 13.0, 13.0, 32.0, 8.5) };
    let px = |x: f64| ((x * short / 100.0).round() as i64).to_string();
    let body = format!("  {}\n  {}\n", m.ve, m.chu).replace("[[LUA]]", LUA)
        .replace("[[D]]", &px(d)).replace("[[M]]", &px(mo)).replace("[[M2]]", &px(mo2)).replace("[[T]]", &px(t)).replace("[[P]]", &px(p));
    let css = format!("{}{CSS}{}", mau_css(), m.css);
    let html = format!(
        "<!doctype html>\n<html lang=\"vi\">\n<head>\n<meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n<title>{}</title>\n<link rel=\"stylesheet\" href=\"../assets/deck.css\">\n<script src=\"../assets/config.js\"></script><script src=\"../assets/deck.js\"></script>\n<style>\n{}</style>\n</head>\n<body>\n<div id=\"fit\"><section class=\"stage\" data-nofoot data-mau=\"{}\">\n{}</section></div>\n</body>\n</html>\n",
        m.ten, khuon::fill(&css, f), m.mau, khuon::fill(&body, f));
    let html = O.iter().fold(html, |h, o| h.replace(&format!("[[{o}]]"), ""));
    let [don, mo, ten, phu] = m.vd.map(str::to_string);
    dien(&html, &Noi { don, mo, ten, phu, ..Default::default() })
}

// ───── ô chữ ─────

/// Bốn ô chữ của mọi mẫu.
pub const O: [&str; 4] = ["don", "mo", "ten", "phu"];

/// Chữ thường → HTML (xuống dòng thành <br>).
fn chu(s: &str) -> String {
    s.trim().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('\n', "<br>")
}

/// Vị trí ô `o`: (đầu thẻ mở, đầu nội dung, cuối nội dung, cuối thẻ đóng).
fn tim_o(html: &str, o: &str) -> Option<(usize, usize, usize, usize)> {
    let at = html.find(&format!("data-o=\"{o}\""))?;
    let start = html[..at].rfind('<')?;
    let name: String = html[start + 1..].chars().take_while(char::is_ascii_alphanumeric).collect();
    if name.is_empty() { return None }
    let inner = at + html[at..].find('>')? + 1;
    let (open, close) = (format!("<{name}"), format!("</{name}"));
    let (mut depth, mut i) = (1, inner);
    loop {
        let c = i + html[i..].find(&close)?;
        // thẻ mở cùng tên nằm trước thẻ đóng: lồng thêm một mức ("<b" không tính "<br")
        let nested = html[i..c].match_indices(&open).filter(|(k, _)| !html[i + k + open.len()..].starts_with(|x: char| x.is_ascii_alphanumeric())).count();
        depth += nested;
        depth -= 1;
        let end = c + html[c..].find('>')? + 1;
        if depth == 0 { return Some((start, inner, c, end)) }
        i = end;
    }
}

pub fn co_o(html: &str) -> bool { tim_o(html, "ten").is_some() }

/// Nội dung cho một maket, tách từ câu mô tả.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Noi {
    pub loai: String,
    pub don: String,
    pub mo: String,
    pub ten: String,
    pub phu: String,
    /// bộ màu người dùng yêu cầu (rỗng = giữ màu của mẫu)
    pub mau: String,
    /// yêu cầu ngoài 4 ô chữ và màu, để trợ lý làm tiếp
    pub them: String,
}

impl Noi {
    fn o(&self, o: &str) -> &str { match o { "don" => &self.don, "mo" => &self.mo, "ten" => &self.ten, _ => &self.phu } }
    /// Còn chỗ người dùng phải điền.
    pub fn thieu(&self) -> bool { O.iter().any(|o| self.o(o).contains("[cần điền")) }
    pub fn ten_dong(&self) -> String { self.ten.split_whitespace().collect::<Vec<_>>().join(" ") }
}

/// Điền nội dung vào mẫu: ô trống thì bỏ hẳn phần tử; đổi bộ màu nếu có yêu cầu.
pub fn dien(html: &str, n: &Noi) -> String {
    let mut h = html.to_string();
    for o in O {
        let Some((s, a, b, e)) = tim_o(&h, o) else { continue };
        let v = chu(n.o(o));
        // ô trống vẫn giữ thẻ (ẩn), để lần sau dùng lại mẫu còn điền được
        let mut tag = h[s..a].replace(" hidden>", ">");
        if v.is_empty() { tag = format!("{} hidden>", tag.trim_end_matches('>')) }
        h.replace_range(s..e, &format!("{tag}{v}{}", &h[b..e].to_string()));
    }
    if MAU.iter().any(|m| m.0 == n.mau) {
        static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(<section[^>]*\sdata-mau=")[a-z-]*(")"#).unwrap());
        h = RE.replace(&h, format!("${{1}}{}${{2}}", n.mau)).into_owned();
    }
    h
}

/// Trang bỏ chữ trong ô và màu: hai trang cùng khung thì cùng bố cục.
fn khung(html: &str) -> String {
    let h = dien(html, &Noi { mau: MAU[0].0.into(), ..Default::default() });
    static T: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<title>[^<]*</title>").unwrap());
    T.replace(&h, "").split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn cung_bo_cuc(a: &str, b: &str) -> bool { khung(a) == khung(b) }

/// Chữ nhìn thấy nằm ngoài 4 ô (chữ của sự kiện cũ còn trong mẫu riêng).
pub fn chu_ngoai(html: &str) -> String {
    let h = dien(html, &Noi::default());
    static BO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<(style|script|svg|title)\b.*?</(style|script|svg|title)>|<!--.*?-->|<[^>]+>").unwrap());
    BO.replace_all(&h, " ").split_whitespace().collect::<Vec<_>>().join(" ")
}

// ───── câu mô tả → nội dung ─────

pub const HE: &str = "Bạn soạn chữ cho maket sự kiện tiếng Việt (phông sân khấu, băng rôn, phướn). Chỉ trả về MỘT đối tượng JSON, không giải thích, không dùng công cụ.";

/// Câu hỏi cho AI: tách mô tả thành 4 ô. `mau` = (tên, loại) của mẫu người dùng đã chọn.
pub fn hoi(text: &str, f: &Format, mau: Option<(&str, &str)>, hom_nay: &str) -> String {
    let dong = match dang(f) {
        Some(Dang::Ngang) => "ten: 1 dòng, tối đa 2 dòng, mỗi dòng ≤ 8 tiếng. phu: 1 dòng.",
        Some(Dang::Doc) => "ten: 2–5 dòng, mỗi dòng 1–3 tiếng. phu: 1–2 dòng ngắn.",
        _ => "ten: 1–3 dòng, mỗi dòng ≤ 6 tiếng. phu: 1–2 dòng.",
    };
    let loai: Vec<String> = LOAI.iter().map(|l| format!("- {} ({}): {}", l.0, l.1, l.3)).collect();
    let bo: Vec<String> = MAU.iter().map(|m| format!("{} = {}", m.0, m.1)).collect();
    format!("Khổ: {}. Hôm nay: {hom_nay}.{}\n\nTách yêu cầu bên dưới thành JSON:\n{{\"loai\":\"\",\"don\":\"\",\"mo\":\"\",\"ten\":\"\",\"phu\":\"\",\"mau\":\"\",\"them\":\"\"}}\n\n\
- loai: một mã trong danh sách.\n- don: tên đơn vị tổ chức. mo: dòng mở. ten: dòng lớn nhất. phu: dòng phụ. {dong} Xuống dòng bằng \\n ở chỗ ngắt nghĩa. Viết hoa như câu thường, app tự in hoa.\n\
- mau: chỉ khi người dùng nói tới màu, chọn mã gần nhất ({}); không nói thì để \"\".\n\
- them: chỉ khi người dùng đòi thứ mà 4 dòng chữ và màu không làm được (thêm hình, logo, danh sách khách mời, đổi bố cục…): chép lại đúng yêu cầu đó. Không có thì \"\".\n\
- Không bịa tên, ngày, địa chỉ, số lần, số năm. Dòng không cần thì để \"\". Thông tin bắt buộc phải có mà người dùng chưa nói thì ghi \"[cần điền: …]\".\n\
- Sửa lỗi chính tả rõ ràng. Khẩu hiệu người dùng đưa thì giữ nguyên văn.\n\nLoại sự kiện và cách viết:\n{}\n\nYêu cầu của người dùng:\n<yeu-cau>\n{}\n</yeu-cau>",
        f.describe(), mau.map(|(t, l)| format!(" Mẫu đã chọn: {t} ({}).", loai_ten(l))).unwrap_or_default(), bo.join("; "), loai.join("\n"), text.trim())
}

/// Đọc câu trả lời của AI (chấp nhận JSON bọc trong ``` hoặc có chữ thừa hai đầu).
pub fn parse_fill(out: &str, text: &str) -> Result<Noi, String> {
    let bad = || "AI trả lời không đúng dạng, bấm Tạo lại lần nữa.".to_string();
    let (a, b) = (out.find('{').ok_or_else(bad)?, out.rfind('}').ok_or_else(bad)?);
    let v: Value = serde_json::from_str(out.get(a..=b).ok_or_else(bad)?).map_err(|_| bad())?;
    let g = |k: &str, max: usize| v.get(k).and_then(Value::as_str).unwrap_or("").trim().replace("\\n", "\n").chars().take(max).collect::<String>();
    let mut n = Noi { loai: g("loai", 40), don: g("don", 160), mo: g("mo", 160), ten: g("ten", 300), phu: g("phu", 300), mau: g("mau", 20), them: g("them", 1500) };
    if n.ten.is_empty() { return Err("Chưa rõ tên sự kiện. Viết thêm sự kiện gì, của ai, rồi bấm Tạo lại.".into()) }
    if !LOAI.iter().any(|l| l.0 == n.loai) { n.loai = doan(text).unwrap_or("chao-mung").into() }
    Ok(n)
}

// ───── kho riêng ─────

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Muc {
    pub id: String,
    pub ten: String,
    /// mã khổ (deck::format)
    pub format: String,
    pub loai: String,
    /// số lần xuất hoặc lưu
    pub dung: u32,
    pub dung_ms: i64,
    pub updated_ms: i64,
}

/// Lượt dùng của một mẫu chung.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Luot { pub dung: u32, pub ms: i64 }

/// Ghi trong bộ slide (`maket.json`): bộ này tạo từ mẫu nào.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Goc {
    pub mau: String,
    pub loai: String,
    pub ten: String,
    /// mục trong kho riêng đã lưu từ bộ này
    pub luu: String,
    /// đã tính một lượt dùng
    pub dem: bool,
}

impl Goc {
    pub fn doc(root: &Path) -> Goc { std::fs::read(root.join("maket.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
    pub fn ghi(&self, root: &Path) -> std::io::Result<()> { ghi(&root.join("maket.json"), &serde_json::to_vec_pretty(self).unwrap_or_default()) }
}

fn ghi(p: &Path, b: &[u8]) -> std::io::Result<()> {
    if let Some(d) = p.parent() { std::fs::create_dir_all(d)? }
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, b)?;
    std::fs::rename(tmp, p)
}

fn now() -> i64 { chrono::Utc::now().timestamp_millis() }
fn id_ok(s: &str) -> bool { !s.is_empty() && s.len() <= 40 && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') }

/// Một ứng viên khi chọn mẫu.
#[derive(Debug, Clone)]
pub enum UngVien { Rieng(Muc), Chung(&'static MauChung, Luot) }

impl UngVien {
    pub fn id(&self) -> &str { match self { UngVien::Rieng(m) => &m.id, UngVien::Chung(m, _) => m.id } }
    pub fn ten(&self) -> &str { match self { UngVien::Rieng(m) => &m.ten, UngVien::Chung(m, _) => m.ten } }
    pub fn loai(&self) -> &str { match self { UngVien::Rieng(m) => &m.loai, UngVien::Chung(m, _) => m.loai[0] } }
    pub fn rieng(&self) -> bool { matches!(self, UngVien::Rieng(_)) }
    pub fn dung(&self) -> u32 { match self { UngVien::Rieng(m) => m.dung, UngVien::Chung(_, l) => l.dung } }

    /// Điểm chọn: đúng loại sự kiện là chính, rồi tới hay dùng (lượt cũ giảm nửa sau 180 ngày), rồi mẫu riêng.
    fn diem(&self, loai: Option<&str>, now: i64) -> f64 {
        let (n, ms) = match self { UngVien::Rieng(m) => (m.dung, m.dung_ms), UngVien::Chung(_, l) => (l.dung, l.ms) };
        let hop = match (loai, self) {
            (None, _) => 0.0,
            (Some(l), UngVien::Rieng(m)) => if m.loai == l { 100.0 } else { 0.0 },
            (Some(l), UngVien::Chung(m, _)) => m.loai.iter().position(|x| *x == l).map_or(0.0, |i| if i == 0 { 100.0 } else { 80.0 - i as f64 }),
        };
        let cu = (now - ms).max(0) as f64 / 86_400_000.0;
        let hay = (1.0 + n as f64).ln() * 12.0 * 0.5f64.powf(cu / 180.0);
        hop + hay + if self.rieng() { 10.0 } else { 0.0 }
    }
}

/// Kho maket của một người (một thư mục).
#[derive(Debug, Clone, Default)]
pub struct Kho { pub dir: PathBuf }

static DIR: RwLock<Option<PathBuf>> = RwLock::new(None);
/// App đặt kho đang dùng (đổi khi đăng nhập / đăng xuất) để công cụ `get_maket` của trợ lý đọc.
pub fn set_dir(d: &Path) { *DIR.write().unwrap() = Some(d.to_path_buf()) }
pub fn hien_tai() -> Kho { Kho { dir: DIR.read().unwrap().clone().unwrap_or_default() } }

impl Kho {
    pub fn new(dir: &Path) -> Kho { Kho { dir: dir.to_path_buf() } }
    pub fn muc_dir(&self, id: &str) -> PathBuf { self.dir.join(id) }
    pub fn anh(&self, id: &str) -> PathBuf { self.dir.join(id).join("anh.jpg") }

    pub fn list(&self) -> Vec<Muc> {
        if self.dir.as_os_str().is_empty() { return vec![] }
        let mut v: Vec<Muc> = std::fs::read_dir(&self.dir).into_iter().flatten().flatten()
            .filter_map(|e| self.get(e.file_name().to_str()?)).collect();
        v.sort_by(|a, b| b.updated_ms.cmp(&a.updated_ms).then(a.id.cmp(&b.id)));
        v
    }

    pub fn get(&self, id: &str) -> Option<Muc> {
        if !id_ok(id) { return None }
        let d = self.dir.join(id);
        let m: Muc = serde_json::from_slice(&std::fs::read(d.join("maket.json")).ok()?).ok()?;
        (m.id == id && d.join("trang.html").is_file()).then_some(m)
    }

    fn ghi_muc(&self, m: &Muc) -> std::io::Result<()> { ghi(&self.dir.join(&m.id).join("maket.json"), &serde_json::to_vec_pretty(m).unwrap_or_default()) }

    pub fn luot(&self) -> BTreeMap<String, Luot> {
        std::fs::read(self.dir.join("dung.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    /// Tính thêm một lượt dùng cho mẫu (riêng hoặc chung).
    pub fn dem(&self, id: &str) -> std::io::Result<()> {
        if let Some(mut m) = self.get(id) {
            m.dung += 1;
            m.dung_ms = now();
            m.updated_ms = m.dung_ms.max(m.updated_ms + 1);
            return self.ghi_muc(&m);
        }
        if !CHUNG.iter().any(|m| m.id == id) { return Ok(()) }
        let mut l = self.luot();
        let x = l.entry(id.into()).or_default();
        *x = Luot { dung: x.dung + 1, ms: now() };
        ghi(&self.dir.join("dung.json"), &serde_json::to_vec_pretty(&l).unwrap_or_default())
    }

    /// Mọi mẫu dùng được cho khổ `f`, hợp nhất đứng đầu.
    pub fn xep(&self, f: &Format, loai: Option<&str>) -> Vec<UngVien> { xep(&self.list(), &self.luot(), f, loai) }

    pub fn html(&self, id: &str, f: &Format) -> Option<String> {
        if self.get(id).is_some() { return std::fs::read_to_string(self.dir.join(id).join("trang.html")).ok() }
        CHUNG.iter().find(|m| m.id == id && dang(f) == Some(m.dang)).map(|m| chung_html(m, f))
    }

    /// Chép ảnh, phông riêng của mẫu vào bộ slide. Không đè file đã có.
    pub fn chep_assets(&self, id: &str, root: &Path) -> std::io::Result<()> {
        if self.get(id).is_none() { return Ok(()) }
        let src = self.dir.join(id).join("assets");
        for rel in files(&src) {
            let to = root.join("assets").join(&rel);
            // file của khuôn chuẩn thì thay bằng bản đã chỉnh của mẫu
            if to.exists() && !std::fs::read(&to).is_ok_and(|b| la_khuon(&rel, &b)) { continue }
            if let Some(p) = to.parent() { std::fs::create_dir_all(p)? }
            std::fs::copy(src.join(&rel), to)?;
        }
        Ok(())
    }

    /// Tạo bộ một trang từ mẫu + nội dung. Trả về thư mục bộ mới.
    pub fn tao(&self, parent: &Path, f: &Format, id: &str, n: &Noi) -> Result<PathBuf, String> {
        let html = self.html(id, f).ok_or("Mẫu này không còn trong kho.")?;
        let ten = n.ten_dong();
        let io = |e: std::io::Error| format!("Không tạo được: {e}");
        let name: String = ten.chars().take(60).collect();
        let root = crate::prompt::new_deck_dir_in(parent, &name, f).map_err(io)?;
        self.chep_assets(id, &root).map_err(io)?;
        std::fs::remove_dir_all(root.join("slides")).map_err(io)?;
        ghi(&root.join("slides/01-maket.html"), dien(&html, n).as_bytes()).map_err(io)?;
        let js = |s: &str| serde_json::to_string(s).unwrap_or_default();
        let cfg = format!("window.DECK = {{\n  size:   [{}, {}],\n  format: {},\n  title:  {},\n  org:    {}\n}};\n\nwindow.SLIDES = [\n  {{ file: \"01-maket.html\", title: {} }}\n];\n",
            f.w, f.h, js(f.id), js(&ten), js(&n.don.split_whitespace().collect::<Vec<_>>().join(" ")), js(&ten));
        std::fs::write(root.join("assets/config.js"), cfg).map_err(io)?;
        Goc { mau: id.into(), loai: n.loai.clone(), ten, ..Default::default() }.ghi(&root).map_err(io)?;
        Ok(root)
    }

    /// Lưu trang `rel` của bộ `root` vào kho riêng; lưu lại từ cùng một bộ thì cập nhật mục cũ.
    pub fn luu(&self, root: &Path, rel: &str, f: &Format, title: &str) -> Result<Muc, String> {
        let io = |e: std::io::Error| format!("Không lưu được vào kho: {e}");
        let html = std::fs::read_to_string(root.join(rel)).map_err(io)?;
        let mut g = Goc::doc(root);
        let old = self.get(&g.luu);
        let id = old.as_ref().map(|m| m.id.clone()).unwrap_or_else(|| {
            use rand::Rng;
            let mut r = rand::thread_rng();
            loop {
                let x: String = (0..10).map(|_| b"abcdefghijkmnpqrstuvwxyz23456789"[r.gen_range(0..32)] as char).collect();
                if !self.dir.join(&x).exists() { break x }
            }
        });
        // slide nằm ở gốc hoặc thư mục sâu hơn: đưa đường dẫn tài nguyên về dạng ../assets/
        let depth = Path::new(rel).components().count().saturating_sub(1);
        let html = match depth { 1 => html, 0 => html.replace("\"assets/", "\"../assets/").replace("(assets/", "(../assets/").replace("'assets/", "'../assets/"), n => html.replace(&format!("{}assets/", "../".repeat(n)), "../assets/") };
        let d = self.dir.join(&id);
        let _ = std::fs::remove_dir_all(d.join("assets"));
        let css: String = files(&root.join("assets")).iter().filter(|r| r.ends_with(".css")).filter_map(|r| std::fs::read_to_string(root.join("assets").join(r)).ok()).collect();
        for r in files(&root.join("assets")) {
            if matches!(r.as_str(), "config.js" | "deck.js" | "od.js") || r.starts_with("lib/") { continue }
            let p = root.join("assets").join(&r);
            let name = r.rsplit('/').next().unwrap_or(&r);
            let dung = r.ends_with(".css") || html.contains(name) || css.contains(name);
            if !dung || std::fs::metadata(&p).map_or(true, |m| m.len() > 20 << 20) { continue }
            let b = std::fs::read(&p).map_err(io)?;
            if la_khuon(&r, &b) { continue }
            ghi(&d.join("assets").join(&r), &b).map_err(io)?;
        }
        ghi(&d.join("trang.html"), html.as_bytes()).map_err(io)?;
        let t = now();
        let ten = if g.ten.is_empty() { title.to_string() } else { g.ten.clone() };
        let loai = if g.loai.is_empty() { doan(&format!("{title} {}", chu_ngoai(&html))).unwrap_or("chao-mung").to_string() } else { g.loai.clone() };
        let (dung, dung_ms) = old.as_ref().map_or((0, 0), |m| (m.dung, m.dung_ms));
        // một bộ chỉ tính một lượt dùng, dù lưu hay xuất nhiều lần
        let them = !g.dem || old.is_none();
        let m = Muc { id: id.clone(), ten, format: f.id.into(), loai: loai.clone(), dung: dung + them as u32, dung_ms: if them { t } else { dung_ms }, updated_ms: t.max(old.map_or(0, |m| m.updated_ms) + 1) };
        self.ghi_muc(&m).map_err(io)?;
        g.luu = id;
        g.loai = loai;
        g.dem = true;
        g.ghi(root).map_err(io)?;
        Ok(m)
    }

    /// Sau khi xuất file: bố cục còn nguyên như mẫu thì tính lượt dùng cho mẫu đó, đã sửa thì lưu thành mẫu riêng.
    /// Trả về mục vừa lưu (nếu có).
    pub fn da_xuat(&self, root: &Path, rel: &str, f: &Format, title: &str) -> Result<Option<Muc>, String> {
        let mut g = Goc::doc(root);
        let html = std::fs::read_to_string(root.join(rel)).map_err(|e| e.to_string())?;
        let goc = if self.get(&g.luu).is_some() { g.luu.clone() } else { g.mau.clone() };
        if self.html(&goc, f).is_some_and(|h| cung_bo_cuc(&h, &html)) {
            if !g.dem {
                self.dem(&goc).map_err(|e| e.to_string())?;
                g.dem = true;
                g.ghi(root).map_err(|e| e.to_string())?;
            }
            return Ok(None);
        }
        self.luu(root, rel, f, title).map(Some)
    }

    /// Bỏ khỏi kho: chuyển vào `.thung-rac` (không xoá hẳn), ghi dấu để máy khác đồng bộ cũng bỏ.
    pub fn xoa(&self, id: &str) -> std::io::Result<()> {
        if self.get(id).is_none() { return Ok(()) }
        let bin = self.dir.join(".thung-rac");
        std::fs::create_dir_all(&bin)?;
        std::fs::rename(self.dir.join(id), bin.join(format!("{id}-{}", now())))?;
        let mut x = self.da_xoa();
        x.insert(id.into(), now());
        ghi(&self.dir.join("da-xoa.json"), &serde_json::to_vec(&x).unwrap_or_default())
    }

    pub fn da_xoa(&self) -> BTreeMap<String, i64> {
        std::fs::read(self.dir.join("da-xoa.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    /// Lần đầu đăng nhập trên máy: chép kho của máy sang kho của tài khoản.
    pub fn nhap(&self, from: &Kho) -> std::io::Result<()> {
        if self.dir.exists() { return Ok(()) }
        std::fs::create_dir_all(&self.dir)?;
        for r in files(&from.dir) {
            if r.starts_with('.') || r == "da-xoa.json" { continue }
            let to = self.dir.join(&r);
            if let Some(p) = to.parent() { std::fs::create_dir_all(p)? }
            std::fs::copy(from.dir.join(&r), to)?;
        }
        Ok(())
    }

    // ── gói để đồng bộ ──

    pub fn goi(&self, id: &str) -> Result<Vec<u8>, String> {
        self.get(id).ok_or("Không có mẫu này.")?;
        let d = self.dir.join(id);
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for r in files(&d) {
            z.start_file(&r, zip::write::SimpleFileOptions::default()).map_err(|e| e.to_string())?;
            z.write_all(&std::fs::read(d.join(&r)).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        }
        Ok(z.finish().map_err(|e| e.to_string())?.into_inner())
    }

    pub fn mo_goi(&self, id: &str, b: &[u8]) -> Result<(), String> {
        if !id_ok(id) { return Err("Mã mẫu lạ.".into()) }
        let tmp = self.dir.join(format!(".tai-{id}"));
        let _ = std::fs::remove_dir_all(&tmp);
        let r = (|| {
            let mut z = zip::ZipArchive::new(std::io::Cursor::new(b)).map_err(|e| e.to_string())?;
            let mut total = 0u64;
            for i in 0..z.len().min(500) {
                let mut e = z.by_index(i).map_err(|e| e.to_string())?;
                let Some(rel) = e.enclosed_name() else { return Err("Gói mẫu chứa đường dẫn không an toàn.".to_string()) };
                if e.is_dir() { continue }
                let mut v = Vec::new();
                total += (&mut e).take(MAX_GOI + 1).read_to_end(&mut v).map_err(|e| e.to_string())? as u64;
                if total > MAX_GOI { return Err("Gói mẫu quá lớn.".into()) }
                let to = tmp.join(rel);
                std::fs::create_dir_all(to.parent().unwrap()).map_err(|e| e.to_string())?;
                std::fs::write(to, v).map_err(|e| e.to_string())?;
            }
            let m: Muc = std::fs::read(tmp.join("maket.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).ok_or("Gói mẫu thiếu maket.json.")?;
            if m.id != id || !tmp.join("trang.html").is_file() { return Err("Gói mẫu không đúng.".into()) }
            let d = self.dir.join(id);
            if d.exists() { std::fs::remove_dir_all(&d).map_err(|e| e.to_string())? }
            std::fs::rename(&tmp, &d).map_err(|e| e.to_string())
        })();
        let _ = std::fs::remove_dir_all(&tmp);
        r
    }
}

/// Đồng bộ kho với tài khoản trên máy chủ: mỗi mẫu lấy bản sửa sau cùng, mẫu đã bỏ thì bỏ ở mọi máy.
/// Trả về số mẫu ở máy này đã đổi.
pub async fn dong_bo(k: &Kho, c: &remote::cloud::Cloud) -> Result<usize, remote::cloud::CloudError> {
    let other = remote::cloud::CloudError::Other;
    let xa: BTreeMap<String, remote::cloud::MaketEntry> = c.maket_list().await?.into_iter().map(|e| (e.id.clone(), e)).collect();
    let (mut doi, bo) = (0, k.da_xoa());
    for m in k.list() {
        match xa.get(&m.id) {
            Some(e) if e.updated_ms == m.updated_ms && !e.deleted => {}
            Some(e) if e.deleted && e.updated_ms >= m.updated_ms => { k.xoa(&m.id).map_err(|e| other(e.to_string()))?; doi += 1 }
            Some(e) if e.updated_ms > m.updated_ms => { k.mo_goi(&m.id, &c.maket_get(&m.id).await?).map_err(other)?; doi += 1 }
            _ => c.maket_put(&m.id, m.updated_ms, k.goi(&m.id).map_err(other)?).await?,
        }
    }
    for e in xa.values().filter(|e| !e.deleted && id_ok(&e.id) && k.get(&e.id).is_none()) {
        match bo.get(&e.id) {
            Some(t) if *t >= e.updated_ms => c.maket_delete(&e.id, *t).await?,
            _ => { k.mo_goi(&e.id, &c.maket_get(&e.id).await?).map_err(other)?; doi += 1 }
        }
    }
    Ok(doi)
}

const MAX_GOI: u64 = 80 << 20;

/// Xếp mẫu cho khổ `f` theo loại sự kiện và lượt dùng.
pub fn xep(rieng: &[Muc], luot: &BTreeMap<String, Luot>, f: &Format, loai: Option<&str>) -> Vec<UngVien> {
    let mut v: Vec<UngVien> = rieng.iter().filter(|m| m.format == f.id).cloned().map(UngVien::Rieng)
        .chain(CHUNG.iter().filter(|m| dang(f) == Some(m.dang)).map(|m| UngVien::Chung(m, luot.get(m.id).copied().unwrap_or_default()))).collect();
    let t = now();
    // sắp xếp ổn định: bằng điểm thì giữ thứ tự sẵn có
    v.sort_by(|a, b| b.diem(loai, t).total_cmp(&a.diem(loai, t)));
    v
}

/// File trong `dir` (đường dẫn tương đối, dấu "/"), bỏ liên kết.
fn files(dir: &Path) -> Vec<String> {
    fn go(d: &Path, pre: &str, out: &mut Vec<String>) {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let Ok(t) = e.file_type() else { continue };
            let rel = format!("{pre}{}", e.file_name().to_string_lossy());
            if t.is_dir() { go(&e.path(), &format!("{rel}/"), out) } else if t.is_file() { out.push(rel) }
        }
    }
    let mut v = vec![];
    go(dir, "", &mut v);
    v.sort();
    v
}

/// File `assets/<rel>` y nguyên bản của khuôn chuẩn.
fn la_khuon(rel: &str, b: &[u8]) -> bool {
    crate::prompt::TEMPLATE.iter().any(|(p, x)| p.strip_prefix("assets/") == Some(rel) && *x == b)
}

/// Công cụ `get_maket`: không có id → danh sách xếp theo mức hợp; có id → HTML (chép kèm ảnh vào bộ đang mở).
pub fn tool(k: &Kho, f: &Format, root: &Path, q: &str, id: Option<&str>) -> Result<String, String> {
    if dang(f).is_none() { return Err("Bộ đang mở không phải phông, băng rôn hay phướn. Tạo bộ mới bằng create_deck với format phong-hoi-truong, bang-ron hoặc phuon-doc trước.".into()) }
    if let Some(id) = id.filter(|s| !s.is_empty()) {
        let h = k.html(id, f).ok_or_else(|| format!("Không có mẫu \"{id}\" cho khổ này."))?;
        k.chep_assets(id, root).map_err(|e| e.to_string())?;
        return Ok(h);
    }
    let loai = doan(q);
    let l: Vec<String> = k.xep(f, loai).iter().map(|u| format!("- {} [{}{}] {}{}", u.id(), if u.rieng() { "kho riêng · " } else { "" }, loai_ten(u.loai()), u.ten(), if u.dung() > 0 { format!(" (đã dùng {} lần)", u.dung()) } else { String::new() })).collect();
    Ok(format!("Mẫu maket cho khổ {}, hợp nhất ở trên. Lấy HTML bằng id, giữ bố cục và các ô data-o (don, mo, ten, phu), chỉ thay chữ; đổi màu bằng data-mau trên .stage ({}).\n{}",
        f.name, MAU.iter().map(|m| m.0).collect::<Vec<_>>().join(", "), l.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn phong() -> &'static Format { deck::format::find("phong-hoi-truong").unwrap() }
    fn noi() -> Noi { Noi { loai: "chao-mung".into(), don: "Trường A & B".into(), mo: "Nhiệt liệt chào mừng".into(), ten: "Đoàn công tác\nSở Y tế".into(), ..Default::default() } }

    #[test]
    fn doan_loai() {
        assert_eq!(doan("Chào mừng đoàn Sở GD về thăm trường"), Some("chao-mung"));
        assert_eq!(doan("phông TẤT NIÊN công ty"), Some("tet"));
        assert_eq!(doan("tiết kiệm điện"), None);
        assert_eq!(doan("chào mừng đại hội Đoàn xã"), Some("dai-hoi"));
        assert_eq!(doan("lễ kỷ niệm 20/11"), Some("truong-hoc"));
        for (id, ..) in LOAI { for f in ["phong-hoi-truong", "bang-ron", "phuon-doc"] {
            assert!(xep(&[], &Default::default(), deck::format::find(f).unwrap(), Some(id)).len() >= 4);
        } }
        // phông: mỗi loại có mẫu chính riêng
        for (id, ..) in LOAI { assert_eq!(xep(&[], &Default::default(), phong(), Some(id))[0].loai(), *id) }
    }

    #[test]
    fn mau_chung_dien_duoc() {
        for m in CHUNG {
            assert!(m.anh().starts_with(&[0xff, 0xd8]), "{}: thiếu ảnh, chạy example maket_anh", m.id);
            for f in deck::format::FORMATS.iter().filter(|f| dang(f) == Some(m.dang)) {
                let h = chung_html(m, f);
                assert!(!m.vd[2].is_empty());
                for x in ["{{", "[[", "@", "$T", "$L"] { assert!(!h.replace("@media", "").contains(x), "{} còn {x}", m.id) }
                for o in O { assert!(tim_o(&h, o).is_some(), "{} thiếu ô {o}", m.id) }
                let d = dien(&h, &Noi { mau: "la".into(), ..noi() });
                assert!(d.contains("Trường A &amp; B") && d.contains("Đoàn công tác<br>Sở Y tế") && d.contains("data-nofoot data-mau=\"la\""));
                assert!(!d.contains(m.vd[2].split('\n').next().unwrap()) || m.vd[2].starts_with("Đoàn công tác"), "{}", m.id);
                // ô trống ẩn đi nhưng điền lại được
                assert!(d[tim_o(&d, "phu").unwrap().0..].split('>').next().unwrap().ends_with(" hidden"));
                let l = dien(&d, &Noi { phu: "Hà Nội".into(), ..noi() });
                assert!(!l.contains(" hidden>") && l.contains(">Hà Nội<"));
                assert!(cung_bo_cuc(&h, &d) && cung_bo_cuc(&h, &l));
                assert!(!cung_bo_cuc(&h, &d.replace("class=\"box\"", "class=\"box\" style=\"left:0\"")));
            }
        }
    }

    #[test]
    fn o_long_nhau() {
        let h = r#"<div data-o="ten" class="x"><div>a<br></div><div>b</div></div><b data-o="phu">c<br>d</b>"#;
        let d = dien(h, &Noi { ten: "T".into(), phu: "P".into(), ..Default::default() });
        assert_eq!(d, r#"<div data-o="ten" class="x">T</div><b data-o="phu">P</b>"#);
        assert_eq!(chu_ngoai(&format!("{h}<p>Hotline 0900</p>")), "Hotline 0900");
    }

    #[test]
    fn doc_tra_loi() {
        let n = parse_fill("```json\n{\"loai\":\"xx\",\"ten\":\"Lễ A\\nB\",\"them\":\"\"}\n```", "khai trương quán").unwrap();
        assert_eq!((n.loai.as_str(), n.ten.as_str()), ("khai-truong", "Lễ A\nB"));
        assert!(parse_fill("không", "").is_err() && parse_fill("{\"ten\":\"\"}", "").is_err() && parse_fill("} {", "").is_err());
    }

    #[test]
    fn kho_rieng() {
        let t = tempfile::tempdir().unwrap();
        let k = Kho::new(&t.path().join("kho"));
        let f = phong();
        assert!(k.list().is_empty());
        // mới tinh: mẫu chung đúng loại
        assert_eq!(k.xep(f, Some("chao-mung"))[0].id(), "phong-chao-mung");
        let a = k.tao(t.path(), f, "phong-chao-mung", &noi()).unwrap();
        let d = deck::load(&a).unwrap();
        assert_eq!((d.slides.len(), d.size, d.title.as_str()), (1, (2500, 1500), "Đoàn công tác Sở Y tế"));
        let rel = d.slides[0].file.clone();
        // xuất khi chưa sửa bố cục: chỉ tính lượt cho mẫu chung, một lần cho mỗi bộ
        assert!(k.da_xuat(&a, &rel, f, "x").unwrap().is_none());
        assert!(k.da_xuat(&a, &rel, f, "x").unwrap().is_none());
        assert_eq!(k.luot()["phong-chao-mung"].dung, 1);
        assert!(k.list().is_empty());
        // sửa bố cục, thêm ảnh rồi xuất: thành mẫu riêng, đứng đầu cho loại đó
        std::fs::write(a.join("assets/logo.png"), b"png").unwrap();
        std::fs::write(a.join("assets/thua.png"), b"khong dung").unwrap();
        let p = a.join(&rel);
        let h = std::fs::read_to_string(&p).unwrap().replace("</section>", "<img src=\"../assets/logo.png\"><p>Hotline 0900</p></section>");
        std::fs::write(&p, h).unwrap();
        let m = k.da_xuat(&a, &rel, f, "x").unwrap().unwrap();
        assert_eq!((m.dung, m.loai.as_str(), m.ten.as_str()), (1, "chao-mung", "Đoàn công tác Sở Y tế"));
        assert!(k.muc_dir(&m.id).join("assets/logo.png").is_file() && !k.muc_dir(&m.id).join("assets/thua.png").exists());
        assert!(!k.muc_dir(&m.id).join("assets/deck.css").exists());
        assert_eq!(k.xep(f, Some("chao-mung"))[0].id(), m.id);
        assert_ne!(k.xep(f, Some("tet"))[0].id(), m.id);
        // khổ khác không thấy mẫu này
        assert!(k.xep(deck::format::find("bang-ron").unwrap(), None).iter().all(|u| u.id() != m.id));
        // lưu lại cùng bộ: cập nhật, không nhân bản, không tính thêm lượt
        let m2 = k.luu(&a, &rel, f, "x").unwrap();
        assert_eq!((m2.id.as_str(), m2.dung, k.list().len()), (m.id.as_str(), 1, 1));
        assert!(m2.updated_ms > m.updated_ms);
        // tạo từ mẫu riêng: có ảnh, còn chữ cũ ngoài ô
        let b = k.tao(t.path(), f, &m.id, &Noi { ten: "Đoàn khác".into(), ..noi() }).unwrap();
        assert!(b.join("assets/logo.png").is_file());
        assert_eq!(chu_ngoai(&k.html(&m.id, f).unwrap()), "Hotline 0900");
        assert!(k.da_xuat(&b, "slides/01-maket.html", f, "x").unwrap().is_none());
        assert_eq!(k.get(&m.id).unwrap().dung, 2);
        // gói đồng bộ sang kho khác
        let k2 = Kho::new(&t.path().join("kho2"));
        k2.mo_goi(&m.id, &k.goi(&m.id).unwrap()).unwrap();
        assert_eq!(k2.get(&m.id), k.get(&m.id));
        assert!(k2.mo_goi("../x", b"").is_err() && k2.mo_goi("abc", &k.goi(&m.id).unwrap()).is_err());
        // chép kho của máy sang tài khoản mới, chỉ lần đầu
        let k3 = Kho::new(&t.path().join("kho3"));
        k3.nhap(&k).unwrap();
        assert_eq!((k3.list().len(), k3.luot().len()), (1, 1));
        k.xoa(&m.id).unwrap();
        assert!(k.list().is_empty() && k.da_xoa().contains_key(&m.id));
        k3.nhap(&k).unwrap();
        assert_eq!(k3.list().len(), 1);
    }

    #[test]
    fn hay_dung_len_dau() {
        let t = tempfile::tempdir().unwrap();
        let k = Kho::new(t.path());
        for _ in 0..3 { k.dem("phong-ky-niem").unwrap() }
        assert_eq!(k.xep(phong(), None)[0].id(), "phong-ky-niem");
        // đúng loại sự kiện vẫn quan trọng hơn hay dùng
        assert_eq!(k.xep(phong(), Some("tet"))[0].id(), "phong-tet");
        k.dem("khong-co").unwrap();
        assert_eq!(k.luot().len(), 1);
    }
}
