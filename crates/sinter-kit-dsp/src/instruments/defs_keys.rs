//! Definiciones y presets propios: piano eléctrico, órgano,
//! cuerdas y cinta.

use super::defs_a::{p, preset};
use super::{InstrumentDef, Preset, Surface};
use crate::devices::EffectParam;

const EP_PARAMS: &[EffectParam] = &[
    p("bark", "Bark", 0.0, 1.0, 0.5, "", false),
    p("bell", "Bell", 0.0, 1.0, 0.45, "", false),
    p("drive", "Drive", 0.0, 1.0, 0.25, "", false),
    p("tremolo_rate", "Trem Rate", 0.5, 10.0, 4.5, "Hz", false),
    p("tremolo_depth", "Tremolo", 0.0, 1.0, 0.35, "", false),
    p("decay", "Decay", 0.4, 6.0, 2.8, "s", true),
    p("tone", "Tone", 0.0, 1.0, 0.6, "", false),
    p("volume", "Volume", 0.0, 1.0, 0.75, "", false),
];
const EP_PRESETS: &[Preset] = &[
    preset("Stage Tine", &[]),
    preset(
        "Mellow Suitcase",
        &[
            ("bark", 0.25),
            ("bell", 0.3),
            ("drive", 0.1),
            ("tremolo_depth", 0.55),
            ("tone", 0.4),
        ],
    ),
    preset(
        "Barking Amp",
        &[
            ("bark", 0.9),
            ("drive", 0.7),
            ("bell", 0.55),
            ("tremolo_depth", 0.1),
        ],
    ),
    preset(
        "Bell Keys",
        &[
            ("bell", 0.9),
            ("bark", 0.35),
            ("decay", 3.6),
            ("tone", 0.85),
        ],
    ),
];

const ORGAN_PARAMS: &[EffectParam] = &[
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
const ORGAN_PRESETS: &[Preset] = &[
    preset("Full Gospel", &[]),
    preset(
        "Jazz Trio",
        &[
            ("drawbar1", 0.9),
            ("drawbar2", 0.0),
            ("drawbar3", 0.85),
            ("drawbar4", 0.1),
            ("drawbar5", 0.0),
            ("drawbar6", 0.0),
            ("drawbar8", 0.0),
            ("drawbar9", 0.0),
            ("percussion", 0.7),
            ("rotary", 0.0),
        ],
    ),
    preset(
        "Rock Screamer",
        &[
            ("drawbar4", 0.9),
            ("drawbar6", 0.8),
            ("drawbar9", 0.6),
            ("drive", 0.75),
            ("rotary", 2.0),
            ("click", 0.5),
        ],
    ),
    preset(
        "Soft Chapel",
        &[
            ("drawbar1", 0.5),
            ("drawbar3", 0.7),
            ("drawbar4", 0.3),
            ("drawbar6", 0.1),
            ("percussion", 0.0),
            ("click", 0.05),
            ("drive", 0.0),
        ],
    ),
    preset(
        "Percussive Funk",
        &[
            ("drawbar5", 0.6),
            ("drawbar7", 0.45),
            ("percussion", 0.95),
            ("click", 0.7),
            ("rotary", 1.0),
        ],
    ),
    preset(
        "All Stops",
        &[
            ("drawbar1", 1.0),
            ("drawbar2", 1.0),
            ("drawbar3", 1.0),
            ("drawbar4", 1.0),
            ("drawbar5", 1.0),
            ("drawbar6", 1.0),
            ("drawbar7", 1.0),
            ("drawbar8", 1.0),
            ("drawbar9", 1.0),
            ("drive", 0.4),
        ],
    ),
];

const STRING_PARAMS: &[EffectParam] = &[
    p("violin", "Violin", 0.0, 1.0, 0.8, "", false),
    p("viola", "Viola", 0.0, 1.0, 0.6, "", false),
    p("cello", "Cello", 0.0, 1.0, 0.5, "", false),
    p("bass", "Bass", 0.0, 1.0, 0.35, "", false),
    p("brightness", "Brightness", 0.0, 1.0, 0.55, "", false),
    p("attack", "Bow", 0.01, 2.5, 0.45, "s", true),
    p("ensemble", "Ensemble", 0.0, 1.0, 0.7, "", false),
    p("volume", "Volume", 0.0, 1.0, 0.7, "", false),
];
const STRING_PRESETS: &[Preset] = &[
    preset("Full Ensemble", &[]),
    preset(
        "Disco Strings",
        &[
            ("brightness", 0.8),
            ("attack", 0.12),
            ("ensemble", 0.85),
            ("bass", 0.2),
        ],
    ),
    preset(
        "Dark Cello",
        &[
            ("violin", 0.15),
            ("viola", 0.3),
            ("cello", 0.95),
            ("bass", 0.6),
            ("brightness", 0.25),
            ("attack", 0.8),
        ],
    ),
    preset(
        "High Violins",
        &[
            ("violin", 1.0),
            ("viola", 0.25),
            ("cello", 0.0),
            ("bass", 0.0),
            ("brightness", 0.7),
        ],
    ),
    preset(
        "Slow Bow",
        &[("attack", 1.8), ("ensemble", 0.9), ("brightness", 0.4)],
    ),
    preset(
        "Synth Choir Pad",
        &[
            ("brightness", 0.35),
            ("attack", 0.9),
            ("ensemble", 0.6),
            ("viola", 0.85),
        ],
    ),
];

const TAPE_PARAMS: &[EffectParam] = &[
    p("flutes", "Flutes", 0.0, 1.0, 0.75, "", false),
    p("strings", "Strings", 0.0, 1.0, 0.55, "", false),
    p("choir", "Choir", 0.0, 1.0, 0.4, "", false),
    p("speed", "Tape Speed", 0.5, 2.0, 1.0, "x", false),
    p("wow", "Wow", 0.0, 1.0, 0.3, "", false),
    p("flutter", "Flutter", 0.0, 1.0, 0.2, "", false),
    p("tone", "Tone", 0.0, 1.0, 0.55, "", false),
    p("volume", "Volume", 0.0, 1.0, 0.72, "", false),
];
const TAPE_PRESETS: &[Preset] = &[
    preset("Three Tracks", &[]),
    preset(
        "Flutes Solo",
        &[
            ("flutes", 0.95),
            ("strings", 0.0),
            ("choir", 0.0),
            ("wow", 0.2),
        ],
    ),
    preset(
        "Choir Tape",
        &[
            ("flutes", 0.15),
            ("strings", 0.25),
            ("choir", 0.95),
            ("tone", 0.45),
        ],
    ),
    preset(
        "Worn Tape",
        &[
            ("speed", 0.94),
            ("wow", 0.85),
            ("flutter", 0.7),
            ("tone", 0.3),
        ],
    ),
];

pub(crate) const DEFS_A2: &[InstrumentDef; 4] = &[
    InstrumentDef {
        id: "electric_piano",
        name: "Electric Piano",
        surface: Surface::Keyboard,
        params: EP_PARAMS,
        presets: EP_PRESETS,
    },
    InstrumentDef {
        id: "organ",
        name: "Organ",
        surface: Surface::Keyboard,
        params: ORGAN_PARAMS,
        presets: ORGAN_PRESETS,
    },
    InstrumentDef {
        id: "string_machine",
        name: "String Machine",
        surface: Surface::Keyboard,
        params: STRING_PARAMS,
        presets: STRING_PRESETS,
    },
    InstrumentDef {
        id: "tape_keys",
        name: "Tape Keys",
        surface: Surface::Keyboard,
        params: TAPE_PARAMS,
        presets: TAPE_PRESETS,
    },
];
