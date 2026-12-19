//! Tema `orbital_poly`: poli negro mate con franjas de sección
//! naranja/rojo, presets arcoíris y display LED rojo. Diseño propio.

use crate::color::Color;
use crate::theme::{Light, Theme, PRESET_RAINBOW};

impl Theme {
    /// Poli orbital: negro mate, franjas naranja/rojo, presets arcoíris, LED rojo.
    #[must_use]
    pub fn orbital_poly() -> Theme {
        Theme {
            name: "orbital_poly".into(),
            panel_top: Color::rgb(32, 32, 36),
            panel_bottom: Color::rgb(14, 14, 17),
            panel_edge: Color::rgb(6, 6, 8),
            label: Color::rgb(246, 246, 244),
            label_dim: Color::rgb(244, 138, 62),
            tick: Color::rgb(232, 232, 230),
            accent: Color::rgb(244, 110, 28),
            danger: Color::rgb(222, 40, 32),
            screw: Color::rgb(160, 162, 166),
            cheek: Color::rgb(96, 98, 104),
            cheek_dark: Color::rgb(52, 54, 60),
            light: Light {
                angle_deg: -118.0,
                intensity: 0.95,
            },
            relief: 0.9,
            shadow_alpha: 0.55,
            font_family: "Helvetica, Arial, sans-serif".into(),
            knob_body: None,
            label_size: 11.5,
            corner_radius: 8.0,
            brushed_panel: false,
            section_stripe: Some(Color::rgb(244, 110, 28)),
            label_accent: Color::rgb(244, 138, 62),
            led_display: Color::rgb(255, 44, 34),
            preset_palette: PRESET_RAINBOW,
        }
    }
    /// Color de preset por índice, ciclando la paleta del tema.
    #[must_use]
    pub fn preset_color(&self, i: usize) -> Color {
        self.preset_palette[i % 6]
    }
}
