//! Zero-delay-feedback filters.

use super::waveshape::fast_tanh;
use core::f32::consts::PI;

/// Zero-Delay Feedback (ZDF / TPT) 2-pole State Variable Filter (Cytomic / Zavalishin topology).
/// Unconditionally stable under fast cutoff/resonance modulation and caches `tan()` coefficients.
#[derive(Debug, Clone, Copy)]
pub struct ZdfSvf {
    ic1eq: f32,
    ic2eq: f32,
    g: f32,
    k: f32,
    a1: f32,
    a2: f32,
    a3: f32,
    last_cutoff: f32,
    last_q: f32,
    last_sr: f32,
}

impl Default for ZdfSvf {
    fn default() -> Self {
        Self::new()
    }
}

impl ZdfSvf {
    #[inline]
    pub const fn new() -> Self {
        Self {
            ic1eq: 0.0,
            ic2eq: 0.0,
            g: 0.1,
            k: 1.0,
            a1: 0.8,
            a2: 0.08,
            a3: 0.008,
            last_cutoff: -1.0,
            last_q: -1.0,
            last_sr: -1.0,
        }
    }

    #[inline]
    pub fn reset(&mut self) {
        self.ic1eq = 0.0;
        self.ic2eq = 0.0;
    }

    #[inline(always)]
    pub fn set_params(&mut self, cutoff_hz: f32, q: f32, sample_rate: f32) {
        if (cutoff_hz - self.last_cutoff).abs() < 0.05
            && (q - self.last_q).abs() < 1e-3
            && (sample_rate - self.last_sr).abs() < 1.0
        {
            return;
        }
        self.last_cutoff = cutoff_hz;
        self.last_q = q;
        self.last_sr = sample_rate;
        let sr = sample_rate.max(8000.0);
        let fc = cutoff_hz.clamp(10.0, sr * 0.48);
        #[cfg(feature = "std")]
        let g = libm::tanf(PI * fc / sr);
        #[cfg(not(feature = "std"))]
        let g = {
            let w = (PI * fc / sr).min(1.45);
            let w2 = w * w;
            w * (15.0 - w2) / (15.0 - 6.0 * w2)
        };
        let k = 1.0 / q.clamp(0.5, 40.0);
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
        self.g = g;
        self.k = k;
        self.a1 = a1;
        self.a2 = a2;
        self.a3 = a3;
    }

    /// Processes `v0` and returns `(lp, bp, hp, notch)`.
    #[inline(always)]
    pub fn process(&mut self, v0: f32) -> (f32, f32, f32, f32) {
        let v3 = v0 - self.ic2eq;
        let v1 = self.a1 * self.ic1eq + self.a2 * v3;
        let v2 = self.ic2eq + self.a2 * self.ic1eq + self.a3 * v3;
        self.ic1eq = 2.0 * v1 - self.ic1eq;
        self.ic2eq = 2.0 * v2 - self.ic2eq;
        let lp = v2;
        let bp = v1;
        let hp = v0 - self.k * v1 - v2;
        let notch = lp + hp;
        (lp, bp, hp, notch)
    }
}

/// 4-pole 24 dB/oct Zero-Delay Feedback (TPT) Ladder Filter (Moog / IR3109 / SSM2044).
/// Includes passband gain compensation so bass doesn't vanish at high resonance.
#[derive(Debug, Clone, Copy)]
pub struct ZdfLadder {
    s: [f32; 4],
    g: f32,
    last_cutoff: f32,
    last_sr: f32,
    pub passband_comp: f32,
}

impl Default for ZdfLadder {
    fn default() -> Self {
        Self::new()
    }
}

impl ZdfLadder {
    #[inline]
    pub const fn new() -> Self {
        Self {
            s: [0.0; 4],
            g: 0.1,
            last_cutoff: -1.0,
            last_sr: -1.0,
            passband_comp: 0.35,
        }
    }

    #[inline]
    pub fn reset(&mut self) {
        self.s = [0.0; 4];
    }

    #[inline(always)]
    pub fn set_cutoff(&mut self, cutoff_hz: f32, sample_rate: f32) {
        if (cutoff_hz - self.last_cutoff).abs() < 0.05 && (sample_rate - self.last_sr).abs() < 1.0 {
            return;
        }
        self.last_cutoff = cutoff_hz;
        self.last_sr = sample_rate;
        let sr = sample_rate.max(8000.0);
        let fc = cutoff_hz.clamp(12.0, sr * 0.47);
        #[cfg(feature = "std")]
        let wc = libm::tanf(PI * fc / sr);
        #[cfg(not(feature = "std"))]
        let wc = {
            let w = (PI * fc / sr).min(1.45);
            let w2 = w * w;
            w * (15.0 - w2) / (15.0 - 6.0 * w2)
        };
        self.g = wc / (1.0 + wc);
    }

    /// Processes one sample through the 4-pole ZDF ladder.
    /// `res` is normalized in `0.0..1.0` (self-oscillation near `1.0`).
    #[inline(always)]
    pub fn process_lp24(&mut self, input: f32, cutoff_hz: f32, res: f32, sample_rate: f32) -> f32 {
        self.set_cutoff(cutoff_hz, sample_rate);
        let g = self.g;
        let g2 = g * g;
        let g3 = g2 * g;
        let g4 = g2 * g2;
        let one_minus_g = 1.0 - g;

        let big_s = (g3 * self.s[0] + g2 * self.s[1] + g * self.s[2] + self.s[3]) * one_minus_g;

        let k = res.clamp(0.0, 1.0) * 3.95;
        let x = fast_tanh(input * (1.0 + k * self.passband_comp));
        let u = (x - k * fast_tanh(big_s)) / (1.0 + k * g4);

        let mut v = u;
        for st in &mut self.s {
            let y = (v - *st) * g + *st;
            *st = 2.0 * y - *st;
            v = y;
        }
        v
    }
}
