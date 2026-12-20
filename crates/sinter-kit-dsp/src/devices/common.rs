//! Piezas compartidas por los dispositivos de efecto: biquad RBJ,
//! envolvente de pico, línea de retardo fija y conversiones dB.
//! Nada asigna en `process`: los buffers nacen en `new`.

/// dB → ganancia lineal.
#[must_use]
pub fn db_to_gain(db: f32) -> f32 {
    libm::powf(10.0, db / 20.0)
}

/// Ganancia lineal → dB (suelo -180 dB).
#[must_use]
pub fn gain_to_db(g: f32) -> f32 {
    20.0 * libm::log10f(g.max(1e-9))
}

/// Coeficiente de un polo para un tiempo en ms.
#[must_use]
pub fn ms_coeff(ms: f32, sample_rate: f32) -> f32 {
    libm::expf(-1.0 / ((ms.max(0.01) * 0.001) * sample_rate.max(1.0)))
}

/// Envolvente de pico con ataque/liberación en ms.
#[derive(Debug, Clone, Copy, Default)]
pub struct PeakEnv {
    pub level: f32,
}
impl PeakEnv {
    pub fn process(&mut self, peak: f32, attack_ms: f32, release_ms: f32, sr: f32) -> f32 {
        let c = if peak > self.level {
            ms_coeff(attack_ms, sr)
        } else {
            ms_coeff(release_ms, sr)
        };
        self.level = peak + c * (self.level - peak);
        self.level
    }
}

/// Tipo de biquad RBJ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BiquadKind {
    LowPass,
    HighPass,
    BandPass,
    Peak,
    LowShelf,
    HighShelf,
    Notch,
    AllPass,
}

/// Biquad forma directa I con coeficientes RBJ recalculables.
#[derive(Debug, Clone, Copy)]
pub struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    x: [f32; 2],
    y: [f32; 2],
}
impl Default for Biquad {
    fn default() -> Self {
        Self {
            b: [1.0, 0.0, 0.0],
            a: [0.0, 0.0],
            x: [0.0; 2],
            y: [0.0; 2],
        }
    }
}
impl Biquad {
    pub fn set(&mut self, kind: BiquadKind, freq: f32, q: f32, gain_db: f32, sr: f32) {
        let f = freq.clamp(10.0, sr * 0.49);
        let w = 2.0 * core::f32::consts::PI * f / sr;
        let (sin, cos) = (libm::sinf(w), libm::cosf(w));
        let alpha = sin / (2.0 * q.max(0.05));
        let big_a = db_to_gain(gain_db / 2.0);
        let (b0, b1, b2, a0, a1, a2) = match kind {
            BiquadKind::LowPass => (
                (1.0 - cos) / 2.0,
                1.0 - cos,
                (1.0 - cos) / 2.0,
                1.0 + alpha,
                -2.0 * cos,
                1.0 - alpha,
            ),
            BiquadKind::HighPass => (
                (1.0 + cos) / 2.0,
                -(1.0 + cos),
                (1.0 + cos) / 2.0,
                1.0 + alpha,
                -2.0 * cos,
                1.0 - alpha,
            ),
            BiquadKind::BandPass => (alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * cos, 1.0 - alpha),
            BiquadKind::Notch => (1.0, -2.0 * cos, 1.0, 1.0 + alpha, -2.0 * cos, 1.0 - alpha),
            BiquadKind::AllPass => (
                1.0 - alpha,
                -2.0 * cos,
                1.0 + alpha,
                1.0 + alpha,
                -2.0 * cos,
                1.0 - alpha,
            ),
            BiquadKind::Peak => (
                1.0 + alpha * big_a,
                -2.0 * cos,
                1.0 - alpha * big_a,
                1.0 + alpha / big_a,
                -2.0 * cos,
                1.0 - alpha / big_a,
            ),
            BiquadKind::LowShelf | BiquadKind::HighShelf => {
                let s = 2.0 * libm::sqrtf(big_a) * alpha;
                let (am, ap) = (big_a - 1.0, big_a + 1.0);
                if kind == BiquadKind::LowShelf {
                    (
                        big_a * (ap - am * cos + s),
                        2.0 * big_a * (am - ap * cos),
                        big_a * (ap - am * cos - s),
                        ap + am * cos + s,
                        -2.0 * (am + ap * cos),
                        ap + am * cos - s,
                    )
                } else {
                    (
                        big_a * (ap + am * cos + s),
                        -2.0 * big_a * (am + ap * cos),
                        big_a * (ap + am * cos - s),
                        ap - am * cos + s,
                        2.0 * (am - ap * cos),
                        ap - am * cos - s,
                    )
                }
            }
        };
        self.b = [b0 / a0, b1 / a0, b2 / a0];
        self.a = [a1 / a0, a2 / a0];
    }
    /// Magnitud en dB a `freq` desde los coeficientes actuales.
    #[must_use]
    pub fn response_db(&self, freq: f32, sr: f32) -> f32 {
        let w = 2.0 * core::f32::consts::PI * freq / sr;
        let (c1, s1) = (libm::cosf(w), -libm::sinf(w));
        let (c2, s2) = (libm::cosf(2.0 * w), -libm::sinf(2.0 * w));
        let num = libm::hypotf(
            self.b[0] + self.b[1] * c1 + self.b[2] * c2,
            self.b[1] * s1 + self.b[2] * s2,
        );
        let den = libm::hypotf(
            1.0 + self.a[0] * c1 + self.a[1] * c2,
            self.a[0] * s1 + self.a[1] * s2,
        );
        gain_to_db(num / den.max(1e-12))
    }
    pub fn process(&mut self, input: f32) -> f32 {
        let y = self.b[0] * input + self.b[1] * self.x[0] + self.b[2] * self.x[1]
            - self.a[0] * self.y[0]
            - self.a[1] * self.y[1];
        self.x = [input, self.x[0]];
        self.y = [y, self.y[0]];
        y
    }
    pub fn reset(&mut self) {
        self.x = [0.0; 2];
        self.y = [0.0; 2];
    }
}

/// Línea de retardo circular fija con lectura fraccionaria.
#[derive(Debug, Clone)]
pub struct DelayLine {
    buf: Vec<f32>,
    pos: usize,
}
impl DelayLine {
    #[must_use]
    pub fn new(max_s: f32, sample_rate: f32) -> Self {
        Self {
            buf: vec![0.0; ((max_s.max(0.001) * sample_rate) as usize).max(2)],
            pos: 0,
        }
    }
    pub fn write(&mut self, v: f32) {
        self.buf[self.pos] = v;
        self.pos = (self.pos + 1) % self.buf.len();
    }
    /// Lee `delay_samples` atrás (interpolación lineal).
    #[must_use]
    pub fn read(&self, delay_samples: f32) -> f32 {
        let len = self.buf.len();
        let d = delay_samples.clamp(0.0, (len - 2) as f32);
        let i = d as usize;
        let frac = d - i as f32;
        let a = self.buf[(self.pos + len - 1 - i) % len];
        let b = self.buf[(self.pos + len - 2 - i) % len];
        a + (b - a) * frac
    }
}

/// Un polo paso-bajo con frecuencia de corte.
#[derive(Debug, Clone, Copy, Default)]
pub struct OnePole {
    pub y: f32,
}
impl OnePole {
    pub fn lowpass(&mut self, input: f32, cutoff_hz: f32, sr: f32) -> f32 {
        let c = libm::expf(-2.0 * core::f32::consts::PI * cutoff_hz.clamp(10.0, sr * 0.49) / sr);
        self.y = input * (1.0 - c) + self.y * c;
        self.y
    }
}

/// Suaviza una ganancia hacia su objetivo (anti-clic, ~5 ms).
pub fn smooth_gain(current: &mut f32, target: f32, sr: f32) -> f32 {
    let c = ms_coeff(5.0, sr);
    *current = target + c * (*current - target);
    *current
}

/// Mezcla seco/húmedo estéreo.
#[must_use]
pub fn mix2(dry: (f32, f32), wet: (f32, f32), mix: f32) -> (f32, f32) {
    let m = mix.clamp(0.0, 1.0);
    (dry.0 * (1.0 - m) + wet.0 * m, dry.1 * (1.0 - m) + wet.1 * m)
}
