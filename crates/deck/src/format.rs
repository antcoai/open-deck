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
    Web,
}

impl Group {
    pub fn name(self) -> &'static str {
        match self {
            Group::Present => "Trình chiếu",
            Group::Print => "In ấn",
            Group::Social => "Mạng xã hội",
            Group::Banner => "Banner, ảnh bìa",
            Group::Web => "Trang web",
        }
    }
    pub const ALL: [Group; 5] = [Group::Present, Group::Print, Group::Social, Group::Banner, Group::Web];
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
            Layout::Slides | Layout::Document | Layout::Post | Layout::Web => None,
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
    Format { id, name, group, w, h, layout, note, hint }
}

use Group::*;
use Layout as L;

/// Mọi khổ, khổ đầu tiên là mặc định.
pub const FORMATS: &[Format] = &[
    f("slide-16-9", "Bài trình chiếu", Present, 1920, 1080, L::Slides, "16:9", "Mỗi slide một thông điệp, có ghi chú người nói."),
    f("a4-doc", "Tài liệu A4", Print, 1240, 1754, L::Document, "A4 dọc 210×297mm", "Mỗi trang là một trang in: bìa, rồi các trang nội dung đọc từ trên xuống. Lề 110px, chữ thân 26–30px, tiêu đề 64–90px. Được dài chữ hơn slide (tối đa ~220 từ mỗi trang), chia mục rõ, có thể có bảng, số liệu, ảnh. Không có ghi chú người nói."),
    f("brochure-3", "Tờ gấp 3", Print, 1754, 1240, L::Trifold, "A4 ngang, gấp 3 cột", "Đúng 2 trang: trang 1 là mặt ngoài (cột trái: tờ gấp vào trong, cột giữa: mặt sau có liên hệ/bản đồ, cột phải: BÌA), trang 2 là mặt trong (3 cột nội dung). Mỗi cột rộng 585px, lề trong cột 60px; không đặt chữ đè lên đường gấp ở x=585 và x=1170."),
    f("poster-a3", "Poster", Print, 1754, 2480, L::Poster, "A3 dọc 297×420mm", "Một trang. Tiêu đề rất lớn (150–220px) ở phần trên, một hình/khối màu lớn, 3–5 ý ngắn, phần dưới cùng là thời gian, địa điểm, liên hệ. Lề 130px. Nhìn từ xa vẫn đọc được."),
    f("flyer-a5", "Tờ rơi A5", Print, 874, 1240, L::Poster, "A5 dọc 148×210mm", "Một hoặc hai trang (mặt trước, mặt sau). Lề 70px, tiêu đề 80–110px, chữ thân ≥ 22px, nhiều nhất 6 ý."),
    f("standee", "Standee", Print, 900, 2400, L::Poster, "60×160cm", "Một trang rất dọc: logo và tiêu đề ở 1/3 trên (ngang tầm mắt), hình lớn ở giữa, liên hệ ở dưới. Chữ thân ≥ 34px. Lề 80px."),
    f("certificate", "Giấy khen", Print, 1754, 1240, L::Certificate, "A4 ngang", "Một trang trang trọng: viền trang trí, quốc hiệu/tên đơn vị ở trên, chữ GIẤY KHEN lớn, tên người nhận nổi bật, lý do, ngày tháng và chỗ ký ở dưới."),
    f("name-card", "Danh thiếp", Print, 1050, 600, L::Card, "90×54mm", "Hai trang: mặt trước (tên, chức danh, liên hệ), mặt sau (logo, khẩu hiệu). Lề 60px, chữ ≥ 22px, rất ít chữ."),
    f("post-square", "Bài đăng vuông", Social, 1080, 1080, L::Post, "1:1", "Mỗi trang là một ảnh đăng mạng xã hội (nhiều trang = bài nhiều ảnh trượt ngang). Một thông điệp lớn 90–140px, tối đa 25 từ, có điểm nhấn màu, lời kêu gọi ở dưới. Lề 80px."),
    f("post-portrait", "Bài đăng dọc 4:5", Social, 1080, 1350, L::Post, "4:5", "Như bài đăng vuông nhưng cao hơn: tiêu đề phần trên, hình/số liệu ở giữa, lời kêu gọi ở dưới. Lề 80px."),
    f("story", "Story / Reels", Social, 1080, 1920, L::Post, "9:16", "Ảnh dọc toàn màn hình điện thoại. Chừa trống 220px trên và 300px dưới (thanh của app che). Chữ lớn 80–130px, tối đa 20 từ mỗi trang."),
    f("fb-cover", "Ảnh bìa Facebook", Banner, 1640, 624, L::Banner, "1640×624", "Một dải ngang. Nội dung chính nằm giữa trong vùng an toàn 1300×500; góc dưới trái bị ảnh đại diện che (trên máy tính), đừng đặt chữ ở đó."),
    f("yt-thumb", "Thumbnail YouTube", Banner, 1280, 720, L::Banner, "16:9", "Một ảnh: 2–5 chữ cực lớn (120–180px, đậm, có viền/bóng), một hình lớn, màu tương phản mạnh. Góc dưới phải bị thời lượng video che."),
    f("web-banner", "Banner web", Banner, 1920, 600, L::Banner, "1920×600", "Một dải ngang: tiêu đề + một dòng mô tả + nút kêu gọi ở nửa trái, hình/khối màu ở nửa phải. Lề 120px."),
    f("ad-wide", "Quảng cáo ngang", Banner, 1200, 628, L::Banner, "1.91:1", "Ảnh quảng cáo/chia sẻ liên kết: tiêu đề ngắn ≤ 8 từ, hình sản phẩm, nút kêu gọi. Chữ chiếm dưới 1/4 ảnh."),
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
    }
}
