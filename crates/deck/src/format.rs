//! Các khổ thiết kế (giống "Tạo thiết kế" của các app đồ hoạ): trình chiếu, in ấn, mạng xã hội, banner.
//! Khổ chỉ là kích thước khung (px) + gợi ý bố cục cho AI. Gói slide lưu kích thước ở
//! `deck.json` ("size": [w, h]) hoặc `assets/config.js` (`window.DECK.size = [w, h]`).

/// Nhóm khổ (hiện thành từng hàng ở màn hình bắt đầu).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Present,
    Print,
    Social,
    Banner,
    Outdoor,
    Web,
}

impl Group {
    pub fn name(self) -> &'static str {
        match self {
            Group::Present => "Trình chiếu",
            Group::Print => "In ấn",
            Group::Social => "Mạng xã hội",
            Group::Banner => "Banner, ảnh bìa",
            Group::Outdoor => "Băng rôn, khẩu hiệu",
            Group::Web => "Trang web",
        }
    }
    pub const ALL: [Group; 6] = [Group::Present, Group::Print, Group::Social, Group::Banner, Group::Outdoor, Group::Web];
}

/// Kiểu bố cục trang khởi đầu (khuôn dựng sẵn khi tạo bộ mới).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// bộ slide trình chiếu (khuôn 5 slide chuẩn)
    Slides,
    /// tài liệu nhiều trang: bìa + trang nội dung
    Document,
    /// tờ gấp 3: mặt ngoài + mặt trong, mỗi mặt 3 cột
    Trifold,
    /// một trang dọc: poster, tờ rơi, standee
    Poster,
    /// một ảnh đăng mạng xã hội (vuông, dọc, story)
    Post,
    /// dải ngang: ảnh bìa, banner, thumbnail
    Banner,
    /// danh thiếp: mặt trước + mặt sau
    Card,
    /// giấy khen, chứng nhận
    Certificate,
    /// băng rôn, phướn, phông hội trường: khẩu hiệu đọc từ xa
    Bangron,
    /// trang web cuộn dọc, co giãn theo màn hình: mỗi trang là một mục
    Web,
}

/// Khung xem thử trang web trên điện thoại (px).
pub const WEB_PHONE: (u32, u32) = (390, 844);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Format {
    pub id: &'static str,
    pub name: &'static str,
    pub group: Group,
    pub w: u32,
    pub h: u32,
    pub layout: Layout,
    /// ghi chú cỡ thật (mm, tỉ lệ) hiện dưới tên
    pub note: &'static str,
    /// gợi ý bố cục cho AI
    pub hint: &'static str,
    /// cỡ thật khi in (mm), None với khổ chỉ để xem trên màn hình
    pub mm: Option<(f64, f64)>,
}

impl Format {
    /// Khổ dùng để chiếu (có chuyển slide, ghi chú người nói).
    pub fn is_slides(&self) -> bool {
        self.layout == Layout::Slides
    }
    /// Số trang tối đa của ấn phẩm (banner, poster, giấy khen: 1; danh thiếp, tờ gấp, tờ rơi: 2);
    /// `None` = bao nhiêu cũng được (bài trình chiếu, tài liệu, bài đăng nhiều ảnh, trang web).
    pub fn max_pages(&self) -> Option<usize> {
        match self.layout {
            Layout::Banner | Layout::Certificate => Some(1),
            Layout::Poster if self.id == "flyer-a5" => Some(2),
            Layout::Poster => Some(1),
            Layout::Card | Layout::Trifold => Some(2),
            // băng rôn: bộ mới có sẵn vài phương án khẩu hiệu để chọn
            Layout::Slides | Layout::Document | Layout::Post | Layout::Web | Layout::Bangron => None,
        }
    }
    /// Trang web co giãn (mỗi trang là một mục, chiều cao theo nội dung).
    pub fn is_web(&self) -> bool {
        self.layout == Layout::Web
    }
    /// Đơn vị bố cục: 1% cạnh ngắn (px).
    pub fn unit(&self) -> f64 {
        self.w.min(self.h) as f64 / 100.0
    }
    /// "dọc" / "ngang" / "vuông".
    pub fn orientation(&self) -> &'static str {
        if self.w == self.h { "vuông" } else if self.h > self.w { "dọc" } else { "ngang" }
    }
    /// Dòng mô tả khổ cho AI.
    pub fn describe(&self) -> String {
        format!("{} ({}), khung {}×{}px, {}. {}", self.name, self.note, self.w, self.h, self.orientation(), self.hint)
    }
}

const fn f(id: &'static str, name: &'static str, group: Group, w: u32, h: u32, layout: Layout, note: &'static str, hint: &'static str) -> Format {
    Format { id, name, group, w, h, layout, note, hint, mm: None }
}

/// Khổ in khổ lớn (băng rôn, phướn, phông): kèm cỡ thật (mm).
const fn o(id: &'static str, name: &'static str, w: u32, h: u32, mm: (f64, f64), note: &'static str, hint: &'static str) -> Format {
    Format { id, name, group: Group::Outdoor, w, h, layout: Layout::Bangron, note, hint, mm: Some(mm) }
}

/// Khổ in: kèm cỡ thật (mm).
const fn p(id: &'static str, name: &'static str, w: u32, h: u32, layout: Layout, mm: (f64, f64), note: &'static str, hint: &'static str) -> Format {
    Format { id, name, group: Group::Print, w, h, layout, note, hint, mm: Some(mm) }
}

use Group::*;
use Layout as L;

/// Mọi khổ, khổ đầu tiên là mặc định.
pub const FORMATS: &[Format] = &[
    f("slide-16-9", "Bài trình chiếu", Present, 1920, 1080, L::Slides, "16:9", "Mỗi slide một thông điệp, có ghi chú người nói."),
    p("a4-doc", "Tài liệu A4", 1240, 1754, L::Document, (210.0, 297.0), "A4 dọc 210×297mm", "Mỗi trang là một trang in: bìa, rồi các trang nội dung đọc từ trên xuống. Lề 110px, chữ thân 26–30px, tiêu đề 64–90px. Được dài chữ hơn slide (tối đa ~220 từ mỗi trang), chia mục rõ, có thể có bảng, số liệu, ảnh. Không có ghi chú người nói."),
    p("brochure-3", "Tờ gấp 3", 1754, 1240, L::Trifold, (297.0, 210.0), "A4 ngang, gấp 3 cột", "Đúng 2 trang. Trang 1 mặt ngoài: tấm gấp vào x 0–573 (hẹp hơn 18px), mặt sau x 573–1163 (liên hệ, QR), BÌA x 1163–1754. Trang 2 mặt trong: x 0–591, 591–1181, 1181–1754. Không đặt chữ trong ±30px quanh nếp gấp; nền phủ sát mép."),
    p("poster-a3", "Poster", 1754, 2480, L::Poster, (297.0, 420.0), "A3 dọc 297×420mm", "Một trang. Tiêu đề rất lớn (150–220px) ở phần trên, một hình/khối màu lớn, 3–5 ý ngắn, phần dưới cùng là thời gian, địa điểm, liên hệ. Lề 130px. Nhìn từ xa vẫn đọc được."),
    p("flyer-a5", "Tờ rơi A5", 874, 1240, L::Poster, (148.0, 210.0), "A5 dọc 148×210mm", "Một hoặc hai trang (mặt trước, mặt sau). Lề 70px, tiêu đề 80–110px, chữ thân ≥ 22px, nhiều nhất 6 ý."),
    p("standee", "Standee", 900, 2400, L::Poster, (600.0, 1600.0), "60×160cm", "Một trang rất dọc: logo và tiêu đề ở y 0–600 (ngang mắt), thông tin và QR ở y 600–1500, hình ở y 1500–2175; 225px dưới cùng chui vào hộp chân đế, chỉ để nền. Chữ thân ≥ 36px, lề hai bên 45px."),
    p("certificate", "Giấy khen", 1754, 1240, L::Certificate, (297.0, 210.0), "A4 ngang", "Một trang trang trọng: viền trang trí, quốc hiệu/tên đơn vị ở trên, chữ GIẤY KHEN lớn, tên người nhận nổi bật, lý do, ngày tháng và chỗ ký ở dưới."),
    p("name-card", "Danh thiếp", 1050, 630, L::Card, (90.0, 54.0), "90×54mm", "Hai trang: mặt trước (tên, chức danh, liên hệ), mặt sau (logo, khẩu hiệu). Lề 60px, chữ ≥ 22px, rất ít chữ."),
    f("post-square", "Bài đăng vuông", Social, 1080, 1080, L::Post, "1:1", "Mỗi trang là một ảnh đăng mạng xã hội (nhiều trang = carousel). Một thông điệp lớn 90–140px, tối đa 25 từ, lời kêu gọi ở dưới. Chữ chính trong x 135–945 (lưới hồ sơ Instagram cắt 3:4)."),
    f("post-portrait", "Bài đăng dọc 4:5", Social, 1080, 1350, L::Post, "4:5", "Như bài đăng vuông nhưng cao hơn: tiêu đề phần trên, hình/số liệu ở giữa, lời kêu gọi ở dưới. Lề 80px."),
    f("story", "Story / Reels", Social, 1080, 1920, L::Post, "9:16", "Ảnh dọc toàn màn hình điện thoại. Vùng an toàn: chữ và nút trong x 120–960, y 290–1230 (thanh của app che 14% trên, 35% dưới). Chữ 80–130px, tối đa 20 từ mỗi trang."),
    f("fb-cover", "Ảnh bìa Facebook", Banner, 1640, 624, L::Banner, "1640×624", "Một dải ngang. Chữ chính trong x 300–1340, y 70–480: điện thoại cắt hai bên, ảnh đại diện che góc dưới trái (x 0–560, y 480–624)."),
    f("yt-thumb", "Thumbnail YouTube", Banner, 1280, 720, L::Banner, "16:9", "Một ảnh: 2–4 chữ cực lớn (110–180px, đậm 800–900, có viền/bóng), mặt người biểu cảm, màu tương phản mạnh. Góc dưới phải (x 1060–1280, y 630–720) bị nhãn thời lượng che."),
    f("web-banner", "Banner web", Banner, 1920, 600, L::Banner, "1920×600", "Một dải ngang: tiêu đề + một dòng mô tả + nút ở nửa trái, hình ở nửa phải. Chữ và nút trong x 360–1560, y 60–540 (màn hẹp cắt hai bên)."),
    f("ad-wide", "Quảng cáo ngang", Banner, 1200, 628, L::Banner, "1.91:1", "Ảnh quảng cáo/chia sẻ liên kết: tiêu đề ≤ 8 từ, chủ thể ở giữa (có nơi cắt vuông còn x 286–914), chữ chiếm dưới 1/4 ảnh."),
    o("bang-ron", "Băng rôn ngang", 3000, 600, (5000.0, 1000.0), "1×5 m", "Một dải treo ngang (6 px = 1 cm). Một câu khẩu hiệu IN HOA, 1–2 dòng, mỗi dòng ≤ 8 tiếng, chữ nén đậm (Roboto Condensed) cỡ lớn nhất vừa khung (data-fit), chữ hoa cao ≥ 90px (15 cm, đọc được ở 20 m). Chừa 30px (5 cm) quanh mép để may viền, đóng khoen; chữ trong x 90–2910, y 60–540."),
    o("bang-ron-tay", "Băng rôn cổ vũ", 2500, 600, (2500.0, 600.0), "0,6×2,5 m", "Băng rôn cầm tay (cổ vũ, đón đoàn, lễ cưới, tốt nghiệp): 2–6 tiếng thật to, chữ cao 260–360px. Hai đầu bị tay cầm che, chữ trong x 175–2325, y 60–540."),
    o("phuon-doc", "Phướn dọc", 720, 1800, (800.0, 2000.0), "0,8×2 m", "Phướn treo cột đèn/cổng (9 px = 1 cm): hai đầu may túi luồn cây, để trống 126px trên và dưới. Biểu tượng (cờ, sao, hoa sen, logo) ở phần trên, khẩu hiệu ngắn chữ to xếp dọc từng cụm 1–3 tiếng, rộng tối đa x 45–675."),
    o("phong-hoi-truong", "Phông hội trường", 2500, 1500, (5000.0, 3000.0), "5×3 m", "Phông (backdrop) sân khấu, hội nghị, đại hội (5 px = 1 cm): tên đơn vị → tên hội nghị (lớn nhất, IN HOA) → nhiệm kỳ/chủ đề → địa danh, ngày. Chữ trong y 90–1000: 1/3 dưới bị bục, bàn chủ tọa và người đứng che."),
    f("web-page", "Trang web", Web, 1440, 900, L::Web, "Co giãn, xem tốt trên điện thoại", "Một trang web cuộn dọc gửi qua link; mỗi trang của bộ là MỘT MỤC xếp từ trên xuống (đầu trang có menu, giới thiệu, tính năng, số liệu, liên hệ…). 1440×900 chỉ là khung xem thử trên máy tính, KHÔNG phải kích thước cố định: viết co giãn, ưu tiên điện thoại (khung 390px). Mỗi mục là <body class=\"web\" data-id=\"ma-muc\"> nạp ../assets/web.css; không dùng .stage, #fit, position:absolute để bố cục, không đặt chiều cao px cố định; chiều cao theo nội dung. Dùng lớp có sẵn: .wrap (khung giữa), .cols-2/.cols-3 (tự dồn 1 cột dưới 720px), .btn, .card, .nav. Chữ dùng clamp(), chữ thân ≥ 16px trên điện thoại. Menu trỏ tới mục bằng href=\"#ma-muc\"; giữ nguyên data-id của mục khi sửa. Nút kêu gọi là liên kết (tel:, mailto:, Zalo, link ngoài)."),
];

/// Khổ theo mã.
pub fn find(id: &str) -> Option<&'static Format> {
    FORMATS.iter().find(|f| f.id == id)
}

/// Khổ mặc định (trình chiếu 16:9).
pub fn default() -> &'static Format {
    &FORMATS[0]
}

/// Khổ có đúng kích thước này (khổ trùng kích thước thì lấy cái đầu).
/// Trang web không đoán theo kích thước: phải ghi rõ mã khổ.
pub fn of_size(w: u32, h: u32) -> Option<&'static Format> {
    FORMATS.iter().find(|f| f.w == w && f.h == h && !f.is_web())
}

/// Khổ theo mã, rồi theo kích thước.
pub fn resolve(id: Option<&str>, size: (u32, u32)) -> Option<&'static Format> {
    id.and_then(find).filter(|f| (f.w, f.h) == size).or_else(|| of_size(size.0, size.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn khong_trung_ma_va_hop_le() {
        let mut ids: Vec<&str> = FORMATS.iter().map(|f| f.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), FORMATS.len());
        assert!(FORMATS.iter().all(|f| f.w >= 600 && f.h >= 600 && f.w <= 4000 && f.h <= 4000));
        assert_eq!(default().w, 1920);
        assert!(Group::ALL.iter().all(|g| FORMATS.iter().any(|f| f.group == *g)));
    }

    #[test]
    fn so_trang_toi_da() {
        let m = |id: &str| find(id).unwrap().max_pages();
        assert_eq!(m("fb-cover"), Some(1));
        assert_eq!(m("web-banner"), Some(1));
        assert_eq!(m("yt-thumb"), Some(1));
        assert_eq!(m("poster-a3"), Some(1));
        assert_eq!(m("certificate"), Some(1));
        assert_eq!(m("flyer-a5"), Some(2));
        assert_eq!(m("name-card"), Some(2));
        assert_eq!(m("brochure-3"), Some(2));
        assert_eq!(m("slide-16-9"), None);
        assert_eq!(m("a4-doc"), None);
        assert_eq!(m("post-square"), None);
        assert_eq!(m("web-page"), None);
    }

    #[test]
    fn trang_web() {
        let w = find("web-page").unwrap();
        assert_eq!((w.w, w.h), (1440, 900));
        assert!(w.is_web() && !w.is_slides());
        assert_eq!(w.group, Group::Web);
        assert!(Group::ALL.contains(&Group::Web));
        assert!(!default().is_web());
        assert_eq!(WEB_PHONE, (390, 844));
        // bộ 1440×900 không ghi khổ không bị coi là trang web
        assert!(resolve(None, (1440, 900)).is_none());
        assert_eq!(resolve(Some("web-page"), (1440, 900)).unwrap().id, "web-page");
    }

    #[test]
    fn tim_theo_kich_thuoc() {
        assert_eq!(of_size(1080, 1920).unwrap().id, "story");
        assert_eq!(resolve(Some("certificate"), (1754, 1240)).unwrap().id, "certificate");
        assert_eq!(resolve(Some("certificate"), (1080, 1080)).unwrap().id, "post-square");
        assert!(of_size(1000, 999).is_none());
        assert_eq!(find("story").unwrap().orientation(), "dọc");
        assert_eq!(find("post-square").unwrap().unit(), 10.8);
        // khổ in có cỡ mm, tỉ lệ khớp khung px (lệch < 1%)
        for f in FORMATS.iter().filter(|f| matches!(f.group, Group::Print | Group::Outdoor)) {
            let (a, b) = f.mm.unwrap();
            assert!(((a / b) / (f.w as f64 / f.h as f64) - 1.0).abs() < 0.01, "{}", f.id);
        }
        assert!(find("story").unwrap().mm.is_none());
    }
}
