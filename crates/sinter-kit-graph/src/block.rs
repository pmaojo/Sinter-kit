//! Bloques DSP de un nodo del grafo: enum cerrado sobre los bloques de
//! `sinter-kit-dsp`/`synth-api`, sin asignar en `process` (todo el estado
//! nace en `new`/`prepare`). Lo que no es un bloque del SDK entra como
//! nodo externo registrado por la aplicación ([`ExternalNode`]): así un
//! adaptador NAM vive fuera y el grafo no depende de `sinter-kit-nam`.

use sinter_kit_dsp::Wave;
use sinter_kit_synth_api::LfoWaveform;

use crate::graph::{GraphError, Node, NodeKind};

/// Nodo procesado por código de la aplicación (p. ej. NAM): recibe la
/// suma de entradas estéreo in-place y los valores de sus parámetros
/// declarados, en orden de declaración. Contrato RT: `process` no debe
/// asignar, bloquear ni hacer E/S; eso se prepara en `prepare`.
pub trait ExternalNode: Send {
    fn prepare(&mut self, _sample_rate: f32, _max_block_size: usize) {}
    fn process(&mut self, left: &mut [f32], right: &mut [f32], params: &[f32], sample_rate: f32);
    fn note_on(&mut self, _note: u8, _velocity: f32) {}
    fn note_off(&mut self, _note: u8) {}
    fn reset(&mut self) {}
    fn active(&self) -> bool {
        false
    }
}

/// Parámetro de un bloque: nombre, defecto y rango físico de clamp.
#[derive(Debug, Clone, Copy)]
pub struct ParamSpec {
    pub name: &'static str,
    pub default: f32,
    pub min: f32,
    pub max: f32,
}

const fn spec(name: &'static str, default: f32, min: f32, max: f32) -> ParamSpec {
    ParamSpec {
        name,
        default,
        min,
        max,
    }
}

const OSC: &[ParamSpec] = &[
    spec("freq", 440.0, 20.0, 12_000.0),
    spec("wave", 1.0, 0.0, 3.0), // 0 seno, 1 sierra, 2 cuadrada, 3 triangular
    spec("level", 0.5, 0.0, 2.0),
    spec("pulse_width", 0.5, 0.05, 0.95),
];
const SYNTH: &[ParamSpec] = &[
    spec("cutoff", 1_800.0, 40.0, 16_000.0),
    spec("resonance", 0.35, 0.0, 0.98),
    spec("wave", 1.0, 0.0, 3.0),
    spec("level", 0.7, 0.0, 2.0),
    spec("attack", 0.005, 0.000_5, 2.0),
    spec("decay", 0.25, 0.001, 4.0),
    spec("sustain", 0.6, 0.0, 1.0),
    spec("release", 0.2, 0.001, 4.0),
];
const FILTER: &[ParamSpec] = &[
    spec("cutoff", 1_200.0, 40.0, 16_000.0),
    spec("resonance", 0.3, 0.0, 0.98),
    spec("level", 1.0, 0.0, 2.0),
];
const VCA: &[ParamSpec] = &[spec("gain", 0.8, 0.0, 2.0)];
const ENV: &[ParamSpec] = &[
    spec("attack", 0.005, 0.000_5, 2.0),
    spec("decay", 0.25, 0.001, 4.0),
    spec("sustain", 0.6, 0.0, 1.0),
    spec("release", 0.2, 0.001, 4.0),
    spec("level", 1.0, 0.0, 2.0),
];
const LFO: &[ParamSpec] = &[
    spec("rate", 5.0, 0.01, 40.0),
    spec("depth", 0.5, 0.0, 1.0),
    spec("wave", 0.0, 0.0, 3.0),
];
const DELAY: &[ParamSpec] = &[
    spec("time", 0.375, 0.01, 2.0),
    spec("feedback", 0.35, 0.0, 0.95),
    spec("mix", 0.25, 0.0, 1.0),
    spec("damping", 0.3, 0.0, 0.95),
];
const REVERB: &[ParamSpec] = &[
    spec("size", 0.7, 0.0, 1.0),
    spec("damping", 0.4, 0.0, 0.95),
    spec("mix", 0.25, 0.0, 1.0),
];
const DRIVE: &[ParamSpec] = &[
    spec("drive", 2.0, 0.1, 12.0),
    spec("level", 1.0, 0.0, 2.0),
    spec("oversample", 2.0, 0.0, 8.0), // 0 off, 2, 4, 8
];
const NOISE: &[ParamSpec] = &[spec("level", 0.3, 0.0, 2.0), spec("pink", 0.0, 0.0, 1.0)];
const GAIN: &[ParamSpec] = &[spec("level", 1.0, 0.0, 2.0)];
const CHORUS: &[ParamSpec] = &[
    spec("rate", 0.8, 0.01, 10.0),
    spec("depth", 0.5, 0.0, 1.0),
    spec("mix", 0.35, 0.0, 1.0),
];
const COMP: &[ParamSpec] = &[
    spec("threshold", -18.0, -60.0, 0.0),
    spec("ratio", 4.0, 1.0, 20.0),
    spec("makeup", 0.0, 0.0, 24.0),
];

/// Qué bloque ejecuta un nodo, resuelto desde `engine`/`kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    Osc,
    Synth,
    Filter,
    Vca,
    Env,
    Lfo,
    Delay,
    Reverb,
    Drive,
    Noise,
    Gain,
    Chorus,
    Compressor,
    Output,
    External,
}

impl BlockKind {
    pub fn specs(self) -> &'static [ParamSpec] {
        match self {
            Self::Osc => OSC,
            Self::Synth => SYNTH,
            Self::Filter => FILTER,
            Self::Vca => VCA,
            Self::Env => ENV,
            Self::Lfo => LFO,
            Self::Delay => DELAY,
            Self::Reverb => REVERB,
            Self::Drive => DRIVE,
            Self::Noise => NOISE,
            Self::Gain | Self::Output => GAIN,
            Self::Chorus => CHORUS,
            Self::Compressor => COMP,
            Self::External => &[],
        }
    }
}

/// Resuelve el bloque de un nodo; `external` son los nombres registrados.
pub fn resolve(node: &Node, external: &[String]) -> Result<BlockKind, GraphError> {
    let Some(engine) = node.engine.as_deref() else {
        return match node.kind {
            NodeKind::Instrument => Ok(BlockKind::Osc),
            NodeKind::Mixer => Ok(BlockKind::Gain),
            NodeKind::Output => Ok(BlockKind::Output),
            NodeKind::Effect => Err(GraphError(format!(
                "nodo '{}': un effect debe declarar engine (filter|drive|delay|reverb|…)",
                node.id
            ))),
        };
    };
    Ok(match engine {
        "osc" | "oscillator" => BlockKind::Osc,
        "synth" | "basic_synth" => BlockKind::Synth,
        "filter" => BlockKind::Filter,
        "vca" => BlockKind::Vca,
        "env" | "adsr" | "envelope" => BlockKind::Env,
        "lfo" => BlockKind::Lfo,
        "delay" => BlockKind::Delay,
        "reverb" | "verb" => BlockKind::Reverb,
        "drive" | "saturator" => BlockKind::Drive,
        "noise" => BlockKind::Noise,
        "gain" | "mixer" => BlockKind::Gain,
        "chorus" => BlockKind::Chorus,
        "compressor" | "comp" => BlockKind::Compressor,
        "output" | "master" => BlockKind::Output,
        name if external.iter().any(|n| n == name) => BlockKind::External,
        name => {
            return Err(GraphError(format!(
                "nodo '{}': engine desconocido '{name}' (bloques: osc synth filter vca env lfo delay reverb drive noise gain chorus compressor; o registra un nodo externo con ese nombre)",
                node.id
            )))
        }
    })
}

pub(super) fn wave(v: f32) -> Wave {
    match v.round() as i32 {
        0 => Wave::Sine,
        2 => Wave::Square,
        3 => Wave::Triangle,
        _ => Wave::Saw,
    }
}
pub(super) fn lfo_wave(v: f32) -> LfoWaveform {
    match v.round() as i32 {
        1 => LfoWaveform::Triangle,
        2 => LfoWaveform::Sawtooth,
        3 => LfoWaveform::Square,
        _ => LfoWaveform::Sine,
    }
}
mod process;

pub use process::Block;
