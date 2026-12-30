//! Màn Sửa → thẻ "Biểu mẫu": danh sách biểu mẫu của bộ slide (cột trái) và trình soạn (khung giữa),
//! kèm bảng kết quả đã lưu.

use super::style::*;
use crate::app::{App, Msg};
use crate::formsctl::FEd;
use deck::forms::{Form, FormKind, FormQuestion, QType, MAX_OPTIONS, MAX_QUESTIONS, QUIZ_SECONDS};
use iced::widget::{button, checkbox, column, container, pick_list, row, scrollable, text, text_input, Column, Space};
use iced::{Alignment, Border, Color, Element, Length};

#[derive(Debug, Clone, PartialEq)]
struct Opt { id: usize, label: String }
impl std::fmt::Display for Opt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.label) }
}

fn pick_style(t: &iced::Theme, st: pick_list::Status) -> pick_list::Style {
    let p = pal();
    let mut x = pick_list::default(t, st);
    x.background = p.surface2.into();
    x.border = Border { color: p.line2, width: 1.0, radius: 8.0.into() };
    x.text_color = p.ink;
    x
}

fn icon_btn<'a>(label: &'a str, m: Option<Msg>) -> Element<'a, Msg> {
    let p = pal();
    let b = button(container(text(label).size(13).color(p.muted)).center(26)).padding(0).width(28).height(28).style(flat_muted);
    match m { Some(m) => b.on_press(m).into(), None => b.into() }
}

fn chip<'a>(label: String, on: bool, m: Msg) -> Element<'a, Msg> {
    let p = pal();
    button(text(label).size(12.5).font(if on { SEMI } else { UI })).padding([5, 11]).on_press(m)
        .style(move |_, s| {
            let p = pal();
            button::Style {
                background: Some(if on { p.blue_soft } else if matches!(s, button::Status::Hovered) { p.hov } else { p.surface }.into()),
                text_color: if on { p.blue } else { p.ink },
                border: Border { color: if on { p.blue } else { p.line2 }, width: 1.0, radius: 999.0.into() }, ..Default::default()
            }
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
    let p = pal();
    let forms = &a.engage.forms;
    let sel = a.forms.sel.min(forms.len().saturating_sub(1));
    let mut c = Column::new().spacing(6).padding(iced::Padding { top: 10.0, right: 10.0, bottom: 10.0, left: 10.0 });
    if forms.is_empty() {
        c = c.push(container(column![
            text("Chưa có biểu mẫu").size(14).font(SEMI).color(p.ink),
            text("Tạo khảo sát, mini game đố vui hay biểu mẫu thu thập thông tin để khán giả tham gia bằng điện thoại khi bạn trình chiếu.").size(12.5).color(p.muted).line_height(1.45),
        ].spacing(6)).padding([8, 6]));
    }
    for (i, f) in forms.iter().enumerate() {
        let on = i == sel && a.forms.results.is_none();
        let meta = format!("{} {} · {}{} · {} câu", f.kind.icon(), f.kind.label(), if f.slide > 0 { format!("Slide {}", f.slide) } else { "Không gắn slide".into() }, if f.auto_open { " · ⚡" } else { "" }, f.questions.len());
        let warn = f.problem().is_some();
        let mut body = column![
            row![text(f.display_title()).size(13.5).font(SEMI).color(p.ink).width(Length::Fill), if warn { text("●").size(10).color(rgb(0xd97706)) } else { text("") }].align_y(Alignment::Center),
            text(meta).size(11.5).color(p.muted2),
        ].spacing(3);
        if on {
            body = body.push(row![
                icon_btn("↑", (i > 0).then_some(Msg::Forms(FEd::Move(i, -1)))),
                icon_btn("↓", (i + 1 < forms.len()).then_some(Msg::Forms(FEd::Move(i, 1)))),
                icon_btn("⧉", Some(Msg::Forms(FEd::Dup(i)))),
                Space::new().width(Length::Fill),
                button(text("Xoá").size(12).color(p.danger)).padding([4, 8]).style(flat).on_press(Msg::Forms(FEd::Del(i))),
            ].spacing(2).align_y(Alignment::Center));
        }
        c = c.push(button(body).width(Length::Fill).padding([9, 10]).on_press(Msg::Forms(FEd::Select(i)))
            .style(move |_, s| {
                let p = pal();
                button::Style {
                    background: Some(if on { p.blue_soft } else if matches!(s, button::Status::Hovered) { p.hov } else { p.surface }.into()),
                    text_color: p.ink, border: Border { color: if on { p.blue } else { p.line }, width: 1.0, radius: 10.0.into() }, ..Default::default()
                }
            }));
    }
    let n_res = a.forms.results.as_ref().map(|r| r.len());
    column![
        scrollable(c).height(Length::Fill),
        container(column![
            text("TẠO MỚI").size(11).font(BOLD).color(p.muted2),
            new_btn(FormKind::Survey), new_btn(FormKind::Quiz), new_btn(FormKind::Collect),
            button(container(text(match n_res { Some(_) => "‹ Quay lại soạn".to_string(), None => "Kết quả đã lưu".to_string() }).size(13).color(p.muted)).center_x(Length::Fill))
                .width(Length::Fill).height(32).padding(0).style(flat).on_press(Msg::Forms(FEd::Results(n_res.is_none()))),
        ].spacing(6)).padding(8),
    ].into()
}

fn new_btn<'a>(k: FormKind) -> Element<'a, Msg> {
    let p = pal();
    let sub = match k { FormKind::Survey => "Bình chọn, đám mây từ, thang điểm", FormKind::Quiz => "Mini game: đáp án đúng, điểm, xếp hạng", FormKind::Collect => "Họ tên, email, số điện thoại" };
    button(row![text(k.icon()).size(16), column![text(k.label()).size(13.5).font(SEMI).color(p.ink), text(sub).size(11.5).color(p.muted2)].spacing(1)].spacing(9).align_y(Alignment::Center))
        .width(Length::Fill).padding([7, 10]).on_press(Msg::Forms(FEd::New(k))).style(small).into()
}

fn type_opts(kind: FormKind) -> Vec<Opt> {
    QType::ALL.iter().enumerate().filter(|(_, k)| kind.qtypes().contains(k)).map(|(i, k)| Opt { id: i, label: format!("{}  {}", k.icon(), k.label()) }).collect()
}

fn question<'a>(qi: usize, q: &'a FormQuestion, n: usize, kind: FormKind) -> Element<'a, Msg> {
    let p = pal();
    let kinds = type_opts(kind);
    let cur = kinds.iter().find(|o| QType::ALL[o.id] == q.kind).cloned();
    let head = row![
        container(text(format!("{}", qi + 1)).size(12).font(BOLD).color(Color::WHITE)).center(24).style(panel(p.acc, 12.0, None)),
        pick_list(kinds, cur, move |o: Opt| Msg::Forms(FEd::QKind(qi, QType::ALL[o.id]))).text_size(13).padding([5, 10]).menu_style(menu_style).style(pick_style),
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
            if kind == FormKind::Quiz { c = c.push(text("Bấm vào ô tròn / vuông để đánh dấu đáp án đúng.").size(12).color(p.muted2)) }
            for (j, o) in q.options.iter().enumerate() {
                let radius = if q.kind == QType::Multi { 4.0 } else { 9.0 };
                let mark: Element<Msg> = if kind == FormKind::Quiz {
                    let ok = q.is_correct(j);
                    button(container(text(if ok { "✓" } else { "" }).size(11).font(BOLD).color(Color::WHITE)).center(18)).padding(0).width(20).height(20)
                        .on_press(Msg::Forms(FEd::QCorrect(qi, j)))
                        .style(move |_, _| {
                            let p = pal();
                            button::Style { background: Some(if ok { rgb(0x16a34a) } else { p.surface2 }.into()),
                                border: Border { color: if ok { rgb(0x16a34a) } else { p.line2 }, width: 1.5, radius: radius.into() }, ..Default::default() }
                        }).into()
                } else {
                    container(Space::new()).width(14).height(14).style(panel(p.surface2, radius - 2.0, Some(p.line2))).into()
                };
                let mut r = row![mark, text_input(&format!("Lựa chọn {}", j + 1), o).on_input(move |s| Msg::Forms(FEd::QOpt(qi, j, s))).size(13.5).padding([7, 10]).style(input)].spacing(9).align_y(Alignment::Center);
                r = r.push(icon_btn("✕", (q.options.len() > 2).then_some(Msg::Forms(FEd::QDelOpt(qi, j)))));
                c = c.push(r);
            }
            let mut foot = row![].spacing(10).align_y(Alignment::Center);
            if q.options.len() < MAX_OPTIONS {
                foot = foot.push(button(text("+ Thêm lựa chọn").size(13).color(p.blue)).padding([4, 2]).style(|_, _| button::Style::default()).on_press(Msg::Forms(FEd::QAddOpt(qi))));
            }
            if q.kind == QType::Multi && kind != FormKind::Quiz {
                let n = q.options.len();
                let opts: Vec<Opt> = std::iter::once(Opt { id: 0, label: "Không giới hạn".into() }).chain((1..n).map(|i| Opt { id: i, label: format!("Tối đa {i}") })).collect();
                let cur = opts.iter().find(|o| o.id == q.max_pick as usize).cloned().or_else(|| opts.first().cloned());
                foot = foot.push(Space::new().width(Length::Fill)).push(text("Mỗi người chọn").size(12.5).color(p.muted))
                    .push(pick_list(opts, cur, move |o: Opt| Msg::Forms(FEd::QMaxPick(qi, o.id as u32))).text_size(12.5).padding([4, 9]).menu_style(menu_style).style(pick_style));
            }
            c = c.push(foot);
            if kind == FormKind::Quiz {
                let cur = q.quiz_seconds();
                let mut r = row![text("Thời gian trả lời").size(12.5).color(p.muted)].spacing(6).align_y(Alignment::Center);
                for sec in QUIZ_SECONDS { r = r.push(chip(format!("{sec} giây"), cur == sec, Msg::Forms(FEd::QSeconds(qi, sec)))) }
                c = c.push(r);
                if q.kind == QType::Multi { c = c.push(text("Câu chọn nhiều: người chơi phải chọn đúng đủ các đáp án mới được điểm.").size(12).color(p.muted2)) }
            }
        }
        QType::Name | QType::Email | QType::Phone => {
            let hint = match q.kind { QType::Name => "Ô nhập họ tên. Dùng để quay số trúng thưởng.", QType::Email => "Ô nhập email, kiểm tra đúng dạng ten@congty.vn.", _ => "Ô nhập số điện thoại, 8–15 chữ số." };
            c = c.push(text(hint).size(12).color(p.muted2));
        }
        QType::Wordcloud => {
            let w = q.word_limit() as u32;
            c = c.push(row![text("Mỗi người nhập tối đa").size(12.5).color(p.muted),
                chip("1 từ".into(), w == 1, Msg::Forms(FEd::QMaxWords(qi, 1))), chip("2 từ".into(), w == 2, Msg::Forms(FEd::QMaxWords(qi, 2))), chip("3 từ".into(), w == 3, Msg::Forms(FEd::QMaxWords(qi, 3)))]
                .spacing(6).align_y(Alignment::Center));
            c = c.push(text("Từ giống nhau được gộp lại; từ nhiều người nhập hiện to hơn. Bạn có thể ẩn từng từ khi chiếu.").size(12).color(p.muted2));
        }
        QType::Text if kind == FormKind::Collect => {
            c = c.push(text("Ô nhập tự do, tối đa 300 ký tự.").size(12).color(p.muted2));
        }
        QType::Text => {
            c = c.push(text("Khán giả gõ tối đa 300 ký tự. Câu trả lời chỉ lên màn chiếu khi bạn bật “Hiện kết quả”, và có thể ẩn từng câu.").size(12).color(p.muted2).line_height(1.4));
        }
        QType::Scale => {
            let (lo, hi) = q.scale_range();
            c = c.push(row![text("Thang điểm").size(12.5).color(p.muted),
                chip("1 – 5".into(), (lo, hi) == (1, 5), Msg::Forms(FEd::QScale(qi, 1, 5))),
                chip("1 – 10".into(), (lo, hi) == (1, 10), Msg::Forms(FEd::QScale(qi, 1, 10))),
                chip("0 – 10".into(), (lo, hi) == (0, 10), Msg::Forms(FEd::QScale(qi, 0, 10)))].spacing(6).align_y(Alignment::Center));
            c = c.push(row![
                text_input(&format!("Nhãn mức {lo} (vd: Tệ)"), &q.min_label).on_input(move |s| Msg::Forms(FEd::QMinLabel(qi, s))).size(13).padding([7, 10]).style(input),
                text_input(&format!("Nhãn mức {hi} (vd: Tuyệt vời)"), &q.max_label).on_input(move |s| Msg::Forms(FEd::QMaxLabel(qi, s))).size(13).padding([7, 10]).style(input),
            ].spacing(10));
        }
    }
    if kind == FormKind::Collect {
        c = c.push(checkbox(q.required).label("Bắt buộc").on_toggle(move |b| Msg::Forms(FEd::QRequired(qi, b))).size(15).text_size(12.5));
    }
    let bad = q.problem_in(kind).is_some() && !q.text.trim().is_empty();
    container(c).padding([14, 16]).width(Length::Fill).style(panel(p.surface, 12.0, Some(if bad { rgb(0xf3b27a) } else { p.line }))).into()
}

fn editor<'a>(a: &'a App, f: &'a Form) -> Element<'a, Msg> {
    let p = pal();
    let total = a.deck.as_ref().map(|d| d.slides.len()).unwrap_or(0);
    let slides: Vec<Opt> = (0..=total).map(|s| Opt { id: s, label: slide_label(a, s) }).collect();
    let cur = slides.iter().find(|o| o.id == f.slide).cloned();
    let mut c = column![
        text_input("Tên biểu mẫu (vd: Khảo sát mở đầu)", &f.title).on_input(|s| Msg::Forms(FEd::Title(s))).size(22).padding([8, 0])
            .style(|t, s| { let mut x = input(t, s); x.border = Border { width: 0.0, ..x.border }; x.background = Color::TRANSPARENT.into(); x }),
        row![
            text("Gắn với").size(13).color(p.muted),
            pick_list(slides, cur, |o: Opt| Msg::Forms(FEd::Slide(o.id))).text_size(13).padding([5, 10]).menu_style(menu_style).style(pick_style),
            container(text(format!("{} {}", f.kind.icon(), f.kind.label())).size(12).font(SEMI).color(p.muted)).padding([3, 9]).style(panel(p.surface2, 999.0, Some(p.line))),
            checkbox(f.auto_open).label("Tự mở khi chiếu tới slide này").on_toggle_maybe((f.slide > 0).then_some(|b| Msg::Forms(FEd::AutoOpen(b)))).size(16).text_size(13),
        ].spacing(10).align_y(Alignment::Center),
    ].spacing(10);
    if let Some(prob) = f.problem() {
        c = c.push(container(text(format!("Chưa mở được khi chiếu — {prob}")).size(12.5).color(rgb(0xd97706))).padding([7, 11]).width(Length::Fill).style(panel(p.surface2, 8.0, Some(rgb(0xd97706)))));
    }
    if f.kind == FormKind::Collect {
        c = c.push(column![
            text("Ô đồng ý (khán giả phải đánh dấu mới gửi được; để trống nếu không cần)").size(12.5).color(p.muted),
            text_input("Ví dụ: Tôi đồng ý cho diễn giả lưu thông tin để gửi tài liệu.", &f.consent).on_input(|s| Msg::Forms(FEd::Consent(s))).size(13.5).padding([8, 10]).style(input),
        ].spacing(5));
    }
    let n = f.questions.len();
    for (i, q) in f.questions.iter().enumerate() { c = c.push(question(i, q, n, f.kind)); }
    if n < MAX_QUESTIONS {
        let mut add = row![text("Thêm câu").size(13).font(SEMI).color(p.muted)].spacing(6).align_y(Alignment::Center);
        for &k in f.kind.qtypes() { add = add.push(button(text(format!("{} {}", k.icon(), k.label())).size(12.5)).padding([6, 11]).style(small).on_press(Msg::Forms(FEd::AddQ(k)))); }
        c = c.push(container(add.wrap().vertical_spacing(6)).padding([4, 0]));
    }
    let how = match f.kind {
        FormKind::Survey => "Khi trình chiếu, mở nó trong nút “Tương tác” (hoặc để tự mở theo slide); khán giả quét QR để trả lời ẩn danh.",
        FormKind::Quiz => "Khi trình chiếu, mở trong nút “Tương tác”: khán giả quét QR và đặt biệt danh; bạn bấm “Tiếp” để chạy từng câu. Trả lời đúng và nhanh được nhiều điểm (tối đa 1000/câu). Có bảng xếp hạng và quay số trúng thưởng.",
        FormKind::Collect => "Khi trình chiếu, mở trong nút “Tương tác”: khán giả quét QR và điền thông tin. Thông tin không bao giờ hiện lên màn chiếu, chỉ lưu trên máy này; xem và xuất ở mục “Dữ liệu” (thanh bên trái màn chính).",
    };
    c = c.push(text(format!("Biểu mẫu được lưu vào bộ slide. {how}")).size(12).color(p.muted2).line_height(1.45));
    c.into()
}

fn results<'a>(a: &'a App, runs: &'a [(std::path::PathBuf, remote::FormRun)]) -> Element<'a, Msg> {
    let p = pal();
    let mut c = column![
        text("Kết quả đã lưu").size(22).font(BOLD).color(p.ink),
        text("Mỗi lần mở biểu mẫu khi trình chiếu được lưu riêng trên máy này (không nằm trong bộ slide, nên gửi bộ slide cho người khác không lộ câu trả lời).").size(12.5).color(p.muted).line_height(1.45),
    ].spacing(10);
    if runs.is_empty() { c = c.push(container(text("Chưa có kết quả nào.").size(13.5).color(p.muted)).padding([20, 0])) }
    for (pt, r) in runs {
        let when = crate::library::when(r.started_at.max(0) as u64);
        c = c.push(container(row![
            column![
                text(r.form.display_title()).size(14).font(SEMI).color(p.ink),
                text(format!("{when} · {} người trả lời · {} câu", r.responders, r.form.questions.len())).size(12).color(p.muted2),
            ].spacing(3).width(Length::Fill),
            button(text("CSV").size(12.5)).padding([5, 11]).style(small).on_press(Msg::FormExport(Some(pt.clone()), true)),
            button(text("Markdown").size(12.5)).padding([5, 11]).style(small).on_press(Msg::FormExport(Some(pt.clone()), false)),
            button(text("Xoá").size(12.5).color(p.danger)).padding([5, 9]).style(flat).on_press(Msg::Forms(FEd::ResultDel(pt.clone()))),
        ].spacing(6).align_y(Alignment::Center)).padding([10, 14]).width(Length::Fill).style(panel(p.surface, 10.0, Some(p.line))));
    }
    let _ = a;
    c.into()
}

/// Khung giữa của thẻ "Biểu mẫu".
pub fn center(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let inner: Element<Msg> = if let Some(runs) = &a.forms.results {
        results(a, runs)
    } else if let Some(f) = a.engage.forms.get(a.forms.sel.min(a.engage.forms.len().saturating_sub(1))) {
        editor(a, f)
    } else {
        column![
            text("Biểu mẫu tương tác").size(22).font(BOLD).color(p.ink),
            text("Khán giả quét QR và tham gia ngay trên điện thoại khi bạn trình chiếu. Chọn một loại để bắt đầu:").size(13.5).color(p.muted).line_height(1.5),
            container(column![new_btn(FormKind::Survey), new_btn(FormKind::Quiz), new_btn(FormKind::Collect)].spacing(8)).max_width(380),
        ].spacing(14).into()
    };
    scrollable(container(container(inner).max_width(780)).center_x(Length::Fill).padding([24, 28])).height(Length::Fill).width(Length::Fill).into()
}
