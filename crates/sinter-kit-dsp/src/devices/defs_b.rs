//! Parámetros declarados: distorsión, espacio/modulación y utility.

use super::defs_a::p;
use super::EffectParam;

pub static OVERDRIVE: &[EffectParam] = &[
    p!("drive", "Drive", 0.0, 1.0, 0.5, ""),
    p!("tone", "Tone", 0.0, 1.0, 0.6, ""),
    p!("level", "Level", 0.0, 2.0, 1.0, ""),
    p!("mix", "Mix", 0.0, 1.0, 1.0, ""),
];
pub static SATURATOR: &[EffectParam] = &[
    p!("drive", "Drive", 0.1, 12.0, 2.0, ""),
    p!("level", "Level", 0.0, 2.0, 1.0, ""),
    p!("mix", "Mix", 0.0, 1.0, 1.0, ""),
];
pub static DISTORTION: &[EffectParam] = &[
    p!("drive", "Drive", 0.0, 1.0, 0.6, ""),
    p!("tone", "Tone", 0.0, 1.0, 0.5, ""),
    p!("level", "Level", 0.0, 2.0, 0.8, ""),
    p!("mix", "Mix", 0.0, 1.0, 1.0, ""),
];
pub static REDUX: &[EffectParam] = &[
    p!("bits", "Bits", 1.0, 16.0, 8.0, "bit"),
    p!("rate_div", "Rate Div", 1.0, 64.0, 8.0, ""),
    p!("mix", "Mix", 0.0, 1.0, 1.0, ""),
];
pub static LOFI: &[EffectParam] = &[
    p!(log "cutoff", "Cutoff", 500.0, 12000.0, 3500.0, "Hz"),
    p!("noise", "Noise", 0.0, 1.0, 0.15, ""),
    p!("wow", "Wow", 0.0, 1.0, 0.3, ""),
    p!("bits", "Bits", 4.0, 16.0, 12.0, "bit"),
    p!("mix", "Mix", 0.0, 1.0, 1.0, ""),
];
pub static DELAY: &[EffectParam] = &[
    p!(log "time", "Time", 0.01, 2.0, 0.375, "s"),
    p!("feedback", "Feedback", 0.0, 0.95, 0.35, ""),
    p!("mix", "Mix", 0.0, 1.0, 0.25, ""),
    p!("damping", "Damping", 0.0, 0.95, 0.3, ""),
];
pub static REVERB: &[EffectParam] = &[
    p!("size", "Size", 0.0, 1.0, 0.7, ""),
    p!("damping", "Damping", 0.0, 0.95, 0.4, ""),
    p!("mix", "Mix", 0.0, 1.0, 0.25, ""),
];
pub static CHORUS: &[EffectParam] = &[
    p!(log "rate", "Rate", 0.01, 10.0, 0.8, "Hz"),
    p!("depth", "Depth", 0.0, 1.0, 0.5, ""),
    p!("mix", "Mix", 0.0, 1.0, 0.35, ""),
];
pub static PHASER_FLANGER: &[EffectParam] = &[
    p!("mode", "Mode", 0.0, 1.0, 0.0, ""),
    p!(log "rate", "Rate", 0.01, 10.0, 0.4, "Hz"),
    p!("depth", "Depth", 0.0, 1.0, 0.6, ""),
    p!("feedback", "Feedback", -0.9, 0.9, 0.4, ""),
    p!("mix", "Mix", 0.0, 1.0, 0.5, ""),
];
pub static AUTO_PAN: &[EffectParam] = &[
    p!(log "rate", "Rate", 0.01, 20.0, 0.5, "Hz"),
    p!("depth", "Depth", 0.0, 1.0, 0.8, ""),
    p!("shape", "Shape", 0.0, 1.0, 0.0, ""),
];
pub static VIBE: &[EffectParam] = &[
    p!(log "rate", "Rate", 0.1, 10.0, 1.2, "Hz"),
    p!("depth", "Depth", 0.0, 1.0, 0.6, ""),
    p!("mode", "Mode", 0.0, 1.0, 0.0, ""),
    p!("mix", "Mix", 0.0, 1.0, 0.7, ""),
];
pub static WAH: &[EffectParam] = &[
    p!(log "freq", "Freq", 200.0, 4000.0, 800.0, "Hz"),
    p!("resonance", "Resonance", 0.0, 1.0, 0.7, ""),
    p!("sensitivity", "Sensitivity", 0.0, 1.0, 0.0, ""),
    p!("mix", "Mix", 0.0, 1.0, 1.0, ""),
];
pub static FREQ_SHIFTER: &[EffectParam] = &[
    p!("shift", "Shift", -500.0, 500.0, 80.0, "Hz"),
    p!("mix", "Mix", 0.0, 1.0, 0.5, ""),
    p!("feedback", "Feedback", -0.9, 0.9, 0.0, ""),
];
pub static ROTARY: &[EffectParam] = &[
    p!("speed", "Speed", 0.0, 1.0, 0.0, ""),
    p!("mix", "Mix", 0.0, 1.0, 0.8, ""),
    p!("drive", "Drive", 0.0, 1.0, 0.2, ""),
    p!("balance", "Balance", 0.0, 1.0, 0.5, ""),
];
pub static STUTTER: &[EffectParam] = &[
    p!(log "slice", "Slice", 20.0, 500.0, 125.0, "ms"),
    p!("repeats", "Repeats", 1.0, 16.0, 4.0, ""),
    p!("decay", "Decay", 0.0, 1.0, 0.2, ""),
    p!("mix", "Mix", 0.0, 1.0, 0.8, ""),
];
pub static UTILITY: &[EffectParam] = &[
    p!("gain", "Gain", -24.0, 24.0, 0.0, "dB"),
    p!("pan", "Pan", -1.0, 1.0, 0.0, ""),
    p!("width", "Width", 0.0, 2.0, 1.0, ""),
    p!("phase_invert", "Phase Invert", 0.0, 1.0, 0.0, ""),
    p!("mono", "Mono", 0.0, 1.0, 0.0, ""),
];
pub static MID_SIDE: &[EffectParam] = &[
    p!("mid_gain", "Mid Gain", -24.0, 12.0, 0.0, "dB"),
    p!("side_gain", "Side Gain", -24.0, 12.0, 0.0, "dB"),
    p!(log "mono_bass", "Mono Bass", 20.0, 500.0, 100.0, "Hz"),
    p!("width", "Width", 0.0, 2.0, 1.0, ""),
];
pub static BINAURAL: &[EffectParam] = &[
    p!("angle", "Angle", -90.0, 90.0, 30.0, "°"),
    p!("distance", "Distance", 0.0, 1.0, 0.3, ""),
    p!("mix", "Mix", 0.0, 1.0, 1.0, ""),
];
