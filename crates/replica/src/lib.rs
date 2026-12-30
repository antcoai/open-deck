//! Clone slide từ ảnh và trang web, lấy phong cách (màu, font) của mẫu.
//! Chuyển từ các script của skill thiet-ke-slide (palette.py, blocks.py, compare.py, mau_web.mjs, dung_html.py).
//!
//! - `img`: bảng màu, đo khối, cắt ảnh, chấm điểm giống.
//! - `fonts`: đổi font gốc về Google Fonts, tải về bộ slide.
//! - `style`: áp phong cách (màu, font) cho cả bộ.
//! - `web`: đo trang web trong Chrome ẩn, rút nội dung.
//! - `build`: phần tử đã đo → slide HTML sửa được.

pub mod build;
pub mod fonts;
pub mod img;
pub mod import_headless;
pub mod pipeline;
pub mod style;
pub mod web;
