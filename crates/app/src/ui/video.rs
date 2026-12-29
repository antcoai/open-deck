//! Hộp thoại **Tạo / Chỉnh sửa Video thuyết trình** (`crates/video`).

use super::style::*;
use crate::app::{App, Msg};
use crate::videoctl::VideoMsg;
use iced::widget::{button, checkbox, column, container, mouse_area, pick_list, row, scrollable, stack, text, text_input, Column, Space};
use iced::{Alignment, Border, Color, Element, Length};

#[derive(Debug, Clone, PartialEq, Eq)]
struct VoiceOpt {
    id: String,
    label: String,
}

impl std::fmt::Display for VoiceOpt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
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
                "Giữ nguyên hiệu ứng slide, phụ đề WebVTT · để trống lời đọc nếu muốn xuất video không tiếng"
            } else {
                "⚠ Chưa tìm thấy ffmpeg — cài qua `winget install Gyan.FFmpeg` để xuất video"
            })
            .size(12)
            .color(if v.has_ffmpeg { p.muted } else { p.danger }),
        ]
        .spacing(2)
        .width(Length::Fill),
        button(text("×").size(18).color(p.muted)).padding([2, 10]).style(flat).on_press(Msg::Video(VideoMsg::Close)),
    ]
    .align_y(Alignment::Center);

    let mut body = Column::new().spacing(11);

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

    // Tiêu đề + phụ đề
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
        .spacing(10)
        .align_y(Alignment::Center),
    );

    // Khoá Blaze TTS + chọn giọng + tốc độ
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
        button(text("Lưu khoá").size(12).font(SEMI)).padding([6, 12]).style(outline).on_press(Msg::Video(VideoMsg::SaveKey)),
        button(text(if v.busy_voices { "Đang tải…" } else { "Tải giọng" }).size(12)).padding([6, 12]).style(small).on_press(Msg::Video(VideoMsg::LoadVoices)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    body = body.push(key_row);

    let voice_opts: Vec<VoiceOpt> = if v.voices.is_empty() {
        vec![VoiceOpt { id: v.voice.clone(), label: format!("{} (mặc định)", v.voice) }]
    } else {
        v.voices
            .iter()
            .map(|vi| VoiceOpt { id: vi.id.clone(), label: format!("{} · {} ({})", vi.name, vi.gender, vi.province) })
            .collect()
    };
    let cur_voice = voice_opts.iter().find(|o| o.id == v.voice).cloned();

    let speed_btn = |lbl: &'static str, sp: f64| {
        let on = (v.speed - sp).abs() < 0.01;
        button(text(lbl).size(11.5).font(if on { BOLD } else { UI }))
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
            button(text(if v.busy_narrate { "Đang soạn…" } else { "✨ Viết lời bằng AI" }).size(12).font(SEMI).color(p.blue))
                .padding([6, 12])
                .style(outline)
                .on_press(Msg::Video(VideoMsg::NarrateAi)),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    );

    // Danh sách kịch bản từng slide
    let mut list = Column::new().spacing(8);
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
                    text_input("Lời đọc (để trống = không tiếng, giữ 3.5 giây)…", &s.text)
                        .on_input(move |txt| Msg::Video(VideoMsg::SlideText(idx, txt)))
                        .padding([6, 9])
                        .size(12.5)
                        .style(input),
                ]
                .spacing(5),
            )
            .width(Length::Fill)
            .padding(10)
            .style(panel(p.surface2, 9.0, Some(p.line))),
        );
    }
    body = body.push(list);

    let sel_count = v.slides.iter().filter(|(on, _)| *on).count();
    let foot = row![
        text(format!("Đã chọn {sel_count}/{} slide", v.slides.len())).size(12).color(p.muted).width(Length::Fill),
        button(text("Huỷ").size(13)).padding([7, 16]).style(outline).on_press(Msg::Video(VideoMsg::Close)),
        button(text("Tạo video").size(13).font(SEMI)).padding([7, 20]).style(ink_pill).on_press(Msg::Video(VideoMsg::Start)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let modal = container(
        column![
            head,
            container(Space::new()).width(Length::Fill).height(1).style(fill(p.hair)),
            container(scrollable(body)).max_height(460.0),
            container(Space::new()).width(Length::Fill).height(1).style(fill(p.hair)),
            foot,
        ]
        .spacing(12)
        .width(740),
    )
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
    Some(stack![bg, container(modal).center_x(Length::Fill).center_y(Length::Fill)].into())
}
