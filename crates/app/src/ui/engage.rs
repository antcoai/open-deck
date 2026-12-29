//! Popup "Điện thoại / QR" và "Tương tác" trên màn người trình bày (renderRemote / renderEngage).

use super::style::*;
use crate::app::{App, Msg};
use crate::formsctl::QuickEd;
use crate::remotectl::{ETab, RTab};
use deck::forms::{Form, FormKind, QType};
use remote::QuizPhase;
use remote::FormRun;
use iced::widget::{button, column, container, row, svg, text, text_input, Column, Space};
use iced::{Alignment, Color, Element, Length};
use serde_json::json;

fn seg_btn<'a>(label: String, on: bool, m: Option<Msg>) -> Element<'a, Msg> {
    let b = button(container(text(label).size(12).font(SEMI)).center_x(Length::Fill).center_y(Length::Fill)).width(Length::Fill).height(30).padding([0, 8])
        .style(move |_, s| button::Style {
            background: Some(if on { BLUE } else if matches!(s, button::Status::Hovered) { rgb(0x2a2a2a) } else { rgb(0x1f1f1f) }.into()),
            text_color: if on { Color::WHITE } else if matches!(s, button::Status::Disabled) { rgb(0x666666) } else { P_MUT },
            border: iced::Border { color: if on { BLUE } else { P_LINE2 }, width: 1.0, radius: 7.0.into() }, ..Default::default()
        });
    match m { Some(m) => b.on_press(m).into(), None => b.into() }
}

fn wide<'a>(label: String, primary: bool, m: Option<Msg>) -> Element<'a, Msg> {
    let b = button(container(text(label).size(13.5).font(SEMI)).center_x(Length::Fill)).width(Length::Fill).padding([8, 12]).style(if primary { p_end } else { p_tb });
    match m { Some(m) => b.on_press(m).into(), None => b.into() }
}

fn head<'a>(t: &'a str) -> Element<'a, Msg> { text(t).size(11).font(BOLD).color(P_MUT).into() }
fn tip<'a>(t: String) -> Element<'a, Msg> { text(t).size(12.5).color(P_MUT).line_height(1.45).into() }

fn qr_seg(a: &App) -> Element<'_, Msg> {
    let m = a.remote.qr_mode.as_str();
    column![
        head("QR KHÁN GIẢ TRÊN MÀN CHIẾU (PHÍM Q)"),
        row![
            seg_btn("Ẩn".into(), m == "hidden", Some(Msg::QrMode("hidden".into()))),
            seg_btn("Nút mờ".into(), m == "pill", Some(Msg::QrMode("pill".into()))),
            seg_btn("Mở QR".into(), m == "card", Some(Msg::QrMode("card".into()))),
        ].spacing(6),
    ].spacing(6).into()
}

pub fn remote_pop(a: &App) -> Column<'_, Msg> {
    let r = &a.remote;
    if !r.running() {
        let mut c = column![qr_seg(a), tip("Bật máy chủ để tạo 2 mã QR riêng: Khán giả xem trực tiếp (không lộ ghi chú) và Điện thoại điều khiển cho diễn giả.".into())].spacing(8);
        if !r.error.is_empty() { c = c.push(text(r.error.clone()).size(12).color(rgb(0xff6b5e))); }
        return c.push(wide(if r.starting { "Đang bật máy chủ…".into() } else { "Bật máy chủ QR".into() }, true, (!r.starting).then_some(Msg::RemoteStart)));
    }
    let info = &r.info;
    let aud = r.tab == RTab::Audience;
    let (qr, url) = if aud { (&info.audience_qr_svg, &info.audience_url) } else { (&info.presenter_qr_svg, &info.presenter_url) };
    let t = &r.tunnel_status;
    let tun: Element<Msg> = if t.downloading {
        wide(format!("Đang tải cloudflared {}%…", t.download_pct), false, None)
    } else if !t.installed {
        wide("Tải Cloudflare Tunnel (~35 MB, miễn phí)".into(), false, Some(Msg::TunnelDownload))
    } else {
        let on = t.running && t.mode.as_deref() == Some("cloudflared");
        let label = if t.starting { if t.stage.is_empty() { "Đang mở tunnel…".into() } else { t.stage.clone() } }
            else if on { "Tắt chia sẻ Internet".into() } else { "Chia sẻ qua Internet (Cloudflare)".into() };
        wide(label, on, (!t.starting).then_some(Msg::TunnelToggle))
    };
    let mut c = column![
        row![
            seg_btn(format!("Khán giả ({})", info.audience_count), aud, Some(Msg::RemoteTab(RTab::Audience))),
            seg_btn(format!("Diễn giả ({})", info.clients), !aud, Some(Msg::RemoteTab(RTab::Presenter))),
        ].spacing(6),
    ].spacing(8);
    if aud { c = c.push(qr_seg(a)); }
    c = c.push(container(container(svg(svg::Handle::from_memory(qr.clone().into_bytes())).width(174).height(174)).padding(6).style(panel(Color::WHITE, 10.0, None))).center_x(Length::Fill));
    c = c.push(container(text(url.clone()).size(11.5).font(iced::Font::MONOSPACE).color(rgb(0xcccccc))).padding([7, 9]).width(Length::Fill).center_x(Length::Fill).style(panel(P_BG, 6.0, None)));
    c = c.push(container(Space::new()).height(1).width(Length::Fill).style(fill(P_LINE)));
    c = c.push(head("MÁY CHỦ PHÒNG · QR CỐ ĐỊNH"));
    c = c.push(relay_box(a));
    c = c.push(container(Space::new()).height(1).width(Length::Fill).style(fill(P_LINE)));
    c = c.push(head("PHÁT RA INTERNET (HỌP ONLINE)"));
    c = c.push(tun);
    c = c.push(row![
        text_input("Hoặc URL tùy chỉnh (ngrok / Tailscale)…", &r.custom_url).on_input(Msg::CustomUrl).on_submit(Msg::CustomUrlSet).size(12.5).padding([6, 8]).style(p_input),
        button(text("Đặt").size(13)).padding([6, 12]).style(p_tb).on_press(Msg::CustomUrlSet),
    ].spacing(6));
    if !t.error.is_empty() { c = c.push(text(t.error.clone()).size(12).color(rgb(0xff6b5e))); }
    c.push(wide("Tắt máy chủ QR".into(), false, Some(Msg::RemoteStop)))
}

fn hm(ms: i64) -> String { crate::library::when(ms.max(0) as u64).split(' ').next().unwrap_or("").to_string() }

pub fn engage_pop(a: &App) -> Column<'_, Msg> {
    let r = &a.remote;
    let qa = r.qa();
    let pending = qa.iter().filter(|q| !q.answered).count();
    let mut c = column![row![
        seg_btn(format!("Q&A ({pending})"), r.etab == ETab::Qa, Some(Msg::EngageTab(ETab::Qa))),
        seg_btn(if r.run().is_some_and(|f| f.open) { "Biểu mẫu ●".into() } else { "Biểu mẫu".into() }, r.etab == ETab::Forms, Some(Msg::EngageTab(ETab::Forms))),
    ].spacing(6)].spacing(8);
    if !r.running() {
        c = c.push(tip("Khán giả gửi câu hỏi và trả lời biểu mẫu qua mã QR. Mở “Điện thoại / QR” để bật máy chủ.".into()));
    }
    let cur = a.showing.as_ref().map(|s| s.show.index + 1).unwrap_or(0);
    if r.etab == ETab::Qa {
        c = c.push(row![
            seg_btn(format!("{}Nhận câu hỏi", if r.qa_open { "✓ " } else { "" }), r.qa_open, Some(Msg::AudCmd("qaToggle".into(), json!(null)))),
            seg_btn(format!("{}Cảm xúc bay", if r.reactions_on { "✓ " } else { "" }), r.reactions_on, Some(Msg::AudCmd("reactionsToggle".into(), json!(null)))),
        ].spacing(6));
        c = c.push(row![
            seg_btn(format!("{}Xem mọi slide", if r.share_all { "✓ " } else { "" }), r.share_all, Some(Msg::ShareAll)),
            seg_btn(if r.download_busy { "Đang tạo file…".into() } else { format!("{}Cho tải slide", if r.allow_download { "✓ " } else { "" }) },
                r.allow_download, (!r.download_busy).then_some(Msg::AllowDownload)),
        ].spacing(6));
        c = c.push(wide("Xuất danh sách Q&A (.md)".into(), false, Some(Msg::QaExport)));
        let cp = &a.copilot;
        let mut cp_box = column![
            row![
                text("✨ AI Co-pilot Q&A").size(12.5).font(SEMI).color(P_TXT),
                Space::new().width(Length::Fill),
                if cp.busy {
                    small_btn("Dừng".into(), false, Some(Msg::CopilotCancel))
                } else {
                    small_btn("Gợi ý AI".into(), false, (!qa.is_empty()).then_some(Msg::CopilotRun))
                },
            ].spacing(6).align_y(Alignment::Center),
        ].spacing(6);
        if cp.busy {
            cp_box = cp_box.push(text("Đang gom nhóm câu hỏi & đối chiếu ghi chú…").size(11.5).color(P_MUT));
        } else if !cp.error.is_empty() {
            cp_box = cp_box.push(text(cp.error.clone()).size(11.5).color(rgb(0xff6b5e)));
        } else if !cp.clusters.is_empty() {
            cp_box = cp_box.push(row![
                text(format!("{} nhóm · {}", cp.clusters.len(), cp.model)).size(11).color(P_MUT),
                Space::new().width(Length::Fill),
                button(text("Xoá").size(11).color(P_MUT)).padding([1, 6]).style(|_, _| button::Style::default()).on_press(Msg::CopilotClear),
            ].align_y(Alignment::Center));
            for cl in &cp.clusters {
                let ids: Vec<String> = cl.question_ids.clone();
                let meta = match (cl.related_slide, cl.from_notes) {
                    (Some(n), true) => format!(" · Slide {n}"),
                    _ => " · Ngoài ghi chú".into(),
                };
                cp_box = cp_box.push(container(column![
                    text(format!("{} ({}){meta}", cl.topic, cl.count)).size(12).font(SEMI).color(P_TXT),
                    text(cl.suggested_answer.clone()).size(12).color(P_MUT).line_height(1.4),
                    if !ids.is_empty() {
                        Element::from(small_btn("✓ Trả lời cả nhóm".into(), false, Some(Msg::AudCmd("qaAnswerBatch".into(), json!(ids)))))
                    } else {
                        Space::new().into()
                    },
                ].spacing(5)).padding([7, 9]).width(Length::Fill).style(panel(rgb(0x181c22), 7.0, Some(P_LINE2))));
            }
        }
        c = c.push(container(cp_box).padding([8, 10]).width(Length::Fill).style(panel(rgb(0x1c1c1c), 9.0, Some(P_LINE))));
        if !a.engage.qa_prep.is_empty() {
            let mut prep = column![text(format!("💡 Gợi ý trả lời Q&A chuẩn bị trước ({})", a.engage.qa_prep.len())).size(12.5).font(SEMI).color(P_TXT)].spacing(6);
            for (slide, q, ans) in &a.engage.qa_prep {
                let here = *slide == cur;
                let mut it = column![].spacing(3);
                if *slide > 0 { it = it.push(text(format!("Slide {slide}{}", if here { " · Hiện tại" } else { "" })).size(10.5).font(BOLD).color(if here { P_ACC2 } else { P_MUT })); }
                it = it.push(text(q.clone()).size(12.5).font(SEMI).color(P_TXT)).push(text(ans.clone()).size(12).color(P_MUT));
                prep = prep.push(container(it).padding([7, 9]).width(Length::Fill).style(panel(rgb(0x1f1f1f), 8.0, Some(if here { BLUE } else { P_LINE }))));
            }
            c = c.push(prep);
        }
        if qa.is_empty() {
            c = c.push(container(tip("Chưa có câu hỏi nào.".into())).center_x(Length::Fill).padding(8));
        }
        for q in qa.iter().rev() {
            let id = q.id.clone();
            let btn = |label: &str, on: bool, m: Msg| button(container(text(label.to_string()).size(11.5)).center_x(Length::Fill)).width(Length::Fill).height(26).padding(0).on_press(m)
                .style(move |_, _| button::Style { background: Some(if on { BLUE } else { rgb(0x292929) }.into()), text_color: P_TXT,
                    border: iced::Border { color: if on { BLUE } else { P_LINE2 }, width: 1.0, radius: 6.0.into() }, ..Default::default() });
            let card = column![
                row![
                    text(if q.author.is_empty() { "Ẩn danh".to_string() } else { q.author.clone() }).size(11).color(P_MUT),
                    if let Some(sn) = q.slide.filter(|&n| n >= 1) {
                        Element::from(container(text(format!("Slide {sn}")).size(10).font(BOLD).color(P_ACC2)).padding([1, 5]).style(panel(rgb(0x1b2b44), 4.0, None)))
                    } else { Space::new().into() },
                    Space::new().width(Length::Fill),
                    text(hm(q.at)).size(11).color(P_MUT),
                ].spacing(6).align_y(Alignment::Center),
                text(q.text.clone()).size(13).color(P_TXT).line_height(1.4),
                row![
                    btn(if q.spotlight { "Bỏ chiếu" } else { "Chiếu lên màn" }, q.spotlight, Msg::AudCmd("qaSpotlight".into(), json!(id))),
                    btn("Đã trả lời", q.answered, Msg::AudCmd("qaAnswer".into(), json!(id))),
                    btn("✕", false, Msg::AudCmd("qaDelete".into(), json!(id))),
                ].spacing(6),
            ].spacing(6);
            let (spot, ans) = (q.spotlight, q.answered);
            // câu đã trả lời: nền tối hơn (Electron làm mờ 55%)
            c = c.push(container(card).padding([9, 10]).width(Length::Fill).style(move |_| container::Style {
                background: Some(if ans { rgb(0x191919) } else { rgb(0x1f1f1f) }.into()), text_color: ans.then_some(P_MUT),
                border: iced::Border { color: if spot { BLUE } else { P_LINE }, width: 1.0, radius: 9.0.into() }, ..Default::default()
            }));
        }
        return c;
    }
    forms_tab(a, cur, c)
}

fn small_btn<'a>(label: String, on: bool, m: Option<Msg>) -> Element<'a, Msg> {
    let b = button(container(text(label).size(11.5)).center_x(Length::Fill).center_y(Length::Fill)).width(Length::Fill).height(26).padding([0, 6])
        .style(move |_, s| button::Style {
            background: Some(if on { BLUE } else if matches!(s, button::Status::Hovered) { rgb(0x333333) } else { rgb(0x292929) }.into()),
            text_color: if matches!(s, button::Status::Disabled) { rgb(0x666666) } else { P_TXT },
            border: iced::Border { color: if on { BLUE } else { P_LINE2 }, width: 1.0, radius: 6.0.into() }, ..Default::default() });
    match m { Some(m) => b.on_press(m).into(), None => b.into() }
}

fn bar<'a>(label: String, right: String, pct: f32, top: bool) -> Element<'a, Msg> {
    column![
        row![text(label).size(12.5).font(if top { SEMI } else { UI }).color(P_TXT).width(Length::Fill), text(right).size(12).font(BOLD).color(P_TXT)].spacing(8),
        iced::widget::progress_bar(0.0..=100.0, pct).girth(8).style(move |_| iced::widget::progress_bar::Style { background: rgb(0x1a1a1a).into(), bar: if top { P_OK } else { rgb(0x3d7f62) }.into(), border: iced::border::rounded(999) }),
    ].spacing(3).into()
}

fn type_tag(k: QType) -> String { format!("{} {}", k.icon(), k.label()) }

/// Kết quả một câu cho diễn giả (có nút ẩn câu trả lời).
fn result_view<'a>(run: &FormRun, qi: usize) -> Column<'a, Msg> {
    let q = &run.form.questions[qi];
    let s = run.summary(qi, 500);
    let total = s["total"].as_u64().unwrap_or(0);
    let counts: Vec<u64> = s["counts"].as_array().map(|a| a.iter().map(|x| x.as_u64().unwrap_or(0)).collect()).unwrap_or_default();
    let mut c = column![].spacing(7);
    match q.kind {
        QType::Single | QType::Multi => {
            let base = if q.kind == QType::Single { counts.iter().sum::<u64>() } else { total };
            let top = counts.iter().copied().max().unwrap_or(0);
            for (o, &v) in q.options.iter().zip(&counts) {
                let pct = if base > 0 { (v as f32 / base as f32 * 100.0).round() } else { 0.0 };
                c = c.push(bar(o.clone(), format!("{pct}% ({v})"), pct, v > 0 && v == top));
            }
        }
        QType::Scale => {
            let (lo, hi) = q.scale_range();
            let avg = s["avg"].as_f64().map(|a| format!("{a:.1}").replace('.', ",")).unwrap_or_else(|| "–".into());
            c = c.push(row![text(avg).size(26).font(BOLD).color(P_TXT), text(format!(" / {hi}")).size(13).color(P_MUT)].align_y(Alignment::End));
            let n: u64 = counts.iter().sum();
            for (i, &v) in counts.iter().enumerate() {
                let pct = if n > 0 { (v as f32 / n as f32 * 100.0).round() } else { 0.0 };
                c = c.push(bar(format!("{}", lo as usize + i), format!("{v}"), pct, false));
            }
        }
        QType::Wordcloud => {
            // mọi từ (kể cả đã ẩn), bấm để ẩn / hiện
            let mut words: Vec<(String, String, u32, bool)> = Vec::new();
            for r in &run.responses[qi] {
                let w = r.value.as_str().unwrap_or("");
                let k = remote::word_key(w);
                match words.iter_mut().find(|e| e.0 == k) { Some(e) => { e.2 += 1; e.3 &= r.hidden } None => words.push((k, w.to_string(), 1, r.hidden)) }
            }
            words.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
            if words.is_empty() { c = c.push(tip("Chưa có từ nào.".into())) }
            let mut chips = row![].spacing(6);
            for (k, w, n, hid) in words.into_iter().take(60) {
                chips = chips.push(button(row![text(w).size(12.5).color(if hid { rgb(0x777777) } else { P_TXT }), text(format!("{n}")).size(11).font(BOLD).color(if hid { rgb(0x666666) } else { P_OK })].spacing(5))
                    .padding([3, 8]).on_press(Msg::FormHideWord(qi, k))
                    .style(move |_, s| button::Style { background: Some(if hid { rgb(0x1a1a1a) } else if matches!(s, button::Status::Hovered) { rgb(0x3a2a2a) } else { rgb(0x262626) }.into()),
                        border: iced::Border { color: if hid { rgb(0x333333) } else { P_LINE2 }, width: 1.0, radius: 999.0.into() }, ..Default::default() }));
            }
            c = c.push(chips.wrap().vertical_spacing(6));
            c = c.push(text("Bấm vào một từ để ẩn khỏi màn chiếu (bấm lại để hiện).").size(11).color(P_MUT));
        }
        QType::Text | QType::Name | QType::Email | QType::Phone => {
            if run.responses[qi].is_empty() { c = c.push(tip("Chưa có câu trả lời.".into())) }
            for r in run.responses[qi].iter().rev().take(40) {
                let (id, hid) = (r.id.clone(), r.hidden);
                c = c.push(container(row![
                    text(r.value.as_str().unwrap_or("").to_string()).size(12.5).color(if hid { rgb(0x777777) } else { P_TXT }).width(Length::Fill),
                    button(text(if hid { "Hiện" } else { "Ẩn" }).size(11)).padding([2, 8]).style(p_tb).on_press(Msg::AudCmd("formHide".into(), json!({"q": qi, "id": id}))),
                ].spacing(8).align_y(Alignment::Center)).padding([6, 9]).width(Length::Fill).style(panel(if hid { rgb(0x191919) } else { rgb(0x1f1f1f) }, 8.0, Some(P_LINE))));
            }
        }
    }
    c
}

/// Nút quay số trúng thưởng (đố vui, thu thập có họ tên).
fn draw_box<'a>(run: &FormRun, mut c: Column<'a, Msg>) -> Column<'a, Msg> {
    if !run.form.has_names() { return c }
    let left = run.players.iter().filter(|(v, n)| !n.trim().is_empty() && !run.drawn.contains(v)).count();
    c = c.push(head("QUAY SỐ TRÚNG THƯỞNG"));
    if let Some(w) = &run.winner {
        c = c.push(container(column![
            text("Người trúng (đang hiện trên màn chiếu)").size(11).color(P_MUT),
            text(run.name_of(w)).size(18).font(BOLD).color(rgb(0xfbbf24)),
        ].spacing(2)).padding([8, 10]).width(Length::Fill).style(panel(rgb(0x2a2412), 9.0, Some(rgb(0x6b5a1e)))));
    }
    if !run.drawn.is_empty() {
        let names: Vec<String> = run.drawn.iter().map(|v| run.name_of(v)).collect();
        c = c.push(text(format!("Đã trúng: {}", names.join(", "))).size(11.5).color(P_MUT));
    }
    c.push(row![
        seg_btn(if left > 0 { format!("🎲 Quay số ({left} người)") } else { "Hết người để quay".into() }, false, (left > 0).then(|| Msg::AudCmd("formDraw".into(), json!(null)))),
        seg_btn("Ẩn người trúng".into(), false, run.winner.is_some().then(|| Msg::AudCmd("formDrawHide".into(), json!(null)))),
    ].spacing(6))
}

fn end_row<'a>(run: &FormRun, c: Column<'a, Msg>) -> Column<'a, Msg> {
    c.push(row![
        seg_btn(if run.open { "Đóng nhận".into() } else { "Mở lại".into() }, false, Some(Msg::AudCmd(if run.open { "formClose" } else { "formReopen" }.into(), json!(null)))),
        seg_btn("Kết thúc & lưu".into(), false, Some(Msg::AudCmd("formClear".into(), json!(null)))),
    ].spacing(6)).push(row![
        seg_btn("Xuất CSV (Excel)".into(), false, Some(Msg::FormExport(None, true))),
        seg_btn("Xuất Markdown".into(), false, Some(Msg::FormExport(None, false))),
    ].spacing(6))
}

fn quiz_run<'a>(run: FormRun, mut c: Column<'a, Msg>) -> Column<'a, Msg> {
    let n = run.form.questions.len();
    let players = run.players.len();
    let cur = run.stage_q;
    let phase_txt = match (run.phase, cur) {
        (QuizPhase::Lobby, _) => "Phòng chờ: khán giả quét QR và đặt biệt danh".to_string(),
        (QuizPhase::Question, Some(q)) => format!("Đang hỏi câu {}/{n}", q + 1),
        (QuizPhase::Reveal, Some(q)) => format!("Đáp án câu {}/{n}", q + 1),
        (QuizPhase::Board, Some(q)) => format!("Bảng xếp hạng sau câu {}/{n}", q + 1),
        (QuizPhase::Final, _) => "Kết quả chung cuộc".to_string(),
        _ => String::new(),
    };
    c = c.push(container(column![
        text(format!("🏆 {}", run.form.display_title())).size(14).font(BOLD).color(P_TXT),
        row![text(phase_txt).size(11.5).font(SEMI).color(P_OK), text(format!("· {players} người chơi")).size(11.5).color(P_MUT)].spacing(5),
    ].spacing(3)).padding([8, 10]).width(Length::Fill).style(panel(rgb(0x1f1f1f), 9.0, Some(rgb(0x2f6f53)))));
    if let (Some(qi), true) = (cur, run.phase != QuizPhase::Lobby) {
        let q = &run.form.questions[qi];
        let mut qc = column![text(format!("Câu {}. {}", qi + 1, q.text)).size(13.5).font(BOLD).color(P_TXT)].spacing(5);
        if run.phase == QuizPhase::Question {
            let remain = ((run.q_deadline - crate::remotectl::now_ms()).max(0) as f32 / 1000.0).ceil();
            qc = qc.push(row![text(format!("⏱ {remain} giây")).size(13).font(BOLD).color(if remain <= 5.0 { rgb(0xff6b5e) } else { P_TXT }),
                Space::new().width(Length::Fill), text(format!("{}/{players} đã trả lời", run.answered_count(qi))).size(12).color(P_MUT)]);
        } else {
            let s = run.summary(qi, 0);
            let counts: Vec<u64> = s["counts"].as_array().map(|a| a.iter().map(|x| x.as_u64().unwrap_or(0)).collect()).unwrap_or_default();
            let total: u64 = run.answered_count(qi) as u64;
            for (j, o) in q.options.iter().enumerate() {
                let v = counts.get(j).copied().unwrap_or(0);
                let pct = if total > 0 { (v as f32 / total as f32 * 100.0).round() } else { 0.0 };
                qc = qc.push(bar(format!("{}{o}", if q.is_correct(j) { "✓ " } else { "" }), format!("{v}"), pct, q.is_correct(j)));
            }
        }
        c = c.push(container(qc).padding([8, 10]).width(Length::Fill).style(panel(rgb(0x1f1f1f), 9.0, Some(P_LINE))));
    }
    let next = match (run.phase, cur) {
        (QuizPhase::Lobby, _) if n > 0 => Some("▶ Bắt đầu câu 1".to_string()),
        (QuizPhase::Question, _) => Some("Dừng & lộ đáp án".into()),
        (QuizPhase::Reveal, Some(q)) if q + 1 >= n => Some("Xem kết quả chung cuộc".into()),
        (QuizPhase::Reveal, _) => Some("Bảng xếp hạng".into()),
        (QuizPhase::Board, Some(q)) => Some(format!("▶ Câu {}", q + 2)),
        _ => None,
    };
    if let Some(l) = next { c = c.push(wide(l, true, Some(Msg::AudCmd("quizNext".into(), json!(null))))) }
    // bảng xếp hạng hiện tại
    let board = run.leaderboard();
    if !board.is_empty() {
        let mut b = column![head("BẢNG XẾP HẠNG")].spacing(4);
        for (i, r) in board.iter().take(10).enumerate() {
            b = b.push(row![text(format!("{}.", i + 1)).size(12).color(P_MUT).width(22), text(r.name.clone()).size(12.5).color(P_TXT).width(Length::Fill),
                text(format!("{}", r.score)).size(12.5).font(BOLD).color(P_TXT)].spacing(6));
        }
        if board.len() > 10 { b = b.push(text(format!("… và {} người khác", board.len() - 10)).size(11).color(P_MUT)) }
        c = c.push(b);
    } else {
        c = c.push(tip("Chưa có ai vào chơi. Mã QR khán giả đang hiện trên màn chiếu (phím Q để đổi cỡ).".into()));
    }
    let c = draw_box(&run, c);
    end_row(&run, c)
}

fn collect_run<'a>(run: FormRun, mut c: Column<'a, Msg>) -> Column<'a, Msg> {
    let status = if run.open { "● Đang nhận thông tin" } else { "Đã đóng" };
    c = c.push(container(column![
        text(format!("📇 {}", run.form.display_title())).size(14).font(BOLD).color(P_TXT),
        row![text(status).size(11.5).font(SEMI).color(if run.open { P_OK } else { rgb(0xff9b7a) }), text(format!("· {} người đã gửi", run.responders)).size(11.5).color(P_MUT)].spacing(5),
    ].spacing(3)).padding([8, 10]).width(Length::Fill).style(panel(rgb(0x1f1f1f), 9.0, Some(if run.open { rgb(0x2f6f53) } else { P_LINE }))));
    let sq = run.stage_q;
    c = c.push(row![seg_btn(if sq.is_some() { "✓ Hiện số người đăng ký trên màn chiếu".into() } else { "Hiện số người đăng ký trên màn chiếu".into() }, sq.is_some(),
        Some(Msg::AudCmd("formStage".into(), json!({"q": if sq.is_some() { serde_json::Value::Null } else { json!(0) }}))))]);
    c = c.push(tip("Thông tin cá nhân không bao giờ lên màn chiếu. Xem đầy đủ ở mục “Dữ liệu”.".into()));
    let voters = run.voters();
    for (v, at) in voters.iter().rev().take(8) {
        let name = run.name_of(v);
        c = c.push(row![text(if name.is_empty() { "(không có tên)".to_string() } else { name }).size(12.5).color(P_TXT).width(Length::Fill), text(hm(*at)).size(11).color(P_MUT)].spacing(6));
    }
    if voters.len() > 8 { c = c.push(text(format!("… và {} người khác", voters.len() - 8)).size(11).color(P_MUT)) }
    let c = draw_box(&run, c);
    end_row(&run, c)
}

fn forms_tab<'a>(a: &'a App, cur: usize, mut c: Column<'a, Msg>) -> Column<'a, Msg> {
    let r = &a.remote;
    if let Some(run) = r.run().filter(|r| r.form.kind == FormKind::Quiz) { return quiz_run(run, c) }
    if let Some(run) = r.run().filter(|r| r.form.kind == FormKind::Collect) { return collect_run(run, c) }
    if let Some(run) = r.run() {
        let n = run.form.questions.len();
        let status = if run.open { "● Đang nhận trả lời" } else { "Đã đóng" };
        c = c.push(container(column![
            text(run.form.display_title()).size(14).font(BOLD).color(P_TXT),
            row![text(status).size(11.5).font(SEMI).color(if run.open { P_OK } else { rgb(0xff9b7a) }), text(format!("· {} người · {n} câu", run.responders)).size(11.5).color(P_MUT)].spacing(5),
        ].spacing(3)).padding([8, 10]).width(Length::Fill).style(panel(rgb(0x1f1f1f), 9.0, Some(if run.open { rgb(0x2f6f53) } else { P_LINE }))));
        // điều hướng câu đang chiếu
        let sq = run.stage_q;
        let view_q = sq.unwrap_or(0).min(n.saturating_sub(1));
        c = c.push(row![
            small_btn("◀".into(), false, (view_q > 0).then(|| Msg::AudCmd("formStage".into(), json!({"q": view_q - 1})))),
            container(text(format!("Câu {}/{n} · {}", view_q + 1, type_tag(run.form.questions[view_q].kind))).size(12).font(SEMI).color(P_TXT)).center_x(Length::FillPortion(4)),
            small_btn("▶".into(), false, (view_q + 1 < n).then(|| Msg::AudCmd("formStage".into(), json!({"q": view_q + 1})))),
        ].spacing(6).align_y(Alignment::Center));
        c = c.push(row![seg_btn(if sq.is_some() { "✓ Hiện kết quả trên màn chiếu".into() } else { "Hiện kết quả trên màn chiếu".into() }, sq.is_some(),
            Some(Msg::AudCmd("formStage".into(), json!({"q": if sq.is_some() { serde_json::Value::Null } else { json!(view_q) }}))))]);
        let q = &run.form.questions[view_q];
        c = c.push(row![text(q.text.clone()).size(13.5).font(BOLD).color(P_TXT).width(Length::Fill), text(format!("{} trả lời", run.answered_count(view_q))).size(11.5).color(P_MUT)].spacing(8));
        c = c.push(result_view(&run, view_q));
        // các câu khác: số người đã trả lời
        if n > 1 {
            let mut chips = row![].spacing(5);
            for (i, qq) in run.form.questions.iter().enumerate() {
                let on = i == view_q;
                chips = chips.push(button(text(format!("{} {} · {}", i + 1, qq.kind.icon(), run.answered_count(i))).size(11)).padding([3, 8])
                    .on_press(Msg::AudCmd("formStage".into(), json!({"q": i})))
                    .style(move |_, _| button::Style { background: Some(if on { BLUE } else { rgb(0x262626) }.into()), text_color: P_TXT,
                        border: iced::Border { color: if on { BLUE } else { P_LINE2 }, width: 1.0, radius: 999.0.into() }, ..Default::default() }));
            }
            c = c.push(chips.wrap().vertical_spacing(5));
        }
        c = c.push(row![
            seg_btn(if run.open { "Đóng nhận trả lời".into() } else { "Mở lại".into() }, false, Some(Msg::AudCmd(if run.open { "formClose" } else { "formReopen" }.into(), json!(null)))),
            seg_btn("Kết thúc & lưu".into(), false, Some(Msg::AudCmd("formClear".into(), json!(null)))),
        ].spacing(6));
        return c.push(row![
            seg_btn("Xuất CSV (Excel)".into(), false, Some(Msg::FormExport(None, true))),
            seg_btn("Xuất Markdown".into(), false, Some(Msg::FormExport(None, false))),
        ].spacing(6));
    }
    // chưa có biểu mẫu đang chạy: danh sách soạn sẵn + câu hỏi nhanh
    c = c.push(head("BIỂU MẪU CỦA BỘ SLIDE"));
    if a.engage.forms.is_empty() {
        c = c.push(tip("Chưa có biểu mẫu soạn sẵn. Soạn trong màn Sửa → thẻ “Biểu mẫu”, hoặc dùng câu hỏi nhanh bên dưới.".into()));
    }
    let mut list: Vec<&Form> = a.engage.forms.iter().collect();
    // biểu mẫu của slide hiện tại lên đầu
    list.sort_by_key(|f| if f.slide == cur && cur > 0 { 0 } else { 1 });
    for f in list {
        let here = f.slide == cur && cur > 0;
        let badge = match (f.slide, here, f.auto_open) {
            (0, _, _) => "Không gắn slide".to_string(),
            (s, h, auto) => format!("Slide {s}{}{}", if h { " · Hiện tại" } else { "" }, if auto { " · ⚡ tự mở" } else { "" }),
        };
        let prob = f.problem();
        let kinds: String = if f.kind == FormKind::Survey { f.questions.iter().map(|q| q.kind.icon()).collect::<Vec<_>>().join(" ") } else { format!("{} {}", f.kind.icon(), f.kind.label()) };
        let open_btn: Element<Msg> = match &prob {
            None => button(text("▶ Mở").size(12)).padding([3, 10]).style(p_pri).on_press(Msg::FormOpen(f.id.clone())).into(),
            Some(_) => text("Chưa hoàn chỉnh").size(11).color(rgb(0xff9b7a)).into(),
        };
        c = c.push(container(column![
            row![text(badge).size(10.5).font(BOLD).color(if here { P_ACC2 } else { P_MUT }), Space::new().width(Length::Fill), open_btn].align_y(Alignment::Center),
            text(f.display_title()).size(13).font(SEMI).color(P_TXT),
            text(format!("{} câu · {kinds}", f.questions.len())).size(11.5).color(P_MUT),
        ].spacing(4)).padding([7, 9]).width(Length::Fill).style(panel(rgb(0x1f1f1f), 8.0, Some(if here { BLUE } else { P_LINE }))));
    }
    // câu hỏi nhanh
    c = c.push(button(row![text(if r.quick_on { "▾" } else { "▸" }).size(12).color(P_MUT), text("CÂU HỎI NHANH").size(11).font(BOLD).color(P_MUT)].spacing(6))
        .padding([4, 0]).style(|_, _| button::Style::default()).on_press(Msg::Quick(QuickEd::Toggle)));
    if r.quick_on {
        let q = &r.quick;
        let mut kinds = row![].spacing(4);
        for k in [QType::Single, QType::Wordcloud, QType::Text, QType::Scale] {
            kinds = kinds.push(seg_btn(format!("{} {}", k.icon(), match k { QType::Single => "Chọn", QType::Wordcloud => "Từ", QType::Text => "Tự do", _ => "Điểm" }), q.kind == k, Some(Msg::Quick(QuickEd::Kind(k)))));
        }
        let mut f = column![kinds, text_input("Nhập câu hỏi…", &q.text).on_input(|s| Msg::Quick(QuickEd::Text(s))).size(13).padding([7, 9]).style(p_input)].spacing(6);
        if q.kind.has_options() {
            for (i, o) in q.options.iter().enumerate() {
                let mut rr = row![text_input(&format!("Lựa chọn {}", i + 1), o).on_input(move |s| Msg::Quick(QuickEd::Opt(i, s))).size(13).padding([7, 9]).style(p_input)].spacing(4).align_y(Alignment::Center);
                if q.options.len() > 2 { rr = rr.push(button(text("✕").size(11)).padding([4, 7]).style(p_tb).on_press(Msg::Quick(QuickEd::DelOpt(i)))) }
                f = f.push(rr);
            }
            if q.options.len() < deck::forms::MAX_OPTIONS { f = f.push(button(text("+ Thêm lựa chọn").size(12).color(P_ACC2)).padding([2, 0]).style(|_, _| button::Style::default()).on_press(Msg::Quick(QuickEd::AddOpt))) }
        }
        f = f.push(row![
            wide("Mở ngay".into(), true, Some(Msg::Quick(QuickEd::Open(false)))),
            wide("Lưu vào bộ slide & mở".into(), false, Some(Msg::Quick(QuickEd::Open(true)))),
        ].spacing(6));
        c = c.push(f);
    }
    c
}

/// Mục máy chủ phòng: tạo phòng, QR do máy chủ cấp, mở/khoá phòng, quản lý.
fn relay_box(a: &App) -> Element<'_, Msg> {
    use remote::relay::HostStatus;
    let r = &a.remote;
    let err = (!r.relay_err.is_empty()).then(|| text(r.relay_err.clone()).size(12).color(rgb(0xff6b5e)));
    let Some(room) = &r.room else {
        let mut c = column![
            text_input("Địa chỉ máy chủ (vd: phong.congty.vn)", &r.relay_url).on_input(Msg::RelayUrl).size(12.5).padding([6, 8]).style(p_input),
            text_input("Token quản trị", &r.relay_token).on_input(Msg::RelayToken).on_submit(Msg::RelayCreate).secure(true).size(12.5).padding([6, 8]).style(p_input),
            wide(if r.relay_busy { "Đang tạo phòng…".into() } else { "Tạo phòng · dùng QR của máy chủ".into() }, false, (!r.relay_busy).then_some(Msg::RelayCreate)),
        ].spacing(6);
        if let Some(e) = err { c = c.push(e) }
        return c.into();
    };
    let (dot, label) = match &r.relay_status {
        Some(HostStatus::Online) => (rgb(0x22c55e), "Đã nối".to_string()),
        Some(HostStatus::Offline(m)) => (rgb(0xff6b5e), m.clone()),
        _ => (rgb(0xf59e0b), "Đang nối…".to_string()),
    };
    let state = if !room.enabled { "Đang khoá: khán giả chưa vào được".to_string() }
        else if !room.active { "Đã hết hạn".to_string() }
        else { format!("Đang mở · {} người xem", a.remote.info.audience_count) };
    let admin = format!("{}/admin", remote::relay::norm_base(&r.room_link.as_ref().map(|l| l.server.clone()).unwrap_or_default()));
    let mut c = column![
        row![
            text("Phòng").size(13).color(P_MUT),
            text(room.id.clone()).size(15).font(BOLD).color(P_TXT),
            Space::new().width(Length::Fill),
            container(Space::new()).width(8).height(8).style(panel(dot, 4.0, None)),
            text(label).size(12).color(P_MUT).wrapping(iced::widget::text::Wrapping::None),
        ].spacing(8).align_y(Alignment::Center),
        text(state).size(12.5).color(if room.enabled && room.active { rgb(0x86efac) } else { P_MUT }),
        row![
            seg_btn(if room.enabled { "Khoá phòng".into() } else { "Mở phòng".into() }, !room.enabled, (!r.relay_busy).then_some(Msg::RelayToggle)),
            seg_btn("Quản lý".into(), false, Some(Msg::OpenUrl(admin))),
            seg_btn("Rời phòng".into(), false, Some(Msg::RelayLeave)),
        ].spacing(6),
    ].spacing(7);
    if let Some(e) = err { c = c.push(e) }
    c.into()
}
