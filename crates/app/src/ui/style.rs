//! Màu, cỡ, 8 theme sáng/tối (paper, ocean, emerald, nordic, midnight, graphite, sunset, obsidian)
//! làm nguồn chân lý duy nhất cho cả Iced 0.14 và WebView2 (`edit.html`, `stage.html`).

use iced::widget::{button, container, overlay, pick_list, svg, text_editor, text_input};
use iced::{border, Background, Border, Color, Font, Shadow, Theme, Vector};
use std::sync::atomic::{AtomicU8, Ordering};

pub const fn rgb(hex: u32) -> Color { Color::from_rgb8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8) }
pub const fn rgba(hex: u32, a: f32) -> Color { let c = rgb(hex); Color { a, ..c } }

// ── 8 theme sáng/tối (4 Sáng + 4 Tối) ──
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeId {
    #[default]
    Paper,
    Ocean,
    Emerald,
    Nordic,
    Midnight,
    Graphite,
    Sunset,
    Obsidian,
}

impl ThemeId {
    pub const LIGHT: [ThemeId; 4] = [ThemeId::Paper, ThemeId::Ocean, ThemeId::Emerald, ThemeId::Nordic];
    pub const DARK: [ThemeId; 4] = [ThemeId::Midnight, ThemeId::Graphite, ThemeId::Sunset, ThemeId::Obsidian];
    pub const ALL: [ThemeId; 8] = [
        ThemeId::Paper,
        ThemeId::Ocean,
        ThemeId::Emerald,
        ThemeId::Nordic,
        ThemeId::Midnight,
        ThemeId::Graphite,
        ThemeId::Sunset,
        ThemeId::Obsidian,
    ];

    pub fn id(self) -> &'static str {
        match self {
            ThemeId::Paper => "paper",
            ThemeId::Ocean => "ocean",
            ThemeId::Emerald => "emerald",
            ThemeId::Nordic => "nordic",
            ThemeId::Midnight => "midnight",
            ThemeId::Graphite => "graphite",
            ThemeId::Sunset => "sunset",
            ThemeId::Obsidian => "obsidian",
        }
    }

    pub fn from_id(s: &str) -> Self {
        match s {
            "ocean" => ThemeId::Ocean,
            "emerald" => ThemeId::Emerald,
            "nordic" => ThemeId::Nordic,
            "midnight" => ThemeId::Midnight,
            "graphite" => ThemeId::Graphite,
            "sunset" => ThemeId::Sunset,
            "obsidian" => ThemeId::Obsidian,
            _ => ThemeId::Paper,
        }
    }

    fn as_u8(self) -> u8 {
        match self {
            ThemeId::Paper => 0,
            ThemeId::Ocean => 1,
            ThemeId::Emerald => 2,
            ThemeId::Nordic => 3,
            ThemeId::Midnight => 4,
            ThemeId::Graphite => 5,
            ThemeId::Sunset => 6,
            ThemeId::Obsidian => 7,
        }
    }

    fn from_u8(v: u8) -> Self {
        match v {
            1 => ThemeId::Ocean,
            2 => ThemeId::Emerald,
            3 => ThemeId::Nordic,
            4 => ThemeId::Midnight,
            5 => ThemeId::Graphite,
            6 => ThemeId::Sunset,
            7 => ThemeId::Obsidian,
            _ => ThemeId::Paper,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    #[allow(dead_code)]
    pub id: ThemeId,
    pub name: &'static str,
    pub desc: &'static str,
    pub dark: bool,
    pub acc: Color,
    pub acc2: Color,
    pub acc_soft: Color,
    pub on_acc: Color,
    pub bg: Color,
    pub card: Color,
    pub surface: Color,
    pub surface2: Color,
    pub stage: Color,
    pub tray: Color,
    #[allow(dead_code)]
    pub tray_line: Color,
    pub hair: Color,
    pub line: Color,
    pub line2: Color,
    pub hov: Color,
    pub ink: Color,
    pub ico: Color,
    pub muted: Color,
    pub muted2: Color,
    pub sel: Color,
    pub blue: Color,
    pub blue_soft: Color,
    pub danger: Color,
    pub danger_bg: Color,
    pub danger_line: Color,
    pub ok: Color,
    pub ok_bg: Color,
    pub ok_line: Color,
    pub warn: Color,
    pub warn_bg: Color,
    pub warn_line: Color,
    pub scrim: Color,
    pub dot: Color,
    pub sw_bg: Color,
    pub sw_acc: Color,
}

pub const fn palette(id: ThemeId) -> Palette {
    match id {
        ThemeId::Paper => Palette {
            id,
            name: "Sáng",
            desc: "Trung tính · Cam san hô",
            dark: false,
            acc: rgb(0xc43e1c),
            acc2: rgb(0xd9532f),
            acc_soft: rgb(0xfdf0ec),
            on_acc: Color::WHITE,
            bg: rgb(0xf3f3f5),
            card: rgb(0xffffff),
            surface: rgb(0xffffff),
            surface2: rgb(0xf5f5f6),
            stage: rgb(0xebebee),
            tray: rgb(0xf3f3f5),
            tray_line: rgb(0xdcdce1),
            hair: rgb(0xe6e6ea),
            line: rgb(0xe4e4e8),
            line2: rgb(0xd0d0d7),
            hov: rgb(0xededf0),
            ink: rgb(0x18181b),
            ico: rgb(0x52525b),
            muted: rgb(0x52525b),
            muted2: rgb(0x6f6f79),
            sel: rgba(0xc43e1c, 0.11),
            blue: rgb(0x2563eb),
            blue_soft: rgb(0xeef3fe),
            danger: rgb(0xb91c1c),
            danger_bg: rgb(0xfef2f2),
            danger_line: rgb(0xfecaca),
            ok: rgb(0x15803d),
            ok_bg: rgb(0xecfdf5),
            ok_line: rgb(0xa7f3d0),
            warn: rgb(0xb45309),
            warn_bg: rgb(0xfffbeb),
            warn_line: rgb(0xfde68a),
            scrim: rgba(0x0f172a, 0.42),
            dot: rgba(0x18181b, 0.08),
            sw_bg: rgb(0xf7f7f9),
            sw_acc: rgb(0xc43e1c),
        },
        ThemeId::Ocean => Palette {
            id,
            name: "Biển xanh",
            desc: "Trong trẻo · Xanh lam",
            dark: false,
            acc: rgb(0x1d5ee0),
            acc2: rgb(0x3b7bff),
            acc_soft: rgb(0xeaf2ff),
            on_acc: Color::WHITE,
            bg: rgb(0xf4f8ff),
            card: rgb(0xffffff),
            surface: rgb(0xffffff),
            surface2: rgb(0xedf3fc),
            stage: rgb(0xe3ecf8),
            tray: rgb(0xebf1fa),
            tray_line: rgb(0xcddbf0),
            hair: rgb(0xe0e9f6),
            line: rgb(0xd6e2f3),
            line2: rgb(0xbdd0ea),
            hov: rgb(0xe8f0fc),
            ink: rgb(0x0f1b2e),
            ico: rgb(0x475b78),
            muted: rgb(0x475b78),
            muted2: rgb(0x6d819e),
            sel: rgba(0x1d5ee0, 0.11),
            blue: rgb(0x1d5ee0),
            blue_soft: rgb(0xeaf2ff),
            danger: rgb(0xb91c1c),
            danger_bg: rgb(0xfef2f2),
            danger_line: rgb(0xfecaca),
            ok: rgb(0x15803d),
            ok_bg: rgb(0xecfdf5),
            ok_line: rgb(0xa7f3d0),
            warn: rgb(0xb45309),
            warn_bg: rgb(0xfffbeb),
            warn_line: rgb(0xfde68a),
            scrim: rgba(0x0f172a, 0.42),
            dot: rgba(0x1e3a8a, 0.08),
            sw_bg: rgb(0xf2f7ff),
            sw_acc: rgb(0x1d5ee0),
        },
        ThemeId::Emerald => Palette {
            id,
            name: "Rừng xanh",
            desc: "Tươi mát · Ngọc lục bảo",
            dark: false,
            acc: rgb(0x0d7a5a),
            acc2: rgb(0x119870),
            acc_soft: rgb(0xe6f6f0),
            on_acc: Color::WHITE,
            bg: rgb(0xf4faf7),
            card: rgb(0xffffff),
            surface: rgb(0xffffff),
            surface2: rgb(0xecf5f1),
            stage: rgb(0xe1eee7),
            tray: rgb(0xeaf3ee),
            tray_line: rgb(0xc6ded2),
            hair: rgb(0xdcebe3),
            line: rgb(0xd2e5db),
            line2: rgb(0xb8d5c6),
            hov: rgb(0xe6f2ec),
            ink: rgb(0x0f241b),
            ico: rgb(0x446255),
            muted: rgb(0x446255),
            muted2: rgb(0x69877a),
            sel: rgba(0x0d7a5a, 0.11),
            blue: rgb(0x0d7a5a),
            blue_soft: rgb(0xe6f6f0),
            danger: rgb(0xb91c1c),
            danger_bg: rgb(0xfef2f2),
            danger_line: rgb(0xfecaca),
            ok: rgb(0x0d7a5a),
            ok_bg: rgb(0xe6f6f0),
            ok_line: rgb(0xa7f3d0),
            warn: rgb(0xb45309),
            warn_bg: rgb(0xfffbeb),
            warn_line: rgb(0xfde68a),
            scrim: rgba(0x0f172a, 0.42),
            dot: rgba(0x064e3b, 0.08),
            sw_bg: rgb(0xf2faf6),
            sw_acc: rgb(0x0d7a5a),
        },
        ThemeId::Nordic => Palette {
            id,
            name: "Bắc Âu",
            desc: "Tối giản · Xanh chàm",
            dark: false,
            acc: rgb(0x4f46e5),
            acc2: rgb(0x6366f1),
            acc_soft: rgb(0xeef2ff),
            on_acc: Color::WHITE,
            bg: rgb(0xf7f8fc),
            card: rgb(0xffffff),
            surface: rgb(0xffffff),
            surface2: rgb(0xf1f3f9),
            stage: rgb(0xe6e9f2),
            tray: rgb(0xeef0f7),
            tray_line: rgb(0xd4d9e8),
            hair: rgb(0xe4e7f0),
            line: rgb(0xdde1ec),
            line2: rgb(0xc6ccd9),
            hov: rgb(0xecedf5),
            ink: rgb(0x111827),
            ico: rgb(0x4b5563),
            muted: rgb(0x4b5563),
            muted2: rgb(0x6b7280),
            sel: rgba(0x4f46e5, 0.11),
            blue: rgb(0x4f46e5),
            blue_soft: rgb(0xeef2ff),
            danger: rgb(0xb91c1c),
            danger_bg: rgb(0xfef2f2),
            danger_line: rgb(0xfecaca),
            ok: rgb(0x15803d),
            ok_bg: rgb(0xecfdf5),
            ok_line: rgb(0xa7f3d0),
            warn: rgb(0xb45309),
            warn_bg: rgb(0xfffbeb),
            warn_line: rgb(0xfde68a),
            scrim: rgba(0x0f172a, 0.42),
            dot: rgba(0x312e81, 0.08),
            sw_bg: rgb(0xf7f8fc),
            sw_acc: rgb(0x4f46e5),
        },
        ThemeId::Midnight => Palette {
            id,
            name: "Đêm sâu",
            desc: "Xanh đêm · Cam san hô",
            dark: true,
            acc: rgb(0xff6b4a),
            acc2: rgb(0xff8568),
            acc_soft: rgba(0xff6b4a, 0.18),
            on_acc: Color::WHITE,
            bg: rgb(0x0f131c),
            card: rgb(0x151a26),
            surface: rgb(0x181e2c),
            surface2: rgb(0x1f2637),
            stage: rgb(0x090c12),
            tray: rgb(0x141925),
            tray_line: rgb(0x262f42),
            hair: rgb(0x222a3b),
            line: rgb(0x262f42),
            line2: rgb(0x354159),
            hov: rgb(0x242c3f),
            ink: rgb(0xf1f5f9),
            ico: rgb(0x9aa6bd),
            muted: rgb(0x9aa6bd),
            muted2: rgb(0x6e7b94),
            sel: rgba(0xff6b4a, 0.18),
            blue: rgb(0x60a5fa),
            blue_soft: rgba(0x60a5fa, 0.16),
            danger: rgb(0xf87171),
            danger_bg: rgba(0xef4444, 0.16),
            danger_line: rgba(0xf87171, 0.36),
            ok: rgb(0x34d399),
            ok_bg: rgba(0x10b981, 0.16),
            ok_line: rgba(0x34d399, 0.34),
            warn: rgb(0xfbbf24),
            warn_bg: rgba(0xf59e0b, 0.16),
            warn_line: rgba(0xfbbf24, 0.36),
            scrim: rgba(0x000000, 0.60),
            dot: rgba(0xcbd5e1, 0.09),
            sw_bg: rgb(0x0f131c),
            sw_acc: rgb(0xff6b4a),
        },
        ThemeId::Graphite => Palette {
            id,
            name: "Than chì",
            desc: "Studio trung tính · Xanh điện",
            dark: true,
            acc: rgb(0x3b82f6),
            acc2: rgb(0x60a5fa),
            acc_soft: rgba(0x3b82f6, 0.18),
            on_acc: Color::WHITE,
            bg: rgb(0x121316),
            card: rgb(0x181a1e),
            surface: rgb(0x1c1e23),
            surface2: rgb(0x24272d),
            stage: rgb(0x0b0c0e),
            tray: rgb(0x16181c),
            tray_line: rgb(0x2a2d35),
            hair: rgb(0x252830),
            line: rgb(0x2c2f38),
            line2: rgb(0x3d414d),
            hov: rgb(0x282b33),
            ink: rgb(0xf3f4f6),
            ico: rgb(0x9ca3af),
            muted: rgb(0x9ca3af),
            muted2: rgb(0x717684),
            sel: rgba(0x3b82f6, 0.18),
            blue: rgb(0x60a5fa),
            blue_soft: rgba(0x3b82f6, 0.18),
            danger: rgb(0xf87171),
            danger_bg: rgba(0xef4444, 0.16),
            danger_line: rgba(0xf87171, 0.36),
            ok: rgb(0x34d399),
            ok_bg: rgba(0x10b981, 0.16),
            ok_line: rgba(0x34d399, 0.34),
            warn: rgb(0xfbbf24),
            warn_bg: rgba(0xf59e0b, 0.16),
            warn_line: rgba(0xfbbf24, 0.36),
            scrim: rgba(0x000000, 0.62),
            dot: rgba(0xffffff, 0.08),
            sw_bg: rgb(0x121316),
            sw_acc: rgb(0x3b82f6),
        },
        ThemeId::Sunset => Palette {
            id,
            name: "Hoàng hôn",
            desc: "Tím trầm · Hồng san hô",
            dark: true,
            acc: rgb(0xf05d7b),
            acc2: rgb(0xff7a96),
            acc_soft: rgba(0xf05d7b, 0.18),
            on_acc: Color::WHITE,
            bg: rgb(0x130e1c),
            card: rgb(0x1b1428),
            surface: rgb(0x201830),
            surface2: rgb(0x291f3d),
            stage: rgb(0x0c0813),
            tray: rgb(0x181224),
            tray_line: rgb(0x33274a),
            hair: rgb(0x2c2140),
            line: rgb(0x33274a),
            line2: rgb(0x483868),
            hov: rgb(0x2e2344),
            ink: rgb(0xf6f0fc),
            ico: rgb(0xb5a6cc),
            muted: rgb(0xb5a6cc),
            muted2: rgb(0x8776a3),
            sel: rgba(0xf05d7b, 0.18),
            blue: rgb(0xc084fc),
            blue_soft: rgba(0xc084fc, 0.18),
            danger: rgb(0xfb7185),
            danger_bg: rgba(0xf43f5e, 0.18),
            danger_line: rgba(0xfb7185, 0.36),
            ok: rgb(0x34d399),
            ok_bg: rgba(0x10b981, 0.16),
            ok_line: rgba(0x34d399, 0.34),
            warn: rgb(0xfbbf24),
            warn_bg: rgba(0xf59e0b, 0.16),
            warn_line: rgba(0xfbbf24, 0.36),
            scrim: rgba(0x08040f, 0.64),
            dot: rgba(0xe9d5ff, 0.08),
            sw_bg: rgb(0x130e1c),
            sw_acc: rgb(0xf05d7b),
        },
        ThemeId::Obsidian => Palette {
            id,
            name: "Hổ phách",
            desc: "Đen ngọc · Vàng hổ phách",
            dark: true,
            acc: rgb(0xf59e0b),
            acc2: rgb(0xfbbf24),
            acc_soft: rgba(0xf59e0b, 0.18),
            on_acc: rgb(0x14120e),
            bg: rgb(0x0e1114),
            card: rgb(0x14191e),
            surface: rgb(0x181e24),
            surface2: rgb(0x20272f),
            stage: rgb(0x080a0c),
            tray: rgb(0x13181d),
            tray_line: rgb(0x28313a),
            hair: rgb(0x222a32),
            line: rgb(0x28313a),
            line2: rgb(0x394552),
            hov: rgb(0x242c35),
            ink: rgb(0xf4f6f8),
            ico: rgb(0x9aa7b4),
            muted: rgb(0x9aa7b4),
            muted2: rgb(0x6f7c8a),
            sel: rgba(0xf59e0b, 0.18),
            blue: rgb(0x38bdf8),
            blue_soft: rgba(0x38bdf8, 0.16),
            danger: rgb(0xf87171),
            danger_bg: rgba(0xef4444, 0.16),
            danger_line: rgba(0xf87171, 0.36),
            ok: rgb(0x34d399),
            ok_bg: rgba(0x10b981, 0.16),
            ok_line: rgba(0x34d399, 0.34),
            warn: rgb(0xfbbf24),
            warn_bg: rgba(0xf59e0b, 0.16),
            warn_line: rgba(0xfbbf24, 0.36),
            scrim: rgba(0x000000, 0.64),
            dot: rgba(0xfde68a, 0.08),
            sw_bg: rgb(0x0e1114),
            sw_acc: rgb(0xf59e0b),
        },
    }
}

pub fn color_rgba8(c: Color) -> (u8, u8, u8, u8) {
    let ch = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    (ch(c.r), ch(c.g), ch(c.b), ch(c.a))
}

pub fn color_css(c: Color) -> String {
    let (r, g, b, a) = color_rgba8(c);
    if a >= 254 {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("rgba({r},{g},{b},{:.3})", c.a.clamp(0.0, 1.0))
    }
}

/// Bộ biến CSS đồng bộ từ `Palette` sang WebView2 (`edit.html`, `stage.html`).
pub fn webview_theme_pairs(p: Palette) -> Vec<(&'static str, String)> {
    let (stage_shadow, stage_ring, shared_bg, shared_fg) = if p.dark {
        (
            "0 4px 14px rgba(0,0,0,.45),0 22px 58px rgba(0,0,0,.62)",
            "rgba(255,255,255,.10)",
            "rgba(167,139,250,.18)",
            "#c4b5fd",
        )
    } else {
        (
            "0 2px 6px rgba(15,23,42,.08),0 18px 46px rgba(15,23,42,.13)",
            "rgba(15,23,42,.08)",
            "#f3eefe",
            "#7c3aed",
        )
    };
    vec![
        ("--od-scheme", if p.dark { "dark" } else { "light" }.to_string()),
        ("--od-bg", color_css(p.bg)),
        ("--od-card", color_css(p.card)),
        ("--od-surface", color_css(p.surface)),
        ("--od-surface2", color_css(p.surface2)),
        ("--od-stage", color_css(p.stage)),
        ("--od-tray", color_css(p.tray)),
        ("--od-hair", color_css(p.hair)),
        ("--od-line", color_css(p.line)),
        ("--od-line2", color_css(p.line2)),
        ("--od-hov", color_css(p.hov)),
        ("--od-ink", color_css(p.ink)),
        ("--od-muted", color_css(p.muted)),
        ("--od-muted2", color_css(p.muted2)),
        ("--od-sel", color_css(p.sel)),
        ("--od-acc", color_css(p.acc)),
        ("--od-acc2", color_css(p.acc2)),
        ("--od-acc-soft", color_css(p.acc_soft)),
        ("--od-on-acc", color_css(p.on_acc)),
        ("--od-blue", color_css(p.blue)),
        ("--od-blue-soft", color_css(p.blue_soft)),
        ("--od-danger", color_css(p.danger)),
        ("--od-danger-bg", color_css(p.danger_bg)),
        ("--od-ok", color_css(p.ok)),
        ("--od-warn", color_css(p.warn)),
        ("--od-dot", color_css(p.dot)),
        ("--od-stage-shadow", stage_shadow.to_string()),
        ("--od-stage-ring", stage_ring.to_string()),
        ("--od-shared-bg", shared_bg.to_string()),
        ("--od-shared-fg", shared_fg.to_string()),
    ]
}

/// Chuỗi CSS `:root{...}` tiêm vào HTML của WebView2 lúc phục vụ trang (0 chớp trắng).
pub fn webview_theme_css(p: Palette) -> String {
    let mut s = String::from(":root{color-scheme:");
    s.push_str(if p.dark { "dark" } else { "light" });
    s.push(';');
    for (k, v) in webview_theme_pairs(p) {
        s.push_str(k);
        s.push(':');
        s.push_str(&v);
        s.push(';');
    }
    s.push('}');
    s
}

/// Script JS đẩy theme trực tiếp vào WebView2 đang mở (đổi tức thời không reload).
pub fn webview_theme_script(p: Palette, right_px: Option<f32>) -> String {
    let mut map = serde_json::Map::new();
    for (k, v) in webview_theme_pairs(p) {
        map.insert(k.to_string(), serde_json::Value::String(v));
    }
    let vars = serde_json::Value::Object(map);
    match right_px {
        Some(rw) if rw.is_finite() && rw >= 160.0 => {
            format!("window.__odApplyTheme&&window.__odApplyTheme({vars},{});", rw.round() as i32)
        }
        _ => format!("window.__odApplyTheme&&window.__odApplyTheme({vars},null);"),
    }
}

static ACTIVE_THEME: AtomicU8 = AtomicU8::new(0);

pub fn set_theme(id: ThemeId) {
    ACTIVE_THEME.store(id.as_u8(), Ordering::Relaxed);
}

pub fn current_theme() -> ThemeId {
    ThemeId::from_u8(ACTIVE_THEME.load(Ordering::Relaxed))
}

pub fn pal() -> Palette {
    palette(current_theme())
}

// ── giữ hằng mặc định cho màn người trình bày / đối chiếu ──
pub const BLUE: Color = rgb(0x2563eb);

// ── màn người trình bày (presenter.css — luôn giữ nền tối) ──
pub const P_BG: Color = rgb(0x1b1b1b);
pub const P_BAR: Color = rgb(0x202020);
pub const P_PANEL: Color = rgb(0x242424);
pub const P_PANEL2: Color = rgb(0x2d2d2d);
pub const P_LINE: Color = rgb(0x363636);
pub const P_LINE2: Color = rgb(0x444444);
pub const P_TXT: Color = rgb(0xececec);
pub const P_MUT: Color = rgb(0x9b9b9b);
pub const P_ACC2: Color = rgb(0x6b9bff);
pub const P_OK: Color = rgb(0x4caf7d);
pub const P_POP: Color = rgb(0x2a2a2a);

/// Phông giao diện: Inter (Google Fonts, OFL), nhúng sẵn các độ đậm để chữ nửa đậm không rơi sang phông khác.
pub const UI: Font = Font::with_name("Inter");
pub const BOLD: Font = Font { weight: iced::font::Weight::Bold, ..UI };
pub const SEMI: Font = Font { weight: iced::font::Weight::Semibold, ..UI };
pub const MEDIUM: Font = Font { weight: iced::font::Weight::Medium, ..UI };
pub const ITALIC: Font = Font { style: iced::font::Style::Italic, ..UI };
pub const FONTS: [&[u8]; 5] = [
    include_bytes!("../../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../../assets/fonts/Inter-Italic.ttf"),
    include_bytes!("../../assets/fonts/Inter-Medium.ttf"),
    include_bytes!("../../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../../assets/fonts/Inter-Bold.ttf"),
];

pub fn fill(c: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style { background: Some(Background::Color(c)), ..Default::default() }
}
/// Màu chữ pha loãng: nền cho nút, ô nhập… hợp với mọi chủ đề mà không cần viền.
pub fn tint(a: f32) -> Color { let p = pal(); Color { a: if p.dark { a * 1.5 } else { a }, ..p.ink } }

/// Khối nền. Viền trung tính (`line`, `line2`) không vẽ thành nét: khối trùng màu nền thì tách bằng bóng rất nhẹ.
/// Viền có ý nghĩa (màu nhấn, báo lỗi…) vẫn giữ.
pub fn panel(bg: Color, radius: f32, line: Option<Color>) -> impl Fn(&Theme) -> container::Style {
    move |_| {
        let p = pal();
        let neutral = line.is_some_and(|c| c == p.line || c == p.line2);
        let line = if neutral { None } else { line };
        let raised = neutral && bg == p.surface;
        container::Style {
            background: Some(Background::Color(if raised && p.dark { p.surface2 } else { bg })),
            border: Border { radius: radius.into(), width: if line.is_some() { 1.0 } else { 0.0 }, color: line.unwrap_or(Color::TRANSPARENT) },
            shadow: if raised && !p.dark { Shadow { color: rgba(0x101828, 0.10), offset: Vector::new(0.0, 1.0), blur_radius: 5.0 } } else { Shadow::default() },
            ..Default::default()
        }
    }
}
/// Hộp nổi (menu, popup): bo 12, bóng đổ; nền tối thêm viền mảnh vì bóng không thấy rõ.
pub fn pop(bg: Color, line: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(bg)),
        border: Border { radius: 12.0.into(), width: if pal().dark { 1.0 } else { 0.0 }, color: line },
        shadow: Shadow { color: rgba(0x101828, if pal().dark { 0.45 } else { 0.20 }), offset: Vector::new(0.0, 12.0), blur_radius: 36.0 },
        ..Default::default()
    }
}
pub fn card() -> impl Fn(&Theme) -> container::Style {
    move |_| {
        let p = pal();
        container::Style {
            background: Some(Background::Color(if p.dark { p.surface2 } else { p.surface })),
            border: Border { radius: 14.0.into(), width: 0.0, color: Color::TRANSPARENT },
            shadow: Shadow { color: rgba(0x000000, if p.dark { 0.35 } else { 0.11 }), offset: Vector::new(0.0, 4.0), blur_radius: 24.0 },
            ..Default::default()
        }
    }
}

fn hovered(s: button::Status) -> bool { matches!(s, button::Status::Hovered | button::Status::Pressed) }

/// Nút biểu tượng / chữ phẳng theo theme hiện tại.
pub fn flat(_t: &Theme, s: button::Status) -> button::Style {
    let p = pal();
    button::Style { background: hovered(s).then_some(Background::Color(p.hov)), text_color: p.ink, border: border::rounded(8), ..Default::default() }
}
/// Như `flat` nhưng chữ/icon màu phụ, đậm lên khi rê.
pub fn flat_muted(_t: &Theme, s: button::Status) -> button::Style {
    let p = pal();
    button::Style { background: hovered(s).then_some(Background::Color(p.hov)), text_color: if hovered(s) { p.ink } else { p.ico }, border: border::rounded(8), ..Default::default() }
}
/// Mục đang chọn trên rail / header.
pub fn rail_on(_t: &Theme, _s: button::Status) -> button::Style {
    let p = pal();
    button::Style { background: Some(Background::Color(Color { a: if p.dark { 0.12 } else { 0.075 }, ..p.ink })), text_color: p.ink, border: border::rounded(8), ..Default::default() }
}
/// Nút phụ: nền xám nhạt, không viền ("Mở file").
pub fn outline(_t: &Theme, s: button::Status) -> button::Style {
    let p = pal();
    button::Style {
        background: Some(Background::Color(tint(if hovered(s) { 0.11 } else { 0.06 }))),
        text_color: p.ink,
        border: border::rounded(8),
        ..Default::default()
    }
}
/// Nút chính theo màu accent của theme, ("Tạo slide"). Mỗi màn chỉ nên có một nút này.
pub fn ink_pill(_t: &Theme, s: button::Status) -> button::Style {
    let p = pal();
    let off = matches!(s, button::Status::Disabled);
    button::Style {
        background: Some(Background::Color(if off { p.line2 } else if hovered(s) { p.acc2 } else { p.acc })),
        text_color: if off { p.muted2 } else { p.on_acc },
        border: border::rounded(8),
        ..Default::default()
    }
}
/// Nút đặc màu chữ ("Tạo mới"): nổi bật nhưng nhường màu nhấn cho nút chính.
pub fn solid(_t: &Theme, s: button::Status) -> button::Style {
    let p = pal();
    button::Style {
        background: Some(Background::Color(Color { a: if hovered(s) { 0.84 } else { 1.0 }, ..p.ink })),
        text_color: p.surface,
        border: border::rounded(8),
        ..Default::default()
    }
}
/// Nút nhỏ ("Tải về", "Chỉnh sửa").
pub fn small(_t: &Theme, s: button::Status) -> button::Style {
    let p = pal();
    button::Style {
        background: Some(Background::Color(tint(if hovered(s) { 0.11 } else { 0.06 }))),
        text_color: p.ink,
        border: border::rounded(8),
        ..Default::default()
    }
}
/// Nút nổi trên ảnh (xoá thẻ): nền đặc và bóng để rõ trên mọi ảnh.
pub fn on_image(_t: &Theme, s: button::Status) -> button::Style {
    let p = pal();
    button::Style {
        background: Some(Background::Color(if hovered(s) { p.hov } else { p.surface })),
        text_color: p.ink,
        border: border::rounded(8),
        shadow: Shadow { color: rgba(0x000000, 0.28), offset: Vector::new(0.0, 1.0), blur_radius: 6.0 },
        ..Default::default()
    }
}
/// Hàng trong menu thả xuống.
pub fn menu_item(_t: &Theme, s: button::Status) -> button::Style {
    let p = pal();
    button::Style { background: hovered(s).then_some(Background::Color(p.hov)), text_color: p.ink, border: border::rounded(8), ..Default::default() }
}
/// Ô ảnh thu nhỏ: viền màu nhấn khi chọn.
pub fn thumb(sel: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, s| {
        let p = pal();
        button::Style {
            background: Some(Background::Color(p.surface)),
            border: Border { color: if sel { p.acc } else if hovered(s) { p.line2 } else { Color::TRANSPARENT }, width: if sel { 2.0 } else { 1.0 }, radius: 4.0.into() },
            ..Default::default()
        }
    }
}

// ── nút trên nền tối (presenter.css) ──
/// `.ib`: nút nhỏ xám
pub fn p_ib(_t: &Theme, s: button::Status) -> button::Style {
    button::Style { background: hovered(s).then_some(Background::Color(P_PANEL2)), text_color: if hovered(s) { P_TXT } else { P_MUT }, border: border::rounded(7), ..Default::default() }
}
/// `.tb`: nút có viền
pub fn p_tb(_t: &Theme, s: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(if hovered(s) { P_PANEL2 } else { P_PANEL })),
        text_color: P_TXT, border: Border { color: P_LINE2, width: 1.0, radius: 7.0.into() }, ..Default::default()
    }
}
/// `.tb.end`: "Kết thúc trình chiếu"
pub fn p_end(_t: &Theme, s: button::Status) -> button::Style {
    button::Style { background: Some(Background::Color(if hovered(s) { P_ACC2 } else { BLUE })), text_color: Color::WHITE, border: border::rounded(7), ..Default::default() }
}
/// `.tool` (bật = nền xanh)
pub fn p_tool(on: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, s| button::Style {
        background: if on { Some(Background::Color(BLUE)) } else { hovered(s).then_some(Background::Color(P_PANEL2)) },
        text_color: if on || hovered(s) { Color::WHITE } else { rgb(0xcfcfcf) }, border: border::rounded(7), ..Default::default()
    }
}
/// `.navb`: nút tròn ‹ ›
pub fn p_nav(_t: &Theme, s: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(if hovered(s) { BLUE } else { P_PANEL })),
        text_color: if hovered(s) { Color::WHITE } else { P_TXT },
        border: Border { color: if hovered(s) { BLUE } else { P_LINE2 }, width: 1.0, radius: 20.0.into() }, ..Default::default()
    }
}
/// `.pop .it`: hàng trong popup tối
pub fn p_item(_t: &Theme, s: button::Status) -> button::Style {
    button::Style { background: hovered(s).then_some(Background::Color(rgb(0x383838))), text_color: P_TXT, border: border::rounded(7), ..Default::default() }
}
/// Nút xanh đặc nhỏ (Đặt, Mở bình chọn…)
pub fn p_pri(_t: &Theme, s: button::Status) -> button::Style {
    button::Style { background: Some(Background::Color(if hovered(s) { P_ACC2 } else { BLUE })), text_color: Color::WHITE, border: border::rounded(6), ..Default::default() }
}
/// ô ảnh thu nhỏ ở dải dưới / lưới (tối)
pub fn p_thumb(cur: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, s| button::Style {
        background: Some(Background::Color(rgb(0x111111))),
        border: Border { color: if cur { BLUE } else if hovered(s) { rgb(0x777777) } else { Color::TRANSPARENT }, width: 2.0, radius: 6.0.into() },
        ..Default::default()
    }
}

pub fn p_input(_t: &Theme, _s: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: Background::Color(P_BG), border: Border { color: P_LINE2, width: 1.0, radius: 6.0.into() },
        icon: P_MUT, placeholder: rgb(0x777777), value: P_TXT, selection: rgba(0x2563eb, 0.5),
    }
}
pub fn input(_t: &Theme, s: text_input::Status) -> text_input::Style {
    let p = pal();
    let focus = matches!(s, text_input::Status::Focused { .. });
    text_input::Style {
        background: Background::Color(tint(0.05)),
        border: Border { color: if focus { p.acc } else { Color::TRANSPARENT }, width: 1.0, radius: 8.0.into() },
        icon: p.ico,
        placeholder: p.muted2,
        value: p.ink,
        selection: p.sel,
    }
}
/// Khung cuộn dùng chung: thanh cuộn mảnh, nền trong, đậm lên khi rê (thay kiểu mặc định của Iced).
pub fn scroll<'a, M: 'a>(e: impl Into<iced::Element<'a, M>>) -> iced::widget::Scrollable<'a, M> {
    use iced::widget::scrollable::{Direction, Scrollbar};
    iced::widget::scrollable(e).direction(Direction::Vertical(Scrollbar::new().width(8).scroller_width(6).margin(1))).style(scroll_style)
}
fn scroll_style(t: &Theme, s: iced::widget::scrollable::Status) -> iced::widget::scrollable::Style {
    use iced::widget::scrollable::{default, Status};
    // xám giữa: rõ trên cả nền sáng lẫn nền tối (màn người trình bày luôn tối)
    let hot = matches!(s, Status::Hovered { is_vertical_scrollbar_hovered: true, .. } | Status::Dragged { .. });
    let mut st = default(t, s);
    for r in [&mut st.vertical_rail, &mut st.horizontal_rail] {
        r.background = None;
        r.scroller.background = Background::Color(rgba(0x85858f, if hot { 0.85 } else { 0.5 }));
        r.scroller.border = border::rounded(3);
    }
    st
}
/// Ô tìm kiếm trên thanh tiêu đề.
pub fn search(_t: &Theme, s: text_input::Status) -> text_input::Style {
    let p = pal();
    let line = match s { text_input::Status::Focused { .. } => p.acc, text_input::Status::Hovered => tint(0.12), _ => Color::TRANSPARENT };
    text_input::Style {
        background: Background::Color(if matches!(s, text_input::Status::Focused { .. }) { p.surface } else { tint(0.055) }),
        border: Border { color: line, width: 1.0, radius: 8.0.into() },
        icon: p.ico,
        placeholder: p.muted2,
        value: p.ink,
        selection: p.sel,
    }
}
pub fn editor_plain(_t: &Theme, _s: text_editor::Status) -> text_editor::Style {
    let p = pal();
    text_editor::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border { width: 0.0, ..Default::default() },
        placeholder: p.muted2,
        value: p.ink,
        selection: p.sel,
    }
}

/// Tooltip sáng/tối tương phản cao theo theme.
pub fn tip_box() -> impl Fn(&Theme) -> container::Style {
    move |_| {
        let p = pal();
        container::Style {
            background: Some(Background::Color(if p.dark { rgb(0x2c3242) } else { rgb(0x17191e) })),
            text_color: Some(Color::WHITE),
            border: Border { radius: 6.0.into(), width: if p.dark { 1.0 } else { 0.0 }, color: p.line2 },
            ..Default::default()
        }
    }
}

/// Kiểu menu thả xuống của `pick_list` đồng bộ 8 theme sáng/tối, bo góc mềm và có bóng.
pub fn menu_style(_t: &Theme) -> overlay::menu::Style {
    let p = pal();
    overlay::menu::Style {
        background: Background::Color(p.surface),
        border: Border { color: p.line2, width: if p.dark { 1.0 } else { 0.0 }, radius: 10.0.into() },
        text_color: p.ink,
        selected_text_color: p.acc,
        selected_background: Background::Color(p.acc_soft),
        shadow: Shadow {
            color: rgba(0x000000, if p.dark { 0.42 } else { 0.14 }),
            offset: Vector::new(0.0, 6.0),
            blur_radius: 18.0,
        },
    }
}

/// Kiểu nút dropdown `pick_list` đồng bộ với `input()` trên mọi theme sáng/tối.
pub fn pick_style(t: &Theme, st: pick_list::Status) -> pick_list::Style {
    let p = pal();
    let mut x = pick_list::default(t, st);
    x.background = Background::Color(if matches!(st, pick_list::Status::Hovered) { tint(0.11) } else { tint(0.06) });
    x.border = Border { color: if matches!(st, pick_list::Status::Opened { .. }) { p.acc } else { Color::TRANSPARENT }, width: 1.0, radius: 8.0.into() };
    x.text_color = p.ink;
    x.placeholder_color = p.muted2;
    x.handle_color = p.ico;
    x
}

/// Biểu tượng SVG tô màu `c`, cỡ `size`.
pub fn icon<'a>(src: &'static str, size: f32, c: Color) -> iced::widget::Svg<'a> {
    svg(svg::Handle::from_memory(src.as_bytes())).width(size).height(size).style(move |_, _| svg::Style { color: Some(c) })
}

pub fn format_tile(sel: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, s| {
        let p = pal();
        button::Style {
            background: Some(Background::Color(if sel { p.blue_soft } else if hovered(s) { p.hov } else { tint(0.045) })),
            text_color: p.ink,
            border: Border { color: if sel { p.blue } else { Color::TRANSPARENT }, width: if sel { 1.5 } else { 1.0 }, radius: 999.0.into() },
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_roundtrip_and_dark_flags() {
        assert_eq!(ThemeId::ALL.len(), 8);
        assert_eq!(ThemeId::LIGHT.len(), 4);
        assert_eq!(ThemeId::DARK.len(), 4);
        for t in ThemeId::ALL {
            assert_eq!(ThemeId::from_id(t.id()), t);
            let p = palette(t);
            assert_eq!(p.id, t);
            assert!(!p.name.is_empty() && !p.desc.is_empty());
            let css = webview_theme_css(p);
            assert!(css.contains("--od-stage:"));
            assert!(css.contains(if p.dark { "color-scheme:dark" } else { "color-scheme:light" }));
            let js = webview_theme_script(p, Some(320.0));
            assert!(js.contains("__odApplyTheme"));
            assert!(js.contains(",320);"));
        }
        assert_eq!(ThemeId::from_id("unknown"), ThemeId::Paper);
        for t in ThemeId::LIGHT { assert!(!palette(t).dark); }
        for t in ThemeId::DARK { assert!(palette(t).dark); }
        // Obsidian dùng chữ tối trên nền vàng hổ phách để đảm bảo tương phản
        assert_ne!(palette(ThemeId::Obsidian).on_acc, Color::WHITE);
    }
}
