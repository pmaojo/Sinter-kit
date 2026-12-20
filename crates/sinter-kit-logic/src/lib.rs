//! Capa de lógica del SDK: lo que ni dibuja (UI) ni suena (audio).
//!
//! - [`time`]: tempo, compás, posición musical, loop y tap tempo.
//! - [`transport`]: máquina de estados play/stop/record.
//! - [`document`]: proyecto serializable (pistas, clips, notas,
//!   automatización). Es la fuente de verdad; los documentos de editor
//!   de `sinter-kit-ui` son estado de vista/edición sobre estas unidades
//!   (beats, MIDI, velocidad 0..=1). `Note` vive aquí y la UI lo
//!   re-exporta: una sola semántica de nota en todo el SDK.
//! - [`undo`]: comandos con coalescencia de gestos.
//! - [`midi`]: mensajes, enrutado y MIDI learn como modelo.
//! - [`persist`]: guardar/cargar JSON/YAML con esquema versionado.
//! - [`note_ops`]/[`note_edit`]: edición de notas pura (split/join/
//!   quantize/legato/tiempo/transpose/fit/chance/velocity) y búsqueda.
//! - [`scales`]: catálogo de escalas del menú de escala.
//!
//! Sin dependencias de UI ni de audio en tiempo real: esta capa corre en
//! el hilo de control y se testea sin ventana ni tarjeta de sonido.

pub mod document;
pub mod midi;
pub mod note_edit;
pub mod note_ops;
pub mod persist;
pub mod scales;
pub mod sequencer;
pub mod time;
pub mod transport;
pub mod undo;

pub use document::{AutomationLane, AutomationPoint, Clip, Note, Project, Track};
pub use midi::{MidiLearn, MidiMessage, MidiRoute};
pub use note_edit::{find_notes, NoteEditOp, NoteQuery};
pub use persist::{load_json, load_yaml, save_json, save_yaml, PersistError, SCHEMA};
pub use scales::ScaleKind;
pub use sequencer::{
    euclidean, note_freq, ArpMode, Arpeggiator, ClockDivider, Scale, Step, StepSequencer,
};
pub use time::{LoopRegion, MusicalPosition, TapTempo, Tempo, TimeSignature};
pub use transport::{Transport, TransportState};
pub use undo::{Command, History};
