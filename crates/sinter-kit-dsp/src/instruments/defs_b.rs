//! Definiciones y presets propios: guitarra, batería, FM, sampler,
//! pocket y wave shaper. `ALL` es el registro completo (12).

use super::defs_a::{p, preset, DEFS_A1};
use super::defs_keys::DEFS_A2;
use super::{InstrumentDef, Preset, Surface};
use crate::devices::EffectParam;

const GUITAR_PARAMS: &[EffectParam] = &[
    p("brightness", "Brightness", 0.0, 1.0, 0.55, "", false),
    p("decay", "Decay", 0.0, 1.0, 0.7, "", false),
    p("palm_mute", "Palm Mute", 0.0, 1.0, 0.0, "", false),
    p("body", "Body", 0.0, 1.0, 0.5, "", false),
    p("tone", "Tone", 0.0, 1.0, 0.65, "", false),
    p("volume", "Volume", 0.0, 1.0, 0.8, "", false),
];
const GUITAR_PRESETS: &[Preset] = &[
    preset("Open Strings", &[]),
    preset(
        "Palm Chug",
        &[
            ("palm_mute", 0.9),
            ("brightness", 0.4),
            ("decay", 0.25),
            ("tone", 0.5),
        ],
    ),
    preset(
        "Bright Pick",
        &[("brightness", 0.9), ("tone", 0.9), ("body", 0.3)],
    ),
    preset(
        "Warm Nylon",
        &[
            ("brightness", 0.2),
            ("tone", 0.4),
            ("body", 0.8),
            ("decay", 0.55),
        ],
    ),
];

const DRUM_PARAMS: &[EffectParam] = &[
    p("kick_tune", "Kick Tune", 32.0, 90.0, 48.0, "Hz", false),
    p("kick_decay", "Kick Decay", 0.1, 1.2, 0.42, "s", false),
    p("snare_noise", "Snare Noise", 0.0, 1.0, 0.65, "", false),
    p("tone", "Tone", 0.0, 1.0, 0.6, "", false),
    p("snap", "Snap", 0.0, 1.0, 0.5, "", false),
    p("volume", "Volume", 0.0, 1.0, 0.8, "", false),
];
const DRUM_PRESETS: &[Preset] = &[
    preset("Studio Kit", &[]),
    preset(
        "Deep Club",
        &[("kick_tune", 38.0), ("kick_decay", 0.9), ("tone", 0.4)],
    ),
    preset(
        "Tight Funk",
        &[
            ("kick_tune", 58.0),
            ("kick_decay", 0.25),
            ("snap", 0.85),
            ("snare_noise", 0.8),
        ],
    ),
    preset(
        "Loose Room",
        &[
            ("kick_decay", 0.7),
            ("tone", 0.35),
            ("snap", 0.3),
            ("snare_noise", 0.45),
        ],
    ),
];

const FM_PARAMS: &[EffectParam] = &[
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
const FM_PRESETS: &[Preset] = &[
    preset("Init Stack", &[]),
    preset(
        "Glass Bell",
        &[
            ("algorithm", 2.0),
            ("index", 5.5),
            ("ratio2", 3.01),
            ("decay", 3.2),
            ("op2_level", 0.7),
            ("op3_level", 0.65),
        ],
    ),
    preset(
        "Electric Keys",
        &[
            ("algorithm", 1.0),
            ("index", 2.4),
            ("ratio2", 1.0),
            ("decay", 1.8),
            ("feedback", 0.05),
        ],
    ),
    preset(
        "Bass Growl",
        &[
            ("index", 6.5),
            ("feedback", 0.55),
            ("ratio2", 1.0),
            ("decay", 0.7),
            ("op3_level", 0.8),
        ],
    ),
    preset(
        "Metal Pad",
        &[
            ("algorithm", 3.0),
            ("index", 1.2),
            ("ratio2", 2.99),
            ("decay", 4.0),
            ("op2_level", 0.5),
            ("op4_level", 0.45),
        ],
    ),
    preset(
        "Pluck String",
        &[
            ("index", 4.2),
            ("decay", 0.55),
            ("ratio2", 2.0),
            ("feedback", 0.25),
        ],
    ),
    preset(
        "Hollow Reed",
        &[
            ("algorithm", 2.0),
            ("index", 1.8),
            ("ratio2", 3.0),
            ("op2_level", 0.6),
            ("op3_level", 0.2),
            ("decay", 2.2),
        ],
    ),
    preset(
        "Alarm Lead",
        &[
            ("index", 8.0),
            ("feedback", 0.7),
            ("ratio2", 4.0),
            ("decay", 1.0),
        ],
    ),
];

const SAMPLER_PARAMS: &[EffectParam] = &[
    p("transpose", "Transpose", -12.0, 12.0, 0.0, "st", false),
    p("cutoff", "Cutoff", 100.0, 16_000.0, 9_000.0, "Hz", true),
    p("resonance", "Resonance", 0.0, 1.0, 0.25, "", false),
    p("mode", "Mode", 0.0, 1.0, 0.0, "", false),
    p("decay", "Decay", 0.05, 3.0, 1.2, "s", true),
    p("volume", "Volume", 0.0, 1.0, 0.8, "", false),
];
const SAMPLER_PRESETS: &[Preset] = &[
    preset("Chop Loop", &[]),
    preset(
        "Gated Slices",
        &[("mode", 1.0), ("decay", 0.4), ("cutoff", 6_000.0)],
    ),
    preset(
        "Dark Pitch Down",
        &[("transpose", -5.0), ("cutoff", 2_200.0), ("resonance", 0.5)],
    ),
];

const POCKET_PARAMS: &[EffectParam] = &[
    p("wave", "Wave", 0.0, 3.0, 0.0, "", false),
    p("cutoff", "Cutoff", 80.0, 12_000.0, 2_800.0, "Hz", true),
    p("resonance", "Resonance", 0.0, 1.0, 0.3, "", false),
    p("volume", "Volume", 0.0, 1.0, 0.75, "", false),
];
const POCKET_PRESETS: &[Preset] = &[
    preset("Pocket Saw", &[]),
    preset("Pocket Square", &[("wave", 1.0), ("cutoff", 3_600.0)]),
    preset(
        "Pocket Sine",
        &[("wave", 3.0), ("cutoff", 8_000.0), ("resonance", 0.05)],
    ),
    preset(
        "Pocket Muffled",
        &[("wave", 2.0), ("cutoff", 700.0), ("resonance", 0.6)],
    ),
];

const WAVE_PARAMS: &[EffectParam] = &[
    p("wave", "Wave", 0.0, 3.0, 0.0, "", false),
    p("drive", "Drive", 0.0, 1.0, 0.45, "", false),
    p("tone", "Tone", 0.0, 1.0, 0.6, "", false),
    p("detune", "Detune", 0.0, 50.0, 9.0, "ct", false),
    p("mix", "Shape Mix", 0.0, 1.0, 0.65, "", false),
    p("volume", "Volume", 0.0, 1.0, 0.72, "", false),
];
const WAVE_PRESETS: &[Preset] = &[
    preset("Warm Fold", &[]),
    preset(
        "Hard Buzz",
        &[
            ("drive", 0.9),
            ("mix", 0.95),
            ("tone", 0.85),
            ("detune", 4.0),
        ],
    ),
    preset(
        "Soft Sine Shape",
        &[("wave", 3.0), ("drive", 0.6), ("mix", 0.8), ("tone", 0.5)],
    ),
    preset(
        "Wide Detune",
        &[("detune", 32.0), ("drive", 0.3), ("mix", 0.5)],
    ),
];

const DEFS_B: &[InstrumentDef] = &[
    InstrumentDef {
        id: "guitar",
        name: "Guitar",
        surface: Surface::Keyboard,
        params: GUITAR_PARAMS,
        presets: GUITAR_PRESETS,
    },
    InstrumentDef {
        id: "drum_synth",
        name: "Drum Synth",
        surface: Surface::Pads,
        params: DRUM_PARAMS,
        presets: DRUM_PRESETS,
    },
    InstrumentDef {
        id: "fm_synth",
        name: "FM Synth",
        surface: Surface::Keyboard,
        params: FM_PARAMS,
        presets: FM_PRESETS,
    },
    InstrumentDef {
        id: "sampler",
        name: "Sampler",
        surface: Surface::Pads,
        params: SAMPLER_PARAMS,
        presets: SAMPLER_PRESETS,
    },
    InstrumentDef {
        id: "pocket_synth",
        name: "Pocket Synth",
        surface: Surface::Pad,
        params: POCKET_PARAMS,
        presets: POCKET_PRESETS,
    },
    InstrumentDef {
        id: "wave_shaper_synth",
        name: "Wave Shaper Synth",
        surface: Surface::Pad,
        params: WAVE_PARAMS,
        presets: WAVE_PRESETS,
    },
];

/// Registro completo: las dos mitades concatenadas en tiempo de
/// compilación no es const en slices; se expone como array fijo.
pub(crate) static ALL: [InstrumentDef; 12] = [
    DEFS_A1[0], DEFS_A1[1], DEFS_A2[0], DEFS_A2[1], DEFS_A2[2], DEFS_A2[3], DEFS_B[0], DEFS_B[1],
    DEFS_B[2], DEFS_B[3], DEFS_B[4], DEFS_B[5],
];
