// Công cụ sửa slide, hoàn tác cả lượt, chặn nội dung, đính kèm, máy chủ MCP (chuyển từ test/ai.test.js).

use ai::attach::Attachments;
use ai::context::{Brief, Message};
use ai::deckops::{DeckOps, FileDeck, NoScreens};
use ai::mcp::{start_mcp, ToolHandler};
use ai::prompt::new_deck_dir;
use ai::tools::{Content, ToolDef, ToolEnv, Tools, Turn, TOOLS};
use ai::util::BoxFut;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

struct TestEnv {
    turn: Mutex<Arc<Mutex<Turn>>>,
    changed: Mutex<Vec<PathBuf>>,
}
impl ToolEnv for TestEnv {
    fn turn(&self) -> Option<Arc<Mutex<Turn>>> {
        Some(self.turn.lock().unwrap().clone())
    }
    fn files(&self) -> Vec<Value> {
        vec![]
    }
    fn changed(&self, files: Vec<PathBuf>) {
        self.changed.lock().unwrap().extend(files);
    }
    fn new_deck<'a>(&'a self, _: String, _: Option<String>) -> BoxFut<'a, Result<PathBuf, String>> {
        Box::pin(async { Err("không".to_string()) })
    }
    fn brief(&self) -> Option<Brief> {
        None
    }
    fn set_brief(&self, _: &Value) -> Option<Brief> {
        None
    }
    fn messages(&self) -> Vec<Message> {
        vec![]
    }
}

struct X {
    _tmp: tempfile::TempDir,
    dir: PathBuf,
    env: Arc<TestEnv>,
    ops: Arc<FileDeck>,
    tools: Tools,
}

impl X {
    async fn call(&self, n: &str, a: Value) -> Result<String, String> {
        self.tools.call(n, a).await.map(|c| c.iter().filter_map(Content::as_text).collect::<Vec<_>>().join("\n"))
    }
    fn turn(&self) -> Arc<Mutex<Turn>> {
        self.env.turn.lock().unwrap().clone()
    }
    fn deck(&self) -> ai::DeckView {
        self.ops.deck().unwrap()
    }
    fn snap(&self) -> BTreeMap<String, Vec<u8>> {
        fn walk(root: &Path, d: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
            for e in std::fs::read_dir(d).unwrap().flatten() {
                let p = e.path();
                let rel = p.strip_prefix(root).unwrap().to_string_lossy().into_owned();
                if rel.starts_with(".hp-backup") {
                    continue;
                }
                if p.is_dir() {
                    walk(root, &p, out)
                } else {
                    out.insert(rel, std::fs::read(&p).unwrap());
                }
            }
        }
        let mut m = BTreeMap::new();
        walk(&self.dir, &self.dir, &mut m);
        m
    }
}

fn setup() -> X {
    let tmp = tempfile::tempdir().unwrap();
    let dir = new_deck_dir(tmp.path(), "Bộ thử").unwrap();
    let ops = Arc::new(FileDeck::new());
    ops.open_dir(&dir).unwrap();
    let env = Arc::new(TestEnv { turn: Mutex::new(Arc::new(Mutex::new(Turn::new(&dir)))), changed: Mutex::new(vec![]) });
    let tools = Tools { ops: ops.clone(), shots: Arc::new(NoScreens), attach: Attachments::new(tmp.path()), library: Arc::new(ai::library::Library::new(tmp.path(), Some(tmp.path().to_path_buf()))), env: env.clone() };
    X { _tmp: tmp, dir, env, ops, tools }
}

fn page(body: &str, head: &str) -> String {
    format!(r#"<!doctype html><html><head><link rel="stylesheet" href="../assets/deck.css"><script src="../assets/config.js"></script><script src="../assets/deck.js"></script>{head}</head><body><div id="fit"><section class="stage">{body}</section></div></body></html>"#)
}

#[tokio::test]
async fn lam_nhieu_viec_roi_hoan_tac_ca_luot_thu_muc_y_nguyen() {
    let x = setup();
    let before = x.snap();
    x.call("set_deck_info", json!({ "title": "Bài $& mới", "org": "Cty A" })).await.unwrap();
    x.call("set_theme", json!({ "vars": { "--navy": "#102030" } })).await.unwrap();
    x.call("add_slides", json!({ "after": 1, "slides": [{ "name": "Thị trường", "title": "Thị trường", "notes": "Giá $1 \"x\"", "html": page("<h2 class=\"h2\">A</h2>", "") }, { "name": "b", "title": "B", "html": page("B", ""), "transition": "zoom" }] })).await.unwrap();
    assert_eq!(x.deck().title, "Bài $& mới");
    assert_eq!(x.deck().slides.len(), 7);
    assert_eq!(x.deck().slides[1].file, "slides/02-thi-truong.html");
    assert_eq!(x.deck().slides[1].notes, "Giá $1 \"x\"");
    assert_eq!(x.deck().slides[2].transition.as_deref(), Some("zoom"));
    x.call("read_slide", json!({ "slide": 1 })).await.unwrap();
    x.call("write_slide", json!({ "slide": 1, "html": page("<h1>Bìa</h1>", "") })).await.unwrap();
    x.call("delete_slides", json!({ "slides": [4, 6] })).await.unwrap();
    x.call("move_slide", json!({ "from": 1, "to": 3 })).await.unwrap();
    x.call("set_slides_info", json!({ "items": [{ "slide": 1, "notes": "n" }] })).await.unwrap();
    assert_eq!(x.deck().slides.len(), 5);
    assert!(!x.env.changed.lock().unwrap().is_empty(), "app phải được báo file đổi");
    x.turn().lock().unwrap().undo().unwrap();
    assert!(x.snap() == before, "thư mục chưa trở lại y nguyên");
}

#[tokio::test]
async fn nguoi_dung_sua_xen_giua_thi_khong_de() {
    let x = setup();
    assert!(x.call("write_slide", json!({ "slide": 1, "html": page("x", "") })).await.unwrap_err().contains("read_slide"));
    x.call("read_slide", json!({ "slide": 1 })).await.unwrap();
    let f = x.dir.join(&x.deck().slides[0].file);
    let add = |s: &str| {
        let mut c = std::fs::read_to_string(&f).unwrap();
        c.push_str(s);
        std::fs::write(&f, c).unwrap();
    };
    add("<!-- tay -->");
    assert!(x.call("write_slide", json!({ "slide": 1, "html": page("x", "") })).await.unwrap_err().contains("Người dùng vừa sửa"));
    x.call("read_slide", json!({ "slide": 1 })).await.unwrap();
    x.call("edit_slide", json!({ "slide": 1, "edits": [{ "old": "<!-- tay -->", "new": "<!-- $& -->" }] })).await.unwrap();
    assert!(std::fs::read_to_string(&f).unwrap().contains("<!-- $& -->"));
    add("sửa sau");
    assert!(x.turn().lock().unwrap().undo().unwrap_err().contains("sửa thêm"));
    assert!(std::fs::read_to_string(&f).unwrap().ends_with("sửa sau"));
}

#[tokio::test]
async fn chan_noi_dung_nguy_hiem_mot_slide_hong_thi_ca_lo_khong_ghi() {
    let x = setup();
    let before = x.snap();
    for bad in [
        "<script>parent.hp</script>",
        "<img src=x onerror=alert(1)>",
        "<iframe src=\"/\"></iframe>",
        "<img src=\"https://a.b/c.png\">",
        "<div style=\"background:url(//a.b/c)\">",
        "<a href=\"javascript:x\">a</a>",
        "<svg><script>1</script></svg>",
        "<script src=\"https://a/assets/deck.js\"></script>",
        "<template><script>1</script></template>",
    ] {
        let r = x.call("add_slides", json!({ "after": 0, "slides": [{ "name": "a", "title": "a", "html": page("ok", "") }, { "name": "b", "title": "b", "html": page(bad, "") }] })).await;
        assert!(r.as_ref().is_err_and(|e| e.contains("Không được thêm")), "{bad}: {r:?}");
    }
    let r = x.call("add_slides", json!({ "after": 0, "slides": [{ "name": "a", "title": "a", "html": page("", "<style>@import \"https://a/b.css\"</style>") }] })).await;
    assert!(r.unwrap_err().contains("Không được thêm"));
    assert!(x.call("set_theme", json!({ "vars": { "--navy": "red;}body{x" } })).await.unwrap_err().contains("không hợp lệ"));
    assert!(x.call("read_slide", json!({ "slide": 99 })).await.unwrap_err().contains("Không có slide"));
    assert!(x.call("constructor", json!({})).await.unwrap_err().contains("Không có công cụ"));
    assert!(x.call("read_attachment", json!({ "id": "../../etc" })).await.unwrap_err().contains("Không có file"));
    assert!(x.snap() == before);
}

#[tokio::test]
async fn doi_bo_slide_giua_chung_thi_dung() {
    let x = setup();
    *x.env.turn.lock().unwrap() = Arc::new(Mutex::new(Turn::new(Path::new("/khac"))));
    assert!(x.call("get_deck", json!({})).await.unwrap_err().contains("bộ slide khác"));
}

#[tokio::test]
async fn dinh_kem_van_ban_anh_vao_bo_slide() {
    let x = setup();
    let t = x.tools.attach.add("a.txt", "xin chào".as_bytes()).unwrap();
    assert!(x.call("read_attachment", json!({ "id": t.id })).await.unwrap().contains("xin chào"));
    let i = x.tools.attach.add("Ảnh 1.png", b"png").unwrap();
    assert!(x.call("use_image", json!({ "id": i.id })).await.unwrap().contains("../assets/img/anh-1.png"));
    assert!(x.tools.attach.add("a.exe", b"").unwrap_err().contains("Chưa đọc được"));
    let v = x.tools.call("view_attachment", json!({ "id": i.id })).await.unwrap();
    assert!(matches!(&v[0], Content::Image { mime_type, .. } if mime_type == "image/png"));
}

#[tokio::test]
async fn get_deck_check_deck_va_khuon_chuan() {
    let x = setup();
    let d: Value = serde_json::from_str(&x.call("get_deck", json!({})).await.unwrap()).unwrap();
    assert_eq!(d["slides"].as_array().unwrap().len(), 5);
    assert_eq!(d["standard"], true);
    assert!(d["colors"].as_object().unwrap().contains_key("--navy"));
    assert_eq!(d["size"], json!([1920, 1080]));
    let c = x.call("check_deck", json!({})).await.unwrap();
    assert!(c.contains("Slide 4: Còn chữ mẫu chưa thay"), "{c}");
    assert!(x.call("get_standard", json!({})).await.unwrap().contains("# Slide mẫu: bìa"));
    let v = x.tools.call("view_slides", json!({ "slides": [1, 1, 2] })).await.unwrap();
    assert_eq!(v, vec![Content::text("Slide 1:"), Content::text("(không chụp được)"), Content::text("Slide 2:"), Content::text("(không chụp được)")]);
}

#[test]
fn cong_cu_giong_het_ban_js() {
    let names: Vec<&str> = TOOLS.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(
        names[..20],
        ["get_deck", "get_standard", "read_slide", "write_slide", "edit_slide", "add_slides", "delete_slides", "move_slide", "set_slides_info", "set_deck_info", "set_theme", "create_deck", "view_slides", "check_deck", "read_attachment", "view_attachment", "update_brief", "search_history", "read_turn", "use_image"]
    );
    // công cụ clone chỉ có ở bản Rust
    assert_eq!(names[20..], ["clone_web", "analyze_image", "compare_slide", "crop_image", "apply_style", "get_interactive", "get_resources", "set_format", "read_deck_text", "patch_deck_text", "use_skill", "read_skill_file", "get_maket"]);
    assert_eq!(TOOLS[2].input_schema, json!({ "type": "object", "properties": { "slide": { "type": "integer", "description": "số slide, từ 1" } }, "required": ["slide"], "additionalProperties": false }));
}

struct One;
impl ToolHandler for One {
    fn tools(&self) -> Vec<ToolDef> {
        vec![ToolDef { name: "t".into(), description: "d".into(), input_schema: json!({}) }]
    }
    fn call<'a>(&'a self, n: &'a str, _: Value) -> BoxFut<'a, Result<Vec<Content>, String>> {
        Box::pin(async move { if n == "t" { Ok(vec![Content::text("ok")]) } else { Err("hỏng".into()) } })
    }
}

#[tokio::test]
async fn mcp_can_ma_bi_mat_chan_trang_web_bao_loi_cong_cu() {
    let m = start_mcp(Arc::new(One)).await.unwrap();
    let c = reqwest::Client::new();
    let rpc = |method: &str, params: Value, auth: Option<String>, origin: bool| {
        let mut r = c.post(&m.url).body(json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }).to_string());
        if let Some(a) = auth {
            r = r.header("authorization", a);
        }
        if origin {
            r = r.header("origin", "http://evil");
        }
        r.send()
    };
    let tok = Some(format!("Bearer {}", m.token));
    assert_eq!(rpc("ping", json!({}), None, false).await.unwrap().status(), 401);
    assert_eq!(rpc("ping", json!({}), Some("Bearer sai".into()), false).await.unwrap().status(), 401);
    assert_eq!(rpc("ping", json!({}), tok.clone(), true).await.unwrap().status(), 401);
    let j: Value = rpc("tools/list", json!({}), tok.clone(), false).await.unwrap().json().await.unwrap();
    assert_eq!(j["result"]["tools"][0]["name"], "t");
    let j: Value = rpc("tools/call", json!({ "name": "t" }), tok.clone(), false).await.unwrap().json().await.unwrap();
    assert_eq!(j["result"]["content"][0]["text"], "ok");
    let j: Value = rpc("tools/call", json!({ "name": "x" }), tok.clone(), false).await.unwrap().json().await.unwrap();
    assert_eq!(j["result"]["isError"], true);
    assert_eq!(j["result"]["content"][0]["text"], "Lỗi: hỏng");
    let j: Value = rpc("initialize", json!({ "protocolVersion": "2025-06-18" }), tok.clone(), false).await.unwrap().json().await.unwrap();
    assert_eq!(j["result"]["serverInfo"]["name"], "slide");
    assert_eq!(j["result"]["protocolVersion"], "2025-06-18");
    let r = c.post(&m.url).header("authorization", tok.clone().unwrap()).body(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).send().await.unwrap();
    assert_eq!(r.status(), 202);
    let r = c.get(&m.url).header("authorization", tok.unwrap()).send().await.unwrap();
    assert_eq!(r.status(), 405);
    m.close();
}

/// Ảnh mẫu: nền kem, thanh tiêu đề xanh đậm, khối đỏ bên phải.
fn mau_png() -> Vec<u8> {
    let mut im = image::RgbImage::from_pixel(1920, 1080, image::Rgb([250, 248, 240]));
    for y in 140..260 { for x in 140..940 { im.put_pixel(x, y, image::Rgb([20, 30, 60])) } }
    for y in 300..800 { for x in 1100..1700 { im.put_pixel(x, y, image::Rgb([220, 60, 40])) } }
    replica::img::png(&im)
}

#[tokio::test]
async fn clone_anh_do_cat_va_ap_phong_cach() {
    let x = setup();
    let i = x.tools.attach.add("mau.png", &mau_png()).unwrap();
    let r = x.tools.call("analyze_image", json!({ "id": i.id })).await.unwrap();
    let t = r[0].as_text().unwrap();
    assert!(t.contains("2 khối") && t.contains("khối màu"), "{t}");
    assert!(matches!(&r[1], Content::Image { .. }));
    let c = x.call("crop_image", json!({ "id": i.id, "x": 1100, "y": 300, "w": 600, "h": 500, "name": "khối đỏ" })).await.unwrap();
    assert!(c.contains("600×500") && c.contains("../assets/img/khoi-do.png"), "{c}");
    assert!(x.dir.join("assets/img/khoi-do.png").exists());
    // áp phong cách: không tải font (không có tên font) để test chạy không cần mạng
    let s = x.call("apply_style", json!({ "bg": "#FAF8F0", "ink": "#14203c", "accent": "#dc3c28" })).await.unwrap();
    assert!(s.contains("Đã áp phong cách"), "{s}");
    let css = std::fs::read_to_string(x.dir.join("assets/deck.css")).unwrap();
    assert!(css.contains("/* phong-cach:bat-dau */") && css.contains("--teal:#dc3c28") && css.contains("--paper:#faf8f0"));
    assert!(x.call("apply_style", json!({ "bg": "đỏ", "ink": "#000000", "accent": "#ffffff" })).await.unwrap_err().contains("#rrggbb"));
    // hoàn tác cả lượt gỡ cả ảnh cắt và phong cách
    x.turn().lock().unwrap().undo().unwrap();
    assert!(!std::fs::read_to_string(x.dir.join("assets/deck.css")).unwrap().contains("phong-cach"));
    assert!(!x.dir.join("assets/img/khoi-do.png").exists());
    // clone_web từ chối địa chỉ nội bộ trước khi làm gì
    let e = x.call("clone_web", json!({ "url": "http://127.0.0.1:8080/", "mode": "layout" })).await.unwrap_err();
    assert!(e.contains("công khai") || e.contains("Chrome"), "{e}");
}

/// Cần mạng và Chrome: cargo test -p ai --test tools clone_web_that -- --ignored
#[tokio::test]
#[ignore]
async fn clone_web_that() {
    let x = setup();
    let r = x.call("clone_web", json!({ "url": "https://www.rust-lang.org", "mode": "layout", "screens": 2 })).await.unwrap();
    assert!(r.contains("Đã thêm slide 6–7"), "{r}");
    let html = std::fs::read_to_string(x.dir.join("slides").join(x.deck().slides[5].file.trim_start_matches("slides/"))).unwrap();
    assert!(html.contains("assets/img/web-") && html.contains("Fira Sans"), "{}", &html[..html.len().min(2000)]);
    assert!(x.dir.join("assets/fonts/google.css").exists());
    let c = x.call("clone_web", json!({ "url": "https://www.rust-lang.org", "mode": "content" })).await.unwrap();
    assert!(c.contains("Nội dung chính") && c.contains("Rust"), "{c}");
    let s = x.call("clone_web", json!({ "url": "https://www.rust-lang.org", "mode": "style" })).await.unwrap();
    assert!(s.contains("Gợi ý apply_style"), "{s}");
    println!("{r}\n---\n{}\n---\n{s}", &c[..c.len().min(1500)]);
}

#[tokio::test]
async fn kho_slide_tuong_tac_chep_vao_bo() {
    let x = setup();
    let list = x.call("get_interactive", json!({})).await.unwrap();
    assert!(list.contains("trac-nghiem") && list.contains("game-ban-bong") && list.contains("od-game"), "{list}");
    assert!(x.call("get_interactive", json!({ "id": "khong-co" })).await.unwrap_err().contains("Không có slide tương tác"));
    // mọi slide mẫu không có code JS đều ghi được nguyên văn vào bộ (qua bộ kiểm), od.js và thư viện được chép theo
    for r in deck::od::recipes() {
        let html = x.call("get_interactive", json!({ "id": r.id })).await.unwrap();
        let res = x.call("add_slides", json!({ "after": 0, "slides": [{ "name": r.id, "title": r.ten, "html": html }] })).await;
        if r.can_script {
            assert!(res.unwrap_err().contains("Không được thêm"), "{}", r.id);
        } else {
            assert!(res.is_ok(), "{}: {res:?}", r.id);
        }
    }
    assert!(x.dir.join("assets/od.js").is_file());
    assert!(x.dir.join("assets/lib/katex/katex.min.js").is_file() && x.dir.join("assets/lib/three/three.min.js").is_file());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn kho_tai_nguyen_tu_may_chu() {
    let x = setup();
    // chưa nối máy chủ: báo rõ, gợi ý get_interactive
    ai::kho::set_server("");
    assert!(x.call("get_resources", json!({})).await.unwrap_err().contains("get_interactive"));
    // máy chủ thật, kho có một slide Toán lấy từ kho tương tác sẵn có
    let dir = tempfile::tempdir().unwrap();
    let r = relay::Relay::new(relay::Config { data_dir: dir.path().to_path_buf(), admin_token: "tok".into(), public: None, require_skill_approval: false });
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(relay::serve(r, l));
    let html = deck::od::recipe_html("do-thi-tham-so").unwrap();
    let res = reqwest::Client::new().post(format!("{base}/api/kho")).bearer_auth("tok")
        .json(&json!({ "id": "parabol", "title": "Parabol kéo tham số", "fields": ["Toán"], "kind": "Minh hoạ động", "about": "Hàm bậc hai", "edit": "fn, params", "html": html }))
        .send().await.unwrap();
    assert_eq!(res.status(), 201);
    ai::kho::set_server(&base);
    let list = x.call("get_resources", json!({ "field": "Toán" })).await.unwrap();
    assert!(list.contains("parabol") && list.contains("Toán (1)"), "{list}");
    let none = x.call("get_resources", json!({ "field": "Ngữ văn" })).await.unwrap();
    assert!(none.contains("Không có tài nguyên phù hợp") && none.contains("Toán"), "{none}");
    let got = x.call("get_resources", json!({ "id": "parabol" })).await.unwrap();
    assert_eq!(got, html);
    assert!(x.call("add_slides", json!({ "after": 0, "slides": [{ "name": "parabol", "title": "Parabol", "html": got }] })).await.is_ok());
    assert!(x.call("get_resources", json!({ "id": "khong-co" })).await.unwrap_err().contains("khong-co"));
    ai::kho::set_server("");
}

#[tokio::test]
async fn kho_khoi_dau_ghi_duoc_vao_bo() {
    // mọi slide trong kho khởi đầu (crates/relay/kho-mau) qua được bộ kiểm của trợ lý, có ảnh xem trước
    let x = setup();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../relay/kho-mau");
    let k: Value = serde_json::from_slice(&std::fs::read(dir.join("kho.json")).unwrap()).unwrap();
    let items = k["tai_nguyen"].as_array().unwrap();
    assert!(items.len() >= 10);
    for it in items {
        let (id, file) = (it["id"].as_str().unwrap(), it["file"].as_str().unwrap());
        assert!(!it["fields"].as_array().unwrap().is_empty() && !it["about"].as_str().unwrap().is_empty(), "{id}");
        assert!(dir.join("anh").join(format!("{id}.jpg")).is_file(), "thiếu ảnh {id}");
        let html = std::fs::read_to_string(dir.join("slides").join(file)).unwrap();
        assert!(!deck::od::has_code(&html), "{id} có code JS");
        let r = x.call("add_slides", json!({ "after": 0, "slides": [{ "name": id, "title": it["title"], "html": html }] })).await;
        assert!(r.is_ok(), "{id}: {r:?}");
    }
}

#[test]
fn create_deck_biet_moi_kho() {
    let t = ai::tools::TOOLS.iter().find(|t| t.name == "create_deck").unwrap();
    let ids: Vec<String> = t.input_schema["properties"]["format"]["enum"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
    let want: Vec<String> = deck::format::FORMATS.iter().map(|f| f.id.to_string()).collect();
    assert_eq!(ids, want, "tools.json phải liệt kê đủ khổ trong deck::format");
}

/// Bộ theo khổ `id` (ấn phẩm, trang web) mở sẵn cho công cụ.
fn setup_format(id: &str) -> X {
    let tmp = tempfile::tempdir().unwrap();
    let dir = ai::prompt::new_deck_dir_in(tmp.path(), "Bộ khổ", deck::format::find(id).unwrap()).unwrap();
    let ops = Arc::new(FileDeck::new());
    ops.open_dir(&dir).unwrap();
    let env = Arc::new(TestEnv { turn: Mutex::new(Arc::new(Mutex::new(Turn::new(&dir)))), changed: Mutex::new(vec![]) });
    let tools = Tools { ops: ops.clone(), shots: Arc::new(NoScreens), attach: Attachments::new(tmp.path()), library: Arc::new(ai::library::Library::new(tmp.path(), Some(tmp.path().to_path_buf()))), env: env.clone() };
    X { _tmp: tmp, dir, env, ops, tools }
}

#[tokio::test]
async fn banner_khong_them_trang_mac_dinh() {
    let x = setup_format("fb-cover");
    assert_eq!(x.deck().slides.len(), 1);
    // banner chỉ một trang: thêm trang bị chặn, báo AI viết đè trang có sẵn
    let e = x.call("add_slides", json!({ "slides": [{ "name": "a", "title": "A", "html": page("A", "") }, { "name": "b", "title": "B", "html": page("B", "") }] })).await.unwrap_err();
    assert!(e.contains("tối đa 1 trang") && e.contains("write_slide"), "{e}");
    assert_eq!(x.deck().slides.len(), 1);
    // viết đè trang có sẵn thì được
    x.call("read_slide", json!({ "slide": 1 })).await.unwrap();
    x.call("write_slide", json!({ "slide": 1, "html": page("<h1>Bìa mới</h1>", "") })).await.unwrap();
    // danh thiếp: 2 trang là đủ
    let c = setup_format("name-card");
    assert!(c.call("add_slides", json!({ "slides": [{ "name": "c", "title": "C", "html": page("C", "") }] })).await.is_err());
    // bộ slide và bài đăng nhiều ảnh vẫn thêm được
    let p = setup_format("post-square");
    let n = p.deck().slides.len();
    p.call("add_slides", json!({ "after": n, "slides": [{ "name": "c", "title": "C", "html": page("C", "") }] })).await.unwrap();
    assert_eq!(p.deck().slides.len(), n + 1);
}

#[tokio::test]
async fn trang_web_viet_muc_khong_can_stage() {
    let x = setup_format("web-page");
    let muc = r#"<!doctype html><html lang="vi"><head><meta charset="utf-8"><link rel="stylesheet" href="../assets/web.css"><script src="../assets/config.js"></script><script src="../assets/deck.js"></script></head><body class="web" data-id="bang-gia"><section class="block"><div class="wrap"><h2>Bảng giá</h2></div></section></body></html>"#;
    x.call("add_slides", json!({ "after": 5, "slides": [{ "name": "bang-gia", "title": "Bảng giá", "html": muc }] })).await.unwrap();
    assert_eq!(x.deck().slides.len(), 6);
    x.call("read_slide", json!({ "slide": 2 })).await.unwrap();
    x.call("write_slide", json!({ "slide": 2, "html": muc.replace("bang-gia", "gioi-thieu") })).await.unwrap();
    x.call("read_slide", json!({ "slide": 3 })).await.unwrap();
    // mục trang web vẫn phải nạp web.css
    let e = x.call("write_slide", json!({ "slide": 3, "html": muc.replace("../assets/web.css", "x.css") })).await.unwrap_err();
    assert!(e.contains("web.css"), "{e}");
}

#[tokio::test]
async fn doi_kho_ca_bo_roi_hoan_tac() {
    let x = setup();
    let before = x.snap();
    // bộ khuôn đời cũ: deck.js cố định 1920×1080
    let css = x.dir.join("assets/deck.css");
    let c = std::fs::read_to_string(&css).unwrap().replace(".stage{width:var(--sw,1920px);height:var(--sh,1080px);", ".stage{width:1920px;height:1080px;");
    std::fs::write(&css, c).unwrap();
    std::fs::write(x.dir.join("assets/deck.js"), "/* cũ */").unwrap();
    let before_old = x.snap();
    let t = x.call("set_format", json!({ "format": "post-square" })).await.unwrap();
    assert!(t.contains("1080×1080"), "{t}");
    let d = deck::load(&x.dir).unwrap();
    assert_eq!((d.size, d.format().unwrap().id), ((1080, 1080), "post-square"));
    assert!(std::fs::read_to_string(x.dir.join("assets/deck.js")).unwrap().contains("DECK.size"));
    assert!(std::fs::read_to_string(&css).unwrap().contains("var(--sw,1920px)"));
    assert_eq!(x.deck().title, "Tên bài trình bày");
    assert!(x.call("set_format", json!({ "format": "khong-co" })).await.is_err());
    let files = x.turn().lock().unwrap().undo().unwrap();
    assert!(!files.is_empty());
    assert_eq!(x.snap(), before_old);
    drop(before);
}

#[tokio::test]
async fn ky_nang_rieng_theo_kho() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = ai::prompt::new_deck_dir_in(tmp.path(), "Story", deck::format::find("story").unwrap()).unwrap();
    let ops = Arc::new(FileDeck::new());
    ops.open_dir(&dir).unwrap();
    let env = Arc::new(TestEnv { turn: Mutex::new(Arc::new(Mutex::new(Turn::new(&dir)))), changed: Mutex::new(vec![]) });
    let x = X { tools: Tools { ops: ops.clone(), shots: Arc::new(NoScreens), attach: Attachments::new(tmp.path()), library: Arc::new(ai::library::Library::new(tmp.path(), Some(tmp.path().to_path_buf()))), env: env.clone() }, _tmp: tmp, dir, env, ops };
    let sk = x.call("get_standard", json!({})).await.unwrap();
    assert!(sk.starts_with("# Kỹ năng: Story / Reels"), "{}", &sk[..80]);
    assert!(sk.contains("35%") && sk.contains("`so-lieu`"));
    // mẫu của loại ấn phẩm, đã đổi ra số thật của story
    let h = x.call("get_standard", json!({ "mau": "so-lieu" })).await.unwrap();
    assert!(h.contains("top:15%;bottom:36%"), "{h}");
    // vẫn lấy được slide mẫu trình chiếu theo id
    assert!(x.call("get_standard", json!({ "mau": "bon-chi-so" })).await.is_ok());
    assert!(x.call("get_deck", json!({})).await.unwrap().contains("Story / Reels"));
}

#[tokio::test]
async fn mau_bang_ron_qua_bo_kiem() {
    // mọi trang mẫu băng rôn, phướn, phông qua được bộ kiểm khi trợ lý thêm vào bộ
    for f in deck::format::FORMATS.iter().filter(|f| f.layout == deck::format::Layout::Bangron) {
        let tmp = tempfile::tempdir().unwrap();
        let dir = ai::prompt::new_deck_dir_in(tmp.path(), f.name, f).unwrap();
        assert!(dir.join("assets/fonts/rc-1.woff2").is_file());
        let ops = Arc::new(FileDeck::new());
        ops.open_dir(&dir).unwrap();
        let env = Arc::new(TestEnv { turn: Mutex::new(Arc::new(Mutex::new(Turn::new(&dir)))), changed: Mutex::new(vec![]) });
        let x = X { tools: Tools { ops: ops.clone(), shots: Arc::new(NoScreens), attach: Attachments::new(tmp.path()), library: Arc::new(ai::library::Library::new(tmp.path(), Some(tmp.path().to_path_buf()))), env: env.clone() }, _tmp: tmp, dir, env, ops };
        let sk = x.call("get_standard", json!({})).await.unwrap();
        assert!(sk.starts_with("# Kỹ năng: ") && sk.contains("Luật Quảng cáo"), "{}", f.id);
        assert!(sk.contains("`hoa-tiet:trong-dong`"));
        let svg = x.call("get_standard", json!({ "mau": "hoa-tiet:canh-mai" })).await.unwrap();
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
        for m in ai::khuon::variants(f) {
            let html = x.call("get_standard", json!({ "mau": m.id })).await.unwrap();
            assert!(html.contains("data-fit=") && !html.contains("{{"), "{} {}", f.id, m.id);
            let r = x.call("add_slides", json!({ "after": 0, "slides": [{ "name": m.id, "title": m.title, "html": html }] })).await;
            assert!(r.is_ok(), "{} {}: {r:?}", f.id, m.id);
        }
    }
}
