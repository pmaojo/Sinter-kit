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
    pub light: Light,
    /// 1.0 = hardware con volumen; 0.3 = flat moderno.
    pub relief: f32,
    /// Alfa de la sombra de contacto 0..=1.
    pub shadow_alpha: f32,
    pub font_family: String,
}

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
            light: Light {
                angle_deg: -125.0,
                intensity: 1.0,
            },
            relief: 1.0,
            shadow_alpha: 0.45,
            font_family: "Helvetica, Arial, sans-serif".into(),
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
            light: Light {
                angle_deg: -110.0,
                intensity: 0.55,
            },
            relief: 0.3,
            shadow_alpha: 0.16,
            font_family: "Inter, Helvetica, Arial, sans-serif".into(),
        }
    }
    /// Tema por nombre del DSL; `None` si no existe.
    #[must_use]
    pub fn by_name(name: &str) -> Option<Theme> {
        match name {
            "classic" | "classic_hardware" => Some(Self::classic_hardware()),
            "modern" | "modern_flat" => Some(Self::modern_flat()),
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
        assert!(Theme::by_name("neon").is_none());
        let mut t = Theme::classic_hardware();
        t.apply_token("accent", "#ff0000").unwrap();
        assert_eq!(t.accent, Color::rgb(255, 0, 0));
        assert!(t.apply_token("inventado", "#fff").is_err());
    }
}
