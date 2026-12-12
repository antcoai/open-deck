//! Font cho bản clone: chỉ dùng Google Fonts (OFL). Font gốc không có trên Google Fonts → font cùng số đo / gần giống.
//! Tải woff2 (bộ latin, latin-ext, vietnamese) về `assets/fonts/`, ghi `assets/fonts/google.css`, deck.css @import nó.

use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;

pub const UA: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0 Safari/537.36";

/// Font hệ thống / thương mại → bản Google Fonts tương đương.
const SUBST: &[(&str, &str)] = &[
    ("arial", "Arimo"), ("helvetica", "Inter"), ("helvetica neue", "Inter"), ("sf pro", "Inter"), ("sf pro display", "Inter"),
    ("sf pro text", "Inter"), ("-apple-system", "Inter"), ("blinkmacsystemfont", "Inter"), ("system-ui", "Inter"), ("segoe ui", "Noto Sans"),
    ("calibri", "Carlito"), ("cambria", "Caladea"), ("times", "Tinos"), ("times new roman", "Tinos"), ("georgia", "Gelasio"),
    ("courier", "Cousine"), ("courier new", "Cousine"), ("verdana", "Noto Sans"), ("tahoma", "Noto Sans"), ("trebuchet ms", "Fira Sans"),
    ("gill sans", "Lato"), ("futura", "Jost"), ("avenir", "Nunito Sans"), ("avenir next", "Nunito Sans"), ("proxima nova", "Montserrat"),
    ("gotham", "Montserrat"), ("circular", "DM Sans"), ("graphik", "Inter"), ("garamond", "EB Garamond"), ("baskerville", "Libre Baskerville"),
    ("didot", "Playfair Display"), ("bodoni", "Bodoni Moda"), ("menlo", "JetBrains Mono"), ("monaco", "JetBrains Mono"), ("consolas", "Inconsolata"),
    ("sans-serif", "Be Vietnam Pro"), ("serif", "Noto Serif"), ("monospace", "JetBrains Mono"),
];

/// Font Google phổ biến có chữ tiếng Việt (để chọn nhanh không cần hỏi mạng).
const VI: &[&str] = &[
    "Be Vietnam Pro", "Inter", "Roboto", "Open Sans", "Montserrat", "Nunito", "Nunito Sans", "Lexend", "Manrope", "Plus Jakarta Sans",
    "Playfair Display", "Lora", "Noto Sans", "Noto Serif", "Source Sans 3", "Mulish", "Quicksand", "Arimo", "Tinos", "Cousine",
    "EB Garamond", "Baloo 2", "Cormorant Garamond", "Josefin Sans", "Raleway", "Work Sans", "Fira Sans", "Barlow", "Oswald", "Merriweather",
    "Alegreya", "Roboto Slab", "Roboto Mono", "Space Grotesk", "Bai Jamjuree", "Chakra Petch", "Encode Sans", "Pacifico", "Dancing Script",
    "Lobster", "Anton", "Prompt", "Signika", "Saira", "Kanit", "Exo 2", "Archivo", "Asap", "Hepta Slab", "Literata", "Spectral", "Jost",
];

/// Font Google không có tiếng Việt → font có tiếng Việt gần giống, đứng ngay sau trong font-family.
const VI_ALT: &[(&str, &str)] = &[
    ("dm sans", "Plus Jakarta Sans"), ("poppins", "Be Vietnam Pro"), ("cinzel", "Cormorant Garamond"), ("bebas neue", "Oswald"),
    ("space mono", "Roboto Mono"), ("dm serif display", "Playfair Display"), ("archivo black", "Anton"), ("outfit", "Lexend"),
    ("sora", "Lexend"), ("urbanist", "Plus Jakarta Sans"), ("libre baskerville", "Lora"), ("abril fatface", "Playfair Display"),
];

pub fn norm(name: &str) -> String {
    name.trim().trim_matches(|c| c == '"' || c == '\'').trim().to_string()
}

/// Đổi tên font gốc (có thể là cả chuỗi font-family) về tên font Google sẽ dùng.
pub fn google_name(family: &str) -> String {
    let first = norm(family.split(',').next().unwrap_or(""));
    // Canva: "YAEe9…_0" là mã riêng, tên file ghi tên thật; không đoán được thì dùng font mặc định
    if first.is_empty() || Regex::new(r"^[A-Za-z0-9]{8,}_\d+$").unwrap().is_match(&first) { return "Be Vietnam Pro".into() }
    let low = first.to_lowercase();
    if let Some((_, g)) = SUBST.iter().find(|(k, _)| *k == low) { return g.to_string() }
    if let Some(v) = VI.iter().find(|v| v.to_lowercase() == low) { return v.to_string() }
    first
}

/// Có chắc có tiếng Việt không (theo danh sách); `None` = chưa biết.
pub fn known_vi(name: &str) -> Option<bool> {
    let low = name.to_lowercase();
    if VI.iter().any(|v| v.to_lowercase() == low) { return Some(true) }
    if VI_ALT.iter().any(|(k, _)| *k == low) { return Some(false) }
    None
}

/// Chuỗi font-family dùng trong slide: font chính, font tiếng Việt dự phòng, Be Vietnam Pro.
pub fn stack(name: &str, has_vi: bool) -> String {
    let mut v = vec![name.to_string()];
    if !has_vi {
        if let Some((_, alt)) = VI_ALT.iter().find(|(k, _)| *k == name.to_lowercase()) { v.push(alt.to_string()) }
    }
    if !v.iter().any(|f| f == "Be Vietnam Pro") { v.push("Be Vietnam Pro".into()) }
    v.iter().map(|f| format!("'{f}'")).collect::<Vec<_>>().join(",") + ",sans-serif"
}

static FACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/\*\s*([\w-]+)\s*\*/\s*(@font-face\s*\{[^}]*\})").unwrap());
static URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"url\((https://fonts\.gstatic\.com/[^)]+)\)"#).unwrap());

fn slug(s: &str) -> String {
    s.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect()
}

/// Kết quả nhúng một font.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Embedded {
    pub name: String,
    pub vietnamese: bool,
    pub files: usize,
}

/// Tải font Google `name` về bộ slide. Đã có thì bỏ qua. Lỗi (không phải font Google, mất mạng) → Err.
pub async fn embed(deck_root: &Path, name: &str) -> Result<Embedded, String> {
    let fonts = deck_root.join("assets/fonts");
    std::fs::create_dir_all(&fonts).map_err(|e| e.to_string())?;
    let gcss = fonts.join("google.css");
    let mut have = std::fs::read_to_string(&gcss).unwrap_or_default();
    let mark = format!("/* font: {name} */");
    if have.contains(&mark) {
        return Ok(Embedded { name: name.into(), vietnamese: have.contains(&format!("/* font: {name} */ vi")), files: 0 });
    }
    let cli = reqwest::Client::builder().user_agent(UA).timeout(std::time::Duration::from_secs(20)).build().map_err(|e| e.to_string())?;
    let fam = name.replace(' ', "+");
    let mut css = None;
    for axes in [":ital,wght@0,400;0,500;0,600;0,700;0,800;1,400", ":wght@400;500;600;700;800", ":wght@400;700", ""] {
        let r = cli.get(format!("https://fonts.googleapis.com/css2?family={fam}{axes}&display=swap")).send().await.map_err(|e| format!("Không tải được font {name}: {e}"))?;
        if r.status().is_success() { css = Some(r.text().await.map_err(|e| e.to_string())?); break }
    }
    let css = css.ok_or_else(|| format!("{name} không có trên Google Fonts"))?;
    let vi = css.contains("/* vietnamese */");
    let mut out = String::new();
    let mut n = 0;
    for c in FACE.captures_iter(&css) {
        if !matches!(&c[1], "latin" | "latin-ext" | "vietnamese") { continue }
        let mut face = c[2].to_string();
        if let Some(u) = URL.captures(&face).map(|m| m[1].to_string()) {
            let file = format!("g-{}-{}.woff2", slug(name), n);
            let b = cli.get(&u).send().await.map_err(|e| e.to_string())?.bytes().await.map_err(|e| e.to_string())?;
            std::fs::write(fonts.join(&file), &b).map_err(|e| e.to_string())?;
            face = face.replace(&u, &file);
            n += 1;
        }
        out += &format!("/* {} */\n{face}\n", &c[1]);
    }
    if n == 0 { return Err(format!("Không lấy được file font {name}")) }
    have += &format!("{mark}{}\n{out}", if vi { " vi" } else { "" });
    std::fs::write(&gcss, have).map_err(|e| e.to_string())?;
    link_css(deck_root)?;
    Ok(Embedded { name: name.into(), vietnamese: vi, files: n })
}

/// deck.css @import fonts/google.css (một lần).
pub fn link_css(deck_root: &Path) -> Result<(), String> {
    let f = deck_root.join("assets/deck.css");
    let Ok(css) = std::fs::read_to_string(&f) else { return Ok(()) };
    if css.contains("fonts/google.css") { return Ok(()) }
    // @import phải đứng đầu file: chèn sau các @import / @charset đang có
    let re = Regex::new(r#"(?m)\A(?:\s*(?:/\*[\s\S]*?\*/|@charset[^;]*;|@import[^;]*;))*"#).unwrap();
    let end = re.find(&css).map(|m| m.end()).unwrap_or(0);
    let out = format!("{}\n@import url(\"fonts/google.css\");{}", &css[..end], &css[end..]);
    std::fs::write(&f, out).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_names() {
        assert_eq!(google_name("\"Helvetica Neue\", Arial, sans-serif"), "Inter");
        assert_eq!(google_name("Arial"), "Arimo");
        assert_eq!(google_name("YAEe9kR2xPq_0"), "Be Vietnam Pro");
        assert_eq!(google_name("montserrat"), "Montserrat");
        assert_eq!(google_name("Poppins"), "Poppins");
        assert_eq!(stack("Poppins", false), "'Poppins','Be Vietnam Pro',sans-serif");
        assert_eq!(stack("DM Sans", false), "'DM Sans','Plus Jakarta Sans','Be Vietnam Pro',sans-serif");
        assert_eq!(stack("Be Vietnam Pro", true), "'Be Vietnam Pro',sans-serif");
    }

    #[test]
    fn import_goes_first() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("assets")).unwrap();
        std::fs::write(d.path().join("assets/deck.css"), "/* x */\n@import url(\"fonts/fonts.css\");\n:root{--a:1}").unwrap();
        link_css(d.path()).unwrap();
        link_css(d.path()).unwrap();
        let s = std::fs::read_to_string(d.path().join("assets/deck.css")).unwrap();
        assert_eq!(s.matches("google.css").count(), 1);
        assert!(s.find("google.css").unwrap() < s.find(":root").unwrap());
        assert!(s.find("fonts.css").unwrap() < s.find("google.css").unwrap());
    }
}
