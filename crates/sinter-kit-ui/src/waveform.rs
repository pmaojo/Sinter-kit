//! Forma de onda: peaks min/max desde muestras, selección, marcadores,
//! trim y playhead. Coordenadas en segundos.

/// Vista del editor de onda: peaks o espectrograma.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WaveformMode {
    #[default]
    Wave,
    Spectrogram,
}

/// Documento del editor de onda.
#[derive(Debug, Clone, PartialEq)]
pub struct WaveformDoc {
    pub mode: WaveformMode,
    /// Muestras mono normalizadas -1..=1.
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    /// Segundo visible en el borde izquierdo.
    pub scroll_secs: f32,
    /// Zoom horizontal: píxeles por segundo.
    pub px_per_sec: f32,
    /// Selección `(inicio, fin)` en segundos.
    pub selection: Option<(f32, f32)>,
    /// Marcadores en segundos, ordenados.
    pub markers: Vec<f32>,
    pub playhead_secs: f32,
    /// Trim `(inicio, fin)` en segundos: lo que suena del sample.
    pub trim: (f32, f32),
}

impl WaveformDoc {
    #[must_use]
    pub fn new(samples: Vec<f32>, sample_rate: u32) -> Self {
        let len = samples.len() as f32 / sample_rate.max(1) as f32;
        Self {
            mode: WaveformMode::Wave,
            samples,
            sample_rate: sample_rate.max(1),
            scroll_secs: 0.0,
            px_per_sec: 160.0,
            selection: None,
            markers: Vec::new(),
            playhead_secs: 0.0,
            trim: (0.0, len),
        }
    }
    #[must_use]
    pub fn len_secs(&self) -> f32 {
        self.samples.len() as f32 / self.sample_rate as f32
    }
    #[must_use]
    pub fn sec_to_x(&self, sec: f32) -> f32 {
        (sec - self.scroll_secs) * self.px_per_sec
    }
    #[must_use]
    pub fn x_to_sec(&self, x: f32) -> f32 {
        self.scroll_secs + x / self.px_per_sec.max(1.0)
    }
    /// Zoom centrado en un segundo ancla.
    pub fn zoom_at(&mut self, anchor_secs: f32, factor: f32) {
        let x = self.sec_to_x(anchor_secs);
        self.px_per_sec = (self.px_per_sec * factor).clamp(10.0, 4000.0);
        self.scroll_secs = (anchor_secs - x / self.px_per_sec).max(0.0);
    }
    /// Peaks min/max por columna de píxel entre dos segundos.
    /// Una pasada sobre las muestras del rango: O(n) sin asignar de más.
    #[must_use]
    pub fn peaks(&self, start_secs: f32, end_secs: f32, columns: usize) -> Vec<(f32, f32)> {
        if columns == 0 || self.samples.is_empty() {
            return Vec::new();
        }
        let sr = self.sample_rate as f32;
        let first = (start_secs.max(0.0) * sr) as usize;
        let last = ((end_secs.max(start_secs) * sr) as usize).min(self.samples.len());
        let span = last.saturating_sub(first).max(1);
        (0..columns)
            .map(|col| {
                let a = first + span * col / columns;
                let b = (first + span * (col + 1) / columns)
                    .max(a + 1)
                    .min(last.max(a + 1));
                let mut lo = f32::MAX;
                let mut hi = f32::MIN;
                for &s in &self.samples[a.min(self.samples.len())..b.min(self.samples.len())] {
                    lo = lo.min(s);
                    hi = hi.max(s);
                }
                if lo == f32::MAX {
                    (0.0, 0.0)
                } else {
                    (lo, hi)
                }
            })
            .collect()
    }
    /// Espectrograma: nivel 0..=1 por columna × banda log (40 Hz..Nyquist),
    /// Goertzel con ventana Hann sobre el tramo de cada columna.
    #[must_use]
    pub fn spectrogram(
        &self,
        start_secs: f32,
        end_secs: f32,
        columns: usize,
        bands: usize,
    ) -> Vec<Vec<f32>> {
        if columns == 0 || bands == 0 || self.samples.is_empty() {
            return Vec::new();
        }
        let sr = self.sample_rate as f32;
        let nyquist = sr / 2.0;
        let freqs: Vec<f32> = (0..bands)
            .map(|b| 40.0 * (nyquist / 40.0).powf((b as f32 + 0.5) / bands as f32))
            .collect();
        (0..columns)
            .map(|col| {
                let a = start_secs + (end_secs - start_secs) * col as f32 / columns as f32;
                let b = start_secs + (end_secs - start_secs) * (col + 1) as f32 / columns as f32;
                let first = ((a.max(0.0) * sr) as usize).min(self.samples.len());
                let last = ((b.max(a) * sr) as usize).clamp(first, self.samples.len());
                let seg = &self.samples[first..last];
                freqs.iter().map(|&f| goertzel_level(seg, sr, f)).collect()
            })
            .collect()
    }
    /// Fija la selección ordenada y dentro del sample; vacía = `None`.
    pub fn select(&mut self, a_secs: f32, b_secs: f32) {
        let len = self.len_secs();
        let (a, b) = (
            a_secs.min(b_secs).clamp(0.0, len),
            a_secs.max(b_secs).clamp(0.0, len),
        );
        self.selection = (b - a > 0.001).then_some((a, b));
    }
    /// Mueve un borde de trim sin cruzar el otro ni salir del sample.
    pub fn set_trim_start(&mut self, secs: f32) {
        self.trim.0 = secs.clamp(0.0, (self.trim.1 - 0.01).max(0.0));
    }
    pub fn set_trim_end(&mut self, secs: f32) {
        self.trim.1 = secs.clamp(self.trim.0 + 0.01, self.len_secs().max(self.trim.0 + 0.01));
    }
    /// Añade marcador ordenado, sin duplicados a menos de 5 ms.
    pub fn add_marker(&mut self, secs: f32) {
        let secs = secs.clamp(0.0, self.len_secs());
        if self.markers.iter().all(|m| (m - secs).abs() > 0.005) {
            self.markers.push(secs);
            self.markers.sort_by(f32::total_cmp);
        }
    }
}

/// Nivel 0..=1 de una frecuencia en un tramo (Goertzel + Hann, máx.
/// 1024 muestras contiguas para acotar el coste por columna).
fn goertzel_level(seg: &[f32], sample_rate: f32, freq: f32) -> f32 {
    if seg.is_empty() || freq >= sample_rate / 2.0 {
        return 0.0;
    }
    // Ventana contigua centrada: muestrear con stride aliasaría.
    let n = seg.len().min(1024);
    if n < 8 {
        return 0.0;
    }
    let seg = &seg[(seg.len() - n) / 2..(seg.len() - n) / 2 + n];
    let w = std::f32::consts::TAU * freq / sample_rate;
    let coeff = 2.0 * w.cos();
    let (mut s1, mut s2) = (0.0f32, 0.0f32);
    for (i, sample) in seg.iter().enumerate() {
        let hann = 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / n as f32).cos();
        let s = sample * hann + coeff * s1 - s2;
        s2 = s1;
        s1 = s;
    }
    let power = (s1 * s1 + s2 * s2 - coeff * s1 * s2).max(0.0);
    let mag = power.sqrt() / (n as f32 / 4.0);
    ((20.0 * mag.max(1e-5).log10() + 70.0) / 70.0).clamp(0.0, 1.0)
}

/// Loop sintético creíble para demo/tests: bombo en negras, caja en 2 y 4,
/// hats en semicorcheas y bajo en corcheas. Determinista, sin assets.
#[must_use]
pub fn synthetic_loop(bars: u32, bpm: f32, sample_rate: u32) -> Vec<f32> {
    let secs_per_beat = 60.0 / bpm.max(20.0);
    let total = (bars.max(1) as f32 * 4.0 * secs_per_beat * sample_rate as f32) as usize;
    let mut out = vec![0.0f32; total];
    let mut rng = 0x2545_u32;
    let noise = move || {
        rng = rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (rng >> 9) as f32 / 8_388_608.0 - 1.0
    };
    let hit = |out: &mut [f32], at_secs: f32, dur: f32, f: &mut dyn FnMut(f32) -> f32| {
        let start = (at_secs * sample_rate as f32) as usize;
        let len = (dur * sample_rate as f32) as usize;
        for i in 0..len {
            if start + i < out.len() {
                out[start + i] += f(i as f32 / sample_rate as f32);
            }
        }
    };
    for bar in 0..bars.max(1) {
        for beat in 0..4 {
            let t = (bar * 4 + beat) as f32 * secs_per_beat;
            // Bombo: seno con caída de tono y envolvente.
            hit(&mut out, t, 0.28, &mut |s| {
                let f = 120.0 * (-s * 18.0).exp() + 42.0;
                (std::f32::consts::TAU * f * s).sin() * (-s * 14.0).exp() * 0.95
            });
            if beat % 2 == 1 {
                let mut n = noise;
                hit(&mut out, t, 0.16, &mut |s| {
                    n() * (-s * 30.0).exp() * 0.55
                        + (std::f32::consts::TAU * 190.0 * s).sin() * (-s * 40.0).exp() * 0.3
                });
            }
            for step in 0..4 {
                let ht = t + step as f32 * secs_per_beat / 4.0;
                let amp = if step % 2 == 0 { 0.22 } else { 0.13 };
                let mut n = noise;
                hit(&mut out, ht, 0.05, &mut |s| n() * (-s * 90.0).exp() * amp);
            }
            // Bajo en corcheas: raíz del compás (Am, F, C, G).
            let roots = [55.0f32, 43.65, 65.41, 49.0];
            let f0 = roots[(bar % 4) as usize] * 2.0;
            for half in 0..2 {
                let bt = t + half as f32 * secs_per_beat / 2.0;
                hit(&mut out, bt, secs_per_beat / 2.0, &mut |s| {
                    let saw = (s * f0).fract() * 2.0 - 1.0;
                    saw * (-s * 6.0).exp() * 0.28
                });
            }
        }
    }
    for s in &mut out {
        *s = s.clamp(-1.0, 1.0);
    }
    out
}
