//! Bảng Kho tài nguyên: cột lĩnh vực bên trái, ô tìm, lưới tài nguyên (ảnh xem trước, loại, dùng khi nào).

use super::style::*;
use crate::app::{App, Msg};
use crate::khoctl::Kho;
use iced::widget::{button, column, container, image, mouse_area, row, scrollable, text, text_input, Column, Row, Space};
use iced::{Alignment, Color, Element, Length};

fn field_btn<'a>(label: String, n: usize, on: bool, m: Msg) -> Element<'a, Msg> {
    let p = pal();
    let c = if on { p.blue } else { p.ink };
    button(row![
        text(label).size(13.5).font(if on { SEMI } else { UI }).color(c).width(Length::Fill),
        text(n.to_string()).size(12).color(if on { p.blue } else { p.muted2 }),
    ].align_y(Alignment::Center)).padding([8, 10]).width(Length::Fill)
        .style(move |_, s| {
            let p = pal();
            button::Style {
                background: Some(if on { p.blue_soft } else if matches!(s, button::Status::Hovered) { p.hov } else { Color::TRANSPARENT }.into()),
                border: iced::Border { radius: 8.0.into(), ..Default::default() }, ..Default::default()
            }
        }).on_press(m).into()
}

fn tile<'a>(a: &'a App, it: &'a remote::kho::KhoItem, w: f32) -> Element<'a, Msg> {
    let p = pal();
    let ih = w * 9.0 / 16.0;
    let pic: Element<Msg> = match a.kho.thumbs.get(&it.id) {
        Some(h) => image(h.clone()).width(w).height(ih).content_fit(iced::ContentFit::Cover).into(),
        // chưa có ảnh: thẻ chữ theo loại
        None => container(column![
            text(if it.kind.is_empty() { "Slide tương tác".to_string() } else { it.kind.clone() }).size(12).font(SEMI).color(p.blue),
            text(it.title.clone()).size(17).font(BOLD).color(p.ink),
        ].spacing(6)).padding(16).width(w).height(ih).align_y(Alignment::Center).style(fill(p.blue_soft)).into(),
    };
    let busy = a.kho.busy.as_deref() == Some(it.id.as_str());
    let meta = [it.kind.as_str(), &it.fields.join(", ")].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" · ");
    let about: String = it.about.chars().take(110).collect::<String>() + if it.about.chars().count() > 110 { "…" } else { "" };
    let face = column![
        container(pic).clip(true).style(move |_| container::Style { border: iced::Border { color: p.line, width: 1.0, radius: 10.0.into() }, ..Default::default() }),
        text(it.title.clone()).size(13.5).font(SEMI).color(p.ink),
        text(if busy { "Đang tải về…".to_string() } else { meta }).size(11.5).color(if busy { p.blue } else { p.muted2 }),
        text(about).size(12).color(p.muted),
    ].spacing(5);
    button(face).padding(6).width(w + 12.0).style(|_, s| {
        let p = pal();
        button::Style {
            background: Some(if matches!(s, button::Status::Hovered) { p.blue_soft } else { Color::TRANSPARENT }.into()),
            border: iced::Border { radius: 14.0.into(), ..Default::default() }, ..Default::default()
        }
    }).on_press_maybe((!busy).then(|| Msg::Kho(Kho::Insert(it.id.clone())))).into()
}

fn note<'a>(t: String) -> Element<'a, Msg> {
    let p = pal();
    container(text(t).size(14).color(p.muted)).padding([40, 12]).center_x(Length::Fill).into()
}

pub fn layer(a: &App) -> Option<Element<'_, Msg>> {
    if !a.kho.open { return None }
    let p = pal();
    let k = &a.kho;
    let cw = (a.size.width * 0.92).min(1180.0);
    let side = 200.0;
    let gw = cw - side - 28.0 - 22.0 - 16.0;
    let cols = if gw > 760.0 { 4 } else if gw > 520.0 { 3 } else { 2 };
    let tw = ((gw - 8.0 * (cols as f32 - 1.0)) / cols as f32 - 12.0).floor();
    let head = row![
        column![
            text("Kho tài nguyên").size(20).font(BOLD).color(p.ink),
            text("Trò chơi, công thức có hình chuyển động, mô phỏng… theo từng lĩnh vực. Bấm để thêm sau slide đang chọn.").size(12.5).color(p.muted2),
        ].spacing(2).width(Length::Fill),
        text_input("Tìm: phân số, parabol, trò chơi…", &k.q).on_input(|s| Msg::Kho(Kho::Query(s))).on_submit(Msg::Kho(Kho::Search))
            .padding([9, 12]).size(13.5).style(input).width(280),
        button(text("×").size(20).color(p.muted)).padding([0, 6]).style(flat).on_press(Msg::Kho(Kho::Close)),
    ].spacing(14).align_y(Alignment::Center);

    let mut fields = Column::new().spacing(2).push(field_btn("Tất cả".into(), k.total, k.field.is_none(), Msg::Kho(Kho::Field(None))));
    for f in &k.fields {
        let on = k.field.as_deref() == Some(f.name.as_str());
        fields = fields.push(field_btn(f.name.clone(), f.count, on, Msg::Kho(Kho::Field(Some(f.name.clone())))));
    }

    let body: Element<Msg> = if k.server.trim().is_empty() {
        note("Chưa đặt máy chủ OpenDeck. Vào Kết nối → Máy chủ phòng để nhập địa chỉ, kho sẽ tải từ đó.".into())
    } else if let Some(e) = &k.err {
        note(format!("Không mở được kho: {e}"))
    } else if k.loading && k.items.is_empty() {
        note("Đang tải kho…".into())
    } else if k.items.is_empty() {
        note(if k.total == 0 { "Kho trên máy chủ chưa có tài nguyên nào.".into() } else { "Không có tài nguyên phù hợp.".into() })
    } else {
        let mut grid = Column::new().spacing(6);
        let mut line: Vec<Element<Msg>> = vec![];
        for it in &k.items {
            line.push(tile(a, it, tw));
            if line.len() == cols { grid = grid.push(Row::with_children(std::mem::take(&mut line)).spacing(8)) }
        }
        if !line.is_empty() { grid = grid.push(Row::with_children(line).spacing(8)) }
        grid.into()
    };

    let card = container(column![
        container(head).padding(iced::Padding { top: 22.0, right: 24.0, bottom: 14.0, left: 28.0 }),
        row![
            container(scrollable(fields)).width(side).padding(iced::Padding { left: 18.0, ..Default::default() }),
            scrollable(container(body).padding(iced::Padding { top: 0.0, right: 22.0, bottom: 22.0, left: 10.0 })).height(Length::Fill),
        ].height(Length::Fill),
    ]).width(cw).height(a.size.height * 0.86).style(pop(p.surface, p.line));
    Some(iced::widget::stack![
        mouse_area(container(Space::new()).width(Length::Fill).height(Length::Fill).style(fill(Color::from_rgba8(15, 23, 42, 0.5)))).on_press(Msg::Kho(Kho::Close)),
        container(card).center(Length::Fill),
    ].into())
}
