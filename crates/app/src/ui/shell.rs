//! Khung cửa sổ chính: thanh trên 44px + rail 56px, menu thả xuống (header.css, home.html).

use super::icons as ic;
use super::style::*;
use crate::app::{App, Menu, Msg, Page, XState};
use crate::layout::{self, HEADER};
use iced::widget::{button, column, container, mouse_area, row, stack, text, tooltip, Column, Space};
#[allow(unused_imports)]
use serde_json;
use iced::{Alignment, Element, Length, Padding};

fn icon_btn<'a>(src: &'static str, tip: &'a str, m: Option<Msg>) -> Element<'a, Msg> {
    let p = pal();
    let b = button(icon(src, 18.0, if m.is_some() { p.ico } else { p.line2 })).padding([5, 7]).style(flat);
    let b = match m { Some(m) => b.on_press(m), None => b };
    tooltip(b, container(text(tip).size(12)).padding([4, 8]).style(tip_box()), tooltip::Position::Bottom).into()
}

/// Kéo header để di chuyển cửa sổ, bấm đúp để phóng to/thu lại.
pub fn drag_bar<'a>(e: impl Into<Element<'a, Msg>>) -> Element<'a, Msg> {
    iced::widget::mouse_area(e).on_press(Msg::Win(crate::app::WinAct::Drag)).on_double_click(Msg::Win(crate::app::WinAct::Max)).into()
}

/// Ba nút thu nhỏ / phóng to / đóng ở góc phải header (cửa sổ không có thanh tiêu đề hệ thống).
pub fn win_controls<'a>(dark: bool) -> Element<'a, Msg> {
    use crate::app::WinAct;
    let fg_base = if dark { iced::Color::WHITE } else { pal().ink };
    let b = |src: &'static str, act: WinAct, close: bool| -> Element<'a, Msg> {
        button(container(icon(src, 10.0, fg_base)).center_x(46).center_y(HEADER - 1.0)).padding(0).width(46).height(HEADER - 1.0)
            .style(move |_, s| {
                let hov = matches!(s, button::Status::Hovered | button::Status::Pressed);
                button::Style {
                    background: hov.then(|| (if close { rgb(0xe81123) } else if dark { iced::Color::from_rgba8(255, 255, 255, 0.12) } else { iced::Color::from_rgba8(0, 0, 0, 0.06) }).into()),
                    text_color: if close && hov { iced::Color::WHITE } else { fg_base },
                    ..Default::default()
                }
            }).on_press(Msg::Win(act)).into()
    };
    row![b(ic::WMIN, WinAct::Min, false), b(ic::WMAX, WinAct::Max, false), b(ic::WCLOSE, WinAct::Close, true)].into()
}

fn menu_btn<'a>(label: &'a str, m: Msg, on: bool) -> Element<'a, Msg> {
    let p = pal();
    button(text(label).size(14).color(if on { p.ink } else { p.muted })).padding([4, 9]).style(if on { rail_on } else { flat }).on_press(m).into()
}

/// Thanh trên ở màn sửa slide (editor.html .top).
fn edit_header(a: &App) -> Element<'_, Msg> {
    let p = pal();
    // trang web: thanh trên đã chật (thêm nút Máy tính/Điện thoại), bỏ tên bài ở giữa
    let title = a.deck.as_ref().filter(|d| !d.is_web()).map(|d| d.title.clone()).unwrap_or_default();
    let left = row![
        text("OpenDeck").size(14).font(BOLD).color(p.ink), Space::new().width(10),
        icon_btn(ic::BSIDE, "Ẩn/hiện cột slide", Some(Msg::ToggleSide)),
        icon_btn(ic::BBACK, "Về màn chính", Some(Msg::Page(Page::Deck))),
        Space::new().width(14),
        menu_btn("Tệp", Msg::Menu(Some(Menu::EFile)), a.menu == Some(Menu::EFile)),
        menu_btn("Sửa", Msg::Menu(Some(Menu::EEdit)), a.menu == Some(Menu::EEdit)),
        menu_btn("Xem", Msg::Menu(Some(Menu::EView)), a.menu == Some(Menu::EView)),
        menu_btn("Xuất", Msg::Menu(Some(Menu::Export)), a.menu == Some(Menu::Export)),
    ].spacing(6).align_y(Alignment::Center);
    let undo = icon_btn(ic::BUNDO, "Hoàn tác (Ctrl/⌘Z)", a.ed.undo.then(|| Msg::EditCmd("undo", serde_json::Value::Null)));
    let redo = icon_btn(ic::BREDO, "Làm lại (Ctrl/⌘⇧Z)", a.ed.redo.then(|| Msg::EditCmd("redo", serde_json::Value::Null)));
    let theme_btn = icon_btn(ic::PALETTE, "Đổi chủ đề giao diện", Some(Msg::Menu(Some(Menu::Theme))));
    let mut right = row![undo, redo, theme_btn, Space::new().width(4)].spacing(4).align_y(Alignment::Center);
    if a.collab.connected {
        right = right.push(
            button(text("Ghim góp ý").size(12.5).font(MEDIUM).color(p.warn).wrapping(iced::widget::text::Wrapping::None))
                .padding([4, 9])
                .style(outline)
                .on_press(Msg::Collab(crate::collabctl::CollabMsg::StartPinMode)),
        );
    }
    if a.import_meta.is_some() {
        right = right.push(
            button(text("Lưu bộ này").size(12.5).font(SEMI).wrapping(iced::widget::text::Wrapping::None))
                .padding([4, 10])
                .style(ink_pill)
                .on_press(Msg::SaveImportedDeck),
        );
    }
    let right = right
        .push(web_toggle(a))
        .push(play_btn(a));
    let title_el: Element<'_, Msg> = if title.is_empty() {
        Space::new().width(Length::Fill).into()
    } else {
        container(
            text(title)
                .size(13)
                .color(p.muted)
                .wrapping(iced::widget::text::Wrapping::None),
        )
        .width(Length::Fill)
        .clip(true)
        .center_x(Length::Fill)
        .padding([0, 12])
        .into()
    };
    column![
        drag_bar(
            container(
                row![left, title_el, right, win_controls(p.dark)]
                    .align_y(Alignment::Center)
                    .height(HEADER - 1.0),
            )
            .padding(Padding { left: 12.0, right: 0.0, top: 0.0, bottom: 0.0 })
            .height(HEADER - 1.0)
            .width(Length::Fill)
            .style(fill(p.bg)),
        ),
        container(Space::new()).width(Length::Fill).height(1).style(fill(p.bg)),
    ].into()
}

/// Các trang dùng khung "nền xám + tấm nội dung": trang chủ, Slides, Videos.
pub fn is_home(a: &App) -> bool { matches!(a.page, Page::Start | Page::Slides | Page::Videos) }

/// Mã ô tìm kiếm (Ctrl+K đưa con trỏ vào đây).
pub const SEARCH_INPUT: &str = "home-search";

fn search_box(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let w = (a.size.width * 0.40).min(a.size.width - 2.0 * (if a.rail_right { 190.0 } else { a.rail_w + 90.0 })).clamp(220.0, 560.0);
    let ph = if a.page == Page::Videos { "Tìm video" } else { "Tìm thiết kế" };
    let field = iced::widget::text_input(ph, &a.home_search)
        .id(SEARCH_INPUT)
        .on_input(Msg::HomeSearch)
        .on_submit(Msg::HomeSearchGo)
        .size(13.5)
        .line_height(iced::widget::text::LineHeight::Absolute(18.0.into()))
        .padding(Padding { top: 7.0, bottom: 7.0, left: 38.0, right: 70.0 })
        .style(search);
    // phím tắt vẽ như hai phím; đang có chữ thì đổi thành nút xoá tròn
    let key = |t: &'static str| container(text(t).size(10.5).font(MEDIUM).color(p.muted).wrapping(iced::widget::text::Wrapping::None))
        .height(18).center_y(18).padding([0, 5]).style(panel(p.surface2, 5.0, Some(p.line)));
    let tail: Element<Msg> = if a.home_search.is_empty() {
        row![key("Ctrl"), key("K")].spacing(3).into()
    } else {
        button(container(icon(ic::WCLOSE, 8.0, p.muted)).center(20)).padding(0)
            .style(|_, s| {
                let hov = matches!(s, button::Status::Hovered | button::Status::Pressed);
                button::Style { background: Some(tint(if hov { 0.14 } else { 0.07 }).into()), border: iced::border::rounded(10.0), ..Default::default() }
            })
            .on_press(Msg::HomeSearch(String::new())).into()
    };
    let over = container(row![icon(ic::SEARCH, 16.0, if a.home_search.is_empty() { p.muted2 } else { p.ink }), Space::new().width(Length::Fill), tail].align_y(Alignment::Center))
        .padding(Padding { left: 13.0, right: 8.0, ..Padding::ZERO }).width(Length::Fill).height(Length::Fill).align_y(Alignment::Center);
    container(stack![field, over]).width(w).style(search_shadow).into()
}

/// Thanh trên của cửa sổ chính.
pub fn header(a: &App) -> Element<'_, Msg> {
    if a.page == Page::Edit && a.deck.is_some() { return edit_header(a) }
    let p = pal();
    let has = a.deck.is_some();
    let in_deck = a.page == Page::Deck && has;
    let brand = || text("OpenDeck").size(14).font(BOLD).color(p.ink).wrapping(iced::widget::text::Wrapping::None);
    let mut left = row![].spacing(4).align_y(Alignment::Center);
    if in_deck {
        left = left.push(Space::new().width(8)).push(brand()).push(Space::new().width(4)).push(icon_btn(ic::BSIDE, "Ẩn/hiện cột slide", Some(Msg::ToggleSide)));
    } else if a.rail_right {
        left = left.push(Space::new().width(8)).push(brand()).push(Space::new().width(4));
    } else {
        // phần thanh trên nằm trên thanh bên: tên app + nút thu/mở; < > sang phía khung nội dung
        let wide = a.rail_w >= layout::RAIL_LABEL_THRESHOLD;
        let w = (a.rail_w - 5.0).max(48.0);
        let top: Element<Msg> = if wide {
            let mut r = row![].align_y(Alignment::Center);
            if a.rail_w >= 145.0 { r = r.push(brand()) }
            container(r.push(Space::new().width(Length::Fill)).push(rail_toggle(a))).padding(Padding { left: 12.0, right: 6.0, ..Padding::ZERO }).width(w).into()
        } else { container(rail_toggle(a)).center_x(w).into() };
        left = left.push(top).push(Space::new().width(4));
    }
    left = left.push(icon_btn(ic::BAINEW, "Về trang chủ", if in_deck { Some(Msg::Page(Page::Start)) } else { None }));
    left = left.push(icon_btn(ic::BBACKDECK, "Tới bộ slide đang mở", if has && !in_deck { Some(Msg::Page(Page::Deck)) } else { None }));
    if in_deck {
        left = left.push(menu_btn("Tệp", Msg::Menu(Some(Menu::File)), a.menu == Some(Menu::File)));
        left = left.push(menu_btn("Chỉnh sửa", Msg::EditOpen, false));
        left = left.push(menu_btn("Tạo video", Msg::Video(crate::videoctl::VideoMsg::OpenCreate), false));
        left = left.push(menu_btn("Xuất", Msg::Menu(Some(Menu::Export)), a.menu == Some(Menu::Export)));
        left = left.push(button(icon(ic::BADD, 18.0, p.ico)).padding([5, 7]).style(if a.menu == Some(Menu::Add) { rail_on } else { flat }).on_press(Msg::Menu(Some(Menu::Add))));
    }
    let right: Element<Msg> = if in_deck {
        let mut r = row![];
        if a.import_meta.is_some() {
            r = r.push(
                button(text("Lưu bộ này").size(12.5).font(SEMI).wrapping(iced::widget::text::Wrapping::None))
                    .padding([4, 10])
                    .style(ink_pill)
                    .on_press(Msg::SaveImportedDeck),
            );
        }
        r
            .push(web_toggle(a))
            .push(play_btn(a))
            .spacing(6).into()
    } else {
        if a.rail_right { rail_toggle(a) } else { Space::new().into() }
    };
    // trang chủ và thư viện: ô tìm kiếm nằm giữa thanh tiêu đề
    let on_home = is_home(a);
    let mid: Element<Msg> = if on_home { search_box(a) } else { Space::new().into() };
    let tail = row![right, Space::new().width(10), win_controls(p.dark)].align_y(Alignment::Center);
    let bar = if on_home {
        row![container(left).width(Length::Fill), mid, container(tail).width(Length::Fill).align_x(Alignment::End)]
    } else {
        row![left, Space::new().width(Length::Fill), tail]
    };
    column![
        drag_bar(container(bar.align_y(Alignment::Center))
            .height(HEADER - 1.0).align_y(Alignment::Center).width(Length::Fill).style(fill(p.bg))),
        container(Space::new()).width(Length::Fill).height(1).style(fill(p.bg)),
    ].into()
}

/// Nút thu gọn / mở rộng thanh bên.
fn rail_toggle(a: &App) -> Element<'_, Msg> {
    let wide = a.rail_w >= layout::RAIL_LABEL_THRESHOLD;
    let src = match (a.rail_right, wide) { (false, true) => ic::RAIL_L_CLOSE, (false, false) => ic::RAIL_L_OPEN, (true, true) => ic::RAIL_R_CLOSE, (true, false) => ic::RAIL_R_OPEN };
    icon_btn(src, if wide { "Thu gọn thanh bên" } else { "Mở rộng thanh bên" }, Some(Msg::RailToggle))
}

/// Chiều cao nút tài khoản ở đáy thanh bên, và lề quanh nó.
pub const ACCOUNT_H: f32 = 40.0;
pub const ACCOUNT_PAD: f32 = 10.0;

/// Nút tài khoản ở đáy thanh bên (avatar + tên, hoặc "Đăng nhập"): mở hộp có tài khoản, màu giao diện, cài đặt, đăng xuất.
fn account_btn(a: &App, expanded: bool) -> Element<'_, Msg> {
    let p = pal();
    let on = a.menu == Some(Menu::App);
    let who = a.cloud_who();
    let (face, label): (Element<Msg>, String) = match who {
        Some((name, email)) => (super::cloud::avatar(&name, &email, 26.0), name),
        None => (container(icon(ic::USER, 15.0, p.ink)).center(26).style(panel(tint(0.08), 13.0, None)).into(), "Đăng nhập".into()),
    };
    let style = move |_: &iced::Theme, s: button::Status| {
        let hov = on || matches!(s, button::Status::Hovered | button::Status::Pressed);
        button::Style { background: hov.then(|| tint(0.09).into()), text_color: pal().ink, border: iced::border::rounded(9.0), ..Default::default() }
    };
    let m = Msg::Menu(Some(Menu::App));
    if expanded {
        let name = container(text(label).size(13).font(SEMI).color(p.ink).wrapping(iced::widget::text::Wrapping::None)).width(Length::Fill).clip(true);
        button(row![face, name].spacing(9).height(Length::Fill).align_y(Alignment::Center)).padding([0, 7]).width(Length::Fill).height(ACCOUNT_H).style(style).on_press(m).into()
    } else {
        let b = button(container(face).center_x(36).center_y(ACCOUNT_H)).padding(0).width(36).height(ACCOUNT_H).style(style).on_press(m);
        tooltip(b, container(text(label).size(12)).padding([4, 8]).style(tip_box()), if a.rail_right { tooltip::Position::Left } else { tooltip::Position::Right }).into()
    }
}

/// Đặt hộp nổi ngay trên nút tài khoản, ở cạnh có thanh bên.
fn above_account<'a>(a: &App, e: Element<'a, Msg>) -> Element<'a, Msg> {
    container(e).width(Length::Fill).height(Length::Fill)
        .align_x(if a.rail_right { Alignment::End } else { Alignment::Start }).align_y(Alignment::End)
        .padding(Padding { bottom: ACCOUNT_PAD + ACCOUNT_H + 6.0, left: ACCOUNT_PAD, right: ACCOUNT_PAD, top: 0.0 }).into()
}

/// Một chấm màu giao diện: nền của theme, nhân là màu nhấn; đang dùng thì có viền.
fn theme_dot<'a>(t: ThemeId, on: bool) -> Element<'a, Msg> {
    let tp = palette(t);
    let b = button(container(container(Space::new()).width(12).height(12).style(panel(tp.sw_acc, 6.0, None))).center(28)).padding(0)
        .style(move |_, s| {
            let p = pal();
            let hov = matches!(s, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(tp.sw_bg.into()),
                border: iced::Border { color: if on { p.acc } else if hov { p.muted2 } else { p.line2 }, width: if on { 2.0 } else { 1.0 }, radius: 14.0.into() },
                ..Default::default()
            }
        })
        .on_press(Msg::SetTheme(t));
    tooltip(b, container(text(tp.name).size(12)).padding([4, 8]).style(tip_box()), tooltip::Position::Bottom).into()
}

/// Hộp mở từ nút tài khoản.
fn account_menu(a: &App) -> Element<'_, Msg> {
    use crate::cloudctl::{After, Cl};
    let p = pal();
    let none = iced::widget::text::Wrapping::None;
    let who = a.cloud_who();
    let logged = who.is_some();
    let head: Element<Msg> = match who {
        Some((name, email)) => {
            let same = name == email;
            let mut c = column![text(name.clone()).size(14.5).font(SEMI).color(p.ink).wrapping(none)].spacing(1);
            if !same { c = c.push(text(email.clone()).size(12.5).color(p.muted).wrapping(none)) }
            row![super::cloud::avatar(&name, &email, 40.0), container(c).width(Length::Fill).clip(true)].spacing(11).align_y(Alignment::Center).into()
        }
        None => column![
            text("Đăng nhập để lưu bộ slide lên đám mây và dùng kho riêng ở mọi máy.").size(13).color(p.muted),
            button(container(text("Đăng nhập").size(13.5).font(SEMI).color(p.on_acc)).center_x(Length::Fill)).width(Length::Fill).padding([9, 12]).style(ink_pill)
                .on_press(Msg::Cloud(Cl::LoginOpen(After::Page))),
        ].spacing(10).into(),
    };
    let cur = current_theme();
    let dots = row(ThemeId::ALL.into_iter().map(|t| theme_dot(t, t == cur))).spacing(8);
    let themes = column![
        row![text("Màu giao diện").size(12.5).font(SEMI).color(p.muted).width(Length::Fill), text(pal().name).size(12.5).color(p.muted2)],
        dots,
    ].spacing(9);
    let mut c = column![container(head).padding([8, 10]), sep(), container(themes).padding([8, 10]), sep()].spacing(4);
    if logged { c = c.push(item(Some(ic::USER), "Tài khoản & đám mây", None, Msg::Page(Page::Cloud))) }
    c = c.push(item(Some(ic::AIGEAR), "Tài khoản AI", None, Msg::Ac(crate::app::Ac::Open)))
        .push(item(Some(ic::SETTINGS), "Cài đặt", None, Msg::SettingsOpen(true)))
        .push(item(Some(ic::BHELP), "Hướng dẫn", None, Msg::Guide(crate::app::Guide::OpenHub)));
    if logged { c = c.push(sep()).push(item(Some(ic::LOGOUT), "Đăng xuất", None, Msg::Cloud(Cl::Logout))) }
    container(c.width(300)).padding(6).style(pop(p.surface, p.line)).into()
}

/// Nút "Trình chiếu"; với trang web là "Xem trang" (mở bản ghép đầy đủ trong trình duyệt).
fn play_btn(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let web = a.deck.as_ref().is_some_and(|d| d.is_web());
    let (label, m) = if web { ("Xem trang", Msg::WebOpen) } else { ("Trình chiếu", Msg::Start(a.idx)) };
    button(row![icon(ic::BPLAY, 15.0, p.surface), text(label).size(13).font(SEMI)].spacing(6).align_y(Alignment::Center)).padding([4, 12]).style(solid).on_press(m).into()
}

/// Trang web: chọn khung xem thử Máy tính / Điện thoại (bộ khác: không hiện gì).
fn web_toggle(a: &App) -> Element<'_, Msg> {
    if !a.deck.as_ref().is_some_and(|d| d.is_web()) { return Space::new().into() }
    let p = pal();
    let seg = |t: &'static str, on: bool, m: Msg| button(text(t).size(13.5).color(if on { p.ink } else { p.muted })).padding([4, 10]).style(if on { rail_on } else { flat }).on_press(m);
    container(row![seg("Máy tính", !a.web_phone, Msg::WebPhone(false)), seg("Điện thoại", a.web_phone, Msg::WebPhone(true))].spacing(2))
        .padding(2).style(panel(p.surface2, 8.0, Some(p.line))).into()
}

fn rail_btn<'a>(src: &'static str, tip: &'a str, on: bool, expanded: bool, right_side: bool, m: Msg) -> Element<'a, Msg> {
    let p = pal();
    let content: Element<Msg> = if expanded {
        row![
            icon(src, 19.0, if on { p.ink } else { p.ico }),
            text(tip).size(13).font(if on { SEMI } else { MEDIUM }).color(if on { p.ink } else { p.muted }).wrapping(iced::widget::text::Wrapping::None),
        ].spacing(10).align_y(Alignment::Center).into()
    } else {
        container(icon(src, 20.0, if on { p.ink } else { p.ico })).center(36).into()
    };
    let b = button(content)
        .padding(if expanded { [8, 10] } else { [0, 0] })
        .width(if expanded { Length::Fill } else { Length::Fixed(36.0) })
        .height(36)
        .style(if on { rail_on } else { flat })
        .on_press(m);
    if expanded {
        b.into()
    } else {
        let pos = if right_side { tooltip::Position::Left } else { tooltip::Position::Right };
        tooltip(b, container(text(tip).size(12)).padding([4, 8]).style(tip_box()), pos).into()
    }
}

/// Rail biểu tượng (co dãn độ rộng & đặt Trái/Phải trong Cài đặt).
pub fn rail(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let rw = a.rail_w.clamp(layout::RAIL_MIN, layout::RAIL_MAX);
    let expanded = rw >= layout::RAIL_LABEL_THRESHOLD;
    let r = a.rail_right;
    // nút tạo luôn ở trên cùng, tách khỏi các mục điều hướng
    let plus = icon(ic::BADD, 16.0, p.surface);
    let create: Element<Msg> = if expanded {
        button(row![plus, text("Tạo mới").size(13).font(SEMI).wrapping(iced::widget::text::Wrapping::None)].spacing(8).height(Length::Fill).align_y(Alignment::Center))
            .padding([0, 12]).width(Length::Fill).height(36).style(solid).on_press(Msg::HomeNew).into()
    } else {
        let b = button(container(plus).center(36)).padding(0).width(36).height(36).style(solid).on_press(Msg::HomeNew);
        tooltip(b, container(text("Tạo mới").size(12)).padding([4, 8]).style(tip_box()), if r { tooltip::Position::Left } else { tooltip::Position::Right }).into()
    };
    let col = column![
        create,
        Space::new().height(6),
        rail_btn(ic::HOME, "Trang chủ", a.page == Page::Start, expanded, r, Msg::Page(Page::Start)),
        rail_btn(ic::FOLDER, "Dự án", matches!(a.page, Page::Slides | Page::Videos), expanded, r, Msg::Page(Page::Slides)),
    ].spacing(4).padding([10, 10]).align_x(if expanded { Alignment::Start } else { Alignment::Center });
    let foot = container(account_btn(a, expanded)).padding(ACCOUNT_PAD).width(Length::Fill).align_x(if expanded { Alignment::Start } else { Alignment::Center });
    let body = container(column![container(col).height(Length::Fill), foot]).width((rw - 5.0).max(48.0)).height(Length::Fill).style(fill(p.bg));
    body.into()
}

/// Thẻ mini-preview mô phỏng bố cục OpenDeck (Header + Rail + Stage + Slide + Inspector).
fn theme_preview_card<'a>(t: ThemeId, active: bool, compact: bool) -> Element<'a, Msg> {
    let p = pal();
    let tp = palette(t);
    let mh = if compact { 30.0 } else { 44.0 };
    let slide_bg = if tp.dark { iced::Color::WHITE } else { tp.card };
    let mini_top = container(
        row![
            container(Space::new()).width(18).height(3).style(panel(tp.muted2, 2.0, None)),
            Space::new().width(Length::Fill),
            container(Space::new()).width(10).height(4).style(panel(tp.acc, 2.0, None)),
        ]
        .align_y(Alignment::Center)
        .padding([0, 4]),
    )
    .width(Length::Fill)
    .height(if compact { 7.0 } else { 9.0 })
    .style(fill(tp.surface));

    let mini_rail = container(
        column![
            container(Space::new()).width(4).height(4).style(panel(tp.acc, 2.0, None)),
            container(Space::new()).width(4).height(4).style(panel(tp.line2, 2.0, None)),
            Space::new().height(Length::Fill),
        ]
        .spacing(3)
        .align_x(Alignment::Center)
        .padding([4, 0]),
    )
    .width(if compact { 8.0 } else { 11.0 })
    .height(Length::Fill)
    .style(fill(tp.bg));

    let mini_slide = container(
        column![
            container(Space::new()).width(if compact { 14.0 } else { 22.0 }).height(if compact { 2.5 } else { 3.5 }).style(panel(tp.acc, 2.0, None)),
            container(Space::new()).width(if compact { 10.0 } else { 16.0 }).height(2.0).style(panel(if tp.dark { rgb(0xcbd5e1) } else { tp.line2 }, 1.0, None)),
        ]
        .spacing(if compact { 2.0 } else { 3.0 })
        .padding(if compact { [3, 4] } else { [5, 6] }),
    )
    .width(if compact { 26.0 } else { 42.0 })
    .height(if compact { 15.0 } else { 24.0 })
    .style(panel(slide_bg, 3.0, Some(rgba(0x000000, if tp.dark { 0.35 } else { 0.12 }))));

    let mini_stage = container(mini_slide)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(fill(tp.stage));

    let mini_insp = container(
        column![
            container(Space::new()).width(Length::Fill).height(if compact { 2.5 } else { 3.0 }).style(panel(tp.muted2, 2.0, None)),
            container(Space::new()).width(Length::Fill).height(if compact { 4.0 } else { 6.0 }).style(panel(tp.surface2, 2.0, Some(tp.line))),
            container(Space::new()).width(if compact { 10.0 } else { 18.0 }).height(if compact { 2.5 } else { 3.0 }).style(panel(tp.line2, 2.0, None)),
        ]
        .spacing(if compact { 2.5 } else { 4.0 })
        .padding(if compact { [3, 3] } else { [5, 4] }),
    )
    .width(if compact { 18.0 } else { 28.0 })
    .height(Length::Fill)
    .style(fill(tp.surface));

    let mock = container(
        column![
            mini_top,
            container(Space::new()).width(Length::Fill).height(1).style(fill(tp.hair)),
            row![mini_rail, mini_stage, mini_insp].height(Length::Fill),
        ],
    )
    .width(Length::Fill)
    .height(mh)
    .clip(true)
    .style(panel(tp.bg, 7.0, Some(if active { p.acc } else { tp.line2 })));

    let label: Element<Msg> = if compact {
        row![
            container(Space::new()).width(8).height(8).style(panel(tp.acc, 4.0, None)),
            text(tp.name).size(12).font(if active { SEMI } else { MEDIUM }).color(p.ink).width(Length::Fill).wrapping(iced::widget::text::Wrapping::None),
            container(if active { Element::from(icon(ic::CHECK, 12.5, p.acc)) } else { Space::new().into() }).width(14),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into()
    } else {
        row![
            column![
                text(tp.name).size(12.5).font(SEMI).color(p.ink).wrapping(iced::widget::text::Wrapping::None),
                text(tp.desc).size(11).color(p.muted).wrapping(iced::widget::text::Wrapping::None),
            ]
            .spacing(1)
            .width(Length::Fill),
            container(if active { Element::from(icon(ic::CHECK, 14.0, p.acc)) } else { Space::new().into() }).width(16),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into()
    };

    button(column![mock, label].spacing(if compact { 5.0 } else { 7.0 }))
        .width(Length::Fill)
        .padding(if compact { 6 } else { 8 })
        .style(move |_, s| {
            let pp = pal();
            let hov = matches!(s, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(if active { pp.acc_soft } else if hov { pp.hov } else { pp.surface2 }.into()),
                text_color: pp.ink,
                border: iced::Border {
                    color: if active { pp.acc } else if hov { pp.line2 } else { pp.line },
                    width: if active { 1.5 } else { 1.0 },
                    radius: 10.0.into(),
                },
                ..Default::default()
            }
        })
        .on_press(Msg::SetTheme(t))
        .into()
}

/// Lưới 4x1 (màn rộng) hoặc 2x2 (màn hẹp / popover gọn) cho nhóm 4 theme.
fn theme_grid<'a>(items: [ThemeId; 4], cur: ThemeId, compact: bool, cols4: bool) -> Element<'a, Msg> {
    let gap = if compact { 6.0 } else { 8.0 };
    if cols4 {
        row![
            theme_preview_card(items[0], items[0] == cur, compact),
            theme_preview_card(items[1], items[1] == cur, compact),
            theme_preview_card(items[2], items[2] == cur, compact),
            theme_preview_card(items[3], items[3] == cur, compact),
        ]
        .spacing(gap)
        .into()
    } else {
        column![
            row![
                theme_preview_card(items[0], items[0] == cur, compact),
                theme_preview_card(items[1], items[1] == cur, compact),
            ]
            .spacing(gap),
            row![
                theme_preview_card(items[2], items[2] == cur, compact),
                theme_preview_card(items[3], items[3] == cur, compact),
            ]
            .spacing(gap),
        ]
        .spacing(gap)
        .into()
    }
}

/// Hộp thoại Cài đặt: thư viện 8 theme (4 Sáng + 4 Tối) với mini-preview trực quan, vị trí & độ rộng rail.
pub fn settings_layer(a: &App) -> Option<Element<'_, Msg>> {
    if !a.settings_open { return None; }
    let p = pal();
    let cur_theme = current_theme();
    let cols4 = a.size.width >= 900.0;
    let pick_btn = |label: &'static str, on: bool, m: Msg| -> Element<Msg> {
        button(container(text(label).size(12.5).font(if on { SEMI } else { MEDIUM }).color(if on { p.acc } else { p.muted }).wrapping(iced::widget::text::Wrapping::None)).center_x(Length::Fill))
            .width(Length::Fill)
            .padding([8, 8])
            .style(move |_, st| {
                let pp = pal();
                button::Style {
                    background: Some(if on { pp.acc_soft } else if matches!(st, button::Status::Hovered) { pp.hov } else { pp.surface2 }.into()),
                    border: iced::Border { color: if on { pp.acc } else { pp.line2 }, width: 1.0, radius: 9.0.into() },
                    text_color: if on { pp.acc } else { pp.muted },
                    ..Default::default()
                }
            })
            .on_press(m)
            .into()
    };
    let cleanup_msg = if a.cleanup_note.is_empty() {
        "Chỉ tắt tiến trình Chrome/Edge ẩn do OpenDeck tạo ra (không ảnh hưởng trình duyệt bạn đang mở)."
    } else {
        a.cleanup_note.as_str()
    };
    let cleanup_btn_lbl = if a.cleanup_busy { "Đang dọn…" } else { "Dọn tiến trình lỗi" };
    let mut cleanup_btn = button(
        text(cleanup_btn_lbl)
            .size(12.5)
            .font(SEMI)
            .wrapping(iced::widget::text::Wrapping::None),
    )
    .padding([7, 12])
    .style(outline);
    if !a.cleanup_busy {
        cleanup_btn = cleanup_btn.on_press(Msg::CleanupProcesses);
    }
    let body = column![
        column![
            row![
                text("GIAO DIỆN SÁNG").size(11.0).font(BOLD).color(p.muted),
                Space::new().width(6),
                container(text("4").size(10.0).font(BOLD).color(p.muted2)).padding([1, 6]).style(panel(p.surface2, 999.0, Some(p.line))),
            ].align_y(Alignment::Center),
            theme_grid(ThemeId::LIGHT, cur_theme, false, cols4),
        ].spacing(7),
        column![
            row![
                text("GIAO DIỆN TỐI").size(11.0).font(BOLD).color(p.muted),
                Space::new().width(6),
                container(text("4").size(10.0).font(BOLD).color(p.muted2)).padding([1, 6]).style(panel(p.surface2, 999.0, Some(p.line))),
            ].align_y(Alignment::Center),
            theme_grid(ThemeId::DARK, cur_theme, false, cols4),
        ].spacing(7),
        row![
            column![
                text("VỊ TRÍ THANH RAIL").size(11.0).font(BOLD).color(p.muted),
                row![
                    pick_btn("Cạnh trái", !a.rail_right, Msg::SetRailSide(false)),
                    pick_btn("Cạnh phải", a.rail_right, Msg::SetRailSide(true)),
                ].spacing(6),
            ].spacing(6).width(Length::Fill),
            column![
                text(format!("ĐỘ RỘNG RAIL ({:.0}px)", a.rail_w)).size(11.0).font(BOLD).color(p.muted),
                row![
                    pick_btn("Gọn 56px", a.rail_w < layout::RAIL_LABEL_THRESHOLD, Msg::SetRailWidth(layout::RAIL_MIN)),
                    pick_btn("Mở rộng", a.rail_w >= layout::RAIL_LABEL_THRESHOLD, Msg::SetRailWidth(188.0)),
                ].spacing(6),
            ].spacing(6).width(Length::Fill),
        ].spacing(12),
        container(
            row![
                column![
                    text("TIẾN TRÌNH NỀN (CHỤP SLIDE / VIDEO)").size(11.0).font(BOLD).color(p.muted),
                    text(cleanup_msg).size(12).color(if a.cleanup_note.is_empty() { p.muted2 } else { p.ink }),
                ].spacing(3).width(Length::Fill),
                cleanup_btn,
            ].spacing(10).align_y(Alignment::Center)
        ).padding([10, 12]).style(panel(p.surface2, 9.0, Some(p.line))),
    ].spacing(14).padding(Padding { top: 0.0, right: if cols4 { 0.0 } else { 12.0 }, bottom: 0.0, left: 0.0 });
    let mw = if cols4 { (a.size.width - 48.0).clamp(640.0, 780.0) } else { (a.size.width - 48.0).clamp(420.0, 560.0) };
    let mh = (a.size.height - 150.0).clamp(320.0, 620.0);
    let modal = container(
        column![
            row![
                column![
                    text("Cài đặt giao diện").size(17).font(BOLD).color(p.ink),
                    text("Đồng bộ toàn bộ Iced & WebView2 · Tự lưu prefs.json").size(12).color(p.muted),
                ].spacing(2).width(Length::Fill),
                button(text("×").size(18).color(p.muted)).padding([2, 10]).style(flat).on_press(Msg::SettingsOpen(false)),
            ].align_y(Alignment::Center),
            container(Space::new()).width(Length::Fill).height(1).style(fill(p.hair)),
            container(crate::ui::style::scroll(body).width(Length::Fill)).max_height(mh),
            row![
                button(text("Mở log").size(12.5).wrapping(iced::widget::text::Wrapping::None)).padding([7, 12]).style(outline).on_press(Msg::OpenLog),
                Space::new().width(Length::Fill),
                button(text("Tài khoản AI…").size(13).wrapping(iced::widget::text::Wrapping::None)).padding([7, 14]).style(outline).on_press(Msg::Ac(crate::app::Ac::Open)),
                button(text("Đóng").size(13).font(SEMI).color(p.on_acc).wrapping(iced::widget::text::Wrapping::None)).padding([7, 16]).style(ink_pill).on_press(Msg::SettingsOpen(false)),
            ].spacing(8),
        ]
        .spacing(14)
        .width(mw),
    )
    .padding(20)
    .style(pop(p.surface, p.line));

    let bg = mouse_area(
        container(Space::new()).width(Length::Fill).height(Length::Fill).style(fill(p.scrim)),
    )
    .on_press(Msg::SettingsOpen(false));
    Some(stack![bg, container(modal).center_x(Length::Fill).center_y(Length::Fill)].into())
}

fn item<'a>(icon_src: Option<&'static str>, title: &'a str, sub: Option<&'a str>, m: Msg) -> Element<'a, Msg> {
    let p = pal();
    let mut r = row![].spacing(10).align_y(Alignment::Center);
    if let Some(s) = icon_src { r = r.push(icon(s, 16.0, p.ico)); }
    let mut c = column![text(title).size(14).color(p.ink)];
    if let Some(s) = sub { c = c.push(text(s).size(12).color(p.muted2)); }
    r = r.push(c);
    button(r).width(Length::Fill).padding([7, 10]).style(menu_item).on_press(m).into()
}

fn sep<'a>() -> Element<'a, Msg> { container(Space::new()).height(1).width(Length::Fill).style(fill(pal().hair)).padding([0, 4]).into() }

/// "Lưu vào kho maket" (chỉ với phông, băng rôn, phướn).
fn maket_item(a: &App) -> Option<Element<'_, Msg>> {
    a.maket_open().then(|| item(None, "Lưu vào kho maket", Some("Lần sau chỉ cần gõ một câu"), Msg::Maket(crate::maketctl::Mk::Save)))
}

/// Hộp menu thả xuống đang mở (vẽ đè, bấm ra ngoài để đóng).
pub fn menu_layer(a: &App) -> Option<Element<'_, Msg>> {
    let m = a.menu?;
    let (x, body): (f32, Column<Msg>) = match m {
        Menu::File => (190.0, column![
            item(Some(ic::BOPEN), "Mở bộ slide…", Some("Ctrl O"), Msg::PickFolder),
            item(Some(ic::BZIP), "Mở .zip / .pptx…", None, Msg::PickFile),
            sep(),
            maket_item(a),
            item(None, "Mở thư mục gói", None, Msg::RevealDeck),
            item(None, "Tải lại gói", Some("Ctrl R"), Msg::ReloadDeck),
            item(None, "Ngôn ngữ…", None, Msg::I18n(crate::i18nctl::I18nMsg::Open)),
            item(None, "Chia sẻ…", None, Msg::Share(crate::sharectl::Sh::Open)),
            item(None, "Lưu lên đám mây…", None, Msg::Cloud(crate::cloudctl::Cl::PanelOpen)),
            item(None, "Kiểm chính tả & Rà soát…", None, Msg::Spell(crate::ui::diff_review::SpellMsg::Open)),
            item(None, "Kỹ năng AI (24) & Sandbox…", None, Msg::Skill(crate::ui::skills::SkillMsg::Open)),
            sep(),
            // các trang phụ trợ: không nằm trên thanh bên để trang chủ gọn
            item(Some(ic::VAULT), "Kho & Brand Kit", None, Msg::Page(Page::Vault)),
            item(Some(ic::CLOUD), "Đám mây & Cộng tác", None, Msg::Page(Page::Cloud)),
            item(Some(ic::DATA), "Dữ liệu tương tác", None, Msg::Page(Page::Data)),
            sep(),
            item(Some(ic::MHOME), "Trang chủ", None, Msg::Page(Page::Start)),
            item(Some(ic::PALETTE), "Đổi chủ đề giao diện…", None, Msg::Menu(Some(Menu::Theme))),
            item(Some(ic::SETTINGS), "Cài đặt…", None, Msg::SettingsOpen(true)),
            item(Some(ic::MGUIDE), "Hướng dẫn sử dụng", None, Msg::Guide(crate::app::Guide::OpenHub)),
        ]),
        Menu::Export => {
            // ấn phẩm (poster, bài đăng, banner…): ảnh PNG lên đầu
            let pages = a.deck.as_ref().map(|d| d.slides.len()).unwrap_or(1);
            let png = || item(None, "Ảnh PNG", Some(if pages > 1 { "Mỗi trang một ảnh, gói .zip" } else { "Nét cao, để đăng hoặc in" }), Msg::Export(export::Kind::Images));
            let slides = a.deck.as_ref().is_none_or(|d| d.is_slides());
            let mut c = column![];
            if !slides { c = c.push(png()) }
            if a.deck.as_ref().and_then(|d| d.format()).is_some_and(|f| f.mm.is_some()) {
                c = c.push(item(None, "PDF in ấn", Some("Đúng cỡ thật, lề xén 3 mm, dấu cắt"), Msg::Export(export::Kind::PdfPrint)));
            }
            c = c.push(item(None, "PDF", Some(if slides { "In, gửi đi" } else if a.deck.as_ref().and_then(|d| d.format()).is_some_and(|f| f.mm.is_some()) { "Xem, gửi đi (in thì chọn PDF in ấn)" } else { "Gửi đi, đúng khổ" }), Msg::Export(export::Kind::Pdf)))
                .push(item(None, "PowerPoint", Some(".pptx, sửa được chữ"), Msg::Export(export::Kind::Pptx)));
            if slides { c = c.push(png()) }
            // ảnh động/video ngắn: hợp với bài đăng, story, banner (có hiệu ứng chuyển động)
            c = c.push(item(None, "Video MP4", Some(if slides { "Hiệu ứng từng slide, không lời" } else { "Story, Reels, bài đăng động" }), Msg::Export(export::Kind::Mp4)))
                .push(item(None, "Ảnh động GIF", Some("Lặp mãi, gửi qua chat"), Msg::Export(export::Kind::Gif)));
            (395.0, c.push(item(None, "Một file HTML", Some("Mở bằng trình duyệt"), Msg::Export(export::Kind::Html))))
        }
        Menu::Add => {
            let mut c = column![container(text("Mở bộ slide có sẵn").size(12).font(SEMI).color(pal().muted2)).padding([6, 10])];
            for d in a.library.iter().filter(|d| !d.missing && Some(&d.path) != a.deck_path.as_ref()).take(8) {
                c = c.push(item(None, d.title.as_str(), None, Msg::Open(d.path.clone())));
            }
            c = c.push(sep()).push(item(Some(ic::BADDUP), "Tải lên từ máy…", None, Msg::PickFile));
            (440.0, c)
        }
        Menu::Ai => return ai_menu(a),
        Menu::Theme => return theme_popover(a),
        Menu::App => {
            let layer = above_account(a, iced::widget::opaque(account_menu(a)));
            return Some(stack![mouse_area(container(Space::new()).width(Length::Fill).height(Length::Fill)).on_press(Msg::Menu(None)), layer].into());
        }
        Menu::EFile => (190.0, column![
            item(Some(ic::BZIP), "Lưu gói .zip", Some("Mở lại để sửa tiếp"), Msg::SaveZip),
            maket_item(a),
            item(None, "Đổi khổ…", Some("Trợ lý AI dàn lại từng trang"), Msg::Menu(Some(Menu::Format))),
            item(None, "Lưu lên đám mây…", None, Msg::Cloud(crate::cloudctl::Cl::PanelOpen)),
            item(None, "Kiểm chính tả & Rà soát…", None, Msg::Spell(crate::ui::diff_review::SpellMsg::Open)),
            item(None, "Kỹ năng AI (24) & Sandbox…", None, Msg::Skill(crate::ui::skills::SkillMsg::Open)),
            sep(),
            item(Some(ic::MHOME), "Về màn chính", None, Msg::Page(Page::Deck)),
        ]),
        Menu::EEdit => (240.0, column![
            item(Some(ic::BUNDO), "Hoàn tác", Some("Ctrl Z"), Msg::EditCmd("undo", serde_json::Value::Null)),
            item(Some(ic::BREDO), "Làm lại", Some("Ctrl Shift Z"), Msg::EditCmd("redo", serde_json::Value::Null)),
        ]),
        Menu::Format => {
            let cur = a.deck.as_ref().and_then(|d| d.format()).map(|f| f.id);
            let mut c = column![container(text("Đổi cả bộ sang khổ").size(12).font(SEMI).color(pal().muted2)).padding([6, 10])];
            for f in deck::format::FORMATS {
                let sub = if cur == Some(f.id) { "đang dùng" } else { f.note };
                c = c.push(item(None, f.name, Some(sub), Msg::ChangeFormat(f.id)));
            }
            (190.0, c)
        }
        Menu::EView => (285.0, column![
            item(Some(ic::BPREVIEW), "Xem hiệu ứng", Some("P"), Msg::EditCmd("preview", serde_json::Value::Null)),
            item(Some(ic::BSIDE), "Ẩn/hiện cột slide", None, Msg::ToggleSide),
        ]),
    };
    let p = pal();
    let boxed = container(body.spacing(2).width(280)).padding(6).style(pop(p.surface, p.line));
    let layer = column![Space::new().height(HEADER + 2.0), row![Space::new().width(x), boxed]];
    // nền trong suốt bắt bấm chuột để đóng menu
    Some(stack![mouse_area(container(Space::new()).width(Length::Fill).height(Length::Fill)).on_press(Msg::Menu(None)), layer].into())
}

/// Popover chọn nhanh 8 theme (4 Sáng + 4 Tối): trên nút tài khoản ở các màn thường, dưới menu Tệp ở màn xem, góc trên phải ở màn Sửa.
fn theme_popover(a: &App) -> Option<Element<'_, Msg>> {
    let p = pal();
    let cur = current_theme();
    let head = row![
        text("Chủ đề giao diện").size(13.5).font(BOLD).color(p.ink).width(Length::Fill),
        button(text("Cài đặt…").size(12).font(SEMI).color(p.acc).wrapping(iced::widget::text::Wrapping::None))
            .padding([3, 8])
            .style(flat)
            .on_press(Msg::SettingsOpen(true)),
    ]
    .align_y(Alignment::Center);
    let body = column![
        head,
        container(Space::new()).width(Length::Fill).height(1).style(fill(p.hair)),
        text("SÁNG").size(10.5).font(BOLD).color(p.muted2),
        theme_grid(ThemeId::LIGHT, cur, true, false),
        text("TỐI").size(10.5).font(BOLD).color(p.muted2),
        theme_grid(ThemeId::DARK, cur, true, false),
    ]
    .spacing(7)
    .width(344);
    let boxed = container(body).padding(12).style(pop(p.surface, p.line));
    let layer: Element<Msg> = if a.page == Page::Edit && a.deck.is_some() {
        container(boxed)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::End)
            .align_y(Alignment::Start)
            .padding(Padding { top: HEADER + 6.0, right: 16.0, bottom: 0.0, left: 0.0 })
            .into()
    } else if a.rail_px() == 0.0 {
        // màn xem bộ slide không có thanh bên: mở ngay dưới menu Tệp
        container(boxed)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding { top: HEADER + 2.0, right: 0.0, bottom: 0.0, left: 190.0 })
            .into()
    } else {
        above_account(a, boxed.into())
    };
    Some(
        stack![
            mouse_area(container(Space::new()).width(Length::Fill).height(Length::Fill)).on_press(Msg::Menu(None)),
            layer,
        ]
        .into(),
    )
}

/// Bảng chọn AI ở trang chủ (ai-home.js .amMenu), mở ngay dưới nút chọn.
fn ai_menu(a: &App) -> Option<Element<'_, Msg>> {
    use super::start::{badge, model_name, paren, provider};
    let pl = pal();
    let hd = |t: &'static str| container(text(t).size(11.5).font(BOLD).color(pl.muted2)).padding([6, 10]);
    let mut c = column![hd("AI viết slide trong app")].spacing(2);
    for x in &a.ai.accounts {
        let id = x["id"].as_str().unwrap_or("").to_string();
        let p = x["provider"].as_str().unwrap_or("");
        let on = x["status"]["loggedIn"].as_bool().unwrap_or(false);
        let pending = x["status"]["pending"].as_bool().unwrap_or(false);
        let label = x["label"].as_str().unwrap_or("");
        let model = x["model"].as_str().filter(|m| !m.is_empty()).map(|m| format!("Mô hình {}", model_name(m))).unwrap_or_else(|| "Mô hình mặc định".into());
        let desc = [Some(model), paren(label).map(str::to_string)].into_iter().flatten().collect::<Vec<_>>().join(" · ");
        let (st, col) = if on { ("Sẵn sàng", pl.ok) } else if pending { ("Đang kiểm tra", pl.muted2) } else { ("Chưa kết nối", pl.danger) };
        let chosen = id == a.ai.account && !a.gm.selected;
        let r = row![
            badge(p),
            column![text(provider(p).0).size(14).font(SEMI).color(pl.ink), text(desc).size(12).color(pl.muted2)].width(Length::Fill),
            text(st).size(11.5).color(col),
            container(if chosen { Element::from(icon(ic::CHECK, 15.0, pl.ink)) } else { Space::new().into() }).width(18),
        ].spacing(10).align_y(Alignment::Center);
        // chưa kết nối: mở hộp Tài khoản AI (như ai-home.js)
        let m = if !on && !pending { Msg::Ac(crate::app::Ac::Open) } else { Msg::AiAccount(id) };
        c = c.push(button(r).width(Length::Fill).padding([7, 10]).style(menu_item).on_press(m));
    }
    c = c.push(hd("Tạo trên dịch vụ ngoài"));
    let (st, col) = if a.gm.has_key { ("Sẵn sàng", pl.ok) } else { ("Cần khoá API", pl.danger) };
    c = c.push(button(row![
        badge("gamma"),
        column![text("Gamma").size(14).font(SEMI).color(pl.ink), text("gamma.app · PowerPoint/PDF").size(12).color(pl.muted2)].width(Length::Fill),
        text(st).size(11.5).color(col),
        container(if a.gm.selected { Element::from(icon(ic::CHECK, 15.0, pl.ink)) } else { Space::new().into() }).width(18),
    ].spacing(10).align_y(Alignment::Center)).width(Length::Fill).padding([7, 10]).style(menu_item).on_press(Msg::Gm(crate::app::Gm::Select(true))));
    c = c.push(sep()).push(item(Some(ic::AIGEAR), "Cài đặt AI, mô hình mặc định…", None, Msg::Ac(crate::app::Ac::Open)));
    // ngay dưới nút chọn AI trên thanh công cụ của khung nhập ở trang chủ
    let m = super::start::home_metrics(a);
    let left = m.left + (m.inner_w - m.ai_w) / 2.0 + if a.gm.selected { 14.0 } else { 128.0 };
    let top = HEADER + m.pad_v + m.hero_h + m.gap + m.ai_h - 6.0
        + if a.error.is_some() { 36.0 + m.gap } else { 0.0 };
    let boxed = container(c.width(360)).padding(6).style(pop(pl.surface, pl.line));
    let layer = column![Space::new().height(top), row![Space::new().width(left.min(a.size.width - 370.0).max(8.0)), boxed]];
    Some(stack![mouse_area(container(Space::new()).width(Length::Fill).height(Length::Fill)).on_press(Msg::Menu(None)), layer].into())
}

/// Thông báo ngắn dưới đáy.
pub fn toast_layer(a: &App) -> Option<Element<'_, Msg>> {
    let (t, _) = a.toast.as_ref()?;
    Some(container(container(text(t.clone()).size(13).color(iced::Color::WHITE)).padding([9, 16]).style(tip_box()))
        .width(Length::Fill).height(Length::Fill).align_x(Alignment::Center).align_y(Alignment::End).padding(28).into())
}

/// Bảng tiến độ xuất file, góc phải dưới (export.js `.xp`).
pub fn export_layer(a: &App) -> Option<Element<'_, Msg>> {
    let p = pal();
    let x = a.export.as_ref()?;
    let act = |t: &'static str, m: Msg| button(text(t).size(13.5).font(MEDIUM)).padding([6, 13]).on_press(m)
        .style(|_, s| {
            let p = pal();
            button::Style { background: Some(if matches!(s, button::Status::Hovered | button::Status::Pressed) { p.line } else { p.hov }.into()), text_color: p.ink, border: iced::border::rounded(999), ..Default::default() }
        });
    let acts: Element<Msg> = match &x.state {
        XState::Running => row![act("Dừng", Msg::ExportStop)].into(),
        XState::Failed => row![act("Thử lại", Msg::Export(x.kind)), act("Đóng", Msg::ExportClose)].spacing(6).into(),
        XState::Done(pt) => row![act("Mở thư mục", Msg::ExportShow(pt.clone())), act("Đóng", Msg::ExportClose)].spacing(6).into(),
    };
    let mut c = column![text(x.text.clone()).size(14).color(p.ink)].spacing(10);
    if let Some(part) = x.part {
        c = c.push(iced::widget::progress_bar(0.0..=1.0, part).girth(5).style(|_| {
            let p = pal();
            iced::widget::progress_bar::Style { background: p.hov.into(), bar: p.acc.into(), border: iced::border::rounded(3) }
        }));
    }
    c = c.push(container(acts).width(Length::Fill).align_x(Alignment::End));
    let card = container(c).width(320).padding([14, 16]).style(pop(p.surface, p.line));
    Some(container(card).width(Length::Fill).height(Length::Fill).align_x(Alignment::End).align_y(Alignment::End).padding(Padding { right: 18.0, bottom: 44.0, top: 0.0, left: 0.0 }).into())
}
