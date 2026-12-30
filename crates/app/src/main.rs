//! OpenDeck (bản Rust): mở bộ slide HTML, xem ghi chú, trình chiếu hai màn hình.
//! Giao diện gốc bằng Iced; slide hiển thị trong webview của hệ điều hành (wry).
// Windows: bản phát hành không mở cửa sổ dòng lệnh kèm app
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod aictl;
mod app;
mod clonemode;
mod diag;
mod formsctl;
mod i18nctl;
mod jobs;
mod layout;
mod library;
mod monitors;
mod prefs;
mod remotectl;
mod sharectl;
mod slidectl;
mod cloudctl;
mod mauctl;
mod khoctl;
mod ui;
mod videoctl;
mod web;

use app::App;

fn theme(_: &App, _: iced::window::Id) -> iced::Theme {
    iced::Theme::custom("OpenDeck", iced::theme::Palette {
        background: iced::Color::WHITE,
        text: ui::style::INK,
        primary: ui::style::BLUE,
        success: ui::style::P_OK,
        warning: ui::style::rgb(0xf5a623),
        danger: ui::style::RED,
    })
}

fn title(a: &App, id: iced::window::Id) -> String {
    if a.showing.as_ref().is_some_and(|s| s.audience == id) { return "OpenDeck — Màn chiếu".into() }
    match &a.deck { Some(d) if !d.title.is_empty() => format!("{} — OpenDeck", d.title), _ => "OpenDeck".into() }
}

fn main() -> iced::Result {
    let mut d = iced::daemon(App::boot, App::update, ui::view).default_font(ui::style::UI);
    for f in ui::style::FONTS { d = d.font(f); }
    d.title(title)
        .theme(theme)
        .subscription(App::subscription)
        .run()
}
