//! MusiQ themes. Values come from DESIGN.md.

use cpui::{BaseColor, Color, FontSet, FontSpec, Theme};

/// Corner radius of the glass panels (except the PlayerBar).
pub const PANEL_RADIUS: f32 = 14.0;

/// Onest embedded in the app (SIL OFL, `fonts/OFL.txt`); glyphs it lacks are
/// provided by system fonts.
pub fn fonts() -> FontSet {
    let mut fonts = FontSet::default();
    fonts.ui = vec![
        FontSpec::Bytes(include_bytes!("../fonts/Onest-Regular.ttf")),
        FontSpec::Bytes(include_bytes!("../fonts/Onest-Medium.ttf")),
        FontSpec::Bytes(include_bytes!("../fonts/Onest-SemiBold.ttf")),
        FontSpec::Bytes(include_bytes!("../fonts/Onest-Bold.ttf")),
    ];
    fonts
}

/// `0xRRGGBBAA`, as written in the DESIGN.md table.
const fn rgba(value: u32) -> Color {
    Color::hex(value >> 8).alpha((value & 0xFF) as f32 / 255.0)
}

/// Tokens that have no field in cpui's `Theme`.
pub struct Glass {
    pub accent_soft: Color,
    /// Start and end of the panel gradient (160°).
    pub hi: Color,
    pub lo: Color,
    /// 1 px panel border.
    pub edge: Color,
    /// Colors of the three radial background gradients (`glow-1..3`).
    pub glow: [Color; 3],
    /// Sidebar icons, in `Page::ALL` order.
    pub nav: [Color; 8],
}

pub const GLASS_LIGHT: Glass = Glass {
    accent_soft: rgba(0xB93C_0A1C),
    hi: rgba(0xFFFF_FFD1),
    lo: rgba(0xFFFF_FF85),
    edge: rgba(0xFFFF_FFE0),
    glow: [
        Color::hex(0xF7B28C),
        Color::hex(0xB7C4F2),
        Color::hex(0xA9DDD3),
    ],
    nav: [
        Color::hex(0x2563EB),
        Color::hex(0xC2410C),
        Color::hex(0x15803D),
        Color::hex(0x7E22CE),
        Color::hex(0x0F766E),
        Color::hex(0xA16207),
        Color::hex(0xBE185D),
        Color::hex(0x0E7490),
    ],
};

pub const GLASS_DARK: Glass = Glass {
    accent_soft: rgba(0xF590_6029),
    hi: rgba(0xFFFF_FF12),
    lo: rgba(0xFFFF_FF08),
    edge: rgba(0xFFFF_FF1F),
    glow: [
        Color::hex(0x36180C),
        Color::hex(0x1C2648),
        Color::hex(0x103530),
    ],
    nav: [
        Color::hex(0x7AA7FF),
        Color::hex(0xF08A55),
        Color::hex(0x6FCF8E),
        Color::hex(0xC79BFF),
        Color::hex(0x5ED3C6),
        Color::hex(0xE8C15A),
        Color::hex(0xF48FB1),
        Color::hex(0x67D4F0),
    ],
};

pub fn light() -> Theme {
    let base = Theme::light()
        .with_base_color(BaseColor::Neutral)
        .with_accent(Color::hex(0xB93C0A));
    Theme {
        background: Color::hex(0xF2F1F4),
        foreground: Color::hex(0x1C1A22),
        surface: Color::hex(0xFFFFFF),
        muted: rgba(0x0000_000B),
        muted_foreground: Color::hex(0x5C5966),
        border: rgba(0x0000_0012),
        border_strong: rgba(0x0000_0024),
        danger: Color::hex(0xA1303F),
        danger_foreground: Color::hex(0xFFFFFF),
        danger_hover: Color::hex(0x8D2A37),
        danger_active: Color::hex(0x7A2430),
        accent_foreground: Color::hex(0xFFFFFF),
        ..shape(base)
    }
}

pub fn dark() -> Theme {
    let base = Theme::dark()
        .with_base_color(BaseColor::Neutral)
        .with_accent(Color::hex(0xF59060));
    Theme {
        background: Color::hex(0x1B1A1F),
        foreground: Color::hex(0xEEEDF1),
        surface: Color::hex(0x2A2830),
        muted: rgba(0xFFFF_FF10),
        muted_foreground: Color::hex(0xB0ADB9),
        border: rgba(0xFFFF_FF14),
        border_strong: rgba(0xFFFF_FF2C),
        danger: Color::hex(0xF4A0A9),
        danger_foreground: Color::hex(0x1B1B1B),
        danger_hover: Color::hex(0xF6B1B8),
        danger_active: Color::hex(0xE8919B),
        // with_accent picks pure white or black.
        accent_foreground: Color::hex(0x231208),
        ..shape(base)
    }
}

/// Sizes and radii are the same in both themes.
fn shape(theme: Theme) -> Theme {
    Theme {
        radius_sm: 6.0,
        radius: 8.0,
        radius_lg: 12.0,
        row_height: 32.0,
        font_size_title: 26.0,
        ..theme
    }
}

/// Dialogs: rounder corners, pill buttons and fields, 20 px title.
pub fn dialog(theme: Theme) -> Theme {
    Theme {
        radius: 18.0,
        radius_lg: 18.0,
        font_size_heading: 20.0,
        ..theme
    }
}
