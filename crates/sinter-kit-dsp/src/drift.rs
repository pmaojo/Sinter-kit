//! Deterministic analog drift modelling.

/// Deterministic per-voice analog component tolerance ("Voice Variation" / "Analog Drift").
#[derive(Debug, Clone, Copy)]
pub struct VoiceDrift {
    /// Multiplicative pitch tolerance (typically `±3.5` cents).
    pub pitch_mult: f32,
    /// Multiplicative filter cutoff tolerance (typically `0.97..1.03`).
    pub cutoff_mult: f32,
    /// Multiplicative envelope speed tolerance (typically `0.96..1.04`).
    pub env_rate_mult: f32,
    /// Slight pan spread offset (`-0.08..+0.08`).
    pub pan_offset: f32,
}

impl VoiceDrift {
    /// Computes a deterministic tolerance profile for `voice_id`.
    #[inline]
    pub fn from_voice_id(voice_id: usize) -> Self {
        let mut h = 0x5EED_CAFE_u32
            .wrapping_add((voice_id as u32).wrapping_mul(0x9E37_79B9))
            .wrapping_mul(0x85EB_CA6B);
        let mut next_bipolar = || -> f32 {
            h ^= h >> 13;
            h = h.wrapping_mul(0xC2B2_AE35);
            h ^= h >> 16;
            (h as f32 / u32::MAX as f32) * 2.0 - 1.0
        };
        let p = next_bipolar();
        let c = next_bipolar();
        let e = next_bipolar();
        let pan = next_bipolar();
        let cents = p * 3.2;
        Self {
            pitch_mult: libm::powf(2.0_f32, cents / 1200.0),
            cutoff_mult: 1.0 + c * 0.03,
            env_rate_mult: 1.0 + e * 0.035,
            pan_offset: pan * 0.06,
        }
    }
}

/// Maximum pitch excursion of [`SlowDrift`] at full amount, in cents.
pub const SLOW_DRIFT_MAX_CENTS: f32 = 8.0;
/// Maximum cutoff excursion of [`SlowDrift`] at full amount (fraction of the cutoff).
pub const SLOW_DRIFT_MAX_CUTOFF: f32 = 0.06;

/// Slow, free-running per-voice wander ("analog drift").
///
/// Unlike [`VoiceDrift`], which is a fixed tolerance per voice, this moves over time:
/// two incommensurate triangle LFOs (~0.05-0.4 Hz) whose phases are never reset on
/// note-on, so every note catches the voice at a different point of the wander.
/// Allocation- and lock-free; safe on the audio thread.
#[derive(Debug, Clone, Copy)]
pub struct SlowDrift {
    phase_a: f32,
    phase_b: f32,
    rate_a: f32,
    rate_b: f32,
}

impl SlowDrift {
    /// Deterministic start phases and rates for `voice_id`.
    pub fn from_voice_id(voice_id: usize) -> Self {
        let mut h = 0xD21F_7001_u32
            .wrapping_add((voice_id as u32).wrapping_mul(0x9E37_79B9))
            .wrapping_mul(0x85EB_CA6B);
        let mut next_unit = || -> f32 {
            h ^= h >> 13;
            h = h.wrapping_mul(0xC2B2_AE35);
            h ^= h >> 16;
            h as f32 / u32::MAX as f32
        };
        let phase_a = next_unit();
        let phase_b = next_unit();
        let rate_a = 0.05 + next_unit() * 0.15;
        let rate_b = 0.22 + next_unit() * 0.18;
        Self {
            phase_a,
            phase_b,
            rate_a,
            rate_b,
        }
    }

    /// Advances by `dt` seconds and returns `(pitch, cutoff)` offsets, each in `-1..=1`.
    #[inline]
    pub fn next(&mut self, dt: f32) -> (f32, f32) {
        let next_a = self.phase_a + self.rate_a * dt;
        let next_b = self.phase_b + self.rate_b * dt;
        self.phase_a = next_a - libm::truncf(next_a);
        self.phase_b = next_b - libm::truncf(next_b);
        let a = 4.0 * (self.phase_a - 0.5).abs() - 1.0;
        let b = 4.0 * (self.phase_b - 0.5).abs() - 1.0;
        (0.7 * a + 0.3 * b, 0.7 * b - 0.3 * a)
    }
}

/// Pitch multiplier for a [`SlowDrift`] offset at `amount` (0..1); linear, accurate for small cents.
#[inline]
pub fn slow_drift_pitch_mult(offset: f32, amount: f32) -> f32 {
    1.0 + offset * amount * SLOW_DRIFT_MAX_CENTS * (core::f32::consts::LN_2 / 1200.0)
}

/// Cutoff multiplier for a [`SlowDrift`] offset at `amount` (0..1).
#[inline]
pub fn slow_drift_cutoff_mult(offset: f32, amount: f32) -> f32 {
    1.0 + offset * amount * SLOW_DRIFT_MAX_CUTOFF
}
