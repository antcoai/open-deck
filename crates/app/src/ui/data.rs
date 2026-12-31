//! Màn "Dữ liệu": mọi kết quả đố vui, biểu mẫu thu thập và khảo sát đã lưu trên máy (của mọi bộ slide).
//! Lọc, tìm, xem từng người, xoá một người hoặc cả lần chạy, xuất CSV / Markdown, xuất gộp danh bạ.

use super::style::*;
use crate::app::{App, Msg};
use crate::formsctl::DEd;
use crate::library::when;
use deck::forms::{FormKind, QType};
use iced::widget::{button, column, container, row, text, text_input, Column, Row, Space};
use iced::{Alignment, Border, Color, Element, Length};
use remote::FormRun;
use std::path::PathBuf;

fn chip<'a>(label: String, on: bool, m: Msg) -> Element<'a, Msg> {
    button(text(label).size(12.5).font(if on { SEMI } else { UI })).padding([5, 12]).on_press(m)
        .style(move |_, s| {
            let p = pal();
            button::Style {
                background: Some(if on { p.acc } else if matches!(s, button::Status::Hovered) { p.hov } else { tint(0.055) }.into()),
                text_color: if on { p.on_acc } else { p.ink },
                border: Border { color: if on { p.acc } else { tint(0.0) }, width: 1.0, radius: 999.0.into() }, ..Default::default()
            }
        }).into()
}

fn kind_color(k: FormKind) -> Color {
    match k { FormKind::Survey => rgb(0x2563eb), FormKind::Quiz => rgb(0xd97706), FormKind::Collect => rgb(0x059669) }
}

fn badge<'a>(k: FormKind) -> Element<'a, Msg> {
    let c = kind_color(k);
    container(text(format!("{} {}", k.icon(), k.label())).size(11).font(SEMI).color(c)).padding([2, 8])
        .style(panel(Color { a: 0.08, ..c }, 999.0, Some(Color { a: 0.3, ..c }))).into()
}

fn ms(t: i64) -> String { when(t.max(0) as u64) }

fn people(r: &FormRun) -> String {
    match r.form.kind {
        FormKind::Quiz => format!("{} người chơi", r.players.len().max(r.responders)),
        FormKind::Collect => format!("{} người đăng ký", r.responders),
        FormKind::Survey => format!("{} người trả lời", r.responders),
    }
}

fn list_item<'a>(p: &'a PathBuf, r: &'a FormRun, on: bool) -> Element<'a, Msg> {
    let pl = pal();
    let deck = if r.deck_title.is_empty() { "Bộ slide không rõ tên".to_string() } else { r.deck_title.clone() };
    let body = column![
        row![badge(r.form.kind), Space::new().width(Length::Fill), text(ms(r.started_at)).size(11.5).color(pl.muted2)].align_y(Alignment::Center),
        text(r.form.display_title()).size(14).font(SEMI).color(pl.ink),
        text(format!("{deck} · {}", people(r))).size(12).color(pl.muted2),
    ].spacing(5);
    button(body).width(Length::Fill).padding([10, 12]).on_press(Msg::Data(DEd::Select(Some(p.clone()))))
        .style(move |_, s| {
            let pl = pal();
            button::Style {
                background: Some(if on { pl.blue_soft } else if matches!(s, button::Status::Hovered) { pl.hov } else { pl.surface }.into()),
                text_color: pl.ink, border: Border { color: if on { pl.blue } else { pl.line }, width: 1.0, radius: 10.0.into() }, ..Default::default()
            }
        }).into()
}

fn cell<'a>(t: String, w: Length, strong: bool) -> Element<'a, Msg> {
    let p = pal();
    container(text(t).size(12.5).font(if strong { SEMI } else { UI }).color(if strong { p.ink } else { p.muted })).width(w).padding([7, 8]).into()
}

fn head_cell<'a>(t: String, w: Length) -> Element<'a, Msg> {
    let p = pal();
    container(text(t).size(11.5).font(BOLD).color(p.muted2)).width(w).padding([7, 8]).into()
}

/// Nút xoá có hỏi lại (bấm lần hai mới xoá).
fn del_btn<'a>(armed: bool, m: Msg) -> Element<'a, Msg> {
    let p = pal();
    let b = button(text(if armed { "Bấm lần nữa để xoá" } else { "Xoá" }).size(12).color(if armed { Color::WHITE } else { p.danger })).padding([4, 9]).on_press(m);
    if armed { b.style(|_, _| { let p = pal(); button::Style { background: Some(p.danger.into()), text_color: Color::WHITE, border: Border { radius: 7.0.into(), ..Default::default() }, ..Default::default() } }).into() } else { b.style(flat).into() }
}

/// Chữ trả lời của một người cho một câu.
fn answer_text(r: &FormRun, qi: usize, voter: &str) -> String {
    let q = &r.form.questions[qi];
    r.responses[qi].iter().filter(|x| x.voter == voter).map(|x| match q.kind {
        QType::Single | QType::Multi => x.value.as_array().map(|a| a.iter().filter_map(|i| i.as_u64().and_then(|i| q.options.get(i as usize).cloned())).collect::<Vec<_>>().join(", ")).unwrap_or_default(),
        QType::Scale => x.value.as_u64().map(|v| v.to_string()).unwrap_or_default(),
        _ => x.value.as_str().unwrap_or("").to_string(),
    }).collect::<Vec<_>>().join(", ")
}

fn table<'a>(head: Vec<(String, Length)>, rows: Vec<(Vec<(String, Length, bool)>, Option<Element<'a, Msg>>)>) -> Element<'a, Msg> {
    let p = pal();
    let mut c = Column::new();
    let mut h = Row::new();
    for (t, w) in head { h = h.push(head_cell(t, w)) }
    c = c.push(container(h.push(Space::new().width(150))).style(fill(p.surface2)));
    for (cells, action) in rows {
        let mut r = Row::new().align_y(Alignment::Center);
        for (t, w, strong) in cells { r = r.push(cell(t, w, strong)) }
        r = r.push(container(action.unwrap_or_else(|| Space::new().into())).width(150).align_x(iced::alignment::Horizontal::Right));
        c = c.push(container(Space::new()).height(1).width(Length::Fill).style(fill(p.line)));
        c = c.push(r);
    }
    container(c).width(Length::Fill).style(panel(p.surface, 10.0, Some(p.line))).into()
}

fn detail<'a>(a: &'a App, p: &'a PathBuf, r: &'a FormRun) -> Element<'a, Msg> {
    let pl = pal();
    let d = &a.forms.data;
    let armed_run = d.confirm.as_ref() == Some(&(p.clone(), None));
    let armed = |v: &str| d.confirm.as_ref().is_some_and(|(cp, cv)| cp == p && cv.as_deref() == Some(v));
    let span = if r.ended_at > 0 { format!("{} → {}", ms(r.started_at), ms(r.ended_at).split(' ').next().unwrap_or("")) } else { ms(r.started_at) };
    let mut c = column![
        row![badge(r.form.kind), text(span).size(12).color(pl.muted2)].spacing(10).align_y(Alignment::Center),
        text(r.form.display_title()).size(22).font(BOLD).color(pl.ink),
        text(format!("{} · {}", if r.deck_title.is_empty() { "Bộ slide không rõ tên" } else { r.deck_title.as_str() }, people(r))).size(13).color(pl.muted),
        row![
            button(text("Xuất CSV (Excel)").size(12.5)).padding([6, 12]).style(small).on_press(Msg::FormExport(Some(p.clone()), true)),
            button(text("Xuất Markdown").size(12.5)).padding([6, 12]).style(small).on_press(Msg::FormExport(Some(p.clone()), false)),
            Space::new().width(Length::Fill),
            del_btn(armed_run, Msg::Data(DEd::DelRun(p.clone()))),
        ].spacing(8).align_y(Alignment::Center),
    ].spacing(8);
    let fill_w = Length::FillPortion(3);
    match r.form.kind {
        FormKind::Quiz => {
            c = c.push(text("Bảng xếp hạng").size(15).font(SEMI).color(pl.ink));
            let n = r.form.questions.len();
            let rows = r.leaderboard().into_iter().enumerate().map(|(i, x)| {
                let act = del_btn(armed(&x.voter), Msg::Data(DEd::DelVoter(p.clone(), x.voter.clone())));
                (vec![(format!("{}", i + 1), Length::Fixed(56.0), true), (if x.name.is_empty() { "—".into() } else { x.name.clone() }, fill_w, true),
                    (x.score.to_string(), Length::Fixed(90.0), true), (format!("{}/{n}", x.correct), Length::Fixed(90.0), false)], Some(act))
            }).collect::<Vec<_>>();
            if rows.is_empty() { c = c.push(text("Chưa có người chơi.").size(13).color(pl.muted)) } else {
                c = c.push(table(vec![("HẠNG".into(), Length::Fixed(56.0)), ("BIỆT DANH".into(), fill_w), ("ĐIỂM".into(), Length::Fixed(90.0)), ("ĐÚNG".into(), Length::Fixed(90.0))], rows));
            }
            c = c.push(text("Câu hỏi").size(15).font(SEMI).color(pl.ink));
            for (qi, q) in r.form.questions.iter().enumerate() {
                let right = r.responses[qi].iter().filter(|x| x.points.unwrap_or(0) > 0).count();
                let total = r.answered_count(qi);
                let ok: Vec<String> = q.correct.iter().filter_map(|&i| q.options.get(i as usize).cloned()).collect();
                c = c.push(container(column![
                    text(format!("Câu {}. {}", qi + 1, q.text)).size(13.5).font(SEMI).color(pl.ink),
                    text(format!("Đáp án: {} · {right}/{total} người trả lời đúng", ok.join(", "))).size(12.5).color(pl.muted),
                ].spacing(3)).padding([9, 12]).width(Length::Fill).style(panel(pl.surface, 10.0, Some(pl.line))));
            }
        }
        FormKind::Collect => {
            let qs = &r.form.questions;
            let w = |i: usize| if qs[i].kind.is_contact() { Length::FillPortion(3) } else { Length::FillPortion(2) };
            let mut head = vec![("#".to_string(), Length::Fixed(40.0)), ("THỜI GIAN".into(), Length::Fixed(120.0))];
            head.extend(qs.iter().enumerate().map(|(i, q)| (q.text.to_uppercase(), w(i))));
            let rows = r.voters().into_iter().enumerate().map(|(n, (v, at))| {
                let mut cells = vec![(format!("{}", n + 1), Length::Fixed(40.0), false), (ms(at), Length::Fixed(120.0), false)];
                cells.extend((0..qs.len()).map(|qi| (answer_text(r, qi, &v), w(qi), qs[qi].kind == QType::Name)));
                (cells, Some(del_btn(armed(&v), Msg::Data(DEd::DelVoter(p.clone(), v.clone())))))
            }).collect::<Vec<_>>();
            if !r.form.consent.is_empty() {
                c = c.push(text(format!("Người gửi đã đồng ý: “{}”", r.form.consent)).size(12).color(pl.muted2));
            }
            if rows.is_empty() { c = c.push(text("Chưa có ai gửi thông tin.").size(13).color(pl.muted)) } else { c = c.push(table(head, rows)) }
            c = c.push(text("“Xoá” ở từng dòng xoá hẳn thông tin của người đó khỏi máy này (khi họ yêu cầu).").size(12).color(pl.muted2));
        }
        FormKind::Survey => {
            for (qi, q) in r.form.questions.iter().enumerate() {
                let s = r.summary(qi, 12);
                let mut col = column![
                    text(format!("Câu {}. {}", qi + 1, q.text)).size(13.5).font(SEMI).color(pl.ink),
                    text(format!("{} · {} người trả lời", q.kind.label(), r.answered_count(qi))).size(12).color(pl.muted2),
                ].spacing(4);
                match q.kind {
                    QType::Single | QType::Multi => {
                        let counts: Vec<u64> = s["counts"].as_array().map(|a| a.iter().map(|x| x.as_u64().unwrap_or(0)).collect()).unwrap_or_default();
                        for (o, n) in q.options.iter().zip(counts) { col = col.push(text(format!("• {o}: {n}")).size(12.5).color(pl.muted)) }
                    }
                    QType::Scale => col = col.push(text(format!("Trung bình: {}", s["avg"].as_f64().map(|x| format!("{x:.1}").replace('.', ",")).unwrap_or_else(|| "—".into()))).size(12.5).color(pl.muted)),
                    QType::Wordcloud => {
                        let w: Vec<String> = s["words"].as_array().into_iter().flatten().map(|w| format!("{} ({})", w["text"].as_str().unwrap_or(""), w["count"])).collect();
                        col = col.push(text(w.join(", ")).size(12.5).color(pl.muted));
                    }
                    _ => for it in s["items"].as_array().into_iter().flatten() { col = col.push(text(format!("• {}", it["text"].as_str().unwrap_or(""))).size(12.5).color(pl.muted)) },
                }
                c = c.push(container(col).padding([9, 12]).width(Length::Fill).style(panel(pl.surface, 10.0, Some(pl.line))));
            }
        }
    }
    c.into()
}

pub fn view(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let d = &a.forms.data;
    let vis = d.visible();
    let n_collect = vis.iter().filter(|x| x.1.form.kind == FormKind::Collect).count();
    let mut filters = row![chip(format!("Tất cả ({})", d.runs.len()), d.filter.is_none(), Msg::Data(DEd::Filter(None)))].spacing(6).align_y(Alignment::Center);
    for k in FormKind::ALL {
        let n = d.runs.iter().filter(|x| x.1.form.kind == k).count();
        filters = filters.push(chip(format!("{} {} ({n})", k.icon(), k.label()), d.filter == Some(k), Msg::Data(DEd::Filter(Some(k)))));
    }
    let top = column![
        row![
            column![
                text("Dữ liệu tương tác").size(24).font(BOLD).color(p.ink),
                text("Kết quả đố vui, thông tin khán giả để lại và khảo sát của mọi buổi trình chiếu. Chỉ lưu trên máy này, không nằm trong bộ slide.").size(13).color(p.muted),
            ].spacing(4).width(Length::Fill),
            button(text("Xuất danh bạ (CSV)").size(13).font(SEMI)).padding([8, 14]).style(ink_pill).on_press_maybe((n_collect > 0).then_some(Msg::Data(DEd::Contacts))),
            button(text("Làm mới").size(13)).padding([8, 12]).style(small).on_press(Msg::Data(DEd::Refresh)),
        ].spacing(8).align_y(Alignment::Center),
        row![
            filters,
            Space::new().width(Length::Fill),
            text_input("Tìm theo tên, email, biểu mẫu, bộ slide…", &d.query).on_input(|s| Msg::Data(DEd::Query(s))).size(13).padding([7, 11]).width(300).style(input),
        ].spacing(10).align_y(Alignment::Center),
    ].spacing(14);
    let mut list = Column::new().spacing(8);
    if vis.is_empty() {
        list = list.push(container(text(if d.runs.is_empty() {
            "Chưa có dữ liệu. Khi bạn mở đố vui, biểu mẫu thu thập hay khảo sát lúc trình chiếu (popup “Tương tác”), kết quả sẽ được lưu ở đây."
        } else { "Không có kết quả khớp." }).size(13).color(p.muted).line_height(1.5)).padding([12, 4]));
    }
    for (pt, r) in &vis { list = list.push(list_item(pt, r, d.sel.as_ref() == Some(pt))) }
    let right: Element<Msg> = match d.selected() {
        Some((pt, r)) => detail(a, pt, r),
        None => container(text("Chọn một mục bên trái để xem chi tiết.").size(13.5).color(p.muted)).padding([30, 10]).into(),
    };
    let body = row![
        crate::ui::style::scroll(container(list).padding(iced::Padding { top: 0.0, right: 10.0, bottom: 20.0, left: 0.0 })).width(340).height(Length::Fill),
        container(Space::new()).width(1).height(Length::Fill).style(fill(p.hair)),
        crate::ui::style::scroll(container(right).padding([0, 22]).width(Length::Fill)).width(Length::Fill).height(Length::Fill),
    ].spacing(14);
    container(column![top, body].spacing(18)).padding([28, 30]).width(Length::Fill).height(Length::Fill).style(fill(p.bg)).into()
}
