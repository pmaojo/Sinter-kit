/// Máximo de voces de unísono por nota.
pub const MAX_UNISON_VOICES: usize = 8;

/// Reparto del unísono: cuántas voces, cuánto se separan (cents entre la más grave y la más
/// aguda) y cuánto se abren en el panorama (0 = centro, 1 = de extremo a extremo).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnisonSpread {
    /// Voces por nota, 1..=[`MAX_UNISON_VOICES`].
    pub voices: u8,
    /// Separación total en cents entre la voz más grave y la más aguda.
    pub detune_cents: f32,
    /// Apertura estéreo, 0..=1.
    pub spread: f32,
}

impl Default for UnisonSpread {
    fn default() -> Self {
        Self::new()
    }
}

impl UnisonSpread {
    /// Una sola voz, sin detune ni apertura: suena como una nota normal.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            voices: 1,
            detune_cents: 0.0,
            spread: 0.0,
        }
    }

    /// Voces efectivas, acotadas a 1..=[`MAX_UNISON_VOICES`].
    #[must_use]
    pub fn count(&self) -> usize {
        usize::from(self.voices).clamp(1, MAX_UNISON_VOICES)
    }

    /// Posición normalizada de la voz `i` en -1..=1 (0 si solo hay una).
    fn position(&self, i: usize) -> f32 {
        let n = self.count();
        if n <= 1 {
            0.0
        } else {
            2.0 * i.min(n - 1) as f32 / (n - 1) as f32 - 1.0
        }
    }

    /// Desplazamiento de tono de la voz `i` en cents (simétrico alrededor de 0).
    #[must_use]
    pub fn detune_cents_for(&self, i: usize) -> f32 {
        self.position(i) * 0.5 * self.detune_cents.max(0.0)
    }

    /// Factor de frecuencia de la voz `i`.
    #[must_use]
    pub fn freq_ratio(&self, i: usize) -> f32 {
        crate::math::exp2f(self.detune_cents_for(i) / 1200.0)
    }

    /// Panorama de la voz `i` en -1 (izquierda)..=1 (derecha).
    #[must_use]
    pub fn pan(&self, i: usize) -> f32 {
        self.position(i) * self.spread.clamp(0.0, 1.0)
    }

    /// Ganancias (izquierda, derecha) de la voz `i` con ley de potencia constante, ya
    /// normalizadas por el número de voces para que sumar el unísono no suba el nivel.
    #[must_use]
    pub fn gains(&self, i: usize) -> (f32, f32) {
        let angle = (self.pan(i) + 1.0) * core::f32::consts::FRAC_PI_4;
        let norm = 1.0 / crate::math::sqrtf(self.count() as f32);
        (
            crate::math::cosf(angle) * norm,
            crate::math::sinf(angle) * norm,
        )
    }
}
