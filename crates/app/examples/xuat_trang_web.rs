//! Tạo một trang web mẫu (khổ web-page) rồi xuất thành một file HTML: `cargo run -p opendeck --example xuat_trang_web -- <thư mục>`.
fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("thiếu thư mục"));
    std::fs::create_dir_all(&dir).unwrap();
    let d = ai::prompt::new_deck_dir_in(&dir, "Trang mẫu", deck::format::find("web-page").unwrap()).unwrap();
    let dk = deck::load(&d).unwrap();
    let out = dir.join("trang.html");
    export::web_html(&dk, &out, &|| false, true).unwrap();
    println!("{}", out.display());
}
