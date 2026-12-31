//! Trợ lý AI (ai.js + ai.css): khung trò chuyện ở thẻ "Trợ lý AI" của màn sửa.

use super::icons as ic;
use super::style::*;
use crate::app::{App, Msg};
use iced::widget::{button, column, container, pick_list, row, scrollable, text, text_editor, tooltip, Column, Row, Space};
use iced::{Alignment, Border, Color, Element, Length};
use serde_json::Value;

const SUG: [&str; 4] = ["Làm bài trình bày 10 slide về: ", "Làm đẹp lại slide này, giữ nguyên nội dung", "Viết ghi chú người nói cho mọi slide", "Rút gọn chữ ở các slide quá nhiều chữ"];
const QUICK: [(&str, &str); 4] = [
    ("Làm đẹp", "Làm đẹp lại slide này, giữ nguyên nội dung."),
    ("Rút gọn", "Rút gọn chữ trên slide này cho dễ đọc khi chiếu, giữ đủ ý."),
    ("Viết ghi chú", "Viết ghi chú người nói cho slide này."),
    ("Thêm slide tiếp", "Thêm một slide mới ngay sau slide này, phát triển tiếp ý của nó."),
];

/// Lựa chọn trong danh sách (hiện nhãn, giữ id).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opt { pub id: String, pub label: String }
impl std::fmt::Display for Opt { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.label) } }

fn tip<'a>(w: impl Into<Element<'a, Msg>>, t: impl Into<String>) -> Element<'a, Msg> {
    tooltip(w, container(text(t.into()).size(12).color(Color::WHITE)).padding([3, 7]).style(tip_box()), tooltip::Position::Top).into()
}

fn ib<'a>(src: &'static str, t: &'a str, m: Option<Msg>) -> Element<'a, Msg> {
    let p = pal();
    let b = button(icon(src, 16.0, p.muted)).padding(6).style(flat);
    tip(match m { Some(m) => b.on_press(m), None => b }, t)
}

fn chip_style(_t: &iced::Theme, s: button::Status) -> button::Style {
    let p = pal();
    let hov = matches!(s, button::Status::Hovered);
    button::Style { background: Some(tint(0.055).into()), text_color: if hov { p.ink } else { p.muted },
        border: Border { color: if hov { p.blue } else { tint(0.0) }, width: 1.0, radius: 13.0.into() }, ..Default::default() }
}

/// Markdown gọn như md() của ai.js: đoạn, danh sách, tiêu đề in đậm; bỏ dấu ** và `.
fn md<'a>(t: &str, color: Color) -> Element<'a, Msg> {
    let mut c = Column::new().spacing(5);
    for line in t.split('\n') {
        let l = line.trim();
        if l.is_empty() { continue }
        let clean = |s: &str| s.replace("**", "").replace('`', "");
        let bullet = l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")).or_else(|| l.strip_prefix("• "));
        let num = l.find(|ch: char| !ch.is_ascii_digit()).filter(|&i| i > 0 && (l[i..].starts_with(". ") || l[i..].starts_with(") "))).map(|i| (&l[..i], &l[i + 2..]));
        let head = l.strip_prefix('#').map(|h| h.trim_start_matches('#').trim());
        c = c.push(if let Some(b) = bullet {
            row![text("•").size(13.5).color(color), text(clean(b)).size(13.5).color(color)].spacing(7).into()
        } else if let Some((n, b)) = num {
            Element::from(row![text(format!("{n}.")).size(13.5).color(color), text(clean(b)).size(13.5).color(color)].spacing(7))
        } else if let Some(h) = head {
            text(clean(h)).size(13.5).font(BOLD).color(color).into()
        } else {
            text(clean(l)).size(13.5).color(color).into()
        });
    }
    c.into()
}

fn files_row<'a>(files: &[Value]) -> Option<Element<'a, Msg>> {
    if files.is_empty() { return None }
    let p = pal();
    let mut r = Row::new().spacing(4);
    for f in files {
        r = r.push(container(text(f["name"].as_str().unwrap_or("").to_string()).size(11.5).color(p.muted)).padding([2, 9]).style(panel(p.surface, 12.0, Some(p.line2))));
    }
    Some(r.wrap().into())
}

fn message<'a>(m: &Value) -> Element<'a, Msg> {
    let pal_c = pal();
    if m["role"] == "user" {
        let mut c = column![text(m["text"].as_str().unwrap_or("").to_string()).size(13.5).color(pal_c.ink)].spacing(5);
        if let Some(f) = files_row(m["files"].as_array().map(|v| v.as_slice()).unwrap_or(&[])) { c = c.push(f) }
        return row![Space::new().width(Length::FillPortion(1)),
            container(c).padding([8, 12]).max_width(320).style(move |_| container::Style { background: Some(pal_c.blue_soft.into()), border: Border { radius: iced::border::Radius { top_left: 12.0, top_right: 12.0, bottom_right: 3.0, bottom_left: 12.0 }, ..Default::default() }, ..Default::default() })].into();
    }
    let mut c = Column::new().spacing(6);
    c = c.push(text(m["account"].as_str().filter(|s| !s.is_empty()).unwrap_or("Trợ lý").to_string()).size(11).font(BOLD).color(pal_c.muted2));
    let parts = m["parts"].as_array().cloned().unwrap_or_default();
    for p in &parts {
        match p["t"].as_str().unwrap_or("") {
            "text" => c = c.push(md(p["text"].as_str().unwrap_or(""), pal_c.ink)),
            "note" => c = c.push(container(text(p["text"].as_str().unwrap_or("").to_string()).size(12.5).color(pal_c.muted)).padding([6, 10]).style(panel(pal_c.surface2, 8.0, None))),
            "think" => c = c.push(column![text("▸ Suy nghĩ").size(12.5).color(pal_c.muted2)]),
            "tool" => {
                let (mark, col) = match p["ok"].as_bool() { None => ("●", pal_c.muted), Some(true) => ("✓", pal_c.ok), Some(false) => ("!", pal_c.danger) };
                c = c.push(row![container(text(mark).size(12.5).color(col)).width(12).align_x(Alignment::Center), text(p["label"].as_str().unwrap_or("").to_string()).size(12.5).color(pal_c.muted)].spacing(8));
            }
            _ => {}
        }
    }
    let last_tool_running = parts.last().is_some_and(|p| p["t"] == "tool" && p["ok"].is_null());
    if m["state"] == "run" && !last_tool_running { c = c.push(text("Đang làm…").size(12.5).color(pal_c.muted2)) }
    if let Some(e) = m["error"].as_str().filter(|s| !s.is_empty()) {
        let mut er = column![text(e.to_string()).size(12.5).color(pal_c.danger)].spacing(6);
        if crate::aictl::needs_login(e) { er = er.push(button(text("Kết nối tài khoản AI").size(12.5)).padding([4, 10]).style(small).on_press(Msg::Ac(crate::app::Ac::Open))) }
        c = c.push(container(er).padding([6, 10]).style(panel(pal_c.danger_bg, 8.0, Some(pal_c.danger_line))));
    }
    let mut end = Row::new().spacing(10).align_y(Alignment::Center);
    let mut any = false;
    if m["state"] == "stop" { end = end.push(text("Đã dừng").size(11.5).color(pal_c.muted2)); any = true }
    if m["undone"].as_bool() == Some(true) { end = end.push(text("Đã hoàn tác").size(11.5).color(pal_c.muted2)); any = true }
    if m["canUndo"].as_bool() == Some(true) {
        end = end.push(button(text("Hoàn tác lượt này").size(11.5)).padding([2, 8]).style(chip_style).on_press(Msg::AiUndo(m["id"].as_str().unwrap_or("").to_string())));
        any = true;
    }
    if any { c = c.push(end) }
    c.into()
}

fn log(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let ai = &a.ai;
    if ai.msgs.is_empty() {
        let mut sug = Column::new().spacing(6);
        for s in SUG {
            sug = sug.push(button(text(s).size(13).color(p.ink)).width(Length::Fill).padding([9, 11]).on_press(Msg::AiQuick(s.to_string()))
                .style(|_, st| {
                    let p = pal();
                    button::Style { background: Some(tint(0.055).into()), text_color: p.ink, border: Border { color: if matches!(st, button::Status::Hovered) { p.blue } else { tint(0.0) }, width: 1.0, radius: 8.0.into() }, ..Default::default() }
                }));
        }
        return container(column![
            text("Bạn muốn làm gì với bộ slide?").size(15).font(BOLD).color(p.ink),
            text("Gõ yêu cầu ở ô bên dưới hoặc đính kèm tài liệu. Trợ lý sửa thẳng vào slide, và bạn hoàn tác được.").size(13).color(p.muted),
            sug,
        ].spacing(6)).padding(12).height(Length::Fill).align_y(Alignment::Center).into();
    }
    let mut c = Column::new().spacing(12).padding(12);
    for m in &ai.msgs { c = c.push(message(m)) }
    crate::ui::style::scroll(c).anchor_bottom().height(Length::Fill).into()
}

fn chats(a: &App) -> Option<Element<'_, Msg>> {
    let p = pal();
    let ai = &a.ai;
    if ai.chats.len() < 2 && ai.msgs.is_empty() { return None }
    let opts: Vec<Opt> = ai.chats.iter().map(|(id, t)| Opt { id: id.clone(), label: t.clone() }).collect();
    let cur = opts.iter().find(|o| o.id == ai.chat).cloned();
    let pl = pick_list(opts, cur, |o: Opt| Msg::AiChatOpen(o.id)).text_size(12.5).padding([4, 8]).width(Length::Fill).menu_style(menu_style).style(pick_style);
    let mut r = row![pl].spacing(4).align_y(Alignment::Center);
    if !ai.msgs.is_empty() {
        let col = if ai.del_sure { p.danger } else { p.muted };
        r = r.push(tip(button(icon(ic::AIDEL, 15.0, col)).padding(5).style(flat).on_press(Msg::AiChatDel), "Xoá cuộc trò chuyện này"));
    }
    Some(container(r).padding([6, 10]).into())
}

fn memory(a: &App) -> Option<Element<'_, Msg>> {
    let p = pal();
    let ai = &a.ai;
    if ai.brief.is_empty() { return None }
    let head = button(row![
        text(if ai.brief_open { "▾ AI đang nhớ" } else { "▸ AI đang nhớ" }).size(12.5).font(SEMI).color(p.muted),
        text(format!("({})", ai.brief.len())).size(11.5).color(p.muted2),
    ].spacing(4)).padding([4, 10]).style(flat).on_press(Msg::AiBriefToggle);
    let mut c = column![head].spacing(2);
    if ai.brief_open {
        for (l, t, v) in &ai.brief {
            c = c.push(row![
                text(format!("{l} ")).size(12).font(BOLD).color(p.ink), text(t.clone()).size(12).color(p.muted).width(Length::Fill),
                button(text("×").size(13).color(p.muted2)).padding([0, 6]).style(flat).on_press(Msg::AiBriefRm(v.clone())),
            ].padding([0, 12]).align_y(Alignment::Center));
        }
    }
    Some(c.into())
}

fn queue(a: &App) -> Option<Element<'_, Msg>> {
    if a.ai.queue.is_empty() { return None }
    let p = pal();
    let mut c = Column::new().spacing(4);
    for q in &a.ai.queue {
        let id = q["id"].as_str().unwrap_or("").to_string();
        let t = q["text"].as_str().filter(|s| !s.is_empty()).map(str::to_string)
            .unwrap_or_else(|| q["files"].as_array().map(|f| f.iter().filter_map(|x| x["name"].as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_default());
        c = c.push(row![
            button(text(t).size(12).color(p.ink)).width(Length::Fill).padding([3, 6]).style(flat).on_press(Msg::AiUnqueue(id.clone(), true)),
            text("Đang chờ").size(11).color(p.muted2),
            button(text("×").size(13).color(p.muted2)).padding([0, 6]).style(flat).on_press(Msg::AiUnqueue(id, false)),
        ].spacing(6).align_y(Alignment::Center));
    }
    Some(container(c).padding([4, 6]).style(panel(p.surface2, 8.0, None)).into())
}

fn truncate_chars(s: &str, max: usize) -> String {
    let mut chars = s.chars();
    let out: String = chars.by_ref().take(max).collect();
    if chars.next().is_some() { format!("{out}…") } else { out }
}

/// Tìm vị trí dấu `/` mở lệnh kỹ năng ở cuối chuỗi nhập (tránh nhận nhầm URL hoặc đường dẫn file).
fn slash_token_start(t: &str) -> Option<usize> {
    let s = t.trim_end_matches(['\r', '\n']);
    let pos = s.rfind('/')?;
    if pos > 0 && !s[..pos].chars().next_back().is_some_and(char::is_whitespace) {
        return None;
    }
    let rest = &s[pos + 1..];
    if rest.chars().any(|c| c.is_whitespace() || c == '/') {
        return None;
    }
    Some(pos)
}

/// Trả về từ khoá lọc sau dấu `/` nếu người dùng đang gõ lệnh kỹ năng.
pub(crate) fn slash_query(t: &str) -> Option<&str> {
    let s = t.trim_end_matches(['\r', '\n']);
    let pos = slash_token_start(s)?;
    Some(&s[pos + 1..])
}

/// Xoá đoạn `/...` đang gõ dở khỏi chuỗi nhập (giữ lại phần câu lệnh phía trước nếu có).
pub(crate) fn strip_slash_token(t: &str) -> String {
    let s = t.trim_end_matches(['\r', '\n']);
    match slash_token_start(s) {
        Some(0) => String::new(),
        Some(pos) => s[..pos].to_string(),
        None => t.to_string(),
    }
}

/// Khớp lệnh `/chinh-ta` (mở hộp thoại Rà soát chính tả offline 0 token).
pub(crate) fn matches_spell_slash(q: &str) -> bool {
    if q.is_empty() { return true }
    let ql = q.to_lowercase();
    ["chinh-ta", "chính tả", "chinh ta", "spell", "kiem-tra-chinh-ta", "kiểm tra chính tả", "ra-soat", "rà soát", "loi", "lỗi"]
        .iter()
        .any(|k| k.contains(&ql) || ql.contains(k))
}

/// Menu gợi ý nhanh kỹ năng khi người dùng gõ `/` trong ô chat AI hoặc ô Tạo slide trang chủ.
pub(crate) fn slash_popup<'a>(a: &'a App, q: &str, include_spell: bool) -> Element<'a, Msg> {
    let p = pal();
    let ql = q.to_lowercase();
    let show_spell = include_spell && a.deck.is_some() && matches_spell_slash(q);
    let src_list = if a.skills.list.is_empty() { a.ai.svc.skills_list() } else { a.skills.list.clone() };
    let hits: Vec<_> = src_list
        .into_iter()
        .filter(|s| {
            s.on && (ql.is_empty()
                || s.id.to_lowercase().contains(&ql)
                || s.name.to_lowercase().contains(&ql)
                || s.desc.to_lowercase().contains(&ql)
                || s.group.to_lowercase().contains(&ql))
        })
        .collect();
    let count = hits.len() + usize::from(show_spell);
    if count == 0 {
        return container(
            row![
                text(format!("Không có kỹ năng nào đang bật khớp “/{q}”.")).size(11.5).color(p.muted2).width(Length::Fill),
                button(text("Quản lý kỹ năng…").size(11.0).font(SEMI).color(p.acc)).padding([2, 8]).style(chip_style).on_press(Msg::Skill(crate::ui::skills::SkillMsg::Open)),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([7, 10])
        .width(Length::Fill)
        .style(panel(p.surface, 8.0, Some(p.hair)))
        .into();
    }
    let mut m = Column::new().spacing(2);
    if show_spell {
        let badge = container(text("0 token offline").size(10.0).font(SEMI).color(p.acc))
            .padding([1, 6])
            .style(panel(p.acc_soft, 999.0, Some(p.acc)));
        let sub = if !a.multi_slides.is_empty() {
            format!("Quét {} slide đang chọn · tiêu đề, nội dung, ghi chú", a.multi_slides.len())
        } else {
            "Quét chính tả, lặp từ, ghi chú (hỗ trợ chọn nhiều slide)".to_string()
        };
        let body = column![
            row![
                text("/chinh-ta").size(11.5).font(SEMI).color(p.acc),
                text("Rà soát chính tả & nội dung").size(12.5).font(SEMI).color(p.ink),
                Space::new().width(Length::Fill),
                badge,
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            text(sub).size(11.0).color(p.muted2).wrapping(iced::widget::text::Wrapping::None),
        ]
        .spacing(1);
        m = m.push(
            button(body)
                .width(Length::Fill)
                .padding([6, 8])
                .style(|_, st| {
                    let pp = pal();
                    let hov = matches!(st, button::Status::Hovered | button::Status::Pressed);
                    button::Style {
                        background: Some(if hov { pp.surface2 } else { pp.acc_soft }.into()),
                        text_color: pp.ink,
                        border: Border { color: pp.acc, width: if hov { 1.0 } else { 0.6 }, radius: 7.0.into() },
                        ..Default::default()
                    }
                })
                .on_press(Msg::AiSlashSpell),
        );
    }
    for s in hits {
        let id_pick = s.id.clone();
        let picked = a.ai.picked_skills.contains(&s.id);
        let desc = truncate_chars(&s.desc, 58);
        let badge = container(text(if s.inline_ready { "≤4KB" } else { "Lazy" }).size(10.0).font(SEMI).color(p.muted2))
            .padding([1, 6])
            .style(panel(p.surface2, 999.0, None));
        let mut top = row![
            text(format!("/{}", s.id)).size(11.5).font(SEMI).color(p.blue),
            text(s.name).size(12.5).font(SEMI).color(p.ink),
        ]
        .spacing(6)
        .align_y(Alignment::Center);
        if picked {
            top = top.push(text("✓").size(11.5).font(BOLD).color(p.ok));
        }
        top = top.push(Space::new().width(Length::Fill)).push(badge);
        let body = column![top, text(desc).size(11.0).color(p.muted2).wrapping(iced::widget::text::Wrapping::None)].spacing(1);
        m = m.push(
            button(body)
                .width(Length::Fill)
                .padding([6, 8])
                .style(|_, st| {
                    let pp = pal();
                    let hov = matches!(st, button::Status::Hovered | button::Status::Pressed);
                    button::Style {
                        background: hov.then(|| pp.hov.into()),
                        text_color: pp.ink,
                        border: Border { radius: 7.0.into(), ..Default::default() },
                        ..Default::default()
                    }
                })
                .on_press(Msg::Skill(crate::ui::skills::SkillMsg::PickForChat(id_pick))),
        );
    }
    let head = row![
        text(format!("Kỹ năng & lệnh khả dụng ({count})")).size(11.0).font(BOLD).color(p.muted),
        Space::new().width(Length::Fill),
        text("Gõ tên để lọc · Cuộn xem thêm").size(10.5).color(p.muted2),
    ]
    .padding([2, 6])
    .align_y(Alignment::Center);
    container(
        column![
            head,
            container(Space::new()).width(Length::Fill).height(1).style(fill(p.hair)),
            container(crate::ui::style::scroll(m.padding(iced::Padding { top: 2.0, right: 6.0, bottom: 2.0, left: 0.0 }))).max_height(220.0),
        ]
        .spacing(4),
    )
    .padding(6)
    .width(Length::Fill)
    .style(|_| {
        let pp = pal();
        container::Style {
            background: Some(pp.surface.into()),
            border: Border { color: pp.line2, width: 1.0, radius: 10.0.into() },
            shadow: iced::Shadow {
                color: rgba(0x000000, if pp.dark { 0.35 } else { 0.10 }),
                offset: iced::Vector::new(0.0, 4.0),
                blur_radius: 12.0,
            },
            ..Default::default()
        }
    })
    .into()
}

/// Thẻ lối tắt Rà soát chính tả offline ở đầu khung Trợ lý AI.
fn spell_card(a: &App) -> Option<Element<'_, Msg>> {
    let deck = a.deck.as_ref()?;
    let p = pal();
    let count = deck.slides.len();
    let sub = if !a.multi_slides.is_empty() {
        format!("Quét {} slide đang chọn · Hoặc gõ /chinh-ta", a.multi_slides.len())
    } else {
        format!("Quét {count} slide · Hoặc gõ /chinh-ta")
    };
    let badge = container(text("0 token offline").size(10.5).font(SEMI).color(p.acc))
        .padding([2, 7])
        .style(panel(p.surface, 999.0, Some(p.acc)));
    let body = row![
        container(icon(ic::BPREVIEW, 16.0, p.acc)).center(28).style(panel(p.surface, 8.0, Some(p.acc))),
        column![
            row![
                text("Rà soát chính tả").size(12.5).font(BOLD).color(p.ink),
                Space::new().width(Length::Fill),
                badge,
            ]
            .align_y(Alignment::Center)
            .spacing(4),
            text(sub).size(11.0).color(p.muted),
        ]
        .spacing(1)
        .width(Length::Fill),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    let card_btn = button(body)
        .width(Length::Fill)
        .padding([8, 10])
        .style(|_, s| {
            let pp = pal();
            let hov = matches!(s, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(if hov { pp.surface } else { pp.acc_soft }.into()),
                text_color: pp.ink,
                border: Border { color: pp.acc, width: if hov { 1.4 } else { 1.0 }, radius: 10.0.into() },
                ..Default::default()
            }
        })
        .on_press(Msg::Spell(crate::ui::diff_review::SpellMsg::Open));
    Some(container(card_btn).padding(iced::Padding { top: 8.0, right: 10.0, bottom: 2.0, left: 10.0 }).into())
}

fn input_box(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let ai = &a.ai;
    let mut c = Column::new().spacing(5);
    if let Some(q) = queue(a) { c = c.push(q) }
    // nút nhanh + bước đang làm
    let mut quick = Row::new().spacing(5).align_y(Alignment::Center);
    let doing = ai.doing();
    if !doing.is_empty() { quick = quick.push(text(doing).size(12).color(p.muted2)) }
    for (l, q) in QUICK {
        let b = button(text(l).size(12)).padding([3, 10]).style(chip_style);
        quick = quick.push(if ai.running { b } else { b.on_press(Msg::AiQuick(q.to_string())) });
    }
    c = c.push(crate::ui::style::scroll(quick).direction(scrollable::Direction::Horizontal(scrollable::Scrollbar::new().width(0).scroller_width(0))));
    // trang đang mở / chọn nhiều trang + file đính kèm
    let mut chips = Row::new().spacing(4);
    let mut has = false;
    if !a.multi_slides.is_empty() {
        let nums: Vec<String> = a.multi_slides.iter().map(|i| (i + 1).to_string()).collect();
        let summary = if nums.len() <= 6 { nums.join(", ") } else { format!("{}…{}", nums[0], nums[nums.len() - 1]) };
        chips = chips.push(
            button(text(format!("{} slide: {summary}  ×", nums.len())).size(11.5).font(SEMI).color(p.acc))
                .padding([2, 9])
                .style(|_, _| {
                    let p = pal();
                    button::Style { background: Some(p.acc_soft.into()), text_color: p.acc, border: Border { color: p.acc, width: 1.0, radius: 12.0.into() }, ..Default::default() }
                })
                .on_press(Msg::ClearMultiSlides),
        );
        has = true;
    } else if ai.auto {
        if let Some(s) = a.deck.as_ref().and_then(|d| d.slides.get(a.idx)) {
            chips = chips.push(container(text(format!("Trang {} · {}", a.idx + 1, s.title)).size(11.5).color(p.blue)).padding([2, 9]).style(panel(p.surface, 12.0, Some(p.blue))));
            has = true;
        }
    }
    if a.deck.is_some() {
        let pk_on = a.ai_page_picker;
        chips = chips.push(
            button(text(if pk_on { "▾ Chọn trang" } else { "+ Chọn trang" }).size(11.5).color(if pk_on { p.acc } else { p.muted }))
                .padding([2, 9])
                .style(move |_, s| {
                    let p = pal();
                    let hov = matches!(s, button::Status::Hovered);
                    button::Style { background: Some(if pk_on { p.acc_soft } else { tint(0.055) }.into()), text_color: if pk_on || hov { p.ink } else { p.muted }, border: Border { color: if pk_on || hov { p.acc } else { tint(0.0) }, width: 1.0, radius: 12.0.into() }, ..Default::default() }
                })
                .on_press(Msg::ToggleAiPagePicker),
        );
        has = true;
    }
    if a.import_meta.is_some() {
        chips = chips.push(
            button(text("Chuẩn hoá sâu AI").size(11.5).font(SEMI).color(p.acc))
                .padding([2, 9])
                .style(chip_style)
                .on_press(Msg::AiNormalizeSlide),
        );
        has = true;
    }
    for sid in &ai.picked_skills {
        let lbl = a.skills.list.iter().find(|s| &s.id == sid).map(|s| truncate_chars(&s.name, 26)).unwrap_or_else(|| sid.clone());
        let id_rm = sid.clone();
        chips = chips.push(button(text(format!("Kỹ năng: {lbl}  ×")).size(11.5)).padding([2, 9]).style(chip_style).on_press(Msg::Skill(crate::ui::skills::SkillMsg::UnpickForChat(id_rm))));
        has = true;
    }
    for (i, f) in ai.files.iter().enumerate() {
        chips = chips.push(button(text(format!("{}  ×", f["name"].as_str().unwrap_or(""))).size(11.5)).padding([2, 9]).style(chip_style).on_press(Msg::AiUnfile(i)));
        has = true;
    }
    if has { c = c.push(chips.wrap()) }
    if a.ai_page_picker {
        if let Some(d) = &a.deck {
            let mut pills = Row::new().spacing(4);
            for i in 0..d.slides.len() {
                let on = a.multi_slides.contains(&i) || (a.multi_slides.is_empty() && i == a.idx);
                pills = pills.push(
                    button(text(format!("{}", i + 1)).size(11.5).font(if on { SEMI } else { UI }).color(if on { p.on_acc } else { p.ink }))
                        .padding([2, 8])
                        .style(move |_, _| {
                            let p = pal();
                            button::Style {
                                background: Some(if on { p.acc } else { tint(0.055) }.into()),
                                text_color: if on { p.on_acc } else { p.ink },
                                border: Border { color: if on { p.acc } else { tint(0.0) }, width: 1.0, radius: 6.0.into() },
                                ..Default::default()
                            }
                        })
                        .on_press(Msg::ToggleMultiSlide(i)),
                );
            }
            let act_row = row![
                button(text("Trang này").size(11).color(p.muted)).padding([1, 6]).style(flat).on_press(Msg::ClearMultiSlides),
                button(text("Cả bộ").size(11).color(p.blue)).padding([1, 6]).style(flat).on_press(Msg::SelectAllMultiSlides),
                button(text("Xoá chọn").size(11).color(p.muted)).padding([1, 6]).style(flat).on_press(Msg::ClearMultiSlides),
                Space::new().width(Length::Fill),
                button(text("Xong").size(11).font(SEMI).color(p.acc)).padding([1, 6]).style(flat).on_press(Msg::ToggleAiPagePicker),
            ].spacing(4).align_y(Alignment::Center);
            c = c.push(container(column![act_row, container(crate::ui::style::scroll(pills.wrap().vertical_spacing(4))).max_height(88.0)].spacing(5)).padding([6, 8]).style(panel(p.surface2, 8.0, Some(p.line))));
        }
    }
    let cur_txt = ai.input.text();
    if let Some(q) = slash_query(&cur_txt) {
        c = c.push(slash_popup(a, q, true));
    }
    let ph = if ai.running { "Gõ tiếp, trợ lý làm xong lượt này sẽ đọc…" } else { "Nhờ AI sửa trang này… (gõ / chọn kỹ năng, /chinh-ta)" };
    c = c.push(text_editor(&ai.input).placeholder(ph).on_action(Msg::AiInput).size(14).height(Length::Shrink).min_height(26).max_height(180).padding([2, 4]).style(editor_plain));
    // thanh dưới: đính kèm · kỹ năng · tài khoản · cài đặt · cuộc mới · gửi/dừng
    let opts: Vec<Opt> = ai.accounts.iter().map(|x| {
        let ok = x["status"]["loggedIn"].as_bool().unwrap_or(false) || x["status"]["pending"].as_bool().unwrap_or(false);
        Opt { id: x["id"].as_str().unwrap_or("").into(), label: format!("{}{}", x["label"].as_str().unwrap_or(""), if ok { "" } else { " · chưa kết nối" }) }
    }).collect();
    let cur = opts.iter().find(|o| o.id == ai.account).cloned();
    let dot = container(Space::new()).width(8).height(8).style(panel(if ai.account_ok() { p.ok } else { p.line2 }, 4.0, None));
    let typed = !ai.input.text().trim().is_empty() || !ai.files.is_empty();
    let stop = ai.running && !typed;
    let go = button(icon(if stop { ic::AISTOP } else { ic::AISEND }, 15.0, p.on_acc)).padding(6)
        .style(|_, s| {
            let p = pal();
            button::Style { background: Some(if matches!(s, button::Status::Hovered) { p.acc2 } else { p.acc }.into()), border: Border { radius: 8.0.into(), ..Default::default() }, ..Default::default() }
        })
        .on_press(Msg::AiSend);
    let skill_lbl = if ai.picked_skills.is_empty() { "Kỹ năng".into() } else { format!("Kỹ năng ({})", ai.picked_skills.len()) };
    let has_skills = !ai.picked_skills.is_empty();
    let skill_btn = button(text(skill_lbl).size(11.5).font(SEMI).color(if has_skills { p.acc } else { p.muted }))
        .padding([3, 8])
        .style(move |_, s| {
            let pp = pal();
            let hov = matches!(s, button::Status::Hovered);
            button::Style {
                background: Some(if has_skills { pp.acc_soft } else { tint(0.055) }.into()),
                text_color: if has_skills { pp.acc } else if hov { pp.ink } else { pp.muted },
                border: Border { color: if has_skills || hov { pp.acc } else { tint(0.0) }, width: 1.0, radius: 12.0.into() },
                ..Default::default()
            }
        })
        .on_press(Msg::Skill(crate::ui::skills::SkillMsg::Open));
    let bar = row![
        ib(ic::AICLIP, "Đính kèm ảnh, PDF, Word, PowerPoint, Excel", Some(Msg::AiFiles)),
        skill_btn,
        button(text("Kho").size(11.5).font(SEMI).color(p.muted).wrapping(iced::widget::text::Wrapping::None))
            .padding([3, 8])
            .style(chip_style)
            .on_press(Msg::Vault(crate::ui::vault::VaultMsg::Open)),
        dot,
        pick_list(opts, cur, |o: Opt| Msg::AiAccount(o.id)).text_size(12).padding([3, 4]).width(Length::Fill).placeholder("Tài khoản AI")
            .menu_style(menu_style)
            .style(|t, s| { let p = pal(); let mut st = pick_list::default(t, s); st.border.width = 0.0; st.background = Color::TRANSPARENT.into(); st.text_color = p.muted; st }),
        ib(ic::AIGEAR, "Tài khoản AI", Some(Msg::Ac(crate::app::Ac::Open))),
        ib(ic::AIFRESH, "Cuộc trò chuyện mới (cuộc cũ vẫn được giữ)", Some(Msg::AiChatNew)),
        tip(go, if stop { "Dừng (Esc)" } else if ai.running { "Gửi tiếp: chờ trợ lý làm xong lượt này rồi gửi (Enter)" } else { "Gửi (Enter)" }),
    ].spacing(4).align_y(Alignment::Center);
    let (route_opt, tok_est) = preview_route(a, &cur_txt, false);
    let badge_lbl = match &route_opt {
        Some(r) => format!("{}{}", r.badge(tok_est.total), if tok_est.exceeds_threshold { " ⚠" } else { "" }),
        None => format!("~{} token{}", ai::router::format_count(tok_est.total), if tok_est.exceeds_threshold { " ⚠" } else { "" }),
    };
    let badge_tip = match &route_opt {
        Some(r) => format!("{} · {} (bấm để chỉnh 2 slot / ngưỡng token)", r.reason, if tok_est.exceeds_threshold { "vượt ngưỡng cảnh báo" } else { "ước tính offline" }),
        None => "Ước tính token offline (bấm để cấu hình tài khoản & định tuyến)".to_string(),
    };
    let over = tok_est.exceeds_threshold;
    let route_badge = tip(
        button(text(badge_lbl).size(11.0).font(SEMI).color(if over { p.danger } else { p.muted }))
            .padding([3, 8])
            .style(move |_, st| {
                let pp = pal();
                let hov = matches!(st, button::Status::Hovered | button::Status::Pressed);
                button::Style {
                    background: Some(if over { pp.danger_bg } else if hov { pp.hov } else { tint(0.055) }.into()),
                    text_color: if over { pp.danger } else { pp.muted },
                    border: Border { color: if over { pp.danger_line } else { tint(0.0) }, width: 1.0, radius: 999.0.into() },
                    ..Default::default()
                }
            })
            .on_press(Msg::Ac(crate::app::Ac::Open)),
        badge_tip,
    );
    let route_row = row![
        route_badge,
        Space::new().width(Length::Fill),
        text(if a.prefs.ai_auto_route() { "Tự định tuyến" } else { "Chọn tay" }).size(10.5).color(p.muted2),
    ].align_y(Alignment::Center);
    c = c.push(route_row);
    c = c.push(bar);
    container(container(c).padding(8).style(panel(p.surface, 10.0, Some(p.line2)))).padding(iced::Padding { top: 0.0, right: 10.0, bottom: 10.0, left: 10.0 }).into()
}

/// Thanh gợi ý gọn (không làm phiền) khi lượt AI vừa tạo/sửa xuất hiện khối HTML đẹp hoặc SVG mới.
fn vault_ai_banner(a: &App) -> Option<Element<'_, Msg>> {
    let n = a.vault.ai_banner_count();
    if n == 0 || a.vault.ai_banner_dismissed {
        return None;
    }
    let p = pal();
    Some(
        container(
            row![
                text(format!("Phát hiện {n} khối HTML / SVG đẹp từ AI")).size(11.5).font(SEMI).color(p.ink).width(Length::Fill),
                button(text("Chọn lưu Kho").size(11.0).font(SEMI).color(p.acc).wrapping(iced::widget::text::Wrapping::None))
                    .padding([3, 8])
                    .style(outline)
                    .on_press(Msg::Vault(crate::ui::vault::VaultMsg::OpenSuggest(crate::ui::vault::SuggestSource::AiTurn))),
                button(text("×").size(12.5).color(p.muted2))
                    .padding([1, 5])
                    .style(flat)
                    .on_press(Msg::Vault(crate::ui::vault::VaultMsg::DismissAiBanner)),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([6, 10])
        .width(Length::Fill)
        .style(panel(p.acc_soft, 8.0, Some(p.acc)))
        .into(),
    )
}

/// Tính nhanh quyết định định tuyến & ước tính token offline (không gọi mạng, không đọc toàn bộ file).
pub fn preview_route(a: &App, prompt: &str, fresh: bool) -> (Option<ai::router::RouteDecision>, ai::router::TokenEstimate) {
    let candidates: Vec<ai::router::CandidateAccount> = a
        .ai
        .accounts
        .iter()
        .map(|x| {
            let id = x["id"].as_str().unwrap_or("").to_string();
            let provider = x["provider"].as_str().unwrap_or("").to_string();
            let label = x["label"].as_str().unwrap_or(&id).to_string();
            let model = x["model"].as_str().filter(|m| !m.is_empty()).map(str::to_string);
            let has_custom_base = x["baseUrl"].as_str().is_some_and(|s| !s.trim().is_empty());
            let logged_in = x["status"]["loggedIn"].as_bool().unwrap_or(false);
            let available_models = a.ai.conn.models.get(&id).map(|v| v.iter().map(|(mid, _)| mid.clone()).collect()).unwrap_or_default();
            ai::router::CandidateAccount { id, provider, label, model, has_custom_base, logged_in, available_models }
        })
        .collect();
    let prefs = ai::router::RouterPrefs {
        slot_strong: a.prefs.ai_slot_strong(),
        slot_fast: a.prefs.ai_slot_fast(),
        auto_route: a.prefs.ai_auto_route(),
        low_spec_mode: a.prefs.low_spec_mode(),
        confirm_threshold: a.prefs.ai_confirm_threshold(),
    };
    let page_count = if fresh || !a.ai.auto || a.page != crate::app::Page::Edit {
        0
    } else if !a.multi_slides.is_empty() {
        a.multi_slides.len()
    } else {
        usize::from(a.deck.is_some())
    };
    let mut attached_images = 0usize;
    let mut attached_doc_chars = 0usize;
    for f in &a.ai.files {
        let kind = f["kind"].as_str().unwrap_or("");
        if kind == "image" {
            attached_images += 1;
        } else {
            attached_doc_chars += 4_000;
        }
    }
    let skills_bytes: usize = a
        .ai
        .picked_skills
        .iter()
        .filter_map(|sid| a.skills.list.iter().find(|s| &s.id == sid).map(|s| s.bytes))
        .sum();
    let mut slide_chars = 0usize;
    if !fresh && a.ai.auto && a.page == crate::app::Page::Edit {
        if let Some(d) = &a.deck {
            let indices: Vec<usize> = if !a.multi_slides.is_empty() {
                a.multi_slides.iter().copied().collect()
            } else {
                vec![a.idx]
            };
            for i in indices.into_iter().take(12) {
                if let Some(s) = d.slides.get(i) {
                    if let Some(abs) = deck::resolve(&d.root, &s.file) {
                        let len = std::fs::metadata(abs).map(|m| m.len() as usize).unwrap_or(0);
                        slide_chars = (slide_chars + len).min(60_000);
                    }
                }
            }
        }
    }
    let history_chars: usize = a
        .ai
        .msgs
        .iter()
        .rev()
        .take(8)
        .map(|m| m["text"].as_str().map(str::len).unwrap_or(0) + m["parts"].as_array().map(|ps| ps.iter().map(|p| p["text"].as_str().map(str::len).unwrap_or(0)).sum::<usize>()).unwrap_or(0))
        .sum::<usize>()
        .min(24_000);
    let tier = ai::router::classify_task(prompt, &a.ai.picked_skills, page_count, a.ai.files.len());
    let route = ai::router::resolve_route(tier, &candidates, &prefs, (!a.ai.account.is_empty()).then_some(a.ai.account.as_str()));
    let est = ai::router::estimate_turn_tokens(prompt, skills_bytes, attached_images, attached_doc_chars, slide_chars, history_chars, prefs.confirm_threshold);
    (route, est)
}

/// Modal xác nhận khi lượt gửi vượt ngưỡng `aiConfirmThreshold` (mặc định 8.000 token).
pub fn confirm_layer(a: &App) -> Option<Element<'_, Msg>> {
    let pend = a.ai.pending_send.as_ref()?;
    let p = pal();
    let e = &pend.estimate;
    let stat_row = |k: &'static str, v: String, strong: bool| {
        row![
            text(k).size(13.0).color(if strong { p.ink } else { p.muted }),
            Space::new().width(Length::Fill),
            text(v).size(if strong { 14.0 } else { 13.0 }).font(if strong { BOLD } else { SEMI }).color(if strong { p.danger } else { p.ink }),
        ]
        .align_y(Alignment::Center)
    };
    let card = container(
        column![
            row![
                text("Xác nhận lượt gửi lớn").size(17.5).font(BOLD).color(p.ink).width(Length::Fill),
                button(text("×").size(18).color(p.muted)).padding([2, 8]).style(flat).on_press(Msg::AiCancelSend),
            ]
            .align_y(Alignment::Center),
            container(
                row![
                    text(pend.route_badge.as_str()).size(13.0).font(SEMI).color(p.acc),
                    Space::new().width(Length::Fill),
                    text(pend.route_reason.as_str()).size(12.0).color(p.muted),
                ]
                .align_y(Alignment::Center),
            )
            .padding([8, 12])
            .width(Length::Fill)
            .style(panel(p.acc_soft, 8.0, Some(p.acc))),
            text(format!("Ước tính vượt ngưỡng cảnh báo ({} token). Bạn có muốn gửi tiếp không?", ai::router::format_count(e.threshold))).size(13.0).color(p.muted),
            container(
                column![
                    stat_row("Hệ thống & danh mục kỹ năng", format!("~{}", ai::router::format_count(e.system)), false),
                    stat_row("Yêu cầu đang nhập", format!("~{}", ai::router::format_count(e.prompt)), false),
                    stat_row("Slide & lịch sử đính kèm", format!("~{}", ai::router::format_count(e.context)), false),
                    stat_row("Kỹ năng đã chọn", format!("~{}", ai::router::format_count(e.skills)), false),
                    stat_row("Ảnh đính kèm", format!("~{}", ai::router::format_count(e.images)), false),
                    container(Space::new()).width(Length::Fill).height(1).style(fill(p.hair)),
                    stat_row("Tổng ước tính", format!("~{} token", ai::router::format_count(e.total)), true),
                ]
                .spacing(6),
            )
            .padding(12)
            .width(Length::Fill)
            .style(panel(p.surface2, 10.0, Some(p.hair))),
            row![
                Space::new().width(Length::Fill),
                button(text("Huỷ để rút gọn").size(13.0).wrapping(iced::widget::text::Wrapping::None)).padding([8, 14]).style(outline).on_press(Msg::AiCancelSend),
                button(text(format!("Gửi tiếp (~{} token)", ai::router::format_count(e.total))).size(13.0).font(SEMI).wrapping(iced::widget::text::Wrapping::None)).padding([8, 16]).style(ink_pill).on_press(Msg::AiConfirmSend),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(12)
        .width(440),
    )
    .padding(20)
    .style(pop(p.surface, p.line));

    let bg = iced::widget::mouse_area(
        container(Space::new())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(fill(Color::from_rgba8(0, 0, 0, 0.38))),
    )
    .on_press(Msg::AiCancelSend);

    Some(iced::widget::stack![bg, container(card).center(Length::Fill)].into())
}

pub fn chat(a: &App) -> Element<'_, Msg> {
    let mut c = Column::new().height(Length::Fill);
    if let Some(sc) = spell_card(a) { c = c.push(sc) }
    if let Some(ch) = chats(a) { c = c.push(ch) }
    if let Some(m) = memory(a) { c = c.push(m) }
    c = c.push(container(log(a)).height(Length::Fill));
    if let Some(vb) = vault_ai_banner(a) {
        c = c.push(container(vb).padding(iced::Padding { top: 0.0, right: 10.0, bottom: 6.0, left: 10.0 }));
    }
    c = c.push(input_box(a));
    c.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slash_helpers_work() {
        assert_eq!(slash_query("/"), Some(""));
        assert_eq!(slash_query("/chinh"), Some("chinh"));
        assert_eq!(slash_query("Sửa slide 2 /lam"), Some("lam"));
        assert_eq!(slash_query("/lam\n"), Some("lam"));
        assert_eq!(slash_query("/lam "), None);
        assert_eq!(slash_query("https://example.com"), None);
        assert_eq!(slash_query("slides/01.html"), None);
        assert_eq!(strip_slash_token("/chinh"), "");
        assert_eq!(strip_slash_token("Sửa slide 2 /lam"), "Sửa slide 2 ");
        assert!(matches_spell_slash(""));
        assert!(matches_spell_slash("chinh"));
        assert!(matches_spell_slash("spell"));
        assert!(matches_spell_slash("chính"));
        assert!(!matches_spell_slash("bieu-do"));
    }
}
