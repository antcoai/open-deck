//! Màn bộ slide đã mở: cột ảnh thu nhỏ, slide xem trước (webview), khay ghi chú (home.html #deckView).

use super::style::*;
use crate::app::{App, DragSplit, Msg};
use crate::layout;
use iced::widget::{button, column, container, image, row, text, Column, Space};
use iced::{Alignment, Element, Length};

pub const EMPTY_NOTES: &str = "Slide này chưa có ghi chú. Thêm \"notes\" trong deck.json hoặc <aside class=\"notes\"> trong slide.";

/// Ô ảnh thu nhỏ: ảnh thật nếu đã chụp, không thì thẻ chữ (tên slide).
pub fn thumb_face<'a>(a: &'a App, i: usize, w: f32, dark: bool) -> Element<'a, Msg> {
    let p = pal();
    let h = w / a.ratio();
    if let Some(Some(img)) = a.thumbs.get(i) {
        return image(img.clone()).width(w).height(h).content_fit(iced::ContentFit::Cover).into();
    }
    let title = a.deck.as_ref().and_then(|d| d.slides.get(i)).map(|s| s.title.clone()).unwrap_or_default();
    container(text(title).size((w / 16.0).clamp(9.0, 13.0)).color(if dark { P_MUT } else { p.muted }))
        .padding(8).width(w).height(h).align_y(Alignment::End)
        .style(fill(if dark { rgb(0x2b2b2b) } else { p.surface2 })).into()
}

pub fn view(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let Some(d) = &a.deck else { return Space::new().into() };
    let nh = layout::notes_h(a.size.height, a.notes_ratio);
    let mut body = row![];
    if a.side {
        let sw = layout::side_w(a.size.width, a.deck_left_ratio);
        let tw = (sw - 65.0).max(80.0); // .list 8+12, .it2 4+4, số 20, khe 6, thanh cuộn
        let mut list = Column::new().spacing(10).padding(iced::Padding { top: 18.0, right: 16.0, bottom: 20.0, left: 12.0 });
        if let Some(inv) = super::guide::invite_card_compact(a, super::guide::GuideContext::Deck) {
            list = list.push(inv);
        }
        if let Some(meta) = &a.import_meta {
            let det = match meta.detector.as_str() {
                "single_html_bundle_sa" => "HTML Bundle",
                "opendeck_html_export" => "HTML OpenDeck",
                "single_html_multi_slide" => "HTML đa slide",
                "single_html_document_slides" => "HTML tài liệu-slide",
                "zip_multi_html" => "ZIP nhiều HTML",
                "zip_web_export" => "ZIP xuất Web",
                "headless_dom_snapshot" => "Ảnh chụp DOM",
                "spa_needs_headless" => "SPA động",
                _ => "HTML ngoài",
            };
            let mut summary = format!("{det} · {} slide", meta.slide_count);
            if meta.deduped_assets > 0 {
                summary.push_str(&format!(" · gộp {} ảnh", meta.deduped_assets));
            }
            let font_note = if a.import_fonts_busy {
                Some("Đang tải font offline…".to_string())
            } else if meta.fonts_status == "offline" {
                Some(format!("Font offline ({})", meta.google_fonts.len()))
            } else if meta.fonts_status == "online_fallback" {
                Some("Đang dùng link font online".to_string())
            } else {
                None
            };
            let mut card = Column::new()
                .spacing(5)
                .push(text("BẢN NHẬP TẠM (CHƯA LƯU)").size(10.0).font(BOLD).color(p.acc))
                .push(text(summary).size(11.5).color(p.ink));
            if let Some(fn_s) = font_note {
                card = card.push(text(fn_s).size(10.5).color(p.muted));
            }
            if a.import_headless_busy {
                card = card.push(text("Đang dựng lại bằng trình duyệt…").size(10.5).color(p.blue));
            }
            let btns = row![
                button(text("Lưu thư viện").size(11.0).font(SEMI).color(p.on_acc).wrapping(iced::widget::text::Wrapping::None))
                    .padding([4, 8])
                    .style(ink_pill)
                    .on_press(Msg::SaveImportedDeck),
                button(text("Dựng lại").size(11.0).wrapping(iced::widget::text::Wrapping::None))
                    .padding([4, 7])
                    .style(outline)
                    .on_press_maybe((!a.import_headless_busy).then_some(Msg::RunImportHeadless)),
            ]
            .spacing(5);
            card = card.push(btns);
            list = list.push(container(card).width(Length::Fill).padding([8, 9]).style(panel(p.surface2, 8.0, Some(p.line))));
        }
        for i in 0..d.slides.len() {
            let sel = i == a.idx;
            let multi = a.multi_slides.contains(&i);
            list = list.push(row![
                container(text(if multi { format!("✓{}", i + 1) } else { format!("{}", i + 1) }).size(12.5).font(if sel || multi { BOLD } else { UI }).color(if sel || multi { p.acc } else { p.muted })).width(24).align_x(Alignment::End),
                {
                    let btn: Element<Msg> = button(thumb_face(a, i, tw, false)).padding(1).style(thumb(sel || multi)).on_press(Msg::Select(i)).into();
                    match super::collab::thumb_badges(a, i) {
                        Some(bd) => iced::widget::stack![btn, container(bd).padding(4).align_y(Alignment::End)].into(),
                        None => btn,
                    }
                },
            ].spacing(6));
        }
        body = body.push(row![
            container(crate::ui::style::scroll(list).height(Length::Fill)).width(sw - 5.0).height(Length::Fill).style(fill(p.bg)),
            super::split_handle(a, DragSplit::DeckLeft, true),
        ]);
    }
    let slide = d.slides.get(a.idx);
    let notes = slide.map(|s| s.notes.trim().to_string()).unwrap_or_default();
    let notes_el: Element<Msg> = if notes.is_empty() {
        text(EMPTY_NOTES).size(15).font(ITALIC).color(p.muted).into()
    } else {
        crate::ui::style::scroll(text(notes).size(16).color(p.ink).line_height(1.5)).height(Length::Fill).into()
    };
    let tray = column![
        super::split_handle(a, DragSplit::Notes, false),
        container(column![text("GHI CHÚ").size(12).font(BOLD).color(p.muted), notes_el].spacing(8))
            .padding([12, 14]).width(Length::Fill).height((nh - 5.0).max(40.0)).style(fill(p.tray)),
    ];
    // vùng slide: webview phủ lên (layout::deck_preview_custom); để trống cùng màu nền sân khấu
    let stage = container(Space::new()).width(Length::Fill).height(Length::Fill).style(fill(p.stage));
    body.push(column![stage, tray].width(Length::Fill)).into()
}
