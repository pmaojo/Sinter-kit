//! Definiciones y presets propios: poly y mono. Parámetros físicos declarados; los
//! presets solo nombran parámetros (snap sobre defectos).

use super::{InstrumentDef, Preset, Surface};
use crate::devices::EffectParam;

pub(crate) const fn p(
    id: &'static str,
    label: &'static str,
    min: f32,
    max: f32,
    default: f32,
    unit: &'static str,
    log: bool,
) -> EffectParam {
    EffectParam {
        id,
        label,
        min,
        max,
        default,
        unit,
        log,
    }
}
pub(crate) const fn preset(name: &'static str, values: &'static [(&'static str, f32)]) -> Preset {
    Preset { name, values }
}

const POLY_PARAMS: &[EffectParam] = &[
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
const POLY_PRESETS: &[Preset] = &[
    preset("Init Brass", &[]),
    preset(
        "Warm Pad",
        &[
            ("attack", 0.6),
            ("cutoff", 1_400.0),
            ("chorus", 0.7),
            ("sustain", 0.8),
            ("release", 1.6),
        ],
    ),
    preset(
        "Sync Lead",
        &[
            ("pulse_mix", 0.8),
            ("cutoff", 5_200.0),
            ("resonance", 0.6),
            ("vibrato", 0.35),
            ("chorus", 0.15),
        ],
    ),
    preset(
        "Soft Keys",
        &[
            ("pulse_mix", 0.1),
            ("cutoff", 1_800.0),
            ("decay", 1.4),
            ("sustain", 0.25),
            ("sub", 0.15),
        ],
    ),
    preset(
        "Analog Strings",
        &[
            ("attack", 0.35),
            ("cutoff", 3_200.0),
            ("chorus", 0.85),
            ("sustain", 0.85),
            ("noise", 0.02),
        ],
    ),
    preset(
        "Bass Poly",
        &[
            ("sub", 0.8),
            ("cutoff", 700.0),
            ("env_amount", 0.8),
            ("decay", 0.4),
            ("sustain", 0.4),
        ],
    ),
    preset(
        "Glass Pluck",
        &[
            ("attack", 0.002),
            ("decay", 0.5),
            ("sustain", 0.05),
            ("cutoff", 6_000.0),
            ("resonance", 0.55),
        ],
    ),
    preset(
        "Night Drive",
        &[
            ("pulse_mix", 0.55),
            ("cutoff", 1_100.0),
            ("resonance", 0.7),
            ("env_amount", 0.75),
            ("chorus", 0.5),
        ],
    ),
];

const MONO_PARAMS: &[EffectParam] = &[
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
const MONO_PRESETS: &[Preset] = &[
    preset("Init Bass", &[]),
    preset(
        "Acid Line",
        &[
            ("cutoff", 900.0),
            ("resonance", 0.85),
            ("env_amount", 0.9),
            ("decay", 0.22),
            ("glide", 0.09),
        ],
    ),
    preset(
        "Square Lead",
        &[
            ("wave", 1.0),
            ("cutoff", 3_800.0),
            ("vibrato", 0.4),
            ("sustain", 0.8),
            ("glide", 0.04),
        ],
    ),
    preset(
        "Sub Bass",
        &[
            ("wave", 2.0),
            ("sub", 0.9),
            ("cutoff", 420.0),
            ("resonance", 0.15),
        ],
    ),
    preset(
        "Funk Bass",
        &[
            ("cutoff", 1_100.0),
            ("env_amount", 0.85),
            ("decay", 0.18),
            ("sustain", 0.2),
            ("glide", 0.0),
        ],
    ),
    preset(
        "Soft Lead",
        &[
            ("wave", 2.0),
            ("cutoff", 2_600.0),
            ("vibrato", 0.3),
            ("attack", 0.03),
            ("sustain", 0.85),
        ],
    ),
    preset(
        "Growl",
        &[
            ("noise", 0.18),
            ("cutoff", 650.0),
            ("resonance", 0.75),
            ("sub", 0.65),
        ],
    ),
    preset(
        "Pocket Bass",
        &[
            ("wave", 1.0),
            ("sub", 0.25),
            ("cutoff", 1_300.0),
            ("decay", 0.3),
            ("sustain", 0.3),
        ],
    ),
];

pub(crate) const DEFS_A1: &[InstrumentDef; 2] = &[
    InstrumentDef {
        id: "poly_synth",
        name: "Poly Synth",
        surface: Surface::Keyboard,
        params: POLY_PARAMS,
        presets: POLY_PRESETS,
    },
    InstrumentDef {
        id: "mono_synth",
        name: "Mono Synth",
        surface: Surface::Keyboard,
        params: MONO_PARAMS,
        presets: MONO_PRESETS,
    },
];
