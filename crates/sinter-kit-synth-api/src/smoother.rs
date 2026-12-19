//! Suavizado de parámetros de un polo (anti *zipper noise*).
//!
//! Un `set_param` salta de un valor a otro entre dos muestras; aplicado directamente a
//! cutoff, volumen o mezcla produce un escalón audible ("zipper"). [`ParamSmoother`] lleva
//! el valor actual hacia el objetivo con una exponencial de constante de tiempo fija.
//!
//! Real-time-safe: sin asignaciones, bloqueos ni I/O. Compila en `no_std`.

use crate::math;

/// Distancia (relativa a la escala del valor) por debajo de la cual el suavizador se da por
/// asentado y encaja exactamente en el objetivo. Evita colas infinitas y denormales.
const SETTLE_EPS: f32 = 1.0e-5;

/// Suavizador exponencial de un polo para un parámetro `f32`.
///
/// Uso típico en un motor: un suavizador por parámetro continuo; `set_param` llama a
/// [`ParamSmoother::set_target`] y `process_block` consume [`ParamSmoother::tick`] por
/// muestra (o [`ParamSmoother::advance`] una vez por sub-bloque de control).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParamSmoother {
    current: f32,
    target: f32,
    /// Fracción de la distancia restante que se recorre por muestra (`1.0` = instantáneo).
    coeff: f32,
}

impl ParamSmoother {
    /// Crea un suavizador asentado en `value`, sin suavizado hasta llamar a
    /// [`Self::set_time_ms`].
    #[must_use]
    pub const fn new(value: f32) -> Self {
        Self {
            current: value,
            target: value,
            coeff: 1.0,
        }
    }

    /// Fija el tiempo de suavizado: el valor recorre ~63 % de la distancia en `ms`
    /// milisegundos. `ms <= 0` desactiva el suavizado.
    pub fn set_time_ms(&mut self, ms: f32, sample_rate: f32) {
        let samples = ms * 0.001 * sample_rate;
        self.coeff = if samples > 1.0 {
            1.0 - math::expf(-1.0 / samples)
        } else {
            1.0
        };
    }

    /// Atajo de bloque: fija el tiempo de suavizado y el objetivo de una vez.
    pub fn retarget(&mut self, target: f32, ms: f32, sample_rate: f32) {
        self.set_time_ms(ms, sample_rate);
        self.set_target(target);
    }

    /// Cambia el objetivo; el valor actual converge a él en las siguientes muestras.
    #[inline]
    pub const fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    /// Salta de inmediato a `value` (sin rampa): para carga de presets o `reset`.
    #[inline]
    pub const fn snap(&mut self, value: f32) {
        self.current = value;
        self.target = value;
    }

    /// Objetivo actual.
    #[inline]
    #[must_use]
    pub const fn target(&self) -> f32 {
        self.target
    }

    /// Valor actual, sin avanzar.
    #[inline]
    #[must_use]
    pub const fn current(&self) -> f32 {
        self.current
    }

    /// `true` si el valor ya coincide con el objetivo (se puede saltar el cálculo por muestra).
    #[inline]
    #[must_use]
    pub fn is_settled(&self) -> bool {
        self.current == self.target
    }

    /// Avanza una muestra y devuelve el valor suavizado.
    #[inline]
    pub fn tick(&mut self) -> f32 {
        if self.current != self.target {
            let diff = self.target - self.current;
            if diff.abs() <= SETTLE_EPS * (1.0 + self.target.abs()) {
                self.current = self.target;
            } else {
                self.current += diff * self.coeff;
            }
        }
        self.current
    }

    /// Avanza `n` muestras de golpe (forma cerrada) y devuelve el valor resultante: para
    /// parámetros evaluados a tasa de control (p. ej. una vez cada 16 muestras).
    pub fn advance(&mut self, n: u32) -> f32 {
        if self.current != self.target && n > 0 {
            let diff = self.target - self.current;
            let remaining = math::powf(1.0 - self.coeff, n as f32);
            let next = self.target - diff * remaining;
            self.current = if (self.target - next).abs() <= SETTLE_EPS * (1.0 + self.target.abs()) {
                self.target
            } else {
                next
            };
        }
        self.current
    }

    /// Rellena `out` con el valor suavizado muestra a muestra.
    pub fn fill(&mut self, out: &mut [f32]) {
        if self.is_settled() {
            out.fill(self.current);
            return;
        }
        for o in out {
            *o = self.tick();
        }
    }
}

impl Default for ParamSmoother {
    fn default() -> Self {
        Self::new(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48_000.0;

    #[test]
    fn without_time_it_is_instant() {
        let mut s = ParamSmoother::new(0.0);
        s.set_target(1.0);
        assert_eq!(s.tick(), 1.0);
    }

    #[test]
    fn reaches_63_percent_after_one_time_constant() {
        let mut s = ParamSmoother::new(0.0);
        s.set_time_ms(10.0, SR);
        s.set_target(1.0);
        let v = s.advance(480);
        assert!((v - 0.632).abs() < 0.01, "v={v}");
    }

    #[test]
    fn is_monotonic_and_settles_exactly() {
        let mut s = ParamSmoother::new(0.0);
        s.set_time_ms(5.0, SR);
        s.set_target(1.0);
        let mut prev = 0.0;
        for _ in 0..20_000 {
            let v = s.tick();
            assert!(v >= prev && v <= 1.0);
            prev = v;
        }
        assert!(s.is_settled());
        assert_eq!(s.current(), 1.0);
    }

    #[test]
    fn advance_matches_per_sample_stepping() {
        let mut a = ParamSmoother::new(2.0);
        let mut b = a;
        for s in [&mut a, &mut b] {
            s.set_time_ms(8.0, SR);
            s.set_target(-3.0);
        }
        for _ in 0..100 {
            a.tick();
        }
        let v = b.advance(100);
        assert!((a.current() - v).abs() < 1.0e-3, "{} vs {v}", a.current());
    }

    #[test]
    fn snap_skips_the_ramp() {
        let mut s = ParamSmoother::new(0.0);
        s.set_time_ms(50.0, SR);
        s.snap(0.7);
        assert!(s.is_settled());
        assert_eq!(s.tick(), 0.7);
    }

    #[test]
    fn fill_writes_the_ramp() {
        let mut s = ParamSmoother::new(0.0);
        s.set_time_ms(5.0, SR);
        s.set_target(1.0);
        let mut buf = [0.0_f32; 64];
        s.fill(&mut buf);
        assert!(buf.windows(2).all(|w| w[1] >= w[0]));
        assert!(buf[63] > 0.0 && buf[63] < 1.0);
    }
}
