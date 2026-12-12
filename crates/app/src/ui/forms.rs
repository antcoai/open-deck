//! Màn Sửa → thẻ "Biểu mẫu": danh sách biểu mẫu của bộ slide (cột trái) và trình soạn (khung giữa),
//! kèm bảng kết quả đã lưu.

use super::style::*;
use crate::app::{App, Msg};
use crate::formsctl::FEd;
use deck::forms::{Form, FormQuestion, QType, MAX_OPTIONS, MAX_QUESTIONS};
use iced::widget::{button, checkbox, column, container, pick_list, row, scrollable, text, text_input, Column, Space};
use iced::{Alignment, Border, Color, Element, Length};

#[derive(Debug, Clone, PartialEq)]
struct Opt { id: usize, label: String }
impl std::fmt::Display for Opt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.label) }
}

fn pick_style(t: &iced::Theme, st: pick_list::Status) -> pick_list::Style {
    let mut x = pick_list::default(t, st);
    x.background = Color::WHITE.into();
    x.border = Border { color: LINE2, width: 1.0, radius: 8.0.into() };
    x.text_color = INK;
    x
}

fn icon_btn<'a>(label: &'a str, m: Option<Msg>) -> Element<'a, Msg> {
    let b = button(container(text(label).size(13).color(MUTED)).center(26)).padding(0).width(28).height(28).style(flat_muted);
    match m { Some(m) => b.on_press(m).into(), None => b.into() }
}

fn chip<'a>(label: String, on: bool, m: Msg) -> Element<'a, Msg> {
    button(text(label).size(12.5).font(if on { SEMI } else { UI })).padding([5, 11]).on_press(m)
        .style(move |_, s| button::Style {
            background: Some(if on { BLUE_SOFT } else if matches!(s, button::Status::Hovered) { HOV } else { Color::WHITE }.into()),
            text_color: if on { BLUE } else { INK },
            border: Border { color: if on { BLUE } else { LINE2 }, width: 1.0, radius: 999.0.into() }, ..Default::default()
        }).into()
}

fn slide_label(a: &App, s: usize) -> String {
    match a.deck.as_ref().and_then(|d| d.slides.get(s.wrapping_sub(1))) {
        Some(sl) if s > 0 => format!("Slide {s} — {}", sl.title.chars().take(40).collect::<String>()),
        _ => "Không gắn slide".into(),
    }
}

/// Cột trái: danh sách biểu mẫu.
pub fn list(a: &App) -> Element<'_, Msg> {
    let forms = &a.engage.forms;
    let sel = a.forms.sel.min(forms.len().saturating_sub(1));
    let mut c = Column::new().spacing(6).padding(iced::Padding { top: 10.0, right: 10.0, bottom: 10.0, left: 10.0 });
    if forms.is_empty() {
        c = c.push(container(column![
            text("Chưa có biểu mẫu").size(14).font(SEMI).color(INK),
            text("Tạo bình chọn, khảo sát, đám mây từ… để khán giả trả lời bằng điện thoại khi bạn trình chiếu.").size(12.5).color(MUTED).line_height(1.45),
        ].spacing(6)).padding([8, 6]));
    }
    for (i, f) in forms.iter().enumerate() {
        let on = i == sel && a.forms.results.is_none();
        let meta = format!("{}{} · {} câu", if f.slide > 0 { format!("Slide {}", f.slide) } else { "Không gắn slide".into() }, if f.auto_open { " · ⚡" } else { "" }, f.questions.len());
        let warn = f.problem().is_some();
        let mut body = column![
            row![text(f.display_title()).size(13.5).font(SEMI).color(INK).width(Length::Fill), if warn { text("●").size(10).color(rgb(0xd97706)) } else { text("") }].align_y(Alignment::Center),
            text(meta).size(11.5).color(MUTED2),
        ].spacing(3);
        if on {
            body = body.push(row![
                icon_btn("↑", (i > 0).then_some(Msg::Forms(FEd::Move(i, -1)))),
                icon_btn("↓", (i + 1 < forms.len()).then_some(Msg::Forms(FEd::Move(i, 1)))),
                icon_btn("⧉", Some(Msg::Forms(FEd::Dup(i)))),
                Space::new().width(Length::Fill),
                button(text("Xoá").size(12).color(RED)).padding([4, 8]).style(flat).on_press(Msg::Forms(FEd::Del(i))),
            ].spacing(2).align_y(Alignment::Center));
        }
        c = c.push(button(body).width(Length::Fill).padding([9, 10]).on_press(Msg::Forms(FEd::Select(i)))
            .style(move |_, s| button::Style {
                background: Some(if on { BLUE_SOFT } else if matches!(s, button::Status::Hovered) { HOV } else { Color::WHITE }.into()),
                text_color: INK, border: Border { color: if on { BLUE } else { LINE }, width: 1.0, radius: 10.0.into() }, ..Default::default()
            }));
    }
    let n_res = a.forms.results.as_ref().map(|r| r.len());
    column![
        scrollable(c).height(Length::Fill),
        container(column![
            button(container(row![text("+").size(16), text("Biểu mẫu mới").size(14).font(SEMI)].spacing(6).align_y(Alignment::Center)).center_x(Length::Fill))
                .width(Length::Fill).height(36).padding(0).on_press(Msg::Forms(FEd::New)).style(small),
            button(container(text(match n_res { Some(_) => "‹ Quay lại soạn".to_string(), None => "Kết quả đã lưu".to_string() }).size(13).color(MUTED)).center_x(Length::Fill))
                .width(Length::Fill).height(32).padding(0).style(flat).on_press(Msg::Forms(FEd::Results(n_res.is_none()))),
        ].spacing(6)).padding(8),
    ].into()
}

fn type_opts() -> Vec<Opt> { QType::ALL.iter().enumerate().map(|(i, k)| Opt { id: i, label: format!("{}  {}", k.icon(), k.label()) }).collect() }

fn question<'a>(qi: usize, q: &'a FormQuestion, n: usize) -> Element<'a, Msg> {
    let kinds = type_opts();
    let cur = kinds.iter().find(|o| QType::ALL[o.id] == q.kind).cloned();
    let head = row![
        container(text(format!("{}", qi + 1)).size(12).font(BOLD).color(Color::WHITE)).center(24).style(panel(INK, 12.0, None)),
        pick_list(kinds, cur, move |o: Opt| Msg::Forms(FEd::QKind(qi, QType::ALL[o.id]))).text_size(13).padding([5, 10]).style(pick_style),
        Space::new().width(Length::Fill),
        icon_btn("↑", (qi > 0).then_some(Msg::Forms(FEd::QMove(qi, -1)))),
        icon_btn("↓", (qi + 1 < n).then_some(Msg::Forms(FEd::QMove(qi, 1)))),
        icon_btn("⧉", (n < MAX_QUESTIONS).then_some(Msg::Forms(FEd::QDup(qi)))),
        icon_btn("✕", (n > 1).then_some(Msg::Forms(FEd::QDel(qi)))),
    ].spacing(8).align_y(Alignment::Center);
    let mut c = column![
        head,
        text_input("Nhập câu hỏi…", &q.text).on_input(move |s| Msg::Forms(FEd::QText(qi, s))).size(15).padding([9, 11]).style(input),
    ].spacing(10);
    match q.kind {
        QType::Single | QType::Multi => {
            for (j, o) in q.options.iter().enumerate() {
                let mark = container(Space::new()).width(14).height(14).style(panel(Color::WHITE, if q.kind == QType::Multi { 3.0 } else { 7.0 }, Some(LINE2)));
                let mut r = row![mark, text_input(&format!("Lựa chọn {}", j + 1), o).on_input(move |s| Msg::Forms(FEd::QOpt(qi, j, s))).size(13.5).padding([7, 10]).style(input)].spacing(9).align_y(Alignment::Center);
                r = r.push(icon_btn("✕", (q.options.len() > 2).then_some(Msg::Forms(FEd::QDelOpt(qi, j)))));
                c = c.push(r);
            }
            let mut foot = row![].spacing(10).align_y(Alignment::Center);
            if q.options.len() < MAX_OPTIONS {
                foot = foot.push(button(text("+ Thêm lựa chọn").size(13).color(BLUE)).padding([4, 2]).style(|_, _| button::Style::default()).on_press(Msg::Forms(FEd::QAddOpt(qi))));
            }
            if q.kind == QType::Multi {
                let n = q.options.len();
                let opts: Vec<Opt> = std::iter::once(Opt { id: 0, label: "Không giới hạn".into() }).chain((1..n).map(|i| Opt { id: i, label: format!("Tối đa {i}") })).collect();
                let cur = opts.iter().find(|o| o.id == q.max_pick as usize).cloned().or_else(|| opts.first().cloned());
                foot = foot.push(Space::new().width(Length::Fill)).push(text("Mỗi người chọn").size(12.5).color(MUTED))
                    .push(pick_list(opts, cur, move |o: Opt| Msg::Forms(FEd::QMaxPick(qi, o.id as u32))).text_size(12.5).padding([4, 9]).style(pick_style));
            }
            c = c.push(foot);
        }
        QType::Wordcloud => {
            let w = q.word_limit() as u32;
            c = c.push(row![text("Mỗi người nhập tối đa").size(12.5).color(MUTED),
                chip("1 từ".into(), w == 1, Msg::Forms(FEd::QMaxWords(qi, 1))), chip("2 từ".into(), w == 2, Msg::Forms(FEd::QMaxWords(qi, 2))), chip("3 từ".into(), w == 3, Msg::Forms(FEd::QMaxWords(qi, 3)))]
                .spacing(6).align_y(Alignment::Center));
            c = c.push(text("Từ giống nhau được gộp lại; từ nhiều người nhập hiện to hơn. Bạn có thể ẩn từng từ khi chiếu.").size(12).color(MUTED2));
        }
        QType::Text => {
            c = c.push(text("Khán giả gõ tối đa 300 ký tự. Câu trả lời chỉ lên màn chiếu khi bạn bật “Hiện kết quả”, và có thể ẩn từng câu.").size(12).color(MUTED2).line_height(1.4));
        }
        QType::Scale => {
            let (lo, hi) = q.scale_range();
            c = c.push(row![text("Thang điểm").size(12.5).color(MUTED),
                chip("1 – 5".into(), (lo, hi) == (1, 5), Msg::Forms(FEd::QScale(qi, 1, 5))),
                chip("1 – 10".into(), (lo, hi) == (1, 10), Msg::Forms(FEd::QScale(qi, 1, 10))),
                chip("0 – 10".into(), (lo, hi) == (0, 10), Msg::Forms(FEd::QScale(qi, 0, 10)))].spacing(6).align_y(Alignment::Center));
            c = c.push(row![
                text_input(&format!("Nhãn mức {lo} (vd: Tệ)"), &q.min_label).on_input(move |s| Msg::Forms(FEd::QMinLabel(qi, s))).size(13).padding([7, 10]).style(input),
                text_input(&format!("Nhãn mức {hi} (vd: Tuyệt vời)"), &q.max_label).on_input(move |s| Msg::Forms(FEd::QMaxLabel(qi, s))).size(13).padding([7, 10]).style(input),
            ].spacing(10));
        }
    }
    let bad = q.problem().is_some() && !q.text.trim().is_empty();
    container(c).padding([14, 16]).width(Length::Fill).style(panel(Color::WHITE, 12.0, Some(if bad { rgb(0xf3b27a) } else { LINE }))).into()
}

fn editor<'a>(a: &'a App, f: &'a Form) -> Element<'a, Msg> {
    let total = a.deck.as_ref().map(|d| d.slides.len()).unwrap_or(0);
    let slides: Vec<Opt> = (0..=total).map(|s| Opt { id: s, label: slide_label(a, s) }).collect();
    let cur = slides.iter().find(|o| o.id == f.slide).cloned();
    let mut c = column![
        text_input("Tên biểu mẫu (vd: Khảo sát mở đầu)", &f.title).on_input(|s| Msg::Forms(FEd::Title(s))).size(22).padding([8, 0])
            .style(|t, s| { let mut x = input(t, s); x.border = Border { width: 0.0, ..x.border }; x.background = Color::TRANSPARENT.into(); x }),
        row![
            text("Gắn với").size(13).color(MUTED),
            pick_list(slides, cur, |o: Opt| Msg::Forms(FEd::Slide(o.id))).text_size(13).padding([5, 10]).style(pick_style),
            checkbox(f.auto_open).label("Tự mở khi chiếu tới slide này").on_toggle_maybe((f.slide > 0).then_some(|b| Msg::Forms(FEd::AutoOpen(b)))).size(16).text_size(13),
        ].spacing(10).align_y(Alignment::Center),
    ].spacing(10);
    if let Some(p) = f.problem() {
        c = c.push(container(text(format!("Chưa mở được khi chiếu — {p}")).size(12.5).color(rgb(0x92400e))).padding([7, 11]).width(Length::Fill).style(panel(rgb(0xfff7ed), 8.0, Some(rgb(0xfed7aa)))));
    }
    let n = f.questions.len();
    for (i, q) in f.questions.iter().enumerate() { c = c.push(question(i, q, n)); }
    if n < MAX_QUESTIONS {
        let mut add = row![text("Thêm câu").size(13).font(SEMI).color(MUTED)].spacing(6).align_y(Alignment::Center);
        for k in QType::ALL { add = add.push(button(text(format!("{} {}", k.icon(), k.label())).size(12.5)).padding([6, 11]).style(small).on_press(Msg::Forms(FEd::AddQ(k)))); }
        c = c.push(container(add.wrap().vertical_spacing(6)).padding([4, 0]));
    }
    c = c.push(text("Biểu mẫu được lưu vào bộ slide. Khi trình chiếu, mở nó trong nút “Tương tác” (hoặc để tự mở theo slide); khán giả quét QR để trả lời ẩn danh.").size(12).color(MUTED2).line_height(1.45));
    c.into()
}

fn results<'a>(a: &'a App, runs: &'a [(std::path::PathBuf, remote::FormRun)]) -> Element<'a, Msg> {
    let mut c = column![
        text("Kết quả đã lưu").size(22).font(BOLD).color(INK),
        text("Mỗi lần mở biểu mẫu khi trình chiếu được lưu riêng trên máy này (không nằm trong bộ slide, nên gửi bộ slide cho người khác không lộ câu trả lời).").size(12.5).color(MUTED).line_height(1.45),
    ].spacing(10);
    if runs.is_empty() { c = c.push(container(text("Chưa có kết quả nào.").size(13.5).color(MUTED)).padding([20, 0])) }
    for (p, r) in runs {
        let when = crate::library::when(r.started_at.max(0) as u64);
        c = c.push(container(row![
            column![
                text(r.form.display_title()).size(14).font(SEMI).color(INK),
                text(format!("{when} · {} người trả lời · {} câu", r.responders, r.form.questions.len())).size(12).color(MUTED2),
            ].spacing(3).width(Length::Fill),
            button(text("CSV").size(12.5)).padding([5, 11]).style(small).on_press(Msg::FormExport(Some(p.clone()), true)),
            button(text("Markdown").size(12.5)).padding([5, 11]).style(small).on_press(Msg::FormExport(Some(p.clone()), false)),
            button(text("Xoá").size(12.5).color(RED)).padding([5, 9]).style(flat).on_press(Msg::Forms(FEd::ResultDel(p.clone()))),
        ].spacing(6).align_y(Alignment::Center)).padding([10, 14]).width(Length::Fill).style(panel(Color::WHITE, 10.0, Some(LINE))));
    }
    let _ = a;
    c.into()
}

/// Khung giữa của thẻ "Biểu mẫu".
pub fn center(a: &App) -> Element<'_, Msg> {
    let inner: Element<Msg> = if let Some(runs) = &a.forms.results {
        results(a, runs)
    } else if let Some(f) = a.engage.forms.get(a.forms.sel.min(a.engage.forms.len().saturating_sub(1))) {
        editor(a, f)
    } else {
        column![
            text("Biểu mẫu tương tác").size(22).font(BOLD).color(INK),
            text("Soạn sẵn bình chọn, câu hỏi chọn nhiều, đám mây từ, ý kiến tự do hay thang điểm. Khi trình chiếu, khán giả quét QR và trả lời ngay trên điện thoại; kết quả hiện trực tiếp lên màn chiếu.").size(13.5).color(MUTED).line_height(1.5),
            button(text("+ Tạo biểu mẫu đầu tiên").size(14).font(SEMI)).padding([9, 16]).style(ink_pill).on_press(Msg::Forms(FEd::New)),
        ].spacing(14).into()
    };
    scrollable(container(container(inner).max_width(780)).center_x(Length::Fill).padding([24, 28])).height(Length::Fill).width(Length::Fill).into()
}
