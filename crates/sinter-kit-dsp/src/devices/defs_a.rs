//! Parámetros declarados: dinámica y tono.

use super::EffectParam;

macro_rules! p {
    ($id:literal, $label:literal, $min:expr, $max:expr, $def:expr, $unit:literal) => {
        EffectParam {
            id: $id,
            label: $label,
            min: $min,
            max: $max,
            default: $def,
            unit: $unit,
            log: false,
        }
    };
    (log $id:literal, $label:literal, $min:expr, $max:expr, $def:expr, $unit:literal) => {
        EffectParam {
            id: $id,
            label: $label,
            min: $min,
            max: $max,
            default: $def,
            unit: $unit,
            log: true,
        }
    };
}
pub(crate) use p;

pub static COMPRESSOR: &[EffectParam] = &[
    p!("threshold", "Threshold", -60.0, 0.0, -18.0, "dB"),
    p!("ratio", "Ratio", 1.0, 20.0, 4.0, ":1"),
    p!(log "attack", "Attack", 0.1, 100.0, 5.0, "ms"),
    p!(log "release", "Release", 10.0, 1000.0, 120.0, "ms"),
    p!("makeup", "Makeup", 0.0, 24.0, 0.0, "dB"),
    p!("mix", "Mix", 0.0, 1.0, 1.0, ""),
];
pub static MULTIBAND: &[EffectParam] = &[
    p!(log "low_xover", "Low Xover", 60.0, 500.0, 200.0, "Hz"),
    p!(log "high_xover", "High Xover", 1000.0, 8000.0, 3000.0, "Hz"),
    p!("threshold", "Threshold", -60.0, 0.0, -20.0, "dB"),
    p!("ratio", "Ratio", 1.0, 20.0, 3.0, ":1"),
    p!(log "attack", "Attack", 0.1, 100.0, 5.0, "ms"),
    p!(log "release", "Release", 10.0, 1000.0, 150.0, "ms"),
    p!("makeup", "Makeup", 0.0, 24.0, 0.0, "dB"),
    p!("mix", "Mix", 0.0, 1.0, 1.0, ""),
];
pub static LIMITER: &[EffectParam] = &[
    p!("input_gain", "Input Gain", 0.0, 24.0, 6.0, "dB"),
    p!("ceiling", "Ceiling", -12.0, 0.0, -1.0, "dB"),
    p!(log "release", "Release", 10.0, 500.0, 80.0, "ms"),
];
pub static GATE: &[EffectParam] = &[
    p!("threshold", "Threshold", -70.0, 0.0, -40.0, "dB"),
    p!("range", "Range", 0.0, 80.0, 60.0, "dB"),
    p!(log "attack", "Attack", 0.1, 50.0, 1.0, "ms"),
    p!(log "hold", "Hold", 0.0, 500.0, 50.0, "ms"),
    p!(log "release", "Release", 10.0, 1000.0, 150.0, "ms"),
];
pub static EXPANDER: &[EffectParam] = &[
    p!("threshold", "Threshold", -60.0, 0.0, -30.0, "dB"),
    p!("ratio", "Ratio", 1.0, 8.0, 2.0, ":1"),
    p!(log "attack", "Attack", 0.1, 100.0, 5.0, "ms"),
    p!(log "release", "Release", 10.0, 1000.0, 150.0, "ms"),
    p!("range", "Range", 0.0, 60.0, 40.0, "dB"),
];
pub static DUCKER: &[EffectParam] = &[
    p!("threshold", "Threshold", -60.0, 0.0, -24.0, "dB"),
    p!("amount", "Amount", 0.0, 24.0, 12.0, "dB"),
    p!(log "attack", "Attack", 0.1, 100.0, 5.0, "ms"),
    p!(log "release", "Release", 10.0, 1000.0, 200.0, "ms"),
];
pub static COMPANDER: &[EffectParam] = &[
    p!("threshold", "Threshold", -60.0, 0.0, -24.0, "dB"),
    p!("ratio", "Ratio", 1.0, 8.0, 2.0, ":1"),
    p!(log "attack", "Attack", 0.1, 100.0, 5.0, "ms"),
    p!(log "release", "Release", 10.0, 1000.0, 150.0, "ms"),
    p!("makeup", "Makeup", -12.0, 24.0, 0.0, "dB"),
    p!("mix", "Mix", 0.0, 1.0, 1.0, ""),
];
pub static UNLIMITER: &[EffectParam] = &[
    p!("threshold", "Threshold", -40.0, 0.0, -12.0, "dB"),
    p!("amount", "Amount", 0.0, 12.0, 4.0, "dB"),
    p!(log "attack", "Attack", 0.1, 100.0, 10.0, "ms"),
    p!(log "release", "Release", 10.0, 1000.0, 200.0, "ms"),
    p!("ceiling", "Ceiling", -6.0, 0.0, -0.3, "dB"),
];
pub static DEESSER: &[EffectParam] = &[
    p!(log "freq", "Freq", 2000.0, 10000.0, 6000.0, "Hz"),
    p!("threshold", "Threshold", -50.0, 0.0, -24.0, "dB"),
    p!("amount", "Amount", 0.0, 24.0, 8.0, "dB"),
    p!("q", "Q", 0.5, 8.0, 2.0, ""),
];
pub static TRANSIENT: &[EffectParam] = &[
    p!("attack_gain", "Attack", -12.0, 12.0, 4.0, "dB"),
    p!("sustain_gain", "Sustain", -12.0, 12.0, -2.0, "dB"),
    p!("sensitivity", "Sensitivity", 0.0, 1.0, 0.5, ""),
    p!("mix", "Mix", 0.0, 1.0, 1.0, ""),
];
pub static EQUALIZER: &[EffectParam] = &[
    p!(log "hp_freq", "High Pass", 20.0, 500.0, 40.0, "Hz"),
    p!("low_gain", "Low Gain", -15.0, 15.0, 2.0, "dB"),
    p!(log "mid_freq", "Mid Freq", 100.0, 8000.0, 1000.0, "Hz"),
    p!("mid_gain", "Mid Gain", -15.0, 15.0, -2.0, "dB"),
    p!("mid_q", "Mid Q", 0.3, 8.0, 1.0, ""),
    p!("high_gain", "High Gain", -15.0, 15.0, 3.0, "dB"),
    p!("output", "Output", -12.0, 12.0, 0.0, "dB"),
];
pub static CHANNEL_EQ: &[EffectParam] = &[
    p!("low_gain", "Low", -15.0, 15.0, 0.0, "dB"),
    p!(log "mid_freq", "Mid Freq", 200.0, 6000.0, 1200.0, "Hz"),
    p!("mid_gain", "Mid", -15.0, 15.0, 0.0, "dB"),
    p!("high_gain", "High", -15.0, 15.0, 0.0, "dB"),
];
pub static GRAPHIC_EQ: &[EffectParam] = &[
    p!("g31", "31 Hz", -12.0, 12.0, 0.0, "dB"),
    p!("g62", "62 Hz", -12.0, 12.0, 0.0, "dB"),
    p!("g125", "125 Hz", -12.0, 12.0, 0.0, "dB"),
    p!("g250", "250 Hz", -12.0, 12.0, 0.0, "dB"),
    p!("g500", "500 Hz", -12.0, 12.0, 0.0, "dB"),
    p!("g1k", "1 kHz", -12.0, 12.0, 0.0, "dB"),
    p!("g2k", "2 kHz", -12.0, 12.0, 0.0, "dB"),
    p!("g4k", "4 kHz", -12.0, 12.0, 0.0, "dB"),
    p!("g8k", "8 kHz", -12.0, 12.0, 0.0, "dB"),
    p!("g16k", "16 kHz", -12.0, 12.0, 0.0, "dB"),
];
pub static TILT_EQ: &[EffectParam] = &[
    p!("tilt", "Tilt", -12.0, 12.0, 0.0, "dB"),
    p!(log "pivot", "Pivot", 100.0, 4000.0, 800.0, "Hz"),
    p!("gain", "Gain", -12.0, 12.0, 0.0, "dB"),
];
pub static EXCITER: &[EffectParam] = &[
    p!(log "freq", "Freq", 1000.0, 10000.0, 4000.0, "Hz"),
    p!("drive", "Drive", 0.0, 1.0, 0.5, ""),
    p!("mix", "Mix", 0.0, 1.0, 0.3, ""),
];
pub static BASS_ENHANCER: &[EffectParam] = &[
    p!(log "freq", "Freq", 40.0, 200.0, 80.0, "Hz"),
    p!("amount", "Amount", 0.0, 1.0, 0.5, ""),
    p!("drive", "Drive", 0.0, 1.0, 0.4, ""),
    p!("mix", "Mix", 0.0, 1.0, 0.6, ""),
];
pub static FILTER: &[EffectParam] = &[
    p!(log "cutoff", "Cutoff", 40.0, 16000.0, 1200.0, "Hz"),
    p!("resonance", "Resonance", 0.0, 0.98, 0.3, ""),
    p!("mode", "Mode", 0.0, 3.0, 0.0, ""),
    p!("mix", "Mix", 0.0, 1.0, 1.0, ""),
];
