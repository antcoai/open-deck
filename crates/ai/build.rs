// Nhúng khuôn bộ slide chuẩn (chuan/template) và các slide mẫu (chuan/mau) vào thư viện: chép ra đĩa không cần file đi kèm.
use std::path::Path;

fn walk(dir: &Path, base: &Path, out: &mut Vec<String>) {
    let mut v: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).collect();
    v.sort();
    for p in v {
        if p.is_dir() {
            walk(&p, base, out);
        } else {
            let rel = p.strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/");
            out.push(format!("    ({rel:?}, include_bytes!({:?})),\n", p.display().to_string()));
        }
    }
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("chuan/template");
    println!("cargo:rerun-if-changed=chuan");
    let mut items = Vec::new();
    walk(&root, &root, &mut items);
    let code = format!("pub static TEMPLATE: &[(&str, &[u8])] = &[\n{}];\n", items.concat());
    let out = Path::new(&std::env::var("OUT_DIR").unwrap()).to_path_buf();
    std::fs::write(out.join("template.rs"), code).unwrap();
    // 20 slide mẫu (chuan/mau): HTML, mau.json, ảnh xem trước anh/*.jpg
    let mau = Path::new(env!("CARGO_MANIFEST_DIR")).join("chuan/mau");
    let mut items = Vec::new();
    walk(&mau, &mau, &mut items);
    std::fs::write(out.join("mau.rs"), format!("pub static MAU: &[(&str, &[u8])] = &[\n{}];\n", items.concat())).unwrap();
    // 24 kỹ năng AI tích hợp sẵn (library/)
    let lib_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("library");
    println!("cargo:rerun-if-changed=library");
    let mut lib_items = Vec::new();
    if lib_root.is_dir() {
        walk(&lib_root, &lib_root, &mut lib_items);
    }
    std::fs::write(out.join("builtin_skills.rs"), format!("pub static BUILTIN_SKILLS: &[(&str, &[u8])] = &[\n{}];\n", lib_items.concat())).unwrap();
}
