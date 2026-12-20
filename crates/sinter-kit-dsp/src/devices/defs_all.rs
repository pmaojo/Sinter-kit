//! Tabla completa del registro de dispositivos (35).

use super::defs_a as a;
use super::defs_b as b;
use super::{EffectDef, EffectGroup, PlotKind};

macro_rules! dev {
    ($id:literal, $name:literal, $group:expr, $plot:expr, $params:expr) => {
        EffectDef {
            id: $id,
            name: $name,
            group: $group,
            plot: $plot,
            params: $params,
        }
    };
}

pub static ALL: &[EffectDef] = &[
    dev!(
        "compressor",
        "Compressor",
        EffectGroup::Dynamics,
        PlotKind::Transfer,
        a::COMPRESSOR
    ),
    dev!(
        "multiband_compressor",
        "Multiband Compressor",
        EffectGroup::Dynamics,
        PlotKind::Transfer,
        a::MULTIBAND
    ),
    dev!(
        "limiter",
        "Limiter",
        EffectGroup::Dynamics,
        PlotKind::Transfer,
        a::LIMITER
    ),
    dev!(
        "gate",
        "Gate",
        EffectGroup::Dynamics,
        PlotKind::Transfer,
        a::GATE
    ),
    dev!(
        "expander",
        "Expander",
        EffectGroup::Dynamics,
        PlotKind::Transfer,
        a::EXPANDER
    ),
    dev!(
        "ducker",
        "Ducker",
        EffectGroup::Dynamics,
        PlotKind::Transfer,
        a::DUCKER
    ),
    dev!(
        "compander",
        "Compander",
        EffectGroup::Dynamics,
        PlotKind::Transfer,
        a::COMPANDER
    ),
    dev!(
        "unlimiter",
        "Unlimiter",
        EffectGroup::Dynamics,
        PlotKind::Transfer,
        a::UNLIMITER
    ),
    dev!(
        "deesser",
        "De-esser",
        EffectGroup::Dynamics,
        PlotKind::Response,
        a::DEESSER
    ),
    dev!(
        "transient_shaper",
        "Transient Shaper",
        EffectGroup::Dynamics,
        PlotKind::Transfer,
        a::TRANSIENT
    ),
    dev!(
        "equalizer",
        "Equalizer",
        EffectGroup::Tone,
        PlotKind::Response,
        a::EQUALIZER
    ),
    dev!(
        "channel_eq",
        "Channel EQ",
        EffectGroup::Tone,
        PlotKind::Response,
        a::CHANNEL_EQ
    ),
    dev!(
        "graphic_eq",
        "Graphic EQ",
        EffectGroup::Tone,
        PlotKind::Response,
        a::GRAPHIC_EQ
    ),
    dev!(
        "tilt_eq",
        "Tilt EQ",
        EffectGroup::Tone,
        PlotKind::Response,
        a::TILT_EQ
    ),
    dev!(
        "exciter",
        "Exciter",
        EffectGroup::Tone,
        PlotKind::Response,
        a::EXCITER
    ),
    dev!(
        "bass_enhancer",
        "Bass Enhancer",
        EffectGroup::Tone,
        PlotKind::Response,
        a::BASS_ENHANCER
    ),
    dev!(
        "filter",
        "Filter",
        EffectGroup::Tone,
        PlotKind::Response,
        a::FILTER
    ),
    dev!(
        "overdrive",
        "Overdrive",
        EffectGroup::Distortion,
        PlotKind::Transfer,
        b::OVERDRIVE
    ),
    dev!(
        "saturator",
        "Saturator",
        EffectGroup::Distortion,
        PlotKind::Transfer,
        b::SATURATOR
    ),
    dev!(
        "distortion",
        "Distortion",
        EffectGroup::Distortion,
        PlotKind::Transfer,
        b::DISTORTION
    ),
    dev!(
        "redux",
        "Redux",
        EffectGroup::Distortion,
        PlotKind::Transfer,
        b::REDUX
    ),
    dev!(
        "lofi",
        "Lo-fi",
        EffectGroup::Distortion,
        PlotKind::Response,
        b::LOFI
    ),
    dev!(
        "delay",
        "Delay",
        EffectGroup::SpaceMod,
        PlotKind::Echoes,
        b::DELAY
    ),
    dev!(
        "reverb",
        "Reverb",
        EffectGroup::SpaceMod,
        PlotKind::Echoes,
        b::REVERB
    ),
    dev!(
        "chorus",
        "Chorus",
        EffectGroup::SpaceMod,
        PlotKind::Modulation,
        b::CHORUS
    ),
    dev!(
        "phaser_flanger",
        "Phaser / Flanger",
        EffectGroup::SpaceMod,
        PlotKind::Modulation,
        b::PHASER_FLANGER
    ),
    dev!(
        "auto_pan",
        "Auto Pan",
        EffectGroup::SpaceMod,
        PlotKind::Stereo,
        b::AUTO_PAN
    ),
    dev!(
        "vibe",
        "Vibe",
        EffectGroup::SpaceMod,
        PlotKind::Modulation,
        b::VIBE
    ),
    dev!(
        "wah",
        "Wah",
        EffectGroup::SpaceMod,
        PlotKind::Response,
        b::WAH
    ),
    dev!(
        "frequency_shifter",
        "Frequency Shifter",
        EffectGroup::SpaceMod,
        PlotKind::Modulation,
        b::FREQ_SHIFTER
    ),
    dev!(
        "rotary",
        "Rotary",
        EffectGroup::SpaceMod,
        PlotKind::Stereo,
        b::ROTARY
    ),
    dev!(
        "stutter",
        "Stutter",
        EffectGroup::SpaceMod,
        PlotKind::Echoes,
        b::STUTTER
    ),
    dev!(
        "utility",
        "Utility",
        EffectGroup::Utility,
        PlotKind::Stereo,
        b::UTILITY
    ),
    dev!(
        "mid_side",
        "Mid / Side",
        EffectGroup::Utility,
        PlotKind::Stereo,
        b::MID_SIDE
    ),
    dev!(
        "binaural_panner",
        "Binaural Panner",
        EffectGroup::Utility,
        PlotKind::Stereo,
        b::BINAURAL
    ),
];
