//! Tabla declarativa de dispositivos de efecto para paneles.
//! Espejo de `sinter-kit-dsp::devices` (la UI no depende del DSP
//! en runtime); un test cruzado con dev-dependency vigila que
//! ids, parámetros y rangos no se desincronicen.

/// Parámetro de panel: id, etiqueta, rango, defecto, unidad, log.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectPanelParam {
    pub id: &'static str,
    pub label: &'static str,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub unit: &'static str,
    pub log: bool,
}

/// Dispositivo declarable como panel.
#[derive(Debug, Clone, Copy)]
pub struct EffectPanelDef {
    pub id: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    /// transfer | response | echoes | modulation | stereo
    pub plot: &'static str,
    pub params: &'static [EffectPanelParam],
}

pub(crate) const fn p(
    id: &'static str,
    label: &'static str,
    min: f32,
    max: f32,
    default: f32,
    unit: &'static str,
    log: bool,
) -> EffectPanelParam {
    EffectPanelParam {
        id,
        label,
        min,
        max,
        default,
        unit,
        log,
    }
}

pub(crate) const COMPRESSOR: &[EffectPanelParam] = &[
    p("threshold", "Threshold", -60.0, 0.0, -18.0, "dB", false),
    p("ratio", "Ratio", 1.0, 20.0, 4.0, ":1", false),
    p("attack", "Attack", 0.1, 100.0, 5.0, "ms", true),
    p("release", "Release", 10.0, 1000.0, 120.0, "ms", true),
    p("makeup", "Makeup", 0.0, 24.0, 0.0, "dB", false),
    p("mix", "Mix", 0.0, 1.0, 1.0, "", false),
];
pub(crate) const MULTIBAND: &[EffectPanelParam] = &[
    p("low_xover", "Low Xover", 60.0, 500.0, 200.0, "Hz", true),
    p(
        "high_xover",
        "High Xover",
        1000.0,
        8000.0,
        3000.0,
        "Hz",
        true,
    ),
    p("threshold", "Threshold", -60.0, 0.0, -20.0, "dB", false),
    p("ratio", "Ratio", 1.0, 20.0, 3.0, ":1", false),
    p("attack", "Attack", 0.1, 100.0, 5.0, "ms", true),
    p("release", "Release", 10.0, 1000.0, 150.0, "ms", true),
    p("makeup", "Makeup", 0.0, 24.0, 0.0, "dB", false),
    p("mix", "Mix", 0.0, 1.0, 1.0, "", false),
];
pub(crate) const LIMITER: &[EffectPanelParam] = &[
    p("input_gain", "Input Gain", 0.0, 24.0, 6.0, "dB", false),
    p("ceiling", "Ceiling", -12.0, 0.0, -1.0, "dB", false),
    p("release", "Release", 10.0, 500.0, 80.0, "ms", true),
];
pub(crate) const GATE: &[EffectPanelParam] = &[
    p("threshold", "Threshold", -70.0, 0.0, -40.0, "dB", false),
    p("range", "Range", 0.0, 80.0, 60.0, "dB", false),
    p("attack", "Attack", 0.1, 50.0, 1.0, "ms", true),
    p("hold", "Hold", 0.0, 500.0, 50.0, "ms", true),
    p("release", "Release", 10.0, 1000.0, 150.0, "ms", true),
];
pub(crate) const EXPANDER: &[EffectPanelParam] = &[
    p("threshold", "Threshold", -60.0, 0.0, -30.0, "dB", false),
    p("ratio", "Ratio", 1.0, 8.0, 2.0, ":1", false),
    p("attack", "Attack", 0.1, 100.0, 5.0, "ms", true),
    p("release", "Release", 10.0, 1000.0, 150.0, "ms", true),
    p("range", "Range", 0.0, 60.0, 40.0, "dB", false),
];
pub(crate) const DUCKER: &[EffectPanelParam] = &[
    p("threshold", "Threshold", -60.0, 0.0, -24.0, "dB", false),
    p("amount", "Amount", 0.0, 24.0, 12.0, "dB", false),
    p("attack", "Attack", 0.1, 100.0, 5.0, "ms", true),
    p("release", "Release", 10.0, 1000.0, 200.0, "ms", true),
];
pub(crate) const COMPANDER: &[EffectPanelParam] = &[
    p("threshold", "Threshold", -60.0, 0.0, -24.0, "dB", false),
    p("ratio", "Ratio", 1.0, 8.0, 2.0, ":1", false),
    p("attack", "Attack", 0.1, 100.0, 5.0, "ms", true),
    p("release", "Release", 10.0, 1000.0, 150.0, "ms", true),
    p("makeup", "Makeup", -12.0, 24.0, 0.0, "dB", false),
    p("mix", "Mix", 0.0, 1.0, 1.0, "", false),
];
pub(crate) const UNLIMITER: &[EffectPanelParam] = &[
    p("threshold", "Threshold", -40.0, 0.0, -12.0, "dB", false),
    p("amount", "Amount", 0.0, 12.0, 4.0, "dB", false),
    p("attack", "Attack", 0.1, 100.0, 10.0, "ms", true),
    p("release", "Release", 10.0, 1000.0, 200.0, "ms", true),
    p("ceiling", "Ceiling", -6.0, 0.0, -0.3, "dB", false),
];
pub(crate) const DEESSER: &[EffectPanelParam] = &[
    p("freq", "Freq", 2000.0, 10000.0, 6000.0, "Hz", true),
    p("threshold", "Threshold", -50.0, 0.0, -24.0, "dB", false),
    p("amount", "Amount", 0.0, 24.0, 8.0, "dB", false),
    p("q", "Q", 0.5, 8.0, 2.0, "", false),
];
pub(crate) const TRANSIENT: &[EffectPanelParam] = &[
    p("attack_gain", "Attack", -12.0, 12.0, 4.0, "dB", false),
    p("sustain_gain", "Sustain", -12.0, 12.0, -2.0, "dB", false),
    p("sensitivity", "Sensitivity", 0.0, 1.0, 0.5, "", false),
    p("mix", "Mix", 0.0, 1.0, 1.0, "", false),
];
pub(crate) const EQUALIZER: &[EffectPanelParam] = &[
    p("hp_freq", "High Pass", 20.0, 500.0, 40.0, "Hz", true),
    p("low_gain", "Low Gain", -15.0, 15.0, 2.0, "dB", false),
    p("mid_freq", "Mid Freq", 100.0, 8000.0, 1000.0, "Hz", true),
    p("mid_gain", "Mid Gain", -15.0, 15.0, -2.0, "dB", false),
    p("mid_q", "Mid Q", 0.3, 8.0, 1.0, "", false),
    p("high_gain", "High Gain", -15.0, 15.0, 3.0, "dB", false),
    p("output", "Output", -12.0, 12.0, 0.0, "dB", false),
];
pub(crate) const CHANNEL_EQ: &[EffectPanelParam] = &[
    p("low_gain", "Low", -15.0, 15.0, 0.0, "dB", false),
    p("mid_freq", "Mid Freq", 200.0, 6000.0, 1200.0, "Hz", true),
    p("mid_gain", "Mid", -15.0, 15.0, 0.0, "dB", false),
    p("high_gain", "High", -15.0, 15.0, 0.0, "dB", false),
];
pub(crate) const GRAPHIC_EQ: &[EffectPanelParam] = &[
    p("g31", "31 Hz", -12.0, 12.0, 0.0, "dB", false),
    p("g62", "62 Hz", -12.0, 12.0, 0.0, "dB", false),
    p("g125", "125 Hz", -12.0, 12.0, 0.0, "dB", false),
    p("g250", "250 Hz", -12.0, 12.0, 0.0, "dB", false),
    p("g500", "500 Hz", -12.0, 12.0, 0.0, "dB", false),
    p("g1k", "1 kHz", -12.0, 12.0, 0.0, "dB", false),
    p("g2k", "2 kHz", -12.0, 12.0, 0.0, "dB", false),
    p("g4k", "4 kHz", -12.0, 12.0, 0.0, "dB", false),
    p("g8k", "8 kHz", -12.0, 12.0, 0.0, "dB", false),
    p("g16k", "16 kHz", -12.0, 12.0, 0.0, "dB", false),
];
pub(crate) const TILT_EQ: &[EffectPanelParam] = &[
    p("tilt", "Tilt", -12.0, 12.0, 0.0, "dB", false),
    p("pivot", "Pivot", 100.0, 4000.0, 800.0, "Hz", true),
    p("gain", "Gain", -12.0, 12.0, 0.0, "dB", false),
];
pub(crate) const EXCITER: &[EffectPanelParam] = &[
    p("freq", "Freq", 1000.0, 10000.0, 4000.0, "Hz", true),
    p("drive", "Drive", 0.0, 1.0, 0.5, "", false),
    p("mix", "Mix", 0.0, 1.0, 0.3, "", false),
];
pub(crate) const BASS_ENHANCER: &[EffectPanelParam] = &[
    p("freq", "Freq", 40.0, 200.0, 80.0, "Hz", true),
    p("amount", "Amount", 0.0, 1.0, 0.5, "", false),
    p("drive", "Drive", 0.0, 1.0, 0.4, "", false),
    p("mix", "Mix", 0.0, 1.0, 0.6, "", false),
];
pub(crate) const FILTER: &[EffectPanelParam] = &[
    p("cutoff", "Cutoff", 40.0, 16000.0, 1200.0, "Hz", true),
    p("resonance", "Resonance", 0.0, 0.98, 0.3, "", false),
    p("mode", "Mode", 0.0, 3.0, 0.0, "", false),
    p("mix", "Mix", 0.0, 1.0, 1.0, "", false),
];
pub(crate) const OVERDRIVE: &[EffectPanelParam] = &[
    p("drive", "Drive", 0.0, 1.0, 0.5, "", false),
    p("tone", "Tone", 0.0, 1.0, 0.6, "", false),
    p("level", "Level", 0.0, 2.0, 1.0, "", false),
    p("mix", "Mix", 0.0, 1.0, 1.0, "", false),
];
pub(crate) const SATURATOR: &[EffectPanelParam] = &[
    p("drive", "Drive", 0.1, 12.0, 2.0, "", false),
    p("level", "Level", 0.0, 2.0, 1.0, "", false),
    p("mix", "Mix", 0.0, 1.0, 1.0, "", false),
];
pub(crate) const DISTORTION: &[EffectPanelParam] = &[
    p("drive", "Drive", 0.0, 1.0, 0.6, "", false),
    p("tone", "Tone", 0.0, 1.0, 0.5, "", false),
    p("level", "Level", 0.0, 2.0, 0.8, "", false),
    p("mix", "Mix", 0.0, 1.0, 1.0, "", false),
];
pub(crate) const REDUX: &[EffectPanelParam] = &[
    p("bits", "Bits", 1.0, 16.0, 8.0, "bit", false),
    p("rate_div", "Rate Div", 1.0, 64.0, 8.0, "", false),
    p("mix", "Mix", 0.0, 1.0, 1.0, "", false),
];
pub(crate) const LOFI: &[EffectPanelParam] = &[
    p("cutoff", "Cutoff", 500.0, 12000.0, 3500.0, "Hz", true),
    p("noise", "Noise", 0.0, 1.0, 0.15, "", false),
    p("wow", "Wow", 0.0, 1.0, 0.3, "", false),
    p("bits", "Bits", 4.0, 16.0, 12.0, "bit", false),
    p("mix", "Mix", 0.0, 1.0, 1.0, "", false),
];
pub(crate) const DELAY: &[EffectPanelParam] = &[
    p("time", "Time", 0.01, 2.0, 0.375, "s", true),
    p("feedback", "Feedback", 0.0, 0.95, 0.35, "", false),
    p("mix", "Mix", 0.0, 1.0, 0.25, "", false),
    p("damping", "Damping", 0.0, 0.95, 0.3, "", false),
];
pub(crate) const REVERB: &[EffectPanelParam] = &[
    p("size", "Size", 0.0, 1.0, 0.7, "", false),
    p("damping", "Damping", 0.0, 0.95, 0.4, "", false),
    p("mix", "Mix", 0.0, 1.0, 0.25, "", false),
];

/// Los 35 dispositivos de efecto declarables.
#[rustfmt::skip]
pub static EFFECT_PANELS: &[EffectPanelDef] = &[
    EffectPanelDef {id: "compressor", name: "Compressor", group: "Dynamics", plot: "transfer", params: COMPRESSOR,},
    EffectPanelDef {id: "multiband_compressor", name: "Multiband Compressor", group: "Dynamics", plot: "transfer", params: MULTIBAND,},
    EffectPanelDef {id: "limiter", name: "Limiter", group: "Dynamics", plot: "transfer", params: LIMITER,},
    EffectPanelDef {id: "gate", name: "Gate", group: "Dynamics", plot: "transfer", params: GATE,},
    EffectPanelDef {id: "expander", name: "Expander", group: "Dynamics", plot: "transfer", params: EXPANDER,},
    EffectPanelDef {id: "ducker", name: "Ducker", group: "Dynamics", plot: "transfer", params: DUCKER,},
    EffectPanelDef {id: "compander", name: "Compander", group: "Dynamics", plot: "transfer", params: COMPANDER,},
    EffectPanelDef {id: "unlimiter", name: "Unlimiter", group: "Dynamics", plot: "transfer", params: UNLIMITER,},
    EffectPanelDef {id: "deesser", name: "De-esser", group: "Dynamics", plot: "response", params: DEESSER,},
    EffectPanelDef {id: "transient_shaper", name: "Transient Shaper", group: "Dynamics", plot: "transfer", params: TRANSIENT,},
    EffectPanelDef {id: "equalizer", name: "Equalizer", group: "Tone", plot: "response", params: EQUALIZER,},
    EffectPanelDef {id: "channel_eq", name: "Channel EQ", group: "Tone", plot: "response", params: CHANNEL_EQ,},
    EffectPanelDef {id: "graphic_eq", name: "Graphic EQ", group: "Tone", plot: "response", params: GRAPHIC_EQ,},
    EffectPanelDef {id: "tilt_eq", name: "Tilt EQ", group: "Tone", plot: "response", params: TILT_EQ,},
    EffectPanelDef {id: "exciter", name: "Exciter", group: "Tone", plot: "response", params: EXCITER,},
    EffectPanelDef {id: "bass_enhancer", name: "Bass Enhancer", group: "Tone", plot: "response", params: BASS_ENHANCER,},
    EffectPanelDef {id: "filter", name: "Filter", group: "Tone", plot: "response", params: FILTER,},
    EffectPanelDef {id: "overdrive", name: "Overdrive", group: "Distortion", plot: "transfer", params: OVERDRIVE,},
    EffectPanelDef {id: "saturator", name: "Saturator", group: "Distortion", plot: "transfer", params: SATURATOR,},
    EffectPanelDef {id: "distortion", name: "Distortion", group: "Distortion", plot: "transfer", params: DISTORTION,},
    EffectPanelDef {id: "redux", name: "Redux", group: "Distortion", plot: "transfer", params: REDUX,},
    EffectPanelDef {id: "lofi", name: "Lo-fi", group: "Distortion", plot: "response", params: LOFI,},
    EffectPanelDef {id: "delay", name: "Delay", group: "Space / Mod", plot: "echoes", params: DELAY,},
    EffectPanelDef {id: "reverb", name: "Reverb", group: "Space / Mod", plot: "echoes", params: REVERB,},
    EffectPanelDef {id: "chorus", name: "Chorus", group: "Space / Mod", plot: "modulation", params: super::effect_panels_data_b::CHORUS,},
    EffectPanelDef {id: "phaser_flanger", name: "Phaser / Flanger", group: "Space / Mod", plot: "modulation", params: super::effect_panels_data_b::PHASER_FLANGER,},
    EffectPanelDef {id: "auto_pan", name: "Auto Pan", group: "Space / Mod", plot: "stereo", params: super::effect_panels_data_b::AUTO_PAN,},
    EffectPanelDef {id: "vibe", name: "Vibe", group: "Space / Mod", plot: "modulation", params: super::effect_panels_data_b::VIBE,},
    EffectPanelDef {id: "wah", name: "Wah", group: "Space / Mod", plot: "response", params: super::effect_panels_data_b::WAH,},
    EffectPanelDef {id: "frequency_shifter", name: "Frequency Shifter", group: "Space / Mod", plot: "modulation", params: super::effect_panels_data_b::FREQ_SHIFTER,},
    EffectPanelDef {id: "rotary", name: "Rotary", group: "Space / Mod", plot: "stereo", params: super::effect_panels_data_b::ROTARY,},
    EffectPanelDef {id: "stutter", name: "Stutter", group: "Space / Mod", plot: "echoes", params: super::effect_panels_data_b::STUTTER,},
    EffectPanelDef {id: "utility", name: "Utility", group: "Utility", plot: "stereo", params: super::effect_panels_data_b::UTILITY,},
    EffectPanelDef {id: "mid_side", name: "Mid / Side", group: "Utility", plot: "stereo", params: super::effect_panels_data_b::MID_SIDE,},
    EffectPanelDef {id: "binaural_panner", name: "Binaural Panner", group: "Utility", plot: "stereo", params: super::effect_panels_data_b::BINAURAL,},
];
