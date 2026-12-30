//! Trang chủ / thư viện Slides / Videos (home.html: #start, #lib-videos).

use super::icons as ic;
use super::style::*;
use crate::app::{App, Msg, Page};
use crate::library::{when, DeckItem, VideoItem};
use iced::widget::{button, column, container, image, mouse_area, row, scrollable, stack, text, text_editor, Column, Row, Space};
use iced::{Alignment, Element, Length};

const SPEC: &str = r#"{
  "title": "Tên bài trình bày",
  "size": [1920, 1080],
  "slides": [
    { "file": "slides/01-bia.html", "title": "Trang bìa",
      "notes": "Ghi chú người nói…" },
    "slides/02-noi-dung.html"
  ]
}"#;

pub fn view(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let inner: Element<Msg> = match a.page {
        Page::Videos => videos(a),
        _ => slides(a),
    };
    let maxw = if a.page == Page::Videos { 960.0 } else { 820.0 };
    container(scrollable(container(container(inner).max_width(maxw)).center_x(Length::Fill).padding([56, 24])).height(Length::Fill))
        .width(Length::Fill).height(Length::Fill).style(fill(p.bg)).into()
}

/// Màu và tên của từng nhà cung cấp (ai-home.js PV).
pub fn provider(p: &str) -> (&'static str, iced::Color) {
    match p {
        "claude" => ("Claude", rgb(0xd97757)),
        "codex" => ("ChatGPT", rgb(0x10a37f)),
        "gemini" => ("Gemini", rgb(0x4285f4)),
        "gamma" => ("Gamma", rgb(0x7c3aed)),
        _ => ("AI", rgb(0x888888)),
    }
}

pub fn model_name(m: &str) -> String {
    match m { "opus" => "Opus".into(), "sonnet" => "Sonnet".into(), "haiku" => "Haiku".into(), _ => m.to_string() }
}

/// Phần trong ngoặc của nhãn tài khoản, vd "Claude (máy này)" → "máy này".
pub fn paren(label: &str) -> Option<&str> {
    let a = label.find('(')?;
    let b = label[a..].find(')')? + a;
    Some(&label[a + 1..b])
}

pub fn badge<'a>(p: &str) -> Element<'a, Msg> {
    let (n, c) = provider(p);
    container(text(n.chars().next().unwrap_or('?').to_string()).size(11).font(BOLD).color(iced::Color::WHITE)).center(18).style(panel(c, 5.0, None)).into()
}

fn ai_picker(a: &App) -> Element<'_, Msg> {
    let pl = pal();
    if a.gm.selected {
        let r = row![badge("gamma"), text("Gamma").size(14).font(SEMI).color(if a.gm.has_key { pl.ink } else { pl.muted }), text("gamma.app").size(12).color(pl.muted2), icon(ic::CHEV, 14.0, pl.ico)].spacing(6).align_y(Alignment::Center);
        return button(r).padding([6, 10]).style(flat).on_press(Msg::Menu(Some(crate::app::Menu::Ai))).into();
    }
    let cur = a.ai.accounts.iter().find(|x| x["id"].as_str() == Some(a.ai.account.as_str()));
    let (p, sub, on) = match cur {
        Some(x) => {
            let p = x["provider"].as_str().unwrap_or("");
            let sub = x["model"].as_str().filter(|m| !m.is_empty()).map(model_name)
                .or_else(|| paren(x["label"].as_str().unwrap_or("")).map(str::to_string)).unwrap_or_default();
            (p.to_string(), sub, x["status"]["loggedIn"].as_bool().unwrap_or(false))
        }
        None => ("claude".to_string(), String::new(), false),
    };
    let name = provider(&p).0;
    let mut r = row![badge(&p), text(name).size(14).font(SEMI).color(if on { pl.ink } else { pl.muted })].spacing(6).align_y(Alignment::Center);
    if !sub.is_empty() { r = r.push(text(sub).size(12).color(pl.muted2)) }
    r = r.push(icon(ic::CHEV, 14.0, pl.ico));
    button(r).padding([6, 10]).style(flat).on_press(Msg::Menu(Some(crate::app::Menu::Ai))).into()
}

/// Hình chữ nhật thu nhỏ đúng tỉ lệ khổ (cạnh dài `max` px).
fn format_shape(f: &deck::format::Format, max: f32, on: bool) -> Element<'static, Msg> {
    let p = pal();
    let (w, h) = (f.w as f32, f.h as f32);
    let (sw, sh) = if w >= h { (max, (max * h / w).max(8.0)) } else { ((max * w / h).max(8.0), max) };
    let c = if on { p.blue } else { p.muted2 };
    container(Space::new().width(sw).height(sh)).style(panel(if on { p.blue_soft } else { p.surface2 }, 3.0, Some(c))).into()
}

/// Nút chọn khổ nhỏ trên thanh khung chat: hình thu nhỏ, tên khổ, mũi tên.
fn format_chip(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let f = a.format;
    let r = row![container(format_shape(f, 16.0, false)).center(18), text(f.name).size(14).font(SEMI).color(p.ink), icon(ic::CHEV, 14.0, p.ico)].spacing(6).align_y(Alignment::Center);
    button(r).padding([6, 10]).style(flat).on_press(Msg::FormatMenu(!a.format_open)).into()
}

/// Bảng chọn khổ gọn, mở ngay trong khung chat: mỗi nhóm một hàng nút viên.
fn format_panel(a: &App) -> Element<'_, Msg> {
    use deck::format::{Group, FORMATS};
    let p = pal();
    let mut out = column![].spacing(6);
    for g in Group::ALL {
        let mut pills = row![].spacing(6);
        for f in FORMATS.iter().filter(|f| f.group == g) {
            let on = a.format.id == f.id;
            let r = row![container(format_shape(f, 14.0, on)).center(16), text(f.name).size(13).font(if on { SEMI } else { MEDIUM }).color(p.ink)].spacing(6).align_y(Alignment::Center);
            pills = pills.push(button(r).padding([4, 10]).style(format_tile(on)).on_press(Msg::Format(f.id)));
        }
        out = out.push(row![
            container(text(g.name()).size(12).font(SEMI).color(p.muted2)).width(92).padding([5, 0]),
            pills.wrap().vertical_spacing(6),
        ].spacing(6));
    }
    container(out).padding([8, 8]).into()
}

fn ai_box(a: &App) -> Element<'_, Msg> {
    use deck::format::Group;
    let p = pal();
    let ph = match (a.gm.selected, a.clone_mode) {
        (false, Some(m)) => m.placeholder(),
        (false, None) => match a.format.group {
            Group::Present => "Vd: Làm 10 slide giới thiệu ứng dụng ghi chú cuộc họp cho ban giám đốc, tông xanh đậm, giọng trang trọng",
            Group::Print => "Vd: Poster ngày hội đọc sách 21/4 ở thư viện trường, tông cam ấm, có lịch hoạt động và mã QR đăng ký",
            Group::Social => "Vd: Bài đăng giới thiệu món trà sữa mới của quán, giảm 20% tuần này, phong cách trẻ trung",
            Group::Banner => "Vd: Ảnh bìa fanpage cho tiệm hoa, tông hồng pastel, khẩu hiệu “Gửi yêu thương mỗi ngày”",
            Group::Outdoor => "Vd: Băng rôn chào mừng Đại hội Đoàn xã nhiệm kỳ 2027–2032, nền đỏ chữ vàng, treo ở cổng UBND",
            Group::Web => "Vd: Trang giới thiệu quán cà phê sân vườn ở Đà Lạt: menu nổi bật, giờ mở cửa, bản đồ, nút gọi đặt bàn",
        },
        _ => "Vd: Làm 10 slide giới thiệu ứng dụng ghi chú cuộc họp cho ban giám đốc, tông xanh đậm, giọng trang trọng",
    };
    let editor = text_editor(&a.ai_text)
        .placeholder(ph)
        .on_action(Msg::AiEdit).size(15.5).padding([12, 14]).height(92).style(editor_plain);
    let mut files = Row::new().spacing(6);
    for sid in &a.ai.picked_skills {
        let lbl = a.skills.list.iter().find(|s| &s.id == sid).map(|s| s.name.clone()).unwrap_or_else(|| sid.clone());
        let id_rm = sid.clone();
        files = files.push(
            button(text(format!("Kỹ năng: {lbl}  ×")).size(12).color(p.acc))
                .padding([3, 8])
                .style(|_, _| {
                    let pp = pal();
                    button::Style { background: Some(pp.acc_soft.into()), text_color: pp.acc, border: iced::Border { color: pp.acc, width: 1.0, radius: 999.0.into() }, ..Default::default() }
                })
                .on_press(Msg::Skill(crate::ui::skills::SkillMsg::UnpickForChat(id_rm))),
        );
    }
    for (i, f) in a.ai_files.iter().enumerate() {
        let name = f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        files = files.push(container(row![text(name).size(12).color(p.ink), button(text("×").size(12).color(p.muted)).padding([0, 4]).style(flat).on_press(Msg::AiUnattach(i))].spacing(4).align_y(Alignment::Center))
            .padding([3, 8]).style(panel(p.hov, 999.0, Some(p.line))));
    }
    let picker = ai_picker(a);
    let busy = a.gm.selected && a.gm.busy;
    let go_label = if busy { "Gamma đang tạo…".to_string() } else if a.gm.selected || a.format.is_slides() { "Tạo slide".into() } else { format!("Tạo {}", a.format.name.to_lowercase()) };
    let go = button(text(go_label).size(14).font(SEMI)).padding([8, 18]).style(ink_pill);
    let go = if busy { go } else { go.on_press(Msg::AiGo) };
    let mut bar = row![].spacing(6).align_y(Alignment::Center);
    if !a.gm.selected {
        bar = bar.push(button(row![icon(ic::AICLIP, 16.0, p.ico), text("Đính kèm").size(14).color(p.ico)].spacing(7).align_y(Alignment::Center)).padding([8, 12]).style(flat_muted).on_press(Msg::AiAttach));
        let skill_lbl = if a.ai.picked_skills.is_empty() { "Kỹ năng".into() } else { format!("Kỹ năng ({})", a.ai.picked_skills.len()) };
        let has_skills = !a.ai.picked_skills.is_empty();
        bar = bar.push(button(text(skill_lbl).size(13.5).font(if has_skills { SEMI } else { MEDIUM }).color(if has_skills { p.acc } else { p.ico })).padding([6, 10]).style(flat_muted).on_press(Msg::Skill(crate::ui::skills::SkillMsg::Open)));
    }
    let mut bar = bar.push(picker);
    if !a.gm.selected { bar = bar.push(format_chip(a)) }
    let bar = bar.push(Space::new().width(Length::Fill)).push(go);
    let mut col = column![editor];
    if !a.gm.selected {
        if let Some(q) = crate::ui::ai::slash_query(&a.ai_text.text()) {
            col = col.push(crate::ui::ai::slash_popup(a, q, false));
        }
    }
    if (!a.ai_files.is_empty() || !a.ai.picked_skills.is_empty()) && !a.gm.selected { col = col.push(container(files.wrap().vertical_spacing(6)).padding([0, 8])); }
    let mut col = col.push(bar);
    if a.format_open && !a.gm.selected {
        col = col.push(container(Space::new()).height(1).width(Length::Fill).style(fill(p.line))).push(format_panel(a));
    }
    let boxed: Element<Msg> = container(col.spacing(6)).padding(8).style(card()).into();
    let mut out = column![].spacing(14);
    if a.gm.selected { out = out.push(boxed) } else {
        // hàng chọn kiểu tạo: bấm lần nữa để bỏ chọn
        let mut chips = row![].spacing(8).align_y(Alignment::Center);
        for m in crate::clonemode::ALL {
            let on = a.clone_mode == Some(m);
            let label = text(m.label()).size(13.5).font(if on { SEMI } else { MEDIUM });
            chips = chips.push(button(label).padding([6, 14]).style(if on { ink_pill } else { chip }).on_press(Msg::CloneMode(Some(m))));
        }
        out = out.push(column![boxed, chips].spacing(10));
    }
    if let Some(e) = &a.ai.home_err {
        out = out.push(container(text(e.clone()).size(13.5).color(p.danger)).padding([9, 12]).width(Length::Fill).style(panel(p.danger_bg, 9.0, Some(p.danger_line))));
    }
    if let (true, Some(j)) = (a.gm.selected, &a.gm.job) { out = out.push(gamma_job(j)) }
    out.into()
}

/// Kết quả một lần tạo bằng Gamma (.gmOut).
fn gamma_job(j: &gamma::JobView) -> Element<'_, Msg> {
    use crate::app::Gm;
    let p = pal();
    let (bg, line) = match j.status.as_str() { "done" => (p.ok_bg, p.ok_line), "failed" => (p.danger_bg, p.danger_line), _ => (p.surface2, p.line) };
    let head = row![text(j.title.clone()).size(15).font(BOLD).color(p.ink), text(crate::app::gammactl_status(j)).size(13).color(p.muted)].spacing(12).align_y(Alignment::End);
    let mut acts = Row::new().spacing(8).align_y(Alignment::Center);
    if j.status == "failed" { acts = acts.push(text(j.error.clone()).size(13.5).color(p.danger)) }
    if !j.gamma_url.is_empty() { acts = acts.push(button(text("Mở trên Gamma").size(13.5).font(SEMI)).padding([6, 12]).style(ink_pill).on_press(Msg::Gm(Gm::Open(j.gamma_url.clone())))) }
    if !j.file.is_empty() {
        let kind = if j.file.ends_with(".pdf") { "PDF" } else { "PowerPoint" };
        acts = acts.push(button(text(format!("Mở {kind}")).size(13.5)).padding([6, 12]).style(small).on_press(Msg::Gm(Gm::OpenFile(j.file.clone()))));
        acts = acts.push(button(text("Hiện trong thư mục").size(13.5)).padding([6, 12]).style(small).on_press(Msg::Gm(Gm::Show(j.file.clone()))));
    }
    if j.status == "pending" { acts = acts.push(button(text("Huỷ theo dõi").size(13.5)).padding([6, 12]).style(small).on_press(Msg::Gm(Gm::Cancel(j.id.clone())))) }
    container(column![head, acts.wrap()].spacing(10)).padding([14, 16]).width(Length::Fill).style(panel(bg, 14.0, Some(line))).into()
}

fn deck_row<'a>(a: &'a App, d: &'a DeckItem) -> Element<'a, Msg> {
    let p = pal();
    let badge: Element<Msg> = match d.format.and_then(deck::format::find) {
        Some(f) if !d.zip => container(format_shape(f, 26.0, true)).center_x(38).center_y(28).into(),
        _ => container(text(if d.zip { "ZIP" } else { "HTML" }).size(11).font(BOLD).color(p.blue)).center_x(38).center_y(28).style(panel(p.blue_soft, 4.0, None)).into(),
    };
    let sub = if d.missing { "Không còn trên máy".to_string() } else if d.at > 0 { format!("Sửa lần cuối {}", when(d.at)) } else { String::new() };
    let asking = a.confirm_remove.as_ref() == Some(&d.path);
    let right: Element<Msg> = if asking {
        row![
            text(if d.own { "Chuyển vào thùng rác?" } else { "Bỏ khỏi danh sách?" }).size(13).color(p.danger),
            button(text("Có").size(13)).padding([3, 10]).style(small).on_press(Msg::Remove(d.path.clone())),
            button(text("Không").size(13)).padding([3, 10]).style(small).on_press(Msg::AskRemove(None)),
        ].spacing(6).align_y(Alignment::Center).into()
    } else {
        row![
            text(match d.format.and_then(deck::format::find) {
                Some(f) => format!("{} · {} trang", f.name, d.count),
                None => format!("{} slide", d.count),
            }).size(13).color(p.muted2),
            // .recent .x: chỉ hiện khi rê chuột lên dòng
            if a.hover_deck.as_ref() == Some(&d.path) {
                Element::from(button(text("×").size(16).color(p.muted2)).padding([2, 9]).style(flat).on_press(Msg::AskRemove(Some(d.path.clone()))))
            } else { Space::new().width(30).into() },
        ].spacing(8).align_y(Alignment::Center).into()
    };
    let body = row![
        badge,
        column![text(d.title.clone()).size(14).font(SEMI).color(if d.missing { p.muted2 } else { p.ink }), text(sub).size(12).color(p.muted2)].spacing(2),
        Space::new().width(Length::Fill),
        right,
    ].spacing(14).align_y(Alignment::Center);
    let b = button(body).width(Length::Fill).padding([12, 16]).style(row_item);
    let b: Element<Msg> = if d.missing { b.into() } else { b.on_press(Msg::Open(d.path.clone())).into() };
    mouse_area(b).on_enter(Msg::HoverDeck(Some(d.path.clone()))).on_exit(Msg::HoverDeck(None)).into()
}

fn slides(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let mut col = Column::new().spacing(0);
    if let Some(e) = &a.error {
        col = col.push(container(text(e.clone()).size(14).color(p.danger)).padding(12).width(Length::Fill).style(panel(p.danger_bg, 10.0, Some(p.danger_line)))).push(Space::new().height(16));
    }
    let head = if a.gm.selected || a.format.is_slides() { "Bạn muốn trình bày về điều gì?".to_string() } else { format!("{} về điều gì?", a.format.name) };
    col = col.push(container(text(head).size(28).font(SEMI).color(p.ink)).center_x(Length::Fill)).push(Space::new().height(20));
    col = col.push(ai_box(a));
    col = col.push(container(row![
        icon(ic::BOPEN, 18.0, p.ico),
        text("Kéo thả thư mục slide, .zip hoặc PowerPoint (.pptx, .ppt) vào đây").size(14).color(p.ico),
        text("hoặc").size(14).color(p.ico),
        button(text("chọn từ máy…").size(14).font(MEDIUM).color(p.blue)).padding(0).style(|_, _| button::Style::default()).on_press(Msg::PickFolder),
        text("·").size(14).color(p.ico),
        button(text("xem 20 slide mẫu").size(14).font(MEDIUM).color(p.blue)).padding(0).style(|_, _| button::Style::default()).on_press(Msg::Mau(crate::mauctl::Mau::NewDeck)),
        text("·").size(14).color(p.ico),
        button(text(format!("tạo {} trống", a.format.name.to_lowercase())).size(14).font(MEDIUM).color(p.blue)).padding(0).style(|_, _| button::Style::default()).on_press(Msg::NewBlank(a.format.id)),
    ].spacing(6).align_y(Alignment::Center)).center_x(Length::Fill).padding([24, 16]));
    if a.format.is_slides() {
        let mut tpl_row = Row::new().spacing(10);
        for t in deck::templates::TEMPLATES {
            let acc = rgb(u32::from_str_radix(t.accent_hex.trim_start_matches('#'), 16).unwrap_or(0x2563eb));
            tpl_row = tpl_row.push(
                button(
                    column![
                        row![
                            container(Space::new()).width(18).height(4).style(panel(acc, 2.0, None)),
                            Space::new().width(Length::Fill),
                            text(format!("{} slide", t.slide_count)).size(11).color(p.muted2),
                        ].align_y(Alignment::Center),
                        text(t.name).size(13).font(SEMI).color(p.ink),
                        text(t.subtitle).size(11.5).color(p.muted),
                    ].spacing(4)
                )
                .width(Length::Fill)
                .padding([10, 12])
                .style(outline)
                .on_press(Msg::CreateFromTemplate(t.id)),
            );
        }
        let p = pal();
        let mut bk_row = Row::new().spacing(6).align_y(Alignment::Center);
        bk_row = bk_row.push(text("Áp màu:").size(12).color(p.muted));
        let is_def = a.selected_brand_kit.is_none();
        bk_row = bk_row.push(button(text("Mặc định").size(12).color(if is_def { iced::Color::WHITE } else { p.ink })).padding([3, 10]).style(move |_, _| button::Style {
            background: Some(if is_def { p.acc } else { p.surface2 }.into()),
            border: iced::Border { color: if is_def { p.acc } else { p.line2 }, width: 1.0, radius: 999.0.into() },
            ..Default::default()
        }).on_press(Msg::PickTemplateBrand(None)));
        for bk in a.vault.installed_kits.iter().take(6) {
            let sel = a.selected_brand_kit.as_deref() == Some(bk.manifest.id.as_str());
            let bid = bk.manifest.id.clone();
            bk_row = bk_row.push(button(text(bk.manifest.name.clone()).size(12).color(if sel { iced::Color::WHITE } else { p.ink })).padding([3, 10]).style(move |_, _| button::Style {
                background: Some(if sel { p.acc } else { p.surface2 }.into()),
                border: iced::Border { color: if sel { p.acc } else { p.line2 }, width: 1.0, radius: 999.0.into() },
                ..Default::default()
            }).on_press(Msg::PickTemplateBrand(Some(bid))));
        }
        col = col.push(
            column![
                row![
                    text("Tạo nhanh từ mẫu chuẩn (0 token)").size(13.5).font(SEMI).color(p.ink),
                    Space::new().width(Length::Fill),
                    bk_row,
                ].spacing(10).align_y(Alignment::Center),
                tpl_row,
            ].spacing(8)
        ).push(Space::new().height(16));
    }
    col = col.push(Space::new().height(16)).push(text("Bộ slide của tôi").size(14).font(SEMI).color(p.ink)).push(Space::new().height(10));
    if a.library.is_empty() {
        col = col.push(container(text("Chưa có bộ slide nào. Mở một gói slide hoặc nhờ AI tạo.").size(14).color(p.muted2)).padding(16).width(Length::Fill).style(panel(p.surface, 14.0, Some(p.line))));
    } else {
        let mut list = Column::new();
        for (i, d) in a.library.iter().enumerate() {
            if i > 0 { list = list.push(container(Space::new()).height(1).width(Length::Fill).style(fill(p.line))); }
            list = list.push(deck_row(a, d));
        }
        col = col.push(container(list).padding(1).clip(true).style(panel(p.surface, 14.0, Some(p.line))));
    }
    col = col.push(Space::new().height(18));
    col = col.push(button(row![text(if a.spec_open { "▾" } else { "▸" }).size(12).color(p.ico), text("Chuẩn gói slide").size(14).color(p.ico)].spacing(6)).padding(0).style(|_, _| button::Style::default()).on_press(Msg::SpecToggle));
    if a.spec_open {
        col = col.push(column![
            text("Một thư mục (hoặc file .zip) có deck.json ở gốc. Mỗi slide là một file HTML, mặc định 1920×1080 (khổ khác: \"size\": [rộng, cao]):").size(14).color(p.muted),
            container(text(SPEC).size(13).font(iced::Font::MONOSPACE).color(p.ink)).padding(12).width(Length::Fill).style(panel(p.surface2, 10.0, Some(p.line))),
            text("Có thể viết ghi chú ngay trong slide bằng <aside class=\"notes\">…</aside>. Phần này không hiện trên màn chiếu. Gói kiểu assets/config.js (window.SLIDES) cũng mở được.").size(14).color(p.muted),
            text("Để hiệu ứng chạy đúng lúc slide xuất hiện, slide có thể gửi parent.postMessage({deck:'ready'},'*') khi đã tải xong và lắng nghe {deck:'play'} để bắt đầu hiệu ứng.").size(14).color(p.muted),
        ].spacing(10).padding([10, 0]));
    }
    col.into()
}

fn duration(s: f64) -> String { let s = s.round() as u64; format!("{}:{:02}", s / 60, s % 60) }
fn mb(b: u64) -> String { format!("{:.1} MB", b as f64 / 1_048_576.0) }
fn date(ms: u64) -> String { let w = when(ms); let d = w.split(' ').nth(1).unwrap_or(""); let p: Vec<&str> = d.split('/').collect(); if p.len() == 3 { format!("{}/{}/20{}", p[0], p[1], p[2]) } else { d.to_string() } }

fn video_card<'a>(a: &'a App, v: &'a VideoItem, cw: f32) -> Element<'a, Msg> {
    let p = pal();
    let ph = cw * 9.0 / 16.0;
    let poster: Element<Msg> = if v.has_poster {
        image(image::Handle::from_path(v.dir.join("poster.jpg"))).width(Length::Fill).height(ph).content_fit(iced::ContentFit::Cover).into()
    } else { container(Space::new()).width(Length::Fill).height(ph).style(fill(rgb(0x1f2937))).into() };
    let mut over = stack![poster];
    if v.status == "done" {
        over = over.push(container(container(text("▶").size(16).color(iced::Color::WHITE)).center(52).style(panel(rgba(0x000000, 0.45), 26.0, None))).center(Length::Fill));
        over = over.push(container(container(text(duration(v.duration)).size(12).font(SEMI).color(iced::Color::WHITE)).padding([2, 6]).style(panel(rgba(0x000000, 0.75), 4.0, None))).width(Length::Fill).height(172).align_x(Alignment::End).align_y(Alignment::End).padding(8));
    }
    let poster = mouse_area(container(over).height(172).clip(true)).on_press(if v.status == "done" { Msg::VideoOpen(v.dir.join("video.mp4")) } else { Msg::Ignore });
    let meta = format!("{} · {} slide · {} · từ “{}”", date(v.created_at), v.count, mb(v.bytes), v.deck_title);
    let status: Element<Msg> = match v.status.as_str() {
        "done" => row![
            button(text("Tải về").size(13)).padding([5, 12]).style(small).on_press(Msg::VideoSave(v.dir.clone(), v.title.clone())),
            button(text("Chỉnh sửa").size(13)).padding([5, 12]).style(small).on_press(Msg::Video(crate::videoctl::VideoMsg::OpenEdit(v.id.clone()))),
            Space::new().width(Length::Fill),
            if a.confirm_video.as_ref() == Some(&v.dir) {
                button(text("Bấm lần nữa để xoá").size(13).color(p.danger)).padding([5, 12]).style(small).on_press(Msg::VideoRemove(v.dir.clone()))
            } else {
                button(text("Xoá").size(13)).padding([5, 12]).style(small).on_press(Msg::VideoRemove(v.dir.clone()))
            },
        ].spacing(6).into(),
        "error" => column![
            text(if v.error.is_empty() { "Lỗi khi làm video".to_string() } else { v.error.clone() }).size(12).color(p.danger),
            row![
                button(text("Làm lại").size(12.5)).padding([4, 10]).style(small).on_press(Msg::Video(crate::videoctl::VideoMsg::Retry(v.id.clone()))),
                button(text("Chỉnh sửa").size(12.5)).padding([4, 10]).style(small).on_press(Msg::Video(crate::videoctl::VideoMsg::OpenEdit(v.id.clone()))),
                Space::new().width(Length::Fill),
                button(text("Xoá").size(12.5)).padding([4, 10]).style(small).on_press(Msg::VideoRemove(v.dir.clone())),
            ].spacing(6),
        ].spacing(5).into(),
        s => row![
            text(format!("{} · {:.0}%", if s == "wait" { "Đang chờ" } else if s == "draft" { "Bản nháp" } else { "Đang làm" }, v.progress * 100.0)).size(12).color(p.muted2).width(Length::Fill),
            button(text("Dừng").size(12)).padding([4, 10]).style(small).on_press(Msg::Video(crate::videoctl::VideoMsg::Cancel(v.id.clone()))),
        ].spacing(6).align_y(Alignment::Center).into(),
    };
    container(column![
        poster,
        column![text(v.title.clone()).size(14).font(SEMI).color(p.ink), text(meta).size(12).color(p.muted2).wrapping(iced::widget::text::Wrapping::None), Space::new().height(6), status].spacing(4).padding([12, 12]),
    ]).width(cw).clip(true).style(panel(p.surface, 12.0, Some(p.line))).into()
}

fn videos(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let mut col = column![text("Video của tôi").size(30).font(BOLD).color(p.ink), Space::new().height(12)];
    if a.videos.is_empty() {
        col = col.push(container(text("Chưa có video nào. Mở một bộ slide rồi bấm “Tạo video”.").size(14).color(p.muted2)).padding(24).width(Length::Fill).style(panel(p.surface, 14.0, Some(p.line))));
    } else {
        // .vGrid: repeat(auto-fill, minmax(270px, 1fr)), khe 18, khung tối đa 960
        let avail = (a.size.width - a.rail_w - 48.0).min(960.0);
        let cols = (((avail + 18.0) / (270.0 + 18.0)).floor() as usize).max(1);
        let mut grid = Column::new().spacing(18);
        for ch in a.videos.chunks(cols) {
            let mut r = Row::new().spacing(18);
            let cw = ((avail - 18.0 * (cols as f32 - 1.0)) / cols as f32).floor();
            for v in ch { r = r.push(video_card(a, v, cw)); }
            grid = grid.push(r);
        }
        col = col.push(grid);
    }
    col.into()
}
