//! Pruebas de integración de `MultiMode`: paridad bit a bit por cara,
//! layout estable de parámetros y bancos de presets limpios.

use sinter_kit_synth_api::multimode::testing::{
    assert_face_matches_core, assert_layout_and_presets, assert_presets_are_clean,
};
use sinter_kit_synth_api::{
    EngineEvent, EngineEventKind, EngineId, FactoryPreset, ModeCore, MultiMode, ParamDescriptor,
    Parameterized, PresetBank, SynthEngine,
};

struct ToneCore {
    name: &'static str,
    harmonic: f32,
    phase: f32,
    freq: f32,
    gate: bool,
    gain: f32,
    bend: f32,
    params: Vec<ParamDescriptor>,
    presets: &'static [FactoryPreset],
}

static PRESETS_A: &[FactoryPreset] = &[
    FactoryPreset {
        name: "Soft",
        category: "Lead",
        values: &[("Gain", 0.3)],
    },
    FactoryPreset {
        name: "Loud",
        category: "Lead",
        values: &[("Gain", 0.8)],
    },
];

static PRESETS_B: &[FactoryPreset] = &[FactoryPreset {
    name: "Warm",
    category: "Pad",
    values: &[("Gain", 0.5)],
}];

impl ToneCore {
    fn new(name: &'static str, harmonic: f32, presets: &'static [FactoryPreset]) -> Self {
        Self {
            name,
            harmonic,
            phase: 0.0,
            freq: 440.0,
            gate: false,
            gain: 0.4,
            bend: 0.0,
            params: vec![ParamDescriptor::with_range("Gain", 0.0, 1.0, 0.4, "")],
            presets,
        }
    }
}

impl SynthEngine for ToneCore {
    fn name(&self) -> &str {
        self.name
    }

    fn note_on(&mut self, note: u8, _velocity: f32) {
        self.freq = 440.0 * 2.0f32.powf((f32::from(note) - 69.0) / 12.0);
        self.gate = true;
    }

    fn note_off(&mut self, _note: u8) {
        self.gate = false;
    }

    fn reset(&mut self) {
        self.phase = 0.0;
        self.gate = false;
        self.bend = 0.0;
    }

    fn active_voice_count(&self) -> usize {
        usize::from(self.gate)
    }

    fn process_block(
        &mut self,
        output_l: &mut [f32],
        output_r: &mut [f32],
        events: &[EngineEvent],
        sample_rate: f32,
    ) {
        for ev in events {
            match ev.kind {
                EngineEventKind::NoteOn { note, velocity } => self.note_on(note, velocity),
                EngineEventKind::NoteOff { note } => self.note_off(note),
                EngineEventKind::PitchBend { value } => self.bend = value,
                _ => {}
            }
        }
        if !self.gate {
            return;
        }
        let pitch = self.freq * 2.0f32.powf(self.bend * 2.0 / 12.0) * self.harmonic;
        let inc = std::f32::consts::TAU * pitch / sample_rate;
        for (l, r) in output_l.iter_mut().zip(output_r.iter_mut()) {
            let s = self.phase.sin() * self.gain;
            *l += s;
            *r += s;
            self.phase = (self.phase + inc) % std::f32::consts::TAU;
        }
    }
}

impl Parameterized for ToneCore {
    fn params(&self) -> &[ParamDescriptor] {
        &self.params
    }

    fn set_param(&mut self, idx: u16, value: f32) {
        if idx == 0 {
            self.gain = value.clamp(0.0, 1.0);
        }
    }

    fn get_param(&self, idx: u16) -> f32 {
        if idx == 0 {
            self.gain
        } else {
            0.0
        }
    }
}

impl PresetBank for ToneCore {
    fn factory_presets(&self) -> &'static [FactoryPreset] {
        self.presets
    }
}

fn make_multimode() -> MultiMode {
    MultiMode::new(
        "DualTone",
        EngineId(0),
        &["Sine", "Octave"],
        vec![
            Box::new(ToneCore::new("Sine", 1.0, PRESETS_A)),
            Box::new(ToneCore::new("Octave", 2.0, PRESETS_B)),
        ],
    )
}

#[test]
fn multimode_matches_cores_layout_and_presets() {
    let mut poly = make_multimode();
    let cores: Vec<Box<dyn ModeCore>> = vec![
        Box::new(ToneCore::new("Sine", 1.0, PRESETS_A)),
        Box::new(ToneCore::new("Octave", 2.0, PRESETS_B)),
    ];
    assert_layout_and_presets(&mut poly, &cores);

    let mut poly_a = make_multimode();
    let mut core_a = ToneCore::new("Sine", 1.0, PRESETS_A);
    assert_face_matches_core(&mut poly_a, 0, &mut core_a, None);

    let mut poly_b = make_multimode();
    let mut core_b = ToneCore::new("Octave", 2.0, PRESETS_B);
    assert_face_matches_core(&mut poly_b, 1, &mut core_b, None);

    let mut clean_a = ToneCore::new("Sine", 1.0, PRESETS_A);
    assert_presets_are_clean(&make_multimode, 0, &mut clean_a);

    // Cambiar de modo silencia la cara saliente.
    let mut switched = make_multimode();
    switched.note_on(60, 0.9);
    assert_eq!(switched.active_voice_count(), 1);
    switched.set_mode(1);
    assert_eq!(switched.active_voice_count(), 0);
}
