//! Tipos de frontera compartidos por cualquier frontend de un runtime de audio.
//!
//! Este crate no conoce ventanas, audio I/O ni Tauri. El runtime es el único
//! propietario del estado musical; los frontends intercambian estos mensajes.

use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: u16 = 1;

/// Comandos de performance en vivo que cualquier frontend envía al runtime.
///
/// El frontend transporta intenciones con índices numéricos neutrales; el
/// runtime decide el motor, la cuantización y el disparo real. Es `Copy`
/// (POD, sin asignaciones) porque viaja por un canal SPSC lock-free.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PerformanceCommand {
    /// Nota on con destino opaco y gate automático opcional:
    /// si `release_after_ms > 0`, el runtime emite el NoteOff transcurrido ese tiempo.
    NoteOn {
        /// Destino opaco elegido por el host (índice de motor registrado).
        program_id: u8,
        /// Nota MIDI (0..127).
        note: u8,
        /// Velocidad normalizada (0.0..1.0).
        velocity: f32,
        /// Milisegundos hasta el auto-release (0 = sin auto-release).
        release_after_ms: u32,
    },
    /// Nota melódica off (cancela también cualquier auto-release pendiente).
    NoteOff {
        /// Destino opaco elegido por el host.
        program_id: u8,
        /// Nota MIDI (0..127).
        note: u8,
    },
    /// Disparo de percusión con velocidad normalizada. El comando transporta la
    /// nota MIDI cruda; su resolución es responsabilidad del runtime.
    TriggerDrum {
        /// Nota MIDI cruda.
        note: u8,
        /// Velocidad normalizada (0.0..1.0).
        velocity: f32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TransportTelemetry {
    pub bar: u32,
    pub beat: u32,
    pub tick: u32,
    pub is_playing: bool,
    pub bpm: f32,
}

impl Default for TransportTelemetry {
    fn default() -> Self {
        Self {
            bar: 0,
            beat: 0,
            tick: 0,
            is_playing: false,
            bpm: 120.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepValue {
    Off,
    On { note: u8, velocity: u8 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RuntimeCommand {
    Play,
    Pause,
    Stop,
    SetBpm(f32),
    SetStep {
        pattern: usize,
        track: usize,
        step: usize,
        value: StepValue,
    },
    ClearStep {
        pattern: usize,
        track: usize,
        step: usize,
    },
    LoadPattern(usize),
    CopyPart {
        source: usize,
        destination: usize,
    },
    ClearPartPattern {
        part: usize,
    },
    SetPatternLengthAndScale {
        pattern: usize,
        length: usize,
        scale: u8,
    },
    SetSongStep {
        song: usize,
        index: usize,
        pattern: usize,
    },
    GetSnapshot,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RuntimeEvent {
    Telemetry(TransportTelemetry),
    StepTriggered { track: usize, step: usize },
    PatternChanged { pattern: usize },
    Snapshot(RuntimeSnapshot),
    CommandRejected { message: String },
}

/// Estado de un paso individual dentro de una pista, tal como lo vería cualquier UI que
/// solo observa la sesión (sin mutarla).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepSnapshot {
    pub active: bool,
    pub note: u8,
    pub velocity: f32,
}

/// Estado observable de una pista (metadatos + grid de pasos del patrón activo).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrackSnapshot {
    pub index: usize,
    pub name: String,
    pub program_id: usize,
    pub is_muted: bool,
    pub is_soloed: bool,
    pub active_pattern: usize,
    pub steps: Vec<StepSnapshot>,
}

/// Fotografía serializable del estado observable de una sesión.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RuntimeSnapshot {
    /// Incrementa en cada publicación; permite a un cliente detectar snapshots perdidos.
    pub revision: u64,
    pub transport: TransportTelemetry,
    pub selected_track: usize,
    pub sequence_idx: usize,
    pub pattern_names: Vec<String>,
    pub tracks: Vec<TrackSnapshot>,
    /// Pasos activos (sumando todas las pistas) de cada patrón del banco, en el mismo orden que
    /// `pattern_names`: dice qué patrones tienen contenido y cuáles están libres.
    #[serde(default)]
    pub pattern_active_steps: Vec<usize>,
    /// Song Mode activo: el arreglo manda y los cambios de patrón encolados no se aplican.
    #[serde(default)]
    pub song_mode: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn performance_command_is_copy_pod() {
        let cmd = PerformanceCommand::NoteOn {
            program_id: 7,
            note: 60,
            velocity: 0.5,
            release_after_ms: 0,
        };
        let copy = cmd;
        assert_eq!(cmd, copy);
    }

    #[test]
    fn telemetry_defaults_to_stopped_120_bpm() {
        let telemetry = TransportTelemetry::default();
        assert!(!telemetry.is_playing);
        assert_eq!(telemetry.bpm, 120.0);
    }
}
