//! Lớp phủ trên sân khấu (thay phần script của `audience.html` và phần bút laser / bút vẽ của
//! `presenter.js` bản Electron).
//!
//! - Màn chiếu (`look=audience`): ô QR nổi (ẩn / viên thuốc / thẻ, kéo được), câu hỏi khán giả
//!   được chọn, kết quả bình chọn, cảm xúc bay lên, chấm laser và nét vẽ do người trình bày gửi sang.
//! - Màn người trình bày (`look=presenter`): bật bút laser / bút vẽ thì bắt con trỏ trên slide,
//!   vẽ ngay tại chỗ và báo app `{"kind":"draw","ev":{..}}` (toạ độ chuẩn hoá 0..1 theo slide)
//!   để app chuyển sang màn chiếu và điện thoại (`broadcast_draw`).
//!
//! Hàm xuất cho app: `overlay(state_json)`, `react(emoji)`, `draw_mode(mode, color)`,
//! `draw(ev_json)`, `clear_ink()`. Tin gửi về app: `{"kind":"qrpos","x","y"}`,
//! `{"kind":"qrmode","mode"}`, `{"kind":"draw","ev"}`.

use serde_json::{json, Value};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, Document, Element, HtmlCanvasElement, HtmlElement, PointerEvent, Window};

// ---------------------------------------------------------------- phần thuần (kiểm thử được)

/// Màu bút mặc định (như bản Electron).
pub const PEN_COLOR: &str = "#ff3b30";
/// Vị trí mặc định của ô QR (tâm, tỉ lệ theo slide).
pub const QR_POS: (f64, f64) = (0.92, 0.88);

/// Sự kiện vẽ, cùng dạng JSON với bản Electron (`{type:"start"|"move"|"end"|"laser"|"clear",..}`).
#[derive(Debug, Clone, PartialEq)]
pub enum DrawEv {
    /// `{"type":"laser","x","y","on":true}`; `None` = `{"type":"laser","on":false}` (tắt chấm)
    Laser(Option<(f64, f64)>),
    /// `{"type":"start","x","y","color"}`: đặt bút
    Start { x: f64, y: f64, color: String },
    /// `{"type":"move","x","y"}`: kéo nét tới điểm mới
    Move { x: f64, y: f64 },
    /// `{"type":"end"}`: nhấc bút
    End,
    /// `{"type":"clear"}`: xoá hết nét
    Clear,
}

fn unit(v: &Value) -> Option<f64> {
    let x = v.as_f64()?;
    x.is_finite().then(|| x.clamp(0.0, 1.0))
}

/// Làm tròn 4 chữ số (đủ mịn cho màn 4K, tin gửi đi gọn hơn).
pub fn round4(x: f64) -> f64 { (x * 10000.0).round() / 10000.0 }

impl DrawEv {
    pub fn from_value(v: &Value) -> Option<DrawEv> {
        let xy = || Some((unit(&v["x"])?, unit(&v["y"])?));
        Some(match v["type"].as_str()? {
            "laser" => if v["on"].as_bool() == Some(true) { DrawEv::Laser(Some(xy()?)) } else { DrawEv::Laser(None) },
            "start" => {
                let (x, y) = xy()?;
                let color = v["color"].as_str().filter(|c| !c.is_empty()).unwrap_or(PEN_COLOR);
                DrawEv::Start { x, y, color: color.chars().take(20).collect() }
            }
            "move" => { let (x, y) = xy()?; DrawEv::Move { x, y } }
            "end" => DrawEv::End,
            "clear" => DrawEv::Clear,
            _ => return None,
        })
    }

    pub fn parse(s: &str) -> Option<DrawEv> { Self::from_value(&serde_json::from_str(s).ok()?) }

    pub fn to_value(&self) -> Value {
        match self {
            DrawEv::Laser(Some((x, y))) => json!({ "type": "laser", "x": round4(*x), "y": round4(*y), "on": true }),
            DrawEv::Laser(None) => json!({ "type": "laser", "on": false }),
            DrawEv::Start { x, y, color } => json!({ "type": "start", "x": round4(*x), "y": round4(*y), "color": color }),
            DrawEv::Move { x, y } => json!({ "type": "move", "x": round4(*x), "y": round4(*y) }),
            DrawEv::End => json!({ "type": "end" }),
            DrawEv::Clear => json!({ "type": "clear" }),
        }
    }
}

/// Tin báo app một sự kiện vẽ.
pub fn draw_message(ev: &DrawEv) -> String { json!({ "kind": "draw", "ev": ev.to_value() }).to_string() }

/// Tin báo app vị trí mới của ô QR.
pub fn qrpos_message(x: f64, y: f64) -> String { json!({ "kind": "qrpos", "x": round4(x), "y": round4(y) }).to_string() }

/// Tin xin app đổi kiểu ô QR (nút thu gọn / ẩn, bấm vào viên thuốc).
pub fn qrmode_message(mode: &str) -> String { json!({ "kind": "qrmode", "mode": mode }).to_string() }

/// Khung chữ nhật trên màn hình (px CSS): trái, trên, rộng, cao.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect { pub l: f64, pub t: f64, pub w: f64, pub h: f64 }

/// Toạ độ con trỏ → điểm chuẩn hoá 0..1 trong slide (ra ngoài thì kẹp lại).
pub fn norm_point(cx: f64, cy: f64, r: Rect) -> (f64, f64) {
    let f = |v: f64, a: f64, len: f64| if len > 0.0 { ((v - a) / len).clamp(0.0, 1.0) } else { 0.0 };
    (f(cx, r.l, r.w), f(cy, r.t, r.h))
}

/// Góc trên-trái của ô QR (px) khi tâm đặt ở (nx, ny) theo slide; luôn cách mép cửa sổ ≥ 12 px.
pub fn qr_place(nx: f64, ny: f64, slide: Rect, vw: f64, vh: f64, ew: f64, eh: f64) -> (f64, f64) {
    let x = (slide.l + nx * slide.w - ew / 2.0).round().min(vw - ew - 12.0).max(12.0);
    let y = (slide.t + ny * slide.h - eh / 2.0).round().min(vh - eh - 12.0).max(12.0);
    (x, y)
}

/// Tâm ô QR (góc trên-trái `left,top`, cỡ `ew×eh`) → vị trí chuẩn hoá theo slide.
pub fn qr_norm(left: f64, top: f64, ew: f64, eh: f64, slide: Rect) -> (f64, f64) {
    let (x, y) = norm_point(left + ew / 2.0, top + eh / 2.0, slide);
    (round4(x), round4(y))
}

/// Độ dày nét theo bề rộng slide (px slide): (bán kính chấm đặt bút, bề dày nét).
pub fn pen_sizes(w: f64) -> (f64, f64) { ((w * 0.0022).max(3.0), (w * 0.0038).max(5.0)) }

/// Nhấp trái trên lớp `#cover` có được tính là "slide sau" không (đang vẽ / laser thì không).
pub fn click_allowed(mode: &str, button: i16) -> bool { button != 0 || mode.is_empty() }

pub fn esc(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    for c in t.chars() {
        match c { '&' => s.push_str("&amp;"), '<' => s.push_str("&lt;"), '>' => s.push_str("&gt;"), '"' => s.push_str("&quot;"), _ => s.push(c) }
    }
    s
}

/// Tổng phiếu và phần trăm (làm tròn) của từng lựa chọn.
pub fn poll_percents(votes: &[u64]) -> (u64, Vec<u64>) {
    let total: u64 = votes.iter().sum();
    let pct = votes.iter().map(|&v| if total == 0 { 0 } else { ((v as f64 / total as f64) * 100.0).round() as u64 }).collect();
    (total, pct)
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Qr {
    /// hidden | pill | card
    pub mode: String,
    pub svg: String,
    pub url: String,
    pub code: String,
    /// số người đang xem (tuỳ chọn, trường `count`)
    pub count: Option<u64>,
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Spot { pub author: String, pub text: String }

/// Trạng thái lớp phủ màn chiếu do app gửi qua `overlay(state_json)`.
/// `form` là kết quả câu biểu mẫu đang chiếu (`FormRun::stage_view` của crate remote), giữ dạng JSON.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OverlayState { pub qr: Qr, pub spotlight: Option<Spot>, pub form: Option<Value>, pub en: bool }

fn s(v: &Value) -> String { v.as_str().unwrap_or_default().to_string() }
fn pos(v: &Value, d: f64) -> f64 { v.as_f64().filter(|x| x.is_finite()).map(|x| x.clamp(0.0, 1.0)).unwrap_or(d) }

pub fn parse_state(text: &str) -> Option<OverlayState> {
    let v: Value = serde_json::from_str(text).ok()?;
    let q = &v["qr"];
    let mode = q["mode"].as_str().filter(|m| matches!(*m, "pill" | "card")).unwrap_or("hidden");
    let qr = Qr { mode: mode.into(), svg: s(&q["svg"]), url: s(&q["url"]), code: s(&q["code"]), count: q["count"].as_u64(),
                  x: pos(&q["x"], QR_POS.0), y: pos(&q["y"], QR_POS.1) };
    let spotlight = v["spotlight"].as_object().map(|o| Spot { author: s(&o["author"]), text: s(&o["text"]) })
        .filter(|sp| !sp.text.is_empty());
    let form = Some(v["form"].clone()).filter(|f| f.is_object() && f["type"].is_string());
    Some(OverlayState { qr, spotlight, form, en: v["lang"].as_str() == Some("en") })
}

/// Phần nào cần vẽ lại khi trạng thái đổi từ `prev` sang `next`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Changes { pub qr_dom: bool, pub qr_pos: bool, pub spot: bool, pub form: bool }

pub fn diff(prev: Option<&OverlayState>, next: &OverlayState) -> Changes {
    let Some(p) = prev else { return Changes { qr_dom: true, qr_pos: true, spot: true, form: true } };
    let lang = p.en != next.en;
    let qr_dom = lang || p.qr.mode != next.qr.mode || p.qr.svg != next.qr.svg || p.qr.url != next.qr.url
        || p.qr.code != next.qr.code || p.qr.count != next.qr.count;
    Changes {
        qr_dom,
        qr_pos: qr_dom || p.qr.x != next.qr.x || p.qr.y != next.qr.y,
        spot: lang || p.spotlight != next.spotlight,
        form: lang || p.form != next.form,
    }
}

const QR_ICON: &str = r#"<svg viewBox="0 0 24 24"><rect x="3" y="3" width="7" height="7"/><rect x="14" y="3" width="7" height="7"/><rect x="3" y="14" width="7" height="7"/><path d="M14 14h3v3h-3zM18 18h3v3h-3zM14 20h2M20 14v2"/></svg>"#;

/// Nội dung HTML của ô QR (rỗng nếu ẩn). Ảnh SVG do app tạo nên chèn nguyên văn.
pub fn qr_html(q: &Qr, en: bool) -> String {
    let n = q.count.map(|c| format!(" ({c})")).unwrap_or_default();
    match q.mode.as_str() {
        "pill" => format!("{QR_ICON}<span>{}{n}</span>", if en { "Join Live" } else { "Quét QR xem" }),
        "card" => {
            // đầu thẻ: lời mời + số người đang xem; giữa: mã; chân: địa chỉ ngắn + mã gõ tay
            let live = q.count.filter(|c| *c > 0).map(|c| format!(r#"<span class="qrLive"><i></i>{c}</span>"#)).unwrap_or_default();
            let short = q.url.split_once("://").map(|x| x.1).unwrap_or(&q.url).trim_end_matches('/');
            let code = if q.code.is_empty() { String::new() }
                else { format!(r#"<div class="qrCode"><span>{}</span><b>{}</b></div>"#, if en { "Code" } else { "Mã" }, esc(&q.code)) };
            format!(r#"<div class="qrHead"><div class="qrTitle"><b>{}</b><span>{}</span></div>{live}<div class="qrBtns"><button id="qrMin" title="{}">–</button><button id="qrHide" title="{}">×</button></div></div><div class="qrImg">{}</div><div class="qrFoot"><div class="qrUrl">{}</div>{code}</div>"#,
                if en { "Scan to join" } else { "Quét để tham gia" },
                if en { "View slides &amp; ask questions" } else { "Xem slide &amp; đặt câu hỏi" },
                if en { "Minimize" } else { "Thu gọn" }, if en { "Hide" } else { "Ẩn" }, q.svg, esc(short))
        }
        _ => String::new(),
    }
}

fn type_label(t: &str, en: bool) -> &'static str {
    match (t, en) {
        ("single", false) => "Bình chọn", ("single", true) => "Poll",
        ("multi", false) => "Chọn nhiều", ("multi", true) => "Multiple choice",
        ("wordcloud", false) => "Đám mây từ", ("wordcloud", true) => "Word cloud",
        ("text", false) => "Ý kiến khán giả", ("text", true) => "Open answers",
        ("scale", false) => "Đánh giá", ("scale", true) => "Rating",
        _ => "",
    }
}

fn nums(v: &Value) -> Vec<u64> { v.as_array().map(|a| a.iter().map(|x| x.as_u64().unwrap_or(0)).collect()).unwrap_or_default() }

/// Thẻ kết quả câu biểu mẫu đang chiếu: (nhãn, câu hỏi, phần thân HTML, có cần thẻ rộng).
pub fn form_html(f: &Value, en: bool) -> (String, String, String, bool) {
    let kind = f["type"].as_str().unwrap_or("");
    let total = f["total"].as_u64().unwrap_or(0);
    let (qi, count) = (f["q"].as_u64().unwrap_or(0) + 1, f["count"].as_u64().unwrap_or(1));
    let mut tag = type_label(kind, en).to_string();
    if count > 1 { tag.push_str(&format!(" · {} {qi}/{count}", if en { "Q" } else { "Câu" })); }
    tag.push_str(&format!(" · {total} {}", if en { "responses" } else { "người trả lời" }));
    if f["open"].as_bool() == Some(false) { tag.push_str(if en { " · Closed" } else { " · Đã đóng" }) }
    let empty = |t: &str| format!(r#"<div class="fEmpty">{t}</div>"#);
    let wait = if en { "Waiting for answers…" } else { "Đang chờ câu trả lời…" };
    let (body, wide) = match kind {
        "single" | "multi" => {
            let counts = nums(&f["counts"]);
            let opts: Vec<String> = f["options"].as_array().map(|a| a.iter().map(s).collect()).unwrap_or_default();
            // chọn một: % trên tổng phiếu; chọn nhiều: % trên số người trả lời
            let base = if kind == "single" { counts.iter().sum::<u64>() } else { total };
            let top = counts.iter().copied().max().unwrap_or(0);
            let rows: String = opts.iter().zip(counts.iter().chain(std::iter::repeat(&0))).map(|(t, &v)| {
                let pc = if base == 0 { 0 } else { ((v as f64 / base as f64) * 100.0).round() as u64 };
                format!(r#"<div class="pbar{}"><div class="row"><span>{}</span><b>{pc}% <i>({v})</i></b></div><div class="tr"><div class="fl" style="width:{pc}%"></div></div></div>"#,
                    if v > 0 && v == top { " top" } else { "" }, esc(t))
            }).collect();
            (rows, false)
        }
        "wordcloud" => {
            let words = f["words"].as_array().cloned().unwrap_or_default();
            if words.is_empty() { (empty(wait), true) } else {
                let mx = words.iter().filter_map(|w| w["count"].as_u64()).max().unwrap_or(1).max(1);
                let spans: String = words.iter().enumerate().map(|(i, w)| {
                    let c = w["count"].as_u64().unwrap_or(1);
                    // 5 cỡ theo tần suất, màu xoay vòng
                    let lv = ((c as f64 / mx as f64) * 4.0).round() as u64 + 1;
                    format!(r#"<span class="w{lv} c{}" title="{c}">{}</span>"#, i % 5, esc(&s(&w["text"])))
                }).collect();
                (format!(r#"<div class="cloud">{spans}</div>"#), true)
            }
        }
        "text" => {
            let items = f["items"].as_array().cloned().unwrap_or_default();
            if items.is_empty() { (empty(wait), true) } else {
                let cards: String = items.iter().take(6).map(|t| format!(r#"<div class="tcard">{}</div>"#, esc(&s(&t["text"])))).collect();
                (format!(r#"<div class="tgrid">{cards}</div>"#), true)
            }
        }
        "quiz" => (quiz_body(f, en), true),
        "collect" => {
            let n = f["total"].as_u64().unwrap_or(0);
            (format!(r#"<div class="colBig"><b>{n}</b><span>{}</span></div><div class="colHint">{}</div>"#,
                if en { "people signed up" } else { "người đã đăng ký" },
                if f["open"].as_bool() == Some(false) { if en { "Sign-up closed" } else { "Đã đóng đăng ký" } } else if en { "Scan the QR code to leave your details" } else { "Quét mã QR để để lại thông tin" }), false)
        }
        "draw" => {
            let name = s(&f["name"]);
            (format!(r#"<div class="drawBox"><div class="drawLbl">{}</div><div class="drawName">{}</div></div>"#,
                if en { "Congratulations" } else { "Xin chúc mừng" }, esc(&name)), true)
        }
        "scale" => {
            let counts = nums(&f["counts"]);
            let lo = f["min"].as_u64().unwrap_or(1);
            let hi = f["max"].as_u64().unwrap_or(5);
            let mx = counts.iter().copied().max().unwrap_or(0).max(1);
            let avg = f["avg"].as_f64().map(|a| { let t = format!("{a:.1}"); if en { t } else { t.replace('.', ",") } }).unwrap_or_else(|| "–".into());
            let cols: String = counts.iter().enumerate().map(|(i, &c)| {
                let h = ((c as f64 / mx as f64) * 100.0).round() as u64;
                format!(r#"<div class="scol"><b>{c}</b><div class="sbar"><div style="height:{h}%"></div></div><span>{}</span></div>"#, lo + i as u64)
            }).collect();
            let labels = match (s(&f["minLabel"]), s(&f["maxLabel"])) {
                (a, b) if a.is_empty() && b.is_empty() => String::new(),
                (a, b) => format!(r#"<div class="slab"><span>{}</span><span>{}</span></div>"#, esc(&a), esc(&b)),
            };
            (format!(r#"<div class="savg">{avg}<small> / {hi}</small></div><div class="scols">{cols}</div>{labels}"#), false)
        }
        _ => (String::new(), false),
    };
    let q = match kind {
        "quiz" => match f["phase"].as_str() {
            Some("lobby") => s(&f["title"]),
            Some("board") => (if en { "Leaderboard" } else { "Bảng xếp hạng" }).to_string(),
            Some("final") => (if en { "Final results" } else { "Kết quả chung cuộc" }).to_string(),
            _ => s(&f["question"]["text"]),
        },
        "collect" | "draw" => s(&f["title"]),
        _ => s(&f["text"]),
    };
    let tag = match kind {
        "quiz" => {
            let (n, c) = (f["q"].as_u64().map(|x| x + 1), f["count"].as_u64().unwrap_or(0));
            let players = f["players"].as_u64().unwrap_or(0);
            match (f["phase"].as_str(), n) {
                (Some("lobby"), _) => format!("{} · {players} {}", if en { "Quiz · Join now" } else { "Đố vui · Vào chơi ngay" }, if en { "players" } else { "người chơi" }),
                (Some("final"), _) => format!("{} · {players} {}", if en { "Quiz" } else { "Đố vui" }, if en { "players" } else { "người chơi" }),
                (_, Some(n)) => format!("{} {n}/{c} · {}/{players} {}", if en { "Question" } else { "Câu" }, f["answered"].as_u64().unwrap_or(0), if en { "answered" } else { "đã trả lời" }),
                _ => String::new(),
            }
        }
        "collect" => (if en { "Sign-up" } else { "Đăng ký thông tin" }).to_string(),
        "draw" => format!("🎉 {}", if en { "Lucky draw" } else { "Quay số trúng thưởng" }),
        _ => tag,
    };
    (tag, q, body, wide)
}

/// Kiểu khung thẻ: "game" (to, giữa màn) cho đố vui và quay số; "wide"; hoặc "".
pub fn form_layout(f: &Value, wide: bool) -> &'static str {
    match f["type"].as_str() {
        Some("quiz") | Some("draw") => "game",
        _ if wide => "wide",
        _ => "",
    }
}

const SHAPES: [&str; 8] = ["▲", "◆", "●", "■", "★", "⬟", "✚", "⬢"];

fn quiz_body(f: &Value, en: bool) -> String {
    let phase = f["phase"].as_str().unwrap_or("");
    let board = |top: bool| -> String {
        let rows: String = f["board"].as_array().into_iter().flatten().enumerate().map(|(i, r)| {
            format!(r#"<div class="brow{}"><span class="bn">{}</span><span class="bname">{}</span><b>{}</b></div>"#,
                if i == 0 && top { " first" } else { "" }, i + 1, esc(&s(&r["name"])), r["score"].as_u64().unwrap_or(0))
        }).collect();
        if rows.is_empty() { format!(r#"<div class="fEmpty">{}</div>"#, if en { "No players yet." } else { "Chưa có người chơi." }) } else { format!(r#"<div class="board">{rows}</div>"#) }
    };
    match phase {
        "lobby" => {
            let names: String = f["names"].as_array().into_iter().flatten().map(|n| format!(r#"<span>{}</span>"#, esc(&s(n)))).collect();
            format!(r#"<div class="lobby"><div class="lobHint">{}</div><div class="lobNames">{names}</div></div>"#,
                if en { "Scan the QR code, pick a nickname and wait for the first question." } else { "Quét mã QR, đặt biệt danh và chờ câu hỏi đầu tiên." })
        }
        "board" | "final" => board(phase == "final"),
        _ => {
            let q = &f["question"];
            let opts: Vec<String> = q["options"].as_array().map(|a| a.iter().map(s).collect()).unwrap_or_default();
            let counts = nums(&f["counts"]);
            let correct: Vec<u64> = nums(&f["correct"]);
            let reveal = phase == "reveal";
            let tiles: String = opts.iter().enumerate().map(|(i, o)| {
                let cls = if !reveal { String::new() } else if correct.contains(&(i as u64)) { " ok".into() } else { " no".into() };
                let cnt = if reveal { format!(r#"<em>{}</em>"#, counts.get(i).copied().unwrap_or(0)) } else { String::new() };
                format!(r#"<div class="qt t{}{cls}"><i>{}</i><span>{}</span>{cnt}</div>"#, i % 8, SHAPES[i % 8], esc(o))
            }).collect();
            let cd = if phase == "question" {
                format!(r#"<div class="cd" data-deadline="{}" data-total="{}"><b>{}</b><div class="cdbar"><i></i></div></div>"#,
                    f["deadline"].as_i64().unwrap_or(0), q["seconds"].as_u64().unwrap_or(20) * 1000, q["seconds"].as_u64().unwrap_or(20))
            } else { String::new() };
            format!(r#"{cd}<div class="qtiles">{tiles}</div>"#)
        }
    }
}

// ---------------------------------------------------------------- phần chạy trong trình duyệt

struct Drag { id: i32, sx: f64, sy: f64, ox: f64, oy: f64, moved: bool }

#[derive(Default)]
struct Ov {
    look: String,
    w: f64,
    h: f64,
    /// "" | laser | pen
    mode: String,
    color: String,
    /// con trỏ đang giữ bút (pointerId)
    down: Option<i32>,
    /// điểm cuối của nét đang vẽ (px slide) + màu
    last: Option<(f64, f64, String)>,
    ink: Option<CanvasRenderingContext2d>,
    dot: Option<HtmlElement>,
    state: Option<OverlayState>,
    /// vị trí ô QR đang dùng (có thể khác state khi vừa kéo xong, chờ app cập nhật)
    qr_at: (f64, f64),
    drag: Option<Drag>,
    idle_timer: Option<i32>,
}

thread_local! { static OV: RefCell<Ov> = RefCell::new(Ov::default()); }

fn win() -> Window { web_sys::window().unwrap() }
fn doc() -> Document { win().document().unwrap() }
fn by_id(id: &str) -> Option<HtmlElement> { doc().get_element_by_id(id).and_then(|e| e.dyn_into().ok()) }
fn css(el: &HtmlElement, k: &str, v: &str) { let _ = el.style().set_property(k, v); }
fn timeout(ms: i32, f: impl FnOnce() + 'static) -> i32 {
    let cb = Closure::once_into_js(f);
    win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), ms).unwrap_or(0)
}
fn listen<E: wasm_bindgen::convert::FromWasmAbi + 'static>(t: &web_sys::EventTarget, ev: &str, f: impl FnMut(E) + 'static) {
    let c = Closure::<dyn FnMut(E)>::new(f);
    let _ = t.add_event_listener_with_callback(ev, c.as_ref().unchecked_ref());
    c.forget();
}

/// Lớp con đặt ngay dưới body (tạo nếu chưa có).
fn layer(id: &str, class: &str, html: &str) -> HtmlElement {
    if let Some(e) = by_id(id) { return e }
    let d = doc();
    let e: HtmlElement = d.create_element("div").unwrap().dyn_into().unwrap();
    e.set_id(id);
    e.set_class_name(class);
    e.set_inner_html(html);
    if let Some(b) = d.body() { let _ = b.append_child(&e); }
    e
}

/// Khung slide trên màn hình (đã co giãn), để đặt mọi thứ gắn với slide.
fn slide_rect() -> Rect {
    match doc().get_element_by_id("stage") {
        Some(s) => { let r = s.get_bounding_client_rect(); Rect { l: r.left(), t: r.top(), w: r.width(), h: r.height() } }
        None => Rect { l: 0.0, t: 0.0, w: vw(), h: vh() },
    }
}
fn vw() -> f64 { win().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(0.0) }
fn vh() -> f64 { win().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(0.0) }

// ----- mực & laser (cả hai màn)

impl Ov {
    /// Tạo canvas mực và chấm laser trong #stage (cỡ slide gốc W×H, co giãn theo sân khấu).
    fn ensure_ink(&mut self) {
        if self.ink.is_some() { return }
        let d = doc();
        let Some(stage) = d.get_element_by_id("stage") else { return };
        let Ok(c) = d.create_element("canvas").and_then(|c| c.dyn_into::<HtmlCanvasElement>().map_err(Into::into)) else { return };
        c.set_class_name("ink-layer");
        c.set_width(self.w as u32);
        c.set_height(self.h as u32);
        let _ = stage.append_child(&c);
        let dot: HtmlElement = d.create_element("div").unwrap().dyn_into().unwrap();
        dot.set_class_name("laser-dot");
        let _ = stage.append_child(&dot);
        self.ink = c.get_context("2d").ok().flatten().and_then(|x| x.dyn_into().ok());
        self.dot = Some(dot);
    }

    fn apply(&mut self, ev: &DrawEv) {
        self.ensure_ink();
        let (w, h) = (self.w, self.h);
        let (r_dot, lw) = pen_sizes(w);
        match ev {
            DrawEv::Clear => {
                if let Some(cx) = &self.ink { cx.clear_rect(0.0, 0.0, w, h) }
                self.last = None;
            }
            DrawEv::Start { x, y, color } => {
                let (px, py) = (x * w, y * h);
                if let Some(cx) = &self.ink {
                    cx.set_fill_style_str(color);
                    cx.begin_path();
                    let _ = cx.arc(px, py, r_dot, 0.0, std::f64::consts::TAU);
                    cx.fill();
                }
                self.last = Some((px, py, color.clone()));
            }
            DrawEv::Move { x, y } => {
                let Some((lx, ly, col)) = self.last.take() else { return };
                let (px, py) = (x * w, y * h);
                if let Some(cx) = &self.ink {
                    cx.set_stroke_style_str(&col);
                    cx.set_line_width(lw);
                    cx.set_line_cap("round");
                    cx.set_line_join("round");
                    cx.begin_path();
                    cx.move_to(lx, ly);
                    cx.line_to(px, py);
                    cx.stroke();
                }
                self.last = Some((px, py, col));
            }
            DrawEv::End => self.last = None,
            DrawEv::Laser(p) => if let Some(dot) = &self.dot {
                match p {
                    None => css(dot, "display", "none"),
                    Some((x, y)) => {
                        css(dot, "display", "block");
                        css(dot, "left", &format!("{}%", x * 100.0));
                        css(dot, "top", &format!("{}%", y * 100.0));
                    }
                }
            },
        }
    }
}

/// Người trình bày vẽ: hiện ngay tại chỗ rồi báo app chuyển đi.
fn emit(ev: DrawEv) {
    OV.with(|o| o.borrow_mut().apply(&ev));
    crate::post(&draw_message(&ev));
}

/// Đang bật laser hoặc bút vẽ (stage.rs dùng để không biến cú bấm thành "slide sau").
pub fn drawing() -> bool { OV.with(|o| !o.borrow().mode.is_empty()) }

fn on_pointer_down(e: PointerEvent) {
    let (mode, color) = OV.with(|o| { let o = o.borrow(); (o.mode.clone(), o.color.clone()) });
    if mode.is_empty() || e.button() != 0 { return }
    e.prevent_default();
    if mode != "pen" { return }
    if let Some(t) = e.current_target().and_then(|t| t.dyn_into::<Element>().ok()) { let _ = t.set_pointer_capture(e.pointer_id()); }
    OV.with(|o| o.borrow_mut().down = Some(e.pointer_id()));
    let (x, y) = norm_point(e.client_x() as f64, e.client_y() as f64, slide_rect());
    emit(DrawEv::Start { x, y, color });
}

fn on_pointer_move(e: PointerEvent) {
    let (mode, down) = OV.with(|o| { let o = o.borrow(); (o.mode.clone(), o.down) });
    if mode.is_empty() { return }
    let (x, y) = norm_point(e.client_x() as f64, e.client_y() as f64, slide_rect());
    if mode == "laser" { emit(DrawEv::Laser(Some((x, y)))) }
    else if mode == "pen" && down == Some(e.pointer_id()) { emit(DrawEv::Move { x, y }) }
}

fn on_pointer_up(e: PointerEvent) {
    let was = OV.with(|o| { let mut o = o.borrow_mut(); if o.down == Some(e.pointer_id()) { o.down.take() } else { None } });
    if was.is_some() { emit(DrawEv::End) }
}

fn on_pointer_leave(_: PointerEvent) {
    if OV.with(|o| o.borrow().mode == "laser") { emit(DrawEv::Laser(None)) }
}

// ----- ô QR (màn chiếu)

fn place_qr() {
    let Some(el) = by_id("qrFloat") else { return };
    let (nx, ny, hidden) = OV.with(|o| { let o = o.borrow(); (o.qr_at.0, o.qr_at.1, o.state.as_ref().is_none_or(|s| s.qr.mode == "hidden")) });
    if hidden { return }
    let (ew, eh) = (el.offset_width() as f64, el.offset_height() as f64);
    let (x, y) = qr_place(nx, ny, slide_rect(), vw(), vh(), if ew > 0.0 { ew } else { 200.0 }, if eh > 0.0 { eh } else { 40.0 });
    css(&el, "left", &format!("{x}px"));
    css(&el, "top", &format!("{y}px"));
}

fn render_qr(q: &Qr, en: bool) {
    let el = layer("qrFloat", "", "");
    if q.mode == "hidden" {
        el.set_class_name("");
        el.set_inner_html("");
        css(&el, "display", "none");
        return;
    }
    css(&el, "display", "");
    el.set_class_name(&q.mode);
    el.set_inner_html(&qr_html(q, en));
}

fn qr_events(el: &HtmlElement) {
    // nút thu gọn / ẩn trên thẻ
    listen(el, "click", |e: web_sys::MouseEvent| {
        let Some(t) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
        let Ok(Some(b)) = t.closest("button") else { return };
        e.stop_propagation();
        match b.id().as_str() { "qrMin" => crate::post(&qrmode_message("pill")), "qrHide" => crate::post(&qrmode_message("hidden")), _ => {} }
    });
    listen(el, "pointerdown", |e: PointerEvent| {
        if e.button() != 0 { return }
        if let Some(t) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) { if matches!(t.closest("button"), Ok(Some(_))) { return } }
        e.prevent_default();
        e.stop_propagation();
        let Some(el) = by_id("qrFloat") else { return };
        let _ = el.set_pointer_capture(e.pointer_id());
        let r = el.get_bounding_client_rect();
        OV.with(|o| o.borrow_mut().drag = Some(Drag { id: e.pointer_id(), sx: e.client_x() as f64, sy: e.client_y() as f64, ox: r.left(), oy: r.top(), moved: false }));
    });
    listen(el, "pointermove", |e: PointerEvent| {
        let Some(el) = by_id("qrFloat") else { return };
        let pos = OV.with(|o| {
            let mut o = o.borrow_mut();
            let d = o.drag.as_mut().filter(|d| d.id == e.pointer_id())?;
            let (dx, dy) = (e.client_x() as f64 - d.sx, e.client_y() as f64 - d.sy);
            if dx.abs() > 4.0 || dy.abs() > 4.0 { d.moved = true }
            d.moved.then_some((d.ox + dx, d.oy + dy))
        });
        let Some((x, y)) = pos else { return };
        let (ew, eh) = (el.offset_width() as f64, el.offset_height() as f64);
        let x = x.min(vw() - ew - 12.0).max(12.0);
        let y = y.min(vh() - eh - 12.0).max(12.0);
        css(&el, "left", &format!("{x}px"));
        css(&el, "top", &format!("{y}px"));
    });
    let up = |e: PointerEvent| {
        let Some(d) = OV.with(|o| { let mut o = o.borrow_mut(); if o.drag.as_ref().is_some_and(|d| d.id == e.pointer_id()) { o.drag.take() } else { None } }) else { return };
        let Some(el) = by_id("qrFloat") else { return };
        if d.moved {
            let r = el.get_bounding_client_rect();
            let (x, y) = qr_norm(r.left(), r.top(), r.width(), r.height(), slide_rect());
            OV.with(|o| o.borrow_mut().qr_at = (x, y));
            crate::post(&qrpos_message(x, y));
        } else if el.class_name() == "pill" && e.type_() == "pointerup" {
            crate::post(&qrmode_message("card"));
        }
    };
    listen(el, "pointerup", up);
    listen(el, "pointercancel", up);
}

fn render_spot(sp: Option<&Spot>, en: bool) {
    let el = layer("qaSpot", "stageCard", r#"<div class="tag"></div><div class="txt"></div><div class="who"></div>"#);
    let _ = el.class_list().toggle_with_force("on", sp.is_some());
    let Some(sp) = sp else { return };
    let set = |sel: &str, t: &str| if let Ok(Some(e)) = el.query_selector(sel) { e.set_text_content(Some(t)) };
    set(".tag", if en { "Audience Question" } else { "Câu hỏi khán giả" });
    set(".txt", &sp.text);
    let who = if sp.author.trim().is_empty() { if en { "Anonymous" } else { "Ẩn danh" } } else { sp.author.as_str() };
    set(".who", &format!("— {who}"));
}

fn render_form(f: Option<&Value>, en: bool) {
    let el = layer("pollSpot", "stageCard", r#"<div class="tag"></div><div class="q"></div><div class="opts"></div>"#);
    let _ = el.class_list().toggle_with_force("on", f.is_some());
    let Some(f) = f else { return };
    let (tag, q, body, wide) = form_html(f, en);
    let lay = form_layout(f, wide);
    let _ = el.class_list().toggle_with_force("wide", lay == "wide");
    let _ = el.class_list().toggle_with_force("game", lay == "game");
    if let Ok(Some(e)) = el.query_selector(".tag") { e.set_text_content(Some(&tag)) }
    if let Ok(Some(e)) = el.query_selector(".q") { e.set_text_content(Some(&q)) }
    if let Ok(Some(e)) = el.query_selector(".opts") { e.set_inner_html(&body) }
    let gen = CD_GEN.with(|g| { let n = g.get() + 1; g.set(n); n });
    countdown(gen);
}

thread_local! { static CD_GEN: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }

/// Đồng hồ đếm ngược của câu đố (theo `data-deadline`, cùng đồng hồ với app). Vòng cũ tự dừng khi vẽ lại.
fn countdown(gen: u32) {
    if CD_GEN.with(|g| g.get()) != gen { return }
    let Some(cd) = doc().query_selector("#pollSpot .cd").ok().flatten() else { return };
    let num = |k: &str| cd.get_attribute(k).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
    let (deadline, total) = (num("data-deadline"), num("data-total").max(1.0));
    let remain = (deadline - js_sys::Date::now()).max(0.0);
    if let Ok(Some(b)) = cd.query_selector("b") { b.set_text_content(Some(&format!("{}", (remain / 1000.0).ceil() as u64))) }
    if let Ok(Some(i)) = cd.query_selector(".cdbar i") {
        if let Ok(i) = i.dyn_into::<HtmlElement>() { css(&i, "width", &format!("{:.1}%", remain / total * 100.0)) }
    }
    let _ = cd.class_list().toggle_with_force("low", remain < 5000.0);
    if remain > 0.0 { timeout(200, move || countdown(gen)); }
}

// ---------------------------------------------------------------- hàm xuất cho app

/// Trạng thái lớp phủ màn chiếu (JSON, xem `parse_state`). Gọi lặp lại với cùng trạng thái thì không làm gì.
#[wasm_bindgen]
pub fn overlay(state_json: &str) {
    let Some(next) = parse_state(state_json) else { return };
    let (ch, dragging) = OV.with(|o| { let o = o.borrow(); (diff(o.state.as_ref(), &next), o.drag.is_some()) });
    if ch == Changes::default() { return }
    if ch.qr_pos && !dragging { OV.with(|o| o.borrow_mut().qr_at = (next.qr.x, next.qr.y)) }
    let en = next.en;
    if ch.qr_dom { render_qr(&next.qr, en) }
    if ch.spot { render_spot(next.spotlight.as_ref(), en) }
    if ch.form { render_form(next.form.as_ref(), en) }
    OV.with(|o| o.borrow_mut().state = Some(next));
    if (ch.qr_dom || ch.qr_pos) && !dragging { place_qr() }
}

/// Một biểu tượng cảm xúc bay lên (màn chiếu và màn người trình bày).
#[wasm_bindgen]
pub fn react(emoji: &str) {
    let presenter = OV.with(|o| o.borrow().look == "presenter");
    let (class, max, base, span, life) = if presenter { ("p-react-bubble", 16, 20.0, 110.0, 2500) } else { ("react-bubble", 20, 32.0, 140.0, 2700) };
    let lay = layer("reactLayer", "", "");
    if lay.child_element_count() > max { if let Some(f) = lay.first_element_child() { f.remove() } }
    let Ok(b) = doc().create_element("div") else { return };
    b.set_class_name(class);
    b.set_text_content(Some(&emoji.chars().take(16).collect::<String>()));
    let b: HtmlElement = b.unchecked_into();
    css(&b, "right", &format!("{}px", base + (js_sys::Math::random() * span).round()));
    let _ = lay.append_child(&b);
    timeout(life, move || b.remove());
}

/// Bật/tắt bút trên màn người trình bày: `mode` = "" | "laser" | "pen"; `color` = màu bút vẽ.
#[wasm_bindgen]
pub fn draw_mode(mode: &str, color: &str) {
    let mode = if matches!(mode, "laser" | "pen") { mode } else { "" };
    let (was_laser, was_down) = OV.with(|o| {
        let mut o = o.borrow_mut();
        let was = o.mode == "laser" && mode != "laser";
        o.mode = mode.to_string();
        o.color = if color.is_empty() { PEN_COLOR.into() } else { color.chars().take(20).collect() };
        (was, if mode != "pen" { o.down.take() } else { None })
    });
    if let Some(c) = by_id("cover") {
        let _ = c.class_list().toggle_with_force("drawing", mode == "pen");
        let _ = c.class_list().toggle_with_force("lasering", mode == "laser");
    }
    if was_down.is_some() { emit(DrawEv::End) }
    // tắt laser: giấu chấm ở đây và báo màn chiếu giấu theo
    if was_laser { emit(DrawEv::Laser(None)) }
}

/// Vẽ một sự kiện từ người trình bày (JSON dạng Electron, xem `DrawEv`).
#[wasm_bindgen]
pub fn draw(ev_json: &str) {
    if let Some(ev) = DrawEv::parse(ev_json) { OV.with(|o| o.borrow_mut().apply(&ev)) }
}

/// Xoá nét vẽ trên sân khấu này (không báo app).
#[wasm_bindgen]
pub fn clear_ink() { OV.with(|o| o.borrow_mut().apply(&DrawEv::Clear)) }

/// Hiện lại con trỏ chuột trên màn chiếu và hẹn tự ẩn sau 1,8 giây đứng yên.
pub(crate) fn wake_cursor() {
    if OV.with(|o| o.borrow().look != "audience") { return }
    if let Some(b) = doc().body() { let _ = b.class_list().remove_1("idle"); }
    let id = timeout(1800, || if let Some(b) = doc().body() { let _ = b.class_list().add_1("idle"); });
    OV.with(|o| { if let Some(old) = o.borrow_mut().idle_timer.replace(id) { win().clear_timeout_with_handle(old) } });
}

/// Gọi từ `stage::boot`: gắn bắt con trỏ (người trình bày) hoặc ô QR, ẩn con trỏ khi đứng yên (màn chiếu).
pub fn boot(look: &str, w: f64, h: f64) {
    OV.with(|o| { let mut o = o.borrow_mut(); o.look = look.into(); o.w = w; o.h = h; o.color = PEN_COLOR.into(); o.qr_at = QR_POS; });
    let w = win();
    if look == "presenter" {
        if let Some(c) = by_id("cover") {
            listen(&c, "pointerdown", on_pointer_down);
            listen(&c, "pointermove", on_pointer_move);
            listen(&c, "pointerup", on_pointer_up);
            listen(&c, "pointercancel", on_pointer_up);
            listen(&c, "pointerleave", on_pointer_leave);
        }
    }
    if look == "audience" {
        let q = layer("qrFloat", "", "");
        css(&q, "display", "none");
        qr_events(&q);
        listen(&w, "resize", |_: web_sys::Event| place_qr());
        if let Some(b) = doc().body() { let _ = b.class_list().add_1("idle"); }
        // con trỏ đứng yên 1,8 giây thì ẩn
        listen(&w, "mousemove", |_: web_sys::MouseEvent| wake_cursor());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draw_events_round_trip() {
        for s in [r#"{"type":"laser","x":0.25,"y":0.5,"on":true}"#, r#"{"type":"laser","on":false}"#,
                  r##"{"type":"start","x":0.1,"y":0.2,"color":"#00ff00"}"##, r#"{"type":"move","x":1.0,"y":0.0}"#,
                  r#"{"type":"end"}"#, r#"{"type":"clear"}"#] {
            let v: Value = serde_json::from_str(s).unwrap();
            let ev = DrawEv::from_value(&v).unwrap();
            assert_eq!(DrawEv::from_value(&ev.to_value()).unwrap(), ev);
            assert_eq!(ev.to_value(), v, "{s}");
        }
        assert_eq!(DrawEv::parse(r#"{"type":"start","x":2,"y":-1}"#), Some(DrawEv::Start { x: 1.0, y: 0.0, color: PEN_COLOR.into() }));
        assert_eq!(DrawEv::parse(r#"{"type":"laser","x":0.5}"#), Some(DrawEv::Laser(None)));
        assert_eq!(DrawEv::parse(r#"{"type":"laser","x":0.5,"on":true}"#), None);
        assert_eq!(DrawEv::parse(r#"{"type":"move"}"#), None);
        assert_eq!(DrawEv::parse(r#"{"type":"boom"}"#), None);
        assert_eq!(DrawEv::parse("không phải json"), None);
    }

    #[test]
    fn messages() {
        let m: Value = serde_json::from_str(&draw_message(&DrawEv::Move { x: 0.123456, y: 0.5 })).unwrap();
        assert_eq!(m, json!({ "kind": "draw", "ev": { "type": "move", "x": 0.1235, "y": 0.5 } }));
        let m: Value = serde_json::from_str(&qrpos_message(0.9, 0.333333)).unwrap();
        assert_eq!(m, json!({ "kind": "qrpos", "x": 0.9, "y": 0.3333 }));
        assert_eq!(qrmode_message("card"), r#"{"kind":"qrmode","mode":"card"}"#);
    }

    #[test]
    fn normalise_to_slide() {
        let r = Rect { l: 100.0, t: 50.0, w: 800.0, h: 450.0 };
        assert_eq!(norm_point(500.0, 275.0, r), (0.5, 0.5));
        assert_eq!(norm_point(0.0, 999.0, r), (0.0, 1.0));
        assert_eq!(norm_point(5.0, 5.0, Rect { l: 0.0, t: 0.0, w: 0.0, h: 0.0 }), (0.0, 0.0));
    }

    #[test]
    fn qr_position() {
        let slide = Rect { l: 0.0, t: 60.0, w: 1920.0, h: 1080.0 };
        // tâm ở 50%/50% của slide
        assert_eq!(qr_place(0.5, 0.5, slide, 1920.0, 1200.0, 200.0, 40.0), (860.0, 580.0));
        // sát mép phải thì kẹp cách 12 px; đáy slide còn cách đáy cửa sổ 60 px
        assert_eq!(qr_place(1.0, 1.0, slide, 1920.0, 1200.0, 200.0, 40.0), (1708.0, 1120.0));
        assert_eq!(qr_place(0.0, 0.0, slide, 1920.0, 1200.0, 200.0, 40.0), (12.0, 40.0));
        // quay ngược ra vị trí chuẩn hoá
        assert_eq!(qr_norm(860.0, 580.0, 200.0, 40.0, slide), (0.5, 0.5));
    }

    #[test]
    fn percents_and_sizes() {
        assert_eq!(poll_percents(&[1, 2]), (3, vec![33, 67]));
        assert_eq!(poll_percents(&[0, 0]), (0, vec![0, 0]));
        assert_eq!(poll_percents(&[]), (0, vec![]));
        assert_eq!(pen_sizes(1920.0), (1920.0 * 0.0022, 1920.0 * 0.0038));
        assert_eq!(pen_sizes(800.0), (3.0, 5.0));
        assert!(click_allowed("", 0) && !click_allowed("pen", 0) && !click_allowed("laser", 0) && click_allowed("pen", 2));
    }

    #[test]
    fn parse_and_diff_state() {
        let a = parse_state(r#"{"qr":{"mode":"card","svg":"<svg/>","url":"http://x/a?b=1&c","code":"AB12","x":0.5,"y":0.4},
            "spotlight":{"author":"","text":"Hỏi gì?"},"form":{"type":"single","text":"Q","options":["A","<B>"],"counts":[1,3],"total":4,"open":false},"lang":"vi"}"#).unwrap();
        assert_eq!((a.qr.mode.as_str(), a.qr.x, a.qr.y, a.en), ("card", 0.5, 0.4, false));
        assert_eq!(a.form.as_ref().unwrap()["counts"][1], 3);
        assert_eq!(diff(None, &a), Changes { qr_dom: true, qr_pos: true, spot: true, form: true });
        assert_eq!(diff(Some(&a), &a), Changes::default());
        let mut b = a.clone(); b.qr.x = 0.6;
        assert_eq!(diff(Some(&a), &b), Changes { qr_pos: true, ..Default::default() });
        let mut c = a.clone(); c.form.as_mut().unwrap()["counts"][0] = 2.into();
        assert_eq!(diff(Some(&a), &c), Changes { form: true, ..Default::default() });
        let mut d = a.clone(); d.en = true;
        assert_eq!(diff(Some(&a), &d), Changes { qr_dom: true, qr_pos: true, spot: true, form: true });

        let e = parse_state(r#"{"qr":{"mode":"weird"},"spotlight":null,"form":{"x":1}}"#).unwrap();
        assert_eq!((e.qr.mode.as_str(), (e.qr.x, e.qr.y)), ("hidden", QR_POS));
        assert!(e.spotlight.is_none() && e.form.is_none());
        assert!(parse_state("[").is_none());
    }

    #[test]
    fn html_is_escaped() {
        let a = parse_state(r#"{"qr":{"mode":"card","svg":"<svg/>","url":"http://x/?a=1&b","code":"<x>"},"lang":"en"}"#).unwrap();
        let h = qr_html(&a.qr, a.en);
        assert!(h.contains("<svg/>") && h.contains(">x/?a=1&amp;b<") && h.contains("&lt;x&gt;") && h.contains("Scan to join"));
        let mut pill = a.qr.clone(); pill.mode = "pill".into(); pill.count = Some(4);
        assert!(qr_html(&pill, false).ends_with("<span>Quét QR xem (4)</span>"));
        pill.mode = "hidden".into();
        assert_eq!(qr_html(&pill, false), "");
        let p = json!({ "type": "single", "text": "Q", "options": ["<b>", "c"], "counts": [1, 3], "total": 4, "open": false, "q": 0, "count": 1 });
        let (tag, q, rows, wide) = form_html(&p, false);
        assert_eq!((tag.as_str(), q.as_str(), wide), ("Bình chọn · 4 người trả lời · Đã đóng", "Q", false));
        assert!(rows.contains("&lt;b&gt;") && rows.contains("25% <i>(1)</i>") && rows.contains("width:75%") && rows.contains("pbar top"));
        // chọn nhiều: % theo số người
        let m = json!({ "type": "multi", "text": "M", "options": ["a", "b"], "counts": [2, 1], "total": 2, "q": 1, "count": 3 });
        let (tag, _, rows, _) = form_html(&m, true);
        assert_eq!(tag, "Multiple choice · Q 2/3 · 2 responses");
        assert!(rows.contains("100% <i>(2)</i>") && rows.contains("50% <i>(1)</i>"));
        let w = json!({ "type": "wordcloud", "text": "W", "words": [{ "text": "<vui>", "count": 4 }, { "text": "mệt", "count": 1 }], "total": 3 });
        let (_, _, body, wide) = form_html(&w, false);
        assert!(wide && body.contains(r#"class="w5 c0""#) && body.contains("&lt;vui&gt;") && body.contains(r#"class="w2 c1""#));
        let t = json!({ "type": "text", "text": "T", "items": [], "total": 0 });
        assert!(form_html(&t, false).2.contains("Đang chờ"));
        let r = json!({ "type": "scale", "text": "R", "min": 1, "max": 5, "counts": [0, 0, 1, 1, 2], "avg": 4.25, "total": 4, "minLabel": "Tệ", "maxLabel": "" });
        let (_, _, body, _) = form_html(&r, false);
        assert!(body.contains("4,2") || body.contains("4,3"));
        assert!(body.contains("height:100%") && body.contains("height:50%") && body.contains("<span>Tệ</span>"));
    }

    #[test]
    fn the_do_vui_thu_thap_quay_so() {
        let lobby = json!({ "type": "quiz", "phase": "lobby", "title": "Đố <vui>", "players": 2, "names": ["Mèo", "<b>"], "count": 3 });
        let (tag, q, body, wide) = form_html(&lobby, false);
        assert_eq!((tag.as_str(), q.as_str()), ("Đố vui · Vào chơi ngay · 2 người chơi", "Đố <vui>"));
        assert!(body.contains("<span>Mèo</span>") && body.contains("&lt;b&gt;"));
        assert_eq!(form_layout(&lobby, wide), "game");
        let qq = json!({ "type": "quiz", "phase": "question", "players": 3, "answered": 1, "q": 0, "count": 2, "deadline": 1234,
            "question": { "text": "2+2?", "options": ["3", "4"], "seconds": 20 } });
        let (tag, q, body, _) = form_html(&qq, false);
        assert_eq!((tag.as_str(), q.as_str()), ("Câu 1/2 · 1/3 đã trả lời", "2+2?"));
        assert!(body.contains(r#"data-deadline="1234""#) && body.contains(r#"class="qt t1""#) && !body.contains(" ok"));
        let mut rv = qq.clone();
        rv["phase"] = json!("reveal");
        rv["counts"] = json!([1, 2]);
        rv["correct"] = json!([1]);
        let (_, _, body, _) = form_html(&rv, false);
        assert!(body.contains(r#"class="qt t1 ok""#) && body.contains(r#"class="qt t0 no""#) && body.contains("<em>2</em>") && !body.contains("cd"));
        let b = json!({ "type": "quiz", "phase": "final", "board": [{ "name": "A", "score": 1900 }, { "name": "B", "score": 0 }] });
        let (_, q, body, _) = form_html(&b, true);
        assert_eq!(q, "Final results");
        assert!(body.contains(r#"brow first"#) && body.contains("<b>1900</b>"));
        let c = json!({ "type": "collect", "title": "Đăng ký", "total": 7, "open": true });
        let (tag, _, body, wide) = form_html(&c, false);
        assert_eq!(tag, "Đăng ký thông tin");
        assert!(body.contains("<b>7</b>"));
        assert_eq!(form_layout(&c, wide), "");
        let d = json!({ "type": "draw", "title": "T", "name": "Nguyễn <A>" });
        let (_, _, body, _) = form_html(&d, false);
        assert!(body.contains("Nguyễn &lt;A&gt;"));
    }
}
