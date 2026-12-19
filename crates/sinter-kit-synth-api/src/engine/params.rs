use core::fmt;

/// Preset de fábrica: un nombre, una categoría y los parámetros que difieren del valor por
/// defecto, identificados por el `name` de su [`ParamDescriptor`].
///
/// Si dos parámetros comparten nombre (p. ej. varias piezas con "Tune") se aplica al primero.
#[cfg(feature = "std")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FactoryPreset {
    /// Nombre mostrado en el selector.
    pub name: &'static str,
    /// Categoría para agrupar/filtrar ("Bass", "Lead", "Pad", "Keys"...).
    pub category: &'static str,
    /// Pares (nombre de parámetro, valor físico). Los no listados quedan en su defecto.
    pub values: &'static [(&'static str, f32)],
}

/// Descriptor de un parámetro expuesto por un `SynthEngine` a la interfaz gráfica.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamDescriptor {
    /// Nombre legible del parámetro (ej: "Cutoff", "Resonance", "Attack").
    pub name: &'static str,
    /// Valor mínimo del rango físico.
    pub min: f32,
    /// Valor máximo del rango físico.
    pub max: f32,
    /// Valor por defecto.
    pub default: f32,
    /// Unidad de medida opcional (ej: "Hz", "dB", "ms", "%").
    pub unit: &'static str,
    /// Si `true`, el parámetro sigue una escala logarítmica (ideal para frecuencias y tiempos).
    pub is_logarithmic: bool,
}

impl ParamDescriptor {
    /// Crea un nuevo descriptor de parámetro lineal normalizado (0.0..1.0).
    #[must_use]
    pub const fn normalized(name: &'static str, default: f32) -> Self {
        Self {
            name,
            min: 0.0,
            max: 1.0,
            default,
            unit: "",
            is_logarithmic: false,
        }
    }

    /// Crea un descriptor lineal con rango y unidad personalizados.
    #[must_use]
    pub const fn with_range(
        name: &'static str,
        min: f32,
        max: f32,
        default: f32,
        unit: &'static str,
    ) -> Self {
        Self {
            name,
            min,
            max,
            default,
            unit,
            is_logarithmic: false,
        }
    }

    /// Crea un descriptor logarítmico (ideal para Cutoff 20 Hz..20000 Hz o tiempos de envolvente).
    #[must_use]
    pub const fn with_log_range(
        name: &'static str,
        min: f32,
        max: f32,
        default: f32,
        unit: &'static str,
    ) -> Self {
        Self {
            name,
            min,
            max,
            default,
            unit,
            is_logarithmic: true,
        }
    }

    /// Convierte un valor físico al rango normalizado [0.0, 1.0].
    #[must_use]
    pub fn to_normalized(&self, value: f32) -> f32 {
        if self.min >= self.max {
            return 0.0;
        }
        let clamped = value.clamp(self.min, self.max);
        if self.is_logarithmic && self.min > 0.0 {
            let log_min = crate::math::lnf(self.min);
            let log_max = crate::math::lnf(self.max);
            ((crate::math::lnf(clamped) - log_min) / (log_max - log_min)).clamp(0.0, 1.0)
        } else {
            ((clamped - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
        }
    }

    /// Convierte un valor normalizado [0.0, 1.0] a su valor físico correspondiente.
    #[must_use]
    pub fn from_normalized(&self, norm: f32) -> f32 {
        let t = norm.clamp(0.0, 1.0);
        if self.is_logarithmic && self.min > 0.0 {
            let log_min = crate::math::lnf(self.min);
            let log_max = crate::math::lnf(self.max);
            crate::math::expf(log_min + t * (log_max - log_min)).clamp(self.min, self.max)
        } else {
            (self.min + t * (self.max - self.min)).clamp(self.min, self.max)
        }
    }

    /// Escribe el valor formateado con su unidad sin realizar asignaciones dinámicas.
    pub fn write_value(&self, w: &mut impl fmt::Write, value: f32) -> fmt::Result {
        if self.unit.is_empty() {
            write!(w, "{:.2}", value)
        } else {
            write!(w, "{:.2} {}", value, self.unit)
        }
    }
}
