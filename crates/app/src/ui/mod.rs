//! Giao diện Iced, chia theo màn như bản Electron.

pub mod ai;
pub mod connect;
pub mod data;
pub mod diff_review;
pub mod guide;
pub mod skills;
pub mod i18n;
pub mod deckview;
pub mod editview;
pub mod engage;
pub mod forms;
pub mod share;
pub mod cloud;
pub mod collab;
pub mod mau;
pub mod vault;
pub mod kho;
pub mod icons;
pub mod presenter;
pub mod shell;
pub mod start;
pub mod style;
pub mod video;

use crate::app::{App, Msg, Page};
use iced::widget::{column, container, row, stack};
use iced::{window, Element, Length};

pub fn view(a: &App, id: window::Id) -> Element<'_, Msg> {
    if a.showing.as_ref().is_some_and(|s| s.audience == id) { return presenter::audience(a) }
    if id != a.main { return container(iced::widget::Space::new()).into() }
    if a.showing.is_some() {
        let mut st = stack![presenter::view(a)];
        if let Some(il) = i18n::layer(a) { st = st.push(il); }
        if let Some(t) = shell::toast_layer(a) { st = st.push(t); }
        return resize_edges(st.into());
    }
    let page: Element<Msg> = match a.page {
        Page::Deck if a.deck.is_some() => deckview::view(a),
        Page::Edit if a.deck.is_some() => editview::view(a),
        Page::Cloud => cloud::page(a),
        Page::Vault => vault::page_view(a),
        Page::Data => data::view(a),
        _ => start::view(a),
    };
    let p = style::pal();
    // màn sửa không có thanh biểu tượng (editor.html); các màn khác tôn trọng rail Trái/Phải + kéo co dãn
    let rail_bar = split_handle(a, crate::app::DragSplit::Rail, true);
    let base = if a.page == Page::Edit && a.deck.is_some() {
        column![shell::header(a), container(page).width(Length::Fill).height(Length::Fill)]
    } else if a.rail_right {
        column![shell::header(a), row![container(page).width(Length::Fill).height(Length::Fill), rail_bar, shell::rail(a)]]
    } else {
        column![shell::header(a), row![shell::rail(a), rail_bar, container(page).width(Length::Fill).height(Length::Fill)]]
    };
    let mut st = stack![container(base).width(Length::Fill).height(Length::Fill).style(style::fill(p.bg))];
    if let Some(m) = shell::menu_layer(a) { st = st.push(m); }
    if let Some(c) = start::create_layer(a) { st = st.push(c); }
    if let Some(x) = shell::export_layer(a) { st = st.push(x); }
    if let Some(c) = share::layer(a) { st = st.push(c); }
    if let Some(c) = cloud::layer(a) { st = st.push(c); }
    if let Some(cb) = collab::layer(a) { st = st.push(cb); }
    if let Some(vt) = vault::layer(a) { st = st.push(vt); }
    if let Some(ss) = shell::settings_layer(a) { st = st.push(ss); }
    if let Some(c) = cloud::login_layer(a) { st = st.push(c); }
    if let Some(c) = mau::layer(a) { st = st.push(c); }
    if let Some(c) = kho::layer(a) { st = st.push(c); }
    if let Some(sp) = diff_review::layer(a) { st = st.push(sp); }
    if let Some(sk) = skills::layer(a) { st = st.push(sk); }
    if let Some(il) = i18n::layer(a) { st = st.push(il); }
    if let Some(vd) = video::layer(a) { st = st.push(vd); }
    if let Some(ac) = ai::confirm_layer(a) { st = st.push(ac); }
    // Hộp Tài khoản AI luôn nổi trên mọi modal (Cài đặt, Chia sẻ, Ngôn ngữ…) để không bao giờ bị che khuất.
    if let Some(c) = connect::layer(a) { st = st.push(c); }
    if let Some(g) = guide::layer(a) { st = st.push(g); }
    if let Some(t) = shell::toast_layer(a) { st = st.push(t); }
    resize_edges(st.into())
}

/// Viền 5px quanh cửa sổ để kéo đổi cỡ (cửa sổ không có khung hệ thống).
fn resize_edges(e: Element<'_, Msg>) -> Element<'_, Msg> {
    use crate::app::WinAct;
    use iced::mouse::Interaction as I;
    use iced::widget::{mouse_area, Space};
    use iced::window::Direction as D;
    use iced::Length::{Fill, Fixed};
    const T: f32 = 5.0;
    let strip = |w: iced::Length, h: iced::Length, d: D, i: I| -> Element<'_, Msg> {
        mouse_area(Space::new().width(w).height(h)).interaction(i).on_press(Msg::Win(WinAct::Resize(d))).into()
    };
    let top = row![strip(Fixed(T), Fixed(T), D::NorthWest, I::ResizingDiagonallyDown), strip(Fill, Fixed(T), D::North, I::ResizingVertically), strip(Fixed(T), Fixed(T), D::NorthEast, I::ResizingDiagonallyUp)];
    let bottom = row![strip(Fixed(T), Fixed(T), D::SouthWest, I::ResizingDiagonallyUp), strip(Fill, Fixed(T), D::South, I::ResizingVertically), strip(Fixed(T), Fixed(T), D::SouthEast, I::ResizingDiagonallyDown)];
    let middle = row![strip(Fixed(T), Fill, D::West, I::ResizingHorizontally), Space::new().width(Fill).height(Fill), strip(Fixed(T), Fill, D::East, I::ResizingHorizontally)];
    stack![e, column![top, middle, bottom]].into()
}

/// Thanh kéo 5px co dãn khung (Rail, cột Slide, cột Trợ lý AI, khung Ghi chú) — hỗ trợ chuột & cảm ứng.
pub fn split_handle<'a>(a: &App, kind: crate::app::DragSplit, vertical: bool) -> Element<'a, Msg> {
    use iced::mouse::Interaction as I;
    use iced::widget::{mouse_area, Space};
    let p = style::pal();
    let active = a.drag_split == Some(kind) || a.hover_split == Some(kind);
    let line_c = if active { p.acc } else if vertical && matches!(kind, crate::app::DragSplit::Rail) && shell::is_home(a) { p.bg } else { p.hair };
    let bar: Element<Msg> = if vertical {
        container(container(Space::new()).width(if active { 2 } else { 1 }).height(Length::Fill).style(style::fill(line_c)))
            .width(5)
            .height(Length::Fill)
            .center_x(5)
            .style(style::fill(iced::Color::TRANSPARENT))
            .into()
    } else {
        container(container(Space::new()).height(if active { 2 } else { 1 }).width(Length::Fill).style(style::fill(line_c)))
            .height(5)
            .width(Length::Fill)
            .center_y(5)
            .style(style::fill(iced::Color::TRANSPARENT))
            .into()
    };
    mouse_area(bar)
        .interaction(if vertical { I::ResizingHorizontally } else { I::ResizingVertically })
        .on_press(Msg::SplitStart(kind))
        .on_enter(Msg::SplitHover(Some(kind)))
        .on_exit(Msg::SplitHover(None))
        .into()
}
