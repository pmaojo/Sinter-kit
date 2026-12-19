//! Sobremuestreo polifásico 2×/4×/8× con filtros de media banda FIR de fase lineal.
//!
//! Para meter una no linealidad (saturador, ladder, waveshaper) sin que su distorsión se pliegue
//! (alias) sobre la banda audible: se sube la señal, se aplica `f` a la tasa alta y se vuelve a
//! bajar con el mismo tipo de filtro.
//!
//! - **Sin alocación ni bloqueos**: todo el estado son arrays en la propia estructura; los
//!   coeficientes se calculan en [`Oversampler::new`] (fuera del hilo de audio).
//! - **Fase lineal**: cada etapa es un FIR de media banda simétrico (sinc ventaneada con Kaiser,
//!   ~90 dB de rechazo). Solo los taps impares son distintos de cero, así que se evalúa en forma
//!   polifásica (la mitad de multiplicaciones que un FIR directo).
//! - **Latencia declarada**: [`Oversampler::latency_samples`] da el retardo total ida y vuelta en
//!   muestras de la tasa base, para que el host lo compense.
//!
//! Portado de `rackai-dsp` (main `77dc1d9`) partido en dos ficheros por la norma de
//! 300 líneas; sin el factor global del DAW (política del host, no del SDK): el factor
//! se elige por instancia con [`DynOversampler::set_factor`].
//!
//! La primera etapa (la que opera a la tasa base) es la más afilada, porque ahí vive la banda
//! útil; las siguientes trabajan en una zona espectral vacía y usan un filtro más corto.

use core::f64::consts::PI;

mod dyn_os;
pub use dyn_os::{AlignDelay, Decimator2x, DynOversampler, OversampleFactor};

#[cfg(test)]
#[path = "oversample/tests.rs"]
mod tests;

/// Semilongitud máxima (en taps no nulos por lado) admitida por una etapa.
pub(super) const MAX_K: usize = 16;
/// Semilongitud de la primera etapa: 2K taps no nulos, 4K-1 en total (63).
pub(super) const FIRST_K: usize = 16;
/// Semilongitud de las etapas siguientes (31 taps en total).
pub(super) const NEXT_K: usize = 8;
/// Rechazo objetivo de la ventana Kaiser, en dB.
const STOPBAND_DB: f64 = 90.0;

/// Orden 0 de la función de Bessel modificada de primera especie (serie de potencias).
fn bessel_i0(x: f64) -> f64 {
    let q = x * x / 4.0;
    let mut term = 1.0;
    let mut sum = 1.0;
    let mut k = 1.0;
    while term > 1e-14 * sum {
        term *= q / (k * k);
        sum += term;
        k += 1.0;
    }
    sum
}

/// Coeficientes `c[i] = h(2(i-K)+1)` de un halfband Kaiser de `2K` taps no nulos (normalizados
/// para que sumen exactamente 0,5, lo que garantiza ganancia unidad en continua).
fn halfband_coeffs(k: usize) -> [f32; 2 * MAX_K] {
    let beta = 0.1102 * (STOPBAND_DB - 8.7);
    let i0_beta = bessel_i0(beta);
    // Mitad del soporte total, en muestras de la tasa alta: m va de -(2K-1) a 2K-1.
    let half = (2 * k - 1) as f64;
    let mut c = [0.0f64; 2 * MAX_K];
    let mut sum = 0.0;
    for (i, ci) in c.iter_mut().enumerate().take(2 * k) {
        let m = 2.0 * (i as f64 - k as f64) + 1.0;
        let x = PI * m / 2.0;
        let sinc = libm::sin(x) / x;
        let r = m / half;
        let w = bessel_i0(beta * libm::sqrt((1.0 - r * r).max(0.0))) / i0_beta;
        *ci = 0.5 * sinc * w;
        sum += *ci;
    }
    let scale = 0.5 / sum;
    let mut out = [0.0f32; 2 * MAX_K];
    for (o, ci) in out.iter_mut().zip(c.iter()).take(2 * k) {
        *o = (*ci * scale) as f32;
    }
    out
}

/// Una etapa 1 → 2 → 1: sube una muestra a dos, y baja dos a una.
#[derive(Debug, Clone)]
pub(super) struct HalfbandStage {
    pub(super) k: usize,
    c: [f32; 2 * MAX_K],
    /// Historia de entrada del interpolador, la más reciente en `[0]`.
    up: [f32; 2 * MAX_K],
    /// Historia de las muestras impares del diezmador, la más reciente en `[0]`.
    down_odd: [f32; 2 * MAX_K],
    /// Historia de las muestras pares del diezmador, la más reciente en `[0]`.
    down_even: [f32; MAX_K],
}

impl HalfbandStage {
    pub(super) fn new(k: usize) -> Self {
        assert!((1..=MAX_K).contains(&k));
        Self {
            k,
            c: halfband_coeffs(k),
            up: [0.0; 2 * MAX_K],
            down_odd: [0.0; 2 * MAX_K],
            down_even: [0.0; MAX_K],
        }
    }

    pub(super) fn reset(&mut self) {
        self.up = [0.0; 2 * MAX_K];
        self.down_odd = [0.0; 2 * MAX_K];
        self.down_even = [0.0; MAX_K];
    }

    /// Retardo ida y vuelta de la etapa, en muestras de SU tasa de entrada: `K` al subir y
    /// `K - 1` al bajar.
    fn latency(&self) -> usize {
        2 * self.k - 1
    }

    /// Sube `x` y devuelve el par `(par, impar)` a doble tasa.
    #[inline]
    fn upsample(&mut self, x: f32) -> (f32, f32) {
        let l = 2 * self.k;
        self.up.copy_within(0..l - 1, 1);
        self.up[0] = x;
        let even = self.up[self.k];
        let mut acc = 0.0;
        for i in 0..l {
            acc += self.c[i] * self.up[i];
        }
        // El cero insertado reparte la energía: se compensa con ×2.
        (even, 2.0 * acc)
    }

    /// Baja el par `(par, impar)` a la tasa original.
    #[inline]
    pub(super) fn downsample(&mut self, even: f32, odd: f32) -> f32 {
        let l = 2 * self.k;
        self.down_odd.copy_within(0..l - 1, 1);
        self.down_odd[0] = odd;
        self.down_even.copy_within(0..self.k - 1, 1);
        self.down_even[0] = even;
        let mut acc = 0.0;
        for i in 0..l {
            acc += self.c[i] * self.down_odd[i];
        }
        0.5 * self.down_even[self.k - 1] + acc
    }
}

/// Recorre la cascada de etapas (la primera es la más cercana a la tasa base): sube, procesa a
/// la tasa alta con `f` y baja. Recursión sobre un trozo de etapas: con largo constante en el
/// sitio de la llamada, el compilador la despliega entera.
#[inline]
pub(super) fn run<F: FnMut(f32) -> f32>(stages: &mut [HalfbandStage], x: f32, f: &mut F) -> f32 {
    let Some((head, rest)) = stages.split_first_mut() else {
        return f(x);
    };
    let (a, b) = head.upsample(x);
    let ya = run(rest, a, f);
    let yb = run(rest, b, f);
    head.downsample(ya, yb)
}

/// Mitad de subida de [`run`]: `out.len()` es `2^stages.len()`.
#[inline]
pub(super) fn up_into(stages: &mut [HalfbandStage], x: f32, out: &mut [f32]) {
    let Some((head, rest)) = stages.split_first_mut() else {
        out[0] = x;
        return;
    };
    let (a, b) = head.upsample(x);
    let (first, second) = out.split_at_mut(out.len() / 2);
    up_into(rest, a, first);
    up_into(rest, b, second);
}

/// Mitad de bajada de [`run`]: `hi.len()` es `2^stages.len()`.
#[inline]
pub(super) fn down_from(stages: &mut [HalfbandStage], hi: &[f32]) -> f32 {
    let Some((head, rest)) = stages.split_first_mut() else {
        return hi[0];
    };
    let (first, second) = hi.split_at(hi.len() / 2);
    let ya = down_from(rest, first);
    let yb = down_from(rest, second);
    head.downsample(ya, yb)
}

/// Sobremuestreador `2^STAGES`× (`STAGES` = 1, 2 o 3).
#[derive(Debug, Clone)]
pub struct Oversampler<const STAGES: usize> {
    stages: [HalfbandStage; STAGES],
}

/// Sobremuestreo 2×.
pub type Oversampler2x = Oversampler<1>;
/// Sobremuestreo 4×.
pub type Oversampler4x = Oversampler<2>;
/// Sobremuestreo 8×.
pub type Oversampler8x = Oversampler<3>;

impl<const STAGES: usize> Default for Oversampler<STAGES> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const STAGES: usize> Oversampler<STAGES> {
    /// Calcula los coeficientes (aloca solo en la pila; llamar fuera del hilo de audio porque
    /// evalúa senos y Bessel).
    pub fn new() -> Self {
        Self {
            stages: core::array::from_fn(|j| {
                HalfbandStage::new(if j == 0 { FIRST_K } else { NEXT_K })
            }),
        }
    }

    /// Factor de sobremuestreo.
    pub const fn factor(&self) -> usize {
        1 << STAGES
    }

    /// Vacía todo el estado interno.
    pub fn reset(&mut self) {
        for s in &mut self.stages {
            s.reset();
        }
    }

    /// Retardo total ida y vuelta en muestras de la tasa base (no es entero a partir de 4×).
    pub fn latency_samples(&self) -> f32 {
        let mut total = 0.0;
        let mut rate = 1.0;
        for s in &self.stages {
            total += s.latency() as f32 / rate;
            rate *= 2.0;
        }
        total
    }

    /// Procesa una muestra: aplica `f` a `2^STAGES` muestras interpoladas y devuelve la
    /// muestra diezmada. `f` corre a la tasa alta (guarda ahí su estado y sus coeficientes).
    #[inline]
    pub fn process(&mut self, x: f32, mut f: impl FnMut(f32) -> f32) -> f32 {
        run(&mut self.stages, x, &mut f)
    }

    /// Como [`Self::process`] sobre un bloque, en el sitio.
    pub fn process_block(&mut self, block: &mut [f32], mut f: impl FnMut(f32) -> f32) {
        for s in block.iter_mut() {
            *s = run(&mut self.stages, *s, &mut f);
        }
    }

    /// Sube una muestra a `2^STAGES` muestras a tasa alta, en orden temporal, para quien procesa
    /// un bloque entero a la tasa alta (filtros por bloques). `out.len()` debe ser `factor()`.
    /// No mezclar con [`Self::process`] en la misma instancia.
    #[inline]
    pub fn upsample_into(&mut self, x: f32, out: &mut [f32]) {
        debug_assert_eq!(out.len(), self.factor());
        up_into(&mut self.stages, x, out);
    }

    /// Baja `factor()` muestras a tasa alta (en orden temporal) a una a tasa base.
    #[inline]
    pub fn downsample_from(&mut self, hi: &[f32]) -> f32 {
        debug_assert_eq!(hi.len(), self.factor());
        down_from(&mut self.stages, hi)
    }
}
