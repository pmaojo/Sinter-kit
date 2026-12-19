//! Núcleo RT del contrato de motor: solo lo que todo motor debe cumplir.
//!
//! Parámetros, presets, envíos extra, entrada de audio y carga de muestras
//! son capacidades opcionales en [`super::capabilities`]; un motor simple no
//! implementa métodos que no usa.

use crate::event::EngineEvent;

/// Contrato fundamental de un motor de síntesis o generación de audio.
///
/// En las funciones invocadas durante el renderizado están prohibidas las
/// asignaciones dinámicas, los bloqueos, la E/S y las syscalls bloqueantes.
pub trait SynthEngine: Send {
    /// Prepara el motor para la frecuencia de muestreo y bloque máximo dados.
    /// Aquí se preasigna todo lo que `process_block` necesitará.
    fn prepare(&mut self, _sample_rate: f32, _max_block_size: usize) {}

    /// Procesa un bloque sumando su señal a `output_l`/`output_r` (`+=`,
    /// nunca sobrescribir), para permitir mezclas en cascada.
    fn process_block(
        &mut self,
        output_l: &mut [f32],
        output_r: &mut [f32],
        events: &[EngineEvent],
        sample_rate: f32,
    );

    /// Activa una nota con velocidad normalizada 0.0..=1.0.
    fn note_on(&mut self, note: u8, velocity: f32);

    /// Libera una nota, iniciando la fase de release.
    fn note_off(&mut self, note: u8);

    /// Reinicia el estado interno y silencia todas las voces.
    fn reset(&mut self);

    /// Voces actualmente activas (sonando o en release).
    fn active_voice_count(&self) -> usize {
        0
    }

    /// Contador atómico de voces que la interfaz lee sin bloquear.
    fn voice_meter(&self) -> Option<std::sync::Arc<crate::voice_meter::VoiceMeter>> {
        None
    }

    /// Muestras de retardo que introduce el motor (plugins externos).
    fn latency_samples(&self) -> usize {
        0
    }

    /// Nombre legible del motor.
    fn name(&self) -> &str;
}
