//! Acid Kit como instrumento exportable del SDK: mismos parámetros
//! en standalone, CLAP, VST3, web y Android.
//!
//! Edición desde el panel: el host reaplica cada parámetro cada
//! bloque, así que los controles de edición (paso, acento, slide,
//! octava, aleatorio, teclado) actúan por flanco: solo cuando el
//! valor cambia respecto al bloque anterior.

use crate::acid::AcidEngine;
use crate::presets::PRESETS;
use sinter_kit_host::{ExportableInstrument, HostEvent, HostParam, InstrumentMeta};

/// Índices de parámetro (orden de `PARAMS`).
pub mod idx {
    pub const TUNING: usize = 0;
    pub const CUTOFF: usize = 1;
    pub const RESONANCE: usize = 2;
    pub const ENV_MOD: usize = 3;
    pub const DECAY: usize = 4;
    pub const ACCENT: usize = 5;
    pub const TEMPO: usize = 6;
    pub const SWING: usize = 7;
    pub const WAVEFORM: usize = 8;
    pub const DRIVE: usize = 9;
    pub const DELAY: usize = 10;
    pub const REVERB: usize = 11;
    pub const LEVEL: usize = 12;
    pub const PLAY: usize = 13;
    pub const PATTERN: usize = 14;
    pub const BANK: usize = 15;
    pub const PRESET: usize = 16;
    pub const EDIT_STEP: usize = 17;
    pub const PIANO: usize = 18;
    pub const ACCENT_EDIT: usize = 19;
    pub const SLIDE_EDIT: usize = 20;
    pub const OCTAVE_UP: usize = 21;
    pub const OCTAVE_DOWN: usize = 22;
    pub const RANDOMIZE: usize = 23;
    pub const TRANSPOSE: usize = 24;
    /// Primer interruptor de gate de paso (16 seguidos).
    pub const STEP_GATE: usize = 25;
    pub const COUNT: usize = 41;
}

const fn norm(id: &'static str, name: &'static str, default: f32) -> HostParam {
    HostParam::normalized(id, name, default)
}

/// Instrumento exportable Acid Kit.
pub struct AcidKit {
    pub(crate) engine: AcidEngine,
    values: [f32; idx::COUNT],
    pub(crate) edit_step: usize,
}

impl Default for AcidKit {
    fn default() -> Self {
        let mut values = [0.0; idx::COUNT];
        for (i, d) in Self::PARAMS.iter().enumerate() {
            values[i] = d.default;
        }
        Self {
            engine: AcidEngine::new(),
            values,
            edit_step: 0,
        }
    }
}

impl AcidKit {
    /// Acceso al motor (tests y render offline).
    pub fn engine(&mut self) -> &mut AcidEngine {
        &mut self.engine
    }

    fn changed(&self, index: usize, value: f32) -> bool {
        (self.values[index] - value).abs() > 0.001
    }
}

impl ExportableInstrument for AcidKit {
    const META: InstrumentMeta = InstrumentMeta {
        name: "Acid Kit",
        vendor: "Sinter Kit",
        version: "0.1.0",
        url: "https://github.com/pmaojo/Sinter-kit",
        email: "",
        clap_id: "dev.sinter-kit.acid-kit",
        vst3_id: *b"SinterAcidKit001",
        description: "Bassline acid con secuenciador de 16 pasos, accent y slide",
    };

    const PARAMS: &'static [HostParam] = &[
        norm("tuning", "Tuning", 0.5),
        norm("filter.cutoff", "Cutoff", 0.62),
        norm("filter.resonance", "Resonance", 0.78),
        norm("filter.env_mod", "Env Mod", 0.65),
        norm("env.decay", "Decay", 0.42),
        norm("env.accent", "Accent", 0.7),
        HostParam::with_range("seq.tempo", "Tempo", 60.0, 240.0, 132.0, "BPM"),
        norm("seq.swing", "Swing", 0.0),
        norm("osc.waveform", "Waveform", 0.0),
        norm("fx.drive", "Drive", 0.25),
        norm("fx.delay", "Delay", 0.22),
        norm("fx.reverb", "Reverb", 0.12),
        norm("amp.level", "Level", 0.75),
        norm("seq.play", "Play", 0.0),
        HostParam::with_range("seq.pattern", "Pattern", 0.0, 7.0, 0.0, ""),
        HostParam::with_range("seq.bank", "Bank", 0.0, 3.0, 0.0, ""),
        HostParam::with_range("preset", "Preset", 0.0, 7.0, 0.0, ""),
        HostParam::with_range("edit.step", "Edit Step", 0.0, 15.0, 0.0, ""),
        norm("edit.piano", "Piano", 0.0),
        norm("edit.accent", "Accent Step", 0.0),
        norm("edit.slide", "Slide Step", 0.0),
        norm("edit.octave_up", "Octave +", 0.0),
        norm("edit.octave_down", "Octave -", 0.0),
        norm("edit.randomize", "Randomize", 0.0),
        HostParam::with_range("seq.transpose", "Transpose", -12.0, 12.0, 0.0, "st"),
        // Gates de los 16 pasos (patrón 0 por defecto).
        norm("step.0", "Step 1", 1.0),
        norm("step.1", "Step 2", 0.0),
        norm("step.2", "Step 3", 1.0),
        norm("step.3", "Step 4", 1.0),
        norm("step.4", "Step 5", 1.0),
        norm("step.5", "Step 6", 0.0),
        norm("step.6", "Step 7", 1.0),
        norm("step.7", "Step 8", 1.0),
        norm("step.8", "Step 9", 1.0),
        norm("step.9", "Step 10", 0.0),
        norm("step.10", "Step 11", 1.0),
        norm("step.11", "Step 12", 1.0),
        norm("step.12", "Step 13", 1.0),
        norm("step.13", "Step 14", 0.0),
        norm("step.14", "Step 15", 1.0),
        norm("step.15", "Step 16", 1.0),
    ];

    fn process(
        &mut self,
        _input_l: &[f32],
        _input_r: &[f32],
        output_l: &mut [f32],
        output_r: &mut [f32],
        events: &[HostEvent],
        sample_rate: f32,
    ) {
        for event in events {
            match *event {
                HostEvent::NoteOn { note, velocity, .. } => {
                    self.engine.manual_on(note, velocity > 0.85);
                }
                HostEvent::NoteOff { note, .. } => self.engine.manual_off(note),
                HostEvent::ControlChange {
                    controller: 74,
                    value,
                    ..
                } => {
                    self.engine.params.cutoff = value.clamp(0.0, 1.0);
                }
                HostEvent::ControlChange {
                    controller: 71,
                    value,
                    ..
                } => {
                    self.engine.params.resonance = value.clamp(0.0, 1.0);
                }
                _ => {}
            }
        }
        self.engine.process(output_l, output_r, sample_rate);
    }

    fn set_param(&mut self, index: usize, value: f32) {
        if index >= idx::COUNT {
            return;
        }
        let changed = self.changed(index, value);
        let p = &mut self.engine.params;
        match index {
            idx::TUNING => p.tuning = value,
            idx::CUTOFF => p.cutoff = value,
            idx::RESONANCE => p.resonance = value,
            idx::ENV_MOD => p.env_mod = value,
            idx::DECAY => p.decay = value,
            idx::ACCENT => p.accent = value,
            idx::TEMPO => p.tempo = value,
            idx::SWING => p.swing = value,
            idx::WAVEFORM => p.square = value > 0.5,
            idx::DRIVE => p.drive = value,
            idx::DELAY => p.delay_mix = value,
            idx::REVERB => p.reverb_mix = value,
            idx::LEVEL => p.level = value,
            idx::TRANSPOSE => p.transpose = value,
            idx::PLAY => self.engine.playing = value > 0.5,
            idx::PATTERN | idx::BANK => {
                if changed {
                    let bank = if index == idx::BANK {
                        value.round() as usize
                    } else {
                        self.engine.bank
                    };
                    let pat = if index == idx::PATTERN {
                        value.round() as usize
                    } else {
                        self.engine.pattern_index
                    };
                    self.engine.load_pattern(bank, pat);
                }
            }
            idx::PRESET => {
                if changed {
                    self.engine.preset = PRESETS[(value.round() as usize) % 8];
                }
            }
            idx::EDIT_STEP => self.edit_step = (value.round() as usize) % 16,
            idx::PIANO => {
                if changed {
                    // Piano de 2 octavas: valor 0..1 = nota 36..59;
                    // escribe la nota en el paso editado y la suena.
                    let note = 36 + (value.clamp(0.0, 1.0) * 23.0).round() as u8;
                    let step = &mut self.engine.pattern[self.edit_step];
                    step.note = note;
                    step.gate = true;
                    self.engine.preview_on(note);
                }
            }
            idx::ACCENT_EDIT => {
                if changed {
                    self.engine.pattern[self.edit_step].accent = value > 0.5;
                }
            }
            idx::SLIDE_EDIT => {
                if changed {
                    self.engine.pattern[self.edit_step].slide = value > 0.5;
                }
            }
            idx::OCTAVE_UP => {
                if changed {
                    let s = &mut self.engine.pattern[self.edit_step];
                    s.note = (s.note + 12).min(84);
                }
            }
            idx::OCTAVE_DOWN => {
                if changed {
                    let s = &mut self.engine.pattern[self.edit_step];
                    s.note = s.note.saturating_sub(12).max(24);
                }
            }
            idx::RANDOMIZE => {
                if changed {
                    self.engine.randomize();
                }
            }
            i if (idx::STEP_GATE..idx::STEP_GATE + 16).contains(&i) && changed => {
                self.engine.pattern[i - idx::STEP_GATE].gate = value > 0.5;
            }
            _ => {}
        }
        self.values[index] = value;
    }

    fn get_param(&self, index: usize) -> f32 {
        self.values.get(index).copied().unwrap_or(0.0)
    }

    /// Estado: patrón editado + banco/patrón/preset (los parámetros
    /// los guarda el host).
    fn save_state(&self) -> Vec<u8> {
        let mut out = vec![1u8, self.engine.bank as u8, self.engine.pattern_index as u8];
        for step in &self.engine.pattern {
            out.push(step.note);
            out.push(u8::from(step.gate) | u8::from(step.accent) << 1 | u8::from(step.slide) << 2);
        }
        out
    }

    fn load_state(&mut self, state: &[u8]) -> bool {
        if state.len() != 3 + 32 || state[0] != 1 {
            return false;
        }
        self.engine.bank = usize::from(state[1]) % 4;
        self.engine.pattern_index = usize::from(state[2]) % 8;
        for (i, step) in self.engine.pattern.iter_mut().enumerate() {
            step.note = state[3 + i * 2].clamp(24, 84);
            let flags = state[4 + i * 2];
            step.gate = flags & 1 != 0;
            step.accent = flags & 2 != 0;
            step.slide = flags & 4 != 0;
        }
        true
    }

    fn reset(&mut self) {
        self.engine.reset();
    }

    fn panel_feedback(&self, binding: &str) -> Option<(f32, f32)> {
        crate::feedback::panel_feedback(self, binding)
    }
}
