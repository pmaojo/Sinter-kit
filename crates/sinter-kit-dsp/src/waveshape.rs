//! Oscillators, interpolation and ADAA waveshapers.

use core::f32::consts::{PI, TAU};
use core::f64::consts::LN_2;

/// Rational Padé [3/2]-style fast `tanh(x)` approximation, bounded to `[-1.0, 1.0]`.
///
/// The rational reaches exactly `±1` at `x = ±3` and keeps growing past it, so the input is
/// clamped there: clamping any wider (e.g. at `±4.5`) would overshoot to `±1.016`.
#[inline(always)]
pub fn fast_tanh(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    let x2 = x * x;
    // The final clamp only absorbs f32 rounding right at the knee (e.g. -1.000_000_1 at -2.99).
    (x * (27.0 + x2) / (27.0 + 9.0 * x2)).clamp(-1.0, 1.0)
}

/// `tanh(x)` por Padé [7/6] (fracción continua de Lambert): error máximo ~1e-4 en todo el
/// rango y ~1e-8 para `|x| <= 2`, frente al ~2e-2 de [`fast_tanh`].
///
/// Para saturaciones donde el timbre importa (el ladder de Moog, que llama a `tanh` ~10 veces
/// por muestra y voz) y `libm::tanhf` es el coste dominante: unas 8 multiplicaciones y una
/// división en lugar de ~60 instrucciones. El Padé alcanza ±1 en `|x| ≈ 4.97`, así que la
/// entrada se recorta ahí y la salida se acota a `[-1, 1]` (absorbe el redondeo de f32).
#[inline(always)]
pub fn fast_tanh_precise(x: f32) -> f32 {
    let x = x.clamp(-4.97, 4.97);
    let x2 = x * x;
    let num = x * (135_135.0 + x2 * (17_325.0 + x2 * (378.0 + x2)));
    let den = 135_135.0 + x2 * (62_370.0 + x2 * (3_150.0 + 28.0 * x2));
    (num / den).clamp(-1.0, 1.0)
}

/// 4-point, 3rd-order Hermite interpolation at fractional offset `frac` in `[0.0, 1.0)`
/// between `y0` and `y1`, using neighbors `ym1` (at -1) and `y2` (at +2).
#[inline(always)]
pub fn hermite4(frac: f32, ym1: f32, y0: f32, y1: f32, y2: f32) -> f32 {
    let c0 = y0;
    let c1 = 0.5 * (y1 - ym1);
    let c2 = ym1 - 2.5 * y0 + 2.0 * y1 - 0.5 * y2;
    let c3 = 0.5 * (y2 - ym1) + 1.5 * (y0 - y1);
    ((c3 * frac + c2) * frac + c1) * frac + c0
}

/// Polynomial Band-Limited Step (PolyBLEP) residual for step discontinuities at `t = 0`.
#[inline(always)]
pub fn poly_blep(mut t: f32, dt: f32) -> f32 {
    if dt <= 0.0 {
        return 0.0;
    }
    if t < dt {
        t /= dt;
        t + t - t * t - 1.0
    } else if t > 1.0 - dt {
        t = (t - 1.0) / dt;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

/// Polynomial Band-Limited Ramp (PolyBLAMP) residual for slope discontinuities (triangle / sync).
#[inline(always)]
pub fn poly_blamp(mut t: f32, dt: f32) -> f32 {
    if dt <= 0.0 {
        return 0.0;
    }
    if t < dt {
        t = t / dt - 1.0;
        -1.0 / 3.0 * t * t * t
    } else if t > 1.0 - dt {
        t = (t - 1.0) / dt + 1.0;
        1.0 / 3.0 * t * t * t
    } else {
        0.0
    }
}

/// Recursive complex-phasor oscillator (`z_{n+1} = z_n * w`).
/// Generates a pure sinusoid with 2 multiplications and 2 additions per sample (zero trig in the loop).
#[derive(Debug, Clone, Copy)]
pub struct ComplexRotator {
    pub re: f32,
    pub im: f32,
    pub w_re: f32,
    pub w_im: f32,
}

impl Default for ComplexRotator {
    fn default() -> Self {
        Self::new()
    }
}

impl ComplexRotator {
    /// Creates a unit-amplitude complex phasor at phase 0.
    #[inline]
    pub const fn new() -> Self {
        Self {
            re: 1.0,
            im: 0.0,
            w_re: 1.0,
            w_im: 0.0,
        }
    }

    #[inline]
    pub fn reset_phase(&mut self) {
        self.re = 1.0;
        self.im = 0.0;
    }

    #[inline]
    pub fn set_frequency(&mut self, freq_hz: f32, sample_rate: f32) {
        let w = (TAU * freq_hz / sample_rate.max(1.0)).clamp(-PI * 0.98, PI * 0.98);
        let (w_im, w_re) = libm::sincosf(w);
        self.w_re = w_re;
        self.w_im = w_im;
    }

    /// Advances one sample and returns the sine component (`im`).
    #[inline(always)]
    pub fn tick(&mut self) -> f32 {
        let next_re = self.re * self.w_re - self.im * self.w_im;
        let next_im = self.im * self.w_re + self.re * self.w_im;
        self.re = next_re;
        self.im = next_im;
        next_im
    }

    /// Periodic first-order renormalization (`1.5 - 0.5 * |z|^2`) to prevent floating-point drift.
    #[inline(always)]
    pub fn renormalize(&mut self) {
        let mag2 = self.re * self.re + self.im * self.im;
        let corr = 1.5 - 0.5 * mag2;
        self.re *= corr;
        self.im *= corr;
    }
}

/// First-order Antiderivative Anti-Aliased `tanh` waveshaper.
///
/// Uses $F_1(x) = \ln(\cosh(x)) = |x| + \ln(1 + e^{-2|x|}) - \ln 2$ so it never overflows for large $|x|$.
#[derive(Debug, Clone, Copy, Default)]
pub struct AdaaTanh {
    x1: f64,
    ad1: f64,
}

impl AdaaTanh {
    #[inline]
    pub const fn new() -> Self {
        Self { x1: 0.0, ad1: 0.0 }
    }

    #[inline]
    pub fn reset(&mut self) {
        self.x1 = 0.0;
        self.ad1 = 0.0;
    }

    #[inline(always)]
    fn antideriv(x: f64) -> f64 {
        let ax = libm::fabs(x);
        ax + libm::log1p(libm::exp(-2.0 * ax)) - LN_2
    }

    /// The antiderivative difference `(F(x) - F(x1)) / (x - x1)` cancels catastrophically in
    /// `f32` (|F| reaches ~12 here, so one ulp of F divided by a 1e-4 step is ~1e-2 of error,
    /// i.e. audible -40 dB hash on slow, hard-driven signals). It is evaluated in `f64`.
    #[inline(always)]
    pub fn process_unit(&mut self, x: f32) -> f32 {
        let x = f64::from(x.clamp(-12.0, 12.0));
        let ad0 = Self::antideriv(x);
        let diff = x - self.x1;
        let y = if libm::fabs(diff) < 1e-6 {
            libm::tanh(0.5 * (x + self.x1))
        } else {
            (ad0 - self.ad1) / diff
        };
        self.x1 = x;
        self.ad1 = ad0;
        (y as f32).clamp(-1.0, 1.0)
    }

    /// Processes `x` with pre-gain `drive` (`>= 0.1`).
    #[inline(always)]
    pub fn process(&mut self, x: f32, drive: f32) -> f32 {
        let d = drive.clamp(0.1, 12.0);
        self.process_unit(x * d)
    }
}

/// First-order ADAA algebraic soft clipper: $f(x) = \frac{x}{1 + |x|}$ with exact antiderivative
/// $F_1(x) = |x| - \ln(1 + |x|)$.
#[derive(Debug, Clone, Copy, Default)]
pub struct AdaaSoftClip {
    x1: f64,
    ad1: f64,
}

impl AdaaSoftClip {
    #[inline]
    pub const fn new() -> Self {
        Self { x1: 0.0, ad1: 0.0 }
    }

    #[inline]
    pub fn reset(&mut self) {
        self.x1 = 0.0;
        self.ad1 = 0.0;
    }

    #[inline(always)]
    fn antideriv(x: f64) -> f64 {
        let ax = libm::fabs(x);
        ax - libm::log1p(ax)
    }

    /// Evaluated in `f64` for the same cancellation reason as [`AdaaTanh::process_unit`].
    #[inline(always)]
    pub fn process(&mut self, x: f32, drive: f32) -> f32 {
        let d = drive.clamp(0.1, 12.0);
        let xd = f64::from((x * d).clamp(-16.0, 16.0));
        let ad0 = Self::antideriv(xd);
        let diff = xd - self.x1;
        let y = if libm::fabs(diff) < 1e-6 {
            let m = 0.5 * (xd + self.x1);
            m / (1.0 + libm::fabs(m))
        } else {
            (ad0 - self.ad1) / diff
        };
        self.x1 = xd;
        self.ad1 = ad0;
        y as f32
    }
}

/// First-order ADAA asymmetric tube / electromagnetic pickup saturator.
#[derive(Debug, Clone, Copy, Default)]
pub struct AdaaAsymTube {
    inner: AdaaTanh,
    dc_x1: f32,
    dc_y1: f32,
}

impl AdaaAsymTube {
    #[inline]
    pub const fn new() -> Self {
        Self {
            inner: AdaaTanh::new(),
            dc_x1: 0.0,
            dc_y1: 0.0,
        }
    }

    #[inline]
    pub fn reset(&mut self) {
        self.inner.reset();
        self.dc_x1 = 0.0;
        self.dc_y1 = 0.0;
    }

    #[inline(always)]
    pub fn process(&mut self, x: f32, drive: f32) -> f32 {
        let d = drive.clamp(0.2, 8.0);
        let biased = x * d + 0.16 * (0.2 + 0.5 * x * x.abs());
        let raw = self.inner.process_unit(biased);
        // 1-pole DC blocker at ~12 Hz
        let y = raw - self.dc_x1 + 0.9985 * self.dc_y1;
        self.dc_x1 = raw;
        self.dc_y1 = y;
        y / fast_tanh(d).max(0.25)
    }
}
