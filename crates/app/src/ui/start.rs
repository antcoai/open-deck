//! Trang chủ (1-Viewport không cuộn ngoài, thích ứng màn hình dọc/ngang), thư viện Slides & Videos.

use super::icons as ic;
use super::style::*;
use crate::app::{App, HomeFilter, Msg, Page};
use crate::layout::HEADER;
use crate::library::{ago, now_ms, when, DeckItem, VideoItem};
use iced::widget::{button, column, container, image, mouse_area, row, scrollable, stack, text, text_editor, Column, Row, Space};
use iced::widget::text::Wrapping;
use iced::{Alignment, Border, Color, Element, Length, Padding};

const SPEC: &str = r#"{
  "title": "Tên bài trình bày",
  "size": [1920, 1080],
  "slides": [
    { "file": "slides/01-bia.html", "title": "Trang bìa", "notes": "Ghi chú…" },
    "slides/02-noi-dung.html"
  ]
}"#;

/// Số đo hình học dùng chung giữa `start.rs` và Spotlight trong `guide.rs` để không bao giờ lệch khung.
#[derive(Debug, Clone, Copy)]
pub(crate) struct HomeMetrics {
    pub pad_v: f32,
    pub pad_h: f32,
    pub compact_v: bool,
    pub left: f32,
    pub inner_w: f32,
    /// chiều cao dòng tiêu đề lớn
    pub hero_h: f32,
    /// hàng chọn loại thiết kế dưới tiêu đề (0 khi ẩn)
    pub kind_h: f32,
    /// khoảng cách giữa các khối
    pub gap: f32,
    /// bề rộng khung chat AI (căn giữa trang)
    pub ai_w: f32,
    /// chiều cao ô gõ chữ và của cả khung nhập
    pub ed_h: f32,
    pub ai_h: f32,
}

/// Mã ô nhập AI ở trang chủ (để đưa con trỏ vào sau khi chọn kiểu clone).
pub(crate) const AI_INPUT: &str = "home-ai";

/// Lưới thẻ bộ slide.
const CARD_GAP: f32 = 18.0;
const CARD_MIN: f32 = 216.0;
/// chừa chỗ cho thanh cuộn
const GRID_PAD: f32 = 12.0;

/// (số cột, bề rộng thẻ) cho bề ngang `w`.
fn grid(w: f32) -> (usize, f32) {
    let n = (((w + CARD_GAP) / (CARD_MIN + CARD_GAP)).floor() as usize).clamp(1, 4);
    (n, ((w - CARD_GAP * (n - 1) as f32) / n as f32).floor())
}

/// Chiều cao hàng nút, lề trong và khoảng cách của khung nhập ở trang chủ.
const AI_BAR: f32 = 38.0;
const AI_PAD: f32 = 14.0;
const AI_GAP: f32 = 10.0;
/// Hàng thẻ (kỹ năng, file đính kèm) nằm đầu khung, trên ô chữ.
const AI_FILES: f32 = 26.0;
/// Hàng chọn loại thiết kế phía trên khung nhập.
const KIND_H: f32 = 38.0;
/// Loại hay dùng hiện sẵn trên hàng; còn lại nằm trong "Khác".
const KINDS: [&str; 5] = ["slide-16-9", "phong-hoi-truong", "poster-a3", "post-square", "web-page"];

impl HomeMetrics {
    /// Khoảng từ mép trên phần nội dung tới khung nhập (chưa tính lề trên và dòng báo lỗi).
    pub fn ai_top(&self) -> f32 { self.hero_h + self.gap + if self.kind_h > 0.0 { self.kind_h + self.gap } else { 0.0 } }
}

fn max_w(_a: &App) -> f32 { 1120.0 }

/// Khung nhập có hàng thẻ đính kèm (loại thiết kế, kiểu clone, kỹ năng, file).
fn has_tags(a: &App) -> bool { a.format_on || a.clone_mode.is_some() || !a.ai_files.is_empty() || !a.ai.picked_skills.is_empty() }

pub(crate) fn home_metrics(a: &App) -> HomeMetrics {
    let rw = a.rail_w.clamp(crate::layout::RAIL_MIN, crate::layout::RAIL_MAX);
    let content_x = if a.rail_right { 0.0 } else { rw };
    let content_w = (a.size.width - rw).max(320.0);
    let avail_w = (a.size.width - rw - 40.0).max(320.0);
    let avail_h = (a.size.height - HEADER).max(400.0);
    let pad_v = if avail_h < 700.0 { 12.0 } else { 18.0 };
    let pad_h = if avail_w < 760.0 { 14.0 } else { 24.0 };
    let maxw = max_w(a);
    let box_avail = (content_w - 2.0 * pad_h).max(200.0);
    let inner_w = box_avail.min(maxw);
    // maket cần chỗ cho lưới mẫu bên dưới nên ô gõ thấp hơn
    let ed_h = if avail_h < 700.0 || a.maket_on() { 64.0 } else { 108.0 };
    let tags = !a.gm.selected && has_tags(a);
    let left = content_x + pad_h + (box_avail - inner_w) / 2.0;
    HomeMetrics {
        pad_v,
        pad_h,
        compact_v: avail_h < 700.0,
        left,
        inner_w,
        hero_h: if avail_h < 700.0 { 44.0 } else { 84.0 },
        kind_h: if a.gm.selected { 0.0 } else { KIND_H },
        gap: if avail_h < 700.0 { 10.0 } else { 14.0 },
        ai_w: inner_w.min(920.0),
        ed_h,
        ai_h: AI_PAD * 2.0 + ed_h + AI_GAP + AI_BAR + if tags { AI_FILES + AI_GAP } else { 0.0 },
    }
}

pub fn view(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let m = home_metrics(a);
    let maxw = max_w(a);

    let inner: Element<Msg> = match a.page {
        Page::Videos => videos(a, m.inner_w),
        Page::Slides => library_section(a, m.inner_w, true),
        _ => home(a, m),
    };

    container(
        container(
            container(inner)
                .max_width(maxw)
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .center_x(Length::Fill)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding { top: m.pad_v, right: m.pad_h, bottom: m.pad_v, left: m.pad_h }),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_| {
        // tấm nội dung nổi trên nền khung, bo ở góc giáp thanh bên
        let r = iced::border::Radius::default();
        container::Style {
            background: Some(p.surface.into()),
            border: Border { color: Color::TRANSPARENT, width: 0.0, radius: if a.rail_right { r.top_right(12.0) } else { r.top_left(12.0) } },
            ..Default::default()
        }
    })
    .into()
}

/// Màu và tên của từng nhà cung cấp (ai-home.js PV).
pub fn provider(p: &str) -> (&'static str, Color) {
    match p {
        "claude" => ("Claude", rgb(0xd97757)),
        "codex" => ("ChatGPT", rgb(0x10a37f)),
        "gemini" => ("Gemini", rgb(0x4285f4)),
        "gamma" => ("Gamma", rgb(0x7c3aed)),
        _ => ("AI", rgb(0x888888)),
    }
}

pub fn model_name(m: &str) -> String {
    match m { "opus" => "Opus".into(), "sonnet" => "Sonnet".into(), "haiku" => "Haiku".into(), _ => m.to_string() }
}

/// Phần trong ngoặc của nhãn tài khoản, vd "Claude (máy này)" → "máy này".
pub fn paren(label: &str) -> Option<&str> {
    let a = label.find('(')?;
    let b = label[a..].find(')')? + a;
    Some(&label[a + 1..b])
}

pub fn badge<'a>(p: &str) -> Element<'a, Msg> {
    let (n, c) = provider(p);
    container(text(n.chars().next().unwrap_or('?').to_string()).size(11).font(BOLD).color(Color::WHITE)).center(18).style(panel(c, 5.0, None)).into()
}

fn ai_picker(a: &App) -> Element<'_, Msg> {
    let pl = pal();
    if a.gm.selected {
        let r = row![
            badge("gamma"),
            text("Gamma").size(13.5).font(SEMI).color(if a.gm.has_key { pl.ink } else { pl.muted }).wrapping(Wrapping::None),
            text("gamma.app").size(11.5).color(pl.muted2).wrapping(Wrapping::None),
            icon(ic::CHEV, 14.0, pl.ico),
        ].spacing(6).align_y(Alignment::Center);
        return button(container(r).center_y(Length::Fill)).height(AI_BAR).padding([0, 12]).style(ai_chip).on_press(Msg::Menu(Some(crate::app::Menu::Ai))).into();
    }
    let cur = a.ai.accounts.iter().find(|x| x["id"].as_str() == Some(a.ai.account.as_str()));
    let (p, sub, on) = match cur {
        Some(x) => {
            let p = x["provider"].as_str().unwrap_or("");
            let sub = x["model"].as_str().filter(|m| !m.is_empty()).map(model_name)
                .or_else(|| paren(x["label"].as_str().unwrap_or("")).map(str::to_string)).unwrap_or_default();
            (p.to_string(), sub, x["status"]["loggedIn"].as_bool().unwrap_or(false))
        }
        None => ("claude".to_string(), String::new(), false),
    };
    let name = provider(&p).0;
    let mut r = row![badge(&p), text(name).size(13.5).font(SEMI).color(if on { pl.ink } else { pl.muted }).wrapping(Wrapping::None)].spacing(6).align_y(Alignment::Center);
    if !sub.is_empty() { r = r.push(text(sub).size(11.5).color(pl.muted2).wrapping(Wrapping::None)) }
    r = r.push(icon(ic::CHEV, 14.0, pl.ico));
    button(container(r).center_y(Length::Fill)).height(AI_BAR).padding([0, 12]).style(ai_chip).on_press(Msg::Menu(Some(crate::app::Menu::Ai))).into()
}

/// Hình chữ nhật thu nhỏ đúng tỉ lệ khổ (cạnh dài `max` px).
fn format_shape(f: &deck::format::Format, max: f32, on: bool) -> Element<'static, Msg> {
    let p = pal();
    let (w, h) = (f.w as f32, f.h as f32);
    let (sw, sh) = if w >= h { (max, (max * h / w).max(8.0)) } else { ((max * w / h).max(8.0), max) };
    let c = if on { p.blue } else { p.muted2 };
    container(Space::new().width(sw).height(sh)).style(panel(if on { p.blue_soft } else { p.surface2 }, 3.0, Some(c))).into()
}

/// Nút trong hàng công cụ của khung nhập: không nền, chỉ hiện nền nhạt khi rê chuột.
fn ai_chip(_t: &iced::Theme, s: button::Status) -> button::Style {
    let hov = matches!(s, button::Status::Hovered | button::Status::Pressed);
    button::Style { background: hov.then(|| tint(0.06).into()), text_color: pal().ink, border: iced::border::rounded(AI_BAR / 2.0), ..Default::default() }
}

/// Hàng chọn loại thiết kế phía trên khung nhập: vài loại hay dùng, còn lại trong "Khác".
/// Loại đã chọn thành thẻ đính kèm trong khung nhập; bấm lại để bỏ.
fn kinds(a: &App, w: f32) -> Element<'_, Msg> {
    const GAP: f32 = 8.0;
    let p = pal();
    let pill = |on: bool, r: Row<'static, Msg>, m: Msg| button(container(r.spacing(7).align_y(Alignment::Center)).center_y(Length::Fill)).height(36).padding([0, 14])
        .style(move |_, s| {
            let p = pal();
            let hov = matches!(s, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(if on { p.blue_soft } else { tint(if hov { 0.1 } else { 0.05 }) }.into()),
                text_color: if on { p.blue } else { p.ink },
                border: Border { color: if on { p.blue } else { Color::TRANSPARENT }, width: 1.0, radius: 999.0.into() },
                ..Default::default()
            }
        }).on_press(m);
    let label = |s: &'static str, on: bool| text(s).size(13.5).font(if on { SEMI } else { MEDIUM }).color(if on { p.blue } else { p.ink }).wrapping(Wrapping::None);
    let mut r = Row::new().spacing(GAP);
    // cửa sổ hẹp: bớt loại cho vừa một hàng, luôn chừa chỗ cho "Khác"
    let mut left = w - 92.0;
    let mut shown = false;
    for f in KINDS.iter().filter_map(|id| deck::format::find(id)) {
        left -= f.name.chars().count() as f32 * 7.8 + 54.0 + GAP;
        if left < 0.0 { break }
        let on = a.format_on && a.format.id == f.id;
        shown |= on;
        r = r.push(pill(on, row![container(format_shape(f, 15.0, on)).center(17), label(f.name, on)], if on { Msg::FormatClear } else { Msg::Format(f.id) }));
    }
    let on = a.format_on && !shown;
    r.push(pill(on, row![label("Khác", on), icon(ic::CHEV, 14.0, if on { p.blue } else { p.ico })], Msg::FormatMenu(true))).into()
}

/// Popup chọn loại thiết kế và khổ (bấm "Khác" trên hàng chọn loại).
pub fn format_layer(a: &App) -> Option<Element<'_, Msg>> {
    use deck::format::{Group, FORMATS};
    if !a.format_open || a.gm.selected || a.page != Page::Start { return None }
    let p = pal();
    const GAP: f32 = 4.0;
    const PAD: f32 = 12.0;
    let w = (a.size.width - 80.0).clamp(300.0, 740.0) - PAD * 2.0;
    let cols = if w >= 640.0 { 3.0 } else if w >= 420.0 { 2.0 } else { 1.0 };
    let cw = ((w - GAP * (cols - 1.0)) / cols).floor();
    let head = container(row![
        text("Bạn muốn tạo gì?").size(16).font(SEMI).color(p.ink).width(Length::Fill),
        button(icon(ic::WCLOSE, 11.0, p.ico)).padding(8).style(flat).on_press(Msg::FormatMenu(false)),
    ].align_y(Alignment::Center)).padding(Padding { top: 12.0, right: 12.0, bottom: 8.0, left: 22.0 });
    let mut col = Column::new().spacing(12).width(w);
    for g in Group::ALL {
        let mut tiles = Row::new().spacing(GAP);
        for f in FORMATS.iter().filter(|f| f.group == g) {
            let on = a.format_on && a.format.id == f.id;
            let r = row![
                container(format_shape(f, 26.0, on)).center(30),
                column![
                    text(f.name).size(13.5).font(if on { SEMI } else { MEDIUM }).color(p.ink).wrapping(Wrapping::None),
                    text(one_line(f.note, cw - 62.0, 12.0)).size(12).color(p.muted).wrapping(Wrapping::None),
                ].spacing(1).width(Length::Fill),
            ].spacing(10).align_y(Alignment::Center);
            tiles = tiles.push(button(r).width(cw).padding([7, 10]).clip(true).style(move |t, st| {
                let mut b = create_tile(t, st);
                if on { b.background = Some(pal().blue_soft.into()) }
                b
            }).on_press(Msg::Format(f.id)));
        }
        col = col.push(column![
            container(text(g.name()).size(12).font(SEMI).color(p.muted).wrapping(Wrapping::None)).padding([0, 10]),
            tiles.wrap().vertical_spacing(GAP),
        ].spacing(5));
    }
    let body = crate::ui::style::scroll(container(col).padding(Padding { top: 4.0, right: PAD, bottom: 14.0, left: PAD }))
        .direction(scrollable::Direction::Vertical(scrollable::Scrollbar::new().width(6).scroller_width(6)));
    let max_body = (a.size.height - 48.0 - 50.0).max(200.0);
    let boxed = container(column![head, container(body).max_height(max_body)].width(w + PAD * 2.0)).padding(1).style(dialog);
    let scrim = mouse_area(container(Space::new()).width(Length::Fill).height(Length::Fill).style(fill(p.scrim))).on_press(Msg::FormatMenu(false));
    Some(iced::widget::opaque(stack![scrim, container(iced::widget::opaque(boxed)).center(Length::Fill)]))
}

fn ai_box(a: &App, ed_h: f32) -> Element<'_, Msg> {
    use deck::format::Group;
    let p = pal();
    let ph = match (a.gm.selected, a.clone_mode) {
        (false, Some(m)) => m.placeholder(),
        (false, None) => match a.format.group {
            Group::Present => "Vd: Làm 10 slide giới thiệu ứng dụng ghi chú cuộc họp cho ban giám đốc, tông xanh đậm…\nGõ / để chọn kỹ năng",
            Group::Print => "Vd: Poster ngày hội đọc sách 21/4 ở thư viện trường, tông cam ấm, có lịch hoạt động và mã QR đăng ký…",
            Group::Social => "Vd: Bài đăng giới thiệu món trà sữa mới của quán, giảm 20% tuần này, phong cách trẻ trung…",
            Group::Banner => "Vd: Ảnh bìa fanpage cho tiệm hoa, tông hồng pastel, khẩu hiệu “Gửi yêu thương mỗi ngày”…",
            Group::Outdoor => "Gõ một câu là đủ. Vd: Chào mừng đoàn Sở Giáo dục về thăm trường THPT Nguyễn Trãi, 15/1/2027, tông xanh…",
            Group::Web => "Vd: Trang giới thiệu quán cà phê sân vườn ở Đà Lạt: menu nổi bật, giờ mở cửa, bản đồ, nút gọi đặt bàn…",
        },
        _ => "Vd: Làm 10 slide giới thiệu ứng dụng ghi chú cuộc họp cho ban giám đốc, tông xanh đậm…\nGõ / để chọn kỹ năng",
    };
    let editor = text_editor(&a.ai_text)
        .id(AI_INPUT)
        .placeholder(ph)
        .on_action(Msg::AiEdit)
        .size(16)
        .padding([6, 8])
        .height(ed_h)
        .style(editor_plain);

    let mut files = Row::new().spacing(6);
    if a.format_on {
        files = files.push(
            button(row![format_shape(a.format, 13.0, true), text(format!("{}  ×", a.format.name)).size(12.5).font(SEMI).color(p.blue).wrapping(Wrapping::None)].spacing(6).align_y(Alignment::Center))
                .padding([3, 10])
                .style(|_, _| {
                    let pp = pal();
                    button::Style { background: Some(pp.blue_soft.into()), text_color: pp.blue, border: Border { color: pp.blue, width: 1.0, radius: 999.0.into() }, ..Default::default() }
                })
                .on_press(Msg::FormatClear),
        );
    }
    if let Some(m) = a.clone_mode {
        files = files.push(
            button(text(format!("{}  ×", m.label())).size(12.5).font(SEMI).color(p.acc).wrapping(Wrapping::None))
                .padding([3, 10])
                .style(|_, _| {
                    let pp = pal();
                    button::Style { background: Some(pp.acc_soft.into()), text_color: pp.acc, border: Border { color: pp.acc, width: 1.0, radius: 999.0.into() }, ..Default::default() }
                })
                .on_press(Msg::CloneMode(None)),
        );
    }
    for sid in &a.ai.picked_skills {
        let lbl = a.skills.list.iter().find(|s| &s.id == sid).map(|s| s.name.clone()).unwrap_or_else(|| sid.clone());
        let id_rm = sid.clone();
        files = files.push(
            button(text(format!("Kỹ năng: {lbl}  ×")).size(11.5).color(p.acc).wrapping(Wrapping::None))
                .padding([2, 8])
                .style(|_, _| {
                    let pp = pal();
                    button::Style { background: Some(pp.acc_soft.into()), text_color: pp.acc, border: Border { color: pp.acc, width: 1.0, radius: 999.0.into() }, ..Default::default() }
                })
                .on_press(Msg::Skill(crate::ui::skills::SkillMsg::UnpickForChat(id_rm))),
        );
    }
    for (i, f) in a.ai_files.iter().enumerate() {
        let name = f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        files = files.push(
            container(
                row![
                    text(name).size(11.5).color(p.ink).wrapping(Wrapping::None),
                    button(text("×").size(12).color(p.muted)).padding([0, 4]).style(flat).on_press(Msg::AiUnattach(i)),
                ].spacing(4).align_y(Alignment::Center),
            )
            .padding([2, 8])
            .style(panel(p.hov, 999.0, Some(p.line))),
        );
    }

    let picker = ai_picker(a);
    let mk = a.maket_on();
    let busy = (a.gm.selected && a.gm.busy) || (mk && a.maket.busy);
    let go_label = if busy { if mk { "Đang tạo…" } else { "Gamma đang tạo…" }.to_string() } else if a.gm.selected || a.format.is_slides() { "Tạo slide".into() } else { format!("Tạo {}", lower_first(a.format.name)) };
    let go = button(container(text(go_label).size(14.5).font(SEMI).color(p.on_acc).wrapping(Wrapping::None)).center_y(Length::Fill)).height(AI_BAR).padding([0, 22]).style(|t, s| { let mut st = ink_pill(t, s); st.border = iced::border::rounded(AI_BAR / 2.0); st });
    let go = if busy { go } else { go.on_press(Msg::AiGo) };

    let mut left_tools = Row::new().spacing(2).align_y(Alignment::Center);
    if !a.gm.selected {
        left_tools = left_tools.push(
            button(container(row![icon(ic::AICLIP, 16.0, p.ico), text("Đính kèm").size(13.5).font(MEDIUM).color(p.ink).wrapping(Wrapping::None)].spacing(6).align_y(Alignment::Center)).center_y(Length::Fill))
                .height(AI_BAR).padding([0, 12]).style(ai_chip).on_press(Msg::AiAttach),
        );
    }
    left_tools = left_tools.push(picker);
    let bar = row![container(left_tools.wrap().vertical_spacing(6)).width(Length::Fill), go]
        .spacing(8)
        .align_y(Alignment::Center);

    // thẻ đính kèm nằm đầu khung, trên ô gõ
    // (luôn có ô chứa, kể cả khi trống, để ô gõ không đổi chỗ và mất con trỏ khi thêm/bỏ thẻ)
    let tags = if has_tags(a) && !a.gm.selected {
        container(files.wrap().vertical_spacing(5)).padding(Padding { top: 0.0, right: 8.0, bottom: AI_GAP, left: 8.0 })
    } else { container(Row::new().wrap()) };
    let mut col = column![column![tags, editor]];
    if !a.gm.selected {
        if let Some(q) = crate::ui::ai::slash_query(&a.ai_text.text()) {
            col = col.push(crate::ui::ai::slash_popup(a, q, false));
        }
    }
    let col = col.push(bar);

    let boxed: Element<Msg> = container(col.spacing(AI_GAP)).padding(AI_PAD).style(|t| {
        let mut st = card()(t);
        st.border.radius = 22.0.into();
        st.shadow.blur_radius = 36.0;
        st.shadow.offset.y = 8.0;
        st
    }).into();
    let mut out = column![boxed].spacing(8);
    if let Some(e) = &a.ai.home_err {
        out = out.push(container(text(e.clone()).size(12.5).color(p.danger)).padding([7, 10]).width(Length::Fill).style(panel(p.danger_bg, 9.0, Some(p.danger_line))));
    }
    if let (true, Some(j)) = (a.gm.selected, &a.gm.job) {
        out = out.push(gamma_job(j));
    }
    out.into()
}

/// Viết thường chữ đầu, giữ nguyên tên riêng phía sau ("Tài liệu A4" → "tài liệu A4").
fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_lowercase().chain(c).collect()).unwrap_or_default()
}

/// Khung một mẫu maket: viền và nền xanh nhạt khi chọn.
fn maket_tile(sel: bool) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, st| {
        let p = pal();
        let hov = matches!(st, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: Some(if sel { p.blue_soft } else if hov { p.hov } else { p.surface }.into()),
            text_color: p.ink,
            border: Border { color: if sel { p.blue } else { p.line2 }, width: if sel { 1.5 } else { 1.0 }, radius: 10.0.into() },
            ..Default::default()
        }
    }
}

/// Mẫu maket dưới ô mô tả: xếp lại theo câu đang gõ (đúng loại sự kiện, hay dùng, kho riêng lên đầu).
fn makets(a: &App, avail: f32) -> Element<'_, Msg> {
    use crate::maketctl::Mk;
    use ai::maket::{dang, loai_ten, Dang};
    let p = pal();
    let k = &a.maket;
    let list = a.maket_list();
    let ratio = a.format.w as f32 / a.format.h as f32;
    // số cột theo bề ngang trang; ẩn bớt từ hàng thứ ba
    let min = match dang(a.format) { Some(Dang::Ngang) => 290.0, Some(Dang::Doc) => 100.0, _ => 190.0 };
    let avail = avail - 18.0;
    let cols = ((avail + 8.0) / (min + 8.0)).floor().max(1.0);
    let w = ((avail - 8.0 * (cols - 1.0)) / cols).floor() - 10.0;
    let rows = cols as usize * 2;
    let h = (w / ratio).round();
    // câu đang gõ đã rõ loại sự kiện: báo trước mẫu app sẽ dùng
    let auto = (k.sel.is_none() && a.maket_loai().is_some()).then(|| list.first().map(|u| u.id().to_string())).flatten();
    let hint = match k.sel.as_ref().and_then(|id| list.iter().find(|u| u.id() == id)) {
        Some(u) => format!("Đang chọn “{}”. Bấm lại để bỏ chọn.", u.ten()),
        None => "Bấm chọn một mẫu, hoặc cứ gõ rồi bấm Tạo: app tự lấy mẫu hợp và hay dùng nhất.".to_string(),
    };
    let head = row![text("Mẫu").size(14).font(SEMI).color(p.ink), text(hint).size(12.5).color(p.muted2)].spacing(10).align_y(Alignment::Center);
    let total = list.len();
    let mut grid = row![].spacing(8);
    for (i, u) in list.into_iter().enumerate() {
        let id = u.id().to_string();
        let on = k.sel.as_ref() == Some(&id);
        // mẫu đang chọn luôn hiện, kể cả khi xếp sau
        if !k.all && i >= rows && !on { continue }
        let pic: Element<Msg> = match k.thumbs.get(&id) {
            Some((_, b)) => image(b.clone()).width(w).height(h).content_fit(iced::ContentFit::Cover).into(),
            None => container(text(u.ten().to_string()).size(12).font(SEMI).color(p.blue)).center_x(w).center_y(h).style(fill(p.blue_soft)).into(),
        };
        let sub = if auto.as_ref() == Some(&id) { "App sẽ dùng mẫu này".to_string() }
            else if u.rieng() { format!("Của tôi · {} lần", u.dung()) }
            else if u.dung() > 0 { format!("Đã dùng {} lần", u.dung()) } else { loai_ten(u.loai()).to_string() };
        let strong = auto.as_ref() == Some(&id) || u.rieng();
        let one = |s: String, size: f32| text(s).size(size).wrapping(iced::widget::text::Wrapping::None);
        let face = column![
            container(pic).clip(true).width(w).height(h),
            container(one(u.ten().to_string(), 12.5).font(MEDIUM).color(p.ink)).width(w).clip(true),
        ].spacing(5);
        let mut foot = row![container(one(sub, 11.0).color(if strong { p.blue } else { p.muted2 })).width(Length::Fill).clip(true)].spacing(4).align_y(Alignment::Center);
        if u.rieng() {
            foot = if k.confirm.as_ref() == Some(&id) {
                row![
                    text("Bỏ khỏi kho?").size(11).color(p.danger).width(Length::Fill),
                    button(text("Có").size(11)).padding([1, 6]).style(small).on_press(Msg::Maket(Mk::Remove(id.clone()))),
                    button(text("Không").size(11)).padding([1, 6]).style(small).on_press(Msg::Maket(Mk::AskRemove(None))),
                ].spacing(4).align_y(Alignment::Center)
            } else { foot.push(button(text("×").size(13).color(p.muted2)).padding([0, 5]).style(flat).on_press(Msg::Maket(Mk::AskRemove(Some(id.clone()))))) };
        }
        grid = grid.push(column![
            button(face).padding(5).style(maket_tile(on)).on_press(Msg::Maket(Mk::Pick(id))),
            container(foot).width(w + 10.0).padding([0, 6]),
        ].spacing(3));
    }
    let mut out = column![head, grid.wrap().vertical_spacing(10)].spacing(10);
    if total > rows {
        let t = if k.all { "Thu gọn".to_string() } else { format!("Xem tất cả {total} mẫu") };
        out = out.push(button(text(t).size(13).font(MEDIUM).color(p.blue)).padding(0).style(|_, _| button::Style::default()).on_press(Msg::Maket(Mk::All)));
    }
    // trang chủ không cuộn ngoài: lưới mẫu chiếm phần còn lại và cuộn bên trong
    container(scroll(container(out).width(Length::Fill).padding(Padding { right: 14.0, bottom: 10.0, ..Padding::ZERO })).height(Length::Fill)).width(Length::Fill).height(Length::Fill).into()
}

fn gamma_job(j: &gamma::JobView) -> Element<'_, Msg> {
    use crate::app::Gm;
    let p = pal();
    let (bg, line) = match j.status.as_str() { "done" => (p.ok_bg, p.ok_line), "failed" => (p.danger_bg, p.danger_line), _ => (p.surface2, p.line) };
    let head = row![text(j.title.clone()).size(14).font(BOLD).color(p.ink), text(crate::app::gammactl_status(j)).size(12.5).color(p.muted)].spacing(10).align_y(Alignment::End);
    let mut acts = Row::new().spacing(8).align_y(Alignment::Center);
    if j.status == "failed" { acts = acts.push(text(j.error.clone()).size(12.5).color(p.danger)) }
    if !j.gamma_url.is_empty() { acts = acts.push(button(text("Mở trên Gamma").size(12.5).font(SEMI).wrapping(Wrapping::None)).padding([5, 11]).style(ink_pill).on_press(Msg::Gm(Gm::Open(j.gamma_url.clone())))) }
    if !j.file.is_empty() {
        let kind = if j.file.ends_with(".pdf") { "PDF" } else { "PowerPoint" };
        acts = acts.push(button(text(format!("Mở {kind}")).size(12.5).wrapping(Wrapping::None)).padding([5, 11]).style(small).on_press(Msg::Gm(Gm::OpenFile(j.file.clone()))));
        acts = acts.push(button(text("Hiện trong thư mục").size(12.5).wrapping(Wrapping::None)).padding([5, 11]).style(small).on_press(Msg::Gm(Gm::Show(j.file.clone()))));
    }
    if j.status == "pending" { acts = acts.push(button(text("Huỷ theo dõi").size(12.5).wrapping(Wrapping::None)).padding([5, 11]).style(small).on_press(Msg::Gm(Gm::Cancel(j.id.clone())))) }
    container(column![head, acts.wrap()].spacing(8)).padding([10, 14]).width(Length::Fill).style(panel(bg, 12.0, Some(line))).into()
}

/// Cắt tên dài cho vừa một dòng của thẻ (ước lượng theo bề rộng chữ trung bình).
pub(crate) fn one_line(s: &str, w: f32, size: f32) -> String {
    let max = ((w / (size * 0.56)) as usize).max(6);
    if s.chars().count() <= max { return s.to_string() }
    let cut: String = s.chars().take(max - 1).collect();
    format!("{}…", cut.trim_end())
}

/// Thẻ bộ slide: ảnh bìa 16:9, tên, số trang và lần sửa gần nhất. Rê chuột hiện nút xoá.
fn deck_card<'a>(a: &'a App, d: &'a DeckItem, w: f32, now: u64) -> Element<'a, Msg> {
    let p = pal();
    let h = (w * 9.0 / 16.0).round();
    let hover = a.hover_deck.as_ref() == Some(&d.path);
    let fmt = d.format.and_then(deck::format::find);

    let cover: Element<Msg> = match a.covers.get(&d.path) {
        Some((_, img)) => container(
            image(img.clone()).width(Length::Fill).height(Length::Fill)
                // khổ đứng, băng rôn…: hiện trọn trang thay vì cắt
                .content_fit(if fmt.is_some() { iced::ContentFit::Contain } else { iced::ContentFit::Cover })
                .border_radius(if fmt.is_some() { 0.0 } else { 10.0 }),
        ).padding(if fmt.is_some() { 10 } else { 0 }).into(),
        None => container(match fmt {
            Some(f) => format_shape(f, 40.0, false),
            None => icon(ic::SLIDES, 30.0, p.muted2).into(),
        }).center(Length::Fill).into(),
    };
    let cover = button(cover).width(w).height(h).padding(0).style(move |_, _| {
        let pp = pal();
        button::Style {
            background: Some(pp.surface2.into()),
            border: Border { radius: 10.0.into(), ..Default::default() },
            shadow: if hover { iced::Shadow { color: rgba(0x000000, if pp.dark { 0.5 } else { 0.16 }), offset: iced::Vector::new(0.0, 6.0), blur_radius: 18.0 } } else { iced::Shadow { color: rgba(0x101828, 0.12), offset: iced::Vector::new(0.0, 1.0), blur_radius: 4.0 } },
            ..Default::default()
        }
    });
    let mut over = stack![if d.missing { cover } else { cover.on_press(Msg::Open(d.path.clone())) }];
    let kind = d.badge_label();
    if kind != "HTML" {
        over = over.push(container(
            container(text(kind).size(11).font(SEMI).color(Color::WHITE).wrapping(Wrapping::None)).padding([2, 7]).style(panel(rgba(0x000000, 0.62), 6.0, None)),
        ).width(w).height(h).align_y(Alignment::End).padding(8));
    }
    if hover {
        over = over.push(container(
            button(icon(ic::VEDEL, 15.0, p.ink)).padding(7).style(on_image).on_press(Msg::AskRemove(Some(d.path.clone()))),
        ).width(w).align_x(Alignment::End).padding(8));
    }

    let info: Element<Msg> = if a.confirm_remove.as_ref() == Some(&d.path) {
        row![
            text(if d.own { "Chuyển vào thùng rác?" } else { "Bỏ khỏi danh sách?" }).size(12.5).color(p.danger).wrapping(Wrapping::None).width(Length::Fill),
            button(text("Có").size(12).wrapping(Wrapping::None)).padding([4, 9]).style(small).on_press(Msg::Remove(d.path.clone())),
            button(text("Không").size(12).wrapping(Wrapping::None)).padding([4, 9]).style(small).on_press(Msg::AskRemove(None)),
        ].spacing(5).align_y(Alignment::Center).into()
    } else {
        let count = match fmt {
            Some(f) => format!("{} · {} trang", f.name, d.count),
            None => format!("{} slide", d.count),
        };
        let sub = if d.missing { "Không còn trên máy".to_string() } else if d.at > 0 { format!("{count} · {}", ago(d.at, now)) } else { count };
        column![
            text(one_line(&d.title, w, 14.0)).size(14).font(SEMI).color(if d.missing { p.muted2 } else { p.ink }).wrapping(Wrapping::None),
            text(one_line(&sub, w * 1.12, 12.5)).size(12.5).color(p.muted).wrapping(Wrapping::None),
        ].spacing(2).into()
    };
    let card = column![over, container(info).width(w).height(42).padding([0, 2]).clip(true)].spacing(9).width(w);
    mouse_area(card).on_enter(Msg::HoverDeck(d.path.clone())).on_exit(Msg::LeaveDeck(d.path.clone())).into()
}

fn empty_onboarding<'a>(narrow: bool) -> Element<'a, Msg> {
    let p = pal();
    let step = |num: &'static str, title: &'static str, desc: &'static str| -> Element<'a, Msg> {
        container(
            column![
                row![
                    container(text(num).size(12).font(BOLD).color(p.acc)).center(24).style(panel(p.acc_soft, 12.0, None)),
                    text(title).size(14).font(SEMI).color(p.ink),
                ].spacing(7).align_y(Alignment::Center),
                text(desc).size(13).color(p.muted),
            ].spacing(8),
        )
        .width(Length::Fill)
        .padding([16, 18])
        .style(panel(p.surface, 12.0, Some(p.line)))
        .into()
    };
    let s1 = step("1", "Gõ ý tưởng cho AI", "Mô tả nội dung bạn cần trình bày ở ô trên.");
    let s2 = step("2", "Mở file có sẵn", "Kéo thả HTML, ZIP, PPTX vào đây hoặc bấm Mở file.");
    let s3 = step("3", "Bắt đầu từ mẫu", "Bấm Tạo mới để chọn một bố cục dựng sẵn.");
    if narrow {
        column![s1, s2, s3].spacing(10).into()
    } else {
        row![s1, s2, s3].spacing(CARD_GAP).into()
    }
}

fn filter_tab<'a>(a: &App, label: &'static str, f: HomeFilter) -> Element<'a, Msg> {
    let p = pal();
    let on = a.home_filter == f;
    button(text(label).size(13).font(if on { SEMI } else { MEDIUM }).color(if on { p.ink } else { p.muted }).wrapping(Wrapping::None))
        .padding([6, 11])
        .style(if on { rail_on } else { flat })
        .on_press(Msg::HomeFilter(f))
        .into()
}

/// Popup "Tạo mới": tạo từ ảnh/trang web, bộ trống, slide mẫu và các mẫu dựng sẵn.
pub fn create_layer(a: &App) -> Option<Element<'_, Msg>> {
    if !a.home_new { return None }
    let p = pal();
    const GAP: f32 = 4.0;
    const PAD: f32 = 12.0;
    let w = (a.size.width - 80.0).clamp(300.0, 640.0) - PAD * 2.0;
    let cw = ((w - GAP) / 2.0).floor();
    let go = |m: Msg| Msg::HomeGo(Box::new(m));
    let hd = |t: &'static str| container(text(t).size(12).font(SEMI).color(p.muted).wrapping(Wrapping::None)).padding([0, 10]);
    let tile = |lead: Element<'static, Msg>, title: String, desc: String, m: Msg| -> Element<'static, Msg> {
        button(row![
            lead,
            column![
                text(title).size(13.5).font(MEDIUM).color(p.ink).wrapping(Wrapping::None),
                text(desc).size(12).color(p.muted).wrapping(Wrapping::None),
            ].spacing(1).width(Length::Fill),
        ].spacing(12).align_y(Alignment::Center))
        .width(cw).padding([8, 10]).clip(true).style(create_tile).on_press(m).into()
    };
    let ico = |src: &'static str| -> Element<'static, Msg> { container(icon(src, 18.0, p.ink)).width(48).height(34).center_x(48).center_y(34).style(panel(tint(0.055), 6.0, None)).into() };

    let head = container(row![
        text("Tạo mới").size(16).font(SEMI).color(p.ink).width(Length::Fill),
        button(icon(ic::WCLOSE, 11.0, p.ico)).padding(8).style(flat).on_press(Msg::HomeNew),
    ].align_y(Alignment::Center)).padding(Padding { top: 12.0, right: 12.0, bottom: 8.0, left: 22.0 });
    let mut col = Column::new().spacing(14).width(w);

    if !a.gm.selected {
        use crate::clonemode::{CloneMode, ALL};
        let mut r = Row::new().spacing(GAP);
        for m in ALL {
            let src = match m { CloneMode::Image => ic::BIMAGE, CloneMode::Web => ic::GLOBE, CloneMode::Style => ic::PALETTE, CloneMode::WebContent => ic::BTEXT };
            r = r.push(tile(ico(src), m.label().into(), m.desc().into(), Msg::HomeClone(m)));
        }
        col = col.push(column![hd("Từ ảnh hoặc trang web"), r.wrap().vertical_spacing(GAP)].spacing(6));
    }

    let blank = if a.format.is_slides() { "Bộ slide trống".to_string() } else { format!("{} trống", a.format.name) };
    let quick = row![
        tile(ico(ic::BADDSLIDE), blank, "Bắt đầu từ trang trắng".into(), go(Msg::NewBlank(a.format.id))),
        tile(ico(ic::BGRID), "Bộ 20 slide mẫu".into(), "Đủ kiểu trang để chọn và sửa".into(), go(Msg::Mau(crate::mauctl::Mau::NewDeck))),
    ].spacing(GAP);
    col = col.push(column![hd("Tự làm"), quick.wrap().vertical_spacing(GAP)].spacing(6));

    if a.format.is_slides() {
        let mut cards = Row::new().spacing(GAP);
        // "Bộ trống" đã có ô riêng ở trên
        for t in deck::templates::TEMPLATES.iter().filter(|t| t.id != "bo-trong") {
            let acc = rgb(u32::from_str_radix(t.accent_hex.trim_start_matches('#'), 16).unwrap_or(0x2563eb));
            // trang bìa thu nhỏ theo màu của mẫu
            let line = |lw: f32, lh: f32, o: f32| container(Space::new()).width(lw).height(lh).style(panel(rgba(0xffffff, o), 1.0, None));
            let mini = container(column![line(22.0, 3.0, 0.95), line(30.0, 2.0, 0.55), line(16.0, 2.0, 0.55)].spacing(3))
                .width(48).height(34).padding([0, 7]).align_y(Alignment::Center).style(panel(acc, 5.0, None)).into();
            cards = cards.push(tile(mini, t.name.into(), format!("{} slide", t.slide_count), go(Msg::CreateFromTemplate(t.id))));
        }
        let mut kits = Row::new().spacing(4).align_y(Alignment::Center);
        if !a.vault.installed_kits.is_empty() {
            let kit = |label: String, on: bool, id: Option<String>| button(text(label).size(12.5).font(if on { SEMI } else { MEDIUM }).color(if on { p.ink } else { p.muted }).wrapping(Wrapping::None))
                .padding([3, 9]).style(if on { rail_on } else { flat }).on_press(Msg::PickTemplateBrand(id));
            kits = kits.push(text("Màu:").size(12.5).color(p.muted)).push(kit("Mặc định".into(), a.selected_brand_kit.is_none(), None));
            for bk in a.vault.installed_kits.iter().take(4) {
                kits = kits.push(kit(bk.manifest.name.clone(), a.selected_brand_kit.as_deref() == Some(bk.manifest.id.as_str()), Some(bk.manifest.id.clone())));
            }
        }
        col = col.push(column![
            row![hd("Từ mẫu dựng sẵn"), Space::new().width(Length::Fill), kits].align_y(Alignment::Center),
            cards.wrap().vertical_spacing(GAP),
        ].spacing(8));
    }

    if a.spec_open {
        col = col.push(column![
            text("Hỗ trợ thư mục/ZIP có deck.json hoặc assets/config.js, PowerPoint (.pptx, .ppt, .odp), và mọi file .html / .zip do AI bên ngoài tạo.").size(12.5).color(p.muted),
            container(text(SPEC).size(12).font(iced::Font::MONOSPACE).color(p.ink)).padding(10).width(Length::Fill).style(panel(p.surface2, 8.0, Some(p.line))),
        ].spacing(6));
    }

    let link = |t: &'static str, m: Msg| button(text(t).size(13).font(MEDIUM).wrapping(Wrapping::None)).padding([6, 10]).style(flat_muted).on_press(m);
    let foot = container(row![
        link("Mở file…", go(Msg::PickFile)),
        link("Mở thư mục…", go(Msg::PickFolder)),
        Space::new().width(Length::Fill),
        link(if a.spec_open { "Ẩn cấu trúc gói" } else { "Cấu trúc gói slide" }, Msg::SpecToggle),
    ].spacing(2).align_y(Alignment::Center)).width(Length::Fill).padding([7, 12]);
    let body = crate::ui::style::scroll(container(col).padding(Padding { top: 4.0, right: PAD, bottom: 8.0, left: PAD }))
        .direction(scrollable::Direction::Vertical(scrollable::Scrollbar::new().width(6).scroller_width(6)));
    let max_body = (a.size.height - 48.0 - 90.0).max(200.0);
    let boxed = container(column![head, container(body).max_height(max_body), foot].width(w + PAD * 2.0))
        .padding(1).style(dialog);
    let scrim = mouse_area(container(Space::new()).width(Length::Fill).height(Length::Fill).style(fill(p.scrim))).on_press(Msg::HomeNew);
    Some(iced::widget::opaque(stack![scrim, container(iced::widget::opaque(boxed)).center(Length::Fill)]))
}

/// Ô chọn phẳng: chỉ sáng nền khi rê, đậm hơn khi nhấn.
pub(crate) fn create_tile(_t: &iced::Theme, s: button::Status) -> button::Style {
    let p = pal();
    let bg = match s { button::Status::Hovered => Some(p.hov), button::Status::Pressed => Some(p.sel), _ => None };
    button::Style { background: bg.map(Into::into), text_color: p.ink, border: Border { radius: 8.0.into(), ..Default::default() }, ..Default::default() }
}

/// Khung hộp thoại kiểu cửa sổ hệ thống: bo vừa, viền mảnh, bóng sâu.
pub(crate) fn dialog(_t: &iced::Theme) -> container::Style {
    let p = pal();
    container::Style {
        background: Some(p.surface.into()),
        border: Border { color: p.line2, width: if p.dark { 1.0 } else { 0.0 }, radius: 12.0.into() },
        shadow: iced::Shadow { color: rgba(0x000000, if p.dark { 0.55 } else { 0.24 }), offset: iced::Vector::new(0.0, 18.0), blur_radius: 48.0 },
        ..Default::default()
    }
}

/// Bỏ dấu tiếng Việt và viết thường, để gõ "luc day" vẫn ra "Lực đẩy".
fn plain(s: &str) -> String {
    s.to_lowercase().chars().filter_map(|c| Some(match c {
        'à'..='ã' | 'ă' | 'ạ'..='ặ' => 'a',
        'è'..='ê' | 'ẹ'..='ệ' => 'e',
        'ì' | 'í' | 'ĩ' | 'ỉ' | 'ị' => 'i',
        'ò'..='õ' | 'ơ' | 'ọ'..='ợ' => 'o',
        'ù' | 'ú' | 'ũ' | 'ư' | 'ụ'..='ự' => 'u',
        'ý' | 'ỳ'..='ỹ' => 'y',
        'đ' => 'd',
        // dấu tổ hợp rời (chữ gõ kiểu NFD)
        '\u{300}'..='\u{36f}' => return None,
        c => c,
    })).collect()
}

pub(crate) fn matches(title: &str, query: &str) -> bool {
    let t = plain(title);
    plain(query).split_whitespace().all(|w| t.contains(w))
}

/// Các bộ slide khớp bộ lọc và ô tìm kiếm, theo đúng thứ tự hiển thị.
pub(crate) fn found(a: &App) -> Vec<&DeckItem> {
    a.library.iter().filter(|d| {
        // bộ lọc chỉ có ở trang Dự án
        (a.page == Page::Start || match a.home_filter { HomeFilter::All => true, HomeFilter::Own => d.own, HomeFilter::Recent => !d.own }) && matches(&d.title, &a.home_search)
    }).collect()
}

/// Đầu trang Dự án: tiêu đề, tab Thiết kế / Video và bộ lọc.
fn projects_head(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let videos = a.page == Page::Videos;
    let tab = |label: &'static str, n: usize, on: bool, page: Page| -> Element<'static, Msg> {
        let t = row![
            text(label).size(14).font(if on { SEMI } else { MEDIUM }).color(if on { p.ink } else { p.muted }).wrapping(Wrapping::None),
            text(n.to_string()).size(12.5).color(p.muted2),
        ].spacing(6).align_y(Alignment::Center);
        // vạch dưới tab đang chọn, đè lên nét ngang của cả hàng
        let line = container(Space::new()).width(Length::Fill).height(2).style(fill(if on { p.ink } else { Color::TRANSPARENT }));
        container(column![button(t).padding([6, 2]).style(tab_btn).on_press(Msg::Page(page)), line].spacing(3).width(Length::Shrink)).into()
    };
    let mut bar = row![
        tab("Thiết kế", a.library.len(), !videos, Page::Slides),
        tab("Video", a.videos.len(), videos, Page::Videos),
        Space::new().width(Length::Fill),
    ].spacing(20).align_y(Alignment::Center);
    if !videos {
        bar = bar.push(row![filter_tab(a, "Tất cả", HomeFilter::All), filter_tab(a, "Tự tạo", HomeFilter::Own), filter_tab(a, "Mở từ máy", HomeFilter::Recent)].spacing(2));
    }
    column![
        row![
            text("Dự án").size(22).font(SEMI).color(p.ink).width(Length::Fill),
            // trang trống đã có nút lớn ở giữa
            if videos && a.videos.is_empty() {
                button(Space::new().height(17)).padding([7, 0]).style(flat)
            } else if videos {
                button(text("Tạo video").size(13).font(SEMI).wrapping(Wrapping::None)).padding([7, 14]).style(solid).on_press(Msg::Video(crate::videoctl::VideoMsg::OpenCreate))
            } else {
                button(text("Mở file").size(13).font(MEDIUM).color(p.ink).wrapping(Wrapping::None)).padding([7, 13]).style(outline).on_press(Msg::PickFile)
            },
        ].align_y(Alignment::Center),
        column![bar, container(Space::new()).width(Length::Fill).height(1).style(fill(p.line))],
    ].spacing(10).into()
}

fn tab_btn(_t: &iced::Theme, _s: button::Status) -> button::Style { button::Style { text_color: pal().ink, ..Default::default() } }

/// Lưới thiết kế. Trang chủ: "Gần đây", tối đa hai hàng. Trang Dự án (`full_page`): đủ tab và bộ lọc.
fn library_section(a: &App, w: f32, full_page: bool) -> Element<'_, Msg> {
    let p = pal();
    let mut list = found(a);
    let searching = !a.home_search.trim().is_empty();
    let head: Element<Msg> = if full_page { projects_head(a) } else {
        let name = if searching { format!("{} kết quả", list.len()) } else { "Gần đây".to_string() };
        let mut r = row![text(name).size(17).font(SEMI).color(p.ink).wrapping(Wrapping::None).width(Length::Fill)].spacing(8).align_y(Alignment::Center);
        if !searching && !a.library.is_empty() {
            r = r.push(button(text("Xem tất cả").size(13).font(MEDIUM).wrapping(Wrapping::None)).padding([7, 11]).style(flat_muted).on_press(Msg::Page(Page::Slides)));
        }
        r.push(button(text("Mở file").size(13).font(MEDIUM).color(p.ink).wrapping(Wrapping::None)).padding([7, 13]).style(outline).on_press(Msg::PickFile)).into()
    };
    if !full_page && !searching { list.truncate(grid(w - GRID_PAD).0.max(2) * 2) }

    let mut inner = Column::new().spacing(CARD_GAP).padding(Padding { top: 2.0, right: GRID_PAD, bottom: 16.0, left: 0.0 });
    if a.library.is_empty() {
        inner = inner.push(empty_onboarding(w < 780.0));
    } else if list.is_empty() {
        inner = inner.push(container(column![
            text(if searching { "Không tìm thấy thiết kế nào." } else { "Chưa có thiết kế nào ở mục này." }).size(14).color(p.muted),
            if searching {
                button(text("Xoá tìm kiếm").size(13).font(MEDIUM).wrapping(Wrapping::None)).padding([6, 12]).style(outline).on_press(Msg::HomeSearch(String::new()))
            } else {
                button(text("Xem tất cả").size(13).font(MEDIUM).wrapping(Wrapping::None)).padding([6, 12]).style(outline).on_press(Msg::HomeFilter(HomeFilter::All))
            },
        ].spacing(10).align_x(Alignment::Center)).center_x(Length::Fill).padding(40));
    } else {
        let (n, cw) = grid(w - GRID_PAD);
        let now = now_ms();
        for r in list.chunks(n) {
            inner = inner.push(Row::with_children(r.iter().map(|d| deck_card(a, d, cw, now))).spacing(CARD_GAP));
        }
    }
    let head = container(head).padding(Padding { right: GRID_PAD, ..Padding::ZERO });
    column![head, crate::ui::style::scroll(inner).direction(scrollable::Direction::Vertical(scrollable::Scrollbar::new().width(6).scroller_width(6))).width(Length::Fill).height(Length::Fill)].spacing(14).height(Length::Fill).into()
}

fn home(a: &App, m: HomeMetrics) -> Element<'_, Msg> {
    let p = pal();
    let mut col = Column::new().spacing(m.gap).height(Length::Fill);
    if let Some(e) = &a.error {
        col = col.push(
            container(text(e.clone()).size(12.5).color(p.danger))
                .padding([8, 12])
                .width(Length::Fill)
                .style(panel(p.danger_bg, 9.0, Some(p.danger_line))),
        );
    }
    // đang tìm: nhường cả trang cho kết quả
    if !a.home_search.trim().is_empty() { return col.push(library_section(a, m.inner_w, false)).into() }
    let head = if a.gm.selected || a.format.is_slides() {
        "Bạn muốn trình bày về điều gì?".to_string()
    } else if a.maket_on() {
        "Sự kiện của bạn là gì?".to_string()
    } else {
        format!("{} về điều gì?", a.format.name)
    };
    col = col.push(container(text(head).size(if m.compact_v { 24.0 } else { 34.0 }).font(SEMI).color(p.ink)).center_x(Length::Fill).center_y(m.hero_h));
    if m.kind_h > 0.0 { col = col.push(container(kinds(a, m.ai_w)).center_x(Length::Fill).center_y(m.kind_h)) }
    col = col.push(container(container(ai_box(a, m.ed_h)).width(m.ai_w)).center_x(Length::Fill));
    col = col.push(Space::new().height(if m.compact_v { 6.0 } else { 18.0 }));
    // maket: chỗ của thư viện nhường cho lưới mẫu (thư viện vẫn ở trang Slides)
    if a.maket_on() { return col.push(makets(a, m.inner_w)).into() }
    col.push(library_section(a, m.inner_w, false)).into()
}

fn duration(s: f64) -> String { let s = s.round() as u64; format!("{}:{:02}", s / 60, s % 60) }
fn mb(b: u64) -> String { format!("{:.1} MB", b as f64 / 1_048_576.0) }
fn date(ms: u64) -> String { let w = when(ms); let d = w.split(' ').nth(1).unwrap_or(""); let p: Vec<&str> = d.split('/').collect(); if p.len() == 3 { format!("{}/{}/20{}", p[0], p[1], p[2]) } else { d.to_string() } }

fn video_card<'a>(a: &'a App, v: &'a VideoItem, cw: f32) -> Element<'a, Msg> {
    let p = pal();
    let ph = (cw * 9.0 / 16.0).round();
    let poster: Element<Msg> = if v.has_poster {
        image(image::Handle::from_path(v.dir.join("poster.jpg"))).width(Length::Fill).height(ph).content_fit(iced::ContentFit::Cover).into()
    } else { container(Space::new()).width(Length::Fill).height(ph).style(fill(rgb(0x1f2937))).into() };
    let mut over = stack![poster];
    if v.status == "done" {
        over = over.push(container(container(text("▶").size(16).color(Color::WHITE)).center(52).style(panel(rgba(0x000000, 0.45), 26.0, None))).center(Length::Fill));
        over = over.push(container(container(text(duration(v.duration)).size(12).font(SEMI).color(Color::WHITE)).padding([2, 6]).style(panel(rgba(0x000000, 0.75), 4.0, None))).width(Length::Fill).height(ph).align_x(Alignment::End).align_y(Alignment::End).padding(8));
    }
    let poster = mouse_area(container(over).height(ph).clip(true)).on_press(if v.status == "done" { Msg::VideoOpen(v.dir.join("video.mp4")) } else { Msg::Ignore });
    let meta = format!("{} · {} slide · {} · từ “{}”", date(v.created_at), v.count, mb(v.bytes), v.deck_title);
    let status: Element<Msg> = match v.status.as_str() {
        "done" => row![
            button(text("Tải về").size(13).wrapping(Wrapping::None)).padding([5, 12]).style(small).on_press(Msg::VideoSave(v.dir.clone(), v.title.clone())),
            button(text("Chỉnh sửa").size(13).wrapping(Wrapping::None)).padding([5, 12]).style(small).on_press(Msg::Video(crate::videoctl::VideoMsg::OpenEdit(v.id.clone()))),
            Space::new().width(Length::Fill),
            if a.confirm_video.as_ref() == Some(&v.dir) {
                button(text("Bấm lần nữa để xoá").size(13).color(p.danger).wrapping(Wrapping::None)).padding([5, 12]).style(small).on_press(Msg::VideoRemove(v.dir.clone()))
            } else {
                button(text("Xoá").size(13).wrapping(Wrapping::None)).padding([5, 12]).style(small).on_press(Msg::VideoRemove(v.dir.clone()))
            },
        ].spacing(6).into(),
        "error" => column![
            text(if v.error.is_empty() { "Lỗi khi làm video".to_string() } else { v.error.clone() }).size(12).color(p.danger),
            row![
                button(text("Làm lại").size(12.5).wrapping(Wrapping::None)).padding([4, 10]).style(small).on_press(Msg::Video(crate::videoctl::VideoMsg::Retry(v.id.clone()))),
                button(text("Chỉnh sửa").size(12.5).wrapping(Wrapping::None)).padding([4, 10]).style(small).on_press(Msg::Video(crate::videoctl::VideoMsg::OpenEdit(v.id.clone()))),
                Space::new().width(Length::Fill),
                button(text("Xoá").size(12.5).wrapping(Wrapping::None)).padding([4, 10]).style(small).on_press(Msg::VideoRemove(v.dir.clone())),
            ].spacing(6),
        ].spacing(5).into(),
        s => row![
            text(format!("{} · {:.0}%", if s == "wait" { "Đang chờ" } else if s == "draft" { "Bản nháp" } else { "Đang làm" }, v.progress * 100.0)).size(12).color(p.muted2).width(Length::Fill),
            button(text("Dừng").size(12).wrapping(Wrapping::None)).padding([4, 10]).style(small).on_press(Msg::Video(crate::videoctl::VideoMsg::Cancel(v.id.clone()))),
        ].spacing(6).align_y(Alignment::Center).into(),
    };
    container(column![
        poster,
        column![text(v.title.clone()).size(14).font(SEMI).color(p.ink), text(meta).size(12).color(p.muted2).wrapping(Wrapping::None), Space::new().height(6), status].spacing(4).padding([12, 12]),
    ]).width(cw).clip(true).style(panel(p.surface, 12.0, Some(p.line))).into()
}

fn videos(a: &App, w: f32) -> Element<'_, Msg> {
    let p = pal();
    let list: Vec<&VideoItem> = a.videos.iter().filter(|v| matches(&v.title, &a.home_search)).collect();
    let head = container(projects_head(a)).padding(Padding { right: GRID_PAD, ..Padding::ZERO });
    let body: Element<Msg> = if a.videos.is_empty() {
        container(column![
            icon(ic::VIDEOS, 32.0, p.muted2),
            text("Chưa có video").size(15).font(SEMI).color(p.ink),
            text("Biến bộ slide thành video có giọng đọc và phụ đề.").size(13).color(p.muted),
            button(text("Tạo video").size(13).font(SEMI).wrapping(Wrapping::None)).padding([8, 16]).style(solid).on_press(Msg::Video(crate::videoctl::VideoMsg::OpenCreate)),
        ].spacing(10).align_x(Alignment::Center)).center_x(Length::Fill).padding(56).into()
    } else if list.is_empty() {
        container(text("Không tìm thấy video nào.").size(14).color(p.muted)).center_x(Length::Fill).padding(40).into()
    } else {
        let avail = w - 14.0;
        let cols = (((avail + 18.0) / (270.0 + 18.0)).floor() as usize).max(1);
        let mut grid = Column::new().spacing(18).padding(Padding { top: 2.0, right: 14.0, bottom: 12.0, left: 0.0 });
        for ch in list.chunks(cols) {
            let mut r = Row::new().spacing(18);
            let cw = ((avail - 18.0 * (cols as f32 - 1.0)) / cols as f32).floor();
            for v in ch { r = r.push(video_card(a, v, cw)); }
            grid = grid.push(r);
        }
        container(crate::ui::style::scroll(grid).height(Length::Fill)).width(Length::Fill).height(Length::Fill).into()
    };
    column![head, body].spacing(14).height(Length::Fill).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_fits_width() {
        for w in [200.0, 320.0, 480.0, 700.0, 960.0, 1108.0, 1400.0] {
            let (n, cw) = grid(w);
            assert!((1..=4).contains(&n));
            assert!(cw * n as f32 + CARD_GAP * (n - 1) as f32 <= w, "tràn ở {w}");
        }
        assert_eq!(grid(1108.0).0, 4);
        assert_eq!(grid(320.0).0, 1);
    }

    #[test]
    fn search_ignores_accents() {
        assert!(matches("Lực đẩy Ác-si-mét", "luc day"));
        assert!(matches("Lực đẩy Ác-si-mét", "ÁC-SI"));
        assert!(matches("Giới thiệu về AI", "ai gioi"));
        assert!(matches("Nghề MC", ""));
        assert!(!matches("Nghề MC", "toan"));
        assert_eq!(plain("ẮẰẲẴẶÂẦẨẪẬẤỀẾỂỄỆÊỐỒỔỖỘỚỜỞỠỢỨỪỬỮỰỲÝỶỸỴĐ"), "aaaaaaaaaaaeeeeeeoooooooooouuuuuyyyyyd");
    }

    #[test]
    fn long_titles_are_shortened() {
        assert_eq!(one_line("Ngắn", 260.0, 14.0), "Ngắn");
        let t = one_line(&"Hội nghị tổng kết ".repeat(8), 260.0, 14.0);
        assert!(t.ends_with('…') && t.chars().count() <= 33);
    }
}
