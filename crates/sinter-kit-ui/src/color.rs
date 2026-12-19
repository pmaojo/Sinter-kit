//! Color RGBA y operaciones de luz (aclarar/oscurecer según la luz del tema).

/// Color RGBA de 8 bits por canal, espacio sRGB de presentación.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
    /// Mezcla hacia otro color; `t` en 0..=1.
    #[must_use]
    pub fn mix(self, other: Color, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        let c = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
        Color {
            r: c(self.r, other.r),
            g: c(self.g, other.g),
            b: c(self.b, other.b),
            a: c(self.a, other.a),
        }
    }
    /// Aclara hacia blanco; `t` en 0..=1.
    #[must_use]
    pub fn lighten(self, t: f32) -> Color {
        self.mix(Color::rgb(255, 255, 255), t)
    }
    /// Oscurece hacia negro; `t` en 0..=1.
    #[must_use]
    pub fn darken(self, t: f32) -> Color {
        self.mix(Color::rgb(0, 0, 0), t)
    }
    #[must_use]
    pub fn with_alpha(self, a: u8) -> Color {
        Color { a, ..self }
    }
    /// `#rrggbb` para renderers web/SVG.
    #[must_use]
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
    /// Parsea `#rrggbb` o `#rgb`; `None` si no encaja.
    #[must_use]
    pub fn from_hex(s: &str) -> Option<Color> {
        let h = s.strip_prefix('#')?;
        let v = u32::from_str_radix(h, 16).ok()?;
        match h.len() {
            6 => Some(Color::rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)),
            3 => Some(Color::rgb(
                (((v >> 8) & 0xf) * 17) as u8,
                (((v >> 4) & 0xf) * 17) as u8,
                ((v & 0xf) * 17) as u8,
            )),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hex_roundtrip() {
        let c = Color::from_hex("#3a7bd5").unwrap();
        assert_eq!(c.to_hex(), "#3a7bd5");
        assert_eq!(Color::from_hex("#fff"), Some(Color::rgb(255, 255, 255)));
        assert_eq!(Color::from_hex("rojo"), None);
    }
    #[test]
    fn mix_endpoints() {
        let a = Color::rgb(0, 0, 0);
        let b = Color::rgb(255, 255, 255);
        assert_eq!(a.mix(b, 0.0), a);
        assert_eq!(a.mix(b, 1.0), b);
    }
}
