//! Tabla declarativa de instrumentos para paneles. Espejo de
//! `sinter-kit-dsp::instruments` (la UI no depende del DSP en
//! runtime); un test cruzado con dev-dependency vigila que ids,
//! parámetros, rangos, superficie y presets no se desincronicen.

use crate::effect_panels_data::{p, EffectPanelParam};

/// Instrumento declarable como panel.
#[derive(Debug, Clone, Copy)]
pub struct InstrumentPanelDef {
    pub id: &'static str,
    pub name: &'static str,
    /// keyboard | pads | pad
    pub surface: &'static str,
    pub params: &'static [EffectPanelParam],
    pub presets: &'static [&'static str],
}

const POLY_SYNTH_PARAMS_UI: &[EffectPanelParam] = &[
    p("pulse_mix", "Pulse", 0.0, 1.0, 0.35, "", false),
    p("sub", "Sub", 0.0, 1.0, 0.3, "", false),
    p("noise", "Noise", 0.0, 1.0, 0.05, "", false),
    p("cutoff", "Cutoff", 80.0, 12_000.0, 2_400.0, "Hz", true),
    p("resonance", "Resonance", 0.0, 1.0, 0.35, "", false),
    p("env_amount", "Env Amt", 0.0, 1.0, 0.5, "", false),
    p("attack", "Attack", 0.001, 2.0, 0.01, "s", true),
    p("decay", "Decay", 0.05, 4.0, 0.8, "s", true),
    p("sustain", "Sustain", 0.0, 1.0, 0.55, "", false),
    p("release", "Release", 0.02, 4.0, 0.5, "s", true),
    p("vibrato", "Vibrato", 0.0, 1.0, 0.15, "", false),
    p("chorus", "Chorus", 0.0, 1.0, 0.4, "", false),
    p("volume", "Volume", 0.0, 1.0, 0.7, "", false),
];
const MONO_SYNTH_PARAMS_UI: &[EffectPanelParam] = &[
    p("wave", "Wave", 0.0, 2.0, 0.0, "", false),
    p("sub", "Sub", 0.0, 1.0, 0.4, "", false),
    p("noise", "Noise", 0.0, 1.0, 0.03, "", false),
    p("cutoff", "Cutoff", 60.0, 12_000.0, 1_600.0, "Hz", true),
    p("resonance", "Resonance", 0.0, 1.0, 0.55, "", false),
    p("env_amount", "Env Amt", 0.0, 1.0, 0.65, "", false),
    p("glide", "Glide", 0.0, 0.6, 0.06, "s", false),
    p("attack", "Attack", 0.001, 1.0, 0.004, "s", true),
    p("decay", "Decay", 0.03, 3.0, 0.45, "s", true),
    p("sustain", "Sustain", 0.0, 1.0, 0.45, "", false),
    p("vibrato", "Vibrato", 0.0, 1.0, 0.1, "", false),
    p("volume", "Volume", 0.0, 1.0, 0.75, "", false),
];
const ELECTRIC_PIANO_PARAMS_UI: &[EffectPanelParam] = &[
    p("bark", "Bark", 0.0, 1.0, 0.5, "", false),
    p("bell", "Bell", 0.0, 1.0, 0.45, "", false),
    p("drive", "Drive", 0.0, 1.0, 0.25, "", false),
    p("tremolo_rate", "Trem Rate", 0.5, 10.0, 4.5, "Hz", false),
    p("tremolo_depth", "Tremolo", 0.0, 1.0, 0.35, "", false),
    p("decay", "Decay", 0.4, 6.0, 2.8, "s", true),
    p("tone", "Tone", 0.0, 1.0, 0.6, "", false),
    p("volume", "Volume", 0.0, 1.0, 0.75, "", false),
];
const ORGAN_PARAMS_UI: &[EffectPanelParam] = &[
    p("drawbar1", "16'", 0.0, 1.0, 0.75, "", false),
    p("drawbar2", "5 1/3'", 0.0, 1.0, 0.35, "", false),
    p("drawbar3", "8'", 0.0, 1.0, 0.9, "", false),
    p("drawbar4", "4'", 0.0, 1.0, 0.65, "", false),
    p("drawbar5", "2 2/3'", 0.0, 1.0, 0.25, "", false),
    p("drawbar6", "2'", 0.0, 1.0, 0.4, "", false),
    p("drawbar7", "1 3/5'", 0.0, 1.0, 0.0, "", false),
    p("drawbar8", "1 1/3'", 0.0, 1.0, 0.15, "", false),
    p("drawbar9", "1'", 0.0, 1.0, 0.2, "", false),
    p("percussion", "Percussion", 0.0, 1.0, 0.4, "", false),
    p("click", "Key Click", 0.0, 1.0, 0.3, "", false),
    p("drive", "Drive", 0.0, 1.0, 0.2, "", false),
    p("rotary", "Rotary", 0.0, 2.0, 1.0, "", false),
    p("volume", "Volume", 0.0, 1.0, 0.7, "", false),
];
const STRING_MACHINE_PARAMS_UI: &[EffectPanelParam] = &[
    p("violin", "Violin", 0.0, 1.0, 0.8, "", false),
    p("viola", "Viola", 0.0, 1.0, 0.6, "", false),
    p("cello", "Cello", 0.0, 1.0, 0.5, "", false),
    p("bass", "Bass", 0.0, 1.0, 0.35, "", false),
    p("brightness", "Brightness", 0.0, 1.0, 0.55, "", false),
    p("attack", "Bow", 0.01, 2.5, 0.45, "s", true),
    p("ensemble", "Ensemble", 0.0, 1.0, 0.7, "", false),
    p("volume", "Volume", 0.0, 1.0, 0.7, "", false),
];
const TAPE_KEYS_PARAMS_UI: &[EffectPanelParam] = &[
    p("flutes", "Flutes", 0.0, 1.0, 0.75, "", false),
    p("strings", "Strings", 0.0, 1.0, 0.55, "", false),
    p("choir", "Choir", 0.0, 1.0, 0.4, "", false),
    p("speed", "Tape Speed", 0.5, 2.0, 1.0, "x", false),
    p("wow", "Wow", 0.0, 1.0, 0.3, "", false),
    p("flutter", "Flutter", 0.0, 1.0, 0.2, "", false),
    p("tone", "Tone", 0.0, 1.0, 0.55, "", false),
    p("volume", "Volume", 0.0, 1.0, 0.72, "", false),
];
const GUITAR_PARAMS_UI: &[EffectPanelParam] = &[
    p("brightness", "Brightness", 0.0, 1.0, 0.55, "", false),
    p("decay", "Decay", 0.0, 1.0, 0.7, "", false),
    p("palm_mute", "Palm Mute", 0.0, 1.0, 0.0, "", false),
    p("body", "Body", 0.0, 1.0, 0.5, "", false),
    p("tone", "Tone", 0.0, 1.0, 0.65, "", false),
    p("volume", "Volume", 0.0, 1.0, 0.8, "", false),
];
const DRUM_SYNTH_PARAMS_UI: &[EffectPanelParam] = &[
    p("kick_tune", "Kick Tune", 32.0, 90.0, 48.0, "Hz", false),
    p("kick_decay", "Kick Decay", 0.1, 1.2, 0.42, "s", false),
    p("snare_noise", "Snare Noise", 0.0, 1.0, 0.65, "", false),
    p("tone", "Tone", 0.0, 1.0, 0.6, "", false),
    p("snap", "Snap", 0.0, 1.0, 0.5, "", false),
    p("volume", "Volume", 0.0, 1.0, 0.8, "", false),
];
const FM_SYNTH_PARAMS_UI: &[EffectPanelParam] = &[
    p("algorithm", "Algorithm", 0.0, 3.0, 0.0, "", false),
    p("index", "Index", 0.0, 12.0, 3.2, "", false),
    p("feedback", "Feedback", 0.0, 1.0, 0.15, "", false),
    p("op2_level", "Op2 Level", 0.0, 1.0, 0.8, "", false),
    p("op3_level", "Op3 Level", 0.0, 1.0, 0.5, "", false),
    p("op4_level", "Op4 Level", 0.0, 1.0, 0.3, "", false),
    p("ratio2", "Ratio 2", 0.5, 8.0, 2.0, "", false),
    p("decay", "Decay", 0.1, 5.0, 1.2, "s", true),
    p("volume", "Volume", 0.0, 1.0, 0.72, "", false),
];
const SAMPLER_PARAMS_UI: &[EffectPanelParam] = &[
    p("transpose", "Transpose", -12.0, 12.0, 0.0, "st", false),
    p("cutoff", "Cutoff", 100.0, 16_000.0, 9_000.0, "Hz", true),
    p("resonance", "Resonance", 0.0, 1.0, 0.25, "", false),
    p("mode", "Mode", 0.0, 1.0, 0.0, "", false),
    p("decay", "Decay", 0.05, 3.0, 1.2, "s", true),
    p("volume", "Volume", 0.0, 1.0, 0.8, "", false),
];
const POCKET_SYNTH_PARAMS_UI: &[EffectPanelParam] = &[
    p("wave", "Wave", 0.0, 3.0, 0.0, "", false),
    p("cutoff", "Cutoff", 80.0, 12_000.0, 2_800.0, "Hz", true),
    p("resonance", "Resonance", 0.0, 1.0, 0.3, "", false),
    p("volume", "Volume", 0.0, 1.0, 0.75, "", false),
];
const WAVE_SHAPER_SYNTH_PARAMS_UI: &[EffectPanelParam] = &[
    p("wave", "Wave", 0.0, 3.0, 0.0, "", false),
    p("drive", "Drive", 0.0, 1.0, 0.45, "", false),
    p("tone", "Tone", 0.0, 1.0, 0.6, "", false),
    p("detune", "Detune", 0.0, 50.0, 9.0, "ct", false),
    p("mix", "Shape Mix", 0.0, 1.0, 0.65, "", false),
    p("volume", "Volume", 0.0, 1.0, 0.72, "", false),
];

pub static INSTRUMENT_PANELS: &[InstrumentPanelDef] = &[
    InstrumentPanelDef {
        id: "poly_synth",
        name: "Poly Synth",
        surface: "keyboard",
        params: POLY_SYNTH_PARAMS_UI,
        presets: &[
            "Init Brass",
            "Warm Pad",
            "Sync Lead",
            "Soft Keys",
            "Analog Strings",
            "Bass Poly",
            "Glass Pluck",
            "Night Drive",
        ],
    },
    InstrumentPanelDef {
        id: "mono_synth",
        name: "Mono Synth",
        surface: "keyboard",
        params: MONO_SYNTH_PARAMS_UI,
        presets: &[
            "Init Bass",
            "Acid Line",
            "Square Lead",
            "Sub Bass",
            "Funk Bass",
            "Soft Lead",
            "Growl",
            "Pocket Bass",
        ],
    },
    InstrumentPanelDef {
        id: "electric_piano",
        name: "Electric Piano",
        surface: "keyboard",
        params: ELECTRIC_PIANO_PARAMS_UI,
        presets: &["Stage Tine", "Mellow Suitcase", "Barking Amp", "Bell Keys"],
    },
    InstrumentPanelDef {
        id: "organ",
        name: "Organ",
        surface: "keyboard",
        params: ORGAN_PARAMS_UI,
        presets: &[
            "Full Gospel",
            "Jazz Trio",
            "Rock Screamer",
            "Soft Chapel",
            "Percussive Funk",
            "All Stops",
        ],
    },
    InstrumentPanelDef {
        id: "string_machine",
        name: "String Machine",
        surface: "keyboard",
        params: STRING_MACHINE_PARAMS_UI,
        presets: &[
            "Full Ensemble",
            "Disco Strings",
            "Dark Cello",
            "High Violins",
            "Slow Bow",
            "Synth Choir Pad",
        ],
    },
    InstrumentPanelDef {
        id: "tape_keys",
        name: "Tape Keys",
        surface: "keyboard",
        params: TAPE_KEYS_PARAMS_UI,
        presets: &["Three Tracks", "Flutes Solo", "Choir Tape", "Worn Tape"],
    },
    InstrumentPanelDef {
        id: "guitar",
        name: "Guitar",
        surface: "keyboard",
        params: GUITAR_PARAMS_UI,
        presets: &["Open Strings", "Palm Chug", "Bright Pick", "Warm Nylon"],
    },
    InstrumentPanelDef {
        id: "drum_synth",
        name: "Drum Synth",
        surface: "pads",
        params: DRUM_SYNTH_PARAMS_UI,
        presets: &["Studio Kit", "Deep Club", "Tight Funk", "Loose Room"],
    },
    InstrumentPanelDef {
        id: "fm_synth",
        name: "FM Synth",
        surface: "keyboard",
        params: FM_SYNTH_PARAMS_UI,
        presets: &[
            "Init Stack",
            "Glass Bell",
            "Electric Keys",
            "Bass Growl",
            "Metal Pad",
            "Pluck String",
            "Hollow Reed",
            "Alarm Lead",
        ],
    },
    InstrumentPanelDef {
        id: "sampler",
        name: "Sampler",
        surface: "pads",
        params: SAMPLER_PARAMS_UI,
        presets: &["Chop Loop", "Gated Slices", "Dark Pitch Down"],
    },
    InstrumentPanelDef {
        id: "pocket_synth",
        name: "Pocket Synth",
        surface: "pad",
        params: POCKET_SYNTH_PARAMS_UI,
        presets: &[
            "Pocket Saw",
            "Pocket Square",
            "Pocket Sine",
            "Pocket Muffled",
        ],
    },
    InstrumentPanelDef {
        id: "wave_shaper_synth",
        name: "Wave Shaper Synth",
        surface: "pad",
        params: WAVE_SHAPER_SYNTH_PARAMS_UI,
        presets: &["Warm Fold", "Hard Buzz", "Soft Sine Shape", "Wide Detune"],
    },
];
