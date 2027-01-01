//! Hệ thống Hướng dẫn Ngữ cảnh 2 lớp lịch sự:
//! - **Trang chủ lần đầu (`Welcome`):** thẻ chào đón gọn gàng, bấm *Khám phá nhanh* hoặc *Để sau*.
//! - **Màn hình con (`invite_card_compact` / `invite_banner_wide`):** thẻ mời nhỏ không che nội dung.
//! - **Tour chi tiết (`Tour`):** Spotlight khớp toạ độ động (vùng Iced) + sơ đồ mini trực quan
//!   (vùng WebView2 / Trình chiếu) + badge phím tắt + ngăn mở rộng **Tìm hiểu sâu** + nút **Thử ngay**.
//! - **Trung tâm Hướng dẫn (`Hub` — nút `?`):** ưu tiên màn hiện tại, 6 chủ đề, phím tắt, đặt lại.
//!
//! Tuân thủ nghiêm 8 Theme `pal()` động (`p.on_acc` trên nền `p.acc`, `p.scrim`, `p.acc_soft`).

use super::icons as ic;
use super::style::*;
use crate::app::{App, Guide as G, Msg, Page};
use crate::layout::{self, HEADER, R};
use iced::widget::text::Wrapping;
use iced::widget::{button, checkbox, column, container, mouse_area, rich_text, row, span, text, Column, Row, Space};
use iced::{Alignment, Border, Color, Element, Length, Padding};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuideContext {
    Home,
    Deck,
    Edit,
    Vault,
    Cloud,
    Videos,
}

impl GuideContext {
    pub const ALL: [GuideContext; 6] = [
        GuideContext::Home,
        GuideContext::Deck,
        GuideContext::Edit,
        GuideContext::Vault,
        GuideContext::Cloud,
        GuideContext::Videos,
    ];

    pub fn key(self) -> &'static str {
        match self {
            GuideContext::Home => "home",
            GuideContext::Deck => "deck",
            GuideContext::Edit => "edit",
            GuideContext::Vault => "vault",
            GuideContext::Cloud => "cloud",
            GuideContext::Videos => "videos",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            GuideContext::Home => "Trang chủ & Tạo nhanh",
            GuideContext::Deck => "Xem trước & Trình chiếu",
            GuideContext::Edit => "Trình sửa slide & AI",
            GuideContext::Vault => "Kho tài sản & Brand Kit",
            GuideContext::Cloud => "Đám mây & Cộng tác",
            GuideContext::Videos => "Videos & Xuất đa định dạng",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            GuideContext::Home => "Trang chủ",
            GuideContext::Deck => "Trình chiếu",
            GuideContext::Edit => "Trình sửa",
            GuideContext::Vault => "Kho & Kit",
            GuideContext::Cloud => "Đám mây",
            GuideContext::Videos => "Videos",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            GuideContext::Home => "Tạo bằng AI, mở HTML/ZIP/PPTX, 5 mẫu chuẩn & 8 Theme",
            GuideContext::Deck => "Trình chiếu 2 màn, QR đa ngôn ngữ & Co-pilot Q&A",
            GuideContext::Edit => "8 tay nắm cảm ứng, lệnh /, 18 chuyển trang & chính tả",
            GuideContext::Vault => "SVG/HTML/Ảnh offline 0 token & đóng gói .odkit",
            GuideContext::Cloud => "Workspace đám mây, chia sẻ link & ghim góp ý trực tiếp",
            GuideContext::Videos => "Giọng đọc TTS, phụ đề song ngữ & xuất hàng loạt",
        }
    }

    pub fn from_page(p: Page) -> Option<Self> {
        match p {
            Page::Start | Page::Slides => Some(GuideContext::Home),
            Page::Deck => Some(GuideContext::Deck),
            Page::Edit => Some(GuideContext::Edit),
            Page::Vault => Some(GuideContext::Vault),
            Page::Cloud => Some(GuideContext::Cloud),
            Page::Videos => Some(GuideContext::Videos),
            Page::Data => None,
        }
    }

    pub fn steps(self) -> &'static [GuideStep] {
        match self {
            GuideContext::Home => HOME_STEPS,
            GuideContext::Deck => DECK_STEPS,
            GuideContext::Edit => EDIT_STEPS,
            GuideContext::Vault => VAULT_STEPS,
            GuideContext::Cloud => CLOUD_STEPS,
            GuideContext::Videos => VIDEO_STEPS,
        }
    }

    pub fn step_count(self) -> usize {
        self.steps().len()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuideAction {
    OpenAiAccounts,
    OpenThemePicker,
    OpenSkills,
    OpenI18n,
    OpenVideo,
    OpenCollab,
    OpenVaultPage,
    OpenSettings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GuideMode {
    #[default]
    Closed,
    Welcome,
    Hub,
    Tour {
        ctx: GuideContext,
        step: usize,
        deep: bool,
    },
}

impl GuideMode {
    pub fn is_open(self) -> bool {
        !matches!(self, GuideMode::Closed)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisualKind {
    Workflow,
    PresenterCopilot,
    MultilangExport,
    StageCanvas,
    VaultBrandKit,
    VaultSuggest,
    CloudCoSpace,
    ShareLink,
    VideoTtsSub,
    ExportFormats,
}

pub struct GuideStep {
    pub at: Option<&'static str>,
    pub visual: Option<VisualKind>,
    pub title: &'static str,
    pub summary: &'static str,
    pub shortcuts: &'static [(&'static str, &'static str)],
    pub deep_tips: &'static [&'static str],
    pub cta: Option<(&'static str, GuideAction)>,
}

const HOME_STEPS: &[GuideStep] = &[
    GuideStep {
        at: Some("home_ai"),
        visual: None,
        title: "Tạo bài bằng AI hoặc Clone phong cách",
        summary: "Mô tả chủ đề, số slide và tông màu ngay ở ô trung tâm. Bạn có thể **Đính kèm** PDF/Word/PPTX/Excel/Ảnh, gõ **/** để chọn kỹ năng, chọn **16 khổ thiết kế**. Muốn clone ảnh hay trang web thì bấm **Tạo mới**.",
        shortcuts: &[("/", "Gọi kỹ năng"), ("Ctrl O", "Mở thư mục")],
        deep_tips: &[
            "Gợi ý prompt rõ ràng: “10 slide giới thiệu sản phẩm cho ban giám đốc, tông xanh đậm, giọng trang trọng, có bảng KPI”.",
            "Gõ dấu **/** trong ô nhập để chèn nhanh một trong **24 kỹ năng chuyên biệt** (lập dàn ý, báo cáo, giáo án, chính tả…).",
            "Mở **Tài khoản AI** để cấu hình **Smart Router** (model mạnh cho thiết kế, model nhanh/rẻ cho dịch và soát lỗi) hoặc bật **Chế độ máy yếu** bỏ qua Ollama.",
        ],
        cta: Some(("Mở Tài khoản AI", GuideAction::OpenAiAccounts)),
    },
    GuideStep {
        at: Some("home_dock"),
        visual: None,
        title: "Mở ngay file có sẵn (0 token)",
        summary: "Bấm **Mở file** hoặc kéo thả **file .html, .zip, .pptx hoặc thư mục** vào cửa sổ — app tự chuẩn hoá bố cục và mở xem ngay, không tốn token AI.",
        shortcuts: &[("Ctrl O", "Mở thư mục")],
        deep_tips: &[
            "Hỗ trợ cả **HTML tài liệu cuộn** (tách từng thẻ figure, gỡ thanh điều hướng riêng, lấy mục lục từ select, giữ font WOFF2 và tự co vừa khung 16:9).",
            "Link PDF/PPTX đính kèm cạnh file HTML nguồn được tự sao chép vào bộ nhớ đệm; nếu thiếu file sẽ tự khoá điều hướng để không gây trang 404.",
            "Chưa có nội dung? Bấm **Tạo mới** rồi chọn **Bộ slide trống** hoặc **Bộ 20 slide mẫu** để bắt đầu ngay mà không cần kết nối mạng.",
        ],
        cta: None,
    },
    GuideStep {
        at: Some("home_templates"),
        visual: None,
        title: "Tạo mới từ mẫu & Brand Kit",
        summary: "Bấm **Tạo mới** ở đầu thanh bên để **clone ảnh, trang web** hoặc mở các **mẫu dựng sẵn** cho họp, đào tạo hay gọi vốn (không tốn token). Đã cài **Brand Kit .odkit** thì chọn ở hàng “Màu” để đồng bộ ngay bảng màu thương hiệu.",
        shortcuts: &[],
        deep_tips: &[
            "Bộ mẫu dựng sẵn giữ sạch cấu trúc HTML/CSS chuẩn OpenDeck — rất dễ chỉnh sửa, dịch đa ngôn ngữ và xuất PowerPoint sửa được chữ.",
            "Đang mở một bộ slide, vào **Tệp → Kho & Brand Kit** để tự tạo gói màu **.odkit** bằng AI từ vài dòng mô tả hoặc hình ảnh tham khảo.",
        ],
        cta: Some(("Mở Kho & Brand Kit", GuideAction::OpenVaultPage)),
    },
    GuideStep {
        at: Some("app_menu"),
        visual: None,
        title: "Tài khoản, Màu giao diện & Cài đặt",
        summary: "Nút **tài khoản** (avatar hoặc **Đăng nhập**) ở góc phải trên cùng gom **Tài khoản**, **Màu giao diện**, **Cài đặt**, **Hướng dẫn** và **Đăng xuất**: đổi nhanh **8 Theme Sáng/Tối** đồng bộ cả vùng slide WebView2, mở **Cài đặt** (đổi vị trí rail Trái/Phải, cỡ chữ ghi chú) hoặc xem lại hướng dẫn.",
        shortcuts: &[("Esc", "Đóng hộp thoại")],
        deep_tips: &[
            "4 theme Sáng (**Paper, Ocean, Emerald, Nordic**) và 4 theme Tối (**Midnight, Graphite, Sunset, Obsidian**) đổi trực tiếp ngay cả bên trong trình sửa.",
            "Bạn có thể **kéo cạnh thanh rail** để mở rộng hiện nhãn chữ hoặc thu gọn tối đa diện tích làm việc trên màn hình 1280px.",
            "Trong mục **Cài đặt giao diện**, có thêm nút **Dọn tiến trình lỗi** để giải phóng RAM nếu từng có trình duyệt chụp ảnh nền bị treo.",
        ],
        cta: Some(("Thử đổi giao diện", GuideAction::OpenThemePicker)),
    },
    GuideStep {
        at: None,
        visual: Some(VisualKind::Workflow),
        title: "Sẵn sàng cho bài trình bày đầu tiên",
        summary: "Mọi bộ slide đều đi qua quy trình gọn nhẹ **Tạo / Mở → Sửa / Dịch → Trình chiếu / Video**. File gốc của bạn luôn được giữ an toàn khi nhập hoặc dịch.",
        shortcuts: &[("F5", "Trình chiếu"), ("Ctrl E", "Mở trình sửa")],
        deep_tips: &[
            "Khi kết nối ít nhất 1 tài khoản (**Claude, ChatGPT, Gemini, OpenAI tương thích hoặc Ollama cục bộ**), bạn mở khoá toàn bộ trợ lý AI, dịch nhanh **i18n** và Co-pilot Q&A.",
            "Nếu lần đầu sử dụng, bấm **Kết nối AI** bên dưới để kiểm tra nhanh tài khoản.",
        ],
        cta: Some(("Kết nối tài khoản AI", GuideAction::OpenAiAccounts)),
    },
];

const DECK_STEPS: &[GuideStep] = &[
    GuideStep {
        at: Some("deck_header"),
        visual: None,
        title: "Thanh công cụ nhanh trên bộ slide",
        summary: "Từ đây bạn mở **Chỉnh sửa**, chuyển **Ngôn ngữ (i18n)**, **Tạo video**, **Xuất file** (PDF/PPTX/HTML/PNG), **Chia sẻ** hoặc bấm **Trình chiếu (F5)**.",
        shortcuts: &[("Ctrl E", "Chỉnh sửa"), ("F5", "Trình chiếu"), ("Ctrl R", "Tải lại")],
        deep_tips: &[
            "Nếu là **bản nhập tạm** từ file HTML/ZIP ngoài, bấm **Lưu thư viện** ở cột trái để giữ lâu dài trong mục “Dự án”.",
            "Xuất **PDF in ấn** tự thêm lề xén 3 mm và dấu cắt cho ấn phẩm (poster, tờ gấp, danh thiếp).",
        ],
        cta: None,
    },
    GuideStep {
        at: None,
        visual: Some(VisualKind::PresenterCopilot),
        title: "Trình chiếu 2 màn hình & Co-pilot Q&A",
        summary: "Màn người trình bày hiện slide hiện tại, slide kế tiếp, đồng hồ và **lời đọc**. Nhấn **Q** để bật mã **QR khán giả** tự xem trên điện thoại — AI **Co-pilot** gợi ý trả lời câu hỏi hậu trường.",
        shortcuts: &[("F5", "Chiếu từ đầu"), ("B / W", "Màn đen / trắng"), ("Q", "Mã QR")],
        deep_tips: &[
            "Gõ **số trang + Enter** để nhảy thẳng tới slide bất kỳ; nhấn **Ctrl+Shift+S** để hoán đổi nhanh giữa 2 màn hình.",
            "Khán giả quét QR có thể tự chọn ngôn ngữ riêng (nếu bạn đã bật đa ngôn ngữ khán giả) mà không làm đổi màn chiếu chính.",
        ],
        cta: None,
    },
    GuideStep {
        at: Some("deck_side"),
        visual: None,
        title: "Duyệt nhanh & chọn nhiều slide",
        summary: "Click ảnh thu nhỏ để xem trước; dùng phím mũi tên **↑/↓** hoặc **PgUp/PgDn** lướt nhanh. Giữ **Ctrl/Shift** để chọn nhiều slide khi cần kiểm chính tả hoặc sửa hàng loạt.",
        shortcuts: &[("↑ / ↓", "Chuyển slide"), ("Ctrl/Shift", "Chọn nhiều")],
        deep_tips: &[
            "Ghi chú người nói nằm ở khay dưới cùng — bạn có thể kéo đường phân cách để nới rộng khay ghi chú hoặc cột ảnh thu nhỏ.",
            "Khi tham gia **Co-Space-Design**, huy hiệu góc dưới ảnh thu nhỏ báo ngay số ghim góp ý và người đang chỉnh sửa slide đó.",
        ],
        cta: None,
    },
    GuideStep {
        at: None,
        visual: Some(VisualKind::MultilangExport),
        title: "Đa ngôn ngữ an toàn (i18n) & Xuất bản",
        summary: "Bản dịch lưu tách riêng tại **i18n/<mã>.json** nên **file gốc luôn nguyên vẹn**. AI tự chia lô thông minh kèm nút **Dừng** và đồng hồ đếm giây khi dịch deck lớn.",
        shortcuts: &[],
        deep_tips: &[
            "Khi bản dịch dài hơn câu gốc, OpenDeck tự giữ đúng các dòng xuống hàng, co nhẹ chữ hoặc cuộn marquee từng dòng mượt (dừng 1.5s ở cuối phải rồi lặp lại).",
            "Bạn có thể bật song song nhiều gói ngôn ngữ để khán giả quét QR tự chuyển sang English, 日本語, 한국어…",
        ],
        cta: Some(("Mở Đa ngôn ngữ (i18n)", GuideAction::OpenI18n)),
    },
];

const EDIT_STEPS: &[GuideStep] = &[
    GuideStep {
        at: None,
        visual: Some(VisualKind::StageCanvas),
        title: "Chỉnh trực tiếp trên sân khấu với 8 tay nắm",
        summary: "Nhấp đúp để sửa chữ tại chỗ. Kéo thả khối hoặc **8 tay nắm** để đổi cỡ mượt (hỗ trợ cả cảm ứng), có **đường gióng tự hít** căn hàng sắc nét.",
        shortcuts: &[("Alt+Click", "Chọn xuyên lớp"), ("Ctrl Z", "Hoàn tác")],
        deep_tips: &[
            "Giữ **Alt + Click** khi có lớp nền hoặc khối phủ đè lên — OpenDeck chọn xuyên xuống đúng phần tử bạn muốn.",
            "Dùng **Ctrl + Shift + Z** để làm lại (redo). Mọi đường kéo co dãn cột Trái/Phải/Ghi chú đều được ghi nhớ tự động.",
        ],
        cta: None,
    },
    GuideStep {
        at: Some("edit_left"),
        visual: None,
        title: "Cột trái: Slide · Thành phần · Biểu mẫu",
        summary: "Chuyển qua lại 3 thẻ: quản lý **Slide**, bấm/nhấp đúp chèn **Thành phần** vào đúng vị trí **(x, y)**, hoặc tạo **Biểu mẫu / Đố vui** tương tác thu phản hồi khán giả.",
        shortcuts: &[],
        deep_tips: &[
            "Cuối cột Slide có hai nút tắt: **Slide mẫu dựng sẵn** và **Kho tài nguyên offline** để chèn bố cục đẹp 0 token.",
            "Mọi dữ liệu khảo sát, đố vui và danh bạ thu được đều lưu gọn ở **Tệp → Dữ liệu tương tác**.",
        ],
        cta: None,
    },
    GuideStep {
        at: Some("edit_right"),
        visual: None,
        title: "Thuộc tính, 18 hiệu ứng & Trợ lý AI (/)",
        summary: "Tab **Thuộc tính** chỉnh **18 hiệu ứng chuyển trang GPU 60fps** (có nút “Áp dụng cho mọi slide”). Tab **Trợ lý AI** hỗ trợ gõ **/** chọn 24 kỹ năng hoặc **/chinh-ta** soát lỗi 3 tầng.",
        shortcuts: &[("/", "Chọn kỹ năng AI")],
        deep_tips: &[
            "Lệnh **/chinh-ta** chạy Tầng 0 offline (0 token) trước khi bạn chọn nhờ AI rà soát ngữ nghĩa, giữ nguyên HTML/CSS/SVG.",
            "Chế độ tự kiểm hình ảnh **view_slides** mặc định “once” để tiết kiệm token; model không hỗ trợ vision sẽ tự bỏ qua ảnh.",
        ],
        cta: Some(("Mở Thư viện Kỹ năng", GuideAction::OpenSkills)),
    },
    GuideStep {
        at: Some("edit_notes"),
        visual: None,
        title: "Lời đọc · Ghi chú & Lồng tiếng Video",
        summary: "Gõ lời đọc tự nhiên cho từng slide ở khung dưới. Nội dung này vừa hiển thị trên **màn người trình bày**, vừa tự làm **giọng đọc & phụ đề** khi xuất video MP4.",
        shortcuts: &[],
        deep_tips: &[
            "Chia câu ngắn gọn, có dấu phẩy/chấm rõ ràng để giọng đọc TTS ngắt nghỉ tự nhiên và phụ đề vừa 2 dòng.",
            "Trong hộp **Tạo video**, bạn có thể chọn xuất phụ đề **song ngữ** hoặc xuất hàng loạt nhiều ngôn ngữ cùng lúc.",
        ],
        cta: Some(("Mở Tạo video", GuideAction::OpenVideo)),
    },
];

const VAULT_STEPS: &[GuideStep] = &[
    GuideStep {
        at: None,
        visual: Some(VisualKind::VaultBrandKit),
        title: "Kho tài sản offline (0 token)",
        summary: "Lưu trữ tập trung **SVG minh hoạ, khối HTML sạch và ảnh offline** (≤ 5 MB) ngay trên máy. Chèn thẳng vào bất kỳ slide nào mà không tốn token AI.",
        shortcuts: &[],
        deep_tips: &[
            "Mọi tài sản khi nhập hoặc trích từ slide đều tự qua bộ lọc an toàn chống script độc hại và path traversal.",
            "Gắn thẻ phân loại rõ ràng để tìm kiếm tức thì trong RAM khi đang sửa bài.",
        ],
        cta: None,
    },
    GuideStep {
        at: None,
        visual: Some(VisualKind::VaultSuggest),
        title: "Quét gợi ý & Tạo Brand Kit .odkit bằng AI",
        summary: "Tab **Gợi ý** tự nhặt các khối SVG/HTML đẹp từ bộ slide hiện tại vào kho. Tab **Brand Kit** đóng gói màu sắc, font và logo thành file **.odkit** dùng chung cho cả nhóm.",
        shortcuts: &[],
        deep_tips: &[
            "Sau khi cài **.odkit**, bảng màu thương hiệu xuất hiện ngay ở hàng “Áp màu” trên Trang chủ để tạo bài mới đúng nhận diện.",
            "Bạn có thể xuất/nhập gói **.zip** để sao lưu hoặc chuyển kho tài sản sang máy tính khác.",
        ],
        cta: None,
    },
    GuideStep {
        at: Some("home_rail"),
        visual: None,
        title: "Điều hướng nhanh giữa Kho & Trình sửa",
        summary: "Dùng thanh điều hướng bên cạnh để quay về **Trang chủ**, **Dự án**, còn bảng hướng dẫn nằm ở nút **tài khoản** góc phải trên.",
        shortcuts: &[("Esc", "Đóng modal")],
        deep_tips: &[
            "Khi đang trong trình sửa slide, bấm biểu tượng **Kho** ở cuối cột Slide để mở kho tài sản dạng modal chèn nhanh.",
        ],
        cta: None,
    },
];

const CLOUD_STEPS: &[GuideStep] = &[
    GuideStep {
        at: None,
        visual: Some(VisualKind::CloudCoSpace),
        title: "Workspace đám mây & Phiên bản",
        summary: "Đưa bộ slide lên máy chủ **Đám mây** (hoặc server relay nội bộ tự host) để cả nhóm cùng truy cập, lưu **lịch sử phiên bản** và bình luận theo ngữ cảnh.",
        shortcuts: &[],
        deep_tips: &[
            "Repo đã kèm sẵn cấu hình triển khai **deploy/relay/** (Docker Compose, Caddyfile, Windows Service, systemd) nếu doanh nghiệp muốn tự chạy máy chủ nội bộ.",
            "Khi phát hiện xung đột phiên bản, OpenDeck cho phép đối chiếu rõ trước khi tải đè.",
        ],
        cta: None,
    },
    GuideStep {
        at: None,
        visual: Some(VisualKind::ShareLink),
        title: "Chia sẻ link & Co-Space-Design thời gian thực",
        summary: "Tạo link chia sẻ xem/tải nhanh cho đối tác. Trong phòng **Co-Space-Design**, cả nhóm có thể **ghim góp ý trực tiếp lên slide** và xin/nhả khoá slide tránh sửa đè.",
        shortcuts: &[],
        deep_tips: &[
            "Ghim góp ý gắn thẳng với vị trí trên từng slide — người sửa mở slide thấy ngay số lượng ghim chưa giải quyết.",
            "Khoá sửa có thể gửi yêu cầu xin mở khoá lịch sự nếu đồng nghiệp đang mở slide đó.",
        ],
        cta: Some(("Mở Cộng tác (Co-Space)", GuideAction::OpenCollab)),
    },
    GuideStep {
        at: Some("home_rail"),
        visual: None,
        title: "Quay lại làm việc cục bộ bất cứ lúc nào",
        summary: "OpenDeck luôn ưu tiên dữ liệu trên máy bạn — có thể làm việc hoàn toàn offline và chỉ đồng bộ khi bạn bấm tải lên.",
        shortcuts: &[],
        deep_tips: &[
            "Cấu hình địa chỉ máy chủ Relay và token nằm trong **Cài đặt** / hộp đăng nhập **Đám mây**.",
        ],
        cta: None,
    },
];

const VIDEO_STEPS: &[GuideStep] = &[
    GuideStep {
        at: None,
        visual: Some(VisualKind::VideoTtsSub),
        title: "Thư viện Video MP4/GIF & Phụ đề song ngữ",
        summary: "Mọi video xuất ra đều tập trung tại đây với ảnh bìa, thời lượng và dung lượng. Bấm **Chỉnh sửa** để đổi giọng đọc TTS, nhịp nghỉ hoặc bật **phụ đề đa/song ngữ**.",
        shortcuts: &[],
        deep_tips: &[
            "OpenDeck tự cache âm thanh TTS theo mã băm để khi sửa 1 slide và làm lại video không phải tạo lại các slide còn lại.",
            "Hỗ trợ xuất hàng loạt video theo từng ngôn ngữ đã dịch trong **i18n/**.",
        ],
        cta: None,
    },
    GuideStep {
        at: None,
        visual: Some(VisualKind::ExportFormats),
        title: "Mẹo cho video sắc nét & âm thanh chuẩn",
        summary: "Viết lời đọc ngắn gọn ở khay **Lời đọc · Ghi chú** trong Trình sửa. Hiệu ứng chuyển trang và hoạt ảnh marquee đều được dựng mượt bằng Chromium ẩn + **ffmpeg**.",
        shortcuts: &[],
        deep_tips: &[
            "Không cần cài thêm phần mềm quay màn hình — bản đóng gói OpenDeck đã đi kèm sẵn **ffmpeg** tĩnh cạnh file chạy.",
            "Đang tạo video mà muốn dừng? Bấm **Dừng** ngay trên thẻ video, các tiến trình chụp nền sẽ tự dọn sạch.",
        ],
        cta: None,
    },
    GuideStep {
        at: Some("home_rail"),
        visual: None,
        title: "Xem lại hoặc bật/tắt gợi ý mọi lúc",
        summary: "Bấm nút **tài khoản** ở góc phải trên rồi chọn **Hướng dẫn** để mở **Trung tâm Hướng dẫn**, tra phím tắt hoặc bật/tắt gợi ý lần đầu.",
        shortcuts: &[],
        deep_tips: &[
            "Bạn cũng có thể mở **Cài đặt** để tuỳ biến theme, độ rộng thanh điều hướng và dọn tiến trình chụp nền nếu cần.",
        ],
        cta: Some(("Mở Cài đặt", GuideAction::OpenSettings)),
    },
];

// ───────────── Toạ độ Spotlight động (không bao giờ lệch) ─────────────

fn rail_rect(a: &App) -> (f32, f32) {
    let rw = if a.rail_px() == 0.0 { 0.0 } else { a.rail_w.clamp(layout::RAIL_MIN, layout::RAIL_MAX) };
    let rx = if a.rail_right { a.size.width - rw } else { 0.0 };
    (rx, rw)
}

fn target(a: &App, ctx: GuideContext, at: &str) -> Option<R> {
    let (w, h) = (a.size.width, a.size.height);
    let (rx, rw) = rail_rect(a);
    match at {
        "home_rail" | "app_menu" if rw == 0.0 => None,
        "home_rail" => Some(R { x: rx + 2.0, y: HEADER + 4.0, w: (rw - 6.0).max(46.0), h: (h - HEADER - 8.0).max(160.0) }),
        "app_menu" => Some({ let bw = super::shell::account_w(a); R { x: w - 150.0 - bw, y: 4.0, w: bw + 4.0, h: HEADER - 8.0 } }),
        "home_templates" if ctx == GuideContext::Home => Some(R { x: rx + 6.0, y: HEADER + 6.0, w: (rw - 17.0).max(44.0), h: 44.0 }),
        "home_ai" | "home_dock" if ctx == GuideContext::Home => {
            let m = super::start::home_metrics(a);
            let mut y = HEADER + m.pad_v;
            if a.error.is_some() { y += 36.0 + m.gap; }
            y += m.hero_h + m.gap;
            let ed_h = if m.compact_v { 56.0 } else { 68.0 };
            let boxed_h = ed_h + 52.0 + if a.clone_mode.is_some() || !a.ai_files.is_empty() || !a.ai.picked_skills.is_empty() { 26.0 } else { 0.0 };
            let ai_h = boxed_h;
            if at == "home_ai" {
                return Some(R { x: m.left + (m.inner_w - m.ai_w) / 2.0, y, w: m.ai_w, h: ai_h });
            }
            // hàng tiêu đề "Gần đây": Xem tất cả, Mở file
            y += ai_h + m.gap * 2.0 + 6.0;
            let one_row = m.inner_w >= 620.0;
            let tools_w = 218.0_f32.min(m.inner_w);
            Some(R {
                x: if one_row { m.left + m.inner_w - 12.0 - tools_w } else { m.left },
                y: if one_row { y - 10.0 } else { y + 30.0 },
                w: tools_w,
                h: 42.0,
            })
        }
        "deck_header" => Some(R { x: 8.0, y: 2.0, w: (w - 16.0).max(200.0), h: HEADER - 4.0 }),
        "deck_side" if a.deck.is_some() => {
            let sw = layout::side_w(w, a.deck_left_ratio);
            let x = if a.rail_right { 0.0 } else { rw };
            Some(R { x, y: HEADER, w: (sw - 4.0).max(120.0), h: (h - HEADER).max(160.0) })
        }
        "edit_left" if a.deck.is_some() => {
            let lw = layout::edit_left_w(w, a.edit_left_ratio);
            Some(R { x: 0.0, y: HEADER, w: (lw - 4.0).max(120.0), h: (h - HEADER).max(160.0) })
        }
        "edit_right" if a.deck.is_some() => {
            let rpw = layout::edit_right_w(w, a.edit_right_ratio);
            Some(R { x: (w - rpw + 2.0).max(0.0), y: HEADER, w: (rpw - 4.0).max(160.0), h: (h - HEADER).max(160.0) })
        }
        "edit_notes" if a.deck.is_some() => {
            let lw = layout::edit_left_w(w, a.edit_left_ratio);
            let rpw = layout::edit_right_w(w, a.edit_right_ratio);
            let nh = layout::notes_h(h, a.notes_ratio);
            Some(R {
                x: lw,
                y: (h - nh - layout::EDIT_STATUS).max(HEADER),
                w: (w - lw - rpw).max(180.0),
                h: nh.max(60.0),
            })
        }
        _ => None,
    }
}

// ───────────── Thành phần UI dùng chung (100% pal() động) ─────────────

fn rich<'a>(d: &'a str, sz: f32) -> Element<'a, Msg> {
    let p = pal();
    let mut spans: Vec<iced::widget::text::Span<'a, ()>> = Vec::new();
    for (i, part) in d.split("**").enumerate() {
        let bold = i % 2 == 1;
        spans.push(span(part).font(if bold { SEMI } else { UI }).color(if bold { p.ink } else { p.muted }));
    }
    rich_text(spans).size(sz).line_height(1.48).into()
}

fn keycap<'a>(k: &'a str, lbl: &'a str) -> Element<'a, Msg> {
    let p = pal();
    row![
        container(text(k).size(11.0).font(SEMI).color(p.ink).wrapping(Wrapping::None))
            .padding([2, 6])
            .style(panel(p.surface2, 5.0, Some(p.line2))),
        text(lbl).size(11.5).color(p.muted).wrapping(Wrapping::None),
    ]
    .spacing(5)
    .align_y(Alignment::Center)
    .into()
}

fn gbtn<'a>(t: &'a str, pri: bool, m: Msg) -> Element<'a, Msg> {
    button(text(t).size(13.0).font(SEMI).wrapping(Wrapping::None))
        .padding([8, 14])
        .on_press(m)
        .style(move |_, s| {
            let p = pal();
            let hov = matches!(s, button::Status::Hovered | button::Status::Pressed);
            let (bg, fg, line) = if pri {
                (if hov { p.acc2 } else { p.acc }, p.on_acc, p.acc)
            } else {
                (tint(if hov { 0.11 } else { 0.06 }), p.ink, tint(0.0))
            };
            button::Style {
                background: Some(bg.into()),
                text_color: fg,
                border: Border { color: line, width: 1.0, radius: 9.0.into() },
                ..Default::default()
            }
        })
        .into()
}

fn soft_pill<'a>(t: &'a str, m: Msg) -> Element<'a, Msg> {
    button(text(t).size(12.0).font(SEMI).wrapping(Wrapping::None))
        .padding([5, 11])
        .on_press(m)
        .style(|_, s| {
            let p = pal();
            let hov = matches!(s, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(if hov { p.hov } else { p.acc_soft }.into()),
                text_color: p.acc,
                border: Border { color: p.acc, width: 1.0, radius: 999.0.into() },
                ..Default::default()
            }
        })
        .into()
}

fn mini_node<'a>(badge: &'a str, label: &'a str, accent: Color, soft: Color) -> Element<'a, Msg> {
    let p = pal();
    container(
        column![
            container(text(badge).size(10.5).font(BOLD).color(accent).wrapping(Wrapping::None))
                .padding([2, 6])
                .style(panel(soft, 5.0, None)),
            text(label).size(11.5).font(SEMI).color(p.ink),
        ]
        .spacing(4)
        .align_x(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([9, 8])
    .center_x(Length::Fill)
    .style(panel(p.surface2, 10.0, Some(p.line)))
    .into()
}

fn visual_card<'a>(kind: VisualKind) -> Element<'a, Msg> {
    let p = pal();
    let arrow = || text("→").size(14).font(BOLD).color(p.muted2);
    let inner: Element<Msg> = match kind {
        VisualKind::Workflow => row![
            mini_node("1", "Tạo / Mở", p.acc, p.acc_soft),
            arrow(),
            mini_node("2", "Sửa / Dịch", p.blue, p.blue_soft),
            arrow(),
            mini_node("3", "Chiếu / Video", p.ok, p.ok_bg),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into(),
        VisualKind::PresenterCopilot => row![
            mini_node("F5", "Màn chiếu chính", p.acc, p.acc_soft),
            mini_node("Q", "QR đa ngôn ngữ", p.blue, p.blue_soft),
            mini_node("AI", "Co-pilot Q&A", p.ok, p.ok_bg),
        ]
        .spacing(7)
        .into(),
        VisualKind::MultilangExport => row![
            mini_node("i18n", "Bản dịch riêng", p.blue, p.blue_soft),
            arrow(),
            mini_node("QR", "Khán giả tự chọn", p.acc, p.acc_soft),
            arrow(),
            mini_node("PDF", "Giữ nguyên gốc", p.ok, p.ok_bg),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into(),
        VisualKind::StageCanvas => {
            let dot_h = |c: Color| container(Space::new()).width(6).height(6).style(panel(c, 3.0, Some(p.surface)));
            let sel = container(
                column![
                    row![dot_h(p.blue), Space::new().width(Length::Fill), dot_h(p.blue), Space::new().width(Length::Fill), dot_h(p.blue)],
                    container(text("Nhấp đúp sửa chữ · Kéo 8 tay nắm").size(11.5).font(SEMI).color(p.ink)).center_x(Length::Fill).padding([5, 6]),
                    row![dot_h(p.blue), Space::new().width(Length::Fill), dot_h(p.blue), Space::new().width(Length::Fill), dot_h(p.blue)],
                ]
                .spacing(2),
            )
            .width(Length::Fill)
            .padding(5)
            .style(panel(p.blue_soft, 7.0, Some(p.blue)));
            column![
                sel,
                row![
                    text("• Tự hít đường gióng").size(11.0).color(p.muted),
                    Space::new().width(Length::Fill),
                    text("• Alt+Click chọn xuyên lớp").size(11.0).color(p.muted),
                ],
            ]
            .spacing(6)
            .into()
        }
        VisualKind::VaultBrandKit => row![
            mini_node("SVG", "Minh hoạ", p.acc, p.acc_soft),
            mini_node("HTML", "Khối bố cục", p.blue, p.blue_soft),
            mini_node(".odkit", "Brand Kit", p.ok, p.ok_bg),
        ]
        .spacing(7)
        .into(),
        VisualKind::VaultSuggest => row![
            mini_node("Quét", "Từ slide đẹp", p.blue, p.blue_soft),
            arrow(),
            mini_node("Lọc", "Chặn mã lạ", p.warn, p.warn_bg),
            arrow(),
            mini_node("Lưu", "0 token", p.ok, p.ok_bg),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into(),
        VisualKind::CloudCoSpace => row![
            mini_node("Cloud", "Phiên bản", p.blue, p.blue_soft),
            mini_node("Ghim", "Góp ý trực tiếp", p.warn, p.warn_bg),
            mini_node("Khoá", "Tránh sửa đè", p.ok, p.ok_bg),
        ]
        .spacing(7)
        .into(),
        VisualKind::ShareLink => row![
            mini_node("Link", "Xem / Tải nhanh", p.acc, p.acc_soft),
            arrow(),
            mini_node("Nhóm", "Bình luận slide", p.blue, p.blue_soft),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into(),
        VisualKind::VideoTtsSub => row![
            mini_node("Lời đọc", "Ghi chú slide", p.acc, p.acc_soft),
            arrow(),
            mini_node("TTS", "Cache thông minh", p.blue, p.blue_soft),
            arrow(),
            mini_node("MP4", "Phụ đề song ngữ", p.ok, p.ok_bg),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into(),
        VisualKind::ExportFormats => row![
            mini_node("PDF", "Xem & In xén", p.danger, p.danger_bg),
            mini_node("PPTX", "Sửa được chữ", p.acc, p.acc_soft),
            mini_node("HTML", "1 file độc lập", p.blue, p.blue_soft),
        ]
        .spacing(7)
        .into(),
    };
    container(inner)
        .width(Length::Fill)
        .padding([10, 10])
        .style(panel(p.stage, 11.0, Some(p.line)))
        .into()
}

// ───────────── Lớp 1: Thẻ mời lịch sự không che nội dung ─────────────

/// Thẻ mời gọn đặt trên đỉnh cột trái ở `Deck` và `Edit` (nằm trong vùng Iced, 0 đè WebView2).
pub fn invite_card_compact<'a>(a: &'a App, ctx: GuideContext) -> Option<Element<'a, Msg>> {
    if !a.prefs.guide_hints_enabled() || a.prefs.guide_seen(ctx.key()) {
        return None;
    }
    let p = pal();
    let card = column![
        row![
            icon(ic::MGUIDE, 14.0, p.acc),
            text("Mẹo nhanh").size(11.0).font(BOLD).color(p.acc).wrapping(Wrapping::None),
            Space::new().width(Length::Fill),
            button(text("×").size(13).color(p.muted2))
                .padding([0, 4])
                .style(flat)
                .on_press(Msg::Guide(G::DismissBanner(ctx))),
        ]
        .spacing(5)
        .align_y(Alignment::Center),
        text(format!("Lần đầu ở {}?", ctx.short_label())).size(11.5).font(SEMI).color(p.ink),
        text(format!("Xem nhanh {} bước ngắn.", ctx.step_count())).size(10.5).color(p.muted),
        row![
            button(text("Khám phá").size(11.0).font(SEMI).color(p.on_acc).wrapping(Wrapping::None))
                .padding([4, 9])
                .style(ink_pill)
                .on_press(Msg::Guide(G::Start(ctx))),
            button(text("Để sau").size(11.0).color(p.muted).wrapping(Wrapping::None))
                .padding([4, 7])
                .style(outline)
                .on_press(Msg::Guide(G::DismissBanner(ctx))),
        ]
        .spacing(5),
    ]
    .spacing(5);
    Some(
        container(card)
            .width(Length::Fill)
            .padding([8, 9])
            .style(panel(p.acc_soft, 9.0, Some(p.acc)))
            .into(),
    )
}

/// Dải mời lịch sự đặt trên đầu trang ở `Vault`, `Cloud`, `Videos`.
pub fn invite_banner_wide<'a>(a: &'a App, ctx: GuideContext) -> Option<Element<'a, Msg>> {
    if !a.prefs.guide_hints_enabled() || a.prefs.guide_seen(ctx.key()) {
        return None;
    }
    let p = pal();
    let bar = row![
        container(icon(ic::MGUIDE, 16.0, p.acc)).center(30).style(panel(p.surface, 8.0, Some(p.line))),
        column![
            text(format!("Chào mừng bạn tới {}", ctx.title())).size(13.0).font(SEMI).color(p.ink),
            text(format!("{} · Xem nhanh {} bước, có mục Tìm hiểu sâu khi bạn cần.", ctx.subtitle(), ctx.step_count())).size(11.5).color(p.muted),
        ]
        .spacing(1)
        .width(Length::Fill),
        button(text("Khám phá").size(12.0).font(SEMI).color(p.on_acc).wrapping(Wrapping::None))
            .padding([6, 12])
            .style(ink_pill)
            .on_press(Msg::Guide(G::Start(ctx))),
        button(text("Để sau").size(12.0).color(p.muted).wrapping(Wrapping::None))
            .padding([6, 10])
            .style(outline)
            .on_press(Msg::Guide(G::DismissBanner(ctx))),
        button(text("Tắt gợi ý").size(11.5).color(p.muted2).wrapping(Wrapping::None))
            .padding([4, 6])
            .style(flat)
            .on_press(Msg::Guide(G::DisableHints)),
    ]
    .spacing(10)
    .align_y(Alignment::Center);
    Some(
        container(bar)
            .width(Length::Fill)
            .padding([9, 13])
            .style(panel(p.acc_soft, 12.0, Some(p.line2)))
            .into(),
    )
}

// ───────────── Lớp 2: Overlay Welcome / Tour / Hub ─────────────

fn welcome_layer<'a>(a: &'a App) -> Element<'a, Msg> {
    let p = pal();
    let cw = (a.size.width - 36.0).min(520.0);
    let badge_row = row![
        container(text("AI · 24 kỹ năng").size(11.5).font(SEMI).color(p.acc).wrapping(Wrapping::None)).padding([4, 10]).style(panel(p.acc_soft, 999.0, None)),
        container(text("HTML · ZIP · PPTX").size(11.5).font(SEMI).color(p.blue).wrapping(Wrapping::None)).padding([4, 10]).style(panel(p.blue_soft, 999.0, None)),
        container(text("8 Theme · Đa ngôn ngữ").size(11.5).font(SEMI).color(p.ok).wrapping(Wrapping::None)).padding([4, 10]).style(panel(p.ok_bg, 999.0, None)),
    ]
    .spacing(7)
    .wrap();
    let card = container(
        column![
            row![
                container(icon(ic::MGUIDE, 20.0, p.acc)).center(38).style(panel(p.acc_soft, 11.0, None)),
                column![
                    text("Xin chào! Chào mừng tới OpenDeck").size(20.0).font(BOLD).color(p.ink),
                    text("Studio thuyết trình thế hệ mới — gọn nhẹ, mượt mà, tôn trọng file gốc.").size(12.5).color(p.muted),
                ]
                .spacing(2),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            badge_row,
            visual_card(VisualKind::Workflow),
            rich("Bạn có muốn dạo nhanh **~45 giây** qua các khu vực chính trên Trang chủ? Khi vào màn hình mới, OpenDeck sẽ chỉ gợi ý nhỏ gọn để không làm phiền bạn.", 13.5),
            row![
                button(text("Để sau (không sao cả)").size(12.5).color(p.muted).wrapping(Wrapping::None))
                    .padding([6, 2])
                    .style(flat)
                    .on_press(Msg::Guide(G::Close)),
                Space::new().width(Length::Fill),
                gbtn("Trung tâm hướng dẫn", false, Msg::Guide(G::OpenHub)),
                gbtn("Khám phá nhanh", true, Msg::Guide(G::Start(GuideContext::Home))),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(14),
    )
    .width(cw)
    .padding([24, 26])
    .style(pop(p.surface, p.line));
    iced::widget::stack![
        mouse_area(container(Space::new()).width(Length::Fill).height(Length::Fill).style(fill(p.scrim))).on_press(Msg::Ignore),
        container(card).center(Length::Fill),
    ]
    .into()
}

fn hub_layer<'a>(a: &'a App) -> Element<'a, Msg> {
    let p = pal();
    let cur_ctx = GuideContext::from_page(a.page).unwrap_or(GuideContext::Home);
    let mw = (a.size.width * 0.92).clamp(480.0, 740.0);
    let mh = (a.size.height * 0.88).clamp(420.0, 660.0);

    let head = row![
        container(icon(ic::MGUIDE, 18.0, p.acc)).center(34).style(panel(p.acc_soft, 10.0, None)),
        column![
            text("Trung tâm Hướng dẫn").size(19.0).font(BOLD).color(p.ink),
            text("Chọn nhanh chủ đề bạn muốn khám phá — có sẵn phím tắt và mục Tìm hiểu sâu.").size(12.0).color(p.muted),
        ]
        .spacing(1)
        .width(Length::Fill),
        button(text("×").size(18).color(p.muted))
            .padding([2, 8])
            .style(flat)
            .on_press(Msg::Guide(G::Close)),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let featured = container(
        row![
            column![
                text("MÀN HÌNH BẠN ĐANG ĐỨNG").size(10.0).font(BOLD).color(p.acc),
                text(cur_ctx.title()).size(15.0).font(BOLD).color(p.ink),
                text(cur_ctx.subtitle()).size(12.0).color(p.muted),
            ]
            .spacing(2)
            .width(Length::Fill),
            gbtn("Khám phá ngay", true, Msg::Guide(G::Start(cur_ctx))),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([12, 14])
    .style(panel(p.acc_soft, 12.0, Some(p.acc)));

    let mut grid = Column::new().spacing(8);
    for pair in GuideContext::ALL.chunks(2) {
        let mut r = Row::new().spacing(8);
        for &c in pair {
            let seen = a.prefs.guide_seen(c.key());
            let status_el = if seen {
                container(text("✓ Đã xem").size(10.5).font(SEMI).color(p.ok).wrapping(Wrapping::None))
                    .padding([2, 7])
                    .style(panel(p.ok_bg, 999.0, None))
            } else {
                container(text("Mới").size(10.5).font(SEMI).color(p.acc).wrapping(Wrapping::None))
                    .padding([2, 7])
                    .style(panel(p.acc_soft, 999.0, None))
            };
            let tile = button(
                column![
                    row![
                        text(c.short_label()).size(13.0).font(SEMI).color(p.ink),
                        Space::new().width(Length::Fill),
                        status_el,
                    ]
                    .align_y(Alignment::Center),
                    text(c.subtitle()).size(11.0).color(p.muted),
                    text(format!("{} bước →", c.step_count())).size(11.0).font(SEMI).color(p.blue),
                ]
                .spacing(5),
            )
            .width(Length::Fill)
            .padding([10, 12])
            .style(outline)
            .on_press(Msg::Guide(G::Start(c)));
            r = r.push(tile);
        }
        grid = grid.push(r);
    }

    let shortcuts = container(
        column![
            text("PHÍM TẮT NHANH").size(10.5).font(BOLD).color(p.muted2),
            row![
                column![
                    keycap("F5", "Trình chiếu từ đầu"),
                    keycap("Ctrl E", "Mở trình sửa slide"),
                    keycap("Ctrl O", "Mở thư mục bộ slide"),
                    keycap("Ctrl R", "Tải lại gói slide"),
                ]
                .spacing(6)
                .width(Length::Fill),
                column![
                    keycap("B / W", "Màn chiếu đen / trắng"),
                    keycap("Q", "Bật / tắt mã QR khán giả"),
                    keycap("Alt+Click", "Chọn xuyên lớp trong Editor"),
                    keycap("Ctrl Z", "Hoàn tác chỉnh sửa"),
                ]
                .spacing(6)
                .width(Length::Fill),
            ]
            .spacing(14),
        ]
        .spacing(8),
    )
    .width(Length::Fill)
    .padding([12, 14])
    .style(panel(p.surface2, 12.0, Some(p.line)));

    let body = crate::ui::style::scroll(
        column![
            featured,
            text("TẤT CẢ CHỦ ĐỀ (6 NGỮ CẢNH)").size(10.5).font(BOLD).color(p.muted2),
            grid,
            shortcuts,
        ]
        .spacing(12)
        .padding(Padding { top: 2.0, right: 14.0, bottom: 4.0, left: 0.0 }),
    )
    .height(Length::Fill);

    let foot = row![
        checkbox(a.prefs.guide_hints_enabled())
            .label("Hiện gợi ý nhỏ khi lần đầu vào màn mới")
            .on_toggle(|on| Msg::Guide(G::ToggleHints(on)))
            .size(15)
            .text_size(12.0),
        Space::new().width(Length::Fill),
        button(text("Đặt lại hướng dẫn").size(12.0).color(p.muted).wrapping(Wrapping::None))
            .padding([6, 10])
            .style(outline)
            .on_press(Msg::Guide(G::ResetAll)),
        gbtn("Đóng", true, Msg::Guide(G::Close)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let card = container(column![head, body, foot].spacing(14))
        .width(mw)
        .height(mh)
        .padding([20, 22])
        .style(pop(p.surface, p.line));

    iced::widget::stack![
        mouse_area(container(Space::new()).width(Length::Fill).height(Length::Fill).style(fill(p.scrim))).on_press(Msg::Guide(G::Close)),
        container(card).center(Length::Fill),
    ]
    .into()
}

fn tour_layer<'a>(a: &'a App, ctx: GuideContext, step: usize, deep: bool) -> Element<'a, Msg> {
    let p = pal();
    let steps = ctx.steps();
    let idx = step.min(steps.len().saturating_sub(1));
    let s = &steps[idx];
    let last = idx + 1 >= steps.len();
    let r = s.at.and_then(|at| target(a, ctx, at));
    let mid = r.is_none();

    let dots = Row::with_children((0..steps.len()).map(|k| {
        container(Space::new())
            .width(if k == idx { 18 } else { 6 })
            .height(6)
            .style(panel(if k == idx { p.acc } else { p.line2 }, 3.0, None))
            .into()
    }))
    .spacing(5);

    let mut content = Column::new().spacing(8);
    content = content.push(
        row![
            container(text(ctx.short_label()).size(10.5).font(BOLD).color(p.acc).wrapping(Wrapping::None))
                .padding([2, 8])
                .style(panel(p.acc_soft, 999.0, None)),
            text(format!("Bước {}/{}", idx + 1, steps.len())).size(11.5).font(SEMI).color(p.muted2).wrapping(Wrapping::None),
            Space::new().width(Length::Fill),
            button(text("Trung tâm").size(11.5).color(p.muted).wrapping(Wrapping::None))
                .padding([2, 6])
                .style(flat)
                .on_press(Msg::Guide(G::OpenHub)),
        ]
        .spacing(7)
        .align_y(Alignment::Center),
    );
    content = content.push(text(s.title).size(if mid { 20.0 } else { 18.0 }).font(BOLD).color(p.ink));
    if let Some(vis) = s.visual {
        content = content.push(visual_card(vis));
    }
    content = content.push(rich(s.summary, 13.5));

    if !s.shortcuts.is_empty() {
        let mut sc_row = Row::new().spacing(10).align_y(Alignment::Center);
        for &(k, l) in s.shortcuts {
            sc_row = sc_row.push(keycap(k, l));
        }
        content = content.push(sc_row.wrap().vertical_spacing(4));
    }

    // Hàng hành động phụ: Tìm hiểu sâu + Thử ngay
    if !s.deep_tips.is_empty() || s.cta.is_some() {
        let mut extras = Row::new().spacing(7).align_y(Alignment::Center);
        if !s.deep_tips.is_empty() {
            let lbl = if deep { "Thu gọn mẹo ▴" } else { "Tìm hiểu sâu ▾" };
            extras = extras.push(soft_pill(lbl, Msg::Guide(G::ToggleDeep)));
        }
        if let Some((cta_lbl, act)) = s.cta {
            extras = extras.push(
                button(text(cta_lbl).size(12.0).font(SEMI).color(p.blue).wrapping(Wrapping::None))
                    .padding([5, 10])
                    .style(outline)
                    .on_press(Msg::Guide(G::TryAction(act))),
            );
        }
        content = content.push(extras.wrap().vertical_spacing(5));
    }

    if deep && !s.deep_tips.is_empty() {
        let mut tips_col = Column::new().spacing(6);
        for tip in s.deep_tips {
            tips_col = tips_col.push(
                row![
                    text("•").size(13.0).font(BOLD).color(p.acc),
                    rich(tip, 12.2),
                ]
                .spacing(6),
            );
        }
        content = content.push(
            container(tips_col)
                .width(Length::Fill)
                .padding([10, 12])
                .style(panel(p.surface2, 10.0, Some(p.line))),
        );
    }

    let mut foot = Row::new().spacing(7).align_y(Alignment::Center);
    foot = foot.push(if last {
        Element::from(Space::new().width(Length::Fill))
    } else {
        button(text("Bỏ qua").size(12.5).color(p.muted).wrapping(Wrapping::None))
            .padding([4, 4])
            .width(Length::Fill)
            .style(flat)
            .on_press(Msg::Guide(G::Close))
            .into()
    });
    if idx > 0 {
        foot = foot.push(gbtn("Quay lại", false, Msg::Guide(G::Go(-1))));
    }
    let next_lbl = if last {
        if a.guide_first && ctx == GuideContext::Home { "Kết nối AI" } else { "Xong" }
    } else {
        "Tiếp"
    };
    foot = foot.push(gbtn(next_lbl, true, if last { Msg::Guide(G::Close) } else { Msg::Guide(G::Go(1)) }));

    let cw: f32 = (if mid { 490.0f32 } else { 440.0f32 }).min(a.size.width - 24.0);
    let max_card_h = (a.size.height - 28.0).max(260.0);
    let card_inner = column![
        container(crate::ui::style::scroll(content.padding(Padding { top: 0.0, right: 8.0, bottom: 2.0, left: 0.0 })).height(Length::Shrink)).max_height((max_card_h - 104.0).max(150.0)),
        dots,
        foot,
    ]
    .spacing(12);
    let card = container(card_inner).width(cw).padding([18, 20]).style(pop(p.surface, p.line));

    let est_h = (220.0
        + if s.visual.is_some() { 86.0 } else { 0.0 }
        + if deep { s.deep_tips.len() as f32 * 44.0 + 24.0 } else { 0.0 })
        .min(max_card_h);
    let (w, h) = (a.size.width, a.size.height);
    let shade = p.scrim;

    let (x, y) = match r {
        None => ((w - cw) / 2.0, (h - est_h) / 2.0),
        Some(rect) => {
            let (pad, gap) = (6.0, 14.0);
            let cx = rect.x + rect.w / 2.0 - cw / 2.0;
            let below = rect.y + rect.h + pad + gap;
            let above = rect.y - pad - gap - est_h;
            let right = rect.x + rect.w + pad + gap;
            let left_side = rect.x - pad - gap - cw;
            if below + est_h <= h - 12.0 {
                (cx, below)
            } else if above >= 12.0 {
                (cx, above)
            } else if right + cw <= w - 12.0 {
                (right, rect.y + rect.h / 2.0 - est_h / 2.0)
            } else if left_side >= 12.0 {
                (left_side, rect.y + rect.h / 2.0 - est_h / 2.0)
            } else {
                ((w - cw) / 2.0, (h - est_h) / 2.0)
            }
        }
    };
    let x = x.clamp(12.0, (w - cw - 12.0).max(12.0));
    let y = y.clamp(12.0, (h - est_h - 12.0).max(12.0));

    let band = |c: Color| container(Space::new()).width(Length::Fill).height(Length::Fill).style(fill(c));
    let backdrop: Element<Msg> = match r {
        None => band(shade).into(),
        Some(rect) => {
            let pad = 6.0;
            let hx = (rect.x - pad).max(0.0);
            let hy = (rect.y - pad).max(0.0);
            let hw = (rect.w + pad * 2.0).min((w - hx).max(16.0));
            let hh = (rect.h + pad * 2.0).min((h - hy).max(16.0));
            let ring_c = p.acc;
            column![
                container(Space::new()).width(Length::Fill).height(hy).style(fill(shade)),
                row![
                    container(Space::new()).width(hx).height(hh).style(fill(shade)),
                    container(Space::new()).width(hw).height(hh).style(move |_| container::Style {
                        border: Border { color: ring_c, width: 2.5, radius: 13.0.into() },
                        ..Default::default()
                    }),
                    container(Space::new()).width(Length::Fill).height(hh).style(fill(shade)),
                ],
                band(shade),
            ]
            .into()
        }
    };
    let placed = column![Space::new().height(y), row![Space::new().width(x), card]];
    iced::widget::stack![mouse_area(backdrop).on_press(Msg::Ignore), placed].into()
}

pub fn layer(a: &App) -> Option<Element<'_, Msg>> {
    match a.guide {
        GuideMode::Closed => None,
        GuideMode::Welcome => Some(welcome_layer(a)),
        GuideMode::Hub => Some(hub_layer(a)),
        GuideMode::Tour { ctx, step, deep } => Some(tour_layer(a, ctx, step, deep)),
    }
}
