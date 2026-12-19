//! Efectos componibles: delay, reverb, chorus y compresor.

/// Delay estéreo con feedback y damping; buffer fijo reservado al crear.
#[derive(Debug, Clone)]
pub struct Delay {
    buf: [Vec<f32>; 2],
    pos: usize,
    lp: [f32; 2],
    pub time_s: f32,
    pub feedback: f32,
    pub mix: f32,
    pub damping: f32,
}
impl Delay {
    #[must_use]
    pub fn new(max_s: f32, sample_rate: f32) -> Self {
        let n = ((max_s.max(0.01) * sample_rate) as usize).max(1);
        Self {
            buf: [vec![0.0; n], vec![0.0; n]],
            pos: 0,
            lp: [0.0; 2],
            time_s: 0.375,
            feedback: 0.35,
            mix: 0.25,
            damping: 0.3,
        }
    }
    pub fn process(&mut self, input: (f32, f32), sample_rate: f32) -> (f32, f32) {
        let len = self.buf[0].len();
        let taps = ((self.time_s * sample_rate) as usize).clamp(1, len);
        let read = (self.pos + len - taps) % len;
        let wet = (self.buf[0][read], self.buf[1][read]);
        let fb = self.feedback.clamp(0.0, 0.95);
        let d = self.damping.clamp(0.0, 0.95);
        self.lp[0] += (wet.0 - self.lp[0]) * (1.0 - d);
        self.lp[1] += (wet.1 - self.lp[1]) * (1.0 - d);
        self.buf[0][self.pos] = input.0 + self.lp[0] * fb;
        self.buf[1][self.pos] = input.1 + self.lp[1] * fb;
        self.pos = (self.pos + 1) % len;
        let m = self.mix.clamp(0.0, 1.0);
        (
            input.0 * (1.0 - m) + wet.0 * m,
            input.1 * (1.0 - m) + wet.1 * m,
        )
    }
}

/// Reverb sencilla tipo Freeverb: 8 combs + 4 allpass por canal.
#[derive(Debug, Clone)]
pub struct Reverb {
    combs: [[Vec<f32>; 8]; 2],
    cpos: [[usize; 8]; 2],
    clp: [[f32; 8]; 2],
    aps: [[Vec<f32>; 4]; 2],
    apos: [[usize; 4]; 2],
    pub size: f32,
    pub damping: f32,
    pub mix: f32,
}
impl Reverb {
    #[must_use]
    pub fn new(sample_rate: f32) -> Self {
        let scale = sample_rate / 44_100.0;
        let comb = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
        let ap = [556, 441, 341, 225];
        let mk = |lens: &[usize], spread: usize| -> Vec<Vec<f32>> {
            lens.iter()
                .map(|&l| vec![0.0; ((l + spread) as f32 * scale) as usize + 1])
                .collect()
        };
        let c0 = mk(&comb, 0);
        let c1 = mk(&comb, 23);
        let a0 = mk(&ap, 0);
        let a1 = mk(&ap, 23);
        Self {
            combs: [c0.try_into().unwrap(), c1.try_into().unwrap()],
            cpos: [[0; 8]; 2],
            clp: [[0.0; 8]; 2],
            aps: [a0.try_into().unwrap(), a1.try_into().unwrap()],
            apos: [[0; 4]; 2],
            size: 0.7,
            damping: 0.4,
            mix: 0.25,
        }
    }
    pub fn process(&mut self, input: (f32, f32)) -> (f32, f32) {
        let fb = 0.7 + 0.28 * self.size.clamp(0.0, 1.0);
        let damp = self.damping.clamp(0.0, 0.95);
        let mut out = [0.0f32; 2];
        for ch in 0..2 {
            let inp = if ch == 0 { input.0 } else { input.1 } * 0.2;
            let mut sum = 0.0;
            for i in 0..8 {
                let buf = &mut self.combs[ch][i];
                let pos = self.cpos[ch][i] % buf.len();
                let y = buf[pos];
                self.clp[ch][i] += (y - self.clp[ch][i]) * (1.0 - damp);
                buf[pos] = inp + self.clp[ch][i] * fb;
                self.cpos[ch][i] = pos + 1;
                sum += y;
            }
            let mut v = sum * 0.125;
            for i in 0..4 {
                let buf = &mut self.aps[ch][i];
                let pos = self.apos[ch][i] % buf.len();
                let y = buf[pos];
                buf[pos] = v + y * 0.5;
                self.apos[ch][i] = pos + 1;
                v = y - v * 0.5;
            }
            out[ch] = v;
        }
        let m = self.mix.clamp(0.0, 1.0);
        (
            input.0 * (1.0 - m) + out[0] * m,
            input.1 * (1.0 - m) + out[1] * m,
        )
    }
}

/// Chorus estéreo (delay modulado corto).
#[derive(Debug, Clone)]
pub struct Chorus {
    buf: [Vec<f32>; 2],
    pos: usize,
    phase: f32,
    pub rate_hz: f32,
    pub depth: f32,
    pub mix: f32,
}
impl Chorus {
    #[must_use]
    pub fn new(sample_rate: f32) -> Self {
        let n = ((0.05 * sample_rate) as usize).max(2);
        Self {
            buf: [vec![0.0; n], vec![0.0; n]],
            pos: 0,
            phase: 0.0,
            rate_hz: 0.8,
            depth: 0.5,
            mix: 0.35,
        }
    }
    pub fn process(&mut self, input: (f32, f32), sample_rate: f32) -> (f32, f32) {
        let len = self.buf[0].len();
        self.buf[0][self.pos] = input.0;
        self.buf[1][self.pos] = input.1;
        let base = 0.012 * sample_rate;
        let mod_s = libm::sinf(2.0 * core::f32::consts::PI * self.phase)
            * 0.006
            * sample_rate
            * self.depth.clamp(0.0, 1.0);
        let read = |buf: &[f32], off: f32| -> f32 {
            let d = (base + off).clamp(1.0, (len - 2) as f32);
            let i = d as usize;
            let frac = d - i as f32;
            let a = buf[(self.pos + len - i) % len];
            let b = buf[(self.pos + len - i - 1) % len];
            a + (b - a) * frac
        };
        let wet = (read(&self.buf[0], mod_s), read(&self.buf[1], -mod_s));
        self.pos = (self.pos + 1) % len;
        self.phase = (self.phase + self.rate_hz / sample_rate).rem_euclid(1.0);
        let m = self.mix.clamp(0.0, 1.0);
        (
            input.0 * (1.0 - m * 0.5) + wet.0 * m * 0.5,
            input.1 * (1.0 - m * 0.5) + wet.1 * m * 0.5,
        )
    }
}

/// Compresor feed-forward con envolvente de pico.
#[derive(Debug, Clone)]
pub struct Compressor {
    env: f32,
    pub threshold_db: f32,
    pub ratio: f32,
    pub attack_s: f32,
    pub release_s: f32,
    pub makeup_db: f32,
}
impl Compressor {
    #[must_use]
    pub fn new() -> Self {
        Self {
            env: 0.0,
            threshold_db: -18.0,
            ratio: 4.0,
            attack_s: 0.005,
            release_s: 0.12,
            makeup_db: 0.0,
        }
    }
    pub fn process(&mut self, input: (f32, f32), sample_rate: f32) -> (f32, f32) {
        let peak = input.0.abs().max(input.1.abs());
        let coeff = |t: f32| libm::expf(-1.0 / (t.max(0.000_1) * sample_rate));
        let c = if peak > self.env {
            coeff(self.attack_s)
        } else {
            coeff(self.release_s)
        };
        self.env = peak + c * (self.env - peak);
        let level_db = 20.0 * libm::log10f(self.env.max(1e-9));
        let over = (level_db - self.threshold_db).max(0.0);
        let gain_db = -over * (1.0 - 1.0 / self.ratio.max(1.0)) + self.makeup_db;
        let g = libm::powf(10.0, gain_db / 20.0);
        (input.0 * g, input.1 * g)
    }
}
impl Default for Compressor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::{Oscillator, Wave};
    #[test]
    fn osc_finite_and_delay_echoes() {
        let mut osc = Oscillator::new(Wave::Saw);
        let peak = (0..4800)
            .map(|_| osc.process(48_000.0).abs())
            .fold(0.0f32, f32::max);
        assert!(peak > 0.5 && peak < 1.5);
        let mut delay = Delay::new(1.0, 48_000.0);
        delay.time_s = 0.01;
        delay.mix = 1.0;
        delay.feedback = 0.0;
        let mut heard = 0.0f32;
        for i in 0..960 {
            let (l, _) = delay.process(if i == 0 { (1.0, 1.0) } else { (0.0, 0.0) }, 48_000.0);
            heard = heard.max(l.abs());
        }
        assert!(heard > 0.9);
    }
    #[test]
    fn reverb_and_compressor_bounded() {
        let mut rev = Reverb::new(48_000.0);
        rev.mix = 1.0;
        let mut peak = 0.0f32;
        for i in 0..48_000 {
            let (l, _) = rev.process(if i == 0 { (1.0, 1.0) } else { (0.0, 0.0) });
            assert!(l.is_finite());
            peak = peak.max(l.abs());
        }
        assert!(peak > 0.01 && peak < 2.0);
        let mut comp = Compressor::new();
        let mut out = 0.0;
        for _ in 0..4800 {
            out = comp.process((1.0, 1.0), 48_000.0).0;
        }
        assert!(out < 0.6 && out > 0.0);
    }
}
