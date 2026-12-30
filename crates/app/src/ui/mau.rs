//! Bảng chọn slide mẫu: lưới ảnh xem trước theo nhóm, bấm một mẫu là chèn sau slide đang chọn.

use super::style::*;
use crate::app::{App, Msg};
use crate::mauctl::Mau;
use iced::widget::{button, column, container, image, mouse_area, row, scrollable, text, Column, Row, Space};
use iced::{Alignment, Color, Element, Length};

fn tile<'a>(m: &'a ai::mau::Mau, h: &'a image::Handle, w: f32) -> Element<'a, Msg> {
    let p = pal();
    let ih = w * 9.0 / 16.0;
    let face = column![
        container(image(h.clone()).width(w).height(ih).content_fit(iced::ContentFit::Cover)).clip(true).style(move |_| container::Style {
            border: iced::Border { color: p.line, width: 1.0, radius: 10.0.into() }, ..Default::default()
        }),
        text(m.title.clone()).size(13.5).font(SEMI).color(p.ink),
    ].spacing(8);
    button(face).padding(6).width(w + 12.0).style(|_, s| {
        let p = pal();
        button::Style {
            background: Some(if matches!(s, button::Status::Hovered) { p.blue_soft } else { Color::TRANSPARENT }.into()),
            border: iced::Border { radius: 14.0.into(), ..Default::default() }, ..Default::default()
        }
    }).on_press(Msg::Mau(Mau::Insert(m.id.clone()))).into()
}

fn flush<'a>(line: &mut Vec<Element<'a, Msg>>, body: Column<'a, Msg>) -> Column<'a, Msg> {
    if line.is_empty() { return body }
    body.push(Row::with_children(std::mem::take(line)).spacing(8))
}

pub fn layer(a: &App) -> Option<Element<'_, Msg>> {
    if !a.mau.open { return None }
    let cw = (a.size.width * 0.92).min(1060.0);
    let cols = if cw > 900.0 { 4 } else if cw > 640.0 { 3 } else { 2 };
    let tw = ((cw - 56.0 - 8.0 * (cols as f32 - 1.0)) / cols as f32 - 12.0).floor();
    let p = pal();
    let head = row![
        text("Slide mẫu").size(20).font(BOLD).color(p.ink).width(Length::Fill),
        button(text("×").size(20).color(p.muted)).padding([0, 6]).style(flat).on_press(Msg::Mau(Mau::Close)),
    ].align_y(Alignment::Center);
    let mut body = Column::new().spacing(6);
    let mut group = "";
    let mut line: Vec<Element<Msg>> = vec![];
    for (m, h) in &a.mau.items {
        if m.group != group {
            body = flush(&mut line, body);
            group = &m.group;
            body = body.push(container(text(m.group.to_uppercase()).size(11.5).font(BOLD).color(p.muted2)).padding(iced::Padding { top: 12.0, left: 6.0, ..Default::default() }));
        }
        line.push(tile(m, h, tw));
        if line.len() == cols { body = flush(&mut line, body); }
    }
    body = flush(&mut line, body);
    let card = container(column![
        container(head).padding(iced::Padding { top: 22.0, right: 24.0, bottom: 8.0, left: 28.0 }),
        scrollable(container(body).padding(iced::Padding { top: 0.0, right: 22.0, bottom: 22.0, left: 22.0 })).height(Length::Fill),
    ]).width(cw).height(a.size.height * 0.86).style(pop(p.surface, p.line));
    Some(iced::widget::stack![
        mouse_area(container(Space::new()).width(Length::Fill).height(Length::Fill).style(fill(Color::from_rgba8(15, 23, 42, 0.5)))).on_press(Msg::Mau(Mau::Close)),
        container(card).center(Length::Fill),
    ].into())
}
