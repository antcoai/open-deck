// Nhúng thư viện của khối web (lib/: KaTeX, JSXGraph, three.js) vào crate: app chép vào bộ slide khi slide dùng khối.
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
    let lib = Path::new(env!("CARGO_MANIFEST_DIR")).join("lib");
    println!("cargo:rerun-if-changed=lib");
    let mut items = Vec::new();
    walk(&lib, &lib, &mut items);
    let out = Path::new(&std::env::var("OUT_DIR").unwrap()).join("lib.rs");
    std::fs::write(out, format!("pub static LIB: &[(&str, &[u8])] = &[\n{}];\n", items.concat())).unwrap();
}
