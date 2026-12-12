//! Trang "Đám mây" (workspace của nhóm trên máy chủ) và hộp "Đám mây" của bộ slide đang mở.

use super::share::{b, card as sbox, danger, label, note, size};
use super::style::*;
use crate::app::{App, Msg};
use crate::cloudctl::{ago, Cl};
use iced::widget::{button, checkbox, column, container, mouse_area, pick_list, row, scrollable, text, text_input, Column, Space};
use iced::{Alignment, Color, Element, Length};

const RED_T: Color = rgb(0xb42318);
const GREEN: Color = rgb(0x15803d);
const AMBER: Color = rgb(0x92400e);
const PALETTE: [u32; 8] = [0x4f46e5, 0x0891b2, 0x059669, 0xd97706, 0xdb2777, 0x7c3aed, 0x2563eb, 0xdc2626];

fn hue(s: &str) -> Color { rgb(PALETTE[s.bytes().fold(0u32, |h, c| h.wrapping_mul(31).wrapping_add(c as u32)) as usize % PALETTE.len()]) }

fn avatar<'a>(name: &str, key: &str, d: f32) -> Element<'a, Msg> {
    let ch = name.split_whitespace().last().and_then(|w| w.chars().next()).unwrap_or('?').to_uppercase().to_string();
    container(text(ch).size(d * 0.42).font(BOLD).color(Color::WHITE)).center(d).style(panel(hue(key), d / 2.0, None)).into()
}

fn role_badge<'a>(r: &str) -> Element<'a, Msg> {
    let (t, fg, bg) = match r { "owner" => ("Chủ", rgb(0x4338ca), rgb(0xeef2ff)), "edit" => ("Sửa", GREEN, rgb(0xeaf7ee)), _ => ("Xem", MUTED, rgb(0xf1f3f5)) };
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
    button(text(t).size(13.5).font(SEMI).color(BLUE)).padding([2, 2]).style(|_, _| button::Style::default()).on_press(m).into()
}

fn field_label<'a>(t: &'a str) -> Element<'a, Msg> { text(t).size(12.5).font(SEMI).color(INK).into() }

fn big_input<'a>(ph: &'a str, v: &'a str, f: fn(String) -> Cl) -> iced::widget::TextInput<'a, Msg> {
    text_input(ph, v).on_input(move |s| Msg::Cloud(f(s))).on_submit(Msg::Cloud(Cl::Login)).padding([11, 14]).size(14.5).style(input)
}

/// Nút chính rộng hết thẻ.
fn wide<'a>(t: &'a str, m: Option<Msg>) -> Element<'a, Msg> {
    let w = button(container(text(t).size(14.5).font(SEMI).color(Color::WHITE)).center_x(Length::Fill)).padding([12, 16]).width(Length::Fill).style(|_, s| {
        let bg = match s { button::Status::Hovered => rgb(0x34373c), button::Status::Disabled => rgb(0x8b8e94), _ => INK };
        button::Style { background: Some(bg.into()), text_color: Color::WHITE, border: iced::Border { radius: 11.0.into(), ..Default::default() }, ..Default::default() }
    });
    match m { Some(m) => w.on_press(m).into(), None => w.into() }
}

/// Popup đăng nhập / tạo tài khoản workspace.
pub fn login_layer(a: &App) -> Option<Element<'_, Msg>> {
    let c = &a.cloud;
    let after = c.login?;
    let busy = c.busy.is_some();
    let (title, sub) = match (c.signup, after) {
        (true, _) => ("Tạo tài khoản", "Dùng link mời của quản trị để vào workspace của nhóm."),
        (false, crate::cloudctl::After::Share) => ("Đăng nhập để chia sẻ", "Link chia sẻ được lưu trên máy chủ của nhóm và gắn với tài khoản của bạn."),
        (false, crate::cloudctl::After::Panel) => ("Đăng nhập để đồng bộ", "Lưu bộ slide lên máy chủ chung, mở ở máy khác, xem phiên bản và bình luận."),
        _ => ("Đăng nhập OpenDeck", "Workspace chung của nhóm: bộ slide, phiên bản, bình luận và link chia sẻ."),
    };
    let logo = container(icon(super::icons::CLOUD, 24.0, Color::WHITE)).center(46).style(panel(INK, 13.0, None));
    let head = row![logo, Space::new().width(Length::Fill),
        button(text("×").size(22).color(MUTED)).padding([0, 8]).style(flat).on_press(Msg::Cloud(Cl::LoginClose))].align_y(Alignment::Start);
    let server: Element<Msg> = if c.edit_server || c.server.trim().is_empty() {
        column![field_label("Máy chủ"), big_input("https://slide.congty.vn", &c.server, Cl::Server)].spacing(6).into()
    } else {
        container(row![
            container(Space::new()).width(8).height(8).style(panel(GREEN, 4.0, None)),
            text("Máy chủ").size(12.5).color(MUTED),
            text(host(&c.server)).size(13.5).font(SEMI).color(INK).width(Length::Fill),
            link("Đổi", Msg::Cloud(Cl::EditServer)),
        ].spacing(8).align_y(Alignment::Center)).padding([9, 12]).width(Length::Fill).style(panel(rgb(0xf6f7f9), 10.0, Some(LINE))).into()
    };
    let pass = row![
        big_input("Ít nhất 8 ký tự", &c.pass, Cl::Pass).secure(!c.show_pass).width(Length::Fill),
        button(text(if c.show_pass { "Ẩn" } else { "Hiện" }).size(13).color(MUTED)).padding([11, 12]).style(flat).on_press(Msg::Cloud(Cl::ShowPass)),
    ].spacing(4).align_y(Alignment::Center);
    let mut form = column![server].spacing(14);
    if c.signup { form = form.push(column![field_label("Họ và tên"), big_input("Nguyễn Văn An", &c.name, Cl::Name)].spacing(6)) }
    form = form.push(column![field_label("Email"), big_input("ban@congty.vn", &c.email, Cl::Email)].spacing(6))
        .push(column![field_label("Mật khẩu"), pass].spacing(6));
    if c.signup { form = form.push(column![field_label("Mã mời"), big_input("Phần sau “invite=” trong link mời", &c.invite, Cl::Invite),
        text("Người đầu tiên trên máy chủ mới thì để trống: bạn sẽ là quản trị.").size(12).color(MUTED2)].spacing(6)) }
    if let Some(e) = &c.err { form = form.push(note(e.clone(), RED_T, rgb(0xfdecea))) }
    let go = if c.signup { if busy { "Đang tạo tài khoản…" } else { "Tạo tài khoản" } } else if busy { "Đang đăng nhập…" } else { "Đăng nhập" };
    let ready = !busy && !c.server.trim().is_empty() && !c.email.trim().is_empty() && !c.pass.is_empty();
    form = form.push(Space::new().height(2)).push(wide(go, ready.then_some(Msg::Cloud(Cl::Login))));
    let switch = row![
        text(if c.signup { "Đã có tài khoản?" } else { "Chưa có tài khoản?" }).size(13.5).color(MUTED),
        link(if c.signup { "Đăng nhập" } else { "Tạo bằng link mời" }, Msg::Cloud(Cl::Signup(!c.signup))),
    ].spacing(6).align_y(Alignment::Center);
    let body = column![
        head,
        column![text(title).size(23).font(BOLD).color(INK), text(sub).size(13.5).color(MUTED)].spacing(6),
        form,
        container(Space::new()).width(Length::Fill).height(1).style(fill(LINE)),
        container(switch).center_x(Length::Fill),
        container(text("Mật khẩu được băm trên máy chủ, không lưu trên máy này. Phiên đăng nhập giữ 30 ngày.").size(11.5).color(MUTED2).align_x(Alignment::Center)).center_x(Length::Fill),
    ].spacing(20);
    let w = (a.size.width * 0.94).min(440.0);
    let card = container(scrollable(container(body).padding([30, 32])).height(Length::Shrink)).width(w).max_height(a.size.height * 0.94).style(pop(Color::WHITE, Color::TRANSPARENT));
    Some(iced::widget::stack![
        mouse_area(container(Space::new()).width(Length::Fill).height(Length::Fill).style(fill(Color::from_rgba8(15, 23, 42, 0.55)))).on_press(Msg::Ignore),
        container(card).center(Length::Fill),
    ].into())
}

/// Trang Đám mây khi chưa đăng nhập.
fn hero(a: &App) -> Element<'_, Msg> {
    let feat = |ic: &'static str, t: &'static str, d: &'static str| -> Element<'_, Msg> {
        row![container(text(ic).size(17)).center(38).style(panel(rgb(0xf3f4f6), 10.0, None)),
            column![text(t).size(14).font(SEMI).color(INK), text(d).size(12.5).color(MUTED)].spacing(2)].spacing(14).align_y(Alignment::Center).into()
    };
    let (s, _, _) = a.prefs.cloud();
    let s = if s.is_empty() { a.prefs.relay_url() } else { s };
    column![
        container(icon(super::icons::CLOUD, 34.0, Color::WHITE)).center(68).style(panel(INK, 18.0, None)),
        column![text("Workspace của nhóm").size(28).font(BOLD).color(INK),
            text("Lưu bộ slide lên máy chủ chung để cả nhóm cùng mở, sửa, góp ý và chia sẻ link.").size(14.5).color(MUTED)].spacing(6),
        column![
            feat("☁", "Mở ở máy nào cũng được", "Bộ slide nằm trên máy chủ của nhóm, không cần gửi file qua lại."),
            feat("⟲", "Lịch sử phiên bản", "Mỗi lần lưu là một phiên bản; xem lại, tải về hay khôi phục bản cũ."),
            feat("💬", "Bình luận theo slide", "Đồng nghiệp góp ý ngay trên từng slide, đánh dấu xong khi đã sửa."),
            feat("🔗", "Chia sẻ link xem", "Gửi link có mật khẩu, hạn dùng và thống kê lượt xem."),
        ].spacing(14),
        row![
            container(b("Đăng nhập", true, Some(Msg::Cloud(Cl::LoginOpen(crate::cloudctl::After::Page))))).width(Length::Shrink),
            b("Tạo tài khoản bằng link mời", false, Some(Msg::Cloud(Cl::Signup(true)))),
        ].spacing(10),
        text(if s.trim().is_empty() { "Cần địa chỉ máy chủ OpenDeck của nhóm (hỏi quản trị).".to_string() } else { format!("Máy chủ: {}", host(&s)) }).size(12.5).color(MUTED2),
    ].spacing(26).max_width(560).into()
}

fn deck_row<'a>(a: &'a App, d: &'a remote::cloud::CloudDeck) -> Element<'a, Msg> {
    let busy = a.cloud.busy.is_some();
    let here = a.cloud_ref().is_some_and(|r| r.id == d.id);
    let mut meta = row![role_badge(&d.role), text(format!("v{}", d.version)).size(12.5).color(MUTED)].spacing(8).align_y(Alignment::Center);
    if d.slides > 0 { meta = meta.push(text(format!("{} slide", d.slides)).size(12.5).color(MUTED)) }
    if let Some(f) = d.folder.as_deref().and_then(|f| a.cloud.folder_name(f)) { meta = meta.push(text(format!("📁 {f}")).size(12.5).color(MUTED)) }
    if d.open_comments > 0 { meta = meta.push(text(format!("💬 {}", d.open_comments)).size(12.5).color(AMBER)) }
    let who = d.updated_by.as_ref().map(|p| p.name.clone()).unwrap_or_default();
    let mut people = row![].spacing(-6.0);
    for p in d.presence.iter().take(3) { people = people.push(avatar(&p.name, &p.email, 22.0)) }
    let thumb = container(text(d.title.chars().take(2).collect::<String>().to_uppercase()).size(15).font(BOLD).color(Color::WHITE)).center_x(64).center_y(40).style(panel(hue(&d.id), 8.0, None));
    let r = row![
        thumb,
        column![text(d.title.clone()).size(14.5).font(SEMI).color(INK), meta].spacing(4).width(Length::Fill),
        people,
        column![text(ago(d.updated_ms)).size(12.5).color(MUTED), text(who).size(12).color(MUTED2)].spacing(2).align_x(Alignment::End).width(130),
        b(if here { "Đang mở" } else { "Mở" }, !here, (!busy && !here).then(|| Msg::Cloud(Cl::Open(d.id.clone())))),
    ].spacing(14).align_y(Alignment::Center);
    container(r).padding([10, 14]).width(Length::Fill).style(panel(Color::WHITE, 12.0, Some(LINE))).into()
}

/// Trang Đám mây (rail bên trái).
pub fn page(a: &App) -> Element<'_, Msg> {
    let c = &a.cloud;
    let logged = a.cloud_client().is_some();
    let inner: Element<Msg> = if !logged { hero(a) } else {
        let user = c.user.as_ref();
        let (server, _, _) = a.prefs.cloud();
        let head = row![
            column![text("Đám mây").size(26).font(BOLD).color(INK),
                text(format!("{} · {}", user.map(|u| if u.name.is_empty() { u.email.clone() } else { format!("{} ({})", u.name, u.email) }).unwrap_or_default(), remote::relay::norm_base(&server))).size(13).color(MUTED)].spacing(2).width(Length::Fill),
            b("Mở trên web", false, Some(Msg::Cloud(Cl::Web(None)))),
            b("Làm mới", false, c.busy.is_none().then_some(Msg::Cloud(Cl::Refresh))),
            danger("Đăng xuất", Some(Msg::Cloud(Cl::Logout))),
        ].spacing(8).align_y(Alignment::Center);
        let opts = folder_opts(a, true, false);
        let sel = opts.iter().find(|o| o.id == c.filter).cloned();
        let tools = row![
            pick_list(opts, sel, |o: FolderPick| Msg::Cloud(Cl::Filter(o.id))).text_size(13.5).padding([8, 12]),
            text_input("Tìm bộ slide…", &c.search).on_input(|s| Msg::Cloud(Cl::Search(s))).padding([9, 12]).size(13.5).style(input).width(Length::Fill),
        ].spacing(10).align_y(Alignment::Center);
        let mut col = column![head, tools].spacing(16);
        if let Some(e) = &c.err { col = col.push(note(e.clone(), RED_T, rgb(0xfdecea))) }
        if let Some(bz) = c.busy { col = col.push(text(bz).size(13).color(MUTED)) }
        // bộ đang mở chưa lên đám mây
        if let (Some(d), None) = (a.deck.as_ref(), a.cloud_ref()) {
            col = col.push(container(row![
                column![text(format!("“{}” chưa có trên đám mây", d.title)).size(14).font(SEMI).color(INK),
                    text("Đưa lên để cả nhóm mở được, có lịch sử phiên bản và bình luận.").size(12.5).color(MUTED)].spacing(2).width(Length::Fill),
                b("Đưa lên đám mây", true, c.busy.is_none().then(|| Msg::Cloud(Cl::Upload(c.filter.clone().filter(|f| !f.is_empty()))))),
            ].spacing(12).align_y(Alignment::Center)).padding([12, 14]).style(panel(BLUE_SOFT, 12.0, Some(rgb(0xc7d7fb)))));
        }
        let shown = c.shown();
        if shown.is_empty() && c.loaded {
            col = col.push(container(column![text("Chưa có bộ slide nào ở đây").size(15).font(SEMI).color(INK),
                text("Mở một bộ slide rồi bấm “Đưa lên đám mây”, hoặc nhờ đồng nghiệp chia sẻ cho email của bạn.").size(13).color(MUTED)].spacing(4).align_x(Alignment::Center))
                .padding(36).center_x(Length::Fill).style(panel(rgb(0xfafbfc), 12.0, Some(LINE2))));
        }
        let mut list = Column::new().spacing(8);
        for d in shown { list = list.push(deck_row(a, d)) }
        col.push(list).into()
    };
    container(scrollable(container(container(inner).max_width(900)).center_x(Length::Fill).padding([40, 24])).height(Length::Fill))
        .width(Length::Fill).height(Length::Fill).style(fill(Color::WHITE)).into()
}

fn comments<'a>(a: &'a App) -> Element<'a, Msg> {
    let c = &a.cloud;
    let slide = a.idx as u32;
    let mine: Vec<_> = c.comments.iter().filter(|x| x.slide == slide && x.parent.is_none()).collect();
    let others = c.comments.iter().filter(|x| x.slide != slide && x.parent.is_none() && !x.resolved).count();
    let mut col = column![row![label("BÌNH LUẬN Ở SLIDE NÀY"), Space::new().width(Length::Fill),
        text(if others > 0 { format!("{others} bình luận chưa xong ở slide khác") } else { String::new() }).size(12).color(MUTED)].align_y(Alignment::Center)].spacing(10);
    if mine.is_empty() { col = col.push(text(format!("Chưa có bình luận cho slide {}.", slide + 1)).size(13).color(MUTED)) }
    for x in mine {
        let mut one = column![row![avatar(&x.by.name, &x.by.email, 22.0), text(x.by.name.clone()).size(13).font(SEMI).color(INK), text(ago(x.at_ms)).size(12).color(MUTED2),
            Space::new().width(Length::Fill),
            button(text(if x.resolved { "Mở lại" } else { "✓ Xong" }).size(12.5).color(if x.resolved { MUTED } else { GREEN })).padding([2, 6]).style(flat).on_press(Msg::Cloud(Cl::Resolve(x.id.clone(), !x.resolved)))]
            .spacing(8).align_y(Alignment::Center),
            text(x.text.clone()).size(13.5).color(if x.resolved { MUTED2 } else { INK })].spacing(4);
        for r in c.comments.iter().filter(|r| r.parent.as_deref() == Some(&x.id)) {
            one = one.push(container(column![row![text(r.by.name.clone()).size(12.5).font(SEMI).color(INK), text(ago(r.at_ms)).size(11.5).color(MUTED2)].spacing(6), text(r.text.clone()).size(13).color(INK)].spacing(2))
                .padding(iced::Padding { left: 12.0, top: 2.0, bottom: 2.0, right: 0.0 }).style(|_| iced::widget::container::Style { border: iced::Border { color: LINE2, width: 0.0, radius: 0.0.into() }, ..Default::default() }));
        }
        col = col.push(container(one).padding([10, 12]).width(Length::Fill).style(panel(if x.resolved { rgb(0xf7f8fa) } else { Color::WHITE }, 10.0, Some(LINE))));
    }
    col = col.push(row![
        text_input(&format!("Góp ý cho slide {}…", slide + 1), &c.text).on_input(|s| Msg::Cloud(Cl::Text(s))).on_submit(Msg::Cloud(Cl::Comment)).padding([9, 12]).size(13.5).style(input).width(Length::Fill),
        b("Gửi", true, (!c.text.trim().is_empty()).then_some(Msg::Cloud(Cl::Comment))),
    ].spacing(8).align_y(Alignment::Center));
    sbox(col)
}

/// Hộp "Đám mây" của bộ slide đang mở.
pub fn layer(a: &App) -> Option<Element<'_, Msg>> {
    let c = &a.cloud;
    if !c.panel { return None }
    let busy = c.busy.is_some();
    let r = a.cloud_ref();
    let sub = c.busy.map(str::to_string).unwrap_or_else(|| match &r { Some(r) => format!("Đã gắn với đám mây · bản ở máy này: phiên bản {}", r.version), None => "Lưu bộ slide lên máy chủ chung của nhóm.".into() });
    let top = row![
        column![text("Đám mây").size(21).font(BOLD).color(INK), text(sub).size(13.5).color(MUTED)].spacing(4).width(Length::Fill),
        button(text("×").size(22).color(MUTED)).padding([0, 10]).style(flat).on_press(Msg::Cloud(Cl::PanelClose)),
    ].spacing(16);
    let mut body = column![top].spacing(14);
    if let Some(e) = &c.err { body = body.push(note(e.clone(), RED_T, rgb(0xfdecea))) }
    if a.cloud_client().is_none() {
        body = body.push(text("Cần đăng nhập để đồng bộ.").size(13.5).color(MUTED));
    } else if let Some(r) = &r {
        // người khác đang mở
        if !c.others.is_empty() {
            let mut ppl = row![].spacing(-6.0);
            for p in c.others.iter().take(5) { ppl = ppl.push(avatar(&p.name, &p.email, 24.0)) }
            let names = c.others.iter().map(|p| format!("{} {}", p.name, if p.editing { format!("đang sửa (slide {})", p.slide + 1) } else { "đang xem".into() })).collect::<Vec<_>>().join(", ");
            body = body.push(container(row![ppl, text(names).size(13).color(AMBER)].spacing(10).align_y(Alignment::Center)).padding([9, 12]).width(Length::Fill).style(panel(rgb(0xfffbeb), 9.0, Some(rgb(0xfde68a)))));
        }
        if let Some((v, by)) = &c.conflict {
            body = body.push(sbox(column![
                text(format!("{by} đã lưu phiên bản {v} trong lúc bạn sửa")).size(14.5).font(SEMI).color(RED_T),
                text("Bản ở máy này bắt đầu từ phiên bản cũ hơn. Chọn cách xử lý:").size(13).color(MUTED),
                row![b("Tải bản mới nhất về", true, (!busy).then_some(Msg::Cloud(Cl::TakeTheirs))), b("Lưu bản của tôi thành bộ riêng", false, (!busy).then_some(Msg::Cloud(Cl::SaveCopy))),
                    danger("Vẫn lưu đè", (!busy).then_some(Msg::Cloud(Cl::Force)))].spacing(8),
                text("“Tải bản mới nhất” cất bản ở máy vào thư mục đệm trước khi thay, không mất dữ liệu.").size(12).color(MUTED2),
            ].spacing(8)));
        } else if c.remote_version > r.version {
            body = body.push(note(format!("Trên đám mây đã có phiên bản {} (máy này đang ở {}). Mở lại để lấy bản mới.", c.remote_version, r.version), AMBER, rgb(0xfffbeb)));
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
            save = save.push(text("Bạn chỉ có quyền xem bộ slide này: đọc và bình luận được, không lưu phiên bản mới.").size(13).color(MUTED));
        }
        if let Some(i) = info {
            let last = i.versions.first();
            save = save.push(row![
                role_badge(&i.role),
                text(format!("Trên máy chủ: phiên bản {} · {}{}", i.version, size(i.bytes), last.map(|v| format!(" · {} lưu {}", v.by.name, ago(v.at_ms))).unwrap_or_default())).size(12.5).color(MUTED).width(Length::Fill),
                b("Xem trên web", false, i.preview.then(|| Msg::Cloud(Cl::Web(Some(i.id.clone()))))),
            ].spacing(8).align_y(Alignment::Center));
            if i.versions.len() > 1 {
                let mut hist = Column::new().spacing(4);
                for v in i.versions.iter().take(4) {
                    hist = hist.push(row![text(format!("v{}", v.n)).size(12.5).font(SEMI).color(INK).width(36), text(v.by.name.clone()).size(12.5).color(INK).width(120),
                        text(if v.note.is_empty() { "—".to_string() } else { v.note.clone() }).size(12.5).color(MUTED).width(Length::Fill), text(ago(v.at_ms)).size(12).color(MUTED2)].spacing(8));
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
            text("Đưa bộ slide này lên đám mây").size(15).font(SEMI).color(INK),
            text(format!("Lưu {n} slide (kèm ghi chú diễn giả) lên máy chủ của nhóm. Sau đó bạn và người được chia sẻ mở được ở máy khác, xem lịch sử phiên bản và bình luận theo slide.")).size(13).color(MUTED),
            row![text("Thư mục").size(13.5).color(INK).width(80), pick_list(opts, sel, |o: FolderPick| Msg::Cloud(Cl::UploadFolder(o.id.filter(|s| !s.is_empty())))).text_size(13.5).padding([6, 10])].spacing(8).align_y(Alignment::Center),
            checkbox(true).label("Tạo bản xem trên web (không kèm ghi chú)").size(16).text_size(13.5),
            container(b("Đưa lên đám mây", true, (!busy).then(|| Msg::Cloud(Cl::Upload(c.upload_folder.clone()))))).width(Length::Fill).align_x(Alignment::End),
        ].spacing(10)));
    }
    let w = (a.size.width * 0.94).min(680.0);
    let card = container(scrollable(container(body).padding(24)).height(Length::Shrink)).width(w).max_height(a.size.height * 0.92).style(pop(Color::WHITE, Color::TRANSPARENT));
    Some(iced::widget::stack![
        mouse_area(container(Space::new()).width(Length::Fill).height(Length::Fill).style(fill(Color::from_rgba8(15, 23, 42, 0.45)))).on_press(Msg::Ignore),
        container(card).center(Length::Fill),
    ].into())
}
