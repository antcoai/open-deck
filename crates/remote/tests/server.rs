//! Máy chủ thật trên 127.0.0.1:0, gọi bằng reqwest (không ra Internet).

use remote::*;
use serde_json::{json, Value};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;
use tokio::sync::mpsc::UnboundedReceiver;

struct T {
    srv: RemoteServer,
    ev: UnboundedReceiver<RemoteEvent>,
    base: String,
    c: reqwest::Client,
    _dir: tempfile::TempDir,
    audience: SharedAudience,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_path_buf();
    std::fs::create_dir_all(root.join("slides")).unwrap();
    for i in 1..=3 {
        std::fs::write(
            root.join(format!("slides/0{i}.html")),
            format!("<html><head><title>S{i}</title></head><body><h1>Slide {i}</h1><aside class=\"notes\">ghi chú bí mật {i}</aside></body></html>"),
        ).unwrap();
    }
    std::fs::write(root.join("logo.png"), b"\x89PNG").unwrap();
    std::fs::write(dir.path().join("secret.txt"), b"x").unwrap();
    let audience = AudienceState::shared();
    let cfg = RemoteConfig {
        bind: SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0),
        lan_ip: Some(IpAddr::V4(Ipv4Addr::LOCALHOST)),
        audience: audience.clone(),
    };
    let (srv, ev) = RemoteServer::start(cfg).await.unwrap();
    srv.set_deck(Some(RemoteDeck {
        id: "d1".into(),
        title: "Bộ thử".into(),
        size: (1920, 1080),
        root,
        slides: (1..=3).map(|i| RemoteSlide { file: format!("slides/0{i}.html"), title: format!("Tiêu đề {i}"), notes: format!("ghi chú {i}") }).collect(),
    }));
    srv.broadcast(&Snapshot { total: 3, ..Default::default() });
    let base = format!("http://127.0.0.1:{}", srv.port());
    T { srv, ev, base, c: reqwest::Client::new(), _dir: dir, audience }
}

impl T {
    async fn get(&self, path: &str) -> (u16, String) {
        let r = self.c.get(format!("{}{}", self.base, path)).send().await.unwrap();
        (r.status().as_u16(), r.text().await.unwrap())
    }
    async fn post(&self, path: &str, body: Value, ip: &str) -> (u16, Value) {
        let r = self.c.post(format!("{}{}", self.base, path)).header("x-forwarded-for", ip).body(body.to_string()).send().await.unwrap();
        let s = r.status().as_u16();
        (s, serde_json::from_str(&r.text().await.unwrap()).unwrap_or(Value::Null))
    }
    fn tok(&self) -> String { self.srv.token().to_string() }
    fn code(&self) -> String { self.srv.audience_code().to_string() }
    fn next_event(&mut self) -> Option<RemoteEvent> {
        loop {
            match self.ev.try_recv() {
                Ok(RemoteEvent::ClientsChanged { .. }) => continue,
                Ok(e) => return Some(e),
                Err(_) => return None,
            }
        }
    }
}

#[tokio::test]
async fn auth_routes() {
    let t = setup().await;
    assert_eq!(t.get("/health").await, (200, "ok".into()));
    assert_eq!(t.get("/?t=nope").await.0, 403);
    assert_eq!(t.get("/").await.0, 403);
    assert_eq!(t.get("/state").await.0, 403);
    let (s, body) = t.get(&format!("/?t={}", t.tok())).await;
    assert_eq!(s, 200);
    assert!(body.contains(&format!("const token = \"{}\";", t.tok())));
    assert_eq!(t.get("/watch?k=000000").await.0, 403);
    assert_eq!(t.get("/watch/state").await.0, 403);
    assert_eq!(t.get(&format!("/watch/{}/deck/d1/slides/01.html", "abcabc")).await.0, 403);
    let (s, body) = t.get(&format!("/watch?k={}", t.code())).await;
    assert_eq!(s, 200);
    assert!(body.contains(&format!("const k = \"{}\";", t.code())));
    // mã khán giả không mở được trang diễn giả
    assert_eq!(t.get(&format!("/?t={}", t.code())).await.0, 403);
    let info = t.srv.info();
    assert!(info.running && info.presenter_url.ends_with(&format!("/?t={}", t.tok())) && info.audience_qr_svg.starts_with("<svg"));
    let v = serde_json::to_value(&info).unwrap();
    assert!(v.get("url").is_some() && v.get("qrSvg").is_some() && v.get("audienceCount").is_some());
    let info = t.srv.set_public_base(Some("https://x.trycloudflare.com/"));
    assert_eq!(info.audience_url, format!("https://x.trycloudflare.com/watch?k={}", t.code()));
    assert_eq!(info.lan_audience_url, format!("http://127.0.0.1:{}/watch?k={}", t.srv.port(), t.code()));
    t.srv.stop().await;
}

#[tokio::test]
async fn notes_stripped_and_max_reached_gate() {
    let t = setup().await;
    let k = t.code();
    // khán giả: không có ghi chú, tên slide chưa tới bị ẩn
    let (_, st) = t.get(&format!("/watch/state?k={k}")).await;
    let st: Value = serde_json::from_str(&st).unwrap();
    assert!(!st.to_string().contains("ghi chú"));
    assert_eq!(st["deck"]["slides"][0]["title"], "Tiêu đề 1");
    assert_eq!(st["deck"]["slides"][1]["title"], "");
    assert_eq!(st["deck"]["size"], json!([1920, 1080]));
    // diễn giả thấy ghi chú
    let (_, ps) = t.get(&format!("/state?t={}", t.tok())).await;
    let ps: Value = serde_json::from_str(&ps).unwrap();
    assert_eq!(ps["deck"]["slides"][1]["notes"], "ghi chú 2");
    assert_eq!(ps["state"]["audienceCount"], 0);

    let (s, html) = t.get(&format!("/watch/{k}/deck/d1/slides/01.html")).await;
    assert_eq!(s, 200);
    assert!(!html.contains("bí mật") && html.contains("aside.notes{display:none!important}</style></head>"));
    assert_eq!(t.get(&format!("/watch/{k}/deck/d1/slides/02.html")).await.0, 403);
    // dạng cũ /watch/deck/<id>/… với ?k=
    assert_eq!(t.get(&format!("/watch/deck/d1/slides/02.html?k={k}")).await.0, 403);
    assert_eq!(t.get(&format!("/watch/deck/d1/slides/01.html?k={k}")).await.0, 200);
    let r = t.c.get(format!("{}/watch/{k}/deck/d1/logo.png", t.base)).send().await.unwrap();
    assert_eq!(r.headers()["content-type"], "image/png");
    assert_eq!(t.get(&format!("/watch/{k}/deck/other/slides/01.html")).await.0, 404);
    assert_eq!(t.get(&format!("/watch/{k}/deck/d1/slides%2F..%2F..%2Fsecret.txt")).await.0, 404);
    assert_eq!(t.get(&format!("/watch/{k}/deck/d1/nope.png")).await.0, 404);

    // chiếu tới slide 3 rồi quay về 1: vẫn xem lại được 2 và 3
    t.srv.broadcast(&Snapshot { index: 2, total: 3, ..Default::default() });
    t.srv.broadcast(&Snapshot { index: 0, max_reached: 2, total: 3, ..Default::default() });
    assert_eq!(t.get(&format!("/watch/{k}/deck/d1/slides/03.html")).await.0, 200);
    t.srv.stop().await;
}

#[tokio::test]
async fn cmd_whitelist() {
    let mut t = setup().await;
    let path = format!("/cmd?t={}", t.tok());
    let (s, j) = t.post(&path, json!({ "type": "goto", "arg": 2 }), "1.1.1.1").await;
    assert_eq!((s, j), (200, json!({ "ok": true })));
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(t.next_event(), Some(RemoteEvent::Cmd { name: "goto".into(), arg: json!(2) }));
    for bad in ["start", "edit", "setAudienceDisplay", "pollCreate", "formOpen", ""] {
        let (s, j) = t.post(&path, json!({ "type": bad }), "1.1.1.1").await;
        assert_eq!((s, j), (400, json!({ "ok": false, "error": "Unsupported cmd" })), "{bad}");
    }
    assert_eq!(t.next_event(), None);
    let r = t.c.post(format!("{}{}", t.base, path)).body("{oops").send().await.unwrap();
    assert_eq!(r.status().as_u16(), 400);
    // không có token → 403
    assert_eq!(t.post("/cmd", json!({ "type": "next" }), "1.1.1.1").await.0, 403);
    // qa*/poll* của diễn giả: app chuyển cho AudienceState
    let q = t.audience.lock().unwrap().submit_question("A", "Hỏi?");
    {
    let mut a = t.audience.lock().unwrap();
    assert!(a.apply_cmd("qaSpotlight", &json!(q.id)));
    assert!(a.qa_list[0].spotlight);
    a.apply_cmd("qaAnswer", &json!(q.id));
    assert!(a.qa_list[0].answered && !a.qa_list[0].spotlight);
    a.apply_cmd("qaDelete", &json!(q.id));
    assert!(a.qa_list.is_empty());
    assert!(!a.apply_cmd("next", &Value::Null));
    }
    t.srv.stop().await;
}

#[tokio::test]
async fn questions_reactions_and_cap() {
    let mut t = setup().await;
    let k = t.code();
    let qa = format!("/watch/qa?k={k}");
    let (s, j) = t.post(&qa, json!({ "author": "  Lan ", "text": " Bao giờ ra mắt? " }), "10.0.0.1").await;
    assert_eq!((s, j), (200, json!({ "ok": true })));
    assert_eq!(t.post(&qa, json!({ "text": "lần nữa" }), "10.0.0.1").await.0, 429);
    assert_eq!(t.post(&qa, json!({ "text": "   " }), "10.0.0.2").await.0, 400);
    tokio::time::sleep(Duration::from_millis(20)).await;
    match t.next_event() {
        Some(RemoteEvent::Question(q)) => assert_eq!((q.author.as_str(), q.text.as_str()), ("Lan", "Bao giờ ra mắt?")),
        e => panic!("{e:?}"),
    }
    assert_eq!(t.audience.lock().unwrap().qa_list.len(), 1);
    // câu chưa chiếu không tới khán giả, câu đang chiếu thì có
    let (_, st) = t.get(&format!("/watch/state?k={k}")).await;
    assert!(!st.contains("Bao giờ"));
    let id = t.audience.lock().unwrap().qa_list[0].id.clone();
    t.audience.lock().unwrap().qa_spotlight(&id);
    t.srv.broadcast(&Snapshot::default());
    let (_, st) = t.get(&format!("/watch/state?k={k}")).await;
    assert!(st.contains("Bao giờ"));
    // khoá Q&A
    t.srv.broadcast(&Snapshot { qa_open: false, ..Default::default() });
    assert_eq!(t.post(&qa, json!({ "text": "x" }), "10.0.0.3").await.0, 403);
    // giới hạn 200 câu, câu mới ở đầu
    {
        let mut a = t.audience.lock().unwrap();
        for i in 0..205 { a.submit_question("", &format!("q{i}")); }
        assert_eq!(a.qa_list.len(), QA_MAX);
        assert_eq!(a.qa_list[0].text, "q204");
    }
    // cảm xúc
    let react = format!("/watch/react?k={k}");
    assert_eq!(t.post(&react, json!({ "emoji": "🤡" }), "10.0.0.9").await.0, 400);
    assert_eq!(t.post(&react, json!({ "emoji": "👏" }), "10.0.0.9").await.0, 200);
    assert_eq!(t.post(&react, json!({ "emoji": "👏" }), "10.0.0.9").await.0, 429);
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert!(matches!(t.next_event(), Some(RemoteEvent::Reaction { emoji, .. }) if emoji == "👏"));
    t.srv.stop().await;
}

#[tokio::test]
async fn form_answers() {
    let mut t = setup().await;
    let ans = format!("/watch/answer?k={}", t.code());
    assert_eq!(t.post(&ans, json!({ "runId": "x", "qid": "q1", "value": 0, "voterId": "a" }), "1.2.3.4").await.0, 400); // chưa có biểu mẫu
    let form = json!({ "id": "f1", "title": "KS", "questions": [
        { "id": "q1", "type": "single", "text": "Chọn?", "options": ["X", " ", "Y", "Z"] },
        { "id": "q2", "type": "text", "text": "Góp ý?" }
    ] });
    assert!(t.audience.lock().unwrap().apply_cmd("formOpen", &json!({ "form": form })));
    let run = t.audience.lock().unwrap().run.as_ref().unwrap().run_id.clone();
    assert_eq!(t.audience.lock().unwrap().run.as_ref().unwrap().form.questions[0].options.len(), 3);
    let a = |q: &str, v: Value, who: &str| json!({ "runId": run, "qid": q, "value": v, "voterId": who });
    tokio::time::sleep(Duration::from_millis(450)).await;
    assert_eq!(t.post(&ans, a("q1", json!(1), "a"), "1.2.3.4").await, (200, json!({ "ok": true })));
    tokio::time::sleep(Duration::from_millis(450)).await;
    assert_eq!(t.post(&ans, a("q1", json!(0), "a"), "1.2.3.4").await, (400, json!({ "ok": false, "error": "Bạn đã trả lời câu này rồi." })));
    assert_eq!(t.post(&ans, a("q1", json!(9), "b"), "1.2.3.4").await.0, 400);
    tokio::time::sleep(Duration::from_millis(450)).await;
    assert_eq!(t.post(&ans, a("q1", json!(1), "b"), "1.2.3.4").await.0, 200);
    // gửi dồn dập cùng một người → 429
    assert_eq!(t.post(&ans, a("q2", json!("hay"), "b"), "1.2.3.4").await.0, 429);
    tokio::time::sleep(Duration::from_millis(450)).await;
    assert_eq!(t.post(&ans, a("q2", json!("bí mật"), "b"), "1.2.3.4").await.0, 200);
    let (_, st) = t.get(&format!("/watch/state?k={}", t.code())).await;
    let st: Value = serde_json::from_str(&st).unwrap();
    assert_eq!(st["state"]["form"]["result"]["counts"], json!([0, 2, 0]));
    assert_eq!(st["state"]["form"]["responders"], 2);
    assert!(st["state"].get("poll").is_none());
    // câu trả lời tự do chỉ lộ ra khi đang chiếu câu đó, và không có voter
    assert!(!st.to_string().contains("bí mật"));
    t.audience.lock().unwrap().apply_cmd("formStage", &json!({ "q": 1 }));
    t.srv.broadcast(&Snapshot { total: 3, ..Default::default() });
    let (_, st) = t.get(&format!("/watch/state?k={}", t.code())).await;
    assert!(st.contains("bí mật") && !st.contains("\"voter\""));
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(t.next_event(), Some(RemoteEvent::Answer { run_id: run.clone(), qid: "q1".into() }));
    t.audience.lock().unwrap().form_close();
    tokio::time::sleep(Duration::from_millis(450)).await;
    assert_eq!(t.post(&ans, a("q1", json!(0), "c"), "1.2.3.4").await.0, 400);
    t.srv.stop().await;
}

#[tokio::test]
async fn long_poll_and_sse() {
    let t = setup().await;
    let (_, st) = t.get(&format!("/state?t={}", t.tok())).await;
    let rev = serde_json::from_str::<Value>(&st).unwrap()["rev"].as_u64().unwrap();
    // chưa đổi → chờ; broadcast → trả changed:true
    let url = format!("{}/poll?t={}&v={rev}&cid=p1", t.base, t.tok());
    let c = t.c.clone();
    let h = tokio::spawn(async move { c.get(url).send().await.unwrap().text().await.unwrap() });
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(!h.is_finished());
    t.srv.broadcast(&Snapshot { index: 1, ..Default::default() });
    let j: Value = serde_json::from_str(&h.await.unwrap()).unwrap();
    assert_eq!(j["changed"], true);
    assert_eq!(j["state"]["index"], 1);
    assert_eq!(j["rev"].as_u64().unwrap(), rev + 1);

    // khán giả: nét vẽ đánh thức long-poll
    let url = format!("{}/watch/poll?k={}&v={}&d=0&cid=a1", t.base, t.code(), rev + 1);
    let c = t.c.clone();
    let h = tokio::spawn(async move { c.get(url).send().await.unwrap().text().await.unwrap() });
    tokio::time::sleep(Duration::from_millis(100)).await;
    t.srv.broadcast_draw(json!({ "type": "clear" }));
    let j: Value = serde_json::from_str(&h.await.unwrap()).unwrap();
    assert_eq!(j["changed"], false);
    assert_eq!(j["draws"], json!([{ "type": "clear" }]));
    assert_eq!(t.srv.info().audience_count, 1);

    // SSE khán giả: bản tin đầu là update
    let mut r = t.c.get(format!("{}/watch/events?k={}", t.base, t.code())).send().await.unwrap();
    assert_eq!(r.headers()["content-type"], "text/event-stream; charset=utf-8");
    let first = String::from_utf8(r.chunk().await.unwrap().unwrap().to_vec()).unwrap();
    assert!(first.starts_with("event: update\ndata: {") && first.ends_with("\n\n"));
    t.srv.broadcast_draw(json!({ "type": "end" }));
    let next = String::from_utf8(r.chunk().await.unwrap().unwrap().to_vec()).unwrap();
    assert_eq!(next, "event: draw\ndata: {\"type\":\"end\"}\n\n");
    tokio::time::timeout(Duration::from_secs(5), t.srv.stop()).await.unwrap();
}

#[tokio::test]
async fn quiz_and_collect_routes() {
    let mut t = setup().await;
    let code = t.code().to_string();
    let form = json!({ "id": "qz", "title": "Đố", "kind": "quiz", "questions": [
        { "id": "a", "type": "single", "text": "1+1?", "options": ["1", "2"], "correct": [1], "seconds": 20 }
    ] });
    assert!(t.audience.lock().unwrap().apply_cmd("formOpen", &json!({ "form": form })));
    let run = t.audience.lock().unwrap().run.as_ref().unwrap().run_id.clone();
    let join = format!("/watch/join?k={code}");
    assert_eq!(t.post(&join, json!({ "runId": run, "name": "  Mèo ", "voterId": "a" }), "1.2.3.4").await, (200, json!({ "ok": true, "name": "Mèo" })));
    let (st, v) = t.post(&join, json!({ "runId": run, "name": "mèo", "voterId": "b" }), "1.2.3.4").await;
    assert_eq!(st, 400);
    assert!(v["error"].as_str().unwrap().contains("đã có"));
    // lệnh "Tiếp" từ điện thoại diễn giả được phép
    assert!(ALLOWED_CMDS.contains(&"quizNext") && ALLOWED_CMDS.contains(&"formDraw"));
    t.audience.lock().unwrap().apply_cmd("quizNext", &json!(null));
    t.srv.broadcast(&Snapshot { total: 3, ..Default::default() });
    let (_, s) = t.get(&format!("/watch/state?k={code}")).await;
    let s: Value = serde_json::from_str(&s).unwrap();
    assert_eq!(s["state"]["form"]["quiz"]["phase"], "question");
    assert!(s["state"]["form"]["quiz"].get("correct").is_none());
    tokio::time::sleep(Duration::from_millis(450)).await;
    let ans = format!("/watch/answer?k={code}");
    assert_eq!(t.post(&ans, json!({ "runId": run, "qid": "a", "value": 1, "voterId": "a" }), "1.2.3.4").await.0, 200);
    let (_, me) = t.get(&format!("/watch/me?k={code}&runId={run}&voterId=a")).await;
    let me: Value = serde_json::from_str(&me).unwrap();
    assert_eq!(me["name"], "Mèo");
    assert_eq!(me["rank"], 1);
    assert!(me["last"]["correct"].is_null(), "chưa lộ đáp án");
    assert!(t.audience.lock().unwrap().tick(i64::MAX));
    let (_, me) = t.get(&format!("/watch/me?k={code}&runId={run}&voterId=a")).await;
    assert_eq!(serde_json::from_str::<Value>(&me).unwrap()["last"]["correct"], true);
    let (st, _) = t.get(&format!("/watch/me?k=sai&runId={run}&voterId=a")).await;
    assert_eq!(st, 403);

    let form = json!({ "id": "dk", "kind": "collect", "consent": "Đồng ý", "questions": [
        { "id": "n", "type": "name", "text": "Họ tên", "required": true },
        { "id": "e", "type": "email", "text": "Email", "required": true }
    ] });
    t.audience.lock().unwrap().apply_cmd("formOpen", &json!({ "form": form }));
    let run = t.audience.lock().unwrap().run.as_ref().unwrap().run_id.clone();
    let sub = format!("/watch/submit?k={code}");
    tokio::time::sleep(Duration::from_millis(450)).await;
    let (st, v) = t.post(&sub, json!({ "runId": run, "answers": { "n": "Lan", "e": "lan@x.vn" }, "voterId": "c" }), "1.2.3.4").await;
    assert_eq!(st, 400);
    assert!(v["error"].as_str().unwrap().contains("đồng ý"));
    tokio::time::sleep(Duration::from_millis(450)).await;
    assert_eq!(t.post(&sub, json!({ "runId": run, "answers": { "n": "Lan", "e": "lan@x.vn" }, "consent": true, "voterId": "c" }), "1.2.3.4").await.0, 200);
    t.srv.broadcast(&Snapshot { total: 3, ..Default::default() });
    let (_, s) = t.get(&format!("/watch/state?k={code}")).await;
    assert!(!s.contains("lan@x.vn") && !s.contains("\"Lan\""), "khán giả không thấy thông tin cá nhân");
    assert!(s.contains("\"responders\":1"));
    while t.ev.try_recv().is_ok() {}
}

#[tokio::test]
async fn wave4_deck_id_fallback_qa_slide_i18n_and_copilot() {
    let t = setup().await;
    let k = t.code();
    // 1. Empty deck.id falls back to "deck" so watch.html never builds /deck//...
    let root = t._dir.path().to_path_buf();
    t.srv.set_deck(Some(RemoteDeck {
        id: String::new(),
        title: "Empty ID".into(),
        size: (1920, 1080),
        root: root.clone(),
        slides: vec![RemoteSlide { file: "slides/01.html".into(), title: "S1".into(), notes: "bí mật".into() }],
    }));
    let (_, st) = t.get(&format!("/watch/state?k={k}")).await;
    let st: Value = serde_json::from_str(&st).unwrap();
    assert_eq!(st["deck"]["id"], "deck");

    // 2. Question.slide is saved backstage for presenter & AI, NEVER leaked to audience
    let qa = format!("/watch/qa?k={k}");
    let (s, _) = t.post(&qa, json!({ "author": "An", "text": "Số liệu này ở đâu?", "slide": 2 }), "10.0.1.1").await;
    assert_eq!(s, 200);
    let id = t.audience.lock().unwrap().qa_list[0].id.clone();
    assert_eq!(t.audience.lock().unwrap().qa_list[0].slide, Some(2));
    t.audience.lock().unwrap().qa_spotlight(&id);
    t.srv.broadcast(&Snapshot { total: 3, ..Default::default() });
    let (_, aud) = t.get(&format!("/watch/state?k={k}")).await;
    assert!(!aud.contains("\"slide\":"), "khán giả không được thấy trường slide nội bộ");
    let (_, pres) = t.get(&format!("/state?t={}", t.tok())).await;
    let pres: Value = serde_json::from_str(&pres).unwrap();
    assert_eq!(pres["state"]["qaList"][0]["slide"], 2);

    // 3. qaAnswerBatch marks multiple questions answered and clears spotlight
    let q2 = t.audience.lock().unwrap().submit_question_at("Bình", "Hỏi 2?", Some(3));
    assert!(t.audience.lock().unwrap().apply_cmd("qaAnswerBatch", &json!([id, q2.id])));
    let list = t.audience.lock().unwrap().qa_list.clone();
    assert!(list.iter().all(|q| q.answered && !q.spotlight));

    // 4. copilot* & clearInk commands are allowed on presenter token, copilot payload stays presenter-only
    for c in ["clearInk", "copilotRun", "copilotCancel", "copilotClear", "qaAnswerBatch"] {
        assert!(ALLOWED_CMDS.contains(&c), "missing cmd {c}");
    }
    t.srv.broadcast(&Snapshot {
        total: 3,
        copilot: Some(json!({"busy": false, "clusters": [{"topic": "Giá", "questionIds": [id]}]})),
        ..Default::default()
    });
    let (_, aud) = t.get(&format!("/watch/state?k={k}")).await;
    assert!(!aud.contains("copilot"));
    let (_, pres) = t.get(&format!("/state?t={}", t.tok())).await;
    let pres: Value = serde_json::from_str(&pres).unwrap();
    assert_eq!(pres["state"]["copilot"]["clusters"][0]["topic"], "Giá");

    // 5. ?lang= gating + strip_notes after translation
    t.srv.set_translator(Some(std::sync::Arc::new(|_root, _rel, code, raw| {
        if code == "en" { raw.replace("<h1>Slide 1</h1>", "<h1>Translated EN</h1><aside class=\"notes\">leak</aside>") }
        else { raw.to_string() }
    })));
    // i18n_open=false -> ?lang=en ignored
    let (_, h) = t.get(&format!("/watch/{k}/deck/deck/slides/01.html?lang=en")).await;
    assert!(h.contains("Slide 1") && !h.contains("Translated EN"));
    // i18n_open=true with en allowed -> translated AND notes stripped after translation
    t.srv.broadcast(&Snapshot {
        total: 3,
        i18n_open: true,
        i18n_langs: vec![LangOption { code: "en".into(), label: "English".into() }],
        ..Default::default()
    });
    let (_, h) = t.get(&format!("/watch/{k}/deck/deck/slides/01.html?lang=en")).await;
    assert!(h.contains("Translated EN") && !h.contains("leak"));
    t.srv.stop().await;
}

#[tokio::test]
async fn share_all_and_download() {
    let t = setup().await;
    let k = t.code();
    // chưa cho xem toàn bộ: slide 3 bị chặn, tên slide chưa chiếu bị ẩn, không tải được
    assert_eq!(t.get(&format!("/watch/{k}/deck/d1/slides/03.html")).await.0, 403);
    assert_eq!(t.get(&format!("/watch/download?k={k}")).await.0, 403);
    let file = t._dir.path().join("pub.html");
    std::fs::write(&file, "<html>bản công khai</html>").unwrap();
    t.srv.set_download(Some((file, "Bộ thử.html".into())));
    assert_eq!(t.get(&format!("/watch/download?k={k}")).await.0, 403); // có file nhưng diễn giả chưa bật
    t.srv.broadcast(&Snapshot { total: 3, share_all: true, download: true, ..Default::default() });
    let (code, body) = t.get(&format!("/watch/{k}/deck/d1/slides/03.html")).await;
    assert_eq!(code, 200);
    assert!(!body.contains("ghi chú bí mật"));
    let (_, st) = t.get(&format!("/watch/state?k={k}")).await;
    let st: Value = serde_json::from_str(&st).unwrap();
    assert_eq!((st["state"]["maxReached"].as_u64(), st["state"]["shareAll"].as_bool(), st["state"]["download"].as_bool()), (Some(2), Some(true), Some(true)));
    assert_eq!(st["deck"]["slides"][2]["title"], "Tiêu đề 3");
    let r = t.c.get(format!("{}/watch/download?k={k}", t.base)).send().await.unwrap();
    assert_eq!(r.status().as_u16(), 200);
    assert!(r.headers()["content-disposition"].to_str().unwrap().contains("attachment"));
    assert_eq!(r.text().await.unwrap(), "<html>bản công khai</html>");
    // gỡ file: trạng thái báo không tải được nữa
    t.srv.set_download(None);
    let (_, st) = t.get(&format!("/watch/state?k={k}")).await;
    assert_eq!(serde_json::from_str::<Value>(&st).unwrap()["state"]["download"], false);
    t.srv.stop().await;
}
