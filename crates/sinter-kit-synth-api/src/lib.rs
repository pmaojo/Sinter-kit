//! # sinter-kit-synth-api
//!
//! Crate fundacional del ecosistema `Sinter Kit`. Define los contratos, tipos y abstracciones
//! compartidas por todos los motores DSP, el mezclador y la interfaz gráfica.
//!
//! ## Características Principales
//! - **Portabilidad `std` / `no_std + libm`:** Por defecto habilita la feature `std` (incluyendo
//!   utilidades de host, medición y gestión de voces con `Vec`). Con `--no-default-features`,
//!   compila en `no_std` sin `alloc` apoyándose únicamente en `libm` para matemática `f32`.
//! - **Seguridad en Tiempo Real:** Tipos y estructuras diseñadas para garantizar cero asignaciones
//!   en el heap y cero primitivas de bloqueo durante el procesamiento de bloques de audio.
//! - **Libre de Código Inseguro:** `#![forbid(unsafe_code)]` garantizado en todo el crate.
//!
//! ## Módulos
//! - [`event`]: Eventos genéricos (`EngineEvent`, destino opaco `EngineId`).
//! - [`atomic_f32`]: Parámetro flotante atómico libre de bloqueos (`AtomicF32`).
//! - [`engine`]: Trait `SynthEngine`, descriptores de parámetros y arnés de pruebas de conformidad.
//! - [`voice`]: Gestor polifónico de voces con choke groups y robo de voz más antigua.
//! - [`envelope`]: Generador de envolvente ADSR reutilizable (`Envelope`, `EnvelopeParams`).
//! - [`lfo`]: LFO libre reutilizable para vibrato/trémolo/modulación de filtro (`Lfo`).
//! - [`pitch_envelope`]: envolvente de tono bipolar por voz (`PitchEnvelope`, `fast_exp2`).
//! - [`smoother`]: suavizado de parámetros de un polo anti zipper noise (`ParamSmoother`).
//! - [`mod_matrix`]: Matriz de modulación fuente→destino de capacidad fija (`ModMatrix`).
//!
//! ## Ejemplo de Implementación de un `SynthEngine`
//! ```
//! use sinter_kit_synth_api::{debug_assert_stereo_pair, EngineEvent, SynthEngine, VoiceManager};
//!
//! pub struct SimpleSineSynth {
//!     voice_manager: VoiceManager,
//!     sample_rate: f32,
//! }
//!
//! impl SimpleSineSynth {
//!     pub fn new() -> Self {
//!         Self {
//!             voice_manager: VoiceManager::new(8),
//!             sample_rate: 44100.0,
//!         }
//!     }
//! }
//!
//! impl SynthEngine for SimpleSineSynth {
//!     fn prepare(&mut self, sample_rate: f32, _max_block_size: usize) {
//!         self.sample_rate = sample_rate;
//!     }
//!
//!     fn process_block(
//!         &mut self,
//!         output_l: &mut [f32],
//!         output_r: &mut [f32],
//!         events: &[EngineEvent],
//!         sample_rate: f32,
//!     ) {
//!         debug_assert_stereo_pair(output_l, output_r);
//!
//!         for event in events {
//!             if let (Some(note), Some(vel)) = (event.note(), event.velocity()) {
//!                 if event.is_note_on() {
//!                     self.note_on(note, vel);
//!                 } else if event.is_note_off() {
//!                     self.note_off(note);
//!                 }
//!             }
//!         }
//!
//!         let dt = 1.0 / sample_rate;
//!         for (i, (out_l, out_r)) in output_l.iter_mut().zip(output_r.iter_mut()).enumerate() {
//!             for voice in self.voice_manager.voices_mut() {
//!                 if voice.is_sounding() {
//!                     let freq = 440.0 * 2.0_f32.powf((voice.note as f32 - 69.0) / 12.0);
//!                     let sample = (voice.playback_position as f32 * std::f32::consts::TAU).sin() * voice.velocity * 0.2;
//!                     *out_l += sample;
//!                     *out_r += sample;
//!                     voice.playback_position += (freq * dt) as f64;
//!                 }
//!             }
//!         }
//!     }
//!
//!     fn note_on(&mut self, note: u8, velocity: f32) {
//!         self.voice_manager.allocate(note, velocity, 0);
//!     }
//!
//!     fn note_off(&mut self, note: u8) {
//!         self.voice_manager.release_note(note);
//!     }
//!
//!     fn reset(&mut self) {
//!         self.voice_manager.kill_all();
//!     }
//!
//!     fn active_voice_count(&self) -> usize {
//!         self.voice_manager.active_count()
//!     }
//!
//!     fn name(&self) -> &str {
//!         "SimpleSineSynth"
//!     }
//! }
//! ```

#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
#![deny(missing_docs, missing_debug_implementations)]
#![warn(clippy::missing_const_for_fn, clippy::must_use_candidate)]

pub mod atomic_f32;
pub mod delay_line;
pub mod engine;
pub mod envelope;
pub mod event;
#[cfg(feature = "std")]
pub mod golden;
pub mod lfo;
pub(crate) mod math;
#[cfg(feature = "std")]
pub mod measure;
pub mod mod_matrix;
#[cfg(feature = "std")]
pub mod multimode;
#[cfg(feature = "std")]
pub mod pad_sends;
#[cfg(feature = "std")]
pub mod pitch;
pub mod pitch_envelope;
#[cfg(feature = "std")]
pub mod prepared_sample_state;
#[cfg(feature = "std")]
pub mod presetgen;
#[cfg(feature = "std")]
pub mod sample_command;
pub mod smoother;
pub mod tempo_sync;
#[cfg(feature = "std")]
pub mod timed_event;
pub mod tuning;
pub mod voice;
#[cfg(feature = "std")]
pub mod voice_meter;
pub mod voice_mode;

// Re-exportaciones de conveniencia en la raíz del crate
pub use atomic_f32::AtomicF32;
pub use delay_line::read_interpolated;
pub use engine::{debug_assert_stereo_pair, AudioInstrument, ParamDescriptor, StereoFrame};
#[cfg(feature = "std")]
pub use engine::{
    testing, AudioInput, ExtraSends, FactoryPreset, Parameterized, PresetBank, SampleHost,
    SynthEngine, SynthEngineAdapter,
};
pub use envelope::{Envelope, EnvelopeCurve, EnvelopeParams, EnvelopeStage};
pub use event::{EngineEvent, EngineEventKind, EngineId};
#[cfg(feature = "std")]
pub use golden::{assert_golden, assert_golden_cases, digests, fingerprint, render_engine};
pub use lfo::{ExtendedLfoWaveform, Lfo, LfoTriggerMode, LfoWaveform, PolyLfo};
pub use mod_matrix::{
    rebuild_user_matrix, user_mod_source, ModMatrix, ModRoute, ModSource, UserModSlot,
    USER_MOD_SLOTS, USER_MOD_SOURCE_LABELS,
};
#[cfg(feature = "std")]
pub use multimode::{ModeCore, MultiMode};
pub use pitch_envelope::{clamp_osc_freq, fast_exp2, PitchEnvelope, MAX_PITCH_ENV_SEMITONES};
#[cfg(feature = "std")]
pub use prepared_sample_state::{ActiveSampleState, PreparedSampleState};
#[cfg(feature = "std")]
pub use sample_command::SampleLoadCommand;
pub use smoother::ParamSmoother;
#[cfg(feature = "std")]
pub use timed_event::{AudioClock, TimedEvent};
#[cfg(feature = "std")]
pub use tuning::{host_transport, set_host_transport, HostTransport};
pub use tuning::{
    master_bpm, master_tune_hz, midi_to_freq, set_master_bpm, set_master_tune_hz,
    DEFAULT_MASTER_BPM, DEFAULT_MASTER_TUNE_HZ,
};
#[cfg(feature = "std")]
pub use voice::VoiceManager;
pub use voice::{Voice, VoiceState};
#[cfg(feature = "std")]
pub use voice_meter::VoiceMeter;
pub use voice_mode::{
    retriggers, GroupRelease, NoteStack, Portamento, PortamentoMode, UnisonSpread, VoiceMode,
    MAX_UNISON_VOICES,
};

/// Aplica la sensibilidad a la velocidad de un motor: `sens = 1` deja la velocidad intacta y
/// `sens = 0` convierte toda nota en velocidad máxima (respuesta plana, como un órgano).
#[must_use]
pub fn velocity_response(velocity: f32, sens: f32) -> f32 {
    1.0 - sens.clamp(0.0, 1.0) * (1.0 - velocity.clamp(0.0, 1.0))
}
