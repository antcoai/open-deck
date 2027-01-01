//! Trang "Đám mây" (workspace của nhóm trên máy chủ) và hộp "Đám mây" của bộ slide đang mở.

use super::share::{b, card as sbox, danger, label, note, size};
use super::style::*;
use crate::app::{App, Msg};
use crate::cloudctl::{ago, Cl};
use iced::widget::{button, checkbox, column, container, mouse_area, pick_list, row, text, text_input, Column, Space};
use iced::{Alignment, Color, Element, Length};

const PALETTE: [u32; 8] = [0x4f46e5, 0x0891b2, 0x059669, 0xd97706, 0xdb2777, 0x7c3aed, 0x2563eb, 0xdc2626];

fn hue(s: &str) -> Color { rgb(PALETTE[s.bytes().fold(0u32, |h, c| h.wrapping_mul(31).wrapping_add(c as u32)) as usize % PALETTE.len()]) }

pub(crate) fn avatar<'a>(name: &str, key: &str, d: f32) -> Element<'a, Msg> {
    let ch = name.split_whitespace().last().and_then(|w| w.chars().next()).unwrap_or('?').to_uppercase().to_string();
    container(text(ch).size(d * 0.42).font(BOLD).color(Color::WHITE)).center(d).style(panel(hue(key), d / 2.0, None)).into()
}

fn role_badge<'a>(r: &str) -> Element<'a, Msg> {
    let p = pal();
    let (t, fg, bg) = match r { "owner" => ("Chủ", p.acc, p.acc_soft), "edit" => ("Sửa", p.ok, p.ok_bg), _ => ("Xem", p.muted, p.surface2) };
    container(text(t).size(11.5).font(SEMI).color(fg)).padding([1, 8]).style(panel(bg, 99.0, None)).into()
}

#[derive(Debug, Clone, PartialEq)]
struct FolderPick { id: Option<String>, name: String }
impl std::fmt::Display for FolderPick { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.name) } }

fn folder_opts(a: &App, with_all: bool, editable_only: bool) -> Vec<FolderPick> {
    let mut v = vec![];
    if with_all { v.push(FolderPick { id: None, name: "Tất cả bộ slide".into() }) }
    v.push(FolderPick { id: Some(String::new()), name: "Ngoài thư mục".into() });
    for f in a.cloud.folders.iter().filter(|f| !editable_only || f.role != "view") { v.push(FolderPick { id: Some(f.id.clone()), name: format!("📁 {}", f.name) }) }
    v
}

fn host(server: &str) -> String {
    let s = server.trim().trim_end_matches('/');
    s.strip_prefix("https://").or_else(|| s.strip_prefix("http://")).unwrap_or(s).to_string()
}

fn link<'a>(t: &'a str, m: Msg) -> Element<'a, Msg> {
    button(text(t).size(13.5).font(SEMI).color(pal().blue)).padding([2, 2]).style(|_, _| button::Style::default()).on_press(m).into()
}

/// Kiểu ô nhập của popup đăng nhập: khi gõ chuyển viền xanh; `bad` = viền đỏ khi lỗi.
fn field_style(bad: bool) -> impl Fn(&iced::Theme, text_input::Status) -> text_input::Style {
    move |_, s| {
        let p = pal();
        let focus = matches!(s, text_input::Status::Focused { .. });
        let hover = matches!(s, text_input::Status::Hovered);
        let (bg, line, w) = if focus { (p.surface, if bad { p.danger } else { p.blue }, 1.5) }
            else if bad { (p.danger_bg, p.danger_line, 1.0) }
            else { (p.surface2, if hover { p.line2 } else { p.line }, 1.0) };
        text_input::Style {
            background: iced::Background::Color(bg), border: iced::Border { color: line, width: w, radius: 10.0.into() },
            icon: p.muted2, placeholder: p.muted2, value: p.ink, selection: p.sel,
        }
    }
}

/// Ô nhập của popup đăng nhập, cao 46px.
fn field<'a>(ph: &'a str, v: &'a str, f: fn(String) -> Cl, bad: bool) -> iced::widget::TextInput<'a, Msg> {
    text_input(ph, v).on_input(move |s| Msg::Cloud(f(s))).on_submit(Msg::Cloud(Cl::Login)).padding([13, 14]).size(14.5).width(Length::Fill).style(field_style(bad))
}

/// Nút chính rộng hết thẻ.
fn wide<'a>(t: &'a str, m: Option<Msg>) -> Element<'a, Msg> {
    let p = pal();
    let w = button(container(text(t).size(14.5).font(SEMI).color(p.on_acc)).center_x(Length::Fill)).padding([12, 16]).width(Length::Fill).style(|_, s| {
        let p = pal();
        let dis = matches!(s, button::Status::Disabled);
        let bg = match s { button::Status::Hovered => p.acc2, button::Status::Disabled => p.line2, _ => p.acc };
        button::Style { background: Some(bg.into()), text_color: if dis { p.muted2 } else { p.on_acc }, border: iced::Border { radius: 11.0.into(), ..Default::default() }, ..Default::default() }
    });
    match m { Some(m) => w.on_press(m).into(), None => w.into() }
}

/// Popup đăng nhập / tạo tài khoản workspace: tối giản, chỉ những ô cần thiết.
pub fn login_layer(a: &App) -> Option<Element<'_, Msg>> {
    let p = pal();
    let c = &a.cloud;
    c.login?;
    let busy = c.busy.is_some();
    let head = row![
        text(if c.signup { "Tạo tài khoản" } else { "Đăng nhập" }).size(20).font(BOLD).color(p.ink).width(Length::Fill),
        button(text("×").size(20).color(p.muted)).padding([0, 6]).style(flat).on_press(Msg::Cloud(Cl::LoginClose)),
    ].align_y(Alignment::Center);
    let bad = c.err.is_some();
    let mut form = column![].spacing(10);
    if c.edit_server || c.server.trim().is_empty() { form = form.push(field("Máy chủ, vd: https://slide.congty.vn", &c.server, Cl::Server, false)) }
    if c.signup { form = form.push(field("Họ và tên", &c.name, Cl::Name, false)) }
    form = form.push(field("Email", &c.email, Cl::Email, bad));
    // Mật khẩu: nút Hiện/Ẩn nằm gọn bên trong ô.
    form = form.push(iced::widget::stack![
        field("Mật khẩu", &c.pass, Cl::Pass, bad).secure(!c.show_pass).padding(iced::Padding { top: 13.0, bottom: 13.0, left: 14.0, right: 58.0 }),
        container(button(text(if c.show_pass { "Ẩn" } else { "Hiện" }).size(13).font(SEMI).color(p.muted2)).padding([6, 12]).style(flat).on_press(Msg::Cloud(Cl::ShowPass)))
            .align_right(Length::Fill).center_y(Length::Fill).padding([0, 4]),
    ]);
    if c.signup { form = form.push(field("Mã mời", &c.invite, Cl::Invite, false)) }
    if let Some(e) = &c.err { form = form.push(text(e.clone()).size(13).color(p.danger)) }
    let go = match (c.signup, busy) { (true, true) => "Đang tạo…", (true, false) => "Tạo tài khoản", (false, true) => "Đang đăng nhập…", (false, false) => "Đăng nhập" };
    let ready = !busy && !c.server.trim().is_empty() && !c.email.trim().is_empty() && !c.pass.is_empty();
    let foot = row![
        link(if c.signup { "Đã có tài khoản" } else { "Tạo tài khoản" }, Msg::Cloud(Cl::Signup(!c.signup))),
        Space::new().width(Length::Fill),
        button(text(if c.server.trim().is_empty() { String::new() } else { host(&c.server) }).size(12.5).color(p.muted2)).padding([2, 2]).style(|_, _| button::Style::default()).on_press(Msg::Cloud(Cl::EditServer)),
    ].align_y(Alignment::Center);
    let body = column![head, form, wide(go, ready.then_some(Msg::Cloud(Cl::Login))), foot].spacing(18);
    let w = (a.size.width * 0.94).min(380.0);
    let card = container(crate::ui::style::scroll(container(body).padding([24, 26])).height(Length::Shrink)).width(w).max_height(a.size.height * 0.94).style(pop(p.surface, p.line));
    Some(iced::widget::stack![
        mouse_area(container(Space::new()).width(Length::Fill).height(Length::Fill).style(fill(p.scrim))).on_press(Msg::Ignore),
        container(card).center(Length::Fill),
    ].into())
}

/// Trang Đám mây khi chưa đăng nhập.
fn hero(_a: &App) -> Element<'_, Msg> {
    let p = pal();
    container(column![
        container(icon(super::icons::CLOUD, 30.0, p.on_acc)).center(60).style(panel(p.acc, 16.0, None)),
        text("Đám mây").size(24).font(BOLD).color(p.ink),
        text("Lưu và mở bộ slide của nhóm ở mọi máy.").size(14).color(p.muted),
        b("Đăng nhập", true, Some(Msg::Cloud(Cl::LoginOpen(crate::cloudctl::After::Page)))),
    ].spacing(14).align_x(Alignment::Center)).center_x(Length::Fill).padding([80, 0]).into()
}

fn deck_row<'a>(a: &'a App, d: &'a remote::cloud::CloudDeck) -> Element<'a, Msg> {
    let pl = pal();
    let busy = a.cloud.busy.is_some();
    let here = a.cloud_ref().is_some_and(|r| r.id == d.id);
    let mut meta = row![role_badge(&d.role), text(format!("v{}", d.version)).size(12.5).color(pl.muted)].spacing(8).align_y(Alignment::Center);
    if d.slides > 0 { meta = meta.push(text(format!("{} slide", d.slides)).size(12.5).color(pl.muted)) }
    if let Some(f) = d.folder.as_deref().and_then(|f| a.cloud.folder_name(f)) { meta = meta.push(text(format!("📁 {f}")).size(12.5).color(pl.muted)) }
    if d.open_comments > 0 { meta = meta.push(text(format!("💬 {}", d.open_comments)).size(12.5).color(pl.warn)) }
    let who = d.updated_by.as_ref().map(|p| p.name.clone()).unwrap_or_default();
    let mut people = row![].spacing(-6.0);
    for p in d.presence.iter().take(3) { people = people.push(avatar(&p.name, &p.email, 22.0)) }
    let thumb = container(text(d.title.chars().take(2).collect::<String>().to_uppercase()).size(15).font(BOLD).color(Color::WHITE)).center_x(64).center_y(40).style(panel(hue(&d.id), 8.0, None));
    let r = row![
        thumb,
        column![text(d.title.clone()).size(14.5).font(SEMI).color(pl.ink), meta].spacing(4).width(Length::Fill),
        people,
        column![text(ago(d.updated_ms)).size(12.5).color(pl.muted), text(who).size(12).color(pl.muted2)].spacing(2).align_x(Alignment::End).width(130),
        b(if here { "Đang mở" } else { "Mở" }, !here, (!busy && !here).then(|| Msg::Cloud(Cl::Open(d.id.clone())))),
    ].spacing(14).align_y(Alignment::Center);
    container(r).padding([10, 14]).width(Length::Fill).style(panel(pl.surface, 12.0, Some(pl.line))).into()
}

/// Trang Đám mây (rail bên trái).
pub fn page(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let c = &a.cloud;
    let logged = a.cloud_client().is_some();
    let inner: Element<Msg> = if !logged { hero(a) } else {
        let user = c.user.as_ref();
        let (server, _, _) = a.prefs.cloud();
        let head = row![
            column![text("Đám mây").size(26).font(BOLD).color(p.ink),
                text(format!("{} · {}", user.map(|u| if u.name.is_empty() { u.email.clone() } else { format!("{} ({})", u.name, u.email) }).unwrap_or_default(), remote::relay::norm_base(&server))).size(13).color(p.muted)].spacing(2).width(Length::Fill),
            b("Mở trên web", false, Some(Msg::Cloud(Cl::Web(None)))),
            b("Làm mới", false, c.busy.is_none().then_some(Msg::Cloud(Cl::Refresh))),
            danger("Đăng xuất", Some(Msg::Cloud(Cl::Logout))),
        ].spacing(8).align_y(Alignment::Center);
        let opts = folder_opts(a, true, false);
        let sel = opts.iter().find(|o| o.id == c.filter).cloned();
        let tools = row![
            pick_list(opts, sel, |o: FolderPick| Msg::Cloud(Cl::Filter(o.id))).text_size(13.5).padding([8, 12]).menu_style(menu_style).style(pick_style),
            text_input("Tìm bộ slide…", &c.search).on_input(|s| Msg::Cloud(Cl::Search(s))).padding([9, 12]).size(13.5).style(input).width(Length::Fill),
        ].spacing(10).align_y(Alignment::Center);
        let mut col = column![head, tools].spacing(16);
        if let Some(e) = &c.err { col = col.push(note(e.clone(), p.danger, p.danger_bg)) }
        if let Some(bz) = c.busy { col = col.push(text(bz).size(13).color(p.muted)) }
        // bộ đang mở chưa lên đám mây
        if let (Some(d), None) = (a.deck.as_ref(), a.cloud_ref()) {
            col = col.push(container(row![
                column![text(format!("“{}” chưa có trên đám mây", d.title)).size(14).font(SEMI).color(p.ink),
                    text("Đưa lên để cả nhóm mở được, có lịch sử phiên bản và bình luận.").size(12.5).color(p.muted)].spacing(2).width(Length::Fill),
                b("Đưa lên đám mây", true, c.busy.is_none().then(|| Msg::Cloud(Cl::Upload(c.filter.clone().filter(|f| !f.is_empty()))))),
            ].spacing(12).align_y(Alignment::Center)).padding([12, 14]).style(panel(p.blue_soft, 12.0, Some(p.blue))));
        }
        let shown = c.shown();
        if shown.is_empty() && c.loaded {
            col = col.push(container(column![text("Chưa có bộ slide nào ở đây").size(15).font(SEMI).color(p.ink),
                text("Mở một bộ slide rồi bấm “Đưa lên đám mây”, hoặc nhờ đồng nghiệp chia sẻ cho email của bạn.").size(13).color(p.muted)].spacing(4).align_x(Alignment::Center))
                .padding(36).center_x(Length::Fill).style(panel(p.surface2, 12.0, Some(p.line2))));
        }
        let mut list = Column::new().spacing(8);
        for d in shown { list = list.push(deck_row(a, d)) }
        col.push(list).into()
    };
    let collab_bar = container(row![
        column![
            text("Phòng cộng tác trực tiếp (Co-Space-Design)").size(14).font(SEMI).color(p.ink),
            text("Khoá từng slide, ghim góp ý theo toạ độ (x, y) và đồng bộ <ghi-nho> qua WebSocket.").size(12).color(p.muted),
        ].spacing(2).width(Length::Fill),
        b("Mở Co-Space-Design", false, Some(Msg::Collab(crate::collabctl::CollabMsg::Open))),
    ].spacing(12).align_y(Alignment::Center)).padding([12, 16]).width(Length::Fill).style(panel(p.surface2, 12.0, Some(p.line)));
    let mut top = Column::new().spacing(16);
    if let Some(inv) = super::guide::invite_banner_wide(a, super::guide::GuideContext::Cloud) {
        top = top.push(inv);
    }
    top = top.push(collab_bar).push(inner);
    container(crate::ui::style::scroll(container(container(top).max_width(900)).center_x(Length::Fill).padding([32, 24])).height(Length::Fill))
        .width(Length::Fill).height(Length::Fill).style(fill(p.bg)).into()
}

fn comments<'a>(a: &'a App) -> Element<'a, Msg> {
    let pl = pal();
    let c = &a.cloud;
    let slide = a.idx as u32;
    let mine: Vec<_> = c.comments.iter().filter(|x| x.slide == slide && x.parent.is_none()).collect();
    let others = c.comments.iter().filter(|x| x.slide != slide && x.parent.is_none() && !x.resolved).count();
    let mut col = column![row![label("BÌNH LUẬN Ở SLIDE NÀY"), Space::new().width(Length::Fill),
        text(if others > 0 { format!("{others} bình luận chưa xong ở slide khác") } else { String::new() }).size(12).color(pl.muted)].align_y(Alignment::Center)].spacing(10);
    if mine.is_empty() { col = col.push(text(format!("Chưa có bình luận cho slide {}.", slide + 1)).size(13).color(pl.muted)) }
    for x in mine {
        let mut one = column![row![avatar(&x.by.name, &x.by.email, 22.0), text(x.by.name.clone()).size(13).font(SEMI).color(pl.ink), text(ago(x.at_ms)).size(12).color(pl.muted2),
            Space::new().width(Length::Fill),
            button(text(if x.resolved { "Mở lại" } else { "✓ Xong" }).size(12.5).color(if x.resolved { pl.muted } else { pl.ok })).padding([2, 6]).style(flat).on_press(Msg::Cloud(Cl::Resolve(x.id.clone(), !x.resolved)))]
            .spacing(8).align_y(Alignment::Center),
            text(x.text.clone()).size(13.5).color(if x.resolved { pl.muted2 } else { pl.ink })].spacing(4);
        for r in c.comments.iter().filter(|r| r.parent.as_deref() == Some(&x.id)) {
            one = one.push(container(column![row![text(r.by.name.clone()).size(12.5).font(SEMI).color(pl.ink), text(ago(r.at_ms)).size(11.5).color(pl.muted2)].spacing(6), text(r.text.clone()).size(13).color(pl.ink)].spacing(2))
                .padding(iced::Padding { left: 12.0, top: 2.0, bottom: 2.0, right: 0.0 }).style(move |_| iced::widget::container::Style { border: iced::Border { color: pl.line2, width: 0.0, radius: 0.0.into() }, ..Default::default() }));
        }
        col = col.push(container(one).padding([10, 12]).width(Length::Fill).style(panel(if x.resolved { pl.surface2 } else { pl.surface }, 10.0, Some(pl.line))));
    }
    col = col.push(row![
        text_input(&format!("Góp ý cho slide {}…", slide + 1), &c.text).on_input(|s| Msg::Cloud(Cl::Text(s))).on_submit(Msg::Cloud(Cl::Comment)).padding([9, 12]).size(13.5).style(input).width(Length::Fill),
        b("Gửi", true, (!c.text.trim().is_empty()).then_some(Msg::Cloud(Cl::Comment))),
    ].spacing(8).align_y(Alignment::Center));
    sbox(col)
}

/// Hộp "Đám mây" của bộ slide đang mở.
pub fn layer(a: &App) -> Option<Element<'_, Msg>> {
    let p = pal();
    let c = &a.cloud;
    if !c.panel { return None }
    let busy = c.busy.is_some();
    let r = a.cloud_ref();
    let sub = c.busy.map(str::to_string).unwrap_or_else(|| match &r { Some(r) => format!("Đã gắn với đám mây · bản ở máy này: phiên bản {}", r.version), None => "Lưu bộ slide lên máy chủ chung của nhóm.".into() });
    let top = row![
        column![text("Đám mây & Cộng tác").size(20).font(BOLD).color(p.ink), text(sub).size(13).color(p.muted)].spacing(4).width(Length::Fill),
        b("Phòng trực tiếp…", false, Some(Msg::Collab(crate::collabctl::CollabMsg::Open))),
        button(text("×").size(22).color(p.muted)).padding([0, 10]).style(flat).on_press(Msg::Cloud(Cl::PanelClose)),
    ].spacing(10).align_y(Alignment::Center);
    let mut body = column![top].spacing(14);
    if let Some(e) = &c.err { body = body.push(note(e.clone(), p.danger, p.danger_bg)) }
    if a.cloud_client().is_none() {
        body = body.push(text("Cần đăng nhập để đồng bộ.").size(13.5).color(p.muted));
    } else if let Some(r) = &r {
        // người khác đang mở
        if !c.others.is_empty() {
            let mut ppl = row![].spacing(-6.0);
            for pl in c.others.iter().take(5) { ppl = ppl.push(avatar(&pl.name, &pl.email, 24.0)) }
            let names = c.others.iter().map(|pl| format!("{} {}", pl.name, if pl.editing { format!("đang sửa (slide {})", pl.slide + 1) } else { "đang xem".into() })).collect::<Vec<_>>().join(", ");
            body = body.push(container(row![ppl, text(names).size(13).color(p.warn)].spacing(10).align_y(Alignment::Center)).padding([9, 12]).width(Length::Fill).style(panel(p.warn_bg, 9.0, Some(p.warn_line))));
        }
        if let Some((v, by)) = &c.conflict {
            body = body.push(sbox(column![
                text(format!("{by} đã lưu phiên bản {v} trong lúc bạn sửa")).size(14.5).font(SEMI).color(p.danger),
                text("Bản ở máy này bắt đầu từ phiên bản cũ hơn. Chọn cách xử lý:").size(13).color(p.muted),
                row![b("Tải bản mới nhất về", true, (!busy).then_some(Msg::Cloud(Cl::TakeTheirs))), b("Lưu bản của tôi thành bộ riêng", false, (!busy).then_some(Msg::Cloud(Cl::SaveCopy))),
                    danger("Vẫn lưu đè", (!busy).then_some(Msg::Cloud(Cl::Force)))].spacing(8),
                text("“Tải bản mới nhất” cất bản ở máy vào thư mục đệm trước khi thay, không mất dữ liệu.").size(12).color(p.muted2),
            ].spacing(8)));
        } else if c.remote_version > r.version {
            body = body.push(note(format!("Trên đám mây đã có phiên bản {} (máy này đang ở {}). Mở lại để lấy bản mới.", c.remote_version, r.version), p.warn, p.warn_bg));
        }
        let info = c.info.as_ref().filter(|i| i.id == r.id);
        let can_edit = info.map(|i| i.can_edit()).unwrap_or(true);
        let mut save = column![label("LƯU PHIÊN BẢN MỚI")].spacing(8);
        if can_edit {
            save = save.push(row![
                text_input("Ghi chú (vd: sửa số liệu slide 4)", &c.note).on_input(|s| Msg::Cloud(Cl::Note(s))).on_submit(Msg::Cloud(Cl::Save)).padding([9, 12]).size(13.5).style(input).width(Length::Fill),
                b("Lưu lên đám mây", true, (!busy && c.conflict.is_none()).then_some(Msg::Cloud(Cl::Save))),
            ].spacing(8).align_y(Alignment::Center));
        } else {
            save = save.push(text("Bạn chỉ có quyền xem bộ slide này: đọc và bình luận được, không lưu phiên bản mới.").size(13).color(p.muted));
        }
        if let Some(i) = info {
            let last = i.versions.first();
            save = save.push(row![
                role_badge(&i.role),
                text(format!("Trên máy chủ: phiên bản {} · {}{}", i.version, size(i.bytes), last.map(|v| format!(" · {} lưu {}", v.by.name, ago(v.at_ms))).unwrap_or_default())).size(12.5).color(p.muted).width(Length::Fill),
                b("Xem trên web", false, i.preview.then(|| Msg::Cloud(Cl::Web(Some(i.id.clone()))))),
            ].spacing(8).align_y(Alignment::Center));
            if i.versions.len() > 1 {
                let mut hist = Column::new().spacing(4);
                for v in i.versions.iter().take(4) {
                    hist = hist.push(row![text(format!("v{}", v.n)).size(12.5).font(SEMI).color(p.ink).width(36), text(v.by.name.clone()).size(12.5).color(p.ink).width(120),
                        text(if v.note.is_empty() { "—".to_string() } else { v.note.clone() }).size(12.5).color(p.muted).width(Length::Fill), text(ago(v.at_ms)).size(12).color(p.muted2)].spacing(8));
                }
                save = save.push(hist);
            }
        }
        body = body.push(sbox(save));
        body = body.push(comments(a));
    } else {
        let opts = folder_opts(a, false, true);
        let sel = opts.iter().find(|o| o.id == c.upload_folder.clone().or(Some(String::new()))).cloned();
        let n = a.deck.as_ref().map(|d| d.slides.len()).unwrap_or(0);
        body = body.push(sbox(column![
            text("Đưa bộ slide này lên đám mây").size(15).font(SEMI).color(p.ink),
            text(format!("Lưu {n} slide (kèm ghi chú diễn giả) lên máy chủ của nhóm. Sau đó bạn và người được chia sẻ mở được ở máy khác, xem lịch sử phiên bản và bình luận theo slide.")).size(13).color(p.muted),
            row![text("Thư mục").size(13.5).color(p.ink).width(80), pick_list(opts, sel, |o: FolderPick| Msg::Cloud(Cl::UploadFolder(o.id.filter(|s| !s.is_empty())))).text_size(13.5).padding([6, 10]).menu_style(menu_style).style(pick_style)].spacing(8).align_y(Alignment::Center),
            checkbox(true).label("Tạo bản xem trên web (không kèm ghi chú)").size(16).text_size(13.5),
            container(b("Đưa lên đám mây", true, (!busy).then(|| Msg::Cloud(Cl::Upload(c.upload_folder.clone()))))).width(Length::Fill).align_x(Alignment::End),
        ].spacing(10)));
    }
    let w = (a.size.width * 0.94).min(680.0);
    let card = container(crate::ui::style::scroll(container(body).padding(24)).height(Length::Shrink)).width(w).max_height(a.size.height * 0.92).style(pop(p.surface, p.line));
    Some(iced::widget::stack![
        mouse_area(container(Space::new()).width(Length::Fill).height(Length::Fill).style(fill(p.scrim))).on_press(Msg::Ignore),
        container(card).center(Length::Fill),
    ].into())
}
