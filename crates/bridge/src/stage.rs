//! "Sân khấu" chiếu slide (thay `slideview.js` của bản Electron), chạy trong trang
//! `deck://localhost/__od/stage.html`. Hai iframe luân phiên: khung trước đang hiện, khung sau
//! tải sẵn slide kế tiếp nên bấm tiếp là đổi ngay. Co giãn giữ tỉ lệ, chuyển cảnh, bước hiện dần.
//!
//! App điều khiển qua các hàm xuất cho JS (`show`, `prefetch`, `set_step`, `replay`, `clear`),
//! gọi bằng `evaluate_script("__od.show(...)")`. Sân khấu báo về app qua `window.ipc.postMessage`:
//! `{"kind":"stage-ready"}`, `{"kind":"steps","n"}`, `{"kind":"nav","delta"}`, `{"kind":"key",..}`,
//! `{"kind":"click","button"}`, `{"kind":"dblclick"}`, `{"kind":"shown","file","ms"}`.
//! Lớp phủ (QR, cảm xúc, bình chọn, laser, bút vẽ) nằm ở `overlay.rs`.
//!
//! Slide tương tác (nhúng `assets/od.js`, xem crate `deck::od`) báo kiểu tương tác bằng `{deck:"mode"}`.
//! Kiểu `zones`/`full` ở màn người trình bày và màn chiếu: lớp `#cover` cho chuột đi xuyên xuống slide,
//! slide tự báo bấm / phím / chuyển slide (tin có `od`). Tin cũ không có `od` từ slide tương tác bị bỏ qua
//! (deck.js cũ vẫn gửi `nav` khi gặp phím mũi tên, game không muốn thế).
//! Báo thêm về app: `{"kind":"goto","slide"}`, `{"kind":"slide-state","file","key","value"}`,
//! `{"kind":"slide-event","file","name","data"}`. App gửi trạng thái từ màn kia qua `slide_state(...)`.

use std::cell::RefCell;
use std::collections::HashMap;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Document, HtmlElement, HtmlIFrameElement, KeyboardEvent, MessageEvent, MouseEvent, Window};

/// Tuỳ chọn đọc từ query của stage.html.
#[derive(Debug, Clone, PartialEq)]
pub struct StageOpts {
    pub w: f64,
    pub h: f64,
    /// `final`: hiện trạng thái cuối (ô "tiếp theo"), không chạy hiệu ứng
    pub final_state: bool,
    /// có chuyển cảnh hay không (ô "tiếp theo" thì không)
    pub fade: bool,
    /// đóng băng slide 3,5 giây sau khi hiện (đỡ tốn máy)
    pub freeze: bool,
    /// thời lượng hiện dần mặc định (giây) của chuyển cảnh mờ
    pub fade_s: f64,
    /// khoảng chừa quanh slide (px, để thấy bóng đổ)
    pub pad: f64,
    /// kiểu trình bày: home | presenter | next | audience (lớp CSS của body)
    pub look: String,
}

impl Default for StageOpts {
    fn default() -> Self { StageOpts { w: 1920.0, h: 1080.0, final_state: false, fade: true, freeze: false, fade_s: 0.35, pad: 0.0, look: "audience".into() } }
}

pub fn parse_opts(q: &str) -> StageOpts {
    let mut o = StageOpts::default();
    for kv in q.trim_start_matches('?').split('&') {
        let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
        match k {
            "w" => if let Ok(x) = v.parse::<f64>() { if x > 0.0 { o.w = x } },
            "h" => if let Ok(x) = v.parse::<f64>() { if x > 0.0 { o.h = x } },
            "mode" => o.final_state = v == "final",
            "fade" => o.fade = v != "0",
            "freeze" => o.freeze = v == "1",
            "pad" => if let Ok(x) = v.parse::<f64>() { o.pad = x.clamp(0.0, 200.0) },
            "look" => if matches!(v, "home" | "presenter" | "next" | "audience") { o.look = v.to_string() },
            "fadems" => if let Ok(x) = v.parse::<f64>() { o.fade_s = (x / 1000.0).clamp(0.0, 5.0) },
            _ => {}
        }
    }
    o
}

/// Kiểu chuyển cảnh có hoạt cảnh riêng: (khung mới, khung cũ), mỗi bên là danh sách keyframe CSS.
pub fn moves(kind: &str) -> Option<([&'static [(&'static str, &'static str)]; 2], [&'static [(&'static str, &'static str)]; 2])> {
    Some(match kind {
        "fade-black" => ([&[("opacity", "0"), ("filter", "brightness(0)")], &[("opacity", "1"), ("filter", "brightness(1)")]],
                         [&[("filter", "brightness(1)"), ("opacity", "1")], &[("filter", "brightness(0)"), ("opacity", "0")]]),
        "slide" => ([&[("transform", "translateX(100%)")], &[("transform", "none")]],
                    [&[("transform", "none")], &[("transform", "translateX(-30%)"), ("opacity", "0")]]),
        "slide-right" => ([&[("transform", "translateX(-100%)")], &[("transform", "none")]],
                          [&[("transform", "none")], &[("transform", "translateX(30%)"), ("opacity", "0")]]),
        "slide-up" => ([&[("transform", "translateY(100%)")], &[("transform", "none")]],
                       [&[("transform", "none")], &[("transform", "translateY(-25%)"), ("opacity", "0")]]),
        "slide-down" => ([&[("transform", "translateY(-100%)")], &[("transform", "none")]],
                         [&[("transform", "none")], &[("transform", "translateY(25%)"), ("opacity", "0")]]),
        "push" => ([&[("transform", "translateY(100%)")], &[("transform", "none")]],
                   [&[("transform", "none")], &[("transform", "translateY(-40%) scale(.94)"), ("opacity", ".4")]]),
        "push-left" => ([&[("transform", "translateX(100%)")], &[("transform", "none")]],
                        [&[("transform", "none")], &[("transform", "translateX(-100%)")]]),
        "cover" => ([&[("transform", "translateX(100%)")], &[("transform", "none")]],
                    [&[("transform", "none"), ("filter", "brightness(1)")], &[("transform", "scale(.94)"), ("filter", "brightness(.72)")]]),
        "zoom" => ([&[("transform", "scale(1.12)"), ("opacity", "0")], &[("transform", "none"), ("opacity", "1")]],
                   [&[("opacity", "1")], &[("opacity", "0")]]),
        "zoom-in" => ([&[("transform", "scale(.82)"), ("opacity", "0")], &[("transform", "none"), ("opacity", "1")]],
                      [&[("transform", "none"), ("opacity", "1")], &[("transform", "scale(1.14)"), ("opacity", "0")]]),
        "blur" => ([&[("filter", "blur(22px)"), ("transform", "scale(1.03)"), ("opacity", "0")], &[("filter", "blur(0px)"), ("transform", "none"), ("opacity", "1")]],
                   [&[("filter", "blur(0px)"), ("opacity", "1")], &[("filter", "blur(14px)"), ("opacity", "0")]]),
        "wipe" => ([&[("clipPath", "polygon(0 0,0 0,-25% 100%,-25% 100%)")], &[("clipPath", "polygon(0 0,125% 0,100% 100%,-25% 100%)")]],
                   [&[("transform", "none")], &[("transform", "scale(1.06)")]]),
        "wipe-right" => ([&[("clipPath", "inset(0 100% 0 0)")], &[("clipPath", "inset(0 0 0 0)")]],
                         [&[("transform", "none"), ("opacity", "1")], &[("transform", "scale(1.03)"), ("opacity", ".85")]]),
        "wipe-up" => ([&[("clipPath", "inset(100% 0 0 0)")], &[("clipPath", "inset(0 0 0 0)")]],
                      [&[("transform", "none"), ("opacity", "1")], &[("transform", "translateY(-4%)"), ("opacity", ".85")]]),
        "iris" => ([&[("clipPath", "circle(0% at 50% 50%)")], &[("clipPath", "circle(75% at 50% 50%)")]],
                   [&[("transform", "none")], &[("transform", "scale(.96)")]]),
        "curtain" => ([&[("clipPath", "inset(0 50% 0 50%)")], &[("clipPath", "inset(0 0 0 0)")]],
                      [&[("transform", "none"), ("opacity", "1")], &[("transform", "scale(.97)"), ("opacity", ".7")]]),
        "flip-x" => ([&[("transform", "perspective(1600px) rotateY(75deg) scale(.92)"), ("opacity", "0")], &[("transform", "perspective(1600px) rotateY(0deg) scale(1)"), ("opacity", "1")]],
                     [&[("transform", "perspective(1600px) rotateY(0deg)"), ("opacity", "1")], &[("transform", "perspective(1600px) rotateY(-65deg) scale(.92)"), ("opacity", "0")]]),
        "cube" => ([&[("transform", "perspective(1800px) translateX(48%) rotateY(55deg) scale(.9)"), ("opacity", ".2")], &[("transform", "perspective(1800px) translateX(0) rotateY(0deg) scale(1)"), ("opacity", "1")]],
                   [&[("transform", "perspective(1800px) translateX(0) rotateY(0deg) scale(1)"), ("opacity", "1")], &[("transform", "perspective(1800px) translateX(-48%) rotateY(-55deg) scale(.9)"), ("opacity", "0")]]),
        _ => return None,
    })
}

/// Thời lượng chuyển cảnh (ms): `dur` giây nếu có, không thì 0,7 s cho kiểu có hoạt cảnh, mờ dần theo mặc định.
pub fn transition_ms(kind: &str, dur: f64, fade: bool, fade_s: f64) -> u32 {
    if !fade || kind == "none" { return 0 }
    let s = if dur > 0.0 { dur.min(5.0) } else if moves(kind).is_some() { 0.7 } else { fade_s };
    (s * 1000.0).round() as u32
}

/// Phép biến đổi co giãn sân khấu W×H vào khung cw×ch, căn giữa.
pub fn fit_transform(w: f64, h: f64, cw: f64, ch: f64) -> String {
    let s = (cw / w).min(ch / h);
    format!("translate({}px, {}px) scale({})", (cw - w * s) / 2.0, (ch - h * s) / 2.0, s)
}

// ---------------------------------------------------------------- phần chạy trong trình duyệt

#[derive(Default)]
struct Frame {
    el: Option<HtmlIFrameElement>,
    file: Option<String>,
    ready: bool,
    frozen: bool,
    steps: u32,
    gen: u32,
    /// kiểu tương tác slide báo: none | zones | full
    mode: Mode,
    /// slide có od.js: chỉ coi là sẵn sàng khi od.js báo "drawn" (khối, thư viện đã vẽ xong)
    sdk: bool,
    drawn: bool,
}

/// Khung có od.js mà chưa vẽ xong thì chờ thêm, tối đa chừng này (ms) kể từ lúc bấm chuyển slide.
pub const SDK_WAIT_MS: f64 = 9000.0;

/// Có được coi khung là sẵn sàng không: slide thường thì có, slide dùng od.js thì phải vẽ xong.
pub fn frame_ready(sdk: bool, drawn: bool) -> bool { !sdk || drawn }

/// Kiểu tương tác của một slide (od.js).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    None,
    Zones,
    Full,
}

impl Mode {
    pub fn parse(s: &str) -> Mode {
        match s { "zones" => Mode::Zones, "full" => Mode::Full, _ => Mode::None }
    }
}

/// Slide có được nhận chuột/phím ở kiểu trình bày này không (ô "tiếp theo", trang chủ thì không).
pub fn live(mode: Mode, look: &str, final_state: bool) -> bool {
    mode != Mode::None && !final_state && matches!(look, "presenter" | "audience")
}

/// Vai trò báo cho slide (od.role): audience = màn chiếu (nơi chạy game), presenter = màn người trình bày,
/// preview = ô tiếp theo / trang chủ (chỉ xem).
pub fn role_of(look: &str, final_state: bool) -> &'static str {
    if final_state { return "preview" }
    match look { "audience" => "audience", "presenter" => "presenter", _ => "preview" }
}

/// Tin từ slide: tin không có dấu `od` (deck.js cũ) bị bỏ khi slide đang tương tác.
pub fn accept_untagged(mode: Mode, kind: &str) -> bool {
    mode == Mode::None || !matches!(kind, "nav" | "key" | "click")
}

#[derive(Default)]
struct Stage {
    o: StageOpts,
    frames: [Frame; 2],
    /// chỉ số khung đang hiện
    front: usize,
    file: Option<String>,
    pending: Option<String>,
    want: Option<String>,
    trans: String,
    dur: f64,
    busy: bool,
    step: u32,
    t0: f64,
    swap_timer: Option<i32>,
    done_timer: Option<i32>,
    in_transition: bool,
    /// người trình bày chủ động bật tương tác tự do trực tiếp với slide/video (phím I)
    interact: bool,
    /// trạng thái od.state theo file slide, giữ suốt buổi trình chiếu
    states: HashMap<String, js_sys::Object>,
}

thread_local! { static ST: RefCell<Stage> = RefCell::new(Stage::default()); }

fn win() -> Window { web_sys::window().unwrap() }
fn doc() -> Document { win().document().unwrap() }
fn now() -> f64 { win().performance().map(|p| p.now()).unwrap_or(0.0) }

fn timeout(ms: u32, f: impl FnOnce() + 'static) -> i32 {
    let cb = Closure::once_into_js(f);
    win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), ms as i32).unwrap_or(0)
}
fn clear(t: &mut Option<i32>) { if let Some(id) = t.take() { win().clear_timeout_with_handle(id) } }

fn post(msg: &str) { crate::post(msg) }

fn frame_doc(f: &HtmlIFrameElement) -> Option<Document> { f.content_document() }

fn set_style(el: &HtmlElement, k: &str, v: &str) { let _ = el.style().set_property(k, v); }

fn nav(f: &HtmlIFrameElement, url: &str) {
    // đổi trang mà không thêm lịch sử
    match f.content_window() {
        Some(w) => { let _ = w.location().replace(if url.is_empty() { "about:blank" } else { url }); }
        None => f.set_src(url),
    }
}

fn each_media(f: &HtmlIFrameElement, mut cb: impl FnMut(&HtmlElement)) {
    let Some(d) = frame_doc(f) else { return };
    // phần tử trong iframe thuộc "realm" khác: instanceof (dyn_into) luôn sai, nên ép kiểu thẳng
    let Ok(list) = d.query_selector_all("video,audio") else { return };
    for i in 0..list.length() {
        if let Some(m) = list.item(i).map(|n| n.unchecked_into::<HtmlElement>()) { cb(&m) }
    }
}

fn js_set(o: &JsValue, k: &str, v: JsValue) { let _ = js_sys::Reflect::set(o, &k.into(), &v); }
fn js_get(o: &JsValue, k: &str) -> JsValue { js_sys::Reflect::get(o, &k.into()).unwrap_or(JsValue::UNDEFINED) }
fn js_call0(o: &JsValue, k: &str) -> JsValue {
    js_get(o, k).dyn_ref::<js_sys::Function>().and_then(|f| f.call0(o).ok()).unwrap_or(JsValue::UNDEFINED)
}

/// Slide đang chờ: tắt tiếng, dừng video tự phát, nhớ lại để bật khi hiện.
fn hold_media(f: &HtmlIFrameElement) {
    each_media(f, |m| {
        if !js_get(m, "_odHeld").is_undefined() { return }
        let held = js_sys::Object::new();
        js_set(&held, "muted", js_get(m, "muted"));
        let auto = js_get(m, "autoplay").is_truthy() || !js_get(m, "paused").is_truthy();
        js_set(&held, "auto", auto.into());
        js_set(m, "_odHeld", held.into());
        js_set(m, "muted", true.into());
        js_call0(m, "pause");
    });
}
/// Gắn đồng bộ play/pause/seeked cho `<video>` / `<audio>` trong slide đang hiện (tránh RefCell re-entrancy).
fn bind_media(f: &HtmlIFrameElement, idx_frame: usize, look: &str) {
    if !matches!(look, "presenter" | "audience") { return }
    let is_aud = look == "audience";
    if is_aud {
        if let Some(d) = frame_doc(f) {
            if js_get(&d, "_odMouseBound").is_undefined() {
                js_set(&d, "_odMouseBound", true.into());
                let cb = Closure::<dyn FnMut(MouseEvent)>::new(|_| crate::overlay::wake_cursor());
                let _ = d.add_event_listener_with_callback("mousemove", cb.as_ref().unchecked_ref());
                cb.forget();
            }
        }
    }
    let mut m_idx: u32 = 0;
    each_media(f, |m| {
        let cur_idx = m_idx;
        m_idx += 1;
        if !js_get(m, "_odMediaBound").is_undefined() { return }
        js_set(m, "_odMediaBound", true.into());
        for ev_name in ["play", "pause", "seeked"] {
            let m_clone = m.clone();
            let ev_tag = if ev_name == "seeked" { "seek" } else { ev_name };
            let cb = Closure::<dyn FnMut()>::new(move || {
                if js_get(&m_clone, "_odRemote").is_truthy() || !js_get(&m_clone, "_odHeld").is_undefined() { return }
                let is_front = ST.try_with(|st| st.try_borrow().map(|s| s.front == idx_frame && s.pending.is_none()).unwrap_or(false)).unwrap_or(false);
                if !is_front { return }
                let t = js_get(&m_clone, "currentTime").as_f64().unwrap_or(0.0);
                post(&serde_json::json!({ "kind": "media-sync", "idx": cur_idx, "ev": ev_tag, "t": t }).to_string());
            });
            let _ = m.add_event_listener_with_callback(ev_name, cb.as_ref().unchecked_ref());
            cb.forget();
        }
    });
}

fn release_media(f: &HtmlIFrameElement, is_presenter: bool) {
    each_media(f, |m| {
        let h = js_get(m, "_odHeld");
        if h.is_undefined() { return }
        js_set(m, "_odHeld", JsValue::UNDEFINED);
        js_set(m, "_odRemote", true.into());
        // Màn người trình bày luôn tắt tiếng để tránh vọng âm kép với màn chiếu.
        js_set(m, "muted", if is_presenter { true.into() } else { js_get(&h, "muted") });
        if js_get(&h, "auto").is_truthy() {
            js_set(m, "currentTime", 0.into());
            js_call0(m, "play");
        }
        let m2 = m.clone();
        timeout(0, move || js_set(&m2, "_odRemote", JsValue::UNDEFINED));
    });
}

/// Dừng hẳn một slide (ô xem trước): hiệu ứng CSS, video, hẹn giờ, vòng lặp rAF.
fn freeze(f: &HtmlIFrameElement) {
    let (Some(d), Some(w)) = (frame_doc(f), f.content_window()) else { return };
    if let Ok(st) = d.create_element("style") {
        st.set_text_content(Some("*,*::before,*::after{animation-play-state:paused!important}"));
        if let Some(head) = d.head() { let _ = head.append_child(&st); }
    }
    each_media(f, |m| { js_set(m, "muted", true.into()); js_call0(m, "pause"); });
    let noop = Closure::<dyn Fn() -> i32>::new(|| 0);
    js_set(&w, "requestAnimationFrame", noop.into_js_value());
    let top = w.set_timeout_with_callback_and_timeout_and_arguments_0(&js_sys::Function::new_no_args(""), 0).unwrap_or(0);
    for i in 0..=top { w.clear_timeout_with_handle(i); w.clear_interval_with_handle(i); }
}

fn post_to(f: &HtmlIFrameElement, msg: &JsValue) {
    if let Some(w) = f.content_window() { let _ = w.post_message(msg, "*"); }
}
fn deck_msg(kind: &str, step: Option<u32>) -> JsValue {
    let o = js_sys::Object::new();
    js_set(&o, "deck", kind.into());
    if let Some(s) = step { js_set(&o, "step", s.into()); }
    o.into()
}

/// Gốc URL của webview: `deck://localhost/` (Linux/macOS) hoặc `http://deck.localhost/` (WebView2 trên Windows).
fn deck_base() -> String {
    let l = win().location();
    let proto = l.protocol().unwrap_or_default();
    let host = l.host().unwrap_or_default();
    if proto.is_empty() || host.is_empty() {
        "deck://localhost/".into()
    } else {
        format!("{proto}//{host}/")
    }
}

impl Stage {
    fn el(&self, i: usize) -> HtmlIFrameElement { self.frames[i].el.clone().unwrap() }
    fn back(&self) -> usize { 1 - self.front }

    fn load(&mut self, i: usize, file: &str) {
        let f = &mut self.frames[i];
        f.file = Some(file.to_string());
        f.ready = false; f.frozen = false; f.steps = 0; f.gen += 1; f.mode = Mode::None; f.sdk = false; f.drawn = false;
        let url = format!("{}{}{}", deck_base(), encode_path(file), if self.o.final_state { "?final" } else { "" });
        nav(&self.el(i), &url);
    }

    /// Bật/tắt nhận chuột cho khung đang hiện theo kiểu tương tác của slide.
    fn apply_live(&self) {
        let od_live = live(self.frames[self.front].mode, &self.o.look, self.o.final_state);
        let on = od_live || (self.interact && !self.o.final_state && matches!(self.o.look.as_str(), "presenter" | "audience"));
        for i in 0..2 {
            if let Some(f) = &self.frames[i].el { let _ = f.class_list().toggle_with_force("live", on && i == self.front); }
        }
        if let Some(c) = doc().get_element_by_id("cover") { let _ = c.class_list().toggle_with_force("pass", on); }
        // game (full): phím vào thẳng slide, khỏi phải bấm vào slide trước (Space, mũi tên không chuyển slide)
        if od_live && self.frames[self.front].mode == Mode::Full {
            if let Some(w) = self.frames[self.front].el.as_ref().and_then(|f| f.content_window()) { let _ = w.focus(); }
        }
    }

    fn play_front(&self) {
        let f = self.el(self.front);
        post_to(&f, &deck_msg("play", None));
        post_to(&f, &deck_msg("step", Some(self.step)));
    }
}

/// Mã hoá đường dẫn như encodeURI: giữ `/`, mã hoá dấu cách, `#`, `?`, `%` và ký tự ngoài ASCII.
pub fn encode_path(p: &str) -> String {
    let mut s = String::new();
    for b in p.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' | b'(' | b')' | b'!' | b'*' | b'\'' | b',' | b';' | b':' | b'@' | b'&' | b'=' | b'+' | b'$' => s.push(b as char),
            _ => s.push_str(&format!("%{b:02X}")),
        }
    }
    s
}

fn fit() {
    ST.with(|st| {
        let st = st.borrow();
        let w = win();
        let cw = w.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
        let ch = w.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
        if cw <= 0.0 || ch <= 0.0 { return }
        if let Some(s) = doc().get_element_by_id("stage").and_then(|e| e.dyn_into::<HtmlElement>().ok()) {
            let p = st.o.pad.min(cw / 4.0).min(ch / 4.0);
            let t = fit_transform(st.o.w, st.o.h, cw - 2.0 * p, ch - 2.0 * p);
            set_style(&s, "transform", &format!("translate({p}px, {p}px) {t}"));
            // màn người trình bày: lớp "Màn chiếu đang đen…" chỉ phủ đúng khung slide (#curCover)
            let presenter = doc().body().is_some_and(|b| b.class_list().contains("presenter"));
            if let Some(m) = doc().get_element_by_id("msg").map(|e| e.unchecked_into::<HtmlElement>()) {
                if presenter {
                    let (aw, ah) = (cw - 2.0 * p, ch - 2.0 * p);
                    let k = (aw / st.o.w).min(ah / st.o.h);
                    let (sw, sh) = (st.o.w * k, st.o.h * k);
                    set_style(&m, "inset", "auto");
                    set_style(&m, "left", &format!("{}px", p + (aw - sw) / 2.0));
                    set_style(&m, "top", &format!("{}px", p + (ah - sh) / 2.0));
                    set_style(&m, "width", &format!("{sw}px"));
                    set_style(&m, "height", &format!("{sh}px"));
                } else {
                    for k in ["left", "top", "width", "height"] { let _ = m.style().remove_property(k); }
                    set_style(&m, "inset", "0");
                }
            }
        }
    });
}

fn is_ready(i: usize, gen: u32) {
    let go = ST.with(|st| {
        let mut st = st.borrow_mut();
        let f = &mut st.frames[i];
        if f.ready || f.gen != gen || f.file.is_none() || !frame_ready(f.sdk, f.drawn) { return false }
        f.ready = true;
        i == st.back() && st.pending.is_some() && st.frames[i].file == st.pending
    });
    if go { swap() }
}

/// Kết thúc chuyển cảnh đang chạy (hết giờ hoặc người dùng bấm tiếp giữa chừng).
fn finish_transition() {
    ST.with(|st| {
        let mut st = st.borrow_mut();
        if !st.in_transition { return }
        st.in_transition = false;
        clear(&mut st.done_timer);
        let (nu, old) = (st.el(st.front), st.el(st.back()));
        for f in [&nu, &old] {
            set_style(f, "transition", "none");
            let anims = js_call0(f, "getAnimations");
            if let Some(arr) = anims.dyn_ref::<js_sys::Array>() { for a in arr.iter() { js_call0(&a, "cancel"); } }
        }
        let _ = nu.class_list().add_1("on");
        let _ = old.class_list().remove_1("on");
        let _ = nu.offset_width();
        for f in [&nu, &old] { set_style(f, "transition", ""); set_style(f, "z-index", ""); }
    });
}

fn keyframes(list: &[(&str, &str)]) -> JsValue {
    let o = js_sys::Object::new();
    for (k, v) in list { js_set(&o, k, (*v).into()); }
    o.into()
}

fn swap() {
    finish_transition();
    let (freeze_after, nu_idx, rel_pair) = ST.with(|st| {
        let mut st = st.borrow_mut();
        let Some(p) = st.pending.take() else { return (false, None, None) };
        clear(&mut st.swap_timer);
        let ms_log = (now() - st.t0).round();
        post(&format!(r#"{{"kind":"shown","file":{},"ms":{}}}"#, serde_json::to_string(&p).unwrap(), ms_log));
        st.file = Some(p);
        let (old_i, nu_i) = (st.front, st.back());
        let (old, nu) = (st.el(old_i), st.el(nu_i));
        let t = if st.o.fade { st.trans.clone() } else { "none".to_string() };
        let ms = transition_ms(&t, st.dur, st.o.fade, st.o.fade_s);
        let look = st.o.look.clone();
        hold_media(&old);
        st.busy = true;
        if let Some((k_new, k_old)) = moves(&t) {
            set_style(&nu, "transition", "none"); set_style(&old, "transition", "none");
            let _ = nu.class_list().add_1("on");
            set_style(&old, "z-index", "0"); set_style(&nu, "z-index", "1");
            let opts = js_sys::Object::new();
            js_set(&opts, "duration", ms.into());
            js_set(&opts, "easing", "cubic-bezier(.2,.7,.2,1)".into());
            let a = js_sys::Array::of2(&keyframes(k_new[0]), &keyframes(k_new[1]));
            let b = js_sys::Array::of2(&keyframes(k_old[0]), &keyframes(k_old[1]));
            if let Some(f) = js_get(&nu, "animate").dyn_ref::<js_sys::Function>() { let _ = f.call2(&nu, &a, &opts); }
            let opts2 = js_sys::Object::assign(&js_sys::Object::new(), &opts);
            js_set(&opts2, "fill", "forwards".into());
            if let Some(f) = js_get(&old, "animate").dyn_ref::<js_sys::Function>() { let _ = f.call2(&old, &b, &opts2); }
        } else if t == "none" || ms == 0 {
            set_style(&nu, "transition", "none"); set_style(&old, "transition", "none");
            let _ = nu.class_list().add_1("on");
            let _ = old.class_list().remove_1("on");
        } else {
            // slide mới mờ dần hiện lên TRÊN slide cũ, cũ giữ nguyên tới khi bị che hết
            set_style(&nu, "transition", &format!("opacity {ms}ms ease"));
            set_style(&old, "z-index", "0"); set_style(&nu, "z-index", "1");
            let _ = nu.class_list().add_1("on");
        }
        st.in_transition = true;
        let wait = ms.max(if t == "none" { 0 } else { 500 }) + 40;
        st.done_timer = Some(timeout(wait, finish_transition));
        st.front = nu_i;
        post_to(&old, &deck_msg("leave", None));
        // phím đang ở trong khung cũ (vừa bấm vào slide tương tác) thì lấy lại cho sân khấu
        if doc().active_element().is_some_and(|a| a.tag_name().eq_ignore_ascii_case("iframe")) {
            if let Some(a) = doc().active_element().and_then(|a| a.dyn_into::<HtmlElement>().ok()) { let _ = a.blur(); }
            let _ = win().focus();
        }
        st.apply_live();
        st.step = if st.o.final_state { 9999 } else { 0 };
        post(&format!(r#"{{"kind":"steps","n":{}}}"#, st.frames[nu_i].steps));
        st.play_front();
        let settle = ms.max(450) + 250;
        let gen_old = st.frames[old_i].gen;
        timeout(settle, move || after_swap(old_i, gen_old));
        (st.o.freeze, Some((nu_i, st.frames[nu_i].gen)), Some((nu, nu_i, look)))
    });
    // Nhả borrow_mut() trước khi gọi release_media / bind_media để tuyệt đối không panic RefCell nếu play() phát event đồng bộ.
    if let Some((nu, nu_i, look)) = rel_pair {
        bind_media(&nu, nu_i, &look);
        release_media(&nu, look == "presenter");
    }
    if let (true, Some((i, gen))) = (freeze_after, nu_idx) {
        timeout(3500, move || ST.with(|st| {
            let mut st = st.borrow_mut();
            if st.front == i && st.frames[i].gen == gen && !st.frames[i].frozen { st.frames[i].frozen = true; freeze(&st.el(i)); }
        }));
    }
}

/// Hết 3 giây chờ: slide dùng od.js mà chưa vẽ xong thì chờ tiếp (slide cũ vẫn trên màn), tới SDK_WAIT_MS.
fn swap_or_wait() {
    let wait = ST.with(|st| {
        let mut st = st.borrow_mut();
        let b = st.back();
        let f = &st.frames[b];
        let slow = st.pending.is_some() && f.file == st.pending && f.sdk && !f.drawn && now() - st.t0 < SDK_WAIT_MS;
        if slow { st.swap_timer = Some(timeout(250, swap_or_wait)); }
        slow
    });
    if !wait { swap() }
}

fn after_swap(old_i: usize, gen_old: u32) {
    let pre = ST.with(|st| {
        let mut st = st.borrow_mut();
        if st.back() != old_i || st.pending.is_some() || st.frames[old_i].gen != gen_old { return None }
        st.busy = false;
        if st.want.is_some() && st.want != st.file { return st.want.clone() }
        if st.want != st.file {
            nav(&st.el(old_i), "");
            let f = &mut st.frames[old_i];
            f.file = None; f.ready = false; f.gen += 1;
        }
        None
    });
    if let Some(w) = pre { prefetch(&w) }
}

/// Hiện slide `file` (đường dẫn trong gói). `transition`: ""|fade|slide|zoom|push|wipe|iris|none; `dur`: giây.
#[wasm_bindgen]
pub fn show(file: &str, transition: &str, dur: f64) {
    let same = ST.with(|st| { let st = st.borrow(); st.pending.as_deref().or(st.file.as_deref()) == Some(file) });
    if same { return }
    finish_transition();
    let immediate = ST.with(|st| {
        let mut st = st.borrow_mut();
        st.pending = Some(file.to_string());
        st.trans = transition.to_string();
        st.dur = dur.max(0.0);
        st.t0 = now();
        clear(&mut st.swap_timer);
        let b = st.back();
        let mut now_ready = false;
        if st.frames[b].file.as_deref() == Some(file) && !st.busy {
            now_ready = st.frames[b].ready;
        } else {
            st.busy = false;
            st.load(b, file);
        }
        if !now_ready { st.swap_timer = Some(timeout(3000, swap_or_wait)); }
        now_ready
    });
    if immediate { swap() }
}

/// Tải sẵn slide (thường là slide kế tiếp) vào khung chờ.
#[wasm_bindgen]
pub fn prefetch(file: &str) {
    ST.with(|st| {
        let mut st = st.borrow_mut();
        st.want = if file.is_empty() { None } else { Some(file.to_string()) };
        if file.is_empty() || st.busy || st.pending.is_some() { return }
        let b = st.back();
        if st.frames[b].file.as_deref() != Some(file) || st.frames[b].frozen { st.load(b, file) }
    });
}

/// Đặt bước hiện dần (data-step) cho slide đang hiện.
#[wasm_bindgen]
pub fn set_step(step: u32) {
    ST.with(|st| {
        let mut st = st.borrow_mut();
        st.step = if st.o.final_state { 9999 } else { step };
        post_to(&st.el(st.front), &deck_msg("step", Some(st.step)));
    });
}

/// Chạy lại hiệu ứng của slide đang hiện.
#[wasm_bindgen]
pub fn replay() { ST.with(|st| st.borrow().play_front()) }

/// Bỏ trống cả hai khung.
#[wasm_bindgen]
pub fn clear_all() {
    ST.with(|st| {
        let mut st = st.borrow_mut();
        st.pending = None; st.file = None; st.want = None;
        for i in 0..2 {
            nav(&st.el(i), "");
            let f = &mut st.frames[i];
            f.file = None; f.ready = false; f.gen += 1;
            let _ = st.el(i).class_list().remove_1("on");
        }
    });
}

fn on_message(e: MessageEvent) {
    let src = e.source();
    let which = ST.with(|st| {
        let st = st.borrow();
        (0..2).find(|&i| {
            let w = st.frames[i].el.as_ref().and_then(|f| f.content_window());
            match (&w, &src) { (Some(w), Some(s)) => JsValue::from(w.clone()) == JsValue::from(s.clone()), _ => false }
        })
    });
    let Some(i) = which else { return };
    let d = e.data();
    let kind = js_get(&d, "deck").as_string().unwrap_or_default();
    let tagged = js_get(&d, "od").is_truthy();
    let (mode, front, file) = ST.with(|st| { let st = st.borrow(); (st.frames[i].mode, st.front == i && st.pending.is_none(), st.frames[i].file.clone()) });
    if !tagged && !accept_untagged(mode, &kind) { return }
    match kind.as_str() {
        "mode" if tagged => {
            let m = Mode::parse(&js_get(&d, "mode").as_string().unwrap_or_default());
            ST.with(|st| {
                let mut st = st.borrow_mut();
                st.frames[i].mode = m;
                st.frames[i].sdk = true;
                if st.front == i { st.apply_live() }
                // vai trò của khung: game chạy ở màn chiếu, màn người trình bày chỉ theo dõi
                let role = js_sys::Object::new();
                js_set(&role, "deck", "role".into());
                js_set(&role, "role", role_of(&st.o.look, st.o.final_state).into());
                post_to(&st.el(i), &role.into());
                // trạng thái đã có (từ màn kia hoặc lần chiếu trước) → gửi cho slide vừa mở
                if let Some(o) = file.as_ref().and_then(|f| st.states.get(f)) {
                    let msg = js_sys::Object::new();
                    js_set(&msg, "deck", "state-init".into());
                    js_set(&msg, "state", o.clone().into());
                    post_to(&st.el(i), &msg.into());
                }
            });
        }
        "drawn" if tagged => {
            let gen = ST.with(|st| { let mut st = st.borrow_mut(); st.frames[i].drawn = true; st.frames[i].gen });
            // "ready" (deck.js) có thể đã tới trước: xét lại
            is_ready(i, gen);
        }
        "goto" if tagged && front => {
            let n = js_get(&d, "slide").as_f64().unwrap_or(0.0);
            if n >= 1.0 { post(&format!(r#"{{"kind":"goto","slide":{}}}"#, n as u64)) }
        }
        "click" if tagged && front => {
            let b = js_get(&d, "button").as_f64().unwrap_or(0.0) as i16;
            if crate::overlay::click_allowed(if crate::overlay::drawing() { "on" } else { "" }, b) {
                post(&format!(r#"{{"kind":"click","button":{b}}}"#))
            }
        }
        "state" if tagged => {
            let (Some(f), Some(k)) = (file, js_get(&d, "key").as_string()) else { return };
            let v = js_get(&d, "value");
            ST.with(|st| {
                let mut st = st.borrow_mut();
                let o = st.states.entry(f.clone()).or_insert_with(js_sys::Object::new);
                js_set(o, &k, v.clone());
            });
            let json = js_sys::JSON::stringify(&v).ok().and_then(|s| s.as_string()).unwrap_or_else(|| "null".into());
            let value: serde_json::Value = serde_json::from_str(&json).unwrap_or(serde_json::Value::Null);
            post(&serde_json::json!({ "kind": "slide-state", "file": f, "key": k, "value": value }).to_string());
        }
        "input" if tagged && front => {
            let json = js_sys::JSON::stringify(&js_get(&d, "ev")).ok().and_then(|s| s.as_string()).unwrap_or_else(|| "null".into());
            let ev: serde_json::Value = serde_json::from_str(&json).unwrap_or(serde_json::Value::Null);
            if ev.is_object() { post(&serde_json::json!({ "kind": "slide-input", "file": file, "ev": ev }).to_string()) }
        }
        "event" if tagged && front => {
            let name = js_get(&d, "name").as_string().unwrap_or_default();
            let json = js_sys::JSON::stringify(&js_get(&d, "data")).ok().and_then(|s| s.as_string()).unwrap_or_else(|| "null".into());
            let data: serde_json::Value = serde_json::from_str(&json).unwrap_or(serde_json::Value::Null);
            post(&serde_json::json!({ "kind": "slide-event", "file": file, "name": name, "data": data }).to_string());
        }
        "ready" => {
            let n = js_get(&d, "steps").as_f64().unwrap_or(0.0).max(0.0) as u32;
            let (front_now, gen) = ST.with(|st| {
                let mut st = st.borrow_mut();
                st.frames[i].steps = n;
                (i == st.front && st.pending.is_none(), st.frames[i].gen)
            });
            if front_now {
                post(&format!(r#"{{"kind":"steps","n":{n}}}"#));
                ST.with(|st| st.borrow().play_front());
            } else { is_ready(i, gen) }
        }
        "nav" => {
            let front = ST.with(|st| st.borrow().front == i);
            if front { post(&format!(r#"{{"kind":"nav","delta":{}}}"#, js_get(&d, "delta").as_f64().unwrap_or(1.0).signum())) }
        }
        "key" => {
            let k = js_get(&d, "key").as_string().unwrap_or_default();
            let mods = tagged && js_get(&d, "mods").is_truthy();
            post(&crate::key_message(&k, mods));
        }
        _ => {}
    }
}

/// Trạng thái od.state từ màn khác (người trình bày ↔ màn chiếu): nhớ lại và gửi cho khung đang mở slide đó.
#[wasm_bindgen]
pub fn slide_state(file: &str, key: &str, value_json: &str) {
    let v = js_sys::JSON::parse(value_json).unwrap_or(JsValue::NULL);
    ST.with(|st| {
        let mut st = st.borrow_mut();
        let o = st.states.entry(file.to_string()).or_insert_with(js_sys::Object::new);
        js_set(o, key, v.clone());
        let msg = js_sys::Object::new();
        js_set(&msg, "deck", "state".into());
        js_set(&msg, "key", key.into());
        js_set(&msg, "value", v);
        let msg: JsValue = msg.into();
        for i in 0..2 { if st.frames[i].file.as_deref() == Some(file) { post_to(&st.el(i), &msg) } }
    });
}

/// Thao tác chuyển tiếp từ màn người trình bày (game kiểu full): gửi cho khung đang hiện slide đó.
#[wasm_bindgen]
pub fn slide_input(file: &str, ev_json: &str) {
    let ev = js_sys::JSON::parse(ev_json).unwrap_or(JsValue::NULL);
    ST.with(|st| {
        let st = st.borrow();
        if st.frames[st.front].file.as_deref() != Some(file) { return }
        let msg = js_sys::Object::new();
        js_set(&msg, "deck", "input".into());
        js_set(&msg, "ev", ev);
        post_to(&st.el(st.front), &msg.into());
    });
}

/// Bật/tắt chế độ tương tác tự do trực tiếp với slide/video (phím I).
#[wasm_bindgen]
pub fn set_interact(on: bool) {
    ST.with(|st| {
        let mut st = st.borrow_mut();
        st.interact = on;
        st.apply_live();
    });
}

/// Đồng bộ trạng thái `<video>`/`<audio>` từ màn kia (người trình bày ↔ màn chiếu).
#[wasm_bindgen]
pub fn media_sync(idx: u32, ev: &str, t: f64) {
    let front_el = ST.with(|st| {
        let st = st.borrow();
        st.frames[st.front].el.clone()
    });
    let Some(f) = front_el else { return };
    let mut cur = 0u32;
    each_media(&f, |m| {
        if cur == idx {
            js_set(m, "_odRemote", true.into());
            let now_t = js_get(m, "currentTime").as_f64().unwrap_or(0.0);
            if t.is_finite() && (ev == "seek" || (now_t - t).abs() > 0.35) {
                js_set(m, "currentTime", t.max(0.0).into());
            }
            match ev {
                "play" => { js_call0(m, "play"); }
                "pause" => { js_call0(m, "pause"); }
                _ => {}
            }
            let m2 = m.clone();
            timeout(120, move || js_set(&m2, "_odRemote", JsValue::UNDEFINED));
        }
        cur += 1;
    });
}

/// Lớp phủ trên slide: `kind` = black | white | end | "" (bỏ), kèm dòng chữ.
#[wasm_bindgen]
pub fn cover(kind: &str, text: &str) {
    if let Some(m) = doc().get_element_by_id("msg") {
        m.set_class_name(if kind.is_empty() { "" } else { kind });
        m.set_text_content(Some(text));
    }
}

/// Ô "Tới slide N ↵" khi đang gõ số (chuỗi rỗng = ẩn).
#[wasm_bindgen]
pub fn jump(text: &str) {
    if let Some(m) = doc().get_element_by_id("jump") {
        m.set_class_name(if text.is_empty() { "" } else { "on" });
        m.set_text_content(Some(text));
    }
}

/// Dựng sân khấu: gọi từ `start()` khi trang là stage.html.
pub fn boot(search: &str) -> Result<(), JsValue> {
    let o = parse_opts(search);
    let d = doc();
    let stage = d.get_element_by_id("stage").ok_or("thiếu #stage")?.dyn_into::<HtmlElement>()?;
    set_style(&stage, "width", &format!("{}px", o.w));
    set_style(&stage, "height", &format!("{}px", o.h));
    if let Some(b) = d.body() { b.set_class_name(&o.look); }
    let mut frames: [Frame; 2] = Default::default();
    for (i, slot) in frames.iter_mut().enumerate() {
        let f = d.create_element("iframe")?.dyn_into::<HtmlIFrameElement>()?;
        f.set_class_name(if o.fade { "sv-frame fade" } else { "sv-frame" });
        let _ = f.set_attribute("tabindex", "-1");
        let _ = f.set_attribute("allow", "autoplay; fullscreen");
        let onload = Closure::<dyn FnMut()>::new(move || {
            let (gen, back) = ST.with(|st| { let st = st.borrow(); (st.frames[i].gen, st.back() == i && st.frames[i].file.is_some()) });
            if back { ST.with(|st| hold_media(&st.borrow().el(i))) }
            // slide không theo giao thức "ready": coi là sẵn sàng 300 ms sau khi tải xong
            timeout(300, move || is_ready(i, gen));
        });
        f.add_event_listener_with_callback("load", onload.as_ref().unchecked_ref())?;
        onload.forget();
        stage.append_child(&f)?;
        slot.el = Some(f);
    }
    ST.with(|st| { let mut st = st.borrow_mut(); st.o = o.clone(); st.frames = frames; st.step = if o.final_state { 9999 } else { 0 }; });

    let w = win();
    let rs = Closure::<dyn FnMut()>::new(fit);
    w.add_event_listener_with_callback("resize", rs.as_ref().unchecked_ref())?;
    rs.forget();
    fit();

    let msg = Closure::<dyn FnMut(MessageEvent)>::new(on_message);
    w.add_event_listener_with_callback("message", msg.as_ref().unchecked_ref())?;
    msg.forget();

    // lớp phủ trong suốt: nhận bấm chuột thay iframe, giữ phím ở trang sân khấu
    if let Some(cover) = d.get_element_by_id("cover") {
        let click = Closure::<dyn FnMut(MouseEvent)>::new(|e: MouseEvent| {
            // đang cầm bút laser / bút vẽ: nhấp trái là nét vẽ, không phải "slide sau"
            if !crate::overlay::click_allowed(if crate::overlay::drawing() { "on" } else { "" }, e.button()) { return }
            post(&format!(r#"{{"kind":"click","button":{}}}"#, e.button()))
        });
        cover.add_event_listener_with_callback("mousedown", click.as_ref().unchecked_ref())?;
        click.forget();
        let dbl = Closure::<dyn FnMut(MouseEvent)>::new(|_| if !crate::overlay::drawing() { post(r#"{"kind":"dblclick"}"#) });
        cover.add_event_listener_with_callback("dblclick", dbl.as_ref().unchecked_ref())?;
        dbl.forget();
        let ctx = Closure::<dyn FnMut(MouseEvent)>::new(|e: MouseEvent| e.prevent_default());
        cover.add_event_listener_with_callback("contextmenu", ctx.as_ref().unchecked_ref())?;
        ctx.forget();
    }
    let keys = Closure::<dyn FnMut(KeyboardEvent)>::new(|e: KeyboardEvent| {
        let mods = e.ctrl_key() || e.alt_key() || e.meta_key();
        post(&crate::key_message(&e.key(), mods));
        if !mods { e.prevent_default(); }
    });
    w.add_event_listener_with_callback_and_bool("keydown", keys.as_ref().unchecked_ref(), true)?;
    keys.forget();

    crate::overlay::boot(&o.look, o.w, o.h);

    // "stage-ready" gửi từ ready(), sau khi đoạn nạp đã gắn window.__od
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opts_from_query() {
        let o = parse_opts("?w=1280&h=720&mode=final&fade=0&freeze=1");
        assert_eq!((o.w, o.h, o.final_state, o.fade, o.freeze), (1280.0, 720.0, true, false, true));
        let d = parse_opts("");
        assert_eq!(d, StageOpts::default());
        assert_eq!(parse_opts("?w=-3&h=abc").w, 1920.0);
    }

    #[test]
    fn transition_durations() {
        assert_eq!(transition_ms("slide", 0.0, true, 0.35), 700);
        assert_eq!(transition_ms("", 0.0, true, 0.35), 350);
        assert_eq!(transition_ms("fade", 1.2, true, 0.35), 1200);
        assert_eq!(transition_ms("fade", 99.0, true, 0.35), 5000);
        assert_eq!(transition_ms("zoom", 0.0, false, 0.35), 0);
        assert_eq!(transition_ms("none", 2.0, true, 0.35), 0);
        for k in [
            "fade-black", "slide", "slide-right", "slide-up", "slide-down",
            "push", "push-left", "cover", "zoom", "zoom-in", "blur",
            "wipe", "wipe-right", "wipe-up", "iris", "curtain", "flip-x", "cube",
        ] {
            assert!(moves(k).is_some(), "missing transition {k}");
        }
        assert!(moves("fade").is_none());
        assert!(moves("").is_none());
    }

    #[test]
    fn interactive_modes() {
        assert_eq!(Mode::parse("zones"), Mode::Zones);
        assert_eq!(Mode::parse("full"), Mode::Full);
        assert_eq!(Mode::parse("lạ"), Mode::None);
        assert!(live(Mode::Zones, "audience", false) && live(Mode::Full, "presenter", false));
        assert!(!live(Mode::Zones, "next", true) && !live(Mode::Full, "home", false) && !live(Mode::None, "audience", false));
        assert!(!live(Mode::Full, "presenter", true));
        assert!(accept_untagged(Mode::None, "nav") && accept_untagged(Mode::Full, "ready"));
        assert!(!accept_untagged(Mode::Full, "nav") && !accept_untagged(Mode::Zones, "key"));
        assert_eq!((role_of("audience", false), role_of("presenter", false), role_of("next", true), role_of("home", false)), ("audience", "presenter", "preview", "preview"));
        assert!(frame_ready(false, false) && frame_ready(true, true) && !frame_ready(true, false));
    }

    #[test]
    fn look_and_pad() {
        let o = parse_opts("?look=home&pad=28");
        assert_eq!((o.look.as_str(), o.pad), ("home", 28.0));
        assert_eq!(parse_opts("?look=evil").look, "audience");
    }

    #[test]
    fn fit_centres() {
        assert_eq!(fit_transform(1920.0, 1080.0, 960.0, 1080.0), "translate(0px, 270px) scale(0.5)");
    }

    #[test]
    fn encodes_like_encode_uri() {
        assert_eq!(encode_path("slides/a b#1?.html"), "slides/a%20b%231%3F.html");
        assert_eq!(encode_path("ảnh.html"), "%E1%BA%A3nh.html");
    }
}
