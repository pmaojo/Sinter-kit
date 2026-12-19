//! Tema `micro_graphite`: gris grafito con acentos lavanda y botones
//! translúcidos retroiluminados. Diseño propio desde referencia interna.

use crate::color::Color;
use crate::theme::{Light, Theme, PRESET_RAINBOW};

impl Theme {
    /// Grafito micro: panel gris oscuro, serigrafía blanca pequeña,
    /// acento lavanda, display a color y verdes de vocoder/efecto.
    #[must_use]
    pub fn micro_graphite() -> Theme {
        Theme {
            name: "micro_graphite".into(),
            panel_top: Color::rgb(92, 90, 94),
            panel_bottom: Color::rgb(58, 56, 60),
            panel_edge: Color::rgb(30, 29, 32),
            label: Color::rgb(242, 240, 244),
            label_dim: Color::rgb(188, 182, 198),
            tick: Color::rgb(220, 216, 228),
            accent: Color::rgb(178, 164, 232),
            danger: Color::rgb(224, 72, 64),
            screw: Color::rgb(168, 166, 170),
            cheek: Color::rgb(70, 68, 72),
            cheek_dark: Color::rgb(40, 39, 42),
            light: Light {
                angle_deg: -118.0,
                intensity: 0.85,
            },
            relief: 0.75,
            shadow_alpha: 0.4,
            font_family: "Helvetica, Arial, sans-serif".into(),
            knob_body: None,
            label_size: 11.0,
            corner_radius: 10.0,
            brushed_panel: false,
            section_stripe: None,
            label_accent: Color::rgb(196, 184, 242),
            led_display: Color::rgb(255, 92, 72),
            preset_palette: PRESET_RAINBOW,
        }
    }
}
