//! Slide tương tác (od.js) khi trình chiếu: chuyển trạng thái giữa màn người trình bày và màn chiếu,
//! và nhận sự kiện slide gửi lên (`od.send`). Giao thức: docs/superpowers/specs/2026-12-15-slide-tuong-tac-design.md.

use crate::app::{App, Msg};
use crate::web::{self, Slot};
use iced::Task;
use serde_json::Value;

/// Màn nhận bản sao trạng thái khi `from` đổi (chỉ hai màn đang chạy slide thật).
pub fn mirror_of(from: Slot) -> Option<Slot> {
    match from {
        Slot::Cur => Some(Slot::Audience),
        Slot::Audience => Some(Slot::Cur),
        _ => None,
    }
}

/// Sự kiện slide gửi lên bằng `od.send(name, data)`.
#[derive(Debug, Clone, PartialEq)]
pub struct SlideEvent {
    pub file: String,
    pub name: String,
    pub data: Value,
}

impl SlideEvent {
    pub fn parse(v: &Value) -> Option<SlideEvent> {
        let name = v["name"].as_str().filter(|n| !n.is_empty() && n.len() <= 64)?.to_string();
        Some(SlideEvent { file: v["file"].as_str().unwrap_or_default().to_string(), name, data: v["data"].clone() })
    }
}

impl App {
    /// `od.state.set` ở một màn → gửi sang màn kia.
    pub(crate) fn slide_state(&mut self, from: Slot, v: &Value) -> Task<Msg> {
        let (Some(to), Some(s)) = (mirror_of(from), self.showing.as_ref()) else { return Task::none() };
        let (Some(file), Some(key)) = (v["file"].as_str(), v["key"].as_str()) else { return Task::none() };
        let js = web::call("slide_state", &[file.into(), key.into(), v["value"].to_string().into()]);
        let win = if to == Slot::Audience { s.audience } else { self.main };
        web::with(win, to, Msg::Ignore, move |w| { let _ = w.evaluate_script(&js); })
    }

    /// Thao tác ở màn người trình bày trên slide game (kiểu full) → phát lại ở màn chiếu, nơi game chạy.
    pub(crate) fn slide_input(&mut self, from: Slot, v: &Value) -> Task<Msg> {
        let Some(s) = self.showing.as_ref().filter(|_| from == Slot::Cur) else { return Task::none() };
        let (Some(file), true) = (v["file"].as_str(), v["ev"].is_object()) else { return Task::none() };
        let js = web::call("slide_input", &[file.into(), v["ev"].to_string().into()]);
        web::with(s.audience, Slot::Audience, Msg::Ignore, move |w| { let _ = w.evaluate_script(&js); })
    }

    /// Sự kiện từ slide (màn nào người dùng đang thao tác thì màn đó gửi; slide chỉ nên gửi khi chính
    /// người dùng làm, không gửi khi nhận trạng thái từ màn kia). Đây là chỗ nối điện thoại (remote)
    /// và lưu kết quả về sau.
    pub(crate) fn slide_event(&mut self, from: Slot, v: &Value) -> Task<Msg> {
        if mirror_of(from).is_none() || self.showing.is_none() { return Task::none() }
        let Some(ev) = SlideEvent::parse(v) else { return Task::none() };
        if std::env::var_os("OPENDECK_SELFTEST").is_some() { println!("MARK slide-event {} {}", ev.name, ev.data) }
        Task::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn mirrors_between_presenter_and_audience() {
        assert_eq!(mirror_of(Slot::Cur), Some(Slot::Audience));
        assert_eq!(mirror_of(Slot::Audience), Some(Slot::Cur));
        assert_eq!(mirror_of(Slot::Next), None);
        assert_eq!(mirror_of(Slot::Preview), None);
    }

    #[test]
    fn parses_event() {
        let e = SlideEvent::parse(&json!({"kind":"slide-event","file":"slides/game.html","name":"score","data":{"p":3}})).unwrap();
        assert_eq!((e.file.as_str(), e.name.as_str(), e.data["p"].as_i64()), ("slides/game.html", "score", Some(3)));
        assert!(SlideEvent::parse(&json!({"name":""})).is_none());
        assert!(SlideEvent::parse(&json!({"name":"x".repeat(65)})).is_none());
    }
}
