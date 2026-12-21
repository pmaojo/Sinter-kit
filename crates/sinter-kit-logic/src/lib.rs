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
//! - [`midi`]/[`midi_fx`]: mensajes, enrutado, MIDI learn y cadena de efectos MIDI.
//! - [`persist`]: guardar/cargar JSON/YAML con esquema versionado.
//! - [`note_ops`]/[`note_edit`]: edición de notas pura (split/join/
//!   quantize/legato/tiempo/transpose/fit/chance/velocity) y búsqueda.
//! - [`scales`]/[`harmony`]: escalas, acordes, armonizador diatónico y progresiones.
//! - [`sequencer`]/[`sequencer_adv`]: pasos, arpegiador, polimetría y condiciones.
//! - [`automation`]: reproducción y grabación `Read`/`Touch`/`Latch`/`Write`.
//! - [`arrange`]: arreglo compilado y marcadores *warp*.
//! - [`session`]: vista de sesión (pistas × escenas) con lanzamiento cuantizado.
//! - [`sample_edit`]: recorte, normalización, *fades*, DC y *slicing* de muestras.
//!
//! Sin dependencias de UI ni de audio en tiempo real: esta capa corre en
//! el hilo de control y se testea sin ventana ni tarjeta de sonido.

pub mod arrange;
pub mod automation;
pub mod document;
pub mod harmony;
pub mod midi;
pub mod midi_fx;
pub mod note_edit;
pub mod note_ops;
pub mod persist;
pub mod sample_edit;
pub mod scales;
pub mod sequencer;
pub mod sequencer_adv;
pub mod session;
pub mod time;
pub mod transport;
pub mod undo;

pub use arrange::{warp_beat_to_sample, CompiledArrangement, CompiledNoteEvent, WarpMarker};
pub use automation::{AutomationMode, AutomationPlayer, AutomationValue};
pub use document::{AutomationLane, AutomationPoint, Clip, Note, Project, Track};
pub use harmony::{
    diatonic_chord, harmonize, parse_roman, progression, voice_lead, Chord, ChordQuality,
};
pub use midi::{MidiLearn, MidiMessage, MidiRoute};
pub use midi_fx::{
    ChordFx, Echo, FxNote, MidiFx, MidiFxChain, NoteRepeat, ScaleQuantize, Transpose,
    VelocityDynamics,
};
pub use note_edit::{find_notes, NoteEditOp, NoteQuery};
pub use persist::{load_json, load_yaml, save_json, save_yaml, PersistError, SCHEMA};
pub use sample_edit::{
    apply_gain, fade_in, fade_out, nearest_zero_crossing, normalize, remove_dc, reverse,
    slice_equal, trim, trim_silence, SampleRegion,
};
pub use scales::ScaleKind;
pub use sequencer::{
    euclidean, note_freq, ArpMode, Arpeggiator, ClockDivider, Scale, Step, StepSequencer,
};
pub use sequencer_adv::{
    ConditionalStep, PolymeterSequencer, PolymeterTrack, StepCondition, TrackTrigger,
};
pub use session::{LaunchQuantize, SessionEvent, SessionGrid, SlotState};
pub use time::{LoopRegion, MusicalPosition, TapTempo, Tempo, TimeSignature};
pub use transport::{Transport, TransportState};
pub use undo::{Command, History};
