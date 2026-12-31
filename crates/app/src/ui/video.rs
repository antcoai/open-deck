//! Tạo video: hỏi nguồn (dựng slide mới hay lấy bộ có sẵn), rồi một bước cấu hình ngắn.

use super::style::*;
use crate::app::{App, Msg};
use crate::videoctl::{Step, VideoMsg, VideoState};
use iced::widget::text::Wrapping;
use super::start::{create_tile, dialog, matches, one_line};
use super::icons as ic;
use iced::widget::{button, checkbox, column, container, mouse_area, pick_list, row, stack, text, text_editor, text_input, Column, Row, Space};
use iced::{Alignment, Border, Element, Length, Padding};

#[derive(Debug, Clone, PartialEq, Eq)]
struct OptItem {
    id: String,
    label: String,
}

impl std::fmt::Display for OptItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

fn lang_choices(v: &crate::videoctl::VideoState, none_label: &str) -> Vec<OptItem> {
    let mut out = vec![OptItem { id: String::new(), label: none_label.to_string() }];
    let mut seen = std::collections::BTreeSet::new();
    for s in &v.avail_langs {
        seen.insert(s.lang.clone());
        out.push(OptItem { id: s.lang.clone(), label: format!("{} ({}) ✓", s.label, s.lang.to_uppercase()) });
    }
    for &(code, label) in edit::i18n::PRESET_LANGS {
        if seen.insert(code.to_string()) {
            out.push(OptItem { id: code.to_string(), label: format!("{label} ({})", code.to_uppercase()) });
        }
    }
    out
}

/// Dòng tiêu đề của mọi bước, có nút quay lại khi cần.
fn head<'a>(title: &'a str, back: Option<Msg>) -> Element<'a, Msg> {
    let p = pal();
    let mut r = Row::new().spacing(6).align_y(Alignment::Center);
    if let Some(m) = back { r = r.push(button(icon(ic::BBACK, 16.0, p.ico)).padding(6).style(flat).on_press(m)) }
    container(r.push(text(title).size(16).font(SEMI).color(p.ink).width(Length::Fill)).push(button(icon(ic::WCLOSE, 11.0, p.ico)).padding(8).style(flat).on_press(Msg::Video(VideoMsg::Close))))
        .padding(Padding { top: 12.0, right: 12.0, bottom: 8.0, left: 22.0 }).into()
}

fn note<'a>(s: String, bad: bool) -> Element<'a, Msg> {
    let p = pal();
    container(text(s).size(12.5).color(if bad { p.danger } else { p.ok })).width(Length::Fill).padding([7, 11]).style(panel(if bad { p.danger_bg } else { p.ok_bg }, 8.0, None)).into()
}

/// Ảnh bìa của bộ slide ở `path`, hoặc biểu tượng nếu chưa chụp.
fn cover<'a>(a: &'a App, path: &std::path::Path, w: f32) -> Element<'a, Msg> {
    let p = pal();
    let pic: Element<Msg> = match a.covers.get(path) {
        Some((_, img)) => iced::widget::image(img.clone()).width(Length::Fill).height(Length::Fill).content_fit(iced::ContentFit::Cover).border_radius(8.0).into(),
        None => container(icon(ic::SLIDES, 24.0, p.muted2)).center(Length::Fill).into(),
    };
    container(pic).width(w).height((w * 9.0 / 16.0).round()).style(panel(tint(0.055), 8.0, None)).into()
}

fn frame<'a>(w: f32, content: Element<'a, Msg>) -> Element<'a, Msg> {
    let scrim = mouse_area(container(Space::new()).width(Length::Fill).height(Length::Fill).style(fill(pal().scrim))).on_press(Msg::Video(VideoMsg::Close));
    iced::widget::opaque(stack![scrim, container(iced::widget::opaque(container(content).width(w).padding(1).style(dialog))).center(Length::Fill)])
}

pub fn layer(a: &App) -> Option<Element<'_, Msg>> {
    match a.video.step {
        Some(Step::Source) => Some(source(a)),
        Some(Step::New) => Some(new_deck(a)),
        Some(Step::Deck) => Some(pick_deck(a)),
        None => a.video.open.then(|| config(a)),
    }
}

/// Bước 1: làm từ đâu.
fn source(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let w = (a.size.width - 80.0).clamp(300.0, 480.0);
    let opt = |src: &'static str, t: &'static str, d: &'static str, s: Step| {
        button(row![
            container(icon(src, 20.0, p.ink)).center(44).style(panel(tint(0.055), 10.0, None)),
            column![text(t).size(14.5).font(SEMI).color(p.ink), text(d).size(12.5).color(p.muted)].spacing(2).width(Length::Fill),
            icon(ic::BNEXT, 14.0, p.muted2),
        ].spacing(14).align_y(Alignment::Center)).width(Length::Fill).padding([12, 12]).style(create_tile).on_press(Msg::Video(VideoMsg::Step(Some(s))))
    };
    frame(w, column![
        head("Tạo video", None),
        container(column![
            opt(ic::BADDSLIDE, "Tạo mới", "Mô tả nội dung, AI dựng slide rồi làm video", Step::New),
            opt(ic::SLIDES, "Từ slide có sẵn", "Chọn một bộ slide trong Dự án", Step::Deck),
        ].spacing(4)).padding(Padding { top: 2.0, right: 10.0, bottom: 12.0, left: 10.0 }),
    ].into())
}

/// Bước 2a: mô tả nội dung cho trợ lý.
fn new_deck(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let w = (a.size.width - 80.0).clamp(300.0, 560.0);
    let ready = !a.video.idea.text().trim().is_empty();
    let mut c = column![
        text("Video nói về điều gì?").size(13).font(MEDIUM).color(p.ink),
        container(text_editor(&a.video.idea).placeholder("Vd: Giới thiệu quán cà phê sân vườn, 6 cảnh, giọng thân thiện, kết bằng lời mời ghé quán")
            .on_action(|x| Msg::Video(VideoMsg::Idea(x))).size(14).padding([10, 12]).height(120).style(editor_plain)).style(panel(tint(0.055), 10.0, None)),
    ].spacing(8);
    if !a.video.error.is_empty() { c = c.push(note(a.video.error.clone(), true)) }
    c = c.push(row![
        text("AI dựng slide xong sẽ mở phần tạo video.").size(12.5).color(p.muted).width(Length::Fill),
        button(text("Tạo slide").size(13).font(SEMI).wrapping(Wrapping::None)).padding([8, 18]).style(ink_pill).on_press_maybe(ready.then_some(Msg::Video(VideoMsg::MakeNew))),
    ].align_y(Alignment::Center));
    frame(w, column![head("Tạo mới", Some(Msg::Video(VideoMsg::Step(Some(Step::Source))))), container(c).padding(Padding { top: 6.0, right: 22.0, bottom: 20.0, left: 22.0 })].into())
}

/// Bước 2b: chọn bộ slide có sẵn.
fn pick_deck(a: &App) -> Element<'_, Msg> {
    let p = pal();
    const GAP: f32 = 6.0;
    let w = (a.size.width - 80.0).clamp(320.0, 700.0);
    let inner = w - 2.0 - 28.0 - 8.0;
    let n = if inner < 520.0 { 2 } else { 3 };
    let tw = ((inner - GAP * (n - 1) as f32) / n as f32).floor();
    let list: Vec<_> = a.library.iter().filter(|d| !d.missing && matches(&d.title, &a.video.query)).collect();
    let mut grid = Column::new().spacing(GAP);
    if list.is_empty() {
        grid = grid.push(container(text(if a.library.is_empty() { "Chưa có bộ slide nào. Quay lại và chọn Tạo mới." } else { "Không tìm thấy bộ slide nào." }).size(13.5).color(p.muted)).center_x(Length::Fill).padding(40));
    }
    for r in list.chunks(n) {
        grid = grid.push(Row::with_children(r.iter().map(|d| {
            button(column![
                cover(a, &d.path, tw - 16.0),
                column![
                    text(one_line(&d.title, tw - 20.0, 13.5)).size(13.5).font(MEDIUM).color(p.ink).wrapping(Wrapping::None),
                    text(format!("{} slide", d.count)).size(12).color(p.muted),
                ].spacing(1),
            ].spacing(8)).width(tw).padding(8).clip(true).style(create_tile).on_press(Msg::Video(VideoMsg::Pick(d.path.clone()))).into()
        })).spacing(GAP));
    }
    let mut c = Column::new().spacing(10).push(container(text_input("Tìm bộ slide", &a.video.query).on_input(|s| Msg::Video(VideoMsg::PickQuery(s))).padding([8, 12]).size(13.5).style(input)).padding([0, 8]));
    if !a.video.error.is_empty() { c = c.push(note(a.video.error.clone(), true)) }
    let max = (a.size.height - 220.0).clamp(200.0, 520.0);
    c = c.push(container(crate::ui::style::scroll(container(grid).padding(Padding { right: 8.0, ..Padding::ZERO }))).max_height(max));
    frame(w, column![head("Chọn bộ slide", Some(Msg::Video(VideoMsg::Step(Some(Step::Source))))), container(c).padding(Padding { top: 4.0, right: 14.0, bottom: 14.0, left: 14.0 })].into())
}

/// Hàng bấm để mở phần tuỳ chọn thêm.
fn fold<'a>(title: &'static str, sub: String, open: bool, m: VideoMsg) -> Element<'a, Msg> {
    let p = pal();
    button(row![
        text(title).size(13.5).font(MEDIUM).color(p.ink).wrapping(Wrapping::None),
        text(sub).size(12.5).color(p.muted).width(Length::Fill),
        icon(ic::CHEV, 14.0, p.muted2).rotation(if open { std::f32::consts::PI } else { 0.0 }),
    ].spacing(10).align_y(Alignment::Center)).width(Length::Fill).padding([10, 12]).style(small).on_press(Msg::Video(m)).into()
}

/// Bước cuối: tên, giọng đọc, phụ đề rồi tạo.
fn config(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let v = &a.video;
    let w = (a.size.width - 80.0).clamp(320.0, 680.0);
    let sel = v.slides.iter().filter(|(on, _)| *on).count();
    let voiced = v.slides.iter().filter(|(on, s)| *on && !s.text.trim().is_empty()).count();

    let mut body = Column::new().spacing(14).width(Length::Fill);
    if !v.has_ffmpeg {
        body = body.push(note(if cfg!(windows) { "Máy chưa có ffmpeg nên chưa xuất được video. Cài bằng lệnh winget install Gyan.FFmpeg." } else { "Máy chưa có ffmpeg nên chưa xuất được video." }.into(), true));
    }
    if !v.error.is_empty() { body = body.push(note(v.error.clone(), true)) } else if !v.status.is_empty() { body = body.push(note(v.status.clone(), false)) }

    let label = |t: &'static str| text(t).size(12.5).font(MEDIUM).color(p.muted).wrapping(Wrapping::None);
    let mut info = column![label("Tên video"), text_input("Tên video", &v.title).on_input(|s| Msg::Video(VideoMsg::Title(s))).padding([8, 11]).size(13.5).style(input)].spacing(5).width(Length::Fill);
    if let Some((_, d)) = &v.src { info = info.push(Space::new().height(2)).push(text(format!("Từ “{}” · {} slide", one_line(&d.title, 300.0, 12.5), d.slides.len())).size(12.5).color(p.muted)) }
    let mut top = Row::new().spacing(16).align_y(Alignment::Center);
    if let Some((path, _)) = &v.src { top = top.push(cover(a, path, 168.0)) }
    body = body.push(top.push(info));

    // giọng đọc và tốc độ
    if v.has_key && !v.show_key {
        let voices: Vec<OptItem> = if v.voices.is_empty() { vec![OptItem { id: v.voice.clone(), label: if v.busy_voices { "Đang tải giọng…".into() } else { v.voice.clone() } }] } else {
            v.voices.iter().map(|x| OptItem { id: x.id.clone(), label: format!("{} · {} ({})", x.name, x.gender, x.province) }).collect()
        };
        let cur = voices.iter().find(|o| o.id == v.voice).cloned();
        let speed = |lbl: &'static str, sp: f64| {
            let on = (v.speed - sp).abs() < 0.01;
            button(text(lbl).size(12.5).font(if on { SEMI } else { UI }).wrapping(Wrapping::None)).padding([7, 9]).style(if on { rail_on } else { flat_muted }).on_press(Msg::Video(VideoMsg::Speed(sp)))
        };
        body = body.push(row![
            column![label("Giọng đọc"), pick_list(voices, cur, |o| Msg::Video(VideoMsg::Voice(o.id))).width(Length::Fill).padding([8, 11]).text_size(13).menu_style(menu_style).style(pick_style)].spacing(5).width(Length::Fill),
            column![label("Tốc độ"), row![speed("0.8×", 0.8), speed("1×", 1.0), speed("1.15×", 1.15), speed("1.3×", 1.3)].spacing(2)].spacing(5),
        ].spacing(16));
        if voiced == 0 { body = body.push(text("Các slide chưa có lời đọc nên video sẽ không có tiếng. Mở phần Lời đọc để AI viết giúp.").size(12.5).color(p.muted)) }
        body = body.push(button(text("Đổi khoá giọng đọc").size(12.5).wrapping(Wrapping::None)).padding([2, 0]).style(flat_muted).on_press(Msg::Video(VideoMsg::ShowKey)));
    } else {
        let mut r = row![
            text_input("Dán khoá Blaze TTS", &v.key_input).on_input(|s| Msg::Video(VideoMsg::KeyInput(s))).secure(true).padding([8, 11]).size(13).width(Length::Fill).style(input),
            button(text("Lưu khoá").size(13).font(MEDIUM).wrapping(Wrapping::None)).padding([8, 14]).style(outline).on_press_maybe((!v.key_input.trim().is_empty()).then_some(Msg::Video(VideoMsg::SaveKey))),
        ].spacing(8);
        if v.has_key { r = r.push(button(text("Huỷ").size(13).wrapping(Wrapping::None)).padding([8, 10]).style(flat_muted).on_press(Msg::Video(VideoMsg::ShowKey))) }
        body = body.push(column![label("Giọng đọc"), r, text(if v.has_key { "Khoá mới sẽ thay khoá đang dùng." } else { "Chưa có khoá thì video không có tiếng, lời đọc chỉ hiện thành phụ đề." }).size(12.5).color(p.muted)].spacing(5));
    }
    body = body.push(checkbox(v.subtitles).label("Hiện phụ đề trong video").size(16).text_size(13).on_toggle(|on| Msg::Video(VideoMsg::Subtitles(on))));

    let mut more = Column::new().spacing(8);
    more = more.push(fold("Lời đọc", format!("{voiced}/{sel} slide có lời"), v.show_script, VideoMsg::ShowScript));
    if v.show_script { more = more.push(script(v)) }
    let lang = if v.lang.is_empty() { "Ngôn ngữ gốc".to_string() } else { edit::i18n::label_for_lang(&v.lang) };
    more = more.push(fold("Ngôn ngữ", lang, v.show_langs, VideoMsg::ShowLangs));
    if v.show_langs { more = more.push(container(langs(v)).padding([4, 12])) }
    body = body.push(more);

    let extra = v.extra_langs.iter().filter(|l| **l != v.lang).count();
    let sum = if v.batch_per_lang && extra > 0 { format!("{sel} slide · {} video", (1 + extra).min(5)) } else if !v.extra_langs.is_empty() { format!("{sel} slide · thêm {} file phụ đề", v.extra_langs.len()) } else { format!("{sel} slide · MP4") };
    let ok = v.has_ffmpeg && sel > 0 && v.src.is_some() && !v.busy_narrate && !v.busy_translate;
    let foot = row![
        text(sum).size(12.5).color(p.muted).width(Length::Fill),
        button(text("Huỷ").size(13).font(MEDIUM).wrapping(Wrapping::None)).padding([8, 16]).style(outline).on_press(Msg::Video(VideoMsg::Close)),
        button(text("Tạo video").size(13).font(SEMI).wrapping(Wrapping::None)).padding([8, 20]).style(ink_pill).on_press_maybe(ok.then_some(Msg::Video(VideoMsg::Start))),
    ].spacing(8).align_y(Alignment::Center);
    let max = (a.size.height - 190.0).clamp(220.0, 600.0);
    frame(w, column![
        head("Tạo video", None),
        container(crate::ui::style::scroll(container(body).padding(Padding { top: 4.0, right: 22.0, bottom: 6.0, left: 22.0 }))).max_height(max),
        container(foot).padding(Padding { top: 12.0, right: 22.0, bottom: 18.0, left: 22.0 }),
    ].into())
}

/// Lời đọc từng slide, có nút nhờ AI viết.
fn script(v: &VideoState) -> Element<'_, Msg> {
    let p = pal();
    let bar = row![
        button(text("Chọn hết").size(12.5).wrapping(Wrapping::None)).padding([4, 8]).style(flat_muted).on_press(Msg::Video(VideoMsg::SelectAllSlides(true))),
        button(text("Bỏ chọn").size(12.5).wrapping(Wrapping::None)).padding([4, 8]).style(flat_muted).on_press(Msg::Video(VideoMsg::SelectAllSlides(false))),
        Space::new().width(Length::Fill),
        button(text(if v.busy_narrate { "Đang viết…" } else { "AI viết lời đọc" }).size(12.5).font(MEDIUM).wrapping(Wrapping::None)).padding([5, 11]).style(outline).on_press_maybe((!v.busy_narrate).then_some(Msg::Video(VideoMsg::NarrateAi))),
    ].align_y(Alignment::Center);
    let mut list = Column::new().spacing(8).width(Length::Fill);
    for (idx, (on, s)) in v.slides.iter().enumerate() {
        list = list.push(
            container(
                column![
                    row![
                        checkbox(*on).on_toggle(move |b| Msg::Video(VideoMsg::SlideToggle(idx, b))).size(15),
                        text(format!("Slide {} — {}", idx + 1, s.title)).size(12.5).font(SEMI).color(p.ink).width(Length::Fill),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                    text_input("Để trống thì slide này không có tiếng", &s.text)
                        .on_input(move |txt| Msg::Video(VideoMsg::SlideText(idx, txt)))
                        .padding([6, 9])
                        .size(12.5)
                        .width(Length::Fill)
                        .style(input),
                ]
                .spacing(5)
                .width(Length::Fill),
            )
            .width(Length::Fill)
            .padding([4, 4])
            ,
        );
    }
    column![bar, list].spacing(8).padding([2, 4]).into()
}

/// Ngôn ngữ của video, phụ đề hai dòng và các bản xuất thêm.
fn langs(v: &VideoState) -> Element<'_, Msg> {
    let p = pal();
    // 2. Ngôn ngữ video & Phụ đề đa ngôn ngữ
    let main_opts = lang_choices(v, "Gốc (theo bộ slide)");
    let cur_main = main_opts.iter().find(|o| o.id == v.lang).cloned();
    let sub2_opts = lang_choices(v, "Không (1 dòng)");
    let cur_sub2 = sub2_opts.iter().find(|o| o.id == v.sub_lang2).cloned();

    let mut extra_pills = Row::new().spacing(5).align_y(Alignment::Center);
    let mut seen_extra = std::collections::BTreeSet::new();
    for s in &v.avail_langs {
        seen_extra.insert(s.lang.clone());
        let code = s.lang.clone();
        let on = v.extra_langs.contains(&code);
        extra_pills = extra_pills.push(
            button(text(format!("{} ✓", code.to_uppercase())).size(11.5).font(if on { SEMI } else { UI }).color(if on { p.on_acc } else { p.ink }).wrapping(Wrapping::None))
                .padding([3, 9])
                .style(move |_, _| {
                    let pp = pal();
                    button::Style {
                        background: Some(if on { pp.acc } else { tint(0.055) }.into()),
                        text_color: if on { pp.on_acc } else { pp.ink },
                        border: Border { color: if on { pp.acc } else { tint(0.0) }, width: 1.0, radius: 999.0.into() },
                        ..Default::default()
                    }
                })
                .on_press(Msg::Video(VideoMsg::ToggleExtraLang(code))),
        );
    }
    for &(code, _) in edit::i18n::PRESET_LANGS {
        if !seen_extra.insert(code.to_string()) {
            continue;
        }
        let c_str = code.to_string();
        let on = v.extra_langs.contains(&c_str);
        extra_pills = extra_pills.push(
            button(text(code.to_uppercase()).size(11.5).font(if on { SEMI } else { UI }).color(if on { p.on_acc } else { p.ink }).wrapping(Wrapping::None))
                .padding([3, 9])
                .style(move |_, _| {
                    let pp = pal();
                    button::Style {
                        background: Some(if on { pp.acc } else { tint(0.055) }.into()),
                        text_color: if on { pp.on_acc } else { pp.ink },
                        border: Border { color: if on { pp.acc } else { tint(0.0) }, width: 1.0, radius: 999.0.into() },
                        ..Default::default()
                    }
                })
                .on_press(Msg::Video(VideoMsg::ToggleExtraLang(c_str))),
        );
    }

    container(
        column![
            row![
                row![
                    text("Ngôn ngữ chính").size(12).font(SEMI).color(p.muted).wrapping(Wrapping::None),
                    pick_list(main_opts, cur_main, |o| Msg::Video(VideoMsg::Lang(o.id)))
                        .width(Length::Fill)
                        .padding([5, 9])
                        .text_size(12.5)
                        .menu_style(menu_style)
                        .style(pick_style),
                ]
                .spacing(7)
                .align_y(Alignment::Center)
                .width(Length::FillPortion(1)),
                row![
                    text("Phụ đề dòng 2").size(12).font(SEMI).color(p.muted).wrapping(Wrapping::None),
                    pick_list(sub2_opts, cur_sub2, |o| Msg::Video(VideoMsg::SubLang2(o.id)))
                        .width(Length::Fill)
                        .padding([5, 9])
                        .text_size(12.5)
                        .menu_style(menu_style)
                        .style(pick_style),
                ]
                .spacing(7)
                .align_y(Alignment::Center)
                .width(Length::FillPortion(1)),
            ]
            .spacing(12)
            .width(Length::Fill),
            row![
                text("Thêm phụ đề:").size(12).color(p.muted).wrapping(Wrapping::None),
                extra_pills.wrap().vertical_spacing(4),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
            .width(Length::Fill),
            row![
                checkbox(v.batch_per_lang)
                    .label("Làm riêng một video cho mỗi ngôn ngữ")
                    .size(14)
                    .text_size(12.5)
                    .on_toggle(|on| Msg::Video(VideoMsg::BatchPerLang(on))),
                Space::new().width(Length::Fill),
                button(
                    text(if v.busy_translate { "Đang dịch…" } else { "Dịch lời và phụ đề" })
                        .size(12)
                        .font(SEMI)
                        .color(p.blue)
                        .wrapping(Wrapping::None),
                )
                .padding([5, 11])
                .style(outline)
                .on_press(Msg::Video(VideoMsg::TranslateSubs)),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
            .width(Length::Fill),
        ]
        .spacing(8)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .into()
}
