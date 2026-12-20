//! Tema `studio_dark`: lenguaje visual de estudio oscuro moderno —
//! cuerpo mate casi negro tipo zinc, superficies apenas elevadas,
//! bordes de pelo, tinta blanquecina, etiquetas impresas grises y
//! pequeñas, un solo acento cálido para el valor y brillo contenido
//! (pantallas hundidas, luz cenital suave, radios generosos).
//! Descriptivo y propio: sin assets ni marca de terceros.

use crate::color::Color;
use crate::theme::{Light, Theme};

impl Theme {
    /// Estudio oscuro: panel grafito mate, serigrafía gris clara,
    /// acento ámbar-naranja, nivel verde / aviso amarillo / clip rojo
    /// en la paleta, relieve bajo y esquinas redondeadas.
    #[must_use]
    pub fn studio_dark() -> Theme {
        Theme {
            name: "studio_dark".into(),
            // Cuerpo mate: zinc muy oscuro, degradado apenas perceptible.
            panel_top: Color::rgb(39, 39, 42),
            panel_bottom: Color::rgb(24, 24, 27),
            panel_edge: Color::rgb(63, 63, 70),
            // Tinta blanquecina; etiquetas impresas en gris muted.
            label: Color::rgb(244, 244, 245),
            label_dim: Color::rgb(161, 161, 170),
            tick: Color::rgb(113, 113, 122),
            // Un acento para el valor; rojo solo para clip/record.
            accent: Color::rgb(249, 115, 22),
            danger: Color::rgb(220, 38, 38),
            screw: Color::rgb(82, 82, 91),
            cheek: Color::rgb(39, 39, 42),
            cheek_dark: Color::rgb(24, 24, 27),
            // Luz cenital suave: brillo arriba, sin teatro hardware.
            light: Light {
                angle_deg: -90.0,
                intensity: 0.6,
            },
            relief: 0.45,
            shadow_alpha: 0.35,
            font_family: "Inter, Helvetica, Arial, sans-serif".into(),
            // Caps grafito mate sobre el cuerpo oscuro.
            knob_body: Some(Color::rgb(63, 63, 70)),
            label_size: 11.0,
            corner_radius: 12.0,
            brushed_panel: false,
            section_stripe: Some(Color::rgb(52, 52, 58)),
            label_accent: Color::rgb(251, 146, 60),
            // Lectura ámbar sobre pantalla hundida casi negra.
            led_display: Color::rgb(251, 191, 36),
            // Señal: verde en rango, amarillo aviso, rojo clip,
            // violeta/cian info, ámbar acento.
            preset_palette: [
                Color::rgb(16, 185, 129),
                Color::rgb(234, 179, 8),
                Color::rgb(239, 68, 68),
                Color::rgb(139, 92, 246),
                Color::rgb(34, 211, 238),
                Color::rgb(249, 115, 22),
            ],
        }
    }
}
