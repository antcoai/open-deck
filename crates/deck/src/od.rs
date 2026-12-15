//! Bộ API cho slide tương tác (`assets/od.js`, `window.od`): slide nói chuyện với sân khấu qua postMessage.
//! Giao thức đầy đủ: docs/superpowers/specs/2026-12-15-slide-tuong-tac-design.md.
//! File nằm trong chính bộ slide nên chạy được ở mọi nơi slide hiện ra (app, điện thoại, file xuất).
//! Slide dùng `od.js` mà bộ chưa có, hoặc có bản cũ hơn, thì chép bản của app vào.
//! Khối web (`<od-math>`, `<od-graph>`, `<od-model3d>`; mô tả ở `blocks.json`) cần thư viện:
//! chép vào `assets/lib/<tên>/` khi có slide dùng khối đó.

use crate::{resolve, Deck};
use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;

include!(concat!(env!("OUT_DIR"), "/lib.rs"));

/// od.js = lõi giao thức + khối web và hành động (một file để slide chỉ nhúng một dòng).
pub const JS: &str = concat!(include_str!("od.js"), "\n", include_str!("od-blocks.js"), "\n", include_str!("od-games.js"));
/// Mô tả các khối web và hành động (cho màn Sửa và AI).
pub const BLOCKS_JSON: &str = include_str!("blocks.json");
/// Kho công thức slide tương tác (`tuongtac/`): mục lục JSON + HTML từng slide.
/// Slide chép vào slides/ của bộ là chạy (đường dẫn ../assets/). AI đọc qua công cụ get_interactive.
pub const RECIPES_JSON: &str = include_str!("../tuongtac/tuongtac.json");
const RECIPE_FILES: &[(&str, &str)] = &[
    ("the-lat.html", include_str!("../tuongtac/the-lat.html")),
    ("hien-tung-buoc.html", include_str!("../tuongtac/hien-tung-buoc.html")),
    ("dien-dap-an.html", include_str!("../tuongtac/dien-dap-an.html")),
    ("trac-nghiem.html", include_str!("../tuongtac/trac-nghiem.html")),
    ("do-thi-tham-so.html", include_str!("../tuongtac/do-thi-tham-so.html")),
    ("hinh-khoi-3d.html", include_str!("../tuongtac/hinh-khoi-3d.html")),
    ("khoi-web.html", include_str!("../tuongtac/khoi-web.html")),
    ("game-hung-dap-an.html", include_str!("../tuongtac/game-hung-dap-an.html")),
    ("game-lat-the-ghep-cap.html", include_str!("../tuongtac/game-lat-the-ghep-cap.html")),
    ("game-ban-bong.html", include_str!("../tuongtac/game-ban-bong.html")),
    ("khung-game.html", include_str!("../tuongtac/khung-game.html")),
];

/// Một công thức trong kho.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Recipe {
    pub id: String,
    pub file: String,
    pub ten: String,
    /// none | zones | full
    pub kieu: String,
    #[serde(default)]
    pub mon: Vec<String>,
    pub dung_khi: String,
    pub sua: String,
    /// slide có <script> code tự viết: trợ lý AI trong app không được ghi (chỉ dùng khi viết tay / Claude Code)
    #[serde(default)]
    pub can_script: bool,
}

/// Slide có <script> chứa code (không tính script nạp file và khối dữ liệu JSON).
pub fn has_code(html: &str) -> bool {
    static SCRIPT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<script\b([^>]*)>(.*?)</script>").unwrap());
    SCRIPT.captures_iter(html).any(|c| !c[1].contains("src=") && !c[1].contains("application/json") && !c[2].trim().is_empty())
}

/// Danh sách công thức (theo thứ tự trong mục lục).
pub fn recipes() -> Vec<Recipe> {
    #[derive(serde::Deserialize)]
    struct F { cong_thuc: Vec<Recipe> }
    serde_json::from_str::<F>(RECIPES_JSON).map(|f| f.cong_thuc).unwrap_or_default()
}

/// HTML của một công thức theo id.
pub fn recipe_html(id: &str) -> Option<&'static str> {
    let r = recipes().into_iter().find(|r| r.id == id)?;
    RECIPE_FILES.iter().find(|(f, _)| *f == r.file).map(|(_, h)| *h)
}

/// Mục lục cho AI: mỗi dòng một công thức, kèm cú pháp hành động và khối.
pub fn recipes_index() -> String {
    let mut s = String::from("Kho slide tương tác (gọi lại với id để lấy HTML, chép rồi chỉ thay nội dung):\n");
    for r in recipes() {
        let code = if r.can_script { " (CÓ CODE JS: chỉ để tham khảo, trợ lý trong app không ghi được <script>)" } else { "" };
        s += &format!("- {} [{}] {}{code}: {} Sửa: {}\n", r.id, r.kieu, r.ten, r.dung_khi, r.sua);
    }
    s += "\nKhối web và hành động (blocks.json):\n";
    s += BLOCKS_JSON;
    s
}

/// Đường dẫn trong gói.
pub const PATH: &str = "assets/od.js";

static USES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<script[^>]*\bsrc\s*=\s*["']?[^"'\s>]*\bod\.js\b"#).unwrap());
static REV: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/\*! od\.js r(\d+) \*/").unwrap());

/// Số bản sửa ghi ở dòng đầu (`/*! od.js rN */`); không có thì 0.
pub fn revision(js: &str) -> u32 {
    REV.captures(js).and_then(|c| c[1].parse().ok()).unwrap_or(0)
}

/// HTML có nhúng od.js không.
pub fn uses(html: &str) -> bool {
    USES.is_match(html)
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Block {
    pub tag: String,
    pub title: String,
    pub group: String,
    pub lib: String,
    pub interactive: bool,
    pub about: String,
    pub example: String,
    pub props: Vec<serde_json::Value>,
}

/// Danh sách khối web.
pub fn blocks() -> Vec<Block> {
    #[derive(serde::Deserialize)]
    struct F { blocks: Vec<Block> }
    serde_json::from_str::<F>(BLOCKS_JSON).map(|f| f.blocks).unwrap_or_default()
}

/// Thư viện slide cần theo các khối nó dùng (không trùng, theo thứ tự trong blocks.json).
pub fn libs_for(html: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for b in blocks() {
        if !b.lib.is_empty() && html.contains(&format!("<{}", b.tag)) && !v.contains(&b.lib) { v.push(b.lib) }
    }
    v
}

/// Phiên bản thư viện (dòng "tên phiên_bản" trong lib/VERSIONS).
fn lib_version(name: &str) -> String {
    let v = LIB.iter().find(|(p, _)| *p == "VERSIONS").map(|(_, b)| String::from_utf8_lossy(b).into_owned()).unwrap_or_default();
    v.lines().find_map(|l| l.strip_prefix(&format!("{name} ")).map(str::to_string)).unwrap_or_default()
}

/// Chép thư viện `name` vào `assets/lib/<name>/` nếu chưa có hoặc khác phiên bản. Trả về true nếu đã chép.
pub fn install_lib(root: &Path, name: &str) -> std::io::Result<bool> {
    let ver = lib_version(name);
    if ver.is_empty() { return Ok(false) }
    let dir = root.join("assets/lib").join(name);
    if std::fs::read_to_string(dir.join(".version")).is_ok_and(|v| v.trim() == ver) { return Ok(false) }
    let pre = format!("{name}/");
    for (rel, bytes) in LIB {
        let Some(r) = rel.strip_prefix(&pre) else { continue };
        let p = dir.join(r);
        std::fs::create_dir_all(p.parent().unwrap())?;
        std::fs::write(p, bytes)?;
    }
    std::fs::write(dir.join(".version"), &ver)?;
    Ok(true)
}

/// Ghi od.js vào bộ nếu chưa có hoặc bản trong bộ cũ hơn. Trả về true nếu đã ghi.
pub fn update(root: &Path) -> std::io::Result<bool> {
    let p = root.join(PATH);
    if let Ok(old) = std::fs::read_to_string(&p) {
        if revision(&old) >= revision(JS) { return Ok(false) }
    }
    std::fs::create_dir_all(p.parent().unwrap())?;
    std::fs::write(&p, JS)?;
    Ok(true)
}

/// Sau khi ghi một slide: slide nhúng od.js thì bảo đảm bộ có bản mới, và có thư viện cho các khối slide dùng.
pub fn ensure_for(root: &Path, html: &str) -> std::io::Result<bool> {
    let libs = libs_for(html);
    if !uses(html) && libs.is_empty() { return Ok(false) }
    let mut wrote = update(root)?;
    for l in libs { wrote |= install_lib(root, &l)? }
    Ok(wrote)
}

/// Lúc mở bộ: có od.js thì nâng cấp; slide nào nhúng od.js hay dùng khối thì chép những gì còn thiếu.
pub fn ensure_deck(d: &Deck) -> std::io::Result<bool> {
    let mut wrote = if d.root.join(PATH).is_file() { update(&d.root)? } else { false };
    for s in &d.slides {
        if let Some(h) = resolve(&d.root, &s.file).and_then(|p| std::fs::read_to_string(p).ok()) {
            wrote |= ensure_for(&d.root, &h)?;
        }
    }
    Ok(wrote)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_script() {
        assert!(uses(r#"<script src="../assets/od.js"></script>"#));
        assert!(uses(r#"<script defer src='/assets/od.js?v=2'></script>"#));
        assert!(!uses(r#"<script src="../assets/deck.js"></script>"#));
        assert!(!uses("od.js nằm trong chữ"));
    }

    #[test]
    fn revision_of_bundled() {
        assert!(revision(JS) >= 1);
        assert_eq!(revision("/* khác */"), 0);
    }

    #[test]
    fn blocks_and_libs() {
        let b = blocks();
        assert!(b.iter().any(|x| x.tag == "od-math" && x.lib == "katex"));
        assert!(b.iter().filter(|x| !x.lib.is_empty()).all(|x| !lib_version(&x.lib).is_empty()), "thiếu lib/VERSIONS cho một khối");
        assert!(libs_for(r#"<od-game type="ghep-cap"></od-game>"#).is_empty());
        assert!(JS.contains("od.game('ghep-cap'") && JS.contains("od.define = define"));
        assert_eq!(libs_for(r#"<od-graph fn="x"></od-graph><od-math tex="x"></od-math><od-graph></od-graph>"#), vec!["katex", "jsxgraph"]);
        assert!(libs_for("<div>od-graph</div>").is_empty());
        assert!(JS.starts_with("/*! od.js r") && JS.contains("define('od-graph'"));
    }

    #[test]
    fn recipes_complete() {
        let rs = recipes();
        assert_eq!(rs.len(), RECIPE_FILES.len(), "mục lục và danh sách file phải khớp");
        let mut ids = std::collections::HashSet::new();
        for r in &rs {
            assert!(ids.insert(r.id.clone()), "trùng id {}", r.id);
            let html = recipe_html(&r.id).unwrap_or_else(|| panic!("thiếu file {}", r.file));
            assert!(uses(html), "{} phải nhúng od.js", r.id);
            assert!(["none", "zones", "full"].contains(&r.kieu.as_str()), "{}", r.id);
            assert_eq!(html.contains(r#"content="full""#) || html.contains("<od-game"), r.kieu == "full", "{}: kiểu khai trong slide khác mục lục", r.id);
            static DATA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?s)<script type="application/json"[^>]*>(.*?)</script>"#).unwrap());
            for c in DATA.captures_iter(html) {
                assert!(serde_json::from_str::<serde_json::Value>(&c[1]).is_ok(), "{}: khối dữ liệu JSON sai", r.id);
            }
            assert_eq!(r.can_script, has_code(html), "{}: can_script phải khớp việc slide có <script> code", r.id);
            if r.kieu == "full" && r.can_script {
                // game tự viết: chỉ màn chính chạy luật chơi, dừng khi rời slide, nội dung tách khỏi code
                for k in ["od.main", "od.on('leave'", "data-od-data"] {
                    assert!(html.contains(k), "{}: game phải có {k}", r.id);
                }
            }
        }
        let idx = recipes_index();
        assert!(idx.contains("khung-game") && idx.contains("od-graph"));
        assert!(recipe_html("khong-co").is_none());
    }

    #[test]
    fn installs_libs_once() {
        let d = std::env::temp_dir().join(format!("od-lib-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        assert!(ensure_for(&d, r#"<script src="../assets/od.js"></script><od-math tex="x"></od-math>"#).unwrap());
        assert!(d.join("assets/lib/katex/katex.min.js").is_file() && d.join("assets/lib/katex/fonts").is_dir());
        assert!(!d.join("assets/lib/three").exists());
        assert!(!ensure_for(&d, r#"<od-math tex="y"></od-math>"#).unwrap());
        assert!(!ensure_for(&d, "<p>slide thường</p>").unwrap());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn update_writes_only_when_newer() {
        let d = std::env::temp_dir().join(format!("od-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        assert!(update(&d).unwrap());
        assert!(!update(&d).unwrap());
        std::fs::write(d.join(PATH), "/*! od.js r0 */ cũ").unwrap();
        assert!(update(&d).unwrap());
        assert_eq!(std::fs::read_to_string(d.join(PATH)).unwrap(), JS);
        std::fs::write(d.join(PATH), "/*! od.js r999 */ mới hơn").unwrap();
        assert!(!update(&d).unwrap());
        let _ = std::fs::remove_dir_all(&d);
    }
}
