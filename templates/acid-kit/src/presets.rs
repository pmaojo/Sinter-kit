//! Presets de sonido propios de Acid Kit.

/// Preset de sonido: ajustes relativos que se combinan con los knobs
/// (el host reaplica los parámetros cada bloque, así que un preset
/// absoluto sería pisado; el relativo convive con el panel).
#[derive(Debug, Clone, Copy)]
pub struct Preset {
    pub name: &'static str,
    /// Octavas que suma/resta al cutoff del knob.
    pub cutoff_oct: f32,
    pub resonance: f32,
    pub env_mod: f32,
    pub decay: f32,
    pub drive: f32,
    pub delay: f32,
    pub reverb: f32,
}

/// 8 presets propios.
pub const PRESETS: [Preset; 8] = [
    Preset {
        name: "Classic Acid",
        cutoff_oct: 0.0,
        resonance: 0.0,
        env_mod: 0.0,
        decay: 0.0,
        drive: 0.0,
        delay: 0.0,
        reverb: 0.0,
    },
    Preset {
        name: "Squelch",
        cutoff_oct: -0.7,
        resonance: 0.25,
        env_mod: 0.3,
        decay: -0.2,
        drive: 0.1,
        delay: 0.0,
        reverb: 0.0,
    },
    Preset {
        name: "Warehouse",
        cutoff_oct: 0.4,
        resonance: 0.1,
        env_mod: 0.1,
        decay: 0.15,
        drive: 0.45,
        delay: 0.15,
        reverb: 0.1,
    },
    Preset {
        name: "Deep Dub",
        cutoff_oct: -1.4,
        resonance: -0.15,
        env_mod: -0.2,
        decay: 0.4,
        drive: 0.0,
        delay: 0.4,
        reverb: 0.35,
    },
    Preset {
        name: "Rave Stab",
        cutoff_oct: 0.9,
        resonance: 0.2,
        env_mod: 0.25,
        decay: -0.45,
        drive: 0.3,
        delay: 0.0,
        reverb: 0.05,
    },
    Preset {
        name: "Sub Line",
        cutoff_oct: -1.8,
        resonance: -0.3,
        env_mod: -0.35,
        decay: 0.2,
        drive: 0.15,
        delay: 0.0,
        reverb: 0.0,
    },
    Preset {
        name: "Echo Chamber",
        cutoff_oct: -0.2,
        resonance: 0.05,
        env_mod: 0.0,
        decay: 0.1,
        drive: 0.05,
        delay: 0.55,
        reverb: 0.45,
    },
    Preset {
        name: "Overdrive",
        cutoff_oct: 0.2,
        resonance: 0.15,
        env_mod: 0.15,
        decay: 0.0,
        drive: 0.8,
        delay: 0.1,
        reverb: 0.05,
    },
];
