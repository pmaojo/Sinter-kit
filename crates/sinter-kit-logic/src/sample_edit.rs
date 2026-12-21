//! Edición destructiva y no-destructiva de buffers de muestra (`f32`)
//! en el hilo de control: recorte, *fade* in/out, normalización, inversión,
//! ganancia, eliminación de DC y corte por rejilla o cruces por cero.

/// Ventana no destructiva sobre un buffer de audio (en muestras).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SampleRegion {
    pub start: usize,
    pub end: usize,
}

impl SampleRegion {
    #[must_use]
    pub fn new(start: usize, end: usize) -> Self {
        Self {
            start,
            end: end.max(start),
        }
    }

    #[must_use]
    pub fn len(self) -> usize {
        self.end.saturating_sub(self.start)
    }

    #[must_use]
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// Acota la región a la longitud real del buffer.
    #[must_use]
    pub fn clamp(self, total_len: usize) -> Self {
        let start = self.start.min(total_len);
        let end = self.end.min(total_len).max(start);
        Self { start, end }
    }
}

/// Extrae una subregión acotada al rango válido del buffer.
#[must_use]
pub fn trim(samples: &[f32], region: SampleRegion) -> Vec<f32> {
    let r = region.clamp(samples.len());
    samples[r.start..r.end].to_vec()
}

/// Recorta silencio por debajo de `threshold` al principio y al final.
#[must_use]
pub fn trim_silence(samples: &[f32], threshold: f32) -> Vec<f32> {
    let thr = threshold.abs();
    let Some(first) = samples.iter().position(|s| s.abs() > thr) else {
        return Vec::new();
    };
    let last = samples.iter().rposition(|s| s.abs() > thr).unwrap_or(first);
    samples[first..=last].to_vec()
}

/// Aplica ganancia lineal en sitio.
pub fn apply_gain(samples: &mut [f32], gain: f32) {
    for s in samples {
        *s *= gain;
    }
}

/// Escala el buffer para que su pico absoluto alcance `target_peak` (0..=1).
/// Si el buffer es silencioso, no modifica nada y devuelve `0.0`.
pub fn normalize(samples: &mut [f32], target_peak: f32) -> f32 {
    let peak = samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
    if peak <= 1e-9 {
        return 0.0;
    }
    let gain = target_peak.abs() / peak;
    apply_gain(samples, gain);
    gain
}

/// Resta la media (offset DC) del buffer en sitio.
pub fn remove_dc(samples: &mut [f32]) {
    if samples.is_empty() {
        return;
    }
    let mean = samples.iter().map(|&s| f64::from(s)).sum::<f64>() / samples.len() as f64;
    for s in samples {
        *s -= mean as f32;
    }
}

/// Invierte temporalmente las muestras en sitio.
pub fn reverse(samples: &mut [f32]) {
    samples.reverse();
}

/// Aplica un *fade-in* lineal sobre las primeras `len` muestras.
pub fn fade_in(samples: &mut [f32], len: usize) {
    let n = len.min(samples.len());
    if n == 0 {
        return;
    }
    let denom = n as f32;
    for (i, s) in samples.iter_mut().take(n).enumerate() {
        *s *= i as f32 / denom;
    }
}

/// Aplica un *fade-out* lineal sobre las últimas `len` muestras.
pub fn fade_out(samples: &mut [f32], len: usize) {
    let n = len.min(samples.len());
    if n == 0 {
        return;
    }
    let start = samples.len() - n;
    let denom = n as f32;
    for (i, s) in samples[start..].iter_mut().enumerate() {
        let remain = (n - 1 - i) as f32;
        *s *= remain / denom;
    }
}

/// Busca el cruce por cero más cercano a `index` dentro de `±window`.
#[must_use]
pub fn nearest_zero_crossing(samples: &[f32], index: usize, window: usize) -> usize {
    if samples.len() < 2 {
        return index.min(samples.len());
    }
    let clamped = index.min(samples.len() - 1);
    let lo = clamped.saturating_sub(window).max(1);
    let hi = (clamped + window).min(samples.len() - 1);
    let mut best = clamped;
    let mut best_dist = usize::MAX;
    for i in lo..=hi {
        let prev = samples[i - 1];
        let curr = samples[i];
        if (prev <= 0.0 && curr >= 0.0) || (prev >= 0.0 && curr <= 0.0) {
            let dist = i.abs_diff(clamped);
            if dist < best_dist {
                best_dist = dist;
                best = i;
            }
        }
    }
    best
}

/// Divide el buffer en `count` regiones iguales (útil para *slicing* de loops).
#[must_use]
pub fn slice_equal(total_len: usize, count: usize) -> Vec<SampleRegion> {
    if total_len == 0 || count == 0 {
        return Vec::new();
    }
    (0..count)
        .map(|i| {
            let start = i * total_len / count;
            let end = (i + 1) * total_len / count;
            SampleRegion::new(start, end)
        })
        .collect()
}
