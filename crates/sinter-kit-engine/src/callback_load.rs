//! Medición de carga del callback de audio (DSP load) y recuento de overruns.
//!
//! [`CallbackLoad::record`] solo hace aritmética y escrituras atómicas
//! `Relaxed`: sin bloqueos, sin asignaciones, sin E/S.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// Carga expresada en milésimas del presupuesto (1000 = 100 % del presupuesto).
pub type Permille = u32;

/// Contadores compartidos entre el hilo de audio (escritor único) y la UI.
#[derive(Debug, Default)]
pub struct CallbackLoad {
    callbacks: AtomicU64,
    overruns: AtomicU64,
    last: AtomicU32,
    peak: AtomicU32,
}

/// Cronómetro RAII de un callback de audio; registra su duración al salir de ámbito.
pub struct LoadTimer<'a> {
    load: &'a CallbackLoad,
    start: Instant,
    frames: usize,
    sample_rate: u32,
}

impl<'a> LoadTimer<'a> {
    #[inline]
    #[must_use]
    pub fn start(load: &'a CallbackLoad, frames: usize, sample_rate: u32) -> Self {
        Self {
            load,
            start: Instant::now(),
            frames,
            sample_rate,
        }
    }
}

impl Drop for LoadTimer<'_> {
    #[inline]
    fn drop(&mut self) {
        self.load
            .record(self.start.elapsed(), self.frames, self.sample_rate);
    }
}

/// Instantánea de los contadores para mostrar en la interfaz o telemetría.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadSnapshot {
    pub callbacks: u64,
    /// Callbacks que superaron su presupuesto (≥ 1000 ‰).
    pub overruns: u64,
    pub last_permille: Permille,
    /// Máximo desde el último [`CallbackLoad::reset_peak`].
    pub peak_permille: Permille,
}

impl CallbackLoad {
    /// Registra un callback que renderizó `frames` muestras en `elapsed`.
    #[inline]
    pub fn record(&self, elapsed: Duration, frames: usize, sample_rate: u32) {
        if frames == 0 || sample_rate == 0 {
            return;
        }
        let used_ns = elapsed.as_nanos();
        let permille = used_ns * u128::from(sample_rate) / (frames as u128 * 1_000_000);
        let permille = permille.min(u128::from(u32::MAX)) as u32;
        self.callbacks.fetch_add(1, Ordering::Relaxed);
        if permille >= 1000 {
            self.overruns.fetch_add(1, Ordering::Relaxed);
        }
        self.last.store(permille, Ordering::Relaxed);
        if permille > self.peak.load(Ordering::Relaxed) {
            self.peak.store(permille, Ordering::Relaxed);
        }
    }

    #[must_use]
    pub fn snapshot(&self) -> LoadSnapshot {
        LoadSnapshot {
            callbacks: self.callbacks.load(Ordering::Relaxed),
            overruns: self.overruns.load(Ordering::Relaxed),
            last_permille: self.last.load(Ordering::Relaxed),
            peak_permille: self.peak.load(Ordering::Relaxed),
        }
    }

    /// Reinicia el pico (p. ej. tras leerlo en la UI).
    pub fn reset_peak(&self) {
        self.peak.store(0, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_budget_and_overruns() {
        let load = CallbackLoad::default();
        // 480 frames @ 48 kHz = 10 ms de presupuesto; 5 ms usados = 500 ‰.
        load.record(Duration::from_millis(5), 480, 48_000);
        let s = load.snapshot();
        assert_eq!(s.last_permille, 500);
        assert_eq!(s.peak_permille, 500);
        assert_eq!(s.overruns, 0);

        load.record(Duration::from_millis(12), 480, 48_000);
        let s2 = load.snapshot();
        assert_eq!(s2.overruns, 1);
        assert_eq!(s2.peak_permille, 1200);
        load.reset_peak();
        assert_eq!(load.snapshot().peak_permille, 0);
    }
}
