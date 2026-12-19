//! Owned sample snapshots prepared outside the realtime audio callback.

/// A single prepared sample zone transferred by ownership into a sampler.
#[derive(Debug, Clone)]
pub struct SampleZoneSnapshot {
    pub name: String,
    pub data_l: Vec<f32>,
    pub data_r: Vec<f32>,
    pub sample_rate: f32,
    pub root_note: u8,
    pub low_note: u8,
    pub high_note: u8,
}

/// Complete replacement state for sample-based instruments.
#[derive(Debug, Clone, Default)]
pub struct SampleStateSnapshot {
    pub zones: Vec<SampleZoneSnapshot>,
}
