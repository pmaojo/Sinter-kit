//! Drive: saturador ADAA dentro del oversampler polifásico.
//!
//! La no linealidad corre a la tasa alta (2× por defecto, opción de
//! calidad hasta 8×) para que su distorsión no se pliegue sobre la banda
//! audible. Latencia declarada en [`Drive::latency_samples`]; quien mezcle
//! señal seca en paralelo la alinea con `AlignDelay`.

use super::common::Smooth;
use crate::{AdaaTanh, DynOversampler, OversampleFactor};

/// Saturador mono con drive/nivel suavizados y sobremuestreo elegible.
#[derive(Debug, Clone)]
pub struct Drive {
    /// Ganancia previa a la saturación (0.1..12).
    pub drive: f32,
    /// Nivel de salida.
    pub level: f32,
    shaper: AdaaTanh,
    oversampler: DynOversampler,
    smooth_drive: Smooth,
    smooth_level: Smooth,
}

impl Drive {
    #[must_use]
    pub fn new() -> Self {
        let oversampler = DynOversampler::with_factor(OversampleFactor::X2);
        Self {
            drive: 2.0,
            level: 1.0,
            shaper: AdaaTanh::new(),
            oversampler,
            smooth_drive: Smooth::new(2.0, 10.0),
            smooth_level: Smooth::new(1.0, 10.0),
        }
    }

    /// Opción de calidad: `Off` (solo ADAA), 2×, 4× u 8×.
    pub fn set_oversample(&mut self, factor: OversampleFactor) {
        self.oversampler.set_factor(factor);
    }

    /// Factor activo.
    #[must_use]
    pub fn oversample(&self) -> OversampleFactor {
        self.oversampler.factor()
    }

    /// Latencia ida y vuelta en muestras de la tasa base.
    #[must_use]
    pub fn latency_samples(&self) -> usize {
        self.oversampler.latency_samples()
    }

    /// Snap de parámetros sin rampa (carga de preset/reset).
    pub fn snap_params(&mut self) {
        self.smooth_drive.snap(self.drive);
        self.smooth_level.snap(self.level);
    }

    pub fn process(&mut self, input: f32, sample_rate: f32) -> f32 {
        let drive = self.smooth_drive.tick(self.drive, sample_rate);
        let level = self.smooth_level.tick(self.level, sample_rate);
        let shaper = &mut self.shaper;
        self.oversampler
            .process(input, |x| shaper.process(x, drive))
            * level
    }
}

impl Default for Drive {
    fn default() -> Self {
        Self::new()
    }
}
