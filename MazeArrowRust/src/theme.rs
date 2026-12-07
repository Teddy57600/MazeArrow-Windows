//! Thèmes de couleurs : clair, sombre, pastel, néon et sépia.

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

/// Thèmes proposés dans les options, dans l'ordre du réglage `Theme` : nom français, nom anglais.
pub const THEME_NAMES: [(&str, &str); 5] =
    [("Clair", "Light"), ("Sombre", "Dark"), ("Pastel", "Pastel"), ("Néon", "Neon"), ("Sépia", "Sepia")];

impl Theme {
    /// Thème numéro `id` (indice de `THEME_NAMES`). `dark` dit si le fond est sombre : la barre
    /// de titre de la fenêtre suit.
    pub fn new(id: usize) -> Self {
        match id {
            1 => Self {
                dark: true,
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
            },
            // Pastel : fond crème, flèches aux couleurs tendres.
            2 => Self {
                dark: false,
                palette: [hex(0x6A7190), hex(0x7C9CF5), hex(0x4FBFAE), hex(0xEFA05F), hex(0xD184D6)],
                dot: hex(0xE6DCD6),
                error: hex(0xEE6677),
                hint: hex(0x3FB87A),
                bg: hex(0xFBF6F2),
                panel: hex(0xFFFFFF),
                card: hex(0xFFFFFF),
                line: hex(0xEFE4DD),
                text: hex(0x4A4458),
                subtext: hex(0x9A8FA3),
                button: hex(0xF1E8E4),
                button_hover: hex(0xE8DCD6),
                accent: hex(0x8573E6),
                accent_hover: hex(0x9886EE),
                star: hex(0xF5B731),
            },
            // Néon : fond presque noir, couleurs vives.
            3 => Self {
                dark: true,
                palette: [hex(0xF5F5FF), hex(0x00E5FF), hex(0xB388FF), hex(0xFFE600), hex(0xFF3DCB)],
                dot: hex(0x221E40),
                error: hex(0xFF4D4D),
                hint: hex(0x39FF88),
                bg: hex(0x07060F),
                panel: hex(0x0E0C1C),
                card: hex(0x141228),
                line: hex(0x26224A),
                text: hex(0xF2F0FF),
                subtext: hex(0x8A84B8),
                button: hex(0x1C1938),
                button_hover: hex(0x2A2654),
                accent: hex(0xFF2E9A),
                accent_hover: hex(0xFF5CB0),
                star: hex(0xFFE600),
            },
            // Sépia : papier ancien, encres brunes.
            4 => Self {
                dark: false,
                palette: [hex(0x4B3A26), hex(0x8B5E34), hex(0x3F7F7A), hex(0xB8862B), hex(0x7D5A6E)],
                dot: hex(0xDCCDAA),
                error: hex(0xC0392B),
                hint: hex(0x4E8A3A),
                bg: hex(0xF4ECD8),
                panel: hex(0xFBF5E6),
                card: hex(0xFBF5E6),
                line: hex(0xE3D5B8),
                text: hex(0x4B3A26),
                subtext: hex(0x8C7A5E),
                button: hex(0xEADCBF),
                button_hover: hex(0xE0CFAC),
                accent: hex(0xA0622D),
                accent_hover: hex(0xB5753C),
                star: hex(0xD99A1E),
            },
            _ => Self {
                dark: false,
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
            },
        }
    }
}

/// Mélange opaque de `a` vers `b` (t = 0 donne a, t = 1 donne b).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}
