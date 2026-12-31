//! Trang chủ (1-Viewport không cuộn ngoài, thích ứng màn hình dọc/ngang), thư viện Slides & Videos.

use super::icons as ic;
use super::style::*;
use crate::app::{App, HomeFilter, Msg, Page};
use crate::layout::HEADER;
use crate::library::{when, DeckItem, VideoItem};
use iced::widget::{button, column, container, image, mouse_area, row, scrollable, stack, text, text_editor, text_input, Column, Row, Space};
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
    pub avail_w: f32,
    pub avail_h: f32,
    pub compact_v: bool,
    pub narrow: bool,
    pub left: f32,
    pub inner_w: f32,
}

pub(crate) fn home_metrics(a: &App) -> HomeMetrics {
    let rw = a.rail_w.clamp(crate::layout::RAIL_MIN, crate::layout::RAIL_MAX);
    let content_x = if a.rail_right { 0.0 } else { rw };
    let content_w = (a.size.width - rw).max(320.0);
    let avail_w = (a.size.width - rw - 40.0).max(320.0);
    let avail_h = (a.size.height - HEADER).max(400.0);
    let pad_v = if avail_h < 700.0 { 12.0 } else { 18.0 };
    let pad_h = if avail_w < 760.0 { 14.0 } else { 24.0 };
    let maxw = if a.page == Page::Videos { 1040.0 } else { 980.0 };
    let box_avail = (content_w - 2.0 * pad_h).max(200.0);
    let inner_w = box_avail.min(maxw);
    let left = content_x + pad_h + (box_avail - inner_w) / 2.0;
    HomeMetrics {
        pad_v,
        pad_h,
        avail_w,
        avail_h,
        compact_v: avail_h < 700.0,
        narrow: avail_w < 840.0,
        left,
        inner_w,
    }
}

pub fn view(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let m = home_metrics(a);
    let maxw = if a.page == Page::Videos { 1040.0 } else { 980.0 };

    let inner: Element<Msg> = match a.page {
        Page::Videos => videos(a),
        Page::Slides => slides_library_page(a, m.avail_w),
        _ => home(a, m.avail_w, m.avail_h),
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
    .style(fill(p.bg))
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
        return button(r).padding([5, 8]).style(flat).on_press(Msg::Menu(Some(crate::app::Menu::Ai))).into();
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
    button(r).padding([5, 8]).style(flat).on_press(Msg::Menu(Some(crate::app::Menu::Ai))).into()
}

/// Hình chữ nhật thu nhỏ đúng tỉ lệ khổ (cạnh dài `max` px).
fn format_shape(f: &deck::format::Format, max: f32, on: bool) -> Element<'static, Msg> {
    let p = pal();
    let (w, h) = (f.w as f32, f.h as f32);
    let (sw, sh) = if w >= h { (max, (max * h / w).max(8.0)) } else { ((max * w / h).max(8.0), max) };
    let c = if on { p.blue } else { p.muted2 };
    container(Space::new().width(sw).height(sh)).style(panel(if on { p.blue_soft } else { p.surface2 }, 3.0, Some(c))).into()
}

/// Nút chọn khổ nhỏ trên thanh khung chat.
fn format_chip(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let f = a.format;
    let r = row![
        container(format_shape(f, 15.0, false)).center(17),
        text(f.name).size(13.5).font(SEMI).color(p.ink).wrapping(Wrapping::None),
        icon(ic::CHEV, 14.0, p.ico),
    ].spacing(6).align_y(Alignment::Center);
    button(r).padding([5, 8]).style(flat).on_press(Msg::FormatMenu(!a.format_open)).into()
}

/// Bảng chọn khổ gọn, mở ngay trong khung chat.
fn format_panel(a: &App) -> Element<'_, Msg> {
    use deck::format::{Group, FORMATS};
    let p = pal();
    let mut out = column![].spacing(5);
    for g in Group::ALL {
        let mut pills = Row::new().spacing(5);
        for f in FORMATS.iter().filter(|f| f.group == g) {
            let on = a.format.id == f.id;
            let r = row![
                container(format_shape(f, 13.0, on)).center(15),
                text(f.name).size(12.5).font(if on { SEMI } else { MEDIUM }).color(p.ink).wrapping(Wrapping::None),
            ].spacing(5).align_y(Alignment::Center);
            pills = pills.push(button(r).padding([4, 9]).style(format_tile(on)).on_press(Msg::Format(f.id)));
        }
        out = out.push(row![
            container(text(g.name()).size(11.5).font(SEMI).color(p.muted2).wrapping(Wrapping::None)).width(88).padding([4, 0]),
            pills.wrap().vertical_spacing(5),
        ].spacing(6));
    }
    container(out).padding([6, 8]).into()
}

fn ai_box(a: &App, compact_v: bool) -> Element<'_, Msg> {
    use deck::format::Group;
    let p = pal();
    let ph = match (a.gm.selected, a.clone_mode) {
        (false, Some(m)) => m.placeholder(),
        (false, None) => match a.format.group {
            Group::Present => "Vd: Làm 10 slide giới thiệu ứng dụng ghi chú cuộc họp cho ban giám đốc, tông xanh đậm, giọng trang trọng…",
            Group::Print => "Vd: Poster ngày hội đọc sách 21/4 ở thư viện trường, tông cam ấm, có lịch hoạt động và mã QR đăng ký…",
            Group::Social => "Vd: Bài đăng giới thiệu món trà sữa mới của quán, giảm 20% tuần này, phong cách trẻ trung…",
            Group::Banner => "Vd: Ảnh bìa fanpage cho tiệm hoa, tông hồng pastel, khẩu hiệu “Gửi yêu thương mỗi ngày”…",
            Group::Outdoor => "Gõ một câu là đủ. Vd: Chào mừng đoàn Sở Giáo dục về thăm trường THPT Nguyễn Trãi, 15/1/2027, tông xanh…",
            Group::Web => "Vd: Trang giới thiệu quán cà phê sân vườn ở Đà Lạt: menu nổi bật, giờ mở cửa, bản đồ, nút gọi đặt bàn…",
        },
        _ => "Vd: Làm 10 slide giới thiệu ứng dụng ghi chú cuộc họp cho ban giám đốc, tông xanh đậm, giọng trang trọng…",
    };
    let ed_h = if compact_v { 56.0 } else { 68.0 };
    let editor = text_editor(&a.ai_text)
        .placeholder(ph)
        .on_action(Msg::AiEdit)
        .size(14.5)
        .padding([8, 12])
        .height(ed_h)
        .style(editor_plain);

    let mut files = Row::new().spacing(6);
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
    let go_label = if busy { if mk { "Đang tạo…" } else { "Gamma đang tạo…" }.to_string() } else if a.gm.selected || a.format.is_slides() { "Tạo slide".into() } else { format!("Tạo {}", a.format.name.to_lowercase()) };
    let go = button(text(go_label).size(13.5).font(SEMI).color(p.on_acc).wrapping(Wrapping::None)).padding([7, 16]).style(ink_pill);
    let go = if busy { go } else { go.on_press(Msg::AiGo) };

    let mut left_tools = Row::new().spacing(4).align_y(Alignment::Center);
    if !a.gm.selected {
        left_tools = left_tools.push(
            button(row![icon(ic::AICLIP, 15.0, p.ico), text("Đính kèm").size(13).color(p.ico).wrapping(Wrapping::None)].spacing(5).align_y(Alignment::Center))
                .padding([5, 8]).style(flat_muted).on_press(Msg::AiAttach),
        );
        let skill_lbl = if a.ai.picked_skills.is_empty() { "Kỹ năng".into() } else { format!("Kỹ năng ({})", a.ai.picked_skills.len()) };
        let has_skills = !a.ai.picked_skills.is_empty();
        left_tools = left_tools.push(
            button(text(skill_lbl).size(13).font(if has_skills { SEMI } else { MEDIUM }).color(if has_skills { p.acc } else { p.ico }).wrapping(Wrapping::None))
                .padding([5, 8]).style(flat_muted).on_press(Msg::Skill(crate::ui::skills::SkillMsg::Open)),
        );
    }
    left_tools = left_tools.push(picker);
    if !a.gm.selected {
        left_tools = left_tools.push(format_chip(a));
    }
    let bar = row![left_tools.wrap().vertical_spacing(4), Space::new().width(Length::Fill), go]
        .spacing(8)
        .align_y(Alignment::Center);

    let mut col = column![editor];
    if !a.gm.selected {
        if let Some(q) = crate::ui::ai::slash_query(&a.ai_text.text()) {
            col = col.push(crate::ui::ai::slash_popup(a, q, false));
        }
    }
    if (!a.ai_files.is_empty() || !a.ai.picked_skills.is_empty()) && !a.gm.selected {
        col = col.push(container(files.wrap().vertical_spacing(5)).padding([0, 8]));
    }
    let mut col = col.push(bar);
    if a.format_open && !a.gm.selected {
        col = col.push(container(Space::new()).height(1).width(Length::Fill).style(fill(p.line))).push(format_panel(a));
    }

    let boxed: Element<Msg> = container(col.spacing(4)).padding([6, 8]).style(card()).into();
    let mut out = column![].spacing(8);
    if a.gm.selected {
        out = out.push(boxed);
    } else {
        let mut chips = Row::new().spacing(6).align_y(Alignment::Center);
        for m in crate::clonemode::ALL {
            let on = a.clone_mode == Some(m);
            let label = text(m.label()).size(12.5).font(if on { SEMI } else { MEDIUM }).wrapping(Wrapping::None);
            chips = chips.push(button(label).padding([4, 12]).style(if on { ink_pill } else { chip }).on_press(Msg::CloneMode(Some(m))));
        }
        out = out.push(column![boxed, chips.wrap().vertical_spacing(5)].spacing(7));
    }
    if let Some(e) = &a.ai.home_err {
        out = out.push(container(text(e.clone()).size(12.5).color(p.danger)).padding([7, 10]).width(Length::Fill).style(panel(p.danger_bg, 9.0, Some(p.danger_line))));
    }
    if let (true, Some(j)) = (a.gm.selected, &a.gm.job) {
        out = out.push(gamma_job(j));
    }
    out.into()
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
fn makets(a: &App) -> Element<'_, Msg> {
    use crate::maketctl::Mk;
    use ai::maket::{dang, loai_ten, Dang};
    let p = pal();
    let k = &a.maket;
    let list = a.maket_list();
    let ratio = a.format.w as f32 / a.format.h as f32;
    let (w, rows) = match dang(a.format) { Some(Dang::Ngang) => (296.0, 9), Some(Dang::Doc) => (94.0, 8), _ => (170.0, 10) };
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
    container(scrollable(container(out).width(Length::Fill).padding(Padding { top: 10.0, right: 16.0, bottom: 10.0, left: 12.0 })).height(Length::Fill))
        .width(Length::Fill).height(Length::Fill).padding(1).clip(true)
        .style(panel(p.surface, 14.0, Some(p.line)))
        .into()
}

/// Thanh Dock mở file, mở thư mục, xem mẫu & tạo trống (không bao giờ gãy chữ thành nhiều hàng).
fn import_dock<'a>(a: &'a App, avail_w: f32) -> Element<'a, Msg> {
    let p = pal();
    let hint = row![
        icon(ic::BOPEN, 16.0, p.acc),
        text("Kéo thả .html, .zip, .pptx hoặc thư mục vào đây").size(12.5).color(p.muted),
    ].spacing(7).align_y(Alignment::Center);

    let open_file_btn = button(text("Mở file (.html, .zip, .pptx)").size(12.0).font(SEMI).color(p.blue).wrapping(Wrapping::None))
        .padding([5, 11])
        .style(|_, s| {
            let pp = pal();
            let hov = matches!(s, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(if hov { pp.hov } else { pp.blue_soft }.into()),
                text_color: pp.blue,
                border: Border { color: pp.blue, width: 1.0, radius: 8.0.into() },
                ..Default::default()
            }
        })
        .on_press(Msg::PickFile);

    let blank_label = if a.format.is_slides() {
        "+ Tạo trống".to_string()
    } else {
        format!("+ {} trống", a.format.name)
    };

    let mut btns = Row::new().spacing(6).align_y(Alignment::Center);
    btns = btns.push(open_file_btn);
    btns = btns.push(
        button(text("Mở thư mục").size(12.0).font(MEDIUM).color(p.ink).wrapping(Wrapping::None))
            .padding([5, 10])
            .style(outline)
            .on_press(Msg::PickFolder),
    );
    btns = btns.push(
        button(text("20 slide mẫu").size(12.0).font(MEDIUM).color(p.ink).wrapping(Wrapping::None))
            .padding([5, 10])
            .style(outline)
            .on_press(Msg::Mau(crate::mauctl::Mau::NewDeck)),
    );
    btns = btns.push(
        button(text(blank_label).size(12.0).font(MEDIUM).color(p.ink).wrapping(Wrapping::None))
            .padding([5, 10])
            .style(outline)
            .on_press(Msg::NewBlank(a.format.id)),
    );

    let inner: Element<Msg> = if avail_w >= 920.0 {
        row![hint, Space::new().width(Length::Fill), btns.wrap().vertical_spacing(5)]
            .spacing(10)
            .align_y(Alignment::Center)
            .into()
    } else {
        column![hint, btns.wrap().vertical_spacing(6)].spacing(7).into()
    };

    container(inner)
        .width(Length::Fill)
        .padding([8, 12])
        .style(panel(p.surface, 12.0, Some(p.line)))
        .into()
}

/// Kết quả một lần tạo bằng Gamma (.gmOut).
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

fn deck_row<'a>(a: &'a App, d: &'a DeckItem) -> Element<'a, Msg> {
    let p = pal();
    let label = d.badge_label();
    let (bfg, bbg) = match label {
        "PPTX" => (p.acc, p.acc_soft),
        "ZIP" => (p.ok, p.ok_bg),
        _ => (p.blue, p.blue_soft),
    };
    let badge: Element<Msg> = match d.format.and_then(deck::format::find) {
        Some(f) if !d.zip => container(format_shape(f, 24.0, true)).center_x(42).center_y(26).into(),
        _ => container(text(label).size(10.5).font(BOLD).color(bfg).wrapping(Wrapping::None))
            .center_x(42).center_y(26)
            .style(panel(bbg, 5.0, None))
            .into(),
    };
    let sub = if d.missing {
        "Không còn trên máy".to_string()
    } else if d.at > 0 {
        let src = if d.own { "Thư viện" } else { "Mở gần đây" };
        format!("{src} · Sửa lần cuối {}", when(d.at))
    } else {
        String::new()
    };
    let asking = a.confirm_remove.as_ref() == Some(&d.path);
    let right: Element<Msg> = if asking {
        row![
            text(if d.own { "Vào thùng rác?" } else { "Bỏ khỏi DS?" }).size(12).color(p.danger).wrapping(Wrapping::None),
            button(text("Có").size(12).wrapping(Wrapping::None)).padding([2, 8]).style(small).on_press(Msg::Remove(d.path.clone())),
            button(text("Không").size(12).wrapping(Wrapping::None)).padding([2, 8]).style(small).on_press(Msg::AskRemove(None)),
        ].spacing(5).align_y(Alignment::Center).into()
    } else {
        let count_lbl = match d.format.and_then(deck::format::find) {
            Some(f) => format!("{} · {} trang", f.name, d.count),
            None => format!("{} slide", d.count),
        };
        row![
            text(count_lbl).size(12).color(p.muted2).wrapping(Wrapping::None),
            if a.hover_deck.as_ref() == Some(&d.path) {
                Element::from(button(text("×").size(15).color(p.muted2)).padding([1, 8]).style(flat).on_press(Msg::AskRemove(Some(d.path.clone()))))
            } else { Space::new().width(26).into() },
        ].spacing(6).align_y(Alignment::Center).into()
    };
    let body = row![
        badge,
        column![
            text(d.title.clone()).size(13.5).font(SEMI).color(if d.missing { p.muted2 } else { p.ink }),
            text(sub).size(11.5).color(p.muted2),
        ].spacing(1).width(Length::Fill),
        right,
    ].spacing(12).align_y(Alignment::Center);
    let b = button(body).width(Length::Fill).padding([9, 12]).style(row_item);
    let b: Element<Msg> = if d.missing { b.into() } else { b.on_press(Msg::Open(d.path.clone())).into() };
    mouse_area(b).on_enter(Msg::HoverDeck(Some(d.path.clone()))).on_exit(Msg::HoverDeck(None)).into()
}

fn empty_onboarding<'a>(narrow: bool) -> Element<'a, Msg> {
    let p = pal();
    let step = |num: &'static str, title: &'static str, desc: &'static str, accent: Color| -> Element<'a, Msg> {
        container(
            column![
                row![
                    container(text(num).size(11).font(BOLD).color(Color::WHITE)).center(20).style(panel(accent, 10.0, None)),
                    text(title).size(12.5).font(SEMI).color(p.ink),
                ].spacing(7).align_y(Alignment::Center),
                text(desc).size(11.5).color(p.muted),
            ].spacing(5),
        )
        .width(Length::Fill)
        .padding([10, 12])
        .style(panel(p.surface2, 10.0, Some(p.line)))
        .into()
    };
    let s1 = step("1", "Gõ ý tưởng cho AI", "Tạo bài thuyết trình, poster, trang web trong vài giây.", p.acc);
    let s2 = step("2", "Mở HTML, ZIP, PPTX", "Kéo thả file AI bên ngoài — giữ nguyên phong cách gốc.", p.blue);
    let s3 = step("3", "Mẫu chuẩn 0 token", "Chọn bố cục dựng sẵn, đổi màu Brand Kit 1 chạm.", p.ok);
    if narrow {
        column![s1, s2, s3].spacing(8).padding(12).into()
    } else {
        row![s1, s2, s3].spacing(10).padding(12).into()
    }
}

fn filter_pill<'a>(label: &'static str, on: bool, f: HomeFilter) -> Element<'a, Msg> {
    let p = pal();
    button(text(label).size(11.5).font(if on { SEMI } else { MEDIUM }).color(if on { p.blue } else { p.muted }).wrapping(Wrapping::None))
        .padding([3, 9])
        .style(move |_, s| {
            let pp = pal();
            let hov = matches!(s, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(if on { pp.blue_soft } else if hov { pp.hov } else { pp.surface2 }.into()),
                border: Border { color: if on { pp.blue } else { pp.line2 }, width: 1.0, radius: 999.0.into() },
                text_color: if on { pp.blue } else { pp.muted },
                ..Default::default()
            }
        })
        .on_press(Msg::HomeFilter(f))
        .into()
}

/// Khung "Bộ slide của tôi" cố định đầu, danh sách 1 cột cuộn internal chiếm toàn bộ chiều cao còn lại.
fn library_card<'a>(a: &'a App, avail_w: f32, full_page: bool) -> Element<'a, Msg> {
    let p = pal();
    let narrow = avail_w < 840.0;
    let q = a.home_search.trim().to_lowercase();
    let filtered: Vec<&DeckItem> = a.library.iter().filter(|d| {
        let ok_tab = match a.home_filter {
            HomeFilter::All => true,
            HomeFilter::Own => d.own,
            HomeFilter::Recent => !d.own,
        };
        let ok_q = q.is_empty() || d.title.to_lowercase().contains(&q);
        ok_tab && ok_q
    }).collect();

    let title_grp = row![
        text(if full_page { "Tất cả bộ slide" } else { "Bộ slide của tôi" }).size(13.5).font(BOLD).color(p.ink).wrapping(Wrapping::None),
        container(text(format!("{} bộ", filtered.len())).size(11).font(SEMI).color(p.muted).wrapping(Wrapping::None))
            .padding([2, 8])
            .style(panel(p.surface2, 999.0, None)),
    ].spacing(8).align_y(Alignment::Center);

    let mut controls = Row::new().spacing(5).align_y(Alignment::Center);
    controls = controls.push(
        text_input("Tìm nhanh bộ slide…", &a.home_search)
            .on_input(Msg::HomeSearch)
            .size(12.0)
            .padding([4, 9])
            .width(if narrow { 145.0 } else { 195.0 })
            .style(input),
    );
    controls = controls.push(filter_pill("Tất cả", a.home_filter == HomeFilter::All, HomeFilter::All));
    controls = controls.push(filter_pill("Của tôi", a.home_filter == HomeFilter::Own, HomeFilter::Own));
    controls = controls.push(filter_pill("Gần đây", a.home_filter == HomeFilter::Recent, HomeFilter::Recent));
    controls = controls.push(
        button(text(if a.spec_open { "× Chuẩn gói" } else { "? Chuẩn gói" }).size(11.5).color(if a.spec_open { p.acc } else { p.muted }).wrapping(Wrapping::None))
            .padding([3, 8])
            .style(if a.spec_open { rail_on } else { flat })
            .on_press(Msg::SpecToggle),
    );

    let head: Element<Msg> = if avail_w >= 860.0 {
        row![title_grp, Space::new().width(Length::Fill), controls.wrap().vertical_spacing(5)]
            .spacing(10)
            .align_y(Alignment::Center)
            .into()
    } else {
        column![title_grp, controls.wrap().vertical_spacing(5)].spacing(6).into()
    };

    let mut card_col = Column::new()
        .push(container(head).padding(Padding { top: 10.0, right: 12.0, bottom: 8.0, left: 14.0 }))
        .push(container(Space::new()).height(1).width(Length::Fill).style(fill(p.line)));

    if a.spec_open {
        card_col = card_col.push(
            container(
                column![
                    text("Hỗ trợ thư mục/ZIP có deck.json hoặc assets/config.js, PowerPoint (.pptx, .ppt, .odp), và mọi file .html / .zip do AI bên ngoài tạo.").size(12).color(p.muted),
                    container(text(SPEC).size(11.5).font(iced::Font::MONOSPACE).color(p.ink)).padding(8).width(Length::Fill).style(panel(p.surface2, 8.0, Some(p.line))),
                ].spacing(6),
            )
            .width(Length::Fill)
            .padding([8, 14])
            .style(fill(p.surface2)),
        ).push(container(Space::new()).height(1).width(Length::Fill).style(fill(p.line)));
    }

    let body: Element<Msg> = if a.library.is_empty() {
        container(scrollable(empty_onboarding(narrow)).height(Length::Fill)).width(Length::Fill).height(Length::Fill).into()
    } else if filtered.is_empty() {
        container(
            column![
                text("Không tìm thấy bộ slide nào khớp bộ lọc hiện tại.").size(13).color(p.muted),
                button(text("Xoá tìm kiếm / bộ lọc").size(12).font(SEMI).color(p.blue).wrapping(Wrapping::None))
                    .padding([4, 10])
                    .style(outline)
                    .on_press(Msg::HomeSearch(String::new())),
            ].spacing(8).align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .padding(16)
        .into()
    } else {
        let mut list = Column::new().padding(Padding { top: 2.0, right: 14.0, bottom: 8.0, left: 2.0 });
        for (i, d) in filtered.iter().enumerate() {
            if i > 0 {
                list = list.push(container(Space::new()).height(1).width(Length::Fill).style(fill(p.hair)));
            }
            list = list.push(deck_row(a, d));
        }
        container(scrollable(list).height(Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill)
            .clip(true)
            .into()
    };

    card_col = card_col.push(body);
    container(card_col.height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(1)
        .clip(true)
        .style(panel(p.surface, 14.0, Some(p.line)))
        .into()
}

fn home(a: &App, avail_w: f32, avail_h: f32) -> Element<'_, Msg> {
    let p = pal();
    let narrow = avail_w < 840.0;
    let compact_v = avail_h < 700.0;
    let mut col = Column::new().spacing(if compact_v { 9.0 } else { 12.0 }).height(Length::Fill);

    if let Some(e) = &a.error {
        col = col.push(
            container(text(e.clone()).size(12.5).color(p.danger))
                .padding([8, 12])
                .width(Length::Fill)
                .style(panel(p.danger_bg, 9.0, Some(p.danger_line))),
        );
    }

    // 1. Hero nhỏ gọn
    let head = if a.gm.selected || a.format.is_slides() {
        "Bạn muốn trình bày về điều gì?".to_string()
    } else if a.maket_on() {
        "Sự kiện của bạn là gì?".to_string()
    } else {
        format!("{} về điều gì?", a.format.name)
    };
    let mut hero = Row::new().spacing(10).align_y(Alignment::Center);
    hero = hero.push(text(head).size(if compact_v { 21.0 } else { 24.0 }).font(BOLD).color(p.ink));
    if !narrow {
        hero = hero.push(Space::new().width(Length::Fill));
        hero = hero.push(
            container(text("AI · HTML · ZIP · PPTX · Đa ngôn ngữ").size(11.0).font(MEDIUM).color(p.muted).wrapping(Wrapping::None))
                .padding([4, 10])
                .style(panel(p.surface2, 999.0, Some(p.line))),
        );
    }
    col = col.push(hero);

    // 2. AI Studio Box + clone mode chips
    col = col.push(ai_box(a, compact_v));

    // 3. Thanh Dock mở file / mở thư mục / mẫu / tạo trống
    col = col.push(import_dock(a, avail_w));

    // 4. Tạo nhanh từ mẫu chuẩn (0 token)
    if a.format.is_slides() {
        let mut bk_row = Row::new().spacing(5).align_y(Alignment::Center);
        bk_row = bk_row.push(text("Áp màu:").size(11.5).color(p.muted).wrapping(Wrapping::None));
        let is_def = a.selected_brand_kit.is_none();
        bk_row = bk_row.push(
            button(text("Mặc định").size(11.5).color(if is_def { p.on_acc } else { p.ink }).wrapping(Wrapping::None))
                .padding([2, 9])
                .style(move |_, _| {
                    let pp = pal();
                    button::Style {
                        background: Some(if is_def { pp.acc } else { pp.surface2 }.into()),
                        border: Border { color: if is_def { pp.acc } else { pp.line2 }, width: 1.0, radius: 999.0.into() },
                        ..Default::default()
                    }
                })
                .on_press(Msg::PickTemplateBrand(None)),
        );
        for bk in a.vault.installed_kits.iter().take(4) {
            let sel = a.selected_brand_kit.as_deref() == Some(bk.manifest.id.as_str());
            let bid = bk.manifest.id.clone();
            bk_row = bk_row.push(
                button(text(bk.manifest.name.clone()).size(11.5).color(if sel { p.on_acc } else { p.ink }).wrapping(Wrapping::None))
                    .padding([2, 9])
                    .style(move |_, _| {
                        let pp = pal();
                        button::Style {
                            background: Some(if sel { pp.acc } else { pp.surface2 }.into()),
                            border: Border { color: if sel { pp.acc } else { pp.line2 }, width: 1.0, radius: 999.0.into() },
                            ..Default::default()
                        }
                    })
                    .on_press(Msg::PickTemplateBrand(Some(bid))),
            );
        }

        let tpl_head: Element<Msg> = if narrow {
            column![
                text("Tạo nhanh từ mẫu chuẩn (0 token)").size(12.5).font(SEMI).color(p.ink),
                bk_row.wrap().vertical_spacing(4),
            ].spacing(4).into()
        } else {
            row![
                text("Tạo nhanh từ mẫu chuẩn (0 token)").size(12.5).font(SEMI).color(p.ink).wrapping(Wrapping::None),
                Space::new().width(Length::Fill),
                bk_row.wrap().vertical_spacing(4),
            ].spacing(8).align_y(Alignment::Center).into()
        };

        let card_h = if compact_v { 50.0 } else { 78.0 };
        let narrow_card_w = ((avail_w - 24.0) / 3.0).floor().max(156.0);
        let mut tpl_row = Row::new().spacing(8);
        for t in deck::templates::TEMPLATES {
            let acc = rgb(u32::from_str_radix(t.accent_hex.trim_start_matches('#'), 16).unwrap_or(0x2563eb));
            let mut inner_t = Column::new().spacing(3)
                .push(row![
                    container(Space::new()).width(18).height(4).style(panel(acc, 2.0, None)),
                    Space::new().width(Length::Fill),
                    text(format!("{} slide", t.slide_count)).size(10.5).color(p.muted2).wrapping(Wrapping::None),
                ].align_y(Alignment::Center))
                .push(text(t.name).size(12.5).font(SEMI).color(p.ink));
            if !compact_v {
                inner_t = inner_t.push(text(t.subtitle).size(11.0).color(p.muted));
            }
            let btn = button(inner_t)
                .height(card_h)
                .padding([7, 10])
                .style(outline)
                .on_press(Msg::CreateFromTemplate(t.id));
            tpl_row = tpl_row.push(if narrow { btn.width(narrow_card_w) } else { btn.width(Length::Fill) });
        }
        let tpl_cards: Element<Msg> = if narrow { tpl_row.wrap().vertical_spacing(6).into() } else { tpl_row.into() };
        col = col.push(column![tpl_head, tpl_cards].spacing(6));
    }

    // Maket: chỗ của thư viện nhường cho lưới mẫu (thư viện vẫn ở trang "Slides của tôi")
    if a.maket_on() {
        col = col.push(makets(a));
        return col.into();
    }

    // 5. Khung "Bộ slide của tôi" chiếm trọn chiều cao còn lại & cuộn internal
    col = col.push(library_card(a, avail_w, false));
    col.into()
}

/// Trang riêng "Slides của tôi" (`Page::Slides`) — toàn bộ không gian cho thư viện 1 màn hình.
fn slides_library_page(a: &App, avail_w: f32) -> Element<'_, Msg> {
    let p = pal();
    let mut acts = Row::new().spacing(6).align_y(Alignment::Center);
    acts = acts.push(
        button(text("Mở file (.html, .zip, .pptx)").size(12.0).font(SEMI).color(p.blue).wrapping(Wrapping::None))
            .padding([6, 12])
            .style(|_, s| {
                let pp = pal();
                let hov = matches!(s, button::Status::Hovered | button::Status::Pressed);
                button::Style {
                    background: Some(if hov { pp.hov } else { pp.blue_soft }.into()),
                    text_color: pp.blue,
                    border: Border { color: pp.blue, width: 1.0, radius: 8.0.into() },
                    ..Default::default()
                }
            })
            .on_press(Msg::PickFile),
    );
    acts = acts.push(
        button(text("Mở thư mục").size(12.0).font(MEDIUM).color(p.ink).wrapping(Wrapping::None))
            .padding([6, 11])
            .style(outline)
            .on_press(Msg::PickFolder),
    );
    acts = acts.push(
        button(text("+ Tạo trống").size(12.0).font(MEDIUM).color(p.ink).wrapping(Wrapping::None))
            .padding([6, 11])
            .style(outline)
            .on_press(Msg::NewBlank(a.format.id)),
    );
    let head = if avail_w >= 760.0 {
        row![text("Slides của tôi").size(24).font(BOLD).color(p.ink).wrapping(Wrapping::None), Space::new().width(Length::Fill), acts.wrap().vertical_spacing(5)]
            .spacing(10)
            .align_y(Alignment::Center)
    } else {
        row![column![text("Slides của tôi").size(22).font(BOLD).color(p.ink), acts.wrap().vertical_spacing(5)].spacing(8)]
    };
    column![head, library_card(a, avail_w, true)].spacing(12).height(Length::Fill).into()
}

fn duration(s: f64) -> String { let s = s.round() as u64; format!("{}:{:02}", s / 60, s % 60) }
fn mb(b: u64) -> String { format!("{:.1} MB", b as f64 / 1_048_576.0) }
fn date(ms: u64) -> String { let w = when(ms); let d = w.split(' ').nth(1).unwrap_or(""); let p: Vec<&str> = d.split('/').collect(); if p.len() == 3 { format!("{}/{}/20{}", p[0], p[1], p[2]) } else { d.to_string() } }

fn video_card<'a>(a: &'a App, v: &'a VideoItem, cw: f32) -> Element<'a, Msg> {
    let p = pal();
    let ph = cw * 9.0 / 16.0;
    let poster: Element<Msg> = if v.has_poster {
        image(image::Handle::from_path(v.dir.join("poster.jpg"))).width(Length::Fill).height(ph).content_fit(iced::ContentFit::Cover).into()
    } else { container(Space::new()).width(Length::Fill).height(ph).style(fill(rgb(0x1f2937))).into() };
    let mut over = stack![poster];
    if v.status == "done" {
        over = over.push(container(container(text("▶").size(16).color(Color::WHITE)).center(52).style(panel(rgba(0x000000, 0.45), 26.0, None))).center(Length::Fill));
        over = over.push(container(container(text(duration(v.duration)).size(12).font(SEMI).color(Color::WHITE)).padding([2, 6]).style(panel(rgba(0x000000, 0.75), 4.0, None))).width(Length::Fill).height(172).align_x(Alignment::End).align_y(Alignment::End).padding(8));
    }
    let poster = mouse_area(container(over).height(172).clip(true)).on_press(if v.status == "done" { Msg::VideoOpen(v.dir.join("video.mp4")) } else { Msg::Ignore });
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

fn videos(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let head = text("Video của tôi").size(24).font(BOLD).color(p.ink);
    let body: Element<Msg> = if a.videos.is_empty() {
        container(text("Chưa có video nào. Mở một bộ slide rồi bấm “Tạo video”.").size(14).color(p.muted2)).padding(24).width(Length::Fill).style(panel(p.surface, 14.0, Some(p.line))).into()
    } else {
        let avail = (a.size.width - a.rail_w - 48.0).min(1040.0);
        let cols = (((avail + 18.0) / (270.0 + 18.0)).floor() as usize).max(1);
        let mut grid = Column::new().spacing(18).padding(Padding { top: 2.0, right: 14.0, bottom: 12.0, left: 0.0 });
        for ch in a.videos.chunks(cols) {
            let mut r = Row::new().spacing(18);
            let cw = ((avail - 18.0 * (cols as f32 - 1.0)) / cols as f32).floor();
            for v in ch { r = r.push(video_card(a, v, cw)); }
            grid = grid.push(r);
        }
        container(scrollable(grid).height(Length::Fill)).width(Length::Fill).height(Length::Fill).into()
    };
    let mut col = column![head].spacing(12).height(Length::Fill);
    if let Some(inv) = super::guide::invite_banner_wide(a, super::guide::GuideContext::Videos) {
        col = col.push(inv);
    }
    col.push(body).into()
}
