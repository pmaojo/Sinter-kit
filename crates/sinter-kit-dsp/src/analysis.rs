//! Offline audio analysis for mixing decisions: loudness (ITU-R BS.1770 / EBU R128), a
//! band spectrum and a few spectral descriptors.
//!
//! This is the "ears" an agent needs to back a claim like "the vocal is muddy" or "the master
//! is too quiet for streaming" with numbers. It is **not** for the audio thread: it allocates
//! when built and works on captured buffers (the host copies the
//! signal off the callback through a lock-free ring buffer).
//!
//! Every level here is expressed so that it can be compared with a sine reference:
//! - loudness in LUFS (a full-scale 1 kHz stereo sine reads about +0.0 LUFS, a -23 dBFS one
//!   about -23.0 LUFS, which is the EBU Tech 3341 calibration case);
//! - band levels in dB such that a sine of amplitude `A` inside one band reads `20·log10(A)`
//!   in that band, whatever the FFT size.

/// Level reported for silence (the log of zero energy), in dB/LUFS.
pub const FLOOR_DB: f64 = -120.0;

const AUDIBLE_BOTTOM_HZ: f64 = 20.0;
const AUDIBLE_TOP_HZ: f64 = 20_000.0;

/// Mixing regions as engineers talk about them. Edges in Hz, lower inclusive.
pub const MIX_BANDS: [(&str, f64, f64); 7] = [
    ("sub", 20.0, 60.0),
    ("bass", 60.0, 250.0),
    ("low_mid", 250.0, 500.0),
    ("mid", 500.0, 2000.0),
    ("upper_mid", 2000.0, 4000.0),
    ("presence", 4000.0, 6000.0),
    ("air", 6000.0, 20000.0),
];

/// ISO octave-band centre frequencies used for the spectrum and the tilt fit.
pub const OCTAVE_CENTRES: [f64; 10] = [
    31.5, 63.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];

fn power_db(power: f64) -> f64 {
    if power <= 0.0 || !power.is_finite() {
        return FLOOR_DB;
    }
    (10.0 * power.log10()).max(FLOOR_DB)
}

fn amp_db(amplitude: f64) -> f64 {
    if amplitude <= 0.0 || !amplitude.is_finite() {
        return FLOOR_DB;
    }
    (20.0 * amplitude.log10()).max(FLOOR_DB)
}

mod levels;
mod loudness;
mod spectrum;

pub use levels::{levels, true_peak_dbtp, Levels};
pub use loudness::{loudness, Loudness};
pub use spectrum::{spectrum, Band, Spectrum, FFT_SIZE};

#[cfg(test)]
mod tests;
