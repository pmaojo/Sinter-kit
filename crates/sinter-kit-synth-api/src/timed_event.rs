//! Eventos con marca de tiempo en muestras absolutas del reloj de audio.
//!
//! El secuenciador no puede vivir dentro del callback de audio (asigna memoria, toca
//! `HashMap`s, sesión...), pero tampoco puede depender del reloj de pared de su propio hilo:
//! si ese hilo se despierta tarde (UI cargada, CPU saturada) el tempo se desplaza. La
//! solución clásica es un *planificador con anticipación*: el hilo de control genera los
//! eventos un poco por delante (`lookahead`) de la posición que el hilo de audio publica en
//! [`AudioClock`], los marca con la muestra exacta en la que deben sonar, y el motor los
//! aplica en ese desplazamiento dentro del bloque. El tempo queda entonces anclado al reloj
//! de la tarjeta de sonido, no a la planificación del sistema operativo.

use crate::EngineEvent;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;

/// Evento de motor que debe aplicarse exactamente en la muestra `at_sample` (posición
/// absoluta del [`AudioClock`]). Si llega tarde (`at_sample` ya pasada) se aplica al inicio
/// del siguiente bloque: el evento suena tarde, pero la rejilla de tempo no se desplaza.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimedEvent {
    /// Muestra absoluta del reloj de audio en la que se aplica el evento.
    pub at_sample: u64,
    /// Época de planificación en la que se generó (ver [`AudioClock::epoch`]): el motor
    /// descarta los eventos de épocas anteriores, p.ej. notas ya planificadas tras un Stop.
    pub epoch: u32,
    /// Evento a aplicar.
    pub event: EngineEvent,
}

/// Reloj de muestras compartido entre el hilo de audio (único escritor de `position`) y el
/// planificador del transporte (único escritor de `epoch`). Solo atómicos: leerlo desde el
/// hilo de audio no bloquea ni asigna.
#[derive(Debug, Clone, Default)]
pub struct AudioClock {
    position: Arc<AtomicU64>,
    epoch: Arc<AtomicU32>,
}

impl AudioClock {
    /// Crea un reloj en la muestra 0, época 0.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Muestras ya renderizadas por el motor de audio desde que arrancó.
    #[must_use]
    pub fn position(&self) -> u64 {
        self.position.load(Ordering::Acquire)
    }

    /// Publica la posición tras renderizar un bloque. Solo debe llamarlo el hilo de audio.
    pub fn store_position(&self, samples: u64) {
        self.position.store(samples, Ordering::Release);
    }

    /// Época de planificación vigente.
    #[must_use]
    pub fn epoch(&self) -> u32 {
        self.epoch.load(Ordering::Acquire)
    }

    /// Invalida todos los eventos ya planificados (Stop, Locate, cambio de patrón inmediato).
    pub fn bump_epoch(&self) {
        self.epoch.fetch_add(1, Ordering::AcqRel);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_clones_share_position_and_epoch() {
        let a = AudioClock::new();
        let b = a.clone();
        a.store_position(4410);
        assert_eq!(b.position(), 4410);
        b.bump_epoch();
        assert_eq!(a.epoch(), 1);
    }
}
