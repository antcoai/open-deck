//! Màn sửa slide (editor.html): cột trái Slide / Thành phần, khung sửa + bảng thuộc tính
//! (webview `__od/edit.html`), khung lời đọc, thanh trạng thái. Thẻ "Trợ lý AI" dùng giao diện gốc.

use super::deckview::thumb_face;
use super::icons as ic;
use super::style::*;
use crate::app::{App, DragSplit, LeftTab, Msg, RightTab};
use crate::layout::{self, EDIT_RAIL, EDIT_STATUS, EDIT_TABS};
use iced::widget::{button, column, container, mouse_area, row, text, text_editor, tooltip, Column, Space};
use iced::{Alignment, Color, Element, Length};

fn tab<'a>(label: &'a str, on: bool, m: Msg) -> Element<'a, Msg> {
    let p = pal();
    button(column![
        container(text(label).size(11.0).font(SEMI).color(if on { p.ink } else { p.muted2 }).wrapping(iced::widget::text::Wrapping::None)).center_x(Length::Fill).padding([7, 1]),
        container(Space::new()).height(2).width(Length::Fill).style(fill(if on { p.acc } else { Color::TRANSPARENT })),
    ]).width(Length::Fill).padding(0).style(|_, _| button::Style::default()).on_press(m).into()
}

/// Dải tab dọc: biểu tượng, chữ nhỏ bên dưới.
pub fn rail(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let item = |src: &'static str, label: &'static str, t: LeftTab| {
        let on = a.ed.left == t;
        button(column![
            icon(src, 19.0, if on { p.ink } else { p.ico }),
            text(label).size(10.5).font(if on { SEMI } else { MEDIUM }).color(if on { p.ink } else { p.muted }).wrapping(iced::widget::text::Wrapping::None),
        ].spacing(5).align_x(Alignment::Center).width(Length::Fill)).width(Length::Fill).padding([9, 0]).style(if on { rail_on } else { flat }).on_press(Msg::EditLeft(t))
    };
    container(column![
        item(ic::SLIDES, "Slide", LeftTab::Slides),
        item(ic::BGRID, "Thành phần", LeftTab::Comps),
        item(ic::FORM, "Biểu mẫu", LeftTab::Forms),
        item(ic::GLOBE, "Ngôn ngữ", LeftTab::Langs),
        item(ic::SHARE, "Chia sẻ", LeftTab::Share),
    ].spacing(4)).width(EDIT_RAIL).height(Length::Fill).padding([8, 5]).into()
}

fn tabs<'a>(items: Vec<Element<'a, Msg>>) -> Element<'a, Msg> {
    let p = pal();
    column![
        container(iced::widget::Row::with_children(items).spacing(2)).padding(iced::Padding { top: 6.0, right: 4.0, bottom: 0.0, left: 4.0 }).height(EDIT_TABS - 1.0),
        container(Space::new()).height(1).width(Length::Fill).style(fill(p.line)),
    ].into()
}

fn small_icon<'a>(src: &'static str, tip: &'a str, m: Msg) -> Element<'a, Msg> {
    let p = pal();
    // .si .ops button: 24x24, bóng nhẹ
    let b = button(container(icon(src, 13.0, p.muted)).center(24)).padding(0).width(24).height(24).on_press(m)
        .style(|_, s| {
            let p = pal();
            button::Style { background: Some(p.surface.into()), text_color: if matches!(s, button::Status::Hovered) { p.blue } else { p.muted },
                border: iced::border::rounded(5), shadow: iced::Shadow { color: Color::from_rgba8(0, 0, 0, 0.2), offset: iced::Vector::new(0.0, 1.0), blur_radius: 4.0 }, ..Default::default() }
        });
    tooltip(b, container(text(tip).size(12).color(Color::WHITE)).padding([3, 7]).style(tip_box()), tooltip::Position::Top).into()
}

/// Nút biểu tượng dưới danh sách slide (Mẫu, Kho), có chú thích khi rê chuột.
fn strip_icon<'a>(src: &'static str, tip: &'a str, m: Msg) -> Element<'a, Msg> {
    let p = pal();
    let b = button(container(icon(src, 16.0, p.muted)).center_x(Length::Fill).center_y(Length::Fill)).width(40).height(36).padding(0).on_press(m).style(strip_btn);
    tooltip(b, container(text(tip).size(12).color(Color::WHITE)).padding([3, 7]).style(tip_box()), tooltip::Position::Top).into()
}

/// Nút dưới danh sách slide (Slide mới, Mẫu, Kho).
fn strip_btn(_: &iced::Theme, s: button::Status) -> button::Style {
    let p = pal();
    button::Style { background: Some(if matches!(s, button::Status::Hovered) { p.hov } else { p.surface }.into()), text_color: p.muted,
        border: iced::border::rounded(8), ..Default::default() }
}

/// Bề rộng ảnh thu nhỏ trong cột slide (dùng chung màn xem và màn sửa).
pub fn strip_thumb_w(a: &App) -> f32 {
    let w = layout::edit_left_w(a.size.width, a.edit_left_ratio) - EDIT_RAIL;
    (w - 16.0 - 8.0 - 22.0 - 6.0 - 12.0).max(60.0)
}

/// Một dòng trong cột slide: số + ảnh + dấu cộng tác.
pub fn strip_item(a: &App, i: usize, tw: f32) -> iced::widget::Stack<'_, Msg> {
    let p = pal();
    let cur = i == a.idx;
    let multi = a.multi_slides.contains(&i);
    let item = row![
        container(text(if multi { format!("✓{}", i + 1) } else { format!("{}", i + 1) }).size(11).font(if cur || multi { BOLD } else { UI }).color(if cur || multi { p.acc } else { p.muted })).width(22).align_x(Alignment::End),
        button(thumb_face(a, i, tw, false)).padding(1).style(thumb(cur || multi)).on_press(Msg::Select(i)),
    ].spacing(6);
    let mut st = iced::widget::stack![container(item).padding([5, 4])];
    if let Some(bd) = super::collab::thumb_badges(a, i) {
        st = st.push(container(bd).padding(iced::Padding { top: 0.0, right: 0.0, bottom: 8.0, left: 32.0 }).height(Length::Fill).align_y(Alignment::End));
    }
    st
}

fn slide_list(a: &App) -> Element<'_, Msg> {
    let d = a.deck.as_ref().unwrap();
    let tw = strip_thumb_w(a);
    let mut list = Column::new().spacing(0).padding(iced::Padding { top: 8.0, right: 12.0, bottom: 8.0, left: 8.0 });
    if let Some(inv) = super::guide::invite_card_compact(a, super::guide::GuideContext::Edit) {
        list = list.push(container(inv).padding(iced::Padding { top: 0.0, right: 0.0, bottom: 8.0, left: 0.0 }));
    }
    for i in 0..d.slides.len() {
        // nút nhân bản/xoá chỉ hiện khi rê chuột (.si:hover .ops), góc trên phải ảnh
        let mut st = strip_item(a, i, tw);
        if a.hover_strip == Some(i) {
            st = st.push(container(row![
                small_icon(ic::VEDUP, "Nhân bản", Msg::SlideAct("dup", i)),
                small_icon(ic::VEDEL, "Xoá", Msg::SlideAct("del", i)),
            ].spacing(3)).width(Length::Fill).align_x(Alignment::End).padding(iced::Padding { top: 9.0, right: 8.0, bottom: 0.0, left: 0.0 }));
        }
        list = list.push(mouse_area(st).on_enter(Msg::HoverStrip(Some(i))).on_exit(Msg::HoverStrip(None)));
    }
    column![
        crate::ui::style::scroll(list).height(Length::Fill),
        container(row![
            button(container(row![text("+").size(16), text("Slide mới").size(14).font(SEMI)].spacing(6).align_y(Alignment::Center)).center_x(Length::Fill).center_y(Length::Fill))
                .width(Length::Fill).height(36).padding(0).on_press(Msg::SlideAct("add", a.idx)).style(strip_btn),
            strip_icon(ic::BGRID, "Slide mẫu dựng sẵn", Msg::Mau(crate::mauctl::Mau::Open)),
            strip_icon(ic::BOPEN, "Kho tài nguyên theo lĩnh vực", Msg::Kho(crate::khoctl::Kho::Open)),
        ].spacing(6)).padding(8),
    ].into()
}

/// Hình minh hoạ của thành phần dựng sẵn; khối người dùng tự lưu dùng hình chung.
fn comp_icon(id: &str) -> &'static str {
    match id {
        "title" => ic::CTITLE, "kicker" => ic::CKICKER, "para" => ic::CPARA, "lead" => ic::CLEAD, "ticks" => ic::CTICKS,
        "pill" => ic::CPILL, "card" => ic::CCARD, "bignum" => ic::CBIGNUM, "stat" => ic::CSTAT, "bar" => ic::CBAR,
        "box" => ic::CBOX, "darkbox" => ic::CDARKBOX, "line" => ic::CLINE, "icon" => ic::CICON, "browser" => ic::CBROWSER,
        _ => ic::CCUSTOM,
    }
}

/// Ô thành phần: hình ở trên, tên ở dưới (tối đa hai dòng).
fn comp_tile(comp: &edit::Component) -> Element<'_, Msg> {
    let p = pal();
    let face = column![
        icon(comp_icon(&comp.id), 20.0, p.ico),
        container(text(comp.name.clone()).size(11.5).font(MEDIUM).color(p.ink).line_height(1.2).align_x(Alignment::Center)).center_x(Length::Fill).height(28).align_y(Alignment::Center),
    ].spacing(5).align_x(Alignment::Center).width(Length::Fill);
    let b = button(container(face).center_y(Length::Fill)).width(Length::Fill).height(74).padding([0, 5]).style(strip_btn).on_press(Msg::PlaceComp(comp.id.clone(), comp.name.clone()));
    if comp.builtin { return b.into() }
    let del = button(container(icon(ic::WCLOSE, 7.0, p.muted2)).center(20)).padding(0).style(flat).on_press(Msg::DeleteComp(comp.id.clone()));
    iced::widget::stack![b, container(del).width(Length::Fill).align_x(Alignment::End).padding(3)].into()
}

fn comp_list(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let quick = |src: &'static str, label: &'static str, m: Msg| button(
        container(row![icon(src, 16.0, p.ico), text(label).size(13).font(SEMI).color(p.ink).wrapping(iced::widget::text::Wrapping::None)].spacing(7).align_y(Alignment::Center))
            .center_x(Length::Fill).center_y(Length::Fill)
    ).width(Length::Fill).height(36).padding(0).style(strip_btn).on_press(m);
    // lề phải rộng hơn để thanh cuộn không đè lên ô
    let mut c = Column::new().spacing(8).padding(iced::Padding { top: 8.0, right: 14.0, bottom: 12.0, left: 8.0 });
    c = c.push(row![quick(ic::BTEXT, "Chữ", Msg::PlaceComp("para".into(), "Khối chữ".into())), quick(ic::BIMAGE, "Ảnh", Msg::AddImage)].spacing(8));
    c = c.push(row![
        quick(ic::VAULT, "Kho", Msg::Vault(super::vault::VaultMsg::Open)),
        quick(ic::CIDEA, "Gợi ý", Msg::Vault(super::vault::VaultMsg::OpenSuggest(super::vault::SuggestSource::CurrentSlide))),
    ].spacing(8));
    c = c.push(text("Bấm rồi chọn chỗ đặt trên slide. Bấm đúp để đặt giữa slide.").size(11.5).color(p.muted2));
    for g in a.ed.comps.chunk_by(|x, y| x.group == y.group) {
        c = c.push(container(text(g[0].group.clone()).size(12).font(SEMI).color(p.muted)).padding(iced::Padding { top: 6.0, ..Default::default() }));
        for pair in g.chunks(2) {
            let second: Element<Msg> = pair.get(1).map(comp_tile).unwrap_or_else(|| Space::new().width(Length::Fill).into());
            c = c.push(row![comp_tile(&pair[0]), second].spacing(8));
        }
    }
    column![
        crate::ui::style::scroll(c).height(Length::Fill),
        container(button(container(text("Lưu khối đang chọn").size(13).font(SEMI).wrapping(iced::widget::text::Wrapping::None)).center_x(Length::Fill).center_y(Length::Fill))
            .width(Length::Fill).height(36).padding(0).style(strip_btn).on_press(Msg::Vault(super::vault::VaultMsg::CaptureSelected))).padding(8),
    ].into()
}

fn notes(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let nh = layout::notes_h(a.size.height, a.notes_ratio);
    let head = row![
        text("Lời đọc · ghi chú").size(13).font(SEMI).color(p.ink),
        text("Hiện trên màn người trình bày và dùng làm lời đọc khi tạo video").size(12).color(p.muted),
        Space::new().width(Length::Fill),
        text(a.ed.notes_state.clone()).size(12).color(p.muted2),
    ].spacing(10).align_y(Alignment::Center);
    let ed = text_editor(&a.ed.notes).placeholder("Viết điều bạn sẽ nói ở slide này…").on_action(Msg::NotesEdit).size(14.5).height(Length::Fill).padding([4, 0]).style(editor_plain);
    // .noteDock (header.css): khay dưới, viền trên có thanh kéo co dãn
    column![
        super::split_handle(a, DragSplit::Notes, false),
        container(column![head, ed].spacing(6)).padding(iced::Padding { top: 8.0, right: 14.0, bottom: 10.0, left: 14.0 }).width(Length::Fill).height(Length::Fill).style(fill(p.tray)),
    ].height(nh).width(Length::Fill).into()
}

pub fn view(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let lw = layout::edit_left_w(a.size.width, a.edit_left_ratio);
    let rw = layout::edit_right_w(a.size.width, a.edit_right_ratio);
    let props = a.ed.right == RightTab::Props;
    let mut body = row![];
    if a.side {
        let left = row![
            rail(a),
            match a.ed.left {
                LeftTab::Slides => slide_list(a),
                LeftTab::Comps => comp_list(a),
                LeftTab::Forms => super::forms::list(a),
                LeftTab::Langs => super::i18n::list(a),
                LeftTab::Share => super::share::tab(a),
            },
        ];
        body = body.push(row![
            container(left).width(lw - 5.0).height(Length::Fill).style(fill(p.bg)),
            super::split_handle(a, DragSplit::EditLeft, true),
        ]);
    }
    let right_tabs = || container(tabs(vec![tab("Thuộc tính", props, Msg::EditRight(RightTab::Props)), tab("Trợ lý AI", !props, Msg::EditRight(RightTab::Ai))])).width(rw).style(fill(p.bg));
    let saved = a.ed.saved.as_ref().map(|(t, _)| t.clone()).unwrap_or_default();
    let other_lock = if a.collab.connected { a.collab.is_locked_by_other(a.idx) } else { None };
    let locked = other_lock.is_some();
    let status: Element<'_, Msg> = if let Some(lock) = other_lock {
        let unlock_btn = button(text("Xin mở khoá").size(11.0).font(SEMI).color(Color::WHITE).wrapping(iced::widget::text::Wrapping::None))
            .padding([2, 8])
            .style(|_, s| iced::widget::button::Style {
                background: Some(if matches!(s, iced::widget::button::Status::Hovered) {
                    rgba(0xffffff, 0.28)
                } else {
                    rgba(0xffffff, 0.18)
                }.into()),
                text_color: Color::WHITE,
                border: iced::Border {
                    color: rgba(0xffffff, 0.35),
                    width: 1.0,
                    radius: 5.0.into(),
                },
                ..Default::default()
            })
            .on_press(Msg::Collab(crate::collabctl::CollabMsg::RequestUnlock(a.idx)));
        let mut r = row![
            text(format!("⚠ {} đang giữ khoá Slide {} — tránh sửa trùng", lock.holder_name, a.idx + 1))
                .size(11.5)
                .font(SEMI)
                .color(Color::WHITE),
            unlock_btn,
            Space::new().width(Length::Fill),
        ]
        .spacing(8)
        .align_y(Alignment::Center);
        if !saved.is_empty() {
            r = r.push(text(saved).size(11.0).color(rgba(0xffffff, 0.9)));
        }
        container(r)
            .padding([0, 12])
            .height(EDIT_STATUS)
            .width(Length::Fill)
            .align_y(Alignment::Center)
            .style(fill(rgb(0xd97706)))
            .into()
    } else {
        container(row![
            text(a.ed.sel_label.clone()).size(11.5).color(p.muted2),
            Space::new().width(Length::Fill),
            text(saved).size(11.5).color(p.ok),
        ])
        .padding([0, 12])
        .height(EDIT_STATUS)
        .width(Length::Fill)
        .align_y(Alignment::Center)
        .style(fill(p.bg))
        .into()
    };
    // dải khoá slide chạy ngang cả cửa sổ; bình thường dòng trạng thái chỉ nằm dưới slide để hai cột bên cao sát đáy
    let (bar, banner): (Element<Msg>, Element<Msg>) = if locked { (Space::new().into(), status) } else { (status, Space::new().into()) };
    let center: Element<Msg> = if a.ed.left == LeftTab::Forms {
        // thẻ Biểu mẫu: trình soạn gốc thay cho khung sửa slide (webview ẩn)
        column![container(super::forms::center(a)).width(Length::Fill).height(Length::Fill).style(fill(p.stage)), bar].into()
    } else if a.center_form() {
        column![container(super::i18n::table(a)).width(Length::Fill).height(Length::Fill).style(fill(p.stage)), bar].into()
    } else if props {
        // webview phủ hết vùng này (khung sửa, khay ghi chú, bảng thuộc tính cao tới đáy); phần gốc chỉ lộ ra khi webview tạm ẩn
        row![
            column![container(Space::new()).width(Length::Fill).height(Length::Fill).style(fill(p.stage)), notes(a), bar].width(Length::Fill),
            column![right_tabs(), container(Space::new()).width(rw).height(Length::Fill).style(fill(p.surface))].width(rw),
        ].into()
    } else {
        row![
            column![container(Space::new()).width(Length::Fill).height(EDIT_TABS).style(fill(p.stage)), container(Space::new()).width(Length::Fill).height(Length::Fill).style(fill(p.stage)), container(notes(a)).style(fill(p.stage)), bar].width(Length::Fill),
            super::split_handle(a, DragSplit::EditRight, true),
            column![right_tabs(), container(super::ai::chat(a)).width(rw - 5.0).height(Length::Fill).style(fill(p.surface))].width(rw - 5.0),
        ].into()
    };
    column![body.push(container(center).width(Length::Fill).height(Length::Fill)).height(Length::Fill), banner].into()
}

/// Bấm ra ngoài để đóng (dùng chung cho lớp phủ).
#[allow(dead_code)]
pub fn backdrop<'a>(m: Msg) -> Element<'a, Msg> { mouse_area(container(Space::new()).width(Length::Fill).height(Length::Fill)).on_press(m).into() }
