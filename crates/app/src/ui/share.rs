//! Hộp "Chia sẻ": link xem cố định trên máy chủ phòng, quyền xem, QR, mã nhúng, thống kê.

use super::style::*;
use crate::app::{App, Msg};
use crate::sharectl::{dur, Sh, Ttl};
use iced::widget::{button, checkbox, column, container, mouse_area, pick_list, row, svg, text, text_input, Column, Space};
use iced::{Alignment, Border, Color, Element, Length};

pub(super) fn b<'a>(t: &'a str, pri: bool, m: Option<Msg>) -> Element<'a, Msg> {
    let w = button(text(t).size(13.5).font(SEMI)).padding([9, 14]).style(move |_, s| {
        let p = pal();
        let hov = matches!(s, button::Status::Hovered);
        let dis = matches!(s, button::Status::Disabled);
        let (bg, fg, line) = if pri { (if hov { p.acc2 } else { p.acc }, p.on_acc, p.acc) } else { (if hov { p.hov } else { p.surface }, p.ink, p.line2) };
        let plain = dis || line == p.line2; // nút phụ và nút đang tắt: nền xám nhạt, không viền
        button::Style { background: Some(if plain { tint(if matches!(s, button::Status::Hovered) { 0.11 } else { 0.06 }) } else { bg }.into()), text_color: if dis { p.muted2 } else { fg }, border: Border { color: line, width: if plain { 0.0 } else { 1.0 }, radius: 9.0.into() }, ..Default::default() }
    });
    match m { Some(m) => w.on_press(m).into(), None => w.into() }
}

pub(super) fn danger<'a>(t: &'a str, m: Option<Msg>) -> Element<'a, Msg> {
    let w = button(text(t).size(13.5).font(SEMI)).padding([9, 14]).style(|_, s| {
        let p = pal();
        button::Style {
            background: Some(if matches!(s, button::Status::Hovered) { p.danger_line } else { p.danger_bg }.into()), text_color: p.danger,
            border: Border { color: p.danger_line, width: 0.0, radius: 9.0.into() }, ..Default::default()
        }
    });
    match m { Some(m) => w.on_press(m).into(), None => w.into() }
}

pub(super) fn label<'a>(t: &'a str) -> Element<'a, Msg> { text(t).size(12).font(BOLD).color(pal().muted).into() }

pub(super) fn note<'a>(t: String, c: Color, bg: Color) -> Element<'a, Msg> {
    container(text(t).size(13).color(c)).padding([9, 12]).width(Length::Fill).style(panel(bg, 9.0, None)).into()
}

pub(super) fn card<'a>(e: impl Into<Element<'a, Msg>>) -> Element<'a, Msg> {
    let p = pal();
    container(e).padding(14).width(Length::Fill).style(panel(p.surface2, 12.0, Some(p.line))).into()
}

/// Thiết lập máy chủ khi chưa có.
fn server_box(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let s = &a.share;
    card(column![
        text("Máy chủ phòng").size(14).font(SEMI).color(p.ink),
        text("Link chia sẻ nằm trên máy chủ phòng OpenDeck của bạn (opendeck-relay), mở được cả khi máy này tắt.").size(12.5).color(p.muted),
        text_input("https://phong.congty.vn", &s.server).on_input(|v| Msg::Share(Sh::Server(v))).padding([9, 12]).size(13.5).style(input),
        text_input("Token quản trị", &s.token).secure(true).on_input(|v| Msg::Share(Sh::Token(v))).on_submit(Msg::Share(Sh::SaveServer)).padding([9, 12]).size(13.5).style(input),
        container(b("Lưu máy chủ", false, (!s.server.trim().is_empty() && !s.token.trim().is_empty()).then_some(Msg::Share(Sh::SaveServer)))).width(Length::Fill).align_x(Alignment::End),
    ].spacing(8))
}

fn stats<'a>(a: &'a App, i: &'a remote::relay::ShareInfo) -> Element<'a, Msg> {
    let p = pal();
    let st = &i.stats;
    let num = |n: String, l: &'a str| column![text(n).size(22).font(BOLD).color(p.ink), text(l).size(12).color(p.muted)].spacing(0).width(Length::Fill);
    let web = i.kind == "web";
    let total: u64 = if web { st.section_ms.values().sum() } else { st.slide_ms.iter().sum() };
    let mut c = column![
        row![label("THỐNG KÊ"), Space::new().width(Length::Fill),
            button(text("Làm mới").size(12.5).color(p.blue)).padding([2, 4]).style(|_, _| button::Style::default()).on_press(Msg::Share(Sh::Refresh))].align_y(Alignment::Center),
        row![num(st.opens.to_string(), "lượt mở"), num(st.visitors.to_string(), "người xem"), num(dur(total), "tổng thời gian xem")].spacing(10),
    ].spacing(10);
    // các dòng (tên, mili giây): trang web theo mục của bản hiện tại, mục đã xoá gộp một dòng
    let lines: Vec<(String, u64)> = if web {
        let mut v: Vec<(String, u64)> = a.share.sections.iter().enumerate()
            .map(|(k, (id, t))| (format!("{}. {}", k + 1, if t.is_empty() { id.as_str() } else { t.as_str() }), st.section_ms.get(id).copied().unwrap_or(0))).collect();
        let gone: u64 = st.section_ms.iter().filter(|(id, _)| !a.share.sections.iter().any(|(x, _)| x == *id)).map(|(_, m)| *m).sum();
        if gone > 0 { v.push(("Mục đã xoá".into(), gone)) }
        v
    } else {
        let titles: Vec<String> = a.deck.as_ref().map(|d| d.slides.iter().map(|s| s.title.clone()).collect()).unwrap_or_default();
        st.slide_ms.iter().enumerate().map(|(k, ms)| (format!("{}. {}", k + 1, titles.get(k).filter(|t| !t.is_empty()).cloned().unwrap_or_else(|| format!("Slide {}", k + 1))), *ms)).collect()
    };
    let max = lines.iter().map(|l| l.1).max().unwrap_or(0).max(1);
    if total > 0 {
        let mut bars = Column::new().spacing(5);
        for (name, ms) in lines.iter().filter(|(_, m)| *m > 0) {
            let w = (*ms as f32 / max as f32).max(0.02);
            bars = bars.push(row![
                text(name.clone()).size(12.5).color(p.ink).width(Length::FillPortion(5)),
                container(row![
                    container(Space::new()).width(Length::FillPortion((w * 1000.0) as u16)).height(8).style(panel(p.blue, 4.0, None)),
                    Space::new().width(Length::FillPortion(((1.0 - w) * 1000.0).max(1.0) as u16)),
                ]).width(Length::FillPortion(4)),
                text(dur(*ms)).size(12).color(p.muted).width(96).align_x(Alignment::End),
            ].spacing(8).align_y(Alignment::Center));
        }
        c = c.push(bars);
    } else {
        c = c.push(text("Chưa có ai xem.").size(12.5).color(p.muted));
    }
    card(c)
}

fn linked<'a>(a: &'a App, i: &'a remote::relay::ShareInfo) -> Element<'a, Msg> {
    let p = pal();
    let s = &a.share;
    let busy = s.busy.is_some();
    let act = |m: Msg| (!busy).then_some(m);
    let status: Element<Msg> = if !i.enabled { note("Link đã thu hồi: người xem thấy trang “Link đã bị thu hồi”.".into(), p.danger, p.danger_bg) }
        else if !i.active { note("Link đã hết hạn.".into(), p.danger, p.danger_bg) }
        else { note(format!("Đang mở · phiên bản {} · {}", i.version, size(i.bytes)), p.ok, p.ok_bg) };
    let qr = remote::qr_svg(&i.url);
    let link_row = row![
        container(text(i.url.clone()).size(13.5).color(p.ink)).padding([9, 12]).width(Length::Fill).style(panel(p.surface, 9.0, Some(p.line2))),
        b("Chép link", true, Some(Msg::Share(Sh::Copy(i.url.clone())))),
        b("Mở", false, Some(Msg::Share(Sh::OpenUrl))),
    ].spacing(8).align_y(Alignment::Center);
    let ttl_now = match i.expires_ms { None => Ttl::Never, Some(_) => s.ttl() };
    let perms = column![
        label("QUYỀN XEM"),
        checkbox(i.download).label(if i.kind == "web" { "Cho người xem tải trang web (một file HTML)" } else { "Cho người xem tải bộ slide (file HTML, không kèm ghi chú)" }).on_toggle_maybe((!busy).then_some(|v| Msg::Share(Sh::Download(v)))).size(16).text_size(13.5),
        row![text("Hạn dùng").size(13.5).color(p.ink).width(90), pick_list(Ttl::ALL, Some(ttl_now), |t| Msg::Share(Sh::Ttl(t))).text_size(13.5).padding([6, 10]).menu_style(menu_style).style(pick_style),
            text(i.expires_ms.map(|e| format!("hết hạn {}", fmt_time(e))).unwrap_or_default()).size(12.5).color(p.muted)].spacing(8).align_y(Alignment::Center),
        row![text("Mật khẩu").size(13.5).color(p.ink).width(90),
            text_input(if i.has_password { "Đã đặt — nhập để đổi" } else { "Không có" }, &s.pass).secure(true).on_input(|v| Msg::Share(Sh::Pass(v))).on_submit(Msg::Share(Sh::SetPass)).padding([7, 10]).size(13.5).width(Length::Fill).style(input),
            b("Đặt", false, act(Msg::Share(Sh::SetPass)).filter(|_| !s.pass.trim().is_empty())),
            b("Bỏ", false, act(Msg::Share(Sh::ClearPass)).filter(|_| i.has_password)),
        ].spacing(8).align_y(Alignment::Center),
    ].spacing(10);
    let left = column![link_row, status, perms].spacing(12).width(Length::Fill);
    let right = column![
        container(svg(svg::Handle::from_memory(qr.into_bytes())).width(132).height(132)).padding(6).style(panel(Color::WHITE, 10.0, Some(p.line))),
        text("Quét để xem trên điện thoại").size(11.5).color(p.muted),
    ].spacing(6).align_x(Alignment::Center);
    column![
        card(row![left, right].spacing(16)),
        stats(a, i),
        card(column![
            label("NHÚNG VÀO TRANG WEB"),
            row![container(text(i.embed.clone()).size(12).font(iced::Font::MONOSPACE).color(p.muted)).padding([8, 10]).width(Length::Fill).style(panel(p.surface, 8.0, Some(p.line2))),
                b("Chép mã", false, Some(Msg::Share(Sh::Copy(i.embed.clone()))))].spacing(8).align_y(Alignment::Center),
        ].spacing(8)),
        row![
            b("Cập nhật nội dung", true, act(Msg::Share(Sh::Republish))),
            text("Đăng lại bản sửa mới nhất, giữ nguyên link và thống kê.").size(12.5).color(p.muted).width(Length::Fill),
            if i.enabled { danger("Thu hồi link", act(Msg::Share(Sh::Enabled(false)))) } else { b("Mở lại link", false, act(Msg::Share(Sh::Enabled(true)))) },
            danger("Gỡ hẳn", act(Msg::Share(Sh::Delete))),
        ].spacing(8).align_y(Alignment::Center),
    ].spacing(12).into()
}

pub(super) fn size(b: u64) -> String {
    if b >= 1_048_576 { format!("{:.1} MB", b as f64 / 1_048_576.0) } else { format!("{} KB", b.div_ceil(1024)) }
}

fn fmt_time(ms: i64) -> String {
    let left = ms - crate::remotectl::now_ms();
    if left <= 0 { return "rồi".into() }
    let h = left / 3_600_000;
    if h >= 48 { format!("sau {} ngày", h / 24) } else if h >= 1 { format!("sau {h} giờ") } else { format!("sau {} phút", (left / 60_000).max(1)) }
}

fn fresh(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let s = &a.share;
    let busy = s.busy.is_some();
    let n = a.deck.as_ref().map(|d| d.slides.len()).unwrap_or(0);
    let web = a.deck.as_ref().is_some_and(|d| d.is_web());
    let (head, desc, dl) = if web {
        ("Tạo link xem trang web", format!("Người có link mở được trang web ({n} mục) trên trình duyệt, trang tự co giãn theo điện thoại hay máy tính. Chỉ bạn sửa được: sửa xong bấm Cập nhật nội dung, link giữ nguyên."), "Cho người xem tải trang web")
    } else {
        ("Tạo link xem bộ slide", format!("Người có link xem được {n} slide trên trình duyệt (máy tính hay điện thoại), không cần cài gì. Ghi chú diễn giả không được gửi đi."), "Cho người xem tải bộ slide")
    };
    card(column![
        text(head).size(15).font(SEMI).color(p.ink),
        text(desc).size(13).color(p.muted),
        checkbox(s.download).label(dl).on_toggle(|v| Msg::Share(Sh::Download(v))).size(16).text_size(13.5),
        row![text("Hạn dùng").size(13.5).color(p.ink).width(90), pick_list(Ttl::ALL, Some(s.ttl()), |t| Msg::Share(Sh::Ttl(t))).text_size(13.5).padding([6, 10]).menu_style(menu_style).style(pick_style)].spacing(8).align_y(Alignment::Center),
        row![text("Mật khẩu").size(13.5).color(p.ink).width(90),
            text_input("Không bắt buộc", &s.pass).secure(true).on_input(|v| Msg::Share(Sh::Pass(v))).padding([7, 10]).size(13.5).width(Length::Fill).style(input)].spacing(8).align_y(Alignment::Center),
        container(b("Tạo link", true, (!busy).then_some(Msg::Share(Sh::Create)))).width(Length::Fill).align_x(Alignment::End),
    ].spacing(10))
}

/// Nút rộng hết cột.
fn wide<'a>(t: &'a str, style: fn(&iced::Theme, button::Status) -> button::Style, m: Option<Msg>) -> Element<'a, Msg> {
    button(container(text(t).size(13).font(SEMI).wrapping(iced::widget::text::Wrapping::None)).center_x(Length::Fill)).width(Length::Fill).padding([9, 8]).style(style).on_press_maybe(m).into()
}

/// Tab Chia sẻ ở cột trái màn sửa.
pub fn tab(a: &App) -> Element<'_, Msg> {
    let p = pal();
    let s = &a.share;
    let busy = s.busy.is_some();
    let act = |m: Msg| (!busy).then_some(m);
    let web = a.deck.as_ref().is_some_and(|d| d.is_web());
    let hint = |t: String| text(t).size(12.5).color(p.muted);
    let mut c = Column::new().spacing(12).padding(iced::Padding { top: 12.0, right: 12.0, bottom: 16.0, left: 16.0 });
    c = c.push(text("Chia sẻ").size(15).font(SEMI).color(p.ink));
    if let Some(e) = &s.err { c = c.push(note(e.clone(), p.danger, p.danger_bg)) }
    let pass = |has: bool| text_input(if has { "Đã đặt, nhập để đổi" } else { "Không bắt buộc" }, &s.pass).secure(true).on_input(|v| Msg::Share(Sh::Pass(v))).padding([8, 10]).size(13).style(input);
    let ttl = |now: Ttl| pick_list(Ttl::ALL, Some(now), |t| Msg::Share(Sh::Ttl(t))).width(Length::Fill).text_size(13).padding([8, 10]).menu_style(menu_style).style(pick_style);
    let field = |t: &'static str, e: Element<'static, Msg>| column![text(t).size(12.5).font(MEDIUM).color(p.muted), e].spacing(5);
    let dl = if web { "Cho tải trang web" } else { "Cho tải bộ slide" };
    match (&s.info, a.share_ref().is_some()) {
        (Some(i), _) => {
            let (t, fg, bg) = if !i.enabled { ("Link đã thu hồi".to_string(), p.danger, p.danger_bg) } else if !i.active { ("Link đã hết hạn".into(), p.danger, p.danger_bg) } else { (format!("Đang mở · bản {}", i.version), p.ok, p.ok_bg) };
            c = c.push(note(t, fg, bg));
            c = c.push(container(container(svg(svg::Handle::from_memory(remote::qr_svg(&i.url).into_bytes())).width(120).height(120)).padding(6).style(panel(Color::WHITE, 10.0, None))).center_x(Length::Fill));
            c = c.push(container(text(i.url.clone()).size(12.5).color(p.ink).wrapping(iced::widget::text::Wrapping::Glyph)).padding([8, 10]).width(Length::Fill).style(panel(tint(0.055), 8.0, None)));
            c = c.push(wide("Chép link", ink_pill, Some(Msg::Share(Sh::Copy(i.url.clone())))));
            c = c.push(row![wide("Mở", outline, Some(Msg::Share(Sh::OpenUrl))), wide("Mã nhúng", outline, Some(Msg::Share(Sh::Copy(i.embed.clone()))))].spacing(6));
            c = c.push(column![wide("Cập nhật nội dung", outline, act(Msg::Share(Sh::Republish))), hint("Đăng bản mới nhất, link giữ nguyên.".into())].spacing(5));
            c = c.push(checkbox(i.download).label(dl).on_toggle_maybe((!busy).then_some(|v| Msg::Share(Sh::Download(v)))).size(16).text_size(13));
            c = c.push(field("Hạn dùng", ttl(match i.expires_ms { None => Ttl::Never, Some(_) => s.ttl() }).into()));
            if let Some(e) = i.expires_ms { c = c.push(hint(format!("Hết hạn {}", fmt_time(e)))) }
            c = c.push(column![text("Mật khẩu").size(12.5).font(MEDIUM).color(p.muted), pass(i.has_password).on_submit(Msg::Share(Sh::SetPass))].spacing(5));
            if !s.pass.trim().is_empty() { c = c.push(wide("Đặt mật khẩu", outline, act(Msg::Share(Sh::SetPass)))) } else if i.has_password { c = c.push(wide("Bỏ mật khẩu", outline, act(Msg::Share(Sh::ClearPass)))) }
            let st = &i.stats;
            let total: u64 = if i.kind == "web" { st.section_ms.values().sum() } else { st.slide_ms.iter().sum() };
            let line = |k: &'static str, v: String| row![text(k).size(13).color(p.muted).width(Length::Fill), text(v).size(13).font(SEMI).color(p.ink)];
            c = c.push(column![
                row![text("Lượt xem").size(13).font(SEMI).color(p.ink).width(Length::Fill), button(text("Làm mới").size(12.5)).padding([2, 4]).style(flat_muted).on_press_maybe(act(Msg::Share(Sh::Refresh)))].align_y(Alignment::Center),
                line("Lượt mở", st.opens.to_string()), line("Người xem", st.visitors.to_string()), line("Tổng thời gian", dur(total)),
            ].spacing(5));
            c = c.push(column![
                if i.enabled { wide("Thu hồi link", outline, act(Msg::Share(Sh::Enabled(false)))) } else { wide("Mở lại link", outline, act(Msg::Share(Sh::Enabled(true)))) },
                container(danger("Gỡ hẳn link", act(Msg::Share(Sh::Delete)))).center_x(Length::Fill),
            ].spacing(6));
        }
        (None, true) if busy => c = c.push(hint("Đang tải thông tin link…".into())),
        (None, true) => {
            c = c.push(hint("Không đọc được link đã tạo. Kiểm tra mạng rồi thử lại.".into()));
            c = c.push(wide("Làm mới", outline, Some(Msg::Share(Sh::Refresh)))).push(container(danger("Quên link này", Some(Msg::Share(Sh::Deleted(Ok(())))))).center_x(Length::Fill));
        }
        (None, false) => {
            c = c.push(hint(format!("Ai có link đều xem được {} trên trình duyệt, kể cả khi app đã tắt.{}", if web { "trang web" } else { "bộ slide" }, if web { "" } else { " Ghi chú của bạn không được gửi đi." })));
            if a.share_cred().is_none() {
                c = c.push(wide("Đăng nhập để tạo link", ink_pill, Some(Msg::Cloud(crate::cloudctl::Cl::LoginOpen(crate::cloudctl::After::Share)))));
                c = c.push(button(text(if s.advanced { "Ẩn nâng cao" } else { "Dùng máy chủ riêng" }).size(12.5)).padding([2, 0]).style(flat_muted).on_press(Msg::Share(Sh::Advanced)));
                if s.advanced { c = c.push(server_box(a)) }
            } else {
                c = c.push(checkbox(s.download).label(dl).on_toggle(|v| Msg::Share(Sh::Download(v))).size(16).text_size(13));
                c = c.push(field("Hạn dùng", ttl(s.ttl()).into()));
                c = c.push(column![text("Mật khẩu").size(12.5).font(MEDIUM).color(p.muted), pass(false)].spacing(5));
                c = c.push(wide(if busy { "Đang tạo link…" } else { "Tạo link" }, ink_pill, act(Msg::Share(Sh::Create))));
            }
        }
    }
    crate::ui::style::scroll(c).height(Length::Fill).into()
}

pub fn layer(a: &App) -> Option<Element<'_, Msg>> {
    let p = pal();
    let s = &a.share;
    if !s.open { return None }
    let has_ref = a.share_ref().is_some();
    let what = if a.deck.as_ref().is_some_and(|d| d.is_web()) { "trang web" } else { "bộ slide" };
    let mut top_sub = format!("Gửi link để người khác xem {what}, kể cả khi app đã tắt.");
    if let Some(busy) = s.busy { top_sub = busy.to_string() }
    let top = row![
        column![text("Chia sẻ").size(21).font(BOLD).color(p.ink), text(top_sub).size(13.5).color(p.muted)].spacing(4).width(Length::Fill),
        button(text("×").size(22).color(p.muted)).padding([0, 10]).style(flat).on_press(Msg::Share(Sh::Close)),
    ].spacing(16);
    let mut body = column![top].spacing(14);
    if let Some(e) = &s.err { body = body.push(note(e.clone(), p.danger, p.danger_bg)) }
    let need_server = a.share_cred().is_none();
    match (&s.info, has_ref) {
        (Some(i), _) => body = body.push(linked(a, i)),
        (None, true) => body = body.push(card(text(if s.busy.is_some() { "Đang tải thông tin link…" } else { "Không đọc được link đã tạo. Kiểm tra máy chủ rồi bấm Làm mới." }).size(13.5).color(p.muted))),
        (None, false) => {
            if need_server {
                body = body.push(card(row![
                    column![text("Đăng nhập để tạo link").size(14.5).font(SEMI).color(p.ink),
                        text("Link chia sẻ nằm trên máy chủ OpenDeck của nhóm và gắn với tài khoản của bạn.").size(12.5).color(p.muted)].spacing(2).width(Length::Fill),
                    b("Đăng nhập", true, Some(Msg::Cloud(crate::cloudctl::Cl::LoginOpen(crate::cloudctl::After::Share)))),
                ].spacing(12).align_y(Alignment::Center)));
                body = body.push(button(text(if s.advanced { "Ẩn tuỳ chọn nâng cao" } else { "Nâng cao: dùng token quản trị máy chủ" }).size(12.5).color(p.muted)).padding([2, 2]).style(|_, _| button::Style::default()).on_press(Msg::Share(Sh::Advanced)));
                if s.advanced { body = body.push(server_box(a)) }
            } else {
                body = body.push(fresh(a));
            }
        }
    }
    if s.info.is_none() && has_ref && s.busy.is_none() {
        body = body.push(row![b("Làm mới", false, Some(Msg::Share(Sh::Refresh))), danger("Quên link này", Some(Msg::Share(Sh::Deleted(Ok(())))))].spacing(8));
    }
    let w = (a.size.width * 0.94).min(720.0);
    let card = container(crate::ui::style::scroll(container(body).padding(24)).height(Length::Shrink)).width(w).max_height(a.size.height * 0.92).style(pop(p.surface, p.line));
    Some(iced::widget::stack![
        mouse_area(container(Space::new()).width(Length::Fill).height(Length::Fill).style(fill(p.scrim))).on_press(Msg::Ignore),
        container(card).center(Length::Fill),
    ].into())
}
