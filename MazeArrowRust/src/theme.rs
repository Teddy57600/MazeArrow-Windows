//! Thèmes clair et sombre : mêmes couleurs que la version .NET.

use eframe::egui::Color32;

pub struct Theme {
    pub dark: bool,
    pub palette: [Color32; 5],
    pub dot: Color32,
    pub error: Color32,
    pub hint: Color32,
    pub bg: Color32,
    pub panel: Color32,
    pub card: Color32,
    pub line: Color32,
    pub text: Color32,
    pub subtext: Color32,
    pub button: Color32,
    pub button_hover: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub star: Color32,
}

const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

impl Theme {
    pub fn new(dark: bool) -> Self {
        if dark {
            Self {
                dark,
                palette: [hex(0xE4E9F7), hex(0x8C9BFF), hex(0x3DD6C6), hex(0xF5C451), hex(0xC792FF)],
                dot: hex(0x283152),
                error: hex(0xFF5C6A),
                hint: hex(0x4ADE80),
                bg: hex(0x0F1426),
                panel: hex(0x161C33),
                card: hex(0x1B2240),
                line: hex(0x262F52),
                text: hex(0xE8ECF8),
                subtext: hex(0x8D97BA),
                button: hex(0x242C4E),
                button_hover: hex(0x303A66),
                accent: hex(0x6C7BFF),
                accent_hover: hex(0x8290FF),
                star: hex(0xF5B731),
            }
        } else {
            Self {
                dark,
                palette: [hex(0x2B3350), hex(0x4F5BD5), hex(0x0E8F8A), hex(0xB7791F), hex(0x8E44AD)],
                dot: hex(0xD5DAE8),
                error: hex(0xE5484D),
                hint: hex(0x16A34A),
                bg: hex(0xF3F5FA),
                panel: hex(0xFFFFFF),
                card: hex(0xFFFFFF),
                line: hex(0xE1E5F0),
                text: hex(0x1F2540),
                subtext: hex(0x6B7392),
                button: hex(0xE9ECF5),
                button_hover: hex(0xDCE1EF),
                accent: hex(0x4F5BD5),
                accent_hover: hex(0x6370E0),
                star: hex(0xF5B731),
            }
        }
    }
}

/// Mélange opaque de `a` vers `b` (t = 0 donne a, t = 1 donne b).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}
