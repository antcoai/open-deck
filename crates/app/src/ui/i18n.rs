//! Tab Ngôn ngữ ở màn sửa: cột trái là danh sách ngôn ngữ của bộ slide, khung giữa là bảng dịch.

use super::icons as ic;
use super::style::*;
use crate::app::{App, Msg};
use crate::i18nctl::{Confirm, I18nMsg};
use edit::i18n::PRESET_LANGS;
use iced::widget::text::Wrapping;
use iced::widget::{button, checkbox, column, container, row, text, text_editor, text_input, Column, Row, Space};
use iced::{Alignment, Border, Element, Length, Padding};

fn go(m: I18nMsg) -> Msg { Msg::I18n(m) }

fn badge<'a>(s: String, on: bool) -> Element<'a, Msg> {
    let p = pal();
    container(text(s).size(11).font(BOLD).color(if on { p.on_acc } else { p.muted }).wrapping(Wrapping::None)).center_x(34).center_y(28).style(panel(if on { p.acc } else { tint(0.07) }, 7.0, None)).into()
}

/// Một dòng ngôn ngữ trong danh sách.
fn lang_row<'a>(code: String, name: String, sub: String, warn: bool, on: bool, m: Msg) -> Element<'a, Msg> {
    let p = pal();
    button(row![
        badge(code, on),
        column![
            text(name).size(13.5).font(if on { SEMI } else { MEDIUM }).color(p.ink).wrapping(Wrapping::None),
            text(sub).size(12).color(if warn { p.warn } else { p.muted }),
        ].spacing(1).width(Length::Fill),
    ].spacing(10).align_y(Alignment::Center)).width(Length::Fill).padding([8, 8]).clip(true).style(if on { rail_on } else { flat }).on_press(m).into()
}

fn full<'a>(t: &'a str, pri: bool, m: Option<Msg>) -> Element<'a, Msg> {
    button(container(text(t).size(13).font(SEMI).color(if m.is_none() { pal().muted2 } else if pri { pal().on_acc } else { pal().ink }).wrapping(Wrapping::None)).center_x(Length::Fill)).width(Length::Fill).padding([9, 8]).style(if pri { ink_pill } else { outline }).on_press_maybe(m).into()
}

/// Cột trái.
pub fn list(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let st = &a.i18n;
    let n = a.deck.as_ref().map(|d| d.slides.len()).unwrap_or(0);
    let cur = st.editing.as_ref().map(|t| t.lang.as_str());
    let shown = |on: bool| if on { " · đang chiếu" } else { "" };
    let mut c = Column::new().spacing(2).padding(Padding { top: 12.0, right: 10.0, bottom: 12.0, left: 8.0 });
    c = c.push(container(text(if st.langs.is_empty() { "Ngôn ngữ".to_string() } else { format!("{} ngôn ngữ", st.langs.len() + 1) }).size(15).font(SEMI).color(p.ink)).padding(Padding { left: 8.0, bottom: 6.0, ..Padding::ZERO }));
    c = c.push(lang_row("Gốc".into(), "Bản gốc".into(), format!("{n} slide{}", shown(st.active_lang.is_none() && !st.langs.is_empty())), false, cur.is_none(), go(I18nMsg::Edit(None))));
    for l in &st.langs {
        let (d, t) = st.done.get(&l.lang).copied().unwrap_or((0, 0));
        let stale = st.stale_counts.get(&l.lang).copied().unwrap_or(0);
        let sub = if st.busy && st.ai_target == l.lang { format!("AI đang dịch… {} giây", st.ai_started.map(|x| x.elapsed().as_secs()).unwrap_or(0)) }
            else if st.queue.contains(&l.lang) { "Chờ dịch".into() }
            else if stale > 0 { format!("{stale} slide gốc đã đổi") }
            else if d == t { format!("Đã dịch xong{}", shown(st.active_lang.as_deref() == Some(l.lang.as_str()))) }
            else { format!("Đã dịch {d}/{t}{}", shown(st.active_lang.as_deref() == Some(l.lang.as_str()))) };
        c = c.push(lang_row(l.lang.to_ascii_uppercase(), l.label.clone(), sub, stale > 0 && !st.busy, cur == Some(l.lang.as_str()), go(I18nMsg::Edit(Some(l.lang.clone())))));
    }
    if st.busy { c = c.push(container(full("Dừng dịch", false, Some(go(I18nMsg::CancelAi)))).padding([6, 0])) }
    if !st.error.is_empty() {
        c = c.push(container(text(st.error.clone()).size(12.5).color(p.danger)).width(Length::Fill).padding([8, 10]).style(panel(p.danger_bg, 8.0, None)));
    }
    if st.adding || st.langs.is_empty() {
        let mut chips = Row::new().spacing(6);
        for &(code, label) in PRESET_LANGS.iter().filter(|(c, _)| !st.langs.iter().any(|l| l.lang == *c)) {
            let on = st.picked.contains(code);
            chips = chips.push(button(text(label).size(12.5).font(if on { SEMI } else { UI }).wrapping(Wrapping::None)).padding([5, 10]).style(move |_, s| {
                let p = pal();
                button::Style {
                    background: Some(if on { p.acc } else if matches!(s, button::Status::Hovered) { tint(0.11) } else { tint(0.055) }.into()),
                    text_color: if on { p.on_acc } else { p.ink }, border: Border { radius: 999.0.into(), ..Default::default() }, ..Default::default()
                }
            }).on_press(go(I18nMsg::Pick(code.into()))));
        }
        let ready = !st.picked.is_empty() || !st.other.trim().is_empty();
        c = c.push(container(column![
            text("Thêm ngôn ngữ").size(13).font(SEMI).color(p.ink),
            text("Chọn một hoặc nhiều. Slide gốc giữ nguyên.").size(12).color(p.muted),
            chips.wrap().vertical_spacing(6),
            text_input("Mã khác, vd: lo, km", &st.other).on_input(|s| go(I18nMsg::Other(s))).padding([8, 10]).size(13).style(input),
            full("Dịch bằng AI", true, ready.then_some(go(I18nMsg::Add(true)))),
            full("Tự dịch", false, ready.then_some(go(I18nMsg::Add(false)))),
            if st.langs.is_empty() { Element::from(Space::new()) } else { full("Huỷ", false, Some(go(I18nMsg::Adding(false)))) },
        ].spacing(8)).padding(Padding { top: 12.0, right: 2.0, bottom: 0.0, left: 8.0 }));
    } else {
        c = c.push(button(row![container(icon(ic::BADD, 16.0, p.ico)).center_x(34), text("Thêm ngôn ngữ").size(13.5).font(MEDIUM).color(p.ink).wrapping(Wrapping::None)].spacing(10).align_y(Alignment::Center)).width(Length::Fill).padding([9, 8]).style(flat).on_press(go(I18nMsg::Adding(true))));
        c = c.push(container(checkbox(st.audience_open).label("Khán giả tự chọn ngôn ngữ trên điện thoại").on_toggle(|_| go(I18nMsg::ToggleAudienceOpen)).size(16).text_size(12.5)).padding(Padding { top: 14.0, right: 4.0, bottom: 0.0, left: 8.0 }));
    }
    crate::ui::style::scroll(c).height(Length::Fill).into()
}

/// Bảng dịch ở khung giữa.
pub fn table(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let st = &a.i18n;
    let Some(tr) = &st.editing else { return Space::new().into() };
    let code = tr.lang.clone();
    let working = (st.busy && st.ai_target == code) || st.queue.contains(&code);
    let (d, t) = st.done.get(&code).copied().unwrap_or((0, 0));
    let btn = |s: &'static str, red: bool, m: I18nMsg| button(text(s).size(13).font(MEDIUM).color(if red { p.danger } else { p.ink }).wrapping(Wrapping::None)).padding([7, 13]).style(outline).on_press(go(m));
    let head = row![
        column![
            text(tr.label.clone()).size(22).font(SEMI).color(p.ink),
            text(format!("Đã dịch {d}/{t} đoạn. Chữ bạn gõ được lưu ngay.")).size(12.5).color(p.muted),
        ].spacing(2).width(Length::Fill),
        if working { Element::from(Space::new()) } else {
            btn(if st.confirm == Some(Confirm::Translate(code.clone())) { "Ghi đè bản hiện tại?" } else if d == 0 { "Dịch bằng AI" } else { "AI dịch lại" }, false, I18nMsg::Translate(code.clone())).into()
        },
        btn(if st.confirm == Some(Confirm::Delete(code.clone())) { "Bấm lần nữa để xoá" } else { "Xoá" }, true, I18nMsg::Delete(code.clone())),
    ].spacing(8).align_y(Alignment::Center);
    let (c1, c2) = (code.clone(), code.clone());
    let opts = row![
        checkbox(st.active_lang.as_deref() == Some(code.as_str())).label("Trình chiếu bằng ngôn ngữ này").on_toggle(move |on| go(I18nMsg::SelectLang(on.then(|| c1.clone())))).size(16).text_size(13),
        checkbox(st.audience_open && st.audience_allowed.contains(&code)).label("Cho khán giả chọn").on_toggle_maybe(st.audience_open.then_some(move |_| go(I18nMsg::ToggleAudienceLang(c2.clone())))).size(16).text_size(13),
    ].spacing(22);
    let mut c = column![head, opts].spacing(14);
    if working {
        c = c.push(container(text(if st.queue.contains(&code) { "Đang chờ tới lượt dịch." } else { "AI đang dịch, xong sẽ hiện ở đây." }).size(14).color(p.muted)).center_x(Length::Fill).padding(60));
    } else {
        // chọn slide: chấm cam là chưa dịch đủ
        let slides = a.deck.as_ref().map(|d| d.slides.as_slice()).unwrap_or(&[]);
        let mut nav = Row::new().spacing(4);
        for i in 0..slides.len() {
            let on = i == st.edit_slide;
            nav = nav.push(button(row![
                text((i + 1).to_string()).size(12.5).font(if on { SEMI } else { UI }).color(if on { p.ink } else { p.muted }),
                container(Space::new()).width(5).height(5).style(panel(if st.slide_done(i) { iced::Color::TRANSPARENT } else { p.warn }, 3.0, None)),
            ].spacing(4).align_y(Alignment::Center)).padding([5, 9]).style(if on { rail_on } else { flat }).on_press(go(I18nMsg::EditSlide(i))));
        }
        let title = slides.get(st.edit_slide).map(|s| s.title.clone()).unwrap_or_default();
        c = c.push(nav.wrap());
        c = c.push(row![
            container(super::deckview::thumb_face(a, st.edit_slide, 176.0, false)).clip(true).style(panel(p.surface, 8.0, None)),
            column![text(format!("Slide {}", st.edit_slide + 1)).size(12.5).color(p.muted), text(title).size(15).font(SEMI).color(p.ink)].spacing(2),
        ].spacing(14).align_y(Alignment::Center));
        if st.slide_stale() {
            c = c.push(container(row![
                text("Chữ gốc của slide này đã đổi sau khi dịch.").size(12.5).color(p.warn).width(Length::Fill),
                btn("Bản dịch vẫn đúng", false, I18nMsg::Reviewed),
            ].align_y(Alignment::Center)).padding([6, 12]).style(panel(p.warn_bg, 8.0, None)));
        }
        let col = |s: String| text(s).size(12.5).font(MEDIUM).color(p.muted).width(Length::FillPortion(1));
        let mut rows = column![row![col("Bản gốc".into()), col(tr.label.clone())].spacing(16)].spacing(12);
        for (i, l) in st.lines.iter().enumerate() {
            rows = rows.push(row![
                column![text(l.kind).size(11.5).color(p.muted2), text(l.source.clone()).size(13.5).color(p.ink).line_height(1.4)].spacing(2).width(Length::FillPortion(1)),
                container(text_editor(&l.text).placeholder("Nhập bản dịch").on_action(move |x| go(I18nMsg::EditText(i, x))).size(13.5).padding([8, 10]).style(editor_plain))
                    .width(Length::FillPortion(1)).style(panel(tint(0.045), 8.0, None)),
            ].spacing(16));
        }
        if st.lines.is_empty() { rows = rows.push(text("Slide này không có chữ.").size(13.5).color(p.muted)) }
        c = c.push(container(rows).padding(18).width(Length::Fill).style(panel(p.surface, 12.0, None)));
    }
    crate::ui::style::scroll(container(container(c).max_width(860)).center_x(Length::Fill).padding([24, 28])).height(Length::Fill).width(Length::Fill).into()
}
