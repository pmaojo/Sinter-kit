//! Temas como tokens: una sola luz por tema, materiales y relieve.
//! Los modelos leen tokens; ningún modelo lleva colores propios de panel.

use crate::color::Color;

/// Dirección de luz del tema en grados (0 = derecha, -90 = arriba).
/// Fija en el panel: el brillo no rota con el knob.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Light {
    pub angle_deg: f32,
    pub intensity: f32,
}

impl Light {
    /// Vector unitario hacia la luz en coordenadas de pantalla (y hacia abajo).
    #[must_use]
    pub fn direction(&self) -> (f32, f32) {
        let a = self.angle_deg.to_radians();
        (a.cos(), a.sin())
    }
}

/// Tokens visuales de un tema.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub name: String,
    pub panel_top: Color,
    pub panel_bottom: Color,
    pub panel_edge: Color,
    pub label: Color,
    pub label_dim: Color,
    pub tick: Color,
    pub accent: Color,
    pub danger: Color,
    pub screw: Color,
    /// Madera de los laterales (cheeks) y su tono oscuro de veta.
    pub cheek: Color,
    pub cheek_dark: Color,
    pub light: Light,
    /// 1.0 = hardware con volumen; 0.3 = flat moderno.
    pub relief: f32,
    /// Alfa de la sombra de contacto 0..=1.
    pub shadow_alpha: f32,
    pub font_family: String,
    /// Color de cuerpo impuesto a knobs lisos (azul west coast); `None`
    /// deja el color propio de cada modelo.
    pub knob_body: Option<Color>,
    /// Tamaño de etiqueta serigrafiada bajo cada componente.
    pub label_size: f32,
    /// Radio de esquina del panel (eurorack: casi recto).
    pub corner_radius: f32,
    /// Cepillado horizontal fino del panel de aluminio.
    pub brushed_panel: bool,
    /// Franja tras la cabecera de sección (`None` = línea fina),
    /// etiquetas de acento, dígitos LED y paleta arcoíris de presets.
    pub section_stripe: Option<Color>,
    pub label_accent: Color,
    pub led_display: Color,
    pub preset_palette: [Color; 6],
}

/// Arcoíris de presets: rojo, naranja, amarillo, verde, cian, azul.
#[rustfmt::skip]
pub const PRESET_RAINBOW: [Color; 6] = [Color::rgb(222, 48, 40), Color::rgb(244, 124, 28),
    Color::rgb(246, 196, 36), Color::rgb(64, 186, 84), Color::rgb(36, 184, 206), Color::rgb(48, 96, 220)];

impl Theme {
    /// Hardware clásico: panel oscuro cálido, serigrafía crema, luz alta izquierda.
    #[must_use]
    pub fn classic_hardware() -> Theme {
        Theme {
            name: "classic".into(),
            panel_top: Color::rgb(58, 54, 50),
            panel_bottom: Color::rgb(34, 32, 30),
            panel_edge: Color::rgb(18, 17, 16),
            label: Color::rgb(238, 228, 205),
            label_dim: Color::rgb(168, 156, 134),
            tick: Color::rgb(220, 208, 182),
            accent: Color::rgb(232, 140, 48),
            danger: Color::rgb(198, 48, 40),
            screw: Color::rgb(150, 148, 144),
            cheek: Color::rgb(96, 62, 40),
            cheek_dark: Color::rgb(58, 36, 22),
            light: Light {
                angle_deg: -125.0,
                intensity: 1.0,
            },
            relief: 1.0,
            shadow_alpha: 0.45,
            font_family: "Helvetica, Arial, sans-serif".into(),
            knob_body: None,
            label_size: 12.5,
            corner_radius: 14.0,
            brushed_panel: false,
            section_stripe: None,
            label_accent: Color::rgb(232, 140, 48),
            led_display: Color::rgb(255, 52, 40),
            preset_palette: PRESET_RAINBOW,
        }
    }
    /// Moderno plano: panel claro, tinta oscura, relieve mínimo.
    #[must_use]
    pub fn modern_flat() -> Theme {
        Theme {
            name: "modern".into(),
            panel_top: Color::rgb(238, 240, 243),
            panel_bottom: Color::rgb(214, 219, 226),
            panel_edge: Color::rgb(170, 178, 190),
            label: Color::rgb(32, 38, 48),
            label_dim: Color::rgb(104, 114, 130),
            tick: Color::rgb(90, 100, 116),
            accent: Color::rgb(38, 110, 220),
            danger: Color::rgb(210, 52, 44),
            screw: Color::rgb(150, 158, 170),
            cheek: Color::rgb(150, 116, 86),
            cheek_dark: Color::rgb(104, 78, 54),
            light: Light {
                angle_deg: -110.0,
                intensity: 0.55,
            },
            relief: 0.3,
            shadow_alpha: 0.16,
            font_family: "Inter, Helvetica, Arial, sans-serif".into(),
            knob_body: None,
            label_size: 12.5,
            corner_radius: 14.0,
            brushed_panel: false,
            section_stripe: None,
            label_accent: Color::rgb(232, 140, 48),
            led_display: Color::rgb(255, 52, 40),
            preset_palette: PRESET_RAINBOW,
        }
    }
    /// Sintetizador clásico: panel negro mate, serigrafía blanca, acentos
    /// de color en interruptores y madera oscura en los laterales.
    #[must_use]
    pub fn classic_synth() -> Theme {
        Theme {
            name: "classic_synth".into(),
            panel_top: Color::rgb(30, 29, 28),
            panel_bottom: Color::rgb(17, 16, 16),
            panel_edge: Color::rgb(8, 8, 8),
            label: Color::rgb(244, 243, 240),
            label_dim: Color::rgb(178, 176, 170),
            tick: Color::rgb(238, 237, 232),
            accent: Color::rgb(238, 106, 32),
            danger: Color::rgb(214, 48, 38),
            screw: Color::rgb(172, 170, 166),
            cheek: Color::rgb(78, 45, 29),
            cheek_dark: Color::rgb(44, 25, 16),
            light: Light {
                angle_deg: -120.0,
                intensity: 0.95,
            },
            relief: 1.0,
            shadow_alpha: 0.55,
            font_family: "Helvetica, Arial, sans-serif".into(),
            knob_body: None,
            label_size: 12.5,
            corner_radius: 14.0,
            brushed_panel: false,
            section_stripe: None,
            label_accent: Color::rgb(232, 140, 48),
            led_display: Color::rgb(255, 52, 40),
            preset_palette: PRESET_RAINBOW,
        }
    }
    /// West coast modular: aluminio claro cepillado, serigrafía pequeña
    /// oscura, knobs azules con línea blanca y banana jacks de colores.
    #[must_use]
    pub fn west_coast() -> Theme {
        Theme {
            name: "west_coast".into(),
            panel_top: Color::rgb(208, 211, 215),
            panel_bottom: Color::rgb(176, 180, 186),
            panel_edge: Color::rgb(116, 120, 126),
            label: Color::rgb(38, 40, 44),
            label_dim: Color::rgb(92, 96, 102),
            tick: Color::rgb(66, 70, 76),
            accent: Color::rgb(28, 78, 168),
            danger: Color::rgb(198, 44, 36),
            screw: Color::rgb(158, 162, 168),
            cheek: Color::rgb(150, 116, 86),
            cheek_dark: Color::rgb(104, 78, 54),
            light: Light {
                angle_deg: -115.0,
                intensity: 0.8,
            },
            relief: 0.85,
            shadow_alpha: 0.28,
            font_family: "Helvetica, Arial, sans-serif".into(),
            knob_body: Some(Color::rgb(26, 74, 164)),
            label_size: 11.0,
            corner_radius: 4.0,
            brushed_panel: true,
            section_stripe: None,
            label_accent: Color::rgb(28, 78, 168),
            led_display: Color::rgb(255, 52, 40),
            preset_palette: PRESET_RAINBOW,
        }
    }
    /// Tema por nombre del DSL; `None` si no existe.
    #[must_use]
    pub fn by_name(name: &str) -> Option<Theme> {
        match name {
            "classic" | "classic_hardware" => Some(Self::classic_hardware()),
            "modern" | "modern_flat" => Some(Self::modern_flat()),
            "classic_synth" => Some(Self::classic_synth()),
            "west_coast" => Some(Self::west_coast()),
            "orbital_poly" => Some(Self::orbital_poly()),
            "micro_graphite" => Some(Self::micro_graphite()),
            "studio_dark" => Some(Self::studio_dark()),
            _ => None,
        }
    }
    /// Aplica un token `clave: valor` del theme.yaml. Error legible si no existe.
    pub fn apply_token(&mut self, key: &str, value: &str) -> Result<(), String> {
        let color = |v: &str| {
            Color::from_hex(v)
                .ok_or_else(|| format!("color no válido para '{key}': '{v}' (usa #rrggbb)"))
        };
        match key {
            "panel_top" => self.panel_top = color(value)?,
            "panel_bottom" => self.panel_bottom = color(value)?,
            "panel_edge" => self.panel_edge = color(value)?,
            "label" => self.label = color(value)?,
            "label_dim" => self.label_dim = color(value)?,
            "tick" => self.tick = color(value)?,
            "accent" => self.accent = color(value)?,
            "danger" => self.danger = color(value)?,
            "screw" => self.screw = color(value)?,
            "cheek" => self.cheek = color(value)?,
            "cheek_dark" => self.cheek_dark = color(value)?,
            "light_angle" => {
                self.light.angle_deg = value
                    .parse()
                    .map_err(|_| format!("light_angle no es un número: '{value}'"))?;
            }
            "relief" => {
                self.relief = value
                    .parse::<f32>()
                    .map_err(|_| format!("relief no es un número: '{value}'"))?
                    .clamp(0.0, 1.5);
            }
            "font_family" => self.font_family = value.into(),
            "knob_body" => self.knob_body = Some(color(value)?),
            "section_stripe" => self.section_stripe = Some(color(value)?),
            "label_accent" => self.label_accent = color(value)?,
            "led_display" => self.led_display = color(value)?,
            "label_size" => {
                self.label_size = value
                    .parse::<f32>()
                    .map_err(|_| format!("label_size no es un número: '{value}'"))?
                    .clamp(8.0, 20.0);
            }
            "corner_radius" => {
                self.corner_radius = value
                    .parse::<f32>()
                    .map_err(|_| format!("corner_radius no es un número: '{value}'"))?
                    .clamp(0.0, 28.0);
            }
            _ => return Err(format!("token de tema desconocido: '{key}'")),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builtin_themes_and_tokens() {
        assert!(Theme::by_name("classic").is_some());
        assert_eq!(
            Theme::by_name("classic_synth").unwrap().name,
            "classic_synth"
        );
        assert!(Theme::by_name("neon").is_none());
        let sd = Theme::by_name("studio_dark").unwrap();
        assert_eq!(sd.name, "studio_dark");
        assert!(sd.relief < 0.6 && sd.corner_radius >= 10.0);
        let wc = Theme::by_name("west_coast").unwrap();
        assert!(wc.knob_body.is_some() && wc.brushed_panel);
        assert!(wc.label_size < Theme::classic_hardware().label_size);
        let op = Theme::by_name("orbital_poly").unwrap();
        assert!(op.section_stripe.is_some() && op.preset_color(6) == op.preset_color(0));
        assert_ne!(op.preset_color(0), op.preset_color(5));
        let mut t = Theme::classic_hardware();
        t.apply_token("accent", "#ff0000").unwrap();
        assert_eq!(t.accent, Color::rgb(255, 0, 0));
        assert!(t.apply_token("inventado", "#fff").is_err());
    }
}
