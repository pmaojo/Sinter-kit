//! Telemetría atómica de voces activas: el hilo de audio publica el número de voces con un
//! store `Relaxed` (sin bloqueo ni asignación) y la interfaz lo lee desde otro hilo.

use std::sync::atomic::{AtomicU32, Ordering};

/// Contador compartido de voces activas de un motor (audio -> interfaz).
#[derive(Debug, Default)]
pub struct VoiceMeter {
    active: AtomicU32,
}

impl VoiceMeter {
    /// Contador a cero.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            active: AtomicU32::new(0),
        }
    }

    /// Publica el número de voces activas (hilo de audio; libre de bloqueos).
    #[inline]
    pub fn publish(&self, count: usize) {
        self.active
            .store(u32::try_from(count).unwrap_or(u32::MAX), Ordering::Relaxed);
    }

    /// Último valor publicado (hilo de interfaz).
    #[inline]
    #[must_use]
    pub fn load(&self) -> usize {
        self.active.load(Ordering::Relaxed) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn publishes_across_threads() {
        let meter = Arc::new(VoiceMeter::new());
        assert_eq!(meter.load(), 0);
        let m = Arc::clone(&meter);
        std::thread::spawn(move || m.publish(5)).join().unwrap();
        assert_eq!(meter.load(), 5);
    }
}
