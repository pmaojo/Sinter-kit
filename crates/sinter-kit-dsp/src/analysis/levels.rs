use super::{amp_db, power_db, FLOOR_DB};
use core::f64::consts::PI;

// ── True peak ────────────────────────────────────────────────────────────────────────────────

/// Taps per polyphase branch of the 4x true-peak interpolator (48 taps in total, the length
/// BS.1770-4 Annex 2 uses).
const TP_TAPS_PER_PHASE: usize = 12;
const TP_OVERSAMPLE: usize = 4;

/// Windowed-sinc 4x interpolation filter, split into its 4 polyphase branches. Each branch
/// sums to ~1, so a DC or slow signal keeps its level.
fn true_peak_branches() -> [[f64; TP_TAPS_PER_PHASE]; TP_OVERSAMPLE] {
    let len = TP_TAPS_PER_PHASE * TP_OVERSAMPLE;
    let centre = (len - 1) as f64 / 2.0;
    let mut taps = vec![0.0; len];
    for (m, t) in taps.iter_mut().enumerate() {
        let x = (m as f64 - centre) / TP_OVERSAMPLE as f64;
        let sinc = if x.abs() < 1e-12 {
            1.0
        } else {
            (PI * x).sin() / (PI * x)
        };
        // Hann window over the full filter.
        let w = 0.5 - 0.5 * (2.0 * PI * (m as f64 + 0.5) / len as f64).cos();
        *t = sinc * w;
    }
    let mut branches = [[0.0; TP_TAPS_PER_PHASE]; TP_OVERSAMPLE];
    for (p, branch) in branches.iter_mut().enumerate() {
        for (j, c) in branch.iter_mut().enumerate() {
            *c = taps[j * TP_OVERSAMPLE + p];
        }
        let sum: f64 = branch.iter().sum();
        if sum.abs() > 1e-12 {
            for c in branch.iter_mut() {
                *c /= sum;
            }
        }
    }
    branches
}

/// Highest absolute value of `x` after 4x oversampling (linear).
fn channel_true_peak(x: &[f32], branches: &[[f64; TP_TAPS_PER_PHASE]; TP_OVERSAMPLE]) -> f64 {
    let mut peak = x.iter().fold(0.0f64, |m, &s| m.max(f64::from(s).abs()));
    for n in 0..x.len() {
        for branch in branches {
            let mut acc = 0.0;
            for (j, c) in branch.iter().enumerate() {
                if let Some(&s) = n.checked_sub(j).and_then(|i| x.get(i)) {
                    acc += c * f64::from(s);
                }
            }
            peak = peak.max(acc.abs());
        }
    }
    peak
}

/// True peak (ITU-R BS.1770-4 Annex 2) of a stereo buffer, in dBTP: the peak of the signal
/// reconstructed between samples, which is what a DAC or a lossy encoder will actually see.
/// A sine at a quarter of the sample rate sampled at 45° reads about -3 dBFS sample peak but
/// about 0 dBTP.
#[must_use]
pub fn true_peak_dbtp(left: &[f32], right: &[f32]) -> f64 {
    let branches = true_peak_branches();
    let n = left.len().min(right.len());
    let peak =
        channel_true_peak(&left[..n], &branches).max(channel_true_peak(&right[..n], &branches));
    amp_db(peak)
}

// ── Level and stereo ─────────────────────────────────────────────────────────────────────────

/// Sample-peak, RMS and stereo image of a buffer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Levels {
    pub peak_dbfs: f64,
    /// Plain RMS of both channels together (a full-scale sine reads -3.01 dBFS).
    pub rms_dbfs: f64,
    /// Peak over RMS: 3 dB for a sine, 0 for a square; heavily limited masters sit
    /// around 6..8 dB, uncompressed drums well above 15.
    pub crest_db: f64,
    /// Pearson correlation between L and R: +1 mono, 0 unrelated, -1 out of phase.
    pub correlation: f64,
    /// Side energy over mid energy, in dB. Very negative = near mono; around 0 = very wide.
    pub side_to_mid_db: f64,
}

#[must_use]
pub fn levels(left: &[f32], right: &[f32]) -> Levels {
    let n = left.len().min(right.len());
    let (mut peak, mut ss, mut ll, mut rr, mut lr, mut mid, mut side) =
        (0.0f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for i in 0..n {
        let l = f64::from(left[i]);
        let r = f64::from(right[i]);
        peak = peak.max(l.abs()).max(r.abs());
        ss += l * l + r * r;
        ll += l * l;
        rr += r * r;
        lr += l * r;
        let m = 0.5 * (l + r);
        let s = 0.5 * (l - r);
        mid += m * m;
        side += s * s;
    }
    let mean_square = if n > 0 { ss / (2 * n) as f64 } else { 0.0 };
    let peak_dbfs = amp_db(peak);
    let rms_dbfs = power_db(mean_square);
    let correlation = if ll > 0.0 && rr > 0.0 {
        lr / (ll * rr).sqrt()
    } else {
        0.0
    };
    let side_to_mid_db = if mid > 0.0 {
        power_db(side / mid)
    } else if side > 0.0 {
        0.0
    } else {
        FLOOR_DB
    };
    Levels {
        peak_dbfs,
        rms_dbfs,
        crest_db: if peak > 0.0 {
            peak_dbfs - rms_dbfs
        } else {
            0.0
        },
        correlation,
        side_to_mid_db,
    }
}
