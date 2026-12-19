//! Detección monofónica de tono (algoritmo YIN) compartida: afinador de
//! aplicaciones de pitch-to-MIDI (R36). Antes vivía
//! en el tuner de amp-android; se extrajo aquí porque depender de ese crate
//! arrastraría JNI/NAM a quien solo necesita el detector.
//!
//! La diferencia acumulada de YIN cuesta `W/2` productos por cada retardo;
//! hecha de golpe sobre una ventana de 2048 muestras serían ~1 M de
//! operaciones en un solo callback. Aquí se reparte: cada llamada a
//! [`Yin::feed`] avanza unos pocos retardos y el resultado se publica
//! cuando termina la ventana. No asigna tras [`Yin::new`]: todo se
//! reserva al crear. El coste por muestra es
//! `MAX_LAG² / hop` productos; quien lo use en tiempo real debe elegir
//! `hop` y `lags_per_call` según su presupuesto (afinador: hop 1024 y
//! 48 retardos/llamada; Pitch to MIDI: hop 512 terminando el análisis
//! dentro del hop).

const WINDOW: usize = 2048;
const MAX_LAG: usize = WINDOW / 2;
/// Umbral de YIN: por debajo de él, el primer mínimo local se acepta como periodo.
const THRESHOLD: f32 = 0.15;

/// Resultado de una detección.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pitch {
    /// Frecuencia fundamental en Hz.
    pub hz: f32,
    /// Fiabilidad en [0, 1] (1 = señal periódica limpia).
    pub confidence: f32,
    /// Nivel RMS de la ventana analizada (para gate y velocity).
    pub rms: f32,
}

/// Detector YIN repartido en pequeños pasos.
pub struct Yin {
    sample_rate: f32,
    /// Últimas `WINDOW` muestras, en anillo.
    ring: Vec<f32>,
    pos: usize,
    filled: usize,
    /// Ventana congelada que se está analizando.
    frozen: Vec<f32>,
    diff: Vec<f32>,
    next_lag: usize,
    analysing: bool,
    since_start: usize,
    min_lag: usize,
    hop: usize,
    lags_per_call: usize,
}

impl std::fmt::Debug for Yin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Yin")
            .field("sample_rate", &self.sample_rate)
            .field("hop", &self.hop)
            .field("lags_per_call", &self.lags_per_call)
            .field("analysing", &self.analysing)
            .finish_non_exhaustive()
    }
}

impl Yin {
    /// Crea el detector con el ritmo del afinador (hop 1024, 48
    /// retardos por llamada); detecta de ~50 Hz a 1 kHz.
    #[must_use]
    pub fn new(sample_rate: f32) -> Self {
        Self::with_hop(sample_rate, WINDOW / 2, 48)
    }

    /// Crea el detector con hop y reparto explícitos. `hop` se acota a
    /// [64, WINDOW] y `lags_per_call` a al menos 1.
    #[must_use]
    pub fn with_hop(sample_rate: f32, hop: usize, lags_per_call: usize) -> Self {
        Self {
            sample_rate,
            ring: vec![0.0; WINDOW],
            pos: 0,
            filled: 0,
            frozen: vec![0.0; WINDOW],
            diff: vec![0.0; MAX_LAG + 1],
            next_lag: 1,
            analysing: false,
            since_start: 0,
            min_lag: ((sample_rate / 1000.0) as usize).max(2),
            hop: hop.clamp(64, WINDOW),
            lags_per_call: lags_per_call.max(1),
        }
    }

    /// Muestras de ventana: la detección describe el centro de la ventana,
    /// así que la latencia estructural es ~`window/2 + hop`.
    #[must_use]
    pub const fn window_samples(&self) -> usize {
        WINDOW
    }

    /// Muestras entre análisis sucesivos.
    #[must_use]
    pub const fn hop_samples(&self) -> usize {
        self.hop
    }

    /// Vacía el estado (al activar el afinador o cambiar la frecuencia de muestreo).
    pub fn reset(&mut self) {
        self.ring.fill(0.0);
        self.pos = 0;
        self.filled = 0;
        self.analysing = false;
        self.since_start = 0;
    }

    /// Entrega audio mono. Devuelve un tono cuando termina un análisis.
    /// Las muestras no finitas se tratan como silencio: un NaN de la
    /// entrada no debe envenenar la ventana ni inventar un tono.
    pub fn feed(&mut self, samples: &[f32]) -> Option<Pitch> {
        for &s in samples {
            self.ring[self.pos] = if s.is_finite() { s } else { 0.0 };
            self.pos = (self.pos + 1) % WINDOW;
        }
        self.filled = (self.filled + samples.len()).min(WINDOW);
        self.since_start += samples.len();
        // Una ventana nueva cada `hop` muestras, cuando el análisis anterior acabó.
        if !self.analysing && self.filled == WINDOW && self.since_start >= self.hop {
            for i in 0..WINDOW {
                self.frozen[i] = self.ring[(self.pos + i) % WINDOW];
            }
            self.next_lag = 1;
            self.analysing = true;
            self.since_start = 0;
        }
        if !self.analysing {
            return None;
        }
        let end = (self.next_lag + self.lags_per_call).min(MAX_LAG + 1);
        for tau in self.next_lag..end {
            let mut sum = 0.0f32;
            for j in 0..MAX_LAG {
                let d = self.frozen[j] - self.frozen[j + tau];
                sum += d * d;
            }
            self.diff[tau] = sum;
        }
        self.next_lag = end;
        if end <= MAX_LAG {
            return None;
        }
        self.analysing = false;
        self.finish()
    }

    /// Diferencia normalizada (CMNDF), umbral e interpolación parabólica.
    fn finish(&mut self) -> Option<Pitch> {
        let mut running = 0.0f32;
        // `diff` pasa a ser la diferencia normalizada d'(τ) = d(τ)·τ / Σ d(1..τ).
        for (tau, d) in self.diff.iter_mut().enumerate().take(MAX_LAG + 1).skip(1) {
            running += *d;
            *d = if running > 0.0 {
                *d * tau as f32 / running
            } else {
                1.0
            };
        }
        let mut tau = self.min_lag;
        let mut found = None;
        while tau < MAX_LAG {
            if self.diff[tau] < THRESHOLD {
                while tau + 1 < MAX_LAG && self.diff[tau + 1] < self.diff[tau] {
                    tau += 1;
                }
                found = Some(tau);
                break;
            }
            tau += 1;
        }
        let tau = found?;
        let (a, b, c) = (self.diff[tau - 1], self.diff[tau], self.diff[tau + 1]);
        let denom = a - 2.0 * b + c;
        let shift = if denom.abs() > 1e-9 {
            0.5 * (a - c) / denom
        } else {
            0.0
        };
        let period = tau as f32 + shift.clamp(-1.0, 1.0);
        let rms = (self.frozen.iter().map(|s| s * s).sum::<f32>() / WINDOW as f32).sqrt();
        Some(Pitch {
            hz: self.sample_rate / period,
            confidence: (1.0 - b).clamp(0.0, 1.0),
            rms,
        })
    }
}

/// Nota MIDI (con decimales) de una frecuencia.
#[must_use]
pub fn hz_to_midi(hz: f32) -> f32 {
    69.0 + 12.0 * (hz / 440.0).log2()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detect(freq: f32, sr: f32) -> Option<Pitch> {
        let mut t = Yin::new(sr);
        let mut last = None;
        let mut phase = 0.0f32;
        // Un poco de armónicos, como una cuerda real.
        for _ in 0..80 {
            let block: Vec<f32> = (0..256)
                .map(|_| {
                    phase += freq / sr;
                    let p = phase * std::f32::consts::TAU;
                    0.5 * p.sin() + 0.25 * (2.0 * p).sin() + 0.12 * (3.0 * p).sin()
                })
                .collect();
            if let Some(p) = t.feed(&block) {
                last = Some(p);
            }
        }
        last
    }

    #[test]
    fn detects_guitar_strings_within_a_few_cents() {
        for hz in [82.41, 110.0, 146.83, 196.0, 246.94, 329.63, 440.0, 659.26] {
            let p = detect(hz, 48_000.0).unwrap_or_else(|| panic!("sin tono para {hz}"));
            let cents = 1200.0 * (p.hz / hz).log2();
            assert!(
                cents.abs() < 5.0,
                "{hz} Hz → {} Hz ({cents:+.1} cents)",
                p.hz
            );
            assert!(p.confidence > 0.8);
            assert!(p.rms > 0.1, "rms de la ventana: {}", p.rms);
        }
    }

    #[test]
    fn silence_and_noise_give_no_pitch() {
        let mut t = Yin::new(48_000.0);
        for _ in 0..80 {
            assert!(t.feed(&[0.0; 256]).is_none());
        }
        let mut seed = 1u32;
        let mut hit = false;
        for _ in 0..80 {
            let block: Vec<f32> = (0..256)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (seed >> 8) as f32 / (1 << 23) as f32 - 1.0
                })
                .collect();
            hit |= t.feed(&block).is_some_and(|p| p.confidence > 0.9);
        }
        assert!(!hit, "el ruido blanco no debe parecer una nota");
    }

    #[test]
    fn midi_conversion() {
        assert!((hz_to_midi(440.0) - 69.0).abs() < 1e-4);
        assert!((hz_to_midi(82.41) - 40.0).abs() < 0.01);
    }

    #[test]
    fn fast_hop_publishes_within_the_hop() {
        // Ritmo Pitch to MIDI: hop 512, análisis terminado dentro del hop
        // alimentando bloques de 256 (512 retardos por llamada).
        let mut t = Yin::with_hop(48_000.0, 512, 512);
        let mut phase = 0.0f32;
        let mut published_at = None;
        for block_idx in 0..40 {
            let block: Vec<f32> = (0..256)
                .map(|_| {
                    phase += 440.0 / 48_000.0;
                    0.5 * (phase * std::f32::consts::TAU).sin()
                })
                .collect();
            if t.feed(&block).is_some() && published_at.is_none() {
                published_at = Some((block_idx + 1) * 256);
            }
        }
        let at = published_at.expect("debe publicar");
        // Ventana llena a las 2048 muestras; publicación a más tardar un
        // hop después de poder empezar el primer análisis.
        assert!(at <= 2048 + 512 + 256, "publicado en {at}");
        assert_eq!(t.window_samples(), 2048);
        assert_eq!(t.hop_samples(), 512);
    }
}
