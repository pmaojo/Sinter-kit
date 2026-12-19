use super::{power_db, AUDIBLE_BOTTOM_HZ, AUDIBLE_TOP_HZ, FLOOR_DB, MIX_BANDS, OCTAVE_CENTRES};
use core::f64::consts::PI;
use std::vec::Vec;
/// Iterative radix-2 complex FFT with precomputed twiddles and bit-reversal table.
struct Fft {
    size: usize,
    twiddle_re: Vec<f64>,
    twiddle_im: Vec<f64>,
    bitrev: Vec<usize>,
}

impl Fft {
    fn new(size: usize) -> Self {
        debug_assert!(size.is_power_of_two() && size >= 2);
        let half = size / 2;
        let twiddle_re = (0..half)
            .map(|k| (-2.0 * PI * k as f64 / size as f64).cos())
            .collect();
        let twiddle_im = (0..half)
            .map(|k| (-2.0 * PI * k as f64 / size as f64).sin())
            .collect();
        let bits = size.trailing_zeros();
        let bitrev = (0..size)
            .map(|i| i.reverse_bits() >> (usize::BITS - bits))
            .collect();
        Self {
            size,
            twiddle_re,
            twiddle_im,
            bitrev,
        }
    }

    fn forward(&self, re: &mut [f64], im: &mut [f64]) {
        let n = self.size;
        for (i, &j) in self.bitrev.iter().enumerate() {
            if j > i {
                re.swap(i, j);
                im.swap(i, j);
            }
        }
        let mut len = 2;
        while len <= n {
            let half = len / 2;
            let stride = n / len;
            for start in (0..n).step_by(len) {
                for k in 0..half {
                    let wr = self.twiddle_re[k * stride];
                    let wi = self.twiddle_im[k * stride];
                    let a = start + k;
                    let b = a + half;
                    let tr = re[b] * wr - im[b] * wi;
                    let ti = re[b] * wi + im[b] * wr;
                    re[b] = re[a] - tr;
                    im[b] = im[a] - ti;
                    re[a] += tr;
                    im[a] += ti;
                }
            }
            len <<= 1;
        }
    }
}

// ── Spectrum ─────────────────────────────────────────────────────────────────────────────────

/// One band of the spectrum.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    pub name: &'static str,
    pub low_hz: f64,
    pub high_hz: f64,
    /// Level as a sine-equivalent dBFS: a sine of amplitude `A` in this band reads
    /// `20·log10(A)`.
    pub level_db: f64,
    /// Share of the audible (20 Hz..20 kHz) energy, 0..100 %.
    pub share_pct: f64,
}

/// Averaged spectrum of a stereo buffer plus descriptors.
#[derive(Debug, Clone, PartialEq)]
pub struct Spectrum {
    pub mix_bands: Vec<Band>,
    pub octave_bands: Vec<Band>,
    /// Energy-weighted mean frequency (Hz). Rises with "bright", falls with "dark/warm".
    pub centroid_hz: f64,
    /// Frequency under which 85 % of the energy sits (Hz).
    pub rolloff_hz: f64,
    /// Slope of a least-squares line through the octave-band levels (dB per octave). Pink
    /// noise reads about 0, white noise about +3; most finished mixes sit a few dB under 0.
    pub tilt_db_per_octave: f64,
}

/// FFT size of the analysis: ~85 ms at 48 kHz, ~12 Hz resolution, enough to separate the
/// 20..60 Hz sub band from the bass band.
pub const FFT_SIZE: usize = 4096;

/// Welch-averaged power spectrum of the mono sum, summarised into bands.
///
/// Returns `None` if the buffer is shorter than one FFT frame.
#[must_use]
pub fn spectrum(left: &[f32], right: &[f32], sample_rate: f32) -> Option<Spectrum> {
    let n = left.len().min(right.len());
    if n < FFT_SIZE {
        return None;
    }
    let sr = f64::from(sample_rate.max(1.0));
    let fft = Fft::new(FFT_SIZE);
    let window: Vec<f64> = (0..FFT_SIZE)
        .map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / FFT_SIZE as f64).cos())
        .collect();
    let window_power: f64 = window.iter().map(|w| w * w).sum();

    let bins = FFT_SIZE / 2 + 1;
    let mut power = vec![0.0f64; bins];
    let mut re = vec![0.0f64; FFT_SIZE];
    let mut im = vec![0.0f64; FFT_SIZE];
    let hop = FFT_SIZE / 2;
    let mut frames = 0usize;
    let mut start = 0;
    while start + FFT_SIZE <= n {
        for i in 0..FFT_SIZE {
            let mono = 0.5 * (f64::from(left[start + i]) + f64::from(right[start + i]));
            re[i] = mono * window[i];
            im[i] = 0.0;
        }
        fft.forward(&mut re, &mut im);
        for (k, p) in power.iter_mut().enumerate() {
            *p += re[k] * re[k] + im[k] * im[k];
        }
        frames += 1;
        start += hop;
    }
    // One-sided scaling such that the sum over a band equals the mean-square of the signal
    // content in that band (Parseval with the window's energy removed).
    let scale = 2.0 / (frames as f64 * FFT_SIZE as f64 * window_power);
    for p in power.iter_mut() {
        *p *= scale;
    }
    let bin_hz = sr / FFT_SIZE as f64;
    let nyquist = sr / 2.0;

    let band_power = |low: f64, high: f64| -> f64 {
        let high = high.min(nyquist);
        if high <= low {
            return 0.0;
        }
        power
            .iter()
            .enumerate()
            .filter(|(k, _)| {
                let f = *k as f64 * bin_hz;
                f >= low && f < high
            })
            .map(|(_, p)| p)
            .sum()
    };
    // Shares, centroid and rolloff use the audible range only: above 20 kHz there is
    // nothing to EQ, and at 48 kHz that empty top would otherwise hold ~17 % of the bins.
    let audible_top = AUDIBLE_TOP_HZ.min(nyquist);
    let total = band_power(AUDIBLE_BOTTOM_HZ, audible_top);
    // Mean square -> sine-equivalent dB: a sine of amplitude A has mean square A²/2.
    let to_band = |name: &'static str, low: f64, high: f64| {
        let p = band_power(low, high);
        Band {
            name,
            low_hz: low,
            high_hz: high.min(nyquist),
            level_db: power_db(2.0 * p),
            share_pct: if total > 0.0 { 100.0 * p / total } else { 0.0 },
        }
    };

    let mix_bands = MIX_BANDS
        .iter()
        .map(|&(name, lo, hi)| to_band(name, lo, hi))
        .collect();
    const OCTAVE_NAMES: [&str; 10] = [
        "31.5", "63", "125", "250", "500", "1k", "2k", "4k", "8k", "16k",
    ];
    let half_octave = core::f64::consts::SQRT_2;
    let octave_bands: Vec<Band> = OCTAVE_CENTRES
        .iter()
        .zip(OCTAVE_NAMES)
        .filter(|(fc, _)| **fc / half_octave < nyquist)
        .map(|(&fc, name)| to_band(name, fc / half_octave, fc * half_octave))
        .collect();

    let (mut weighted, mut sum) = (0.0, 0.0);
    for (k, p) in power.iter().enumerate() {
        let f = k as f64 * bin_hz;
        if (AUDIBLE_BOTTOM_HZ..audible_top).contains(&f) {
            weighted += f * p;
            sum += p;
        }
    }
    let centroid_hz = if sum > 0.0 { weighted / sum } else { 0.0 };
    let mut rolloff_hz = 0.0;
    let mut running = 0.0;
    for (k, p) in power.iter().enumerate() {
        let f = k as f64 * bin_hz;
        if !(AUDIBLE_BOTTOM_HZ..audible_top).contains(&f) {
            continue;
        }
        running += p;
        if running >= 0.85 * sum {
            rolloff_hz = f;
            break;
        }
    }

    // Tilt over octave bands that carry signal, so a band-limited source (e.g. a bass with
    // nothing above 2 kHz) is not dragged down by bands sitting at the -120 dB floor.
    let points: Vec<(f64, f64)> = octave_bands
        .iter()
        .filter(|b| b.level_db > FLOOR_DB + 1.0)
        .map(|b| (((b.low_hz * b.high_hz).sqrt()).log2(), b.level_db))
        .collect();
    let tilt_db_per_octave = if points.len() >= 2 {
        let m = points.len() as f64;
        let mx = points.iter().map(|p| p.0).sum::<f64>() / m;
        let my = points.iter().map(|p| p.1).sum::<f64>() / m;
        let sxy: f64 = points.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum();
        let sxx: f64 = points.iter().map(|p| (p.0 - mx) * (p.0 - mx)).sum();
        if sxx > 0.0 {
            sxy / sxx
        } else {
            0.0
        }
    } else {
        0.0
    };

    Some(Spectrum {
        mix_bands,
        octave_bands,
        centroid_hz,
        rolloff_hz,
        tilt_db_per_octave,
    })
}
