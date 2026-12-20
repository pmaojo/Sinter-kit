//! Parámetros de panel: espacio/modulación y utility, y la tabla
//! completa (espejo del registro DSP; ver `effect_panels_data`).

use super::effect_panels_data::{p, EffectPanelParam};

pub(crate) const CHORUS: &[EffectPanelParam] = &[
    p("rate", "Rate", 0.01, 10.0, 0.8, "Hz", true),
    p("depth", "Depth", 0.0, 1.0, 0.5, "", false),
    p("mix", "Mix", 0.0, 1.0, 0.35, "", false),
];
pub(crate) const PHASER_FLANGER: &[EffectPanelParam] = &[
    p("mode", "Mode", 0.0, 1.0, 0.0, "", false),
    p("rate", "Rate", 0.01, 10.0, 0.4, "Hz", true),
    p("depth", "Depth", 0.0, 1.0, 0.6, "", false),
    p("feedback", "Feedback", -0.9, 0.9, 0.4, "", false),
    p("mix", "Mix", 0.0, 1.0, 0.5, "", false),
];
pub(crate) const AUTO_PAN: &[EffectPanelParam] = &[
    p("rate", "Rate", 0.01, 20.0, 0.5, "Hz", true),
    p("depth", "Depth", 0.0, 1.0, 0.8, "", false),
    p("shape", "Shape", 0.0, 1.0, 0.0, "", false),
];
pub(crate) const VIBE: &[EffectPanelParam] = &[
    p("rate", "Rate", 0.1, 10.0, 1.2, "Hz", true),
    p("depth", "Depth", 0.0, 1.0, 0.6, "", false),
    p("mode", "Mode", 0.0, 1.0, 0.0, "", false),
    p("mix", "Mix", 0.0, 1.0, 0.7, "", false),
];
pub(crate) const WAH: &[EffectPanelParam] = &[
    p("freq", "Freq", 200.0, 4000.0, 800.0, "Hz", true),
    p("resonance", "Resonance", 0.0, 1.0, 0.7, "", false),
    p("sensitivity", "Sensitivity", 0.0, 1.0, 0.0, "", false),
    p("mix", "Mix", 0.0, 1.0, 1.0, "", false),
];
pub(crate) const FREQ_SHIFTER: &[EffectPanelParam] = &[
    p("shift", "Shift", -500.0, 500.0, 80.0, "Hz", false),
    p("mix", "Mix", 0.0, 1.0, 0.5, "", false),
    p("feedback", "Feedback", -0.9, 0.9, 0.0, "", false),
];
pub(crate) const ROTARY: &[EffectPanelParam] = &[
    p("speed", "Speed", 0.0, 1.0, 0.0, "", false),
    p("mix", "Mix", 0.0, 1.0, 0.8, "", false),
    p("drive", "Drive", 0.0, 1.0, 0.2, "", false),
    p("balance", "Balance", 0.0, 1.0, 0.5, "", false),
];
pub(crate) const STUTTER: &[EffectPanelParam] = &[
    p("slice", "Slice", 20.0, 500.0, 125.0, "ms", true),
    p("repeats", "Repeats", 1.0, 16.0, 4.0, "", false),
    p("decay", "Decay", 0.0, 1.0, 0.2, "", false),
    p("mix", "Mix", 0.0, 1.0, 0.8, "", false),
];
pub(crate) const UTILITY: &[EffectPanelParam] = &[
    p("gain", "Gain", -24.0, 24.0, 0.0, "dB", false),
    p("pan", "Pan", -1.0, 1.0, 0.0, "", false),
    p("width", "Width", 0.0, 2.0, 1.0, "", false),
    p("phase_invert", "Phase Invert", 0.0, 1.0, 0.0, "", false),
    p("mono", "Mono", 0.0, 1.0, 0.0, "", false),
];
pub(crate) const MID_SIDE: &[EffectPanelParam] = &[
    p("mid_gain", "Mid Gain", -24.0, 12.0, 0.0, "dB", false),
    p("side_gain", "Side Gain", -24.0, 12.0, 0.0, "dB", false),
    p("mono_bass", "Mono Bass", 20.0, 500.0, 100.0, "Hz", true),
    p("width", "Width", 0.0, 2.0, 1.0, "", false),
];
pub(crate) const BINAURAL: &[EffectPanelParam] = &[
    p("angle", "Angle", -90.0, 90.0, 30.0, "°", false),
    p("distance", "Distance", 0.0, 1.0, 0.3, "", false),
    p("mix", "Mix", 0.0, 1.0, 1.0, "", false),
];
