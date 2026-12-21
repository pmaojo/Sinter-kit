//! Medidor de nivel estéreo acumulativo, sin bloqueos, para vúmetros de UI.
//!
//! El hilo de audio acumula cada bloque (`accumulate`) y la UI recoge toda la
//! ventana acumulada desde su última lectura (`take`), sin perder transitorios.

use sinter_kit_synth_api::AtomicF32;
use std::sync::atomic::{AtomicU32, Ordering};

/// Lectura acumulada desde el último `take`. Valores lineales (`1.0` = 0 dBFS).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LevelReading {
    pub peak_l: f32,
    pub peak_r: f32,
    pub rms_l: f32,
    pub rms_r: f32,
    /// Total acumulado de muestras ≥ 1.0 (contador monótono).
    pub overs: u32,
}

/// Medidor estéreo atómico pensado para un escritor (audio) y un lector (UI).
#[derive(Debug, Default)]
pub struct LevelMeter {
    peak_l: AtomicU32,
    peak_r: AtomicU32,
    sum_sq_l: AtomicF32,
    sum_sq_r: AtomicF32,
    frames: AtomicU32,
    overs: AtomicU32,
}

/// Estadísticas de un bloque estéreo calculadas en el hilo de audio.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BlockLevel {
    pub peak_l: f32,
    pub peak_r: f32,
    pub sum_sq_l: f32,
    pub sum_sq_r: f32,
    pub frames: u32,
    pub overs: u32,
}

impl BlockLevel {
    /// Mide un bloque estéreo aplicando ganancias `gain_l`/`gain_r` sin tocar el búfer.
    #[inline]
    #[must_use]
    pub fn measure(left: &[f32], right: &[f32], gain_l: f32, gain_r: f32) -> Self {
        let frames = left.len().min(right.len());
        let (peak_l, sum_sq_l, overs_l) = side(&left[..frames], gain_l.abs());
        let (peak_r, sum_sq_r, overs_r) = side(&right[..frames], gain_r.abs());
        Self {
            peak_l,
            peak_r,
            sum_sq_l,
            sum_sq_r,
            frames: frames as u32,
            overs: overs_l + overs_r,
        }
    }
}

#[inline(always)]
fn side(buf: &[f32], gain: f32) -> (f32, f32, u32) {
    let mut peak = 0.0_f32;
    let mut sum_sq = 0.0_f32;
    let mut overs = 0_u32;
    for &s in buf {
        let m = (s * gain).abs();
        if m > peak {
            peak = m;
        }
        sum_sq += m * m;
        if m >= 1.0 {
            overs += 1;
        }
    }
    (peak, sum_sq, overs)
}

#[inline(always)]
fn finite_non_neg(x: f32) -> f32 {
    if x.is_finite() {
        x.max(0.0)
    } else {
        0.0
    }
}

impl LevelMeter {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Hilo de audio: acumula un bloque de forma lock-free y sin asignar.
    #[inline]
    pub fn accumulate(&self, block: BlockLevel) {
        self.peak_l
            .fetch_max(finite_non_neg(block.peak_l).to_bits(), Ordering::Relaxed);
        self.peak_r
            .fetch_max(finite_non_neg(block.peak_r).to_bits(), Ordering::Relaxed);
        self.sum_sq_l
            .fetch_add(finite_non_neg(block.sum_sq_l), Ordering::Relaxed);
        self.sum_sq_r
            .fetch_add(finite_non_neg(block.sum_sq_r), Ordering::Relaxed);
        self.frames.fetch_add(block.frames, Ordering::Relaxed);
        if block.overs > 0 {
            self.overs.fetch_add(block.overs, Ordering::Relaxed);
        }
    }

    /// Hilo de UI: recoge lo acumulado y reinicia la ventana (salvo `overs`).
    #[must_use]
    pub fn take(&self) -> LevelReading {
        let peak_l = f32::from_bits(self.peak_l.swap(0, Ordering::Relaxed));
        let peak_r = f32::from_bits(self.peak_r.swap(0, Ordering::Relaxed));
        let sum_sq_l = self.sum_sq_l.swap(0.0);
        let sum_sq_r = self.sum_sq_r.swap(0.0);
        let frames = self.frames.swap(0, Ordering::Relaxed);
        let overs = self.overs.load(Ordering::Relaxed);
        let (rms_l, rms_r) = if frames > 0 {
            let n = frames as f32;
            (
                (sum_sq_l / n).max(0.0).sqrt(),
                (sum_sq_r / n).max(0.0).sqrt(),
            )
        } else {
            (0.0, 0.0)
        };
        LevelReading {
            peak_l,
            peak_r,
            rms_l,
            rms_r,
            overs,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accumulates_peaks_rms_and_overs() {
        let meter = LevelMeter::new();
        let l = [0.5_f32; 4];
        let r = [1.2_f32, 0.0, 0.0, 0.0];
        meter.accumulate(BlockLevel::measure(&l, &r, 1.0, 1.0));
        let reading = meter.take();
        assert!((reading.peak_l - 0.5).abs() < 1e-6);
        assert!((reading.peak_r - 1.2).abs() < 1e-6);
        assert!((reading.rms_l - 0.5).abs() < 1e-6);
        assert_eq!(reading.overs, 1);

        let empty = meter.take();
        assert_eq!(empty.peak_l, 0.0);
        assert_eq!(empty.overs, 1);
    }
}
