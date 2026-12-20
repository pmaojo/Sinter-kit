//! Instrumentos del kit (familia audio-ui): registro declarativo
//! (parámetros físicos, presets propios, superficie teclado/pads) +
//! constructor [`create_instrument`]. Implementación propia sobre las
//! voces existentes (`SynthVoice`/`Oscillator`, `FmVoice`,
//! `DrumSynth`, `KarplusString`, chorus, ladder);
//! las voces que faltaban (órgano de drawbars, piano eléctrico,
//! cuerdas, cinta, guitarra con palm mute, kit extendido, sampler
//! por slices) viven en los submódulos. `process` no asigna: todo el
//! estado nace en el constructor.

mod defs_a;
mod defs_b;
mod defs_keys;
mod voices_ensemble;
mod voices_fm_sampler;
mod voices_keys;
mod voices_misc;
mod voices_small;
mod voices_sub;

use crate::devices::EffectParam;
use voices_ensemble::{StringSynth, TapeSynth};
use voices_fm_sampler::{FmSynth, SamplerSynth};
use voices_keys::{EpSynth, OrganSynth};
use voices_misc::{DrumKit, GuitarSynth};
use voices_small::{MonoSynth, PocketSynth, WaveShaperSynth};
use voices_sub::PolySynth;

/// Máximo de parámetros por instrumento (órgano: 9 drawbars + 5).
pub const MAX_INST_PARAMS: usize = 16;

/// Superficie de interpretación que dibuja el panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Keyboard,
    /// Rejilla de pads (batería, sampler).
    Pads,
    /// Un pad que dispara la nota (pocket, wave shaper).
    Pad,
}

/// Preset propio: valores por id de parámetro sobre los defectos.
#[derive(Debug, Clone, Copy)]
pub struct Preset {
    pub name: &'static str,
    pub values: &'static [(&'static str, f32)],
}

/// Definición declarativa de un instrumento del registro.
#[derive(Debug, Clone, Copy)]
pub struct InstrumentDef {
    pub id: &'static str,
    pub name: &'static str,
    pub surface: Surface,
    pub params: &'static [EffectParam],
    pub presets: &'static [Preset],
}
impl InstrumentDef {
    #[must_use]
    pub fn param_index(&self, id: &str) -> Option<usize> {
        self.params.iter().position(|p| p.id == id)
    }
}

/// Los 12 instrumentos registrados.
#[must_use]
pub fn instrument_registry() -> &'static [InstrumentDef] {
    &defs_b::ALL
}

/// Busca una definición por id (`"poly_synth"`, `"organ"`…).
#[must_use]
pub fn instrument_def(id: &str) -> Option<&'static InstrumentDef> {
    instrument_registry().iter().find(|d| d.id == id)
}

pub(crate) trait Synth {
    fn note_on(&mut self, note: u8, velocity: f32, sample_rate: f32);
    fn note_off(&mut self, note: u8);
    fn pad(&mut self, index: usize, velocity: f32, sample_rate: f32) {
        self.note_on(48 + (index % 24) as u8, velocity, sample_rate);
    }
    fn set(&mut self, id: &str, value: f32);
    fn process(&mut self, sample_rate: f32) -> (f32, f32);
}

enum State {
    Poly(Box<PolySynth>),
    Mono(Box<MonoSynth>),
    Ep(Box<EpSynth>),
    Organ(Box<OrganSynth>),
    Strings(Box<StringSynth>),
    Tape(Box<TapeSynth>),
    Guitar(Box<GuitarSynth>),
    Drums(Box<DrumKit>),
    Fm(Box<FmSynth>),
    Sampler(Box<SamplerSynth>),
    Pocket(Box<PocketSynth>),
    WaveShaper(Box<WaveShaperSynth>),
}
impl State {
    fn synth(&mut self) -> &mut dyn Synth {
        match self {
            Self::Poly(s) => &mut **s,
            Self::Mono(s) => &mut **s,
            Self::Ep(s) => &mut **s,
            Self::Organ(s) => &mut **s,
            Self::Strings(s) => &mut **s,
            Self::Tape(s) => &mut **s,
            Self::Guitar(s) => &mut **s,
            Self::Drums(s) => &mut **s,
            Self::Fm(s) => &mut **s,
            Self::Sampler(s) => &mut **s,
            Self::Pocket(s) => &mut **s,
            Self::WaveShaper(s) => &mut **s,
        }
    }
}

/// Un instrumento instanciado: definición + valores + voces.
pub struct Instrument {
    def: &'static InstrumentDef,
    values: [f32; MAX_INST_PARAMS],
    state: State,
    sample_rate: f32,
}

/// Constructor para grafo/host: `None` si el id no está registrado.
#[must_use]
pub fn create_instrument(id: &str, sample_rate: f32) -> Option<Instrument> {
    let def = instrument_def(id)?;
    let sr = sample_rate.max(8_000.0);
    let state = match id {
        "poly_synth" => State::Poly(Box::default()),
        "mono_synth" => State::Mono(Box::default()),
        "electric_piano" => State::Ep(Box::default()),
        "organ" => State::Organ(Box::default()),
        "string_machine" => State::Strings(Box::new(StringSynth::new(sr))),
        "tape_keys" => State::Tape(Box::default()),
        "guitar" => State::Guitar(Box::default()),
        "drum_synth" => State::Drums(Box::default()),
        "fm_synth" => State::Fm(Box::default()),
        "sampler" => State::Sampler(Box::new(SamplerSynth::new(sr))),
        "pocket_synth" => State::Pocket(Box::default()),
        "wave_shaper_synth" => State::WaveShaper(Box::default()),
        _ => return None,
    };
    let mut inst = Instrument {
        def,
        values: [0.0; MAX_INST_PARAMS],
        state,
        sample_rate: sr,
    };
    inst.reset_params();
    Some(inst)
}

impl Instrument {
    #[must_use]
    pub fn def(&self) -> &'static InstrumentDef {
        self.def
    }
    /// Valor actual de un parámetro por id.
    #[must_use]
    pub fn param(&self, id: &str) -> Option<f32> {
        self.def.param_index(id).map(|i| self.values[i])
    }
    /// Fija un parámetro (recortado a su rango); `false` si no existe.
    pub fn set_param(&mut self, id: &str, value: f32) -> bool {
        let Some(i) = self.def.param_index(id) else {
            return false;
        };
        let p = &self.def.params[i];
        let v = value.clamp(p.min, p.max);
        self.values[i] = v;
        self.state.synth().set(id, v);
        true
    }
    /// Vuelve a los defectos declarados (snap, sin rampa).
    pub fn reset_params(&mut self) {
        for p in self.def.params {
            self.set_param(p.id, p.default);
        }
    }
    /// Aplica un preset propio: defectos + valores del preset.
    pub fn apply_preset(&mut self, index: usize) -> bool {
        let Some(preset) = self.def.presets.get(index) else {
            return false;
        };
        self.reset_params();
        for (id, value) in preset.values {
            self.set_param(id, *value);
        }
        true
    }
    pub fn note_on(&mut self, note: u8, velocity: f32) {
        let sr = self.sample_rate;
        self.state
            .synth()
            .note_on(note, velocity.clamp(0.0, 1.0), sr);
    }
    pub fn note_off(&mut self, note: u8) {
        self.state.synth().note_off(note);
    }
    /// Pad i (batería/sampler; en el resto dispara una nota).
    pub fn trigger_pad(&mut self, index: usize, velocity: f32) {
        let sr = self.sample_rate;
        self.state.synth().pad(index, velocity.clamp(0.0, 1.0), sr);
    }
    /// Una muestra estéreo; no asigna.
    pub fn process(&mut self) -> (f32, f32) {
        let sr = self.sample_rate;
        let (l, r) = self.state.synth().process(sr);
        (l.clamp(-1.2, 1.2), r.clamp(-1.2, 1.2))
    }
}

/// Frecuencia de una nota MIDI (A4 = 69 = 440 Hz).
#[must_use]
pub(crate) fn midi_freq(note: u8) -> f32 {
    440.0 * libm::exp2f((f32::from(note) - 69.0) / 12.0)
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
