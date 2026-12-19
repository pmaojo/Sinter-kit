//! Parámetro normalizado con taper: el gesto y el dibujo trabajan en 0..=1,
//! el motor recibe el valor real.

/// Curva entre posición normalizada y valor real.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Taper {
    #[default]
    Linear,
    /// Logarítmico (frecuencias): exige `min > 0`.
    Log,
    /// Exponencial suave (niveles): más resolución abajo.
    Exp,
}

/// Especificación de un parámetro enlazable desde un componente.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamSpec {
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub taper: Taper,
    pub unit: String,
}

impl ParamSpec {
    #[must_use]
    pub fn new(min: f32, max: f32, default: f32) -> Self {
        Self {
            min,
            max,
            default,
            taper: Taper::Linear,
            unit: String::new(),
        }
    }
    #[must_use]
    pub fn log(min: f32, max: f32, default: f32, unit: &str) -> Self {
        Self {
            min,
            max,
            default,
            taper: Taper::Log,
            unit: unit.into(),
        }
    }
    /// Posición normalizada 0..=1 → valor real.
    #[must_use]
    pub fn to_real(&self, norm: f32) -> f32 {
        let n = norm.clamp(0.0, 1.0);
        match self.taper {
            Taper::Linear => self.min + (self.max - self.min) * n,
            Taper::Log if self.min > 0.0 => self.min * (self.max / self.min).powf(n),
            Taper::Log => self.min + (self.max - self.min) * n,
            Taper::Exp => self.min + (self.max - self.min) * n * n,
        }
    }
    /// Valor real → posición normalizada 0..=1.
    #[must_use]
    pub fn to_norm(&self, real: f32) -> f32 {
        let r = real.clamp(self.min.min(self.max), self.min.max(self.max));
        let n = match self.taper {
            Taper::Linear => (r - self.min) / (self.max - self.min),
            Taper::Log if self.min > 0.0 => (r / self.min).ln() / (self.max / self.min).ln(),
            Taper::Log => (r - self.min) / (self.max - self.min),
            Taper::Exp => ((r - self.min) / (self.max - self.min)).max(0.0).sqrt(),
        };
        if n.is_finite() {
            n.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
    /// Posición normalizada del valor por defecto.
    #[must_use]
    pub fn default_norm(&self) -> f32 {
        self.to_norm(self.default)
    }
}

impl Default for ParamSpec {
    fn default() -> Self {
        Self::new(0.0, 1.0, 0.5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn log_roundtrip_and_midpoint() {
        let p = ParamSpec::log(20.0, 20_000.0, 1_000.0, "Hz");
        assert!((p.to_real(0.5) - 632.46).abs() < 1.0);
        assert!((p.to_norm(p.to_real(0.73)) - 0.73).abs() < 1e-5);
    }
    #[test]
    fn clamps_out_of_range() {
        let p = ParamSpec::new(-1.0, 1.0, 0.0);
        assert_eq!(p.to_real(2.0), 1.0);
        assert_eq!(p.to_norm(-5.0), 0.0);
    }
}
