use super::FLOOR_DB;
use core::f64::consts::PI;

// ── K-weighting ──────────────────────────────────────────────────────────────────────────────

/// Direct-form-I biquad in `f64`: the K-weighting high-pass sits at 38 Hz, where `f32`
/// coefficients lose enough precision to shift low-frequency loudness by tenths of a LU.
#[derive(Debug, Clone, Copy)]
struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl Biquad {
    fn new(b0: f64, b1: f64, b2: f64, a1: f64, a2: f64) -> Self {
        Self {
            b0,
            b1,
            b2,
            a1,
            a2,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// BS.1770 K-weighting (head shelf + RLB high-pass) for one channel.
///
/// BS.1770 only lists coefficients for 48 kHz. These are re-derived from the analogue
/// prototypes for any sample rate (the same constants libebur128 uses), so 44.1 kHz and
/// 96 kHz sessions measure the same loudness as 48 kHz ones.
#[derive(Debug, Clone, Copy)]
struct KWeighting {
    shelf: Biquad,
    high_pass: Biquad,
}

impl KWeighting {
    fn new(sample_rate: f64) -> Self {
        // Stage 1: high shelf modelling the acoustic effect of the head.
        let f0 = 1_681.974_450_955_533;
        let gain_db = 3.999_843_853_973_347;
        let q = 0.707_175_236_955_419_6;
        let k = (PI * f0 / sample_rate).tan();
        let vh = 10f64.powf(gain_db / 20.0);
        let vb = vh.powf(0.499_666_774_154_541_6);
        let a0 = 1.0 + k / q + k * k;
        let shelf = Biquad::new(
            (vh + vb * k / q + k * k) / a0,
            2.0 * (k * k - vh) / a0,
            (vh - vb * k / q + k * k) / a0,
            2.0 * (k * k - 1.0) / a0,
            (1.0 - k / q + k * k) / a0,
        );

        // Stage 2: revised low-frequency B-weighting (RLB) high-pass.
        let f0 = 38.135_470_876_024_44;
        let q = 0.500_327_037_323_877_3;
        let k = (PI * f0 / sample_rate).tan();
        let a0 = 1.0 + k / q + k * k;
        let high_pass = Biquad::new(
            1.0,
            -2.0,
            1.0,
            2.0 * (k * k - 1.0) / a0,
            (1.0 - k / q + k * k) / a0,
        );
        Self { shelf, high_pass }
    }

    #[inline]
    fn process(&mut self, x: f64) -> f64 {
        self.high_pass.process(self.shelf.process(x))
    }
}

// ── Loudness ─────────────────────────────────────────────────────────────────────────────────

/// EBU R128 loudness of a stereo buffer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Loudness {
    /// Gated programme loudness over the whole buffer (LUFS). `None` if every 400 ms block
    /// fell under the -70 LUFS absolute gate, or the buffer is shorter than one block.
    pub integrated_lufs: Option<f64>,
    /// Loudest 400 ms window (LUFS).
    pub momentary_max_lufs: Option<f64>,
    /// Loudness of the last 3 s of the buffer (LUFS); `None` if shorter than 3 s.
    pub short_term_lufs: Option<f64>,
    /// Loudest 3 s window (LUFS).
    pub short_term_max_lufs: Option<f64>,
    /// Loudness range (LU, EBU Tech 3342): spread between the 10th and 95th percentile of
    /// the gated short-term values. `None` below 3 s of signal.
    pub range_lu: Option<f64>,
}

const ABSOLUTE_GATE_LUFS: f64 = -70.0;

fn energy_to_lufs(mean_square_sum: f64) -> f64 {
    if mean_square_sum <= 0.0 {
        return FLOOR_DB;
    }
    (-0.691 + 10.0 * mean_square_sum.log10()).max(FLOOR_DB)
}

/// Mean K-weighted energy (summed over both channels) of every window of `window` samples,
/// advancing by `hop`. Built from a prefix sum so a 10 s capture costs one pass.
fn window_energies(prefix: &[f64], window: usize, hop: usize) -> Vec<f64> {
    let n = prefix.len().saturating_sub(1);
    if window == 0 || hop == 0 || n < window {
        return Vec::new();
    }
    (0..=(n - window) / hop)
        .map(|i| {
            let start = i * hop;
            (prefix[start + window] - prefix[start]) / window as f64
        })
        .collect()
}

/// Measures loudness of `left`/`right` (same length; the shorter one wins) at `sample_rate`.
#[must_use]
pub fn loudness(left: &[f32], right: &[f32], sample_rate: f32) -> Loudness {
    let sr = f64::from(sample_rate.max(1.0));
    let n = left.len().min(right.len());
    let mut kl = KWeighting::new(sr);
    let mut kr = KWeighting::new(sr);
    // prefix[i] = sum of (zL² + zR²) over the first i samples.
    let mut prefix = Vec::with_capacity(n + 1);
    prefix.push(0.0);
    let mut acc = 0.0;
    for i in 0..n {
        let zl = kl.process(f64::from(left[i]));
        let zr = kr.process(f64::from(right[i]));
        acc += zl * zl + zr * zr;
        prefix.push(acc);
    }

    let block = (0.4 * sr).round() as usize;
    let step = (0.1 * sr).round() as usize;
    let short = (3.0 * sr).round() as usize;

    let blocks = window_energies(&prefix, block, step);
    let momentary_max_lufs = blocks
        .iter()
        .copied()
        .fold(None, |m: Option<f64>, e| Some(m.map_or(e, |m| m.max(e))))
        .map(energy_to_lufs);

    // Integrated: absolute gate, then a relative gate 10 LU under the absolute-gated mean.
    let above_abs: Vec<f64> = blocks
        .iter()
        .copied()
        .filter(|&e| energy_to_lufs(e) > ABSOLUTE_GATE_LUFS)
        .collect();
    let integrated_lufs = if above_abs.is_empty() {
        None
    } else {
        let mean = above_abs.iter().sum::<f64>() / above_abs.len() as f64;
        let relative_gate = energy_to_lufs(mean) - 10.0;
        let gated: Vec<f64> = above_abs
            .into_iter()
            .filter(|&e| energy_to_lufs(e) > relative_gate)
            .collect();
        (!gated.is_empty()).then(|| energy_to_lufs(gated.iter().sum::<f64>() / gated.len() as f64))
    };

    let short_terms = window_energies(&prefix, short, step);
    let short_term_lufs = (n >= short).then(|| {
        let e = (prefix[n] - prefix[n - short]) / short as f64;
        energy_to_lufs(e)
    });
    let short_term_max_lufs = short_terms
        .iter()
        .copied()
        .fold(None, |m: Option<f64>, e| Some(m.map_or(e, |m| m.max(e))))
        .map(energy_to_lufs);

    // LRA: absolute gate, relative gate 20 LU under the gated mean, then P95 - P10.
    let range_lu = {
        let gated_abs: Vec<f64> = short_terms
            .iter()
            .copied()
            .filter(|&e| energy_to_lufs(e) > ABSOLUTE_GATE_LUFS)
            .collect();
        if gated_abs.is_empty() {
            None
        } else {
            let mean = gated_abs.iter().sum::<f64>() / gated_abs.len() as f64;
            let gate = energy_to_lufs(mean) - 20.0;
            let mut values: Vec<f64> = gated_abs
                .into_iter()
                .map(energy_to_lufs)
                .filter(|&l| l > gate)
                .collect();
            values.sort_by(f64::total_cmp);
            let pct = |p: f64| {
                let idx = ((values.len() - 1) as f64 * p).round() as usize;
                values[idx.min(values.len() - 1)]
            };
            (!values.is_empty()).then(|| pct(0.95) - pct(0.10))
        }
    };

    Loudness {
        integrated_lufs,
        momentary_max_lufs,
        short_term_lufs,
        short_term_max_lufs,
        range_lu,
    }
}

// ── FFT ──────────────────────────────────────────────────────────────────────────────────────
