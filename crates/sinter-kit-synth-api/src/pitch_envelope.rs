//! Envolvente de tono bipolar por voz (barridos de Hard Sync, scoops de metal, caídas de bombo).
//!
//! Reutiliza el generador [`Envelope`] (curva analógica) y lo escala a semitonos:
//! `Δsemi(t) = depth · EG(t)`, con `depth ∈ [-48, +48]`. El multiplicador de frecuencia es
//! `2^(Δsemi / 12)`, calculado con [`fast_exp2`] para no llamar a `powf` por muestra.

use crate::envelope::{Envelope, EnvelopeCurve, EnvelopeParams};

/// Profundidad máxima de la envolvente de tono, en semitonos (±4 octavas).
pub const MAX_PITCH_ENV_SEMITONES: f32 = 48.0;

/// Aproximación de `2^x` sin `powf`: parte entera por manipulación del exponente IEEE-754 y
/// polinomio de Taylor de grado 5 para la fracción (error relativo < 2e-4, ~0,3 cents).
///
/// La entrada se acota a `[-126, 126]` para que el resultado sea siempre un `f32` normal y
/// finito; una entrada NaN devuelve `1.0`.
#[inline]
#[must_use]
pub fn fast_exp2(x: f32) -> f32 {
    if x.is_nan() {
        return 1.0;
    }
    let x = x.clamp(-126.0, 126.0);
    // `floor` sin la llamada a `floorf` de libm (no se inlinea sin SSE4.1): con `x` acotado
    // cabe en un `i32`, y el truncado hacia cero se corrige a mano para los negativos.
    let truncated = x as i32;
    let floor_i = truncated - i32::from((truncated as f32) > x);
    let floor = floor_i as f32;
    let f = x - floor;
    let poly = 1.0
        + f * (core::f32::consts::LN_2
            + f * (0.240_226_5 + f * (0.055_504_11 + f * (0.009_618_13 + f * 0.001_333_36))));
    // `floor` está en [-126, 126], así que `floor + 127` está en [1, 253]: exponente válido.
    let scale = f32::from_bits(((floor_i + 127) as u32) << 23);
    poly * scale
}

/// Acota una frecuencia de oscilador a `[0.1 Hz, 0.49·fs]`, evitando frecuencias negativas o
/// reflejadas en Nyquist tras aplicar una modulación de tono extrema.
#[inline]
#[must_use]
pub fn clamp_osc_freq(freq_hz: f32, sample_rate: f32) -> f32 {
    if freq_hz.is_nan() {
        return 0.1;
    }
    freq_hz.clamp(0.1, sample_rate * 0.49)
}

/// Envolvente de tono dedicada por voz con respuesta analógica.
#[derive(Debug, Clone, Copy)]
pub struct PitchEnvelope {
    /// Profundidad en semitonos (`-48.0..=+48.0`).
    pub depth_semitones: f32,
    /// Tiempo de ataque en ms (0 = salto instantáneo al máximo).
    pub attack_ms: f32,
    /// Tiempo de caída hacia el sustain en ms.
    pub decay_ms: f32,
    /// Nivel de sustain (`0.0..=1.0`): offset permanente de tono mientras la nota se mantiene.
    pub sustain_level: f32,
    /// Tiempo de release en ms tras el note-off.
    pub release_ms: f32,
    /// Invierte el signo de la modulación.
    pub invert: bool,
    env: Envelope,
    current_val: f32,
}

impl PitchEnvelope {
    /// Crea una envolvente inactiva (profundidad 0, sin efecto sobre el tono).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            depth_semitones: 0.0,
            attack_ms: 0.0,
            decay_ms: 200.0,
            sustain_level: 0.0,
            release_ms: 50.0,
            invert: false,
            env: Envelope::new(),
            current_val: 0.0,
        }
    }

    /// Dispara la envolvente (note-on).
    pub const fn trigger(&mut self) {
        self.env = Envelope::new();
        self.env.trigger();
        self.current_val = 0.0;
    }

    /// Inicia el release (note-off).
    pub fn release(&mut self) {
        self.env.release();
    }

    /// Detiene la envolvente y devuelve el tono a su valor base.
    pub const fn kill(&mut self) {
        self.env.kill();
        self.current_val = 0.0;
    }

    /// Avanza `dt` segundos y devuelve el offset de tono actual en semitonos.
    #[inline]
    pub fn process(&mut self, dt: f32) -> f32 {
        let params = EnvelopeParams {
            attack_ms: self.attack_ms,
            hold_ms: 0.0,
            decay_ms: self.decay_ms,
            sustain_level: self.sustain_level.clamp(0.0, 1.0),
            release_ms: self.release_ms,
            curve: EnvelopeCurve::Analog,
        };
        self.current_val = self.env.process(&params, dt);
        self.semitones()
    }

    /// Posición normalizada de la envolvente (`0.0..=1.0`), independiente de profundidad e
    /// inversión: la que ven las rutas de la matriz de modulación como fuente "Pitch Env".
    #[inline]
    #[must_use]
    pub const fn value(&self) -> f32 {
        self.current_val
    }

    /// Offset de tono vigente en semitonos, acotado a `±48`.
    #[inline]
    #[must_use]
    pub fn semitones(&self) -> f32 {
        let sign = if self.invert { -1.0 } else { 1.0 };
        let depth = self
            .depth_semitones
            .clamp(-MAX_PITCH_ENV_SEMITONES, MAX_PITCH_ENV_SEMITONES);
        self.current_val * depth * sign
    }

    /// Multiplicador de frecuencia instantáneo `2^(offset/12)` del último [`Self::process`].
    #[inline]
    #[must_use]
    pub fn pitch_multiplier(&self) -> f32 {
        fast_exp2(self.semitones() * (1.0 / 12.0))
    }
}

impl Default for PitchEnvelope {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    /// `fast_exp2` calcula el suelo con un truncado corregido en vez de `f32::floor`: el mismo
    /// resultado exacto para todo el rango, también en los enteros y los negativos.
    #[test]
    fn fast_exp2_floor_trick_equals_floor() {
        let reference = |x: f32| {
            let x = x.clamp(-126.0, 126.0);
            let floor = x.floor();
            let f = x - floor;
            let poly = 1.0
                + f * (std::f32::consts::LN_2
                    + f * (0.240_226_5
                        + f * (0.055_504_11 + f * (0.009_618_13 + f * 0.001_333_36))));
            poly * f32::from_bits(((floor as i32 + 127) as u32) << 23)
        };
        let mut x = -130.0_f32;
        while x < 130.0 {
            assert_eq!(fast_exp2(x).to_bits(), reference(x).to_bits(), "x = {x}");
            x += 0.0731;
        }
        for x in [
            -126.0_f32, -3.0, -1.0, -0.5, 0.0, 0.5, 1.0, 3.0, 125.999, 126.0,
        ] {
            assert_eq!(fast_exp2(x).to_bits(), reference(x).to_bits(), "x = {x}");
        }
    }

    use super::*;

    #[test]
    fn fast_exp2_matches_powf() {
        let mut x = -8.0_f32;
        while x < 8.0 {
            let rel = (fast_exp2(x) - 2.0_f32.powf(x)).abs() / 2.0_f32.powf(x);
            assert!(rel < 2e-4, "x={x} rel={rel}");
            x += 0.037;
        }
        assert_eq!(fast_exp2(f32::NAN), 1.0);
        assert!(fast_exp2(1e9).is_finite() && fast_exp2(-1e9) > 0.0);
    }

    #[test]
    fn sweeps_from_depth_down_to_zero() {
        let mut env = PitchEnvelope::new();
        env.depth_semitones = 24.0;
        env.decay_ms = 100.0;
        env.trigger();
        let dt = 1.0 / 48_000.0;
        let mut peak = 0.0_f32;
        let mut last = 0.0;
        for _ in 0..48_000 {
            last = env.process(dt);
            peak = peak.max(last);
        }
        assert!(peak > 20.0, "peak {peak}");
        assert!(last.abs() < 0.1, "debe asentarse en sustain 0: {last}");
        assert!((env.pitch_multiplier() - 1.0).abs() < 1e-2);
    }

    #[test]
    fn invert_and_depth_are_clamped() {
        let mut env = PitchEnvelope::new();
        env.depth_semitones = 500.0;
        env.invert = true;
        env.trigger();
        let mut min = 0.0_f32;
        for _ in 0..4800 {
            min = min.min(env.process(1.0 / 48_000.0));
        }
        assert!(min >= -MAX_PITCH_ENV_SEMITONES - 1e-3);
        assert!(min < -40.0);
    }

    #[test]
    fn extreme_modulation_stays_inside_audio_band() {
        let fs = 48_000.0;
        for f0 in [8.2_f32, 440.0, 4186.0] {
            for st in [-48.0_f32, 48.0] {
                let f = clamp_osc_freq(f0 * fast_exp2(st / 12.0), fs);
                assert!((0.1..=0.49 * fs).contains(&f), "f0={f0} st={st} f={f}");
            }
        }
        assert_eq!(clamp_osc_freq(f32::NAN, fs), 0.1);
        assert_eq!(clamp_osc_freq(-5.0, fs), 0.1);
    }
}
