// Gói bridge (Rust → WASM) được nhúng thẳng vào file chạy; phải dựng trước bằng scripts/build-bridge.sh (hoặc .ps1 trên Windows).
fn main() {
    let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = manifest_dir.join("../../target/bridge");
    for f in ["bridge.js", "bridge_bg.wasm"] {
        let p = dir.join(f);
        if !p.is_file() {
            let hint = if cfg!(windows) { "scripts\\build-bridge.ps1" } else { "scripts/build-bridge.sh" };
            panic!("Thiếu {}: chạy {} trước.", p.display(), hint);
        }
        println!("cargo:rerun-if-changed={}", p.display());
    }

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        embed_windows_icon(&manifest_dir);
    }
}

fn find_rc_exe() -> Option<std::path::PathBuf> {
    if let Some(path) = std::env::var_os("PATH") {
        for d in std::env::split_paths(&path) {
            let p = d.join("rc.exe");
            if p.is_file() {
                return Some(p);
            }
        }
    }
    let kits_bin = std::path::Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(rd) = std::fs::read_dir(kits_bin) {
        let mut versions: Vec<std::path::PathBuf> = rd
            .flatten()
            .map(|e| e.path().join("x64").join("rc.exe"))
            .filter(|p| p.is_file())
            .collect();
        versions.sort();
        if let Some(p) = versions.pop() {
            return Some(p);
        }
    }
    None
}

fn embed_windows_icon(manifest_dir: &std::path::Path) {
    let ico = manifest_dir.join("assets").join("opendeck.ico");
    println!("cargo:rerun-if-changed={}", ico.display());
    if !ico.is_file() {
        panic!("Thiếu icon Windows: {}", ico.display());
    }
    let Some(rc) = find_rc_exe() else {
        println!("cargo:warning=Không tìm thấy rc.exe trong PATH hoặc Windows Kits\\10\\bin; bỏ qua nhúng icon Windows.");
        return;
    };
    let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let rc_path = out_dir.join("opendeck.rc");
    let res_path = out_dir.join("opendeck.res");
    let ico_escaped = ico.to_string_lossy().replace('\\', "\\\\");

    let rc_src = format!(
        r#"1 ICON "{ico_escaped}"

1 VERSIONINFO
FILEVERSION 0,1,0,0
PRODUCTVERSION 0,1,0,0
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "042a04b0"
        BEGIN
            VALUE "CompanyName", "OpenDeck\0"
            VALUE "FileDescription", "OpenDeck - Trình chiếu Slide HTML & AI Studio\0"
            VALUE "FileVersion", "0.1.0\0"
            VALUE "InternalName", "opendeck\0"
            VALUE "OriginalFilename", "opendeck.exe\0"
            VALUE "ProductName", "OpenDeck\0"
            VALUE "ProductVersion", "0.1.0\0"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x042A, 1200
    END
END
"#
    );
    std::fs::write(&rc_path, rc_src).expect("Không ghi được opendeck.rc");
    let status = std::process::Command::new(&rc)
        .args(["/nologo", "/c65001", "/fo"])
        .arg(&res_path)
        .arg(&rc_path)
        .status()
        .expect("Không chạy được rc.exe");
    assert!(status.success(), "rc.exe biên dịch opendeck.rc thất bại: {status}");
    println!("cargo:rustc-link-arg-bin=opendeck={}", res_path.display());
}
