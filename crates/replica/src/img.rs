//! Đo ảnh mẫu: bảng màu, khối, cắt ảnh, chấm điểm giống giữa ảnh gốc và bản dựng.
//! Chuyển từ palette.py, blocks.py, compare.py của skill thiet-ke-slide (không cần numpy/scipy).

use image::{imageops, imageops::FilterType, DynamicImage, GenericImageView, ImageBuffer, Rgb, RgbImage};
use serde::Serialize;
use std::collections::{HashMap, VecDeque};

pub use image::RgbImage as Image;
pub type R<T> = Result<T, String>;

/// Thu về bề ngang `w`, giữ tỉ lệ.
pub fn fit_width(im: &RgbImage, w: u32) -> RgbImage {
    imageops::resize(im, w, (w * im.height() / im.width().max(1)).max(1), FilterType::Triangle)
}

pub fn load(bytes: &[u8]) -> R<RgbImage> {
    image::load_from_memory(bytes).map(|i| i.to_rgb8()).map_err(|e| format!("Không đọc được ảnh: {e}"))
}

pub fn hex(c: [f64; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0].round().clamp(0.0, 255.0) as u8, c[1].round().clamp(0.0, 255.0) as u8, c[2].round().clamp(0.0, 255.0) as u8)
}

/// Độ sáng tương đối (WCAG).
pub fn lum(c: [f64; 3]) -> f64 {
    let f = |v: f64| { let v = v / 255.0; if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
    0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
}

pub fn contrast(a: [f64; 3], b: [f64; 3]) -> f64 {
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

fn sat(c: [f64; 3]) -> f64 {
    let mx = c[0].max(c[1]).max(c[2]) / 255.0;
    let mn = c[0].min(c[1]).min(c[2]) / 255.0;
    if mx == 0.0 { 0.0 } else { (mx - mn) / mx }
}

#[derive(Debug, Clone, Serialize)]
pub struct Swatch {
    pub hex: String,
    /// tỉ lệ diện tích 0–1
    pub share: f64,
    pub lum: f64,
    pub sat: f64,
}

/// Gợi ý vai trò màu cho slide.
#[derive(Debug, Clone, Serialize)]
pub struct Palette {
    pub colors: Vec<Swatch>,
    pub bg: String,
    pub ink: String,
    pub accent: String,
    pub accent2: Option<String>,
    /// độ tương phản chữ/nền
    pub ink_contrast: f64,
}

pub fn parse_hex(h: &str) -> [f64; 3] {
    let v = u32::from_str_radix(h.trim_start_matches('#'), 16).unwrap_or(0);
    [((v >> 16) & 255) as f64, ((v >> 8) & 255) as f64, (v & 255) as f64]
}

/// Tách `k` màu bằng k-means++ trên ảnh thu nhỏ (cố định hạt giống nên chạy lại ra cùng kết quả).
pub fn palette(img: &RgbImage, k: usize) -> Palette {
    let small = imageops::resize(img, 120, (120 * img.height() / img.width().max(1)).max(1), FilterType::Triangle);
    let px: Vec<[f64; 3]> = small.pixels().map(|p| [p[0] as f64, p[1] as f64, p[2] as f64]).collect();
    let d2 = |a: &[f64; 3], b: &[f64; 3]| (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2);
    let mut seed: u64 = 0x9e3779b97f4a7c15;
    let mut rnd = move || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; (seed >> 11) as f64 / (1u64 << 53) as f64 };
    let mut c: Vec<[f64; 3]> = vec![px[(rnd() * px.len() as f64) as usize % px.len()]];
    while c.len() < k {
        let d: Vec<f64> = px.iter().map(|p| c.iter().map(|q| d2(p, q)).fold(f64::MAX, f64::min)).collect();
        let s: f64 = d.iter().sum();
        if s == 0.0 { break }
        let mut t = rnd() * s;
        let mut pick = px.len() - 1;
        for (i, v) in d.iter().enumerate() { t -= v; if t <= 0.0 { pick = i; break } }
        c.push(px[pick]);
    }
    let mut lab = vec![0usize; px.len()];
    for _ in 0..30 {
        for (i, p) in px.iter().enumerate() {
            lab[i] = (0..c.len()).min_by(|&a, &b| d2(p, &c[a]).partial_cmp(&d2(p, &c[b])).unwrap()).unwrap();
        }
        let mut sum = vec![[0.0; 3]; c.len()];
        let mut n = vec![0usize; c.len()];
        for (i, p) in px.iter().enumerate() { let l = lab[i]; n[l] += 1; for j in 0..3 { sum[l][j] += p[j] } }
        let mut moved = 0.0f64;
        for i in 0..c.len() {
            if n[i] > 0 { let nc = [sum[i][0] / n[i] as f64, sum[i][1] / n[i] as f64, sum[i][2] / n[i] as f64]; moved = moved.max(d2(&nc, &c[i])); c[i] = nc }
        }
        if moved < 0.25 { break }
    }
    let mut n = vec![0usize; c.len()];
    for l in &lab { n[*l] += 1 }
    let mut sw: Vec<(usize, [f64; 3])> = c.iter().enumerate().map(|(i, v)| (n[i], *v)).filter(|x| x.0 > 0).collect();
    sw.sort_by(|a, b| b.0.cmp(&a.0));
    let total = px.len() as f64;
    let colors: Vec<Swatch> = sw.iter().map(|(n, v)| Swatch { hex: hex(*v), share: (*n as f64 / total * 1000.0).round() / 1000.0, lum: (lum(*v) * 1000.0).round() / 1000.0, sat: (sat(*v) * 100.0).round() / 100.0 }).collect();
    let bgc = sw[0].1;
    // chữ: màu có tương phản cao nhất với nền; chưa đủ 4.5 thì dùng gần đen / gần trắng
    let mut ink = sw.iter().map(|x| x.1).max_by(|a, b| contrast(*a, bgc).partial_cmp(&contrast(*b, bgc)).unwrap()).unwrap_or([0.0; 3]);
    if contrast(ink, bgc) < 4.5 { ink = if lum(bgc) > 0.4 { [17.0, 24.0, 39.0] } else { [255.0, 255.0, 255.0] } }
    // màu nhấn: bão hoà cao, không phải nền
    let mut acc: Vec<[f64; 3]> = sw.iter().skip(1).map(|x| x.1).filter(|v| sat(*v) > 0.25 && contrast(*v, bgc) > 1.4).collect();
    acc.sort_by(|a, b| sat(*b).partial_cmp(&sat(*a)).unwrap());
    let accent = acc.first().copied().unwrap_or(if lum(bgc) > 0.4 { [37.0, 99.0, 235.0] } else { [250.0, 204.0, 21.0] });
    Palette {
        bg: hex(bgc),
        ink: hex(ink),
        accent: hex(accent),
        accent2: acc.get(1).map(|v| hex(*v)),
        ink_contrast: (contrast(ink, bgc) * 10.0).round() / 10.0,
        colors,
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Block {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub color: String,
    /// chữ/icon · ảnh · khối màu · khối màu có nội dung · đường kẻ
    pub kind: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct Blocks {
    pub bg: String,
    pub blocks: Vec<Block>,
}

/// Biến dạng hình thái học bằng ảnh tích phân: `dilate` = có ô bật trong ô vuông cạnh k; ngược lại là co.
fn morph(m: &[bool], w: usize, h: usize, k: usize, dilate: bool) -> Vec<bool> {
    let mut ii = vec![0u32; (w + 1) * (h + 1)];
    for y in 0..h {
        let mut row = 0u32;
        for x in 0..w {
            row += (m[y * w + x] == dilate) as u32;
            ii[(y + 1) * (w + 1) + x + 1] = ii[y * (w + 1) + x + 1] + row;
        }
    }
    let r = (k / 2) as isize;
    let mut out = vec![!dilate; w * h];
    for y in 0..h as isize {
        for x in 0..w as isize {
            let (x0, y0) = ((x - r).max(0) as usize, (y - r).max(0) as usize);
            let (x1, y1) = (((x + r + 1) as usize).min(w), ((y + r + 1) as usize).min(h));
            let s = ii[y1 * (w + 1) + x1] + ii[y0 * (w + 1) + x0] - ii[y0 * (w + 1) + x1] - ii[y1 * (w + 1) + x0];
            if s > 0 { out[y as usize * w + x as usize] = dilate }
        }
    }
    out
}

/// Đo các khối khác nền, toạ độ quy về khung 1920 rộng. `min`: bỏ khối nhỏ hơn (px khung 1920), `gap`: khoảng gộp.
pub fn blocks(img: &RgbImage, min: i32, gap: i32) -> Blocks {
    // làm việc trên ảnh 960 rộng cho nhanh
    let wk = 960u32.min(img.width());
    let small = imageops::resize(img, wk, (wk * img.height() / img.width().max(1)).max(1), FilterType::Triangle);
    let (w, h) = (small.width() as usize, small.height() as usize);
    let s = 1920.0 / w as f64;
    let px = |x: usize, y: usize| { let p = small.get_pixel(x as u32, y as u32); [p[0] as i32, p[1] as i32, p[2] as i32] };
    let mut edge: Vec<[i32; 3]> = Vec::new();
    for x in 0..w { edge.push(px(x, 0)); edge.push(px(x, h - 1)) }
    for y in 0..h { edge.push(px(0, y)); edge.push(px(w - 1, y)) }
    let med = |j: usize| { let mut v: Vec<i32> = edge.iter().map(|c| c[j]).collect(); v.sort(); v[v.len() / 2] };
    let bg = [med(0), med(1), med(2)];
    let dist = |c: [i32; 3]| (c[0] - bg[0]).abs() + (c[1] - bg[1]).abs() + (c[2] - bg[2]).abs();
    let mut ed: Vec<i32> = edge.iter().map(|c| dist(*c)).collect();
    ed.sort();
    let tol = 40.max((ed[ed.len() * 9 / 10] as f64 * 1.3) as i32);
    let raw: Vec<bool> = (0..w * h).map(|i| dist(px(i % w, i / w)) > tol).collect();
    // bỏ nhiễu lẻ: giữ điểm bật có ≥ 3/9 điểm quanh nó bật (đường kẻ mảnh vẫn còn)
    let mut diff = raw.clone();
    for y in 1..h.saturating_sub(1) {
        for x in 1..w.saturating_sub(1) {
            let mut n = 0;
            for dy in 0..3 { for dx in 0..3 { n += raw[(y + dy - 1) * w + x + dx - 1] as i32 } }
            diff[y * w + x] = raw[y * w + x] && n >= 3;
        }
    }
    let k = ((gap as f64 / s).round() as usize).max(1);
    let closed = morph(&morph(&diff, w, h, k, true), w, h, k, false);
    // lấp lỗ: vùng tắt không nối ra viền thì bật
    let mut outside = vec![false; w * h];
    let mut q = VecDeque::new();
    for i in 0..w * h { let (x, y) = (i % w, i / w); if (x == 0 || y == 0 || x == w - 1 || y == h - 1) && !closed[i] { outside[i] = true; q.push_back(i) } }
    while let Some(i) = q.pop_front() {
        let (x, y) = (i % w, i / w);
        let mut nb = Vec::with_capacity(4);
        if x > 0 { nb.push(i - 1) } if x + 1 < w { nb.push(i + 1) } if y > 0 { nb.push(i - w) } if y + 1 < h { nb.push(i + w) }
        for j in nb { if !closed[j] && !outside[j] { outside[j] = true; q.push_back(j) } }
    }
    let mask: Vec<bool> = (0..w * h).map(|i| closed[i] || !outside[i]).collect();
    let mut seen = vec![false; w * h];
    let mut out = Vec::new();
    for start in 0..w * h {
        if !mask[start] || seen[start] { continue }
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
        seen[start] = true;
        q.push_back(start);
        while let Some(i) = q.pop_front() {
            let (x, y) = (i % w, i / w);
            x0 = x0.min(x); y0 = y0.min(y); x1 = x1.max(x); y1 = y1.max(y);
            let mut nb = Vec::with_capacity(4);
            if x > 0 { nb.push(i - 1) } if x + 1 < w { nb.push(i + 1) } if y > 0 { nb.push(i - w) } if y + 1 < h { nb.push(i + w) }
            for j in nb { if mask[j] && !seen[j] { seen[j] = true; q.push_back(j) } }
        }
        let (bw, bh) = ((x1 + 1 - x0) as f64 * s, (y1 + 1 - y0) as f64 * s);
        if bw < min as f64 && bh < min as f64 { continue }
        let (mut on, mut tot) = (0usize, 0usize);
        let mut hist: HashMap<[i32; 3], usize> = HashMap::new();
        let mut sum = [0.0f64; 3];
        let mut sq = [0.0f64; 3];
        for y in y0..=y1 {
            for x in x0..=x1 {
                let c = px(x, y);
                tot += 1;
                // độ biến thiên màu chỉ tính trên điểm khác nền (viền nhoè khi thu nhỏ không làm khối màu thành "ảnh")
                if diff[y * w + x] {
                    on += 1;
                    for j in 0..3 { sum[j] += c[j] as f64; sq[j] += (c[j] * c[j]) as f64 }
                    *hist.entry([c[0] / 16, c[1] / 16, c[2] / 16]).or_default() += 1
                }
            }
        }
        let fill = on as f64 / tot as f64;
        let on_n = on.max(1) as f64;
        let var = (0..3).map(|j| { let m = sum[j] / on_n; (sq[j] / on_n - m * m).max(0.0).sqrt() }).sum::<f64>() / 3.0;
        let (main, cnt) = hist.iter().max_by_key(|x| x.1).map(|(k, v)| (*k, *v)).unwrap_or(([bg[0] / 16, bg[1] / 16, bg[2] / 16], 1));
        let share = cnt as f64 / on.max(1) as f64;
        let kind = if bw.min(bh) <= 10.0 { "đường kẻ" }
            else if fill > 0.85 && var < 25.0 { "khối màu" }
            else if fill > 0.85 && share > 0.6 && bw > 120.0 && bh > 80.0 { "khối màu có nội dung" }
            else if var > 45.0 && fill > 0.6 && share < 0.5 { "ảnh" }
            else { "chữ/icon" };
        out.push(Block {
            x: (x0 as f64 * s).round() as i32, y: (y0 as f64 * s).round() as i32, w: bw.round() as i32, h: bh.round() as i32,
            color: hex([(main[0] * 16 + 8) as f64, (main[1] * 16 + 8) as f64, (main[2] * 16 + 8) as f64]), kind,
        });
    }
    out.sort_by_key(|b| (b.y / 40, b.x));
    Blocks { bg: hex([bg[0] as f64, bg[1] as f64, bg[2] as f64]), blocks: out }
}

/// Ảnh 1920 rộng có khung + số thứ tự từng khối (số vẽ bằng nét 7 đoạn, không cần font).
pub fn overlay(img: &RgbImage, b: &Blocks) -> RgbImage {
    let h = (1920 * img.height() / img.width().max(1)).max(1);
    let mut o = imageops::resize(img, 1920, h, FilterType::Triangle);
    let red = Rgb([255u8, 0, 90]);
    for (i, k) in b.blocks.iter().enumerate() {
        rect(&mut o, k.x, k.y, k.w, k.h, 3, red);
        fill(&mut o, k.x, k.y - 30, 16 * (i + 1).to_string().len() as i32 + 12, 30, red);
        digits(&mut o, k.x + 6, k.y - 26, &(i + 1).to_string(), Rgb([255, 255, 255]));
    }
    imageops::resize(&o, 1280, (1280 * h / 1920).max(1), FilterType::Triangle)
}

fn fill(o: &mut RgbImage, x: i32, y: i32, w: i32, h: i32, c: Rgb<u8>) {
    for yy in y.max(0)..(y + h).min(o.height() as i32) {
        for xx in x.max(0)..(x + w).min(o.width() as i32) { o.put_pixel(xx as u32, yy as u32, c) }
    }
}
fn rect(o: &mut RgbImage, x: i32, y: i32, w: i32, h: i32, t: i32, c: Rgb<u8>) {
    fill(o, x, y, w, t, c); fill(o, x, y + h - t, w, t, c); fill(o, x, y, t, h, c); fill(o, x + w - t, y, t, h, c);
}
/// Chữ số kiểu đồng hồ 7 đoạn, ô 12×22.
fn digits(o: &mut RgbImage, x: i32, y: i32, s: &str, c: Rgb<u8>) {
    const SEG: [u8; 10] = [0b1110111, 0b0100100, 0b1011101, 0b1101101, 0b0101110, 0b1101011, 0b1111011, 0b0100101, 0b1111111, 0b1101111];
    for (i, ch) in s.chars().enumerate() {
        let Some(d) = ch.to_digit(10) else { continue };
        let m = SEG[d as usize];
        let x = x + i as i32 * 16;
        // bit: 0 trên, 1 trên-trái, 2 trên-phải, 3 giữa, 4 dưới-trái, 5 dưới-phải, 6 dưới
        if m & 1 != 0 { fill(o, x, y, 12, 3, c) }
        if m & 2 != 0 { fill(o, x, y, 3, 11, c) }
        if m & 4 != 0 { fill(o, x + 9, y, 3, 11, c) }
        if m & 8 != 0 { fill(o, x, y + 10, 12, 3, c) }
        if m & 16 != 0 { fill(o, x, y + 11, 3, 11, c) }
        if m & 32 != 0 { fill(o, x + 9, y + 11, 3, 11, c) }
        if m & 64 != 0 { fill(o, x, y + 19, 12, 3, c) }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Compare {
    /// 0–100, ≥ 90 là sát
    pub score: f64,
    /// 3 ô lệch nhất (tên ô, mức lệch 0–255)
    pub worst: Vec<(String, f64)>,
}

/// So ảnh gốc với bản dựng: thu nhỏ + làm mờ nên font thay thế lệch chút không bị tính nặng.
pub fn compare(goc: &RgbImage, ban: &RgbImage) -> Compare {
    let w = 480u32;
    let h = (w * goc.height() / goc.width().max(1)).max(3);
    let g = imageops::blur(&imageops::resize(goc, w, h, FilterType::Lanczos3), 2.0);
    let b = imageops::blur(&imageops::resize(ban, w, h, FilterType::Lanczos3), 2.0);
    let d: Vec<f64> = g.pixels().zip(b.pixels()).map(|(p, q)| (0..3).map(|j| (p[j] as f64 - q[j] as f64).abs()).sum::<f64>() / 3.0).collect();
    let mean = d.iter().sum::<f64>() / d.len() as f64;
    let score = (100.0 - mean / 255.0 * 400.0).max(0.0).round();
    let rows = ["trên", "giữa", "dưới"];
    let cols = ["trái", "giữa", "phải"];
    let mut cells = Vec::new();
    for r in 0..3u32 {
        for c in 0..3u32 {
            let (y0, y1, x0, x1) = (r * h / 3, (r + 1) * h / 3, c * w / 3, (c + 1) * w / 3);
            let mut s = 0.0;
            for y in y0..y1 { for x in x0..x1 { s += d[(y * w + x) as usize] } }
            cells.push((format!("{}-{}", rows[r as usize], cols[c as usize]), (s / ((y1 - y0) * (x1 - x0)).max(1) as f64).round()));
        }
    }
    cells.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    cells.truncate(3);
    Compare { score, worst: cells }
}

/// Ảnh so sánh 1600 rộng: [gốc | bản dựng] trên, [chồng 50% | khác biệt (đỏ)] dưới.
pub fn compare_sheet(goc: &RgbImage, ban: &RgbImage) -> RgbImage {
    let t = 800u32;
    let th = (t * goc.height() / goc.width().max(1)).max(1);
    let g = imageops::resize(goc, t, th, FilterType::Triangle);
    let b = imageops::resize(ban, t, th, FilterType::Triangle);
    let mut sheet: RgbImage = ImageBuffer::from_pixel(t * 2, th * 2, Rgb([255, 255, 255]));
    imageops::replace(&mut sheet, &g, 0, 0);
    imageops::replace(&mut sheet, &b, t as i64, 0);
    for y in 0..th {
        for x in 0..t {
            let (p, q) = (g.get_pixel(x, y), b.get_pixel(x, y));
            let mix = Rgb([((p[0] as u16 + q[0] as u16) / 2) as u8, ((p[1] as u16 + q[1] as u16) / 2) as u8, ((p[2] as u16 + q[2] as u16) / 2) as u8]);
            sheet.put_pixel(x, y + th, mix);
            let dv = ((0..3).map(|j| (p[j] as i32 - q[j] as i32).abs()).sum::<i32>() as f64 / 3.0 * 3.0).min(255.0);
            sheet.put_pixel(x + t, y + th, Rgb([dv as u8, (dv * 60.0 / 255.0) as u8, (dv * 60.0 / 255.0) as u8]));
        }
    }
    sheet
}

/// Cắt vùng (toạ độ khung 1920 rộng) khỏi ảnh gốc, giữ độ phân giải gốc.
pub fn crop(bytes: &[u8], x: f64, y: f64, w: f64, h: f64) -> R<RgbImage> {
    let im = image::load_from_memory(bytes).map_err(|e| format!("Không đọc được ảnh: {e}"))?;
    let k = im.width() as f64 / 1920.0;
    let (cx, cy) = ((x * k).max(0.0) as u32, (y * k).max(0.0) as u32);
    if cx >= im.width() || cy >= im.height() { return Err("Vùng cắt nằm ngoài ảnh.".into()) }
    let cw = ((w * k) as u32).min(im.width() - cx).max(1);
    let ch = ((h * k) as u32).min(im.height() - cy).max(1);
    Ok(DynamicImage::ImageRgba8(im.view(cx, cy, cw, ch).to_image()).to_rgb8())
}

pub fn png(img: &RgbImage) -> Vec<u8> {
    let mut v = Vec::new();
    let _ = DynamicImage::ImageRgb8(img.clone()).write_to(&mut std::io::Cursor::new(&mut v), image::ImageFormat::Png);
    v
}

pub fn jpeg(img: &RgbImage) -> Vec<u8> {
    let mut v = Vec::new();
    let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut v, 85);
    let _ = DynamicImage::ImageRgb8(img.clone()).write_with_encoder(enc);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> RgbImage {
        let mut im: RgbImage = ImageBuffer::from_pixel(1920, 1080, Rgb([250, 248, 240]));
        fill(&mut im, 140, 140, 800, 120, Rgb([20, 30, 60]));
        fill(&mut im, 1100, 300, 600, 500, Rgb([220, 60, 40]));
        fill(&mut im, 140, 900, 1640, 4, Rgb([20, 30, 60]));
        im
    }

    #[test]
    fn palette_roles() {
        let p = palette(&sample(), 5);
        assert!(p.bg.starts_with("#f9") || p.bg.starts_with("#fa"), "{p:?}");
        assert!(p.ink_contrast >= 4.5, "{p:?}");
        assert!(p.accent.starts_with("#dc") || p.accent.starts_with("#db"), "{p:?}");
    }

    #[test]
    fn finds_blocks() {
        let b = blocks(&sample(), 24, 18);
        assert_eq!(b.bg, "#faf8f0");
        assert_eq!(b.blocks.len(), 3, "{b:?}");
        let red = b.blocks.iter().find(|k| k.x > 1000).unwrap();
        assert!((red.x - 1100).abs() <= 6 && (red.w - 600).abs() <= 8, "{red:?}");
        assert_eq!(red.kind, "khối màu");
        assert!(b.blocks.iter().any(|k| k.kind == "đường kẻ"), "{b:?}");
    }

    #[test]
    fn compare_scores() {
        let a = sample();
        assert_eq!(compare(&a, &a).score, 100.0);
        let blank: RgbImage = ImageBuffer::from_pixel(1920, 1080, Rgb([250, 248, 240]));
        let c = compare(&a, &blank);
        assert!(c.score < 100.0 && c.score > 50.0, "{c:?}");
        assert!(c.worst[0].0.contains("phải") || c.worst[0].0.contains("giữa"));
        let _ = compare_sheet(&a, &blank);
        let _ = overlay(&a, &blocks(&a, 24, 18));
    }

    #[test]
    fn crop_region() {
        let b = png(&sample());
        let c = crop(&b, 1100.0, 300.0, 600.0, 500.0).unwrap();
        assert_eq!((c.width(), c.height()), (600, 500));
    }
}
