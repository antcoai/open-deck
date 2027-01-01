//! Kích thước các vùng (px logic), lấy theo CSS của bản Electron. Giao diện Iced và webview dùng
//! chung số liệu này để webview nằm khớp vào chỗ trống mà Iced chừa ra.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

#[cfg(test)]
impl R {
    pub fn right(&self) -> f32 { self.x + self.w }
    pub fn bottom(&self) -> f32 { self.y + self.h }
}

/// Thanh trên của cửa sổ chính
pub const HEADER: f32 = 44.0;
/// Rail biểu tượng bên trái (--rail)
pub const RAIL_MIN: f32 = 56.0;
pub const RAIL_MAX: f32 = 220.0;
pub const RAIL_LABEL_THRESHOLD: f32 = 110.0;

pub const MIN_EDIT_LEFT_RATIO: f32 = 0.13;
pub const MAX_EDIT_LEFT_RATIO: f32 = 0.32;
pub const DEFAULT_EDIT_LEFT_RATIO: f32 = 0.16;

pub const MIN_EDIT_RIGHT_RATIO: f32 = 0.20;
pub const MAX_EDIT_RIGHT_RATIO: f32 = 0.45;
pub const DEFAULT_EDIT_RIGHT_RATIO: f32 = 0.24;

pub const MIN_NOTES_RATIO: f32 = 0.10;
pub const MAX_NOTES_RATIO: f32 = 0.42;
pub const DEFAULT_NOTES_RATIO: f32 = 0.18;

pub fn notes_h(win_h: f32, ratio: f32) -> f32 {
    let r = ratio.clamp(MIN_NOTES_RATIO, MAX_NOTES_RATIO);
    (win_h * r).clamp(88.0, (win_h * 0.45).max(120.0))
}

/// Vùng slide xem trước ở màn bộ slide (webview phủ cả vùng, sân khấu tự chừa lề 28px).
/// Cột trái dùng chung độ rộng với màn sửa để chuyển qua lại không bị nhảy.
pub fn deck_preview_custom(win_w: f32, win_h: f32, side_shown: bool, left_ratio: f32, notes_ratio: f32) -> R {
    let x = if side_shown { edit_left_w(win_w, left_ratio) } else { 0.0 };
    R { x, y: HEADER, w: (win_w - x).max(1.0), h: (win_h - HEADER - notes_h(win_h, notes_ratio)).max(1.0) }
}

// ── màn sửa slide (editor.css) ──
/// Dải biểu tượng chọn tab ở mép trái màn sửa.
pub const EDIT_RAIL: f32 = 78.0;
/// Bề rộng cả cột trái (dải tab + nội dung tab).
pub fn edit_left_w(win_w: f32, ratio: f32) -> f32 {
    let r = ratio.clamp(MIN_EDIT_LEFT_RATIO, MAX_EDIT_LEFT_RATIO);
    EDIT_RAIL + (win_w * r).clamp(160.0, (win_w * 0.36).max(200.0))
}
pub fn edit_right_w(win_w: f32, ratio: f32) -> f32 {
    let r = ratio.clamp(MIN_EDIT_RIGHT_RATIO, MAX_EDIT_RIGHT_RATIO);
    (win_w * r).clamp(260.0, (win_w * 0.48).max(320.0))
}
/// hàng thẻ "Thuộc tính | Trợ lý AI"
pub const EDIT_TABS: f32 = 40.0;
pub const EDIT_STATUS: f32 = 26.0;

/// `banner`: đang có dải cảnh báo khoá slide chạy ngang dưới cùng, trang sửa chừa chỗ cho nó.
pub fn edit_view_custom(win_w: f32, win_h: f32, side: bool, with_inspector: bool, banner: bool, left_ratio: f32, right_ratio: f32, notes_ratio: f32) -> R {
    let x = if side { edit_left_w(win_w, left_ratio) } else { 0.0 };
    let right = if with_inspector { 0.0 } else { edit_right_w(win_w, right_ratio) };
    // thẻ Thuộc tính: trang web tự vẽ khay ghi chú dưới slide, nên phủ tới đáy để cột phải cao hết
    let below = if with_inspector { if banner { EDIT_STATUS } else { 0.0 } } else { notes_h(win_h, notes_ratio) + EDIT_STATUS };
    let top = if with_inspector { HEADER } else { HEADER + EDIT_TABS };
    R { x, y: top, w: (win_w - x - right).max(1.0), h: (win_h - top - below).max(1.0) }
}

// ── màn người trình bày (presenter.css) ──
pub const P_TOP: f32 = 52.0;
pub const P_STRIP: f32 = 112.0;
pub const P_PAD: f32 = 18.0;
pub const P_TOOLS: f32 = 56.0;
pub const P_LABEL: f32 = 23.0;

/// Bề rộng cột phải: minmax(320px, 32%)
pub fn presenter_right_w(win_w: f32) -> f32 { (0.32 * (win_w - 2.0 * P_PAD)).max(320.0).min((win_w - 3.0 * P_PAD - 120.0).max(1.0)) }

/// (slide hiện tại, slide kế tiếp)
pub fn presenter(win_w: f32, win_h: f32) -> (R, R) {
    let rw = presenter_right_w(win_w);
    let lw = (win_w - 3.0 * P_PAD - rw).max(1.0);
    let cur = R { x: P_PAD, y: P_TOP + P_PAD, w: lw, h: (win_h - P_TOP - P_PAD - P_TOOLS - 12.0 - P_STRIP).max(1.0) };
    let next = R { x: 2.0 * P_PAD + lw, y: P_TOP + P_PAD + P_LABEL, w: rw, h: rw * 9.0 / 16.0 };
    (cur, next)
}

/// Cửa sổ chiếu: cả cửa sổ (sân khấu tự căn giữa, viền đen).
pub fn audience(win_w: f32, win_h: f32) -> R { R { x: 0.0, y: 0.0, w: win_w, h: win_h } }

/// Ảnh thu nhỏ trong dải dưới màn người trình bày: cao 112 − 24 − viền.
pub const STRIP_THUMB_H: f32 = 84.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deck_and_edit_share_left_column() {
        for side in [true, false] {
            let d = deck_preview_custom(1280.0, 820.0, side, 0.2, 0.18);
            let e = edit_view_custom(1280.0, 820.0, side, true, false, 0.2, 0.24, 0.18);
            assert_eq!((d.x, d.y, d.right()), (e.x, e.y, 1280.0));
            // cột Thuộc tính chạy sát đáy; có dải khoá slide thì chừa chỗ
            assert_eq!(e.bottom(), 820.0);
            assert_eq!(edit_view_custom(1280.0, 820.0, side, true, true, 0.2, 0.24, 0.18).bottom(), 820.0 - EDIT_STATUS);
        }
    }

    #[test]
    fn presenter_regions_do_not_overlap() {
        for (w, h) in [(1440.0, 860.0), (1000.0, 640.0), (2560.0, 1440.0)] {
            let (c, n) = presenter(w, h);
            assert!(c.right() + P_PAD <= n.x + 0.5, "{w}: {c:?} {n:?}");
            assert!(n.right() <= w - P_PAD + 0.5);
            assert!(c.bottom() <= h - P_STRIP - P_TOOLS + 0.5);
            assert!(n.w >= 320.0);
        }
    }

    #[test]
    fn custom_ratios_stay_positive_and_clamped() {
        let p = deck_preview_custom(1280.0, 820.0, true, 0.99, 0.99);
        assert!(p.w > 100.0 && p.h > 100.0);
        let e = edit_view_custom(1280.0, 820.0, true, false, false, 0.01, 0.99, 0.01);
        assert!(e.w > 100.0 && e.h > 100.0);
        assert!(notes_h(820.0, 0.0) >= 88.0);
    }
}
