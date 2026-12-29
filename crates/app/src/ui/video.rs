//! Hộp thoại **Tạo / Chỉnh sửa Video thuyết trình** (`crates/video`).

use super::style::*;
use crate::app::{App, Msg};
use crate::videoctl::VideoMsg;
use iced::widget::text::Wrapping;
use iced::widget::{button, checkbox, column, container, mouse_area, pick_list, row, scrollable, stack, text, text_input, Column, Row, Space};
use iced::{Alignment, Border, Color, Element, Length};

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

pub fn layer(a: &App) -> Option<Element<'_, Msg>> {
    if !a.video.open {
        return None;
    }
    let p = pal();
    let v = &a.video;

    let head = row![
        column![
            text("Tạo video thuyết trình (MP4 1080p)").size(17).font(BOLD).color(p.ink),
            text(if v.has_ffmpeg {
                "Giữ nguyên hiệu ứng slide, phụ đề WebVTT đa ngôn ngữ · để trống lời đọc nếu muốn xuất video không tiếng"
            } else {
                "⚠ Chưa tìm thấy ffmpeg — cài qua `winget install Gyan.FFmpeg` để xuất video"
            })
            .size(12)
            .color(if v.has_ffmpeg { p.muted } else { p.danger }),
        ]
        .spacing(2)
        .width(Length::Fill),
        button(text("×").size(19).color(p.muted)).padding([2, 10]).style(flat).on_press(Msg::Video(VideoMsg::Close)),
    ]
    .align_y(Alignment::Center);

    let mut body = Column::new().spacing(11).width(Length::Fill);

    if !v.error.is_empty() {
        body = body.push(
            container(text(v.error.clone()).size(12).color(p.danger))
                .width(Length::Fill)
                .padding([7, 10])
                .style(panel(p.danger_bg, 8.0, Some(p.danger_line))),
        );
    } else if !v.status.is_empty() {
        body = body.push(
            container(text(v.status.clone()).size(12).color(p.ok))
                .width(Length::Fill)
                .padding([6, 10])
                .style(panel(p.ok_bg, 8.0, Some(p.ok_line))),
        );
    }

    // 1. Tiêu đề + Chèn phụ đề
    body = body.push(
        row![
            text_input("Tiêu đề video", &v.title)
                .on_input(|s| Msg::Video(VideoMsg::Title(s)))
                .padding([7, 10])
                .size(13)
                .width(Length::Fill)
                .style(input),
            checkbox(v.subtitles)
                .label("Chèn phụ đề")
                .size(15)
                .text_size(12.5)
                .on_toggle(|on| Msg::Video(VideoMsg::Subtitles(on))),
        ]
        .spacing(12)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    );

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
            button(text(format!("{} ✓", code.to_uppercase())).size(11.5).font(if on { SEMI } else { UI }).color(if on { Color::WHITE } else { p.ink }).wrapping(Wrapping::None))
                .padding([3, 9])
                .style(move |_, _| {
                    let pp = pal();
                    button::Style {
                        background: Some(if on { pp.acc } else { pp.surface }.into()),
                        text_color: if on { Color::WHITE } else { pp.ink },
                        border: Border { color: if on { pp.acc } else { pp.line2 }, width: 1.0, radius: 999.0.into() },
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
            button(text(code.to_uppercase()).size(11.5).font(if on { SEMI } else { UI }).color(if on { Color::WHITE } else { p.ink }).wrapping(Wrapping::None))
                .padding([3, 9])
                .style(move |_, _| {
                    let pp = pal();
                    button::Style {
                        background: Some(if on { pp.acc } else { pp.surface }.into()),
                        text_color: if on { Color::WHITE } else { pp.ink },
                        border: Border { color: if on { pp.acc } else { pp.line2 }, width: 1.0, radius: 999.0.into() },
                        ..Default::default()
                    }
                })
                .on_press(Msg::Video(VideoMsg::ToggleExtraLang(c_str))),
        );
    }

    let lang_box = container(
        column![
            row![
                row![
                    text("Ngôn ngữ chính").size(12).font(SEMI).color(p.muted).wrapping(Wrapping::None),
                    pick_list(main_opts, cur_main, |o| Msg::Video(VideoMsg::Lang(o.id)))
                        .width(Length::Fill)
                        .padding([5, 9])
                        .text_size(12.5)
                        .menu_style(menu_style),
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
                        .menu_style(menu_style),
                ]
                .spacing(7)
                .align_y(Alignment::Center)
                .width(Length::FillPortion(1)),
            ]
            .spacing(12)
            .width(Length::Fill),
            row![
                text("Xuất thêm .VTT / MP4:").size(12).color(p.muted).wrapping(Wrapping::None),
                extra_pills.wrap().vertical_spacing(4),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
            .width(Length::Fill),
            row![
                checkbox(v.batch_per_lang)
                    .label("Tạo riêng 1 file MP4 cho mỗi ngôn ngữ đã chọn (bỏ tích = 1 MP4 + nhiều file phu-de-<lang>.vtt)")
                    .size(14)
                    .text_size(11.5)
                    .on_toggle(|on| Msg::Video(VideoMsg::BatchPerLang(on))),
                Space::new().width(Length::Fill),
                button(
                    text(if v.busy_translate { "Đang dịch…" } else { "✨ Dịch lời & phụ đề" })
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
    .padding(10)
    .style(panel(p.surface2, 10.0, Some(p.line)));
    body = body.push(lang_box);

    // 3. Khoá Blaze TTS + chọn giọng + tốc độ + Viết lời AI
    let key_row = row![
        text_input(
            if v.has_key { "Đã có khoá Blaze TTS (nhập để đổi)" } else { "Nhập khoá Blaze TTS (tuỳ chọn nếu xuất không tiếng)" },
            &v.key_input,
        )
        .on_input(|s| Msg::Video(VideoMsg::KeyInput(s)))
        .secure(true)
        .padding([6, 10])
        .size(12.5)
        .width(Length::Fill)
        .style(input),
        button(text("Lưu khoá").size(12).font(SEMI).wrapping(Wrapping::None)).padding([6, 12]).style(outline).on_press(Msg::Video(VideoMsg::SaveKey)),
        button(text(if v.busy_voices { "Đang tải…" } else { "Tải giọng" }).size(12).wrapping(Wrapping::None)).padding([6, 12]).style(small).on_press(Msg::Video(VideoMsg::LoadVoices)),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .width(Length::Fill);
    body = body.push(key_row);

    let voice_opts: Vec<OptItem> = if v.voices.is_empty() {
        vec![OptItem { id: v.voice.clone(), label: format!("{} (mặc định)", v.voice) }]
    } else {
        v.voices
            .iter()
            .map(|vi| OptItem { id: vi.id.clone(), label: format!("{} · {} ({})", vi.name, vi.gender, vi.province) })
            .collect()
    };
    let cur_voice = voice_opts.iter().find(|o| o.id == v.voice).cloned();

    let speed_btn = |lbl: &'static str, sp: f64| {
        let on = (v.speed - sp).abs() < 0.01;
        button(text(lbl).size(11.5).font(if on { BOLD } else { UI }).wrapping(Wrapping::None))
            .padding([5, 8])
            .style(if on { rail_on } else { small })
            .on_press(Msg::Video(VideoMsg::Speed(sp)))
    };

    body = body.push(
        row![
            pick_list(voice_opts, cur_voice, |o| Msg::Video(VideoMsg::Voice(o.id)))
                .width(Length::Fill)
                .padding([6, 10])
                .text_size(12.5)
                .menu_style(menu_style),
            row![speed_btn("0.8×", 0.8), speed_btn("1.0×", 1.0), speed_btn("1.15×", 1.15), speed_btn("1.3×", 1.3)].spacing(4),
            button(text(if v.busy_narrate { "Đang soạn…" } else { "✨ Viết lời AI" }).size(12).font(SEMI).color(p.blue).wrapping(Wrapping::None))
                .padding([6, 12])
                .style(outline)
                .on_press(Msg::Video(VideoMsg::NarrateAi)),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    );

    // 4. Danh sách kịch bản từng slide
    let sel_count = v.slides.iter().filter(|(on, _)| *on).count();
    body = body.push(
        row![
            text(format!("Kịch bản từng slide ({sel_count}/{} đã chọn)", v.slides.len())).size(12.5).font(SEMI).color(p.muted),
            Space::new().width(Length::Fill),
            button(text("Chọn hết").size(11.5).color(p.blue).wrapping(Wrapping::None)).padding([2, 8]).style(flat).on_press(Msg::Video(VideoMsg::SelectAllSlides(true))),
            button(text("Bỏ chọn").size(11.5).color(p.muted).wrapping(Wrapping::None)).padding([2, 8]).style(flat).on_press(Msg::Video(VideoMsg::SelectAllSlides(false))),
        ]
        .align_y(Alignment::Center)
        .width(Length::Fill),
    );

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
                    text_input("Lời đọc / phụ đề (để trống = không tiếng, giữ 3.5 giây)…", &s.text)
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
            .padding(10)
            .style(panel(p.surface2, 9.0, Some(p.line))),
        );
    }
    body = body.push(list);

    let foot = row![
        text(format!(
            "Đã chọn {sel_count}/{} slide{}",
            v.slides.len(),
            if v.batch_per_lang && !v.extra_langs.is_empty() {
                format!(" · {} video ngôn ngữ", (1 + v.extra_langs.iter().filter(|l| **l != v.lang).count()).min(5))
            } else if !v.extra_langs.is_empty() {
                format!(" · +{} file .vtt", v.extra_langs.len())
            } else {
                String::new()
            }
        ))
        .size(12)
        .color(p.muted)
        .width(Length::Fill),
        button(text("Huỷ").size(13).wrapping(Wrapping::None)).padding([7, 16]).style(outline).on_press(Msg::Video(VideoMsg::Close)),
        button(text("Tạo video").size(13).font(SEMI).wrapping(Wrapping::None)).padding([7, 20]).style(ink_pill).on_press(Msg::Video(VideoMsg::Start)),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let modal_w = (a.size.width - 48.0).clamp(620.0, 920.0);
    let scroll_h = (a.size.height - 220.0).clamp(260.0, 580.0);

    let modal = container(
        column![
            head,
            container(Space::new()).width(Length::Fill).height(1).style(fill(p.hair)),
            container(
                scrollable(
                    container(body)
                        .width(Length::Fill)
                        .padding(iced::Padding { top: 2.0, right: 16.0, bottom: 4.0, left: 0.0 }),
                )
                .width(Length::Fill),
            )
            .width(Length::Fill)
            .max_height(scroll_h),
            container(Space::new()).width(Length::Fill).height(1).style(fill(p.hair)),
            foot,
        ]
        .spacing(12)
        .width(Length::Fill),
    )
    .width(modal_w)
    .padding(20)
    .style(pop(p.surface, p.line));

    let bg = mouse_area(
        container(Space::new())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| container::Style {
                background: Some(Color::from_rgba8(0, 0, 0, 0.35).into()),
                border: Border::default(),
                ..Default::default()
            }),
    )
    .on_press(Msg::Video(VideoMsg::Close));
    Some(stack![bg, container(modal).width(Length::Fill).height(Length::Fill).center(Length::Fill)].into())
}
