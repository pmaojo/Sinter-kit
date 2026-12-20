//! Displays en vivo: analizador de espectro con picos retenidos,
//! afinador con aguja en cents y rejilla de pads con choke groups.
//! El motor alimenta frames/notas; aquí solo estado y lectura.

use crate::color::Color;
use crate::editors::note_name;

/// Espectro en vivo sobre eje logarítmico de Hz, nivel en dB.
#[derive(Debug, Clone, PartialEq)]
pub struct SpectrumDoc {
    /// Nivel por banda en dB (`floor_db..=0`), bandas log entre min/max.
    pub bins_db: Vec<f32>,
    /// Pico retenido por banda; cae con `tick`.
    pub peaks_db: Vec<f32>,
    pub min_hz: f32,
    pub max_hz: f32,
    pub floor_db: f32,
    /// Caída del pico retenido en dB/s.
    pub peak_decay_db_s: f32,
}

impl Default for SpectrumDoc {
    fn default() -> Self {
        Self::new(48)
    }
}

impl SpectrumDoc {
    #[must_use]
    pub fn new(bands: usize) -> SpectrumDoc {
        let bands = bands.clamp(8, 256);
        SpectrumDoc {
            bins_db: vec![-90.0; bands],
            peaks_db: vec![-90.0; bands],
            min_hz: 20.0,
            max_hz: 20_000.0,
            floor_db: -90.0,
            peak_decay_db_s: 12.0,
        }
    }
    /// Frecuencia central de una banda (log).
    #[must_use]
    pub fn band_hz(&self, band: usize) -> f32 {
        let n = self.bins_db.len().max(1) as f32;
        let t = (band as f32 + 0.5) / n;
        self.min_hz * (self.max_hz / self.min_hz).powf(t)
    }
    /// Posición 0..=1 de una frecuencia en el eje log.
    #[must_use]
    pub fn hz_to_t(&self, hz: f32) -> f32 {
        ((hz.max(1.0) / self.min_hz).ln() / (self.max_hz / self.min_hz).ln()).clamp(0.0, 1.0)
    }
    /// Frame nuevo en dB por banda; el pico sube al instante.
    pub fn push_frame_db(&mut self, frame: &[f32]) {
        for (i, bin) in self.bins_db.iter_mut().enumerate() {
            let v = frame.get(i).copied().unwrap_or(self.floor_db);
            *bin = v.clamp(self.floor_db, 0.0);
            self.peaks_db[i] = self.peaks_db[i].max(*bin);
        }
    }
    /// Frame lineal 0..=1 por banda.
    pub fn push_frame_linear(&mut self, frame: &[f32]) {
        let db: Vec<f32> = frame.iter().map(|v| 20.0 * v.max(1e-5).log10()).collect();
        self.push_frame_db(&db);
    }
    /// Caída de picos retenidos; `true` si algo se movió.
    pub fn tick(&mut self, dt_s: f32) -> bool {
        let mut moved = false;
        for (peak, bin) in self.peaks_db.iter_mut().zip(&self.bins_db) {
            let next = (*peak - self.peak_decay_db_s * dt_s.max(0.0)).max(*bin);
            moved |= (next - *peak).abs() > 0.01;
            *peak = next;
        }
        moved
    }
    /// Banda y nivel del pico más alto.
    #[must_use]
    pub fn peak(&self) -> Option<(f32, f32)> {
        self.bins_db
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(i, db)| (self.band_hz(i), *db))
    }
}

/// Afinador: nota más cercana y desviación en cents (-50..=+50).
#[derive(Debug, Clone, PartialEq)]
pub struct TunerDoc {
    /// Frecuencia detectada; `None` sin señal.
    pub freq_hz: Option<f32>,
    /// Referencia A4.
    pub reference_hz: f32,
    /// Umbral de «en afinación» en cents.
    pub in_tune_cents: f32,
}

impl Default for TunerDoc {
    fn default() -> Self {
        TunerDoc {
            freq_hz: Some(440.0),
            reference_hz: 440.0,
            in_tune_cents: 5.0,
        }
    }
}

impl TunerDoc {
    pub fn set_freq(&mut self, hz: Option<f32>) {
        self.freq_hz = hz.filter(|f| f.is_finite() && *f > 10.0);
    }
    /// Nota MIDI más cercana y cents de desviación.
    #[must_use]
    pub fn reading(&self) -> Option<(u8, f32)> {
        let f = self.freq_hz?;
        let midi = 69.0 + 12.0 * (f / self.reference_hz.max(1.0)).log2();
        let nearest = midi.round().clamp(0.0, 127.0);
        Some((nearest as u8, (midi - nearest) * 100.0))
    }
    #[must_use]
    pub fn note_text(&self) -> String {
        self.reading()
            .map_or_else(|| "—".into(), |(midi, _)| note_name(midi))
    }
    #[must_use]
    pub fn cents(&self) -> f32 {
        self.reading().map_or(0.0, |(_, c)| c)
    }
    #[must_use]
    pub fn in_tune(&self) -> bool {
        self.reading()
            .is_some_and(|(_, c)| c.abs() <= self.in_tune_cents)
    }
    /// Ángulo de aguja: -50 cents a -60°, +50 a +60°.
    #[must_use]
    pub fn needle_deg(&self) -> f32 {
        (self.cents() / 50.0).clamp(-1.0, 1.0) * 60.0
    }
}

/// Una celda de la rejilla de pads.
#[derive(Debug, Clone, PartialEq)]
pub struct PadCell {
    pub label: String,
    pub color: Color,
    /// Velocidad del último golpe 0..=1; 0 en reposo.
    pub velocity: f32,
    pub active: bool,
    /// Grupo de choke: golpear un pad apaga los demás del grupo (0 = libre).
    pub choke_group: u8,
}

/// Rejilla de pads de batería con velocity y choke groups.
#[derive(Debug, Clone, PartialEq)]
pub struct PadGridDoc {
    pub cols: usize,
    pub pads: Vec<PadCell>,
    /// Pad enfocado para teclado.
    pub focused: usize,
}

impl Default for PadGridDoc {
    fn default() -> Self {
        Self::new(4, 4)
    }
}

impl PadGridDoc {
    #[must_use]
    pub fn new(cols: usize, rows: usize) -> PadGridDoc {
        let cols = cols.clamp(1, 8);
        let rows = rows.clamp(1, 8);
        const NAMES: [&str; 16] = [
            "KICK", "SNARE", "CLAP", "RIM", "CHH", "OHH", "TOM L", "TOM H", "PERC", "SHAKER",
            "COWBELL", "CRASH", "BASS", "CHORD", "VOX", "FX",
        ];
        let pads = (0..cols * rows)
            .map(|i| PadCell {
                label: NAMES.get(i).copied().unwrap_or("PAD").into(),
                color: crate::theme::PRESET_RAINBOW[i % 6],
                velocity: 0.0,
                active: false,
                // Hi-hat abierto/cerrado se cortan entre sí por defecto.
                choke_group: if matches!(i, 4 | 5) { 1 } else { 0 },
            })
            .collect();
        PadGridDoc {
            cols,
            pads,
            focused: 0,
        }
    }
    #[must_use]
    pub fn rows(&self) -> usize {
        self.pads.len().div_ceil(self.cols.max(1))
    }
    /// Golpea un pad: activa, fija velocity y apaga su choke group.
    /// Devuelve los índices apagados por choke.
    pub fn strike(&mut self, idx: usize, velocity: f32) -> Vec<usize> {
        let Some(pad) = self.pads.get_mut(idx) else {
            return Vec::new();
        };
        pad.velocity = velocity.clamp(0.05, 1.0);
        pad.active = true;
        self.focused = idx;
        let group = pad.choke_group;
        let mut choked = Vec::new();
        if group != 0 {
            for (i, other) in self.pads.iter_mut().enumerate() {
                if i != idx && other.choke_group == group && other.active {
                    other.active = false;
                    other.velocity = 0.0;
                    choked.push(i);
                }
            }
        }
        choked
    }
    pub fn release(&mut self, idx: usize) {
        if let Some(pad) = self.pads.get_mut(idx) {
            pad.active = false;
            pad.velocity = 0.0;
        }
    }
    pub fn release_all(&mut self) {
        for pad in &mut self.pads {
            pad.active = false;
            pad.velocity = 0.0;
        }
    }
    /// Teclado: flechas mueven el foco, espacio/enter golpea.
    pub fn key(&mut self, key: &str) -> bool {
        let n = self.pads.len();
        if n == 0 {
            return false;
        }
        match key {
            "ArrowRight" => self.focused = (self.focused + 1).min(n - 1),
            "ArrowLeft" => self.focused = self.focused.saturating_sub(1),
            "ArrowDown" => self.focused = (self.focused + self.cols).min(n - 1),
            "ArrowUp" => self.focused = self.focused.saturating_sub(self.cols),
            " " | "Space" | "Enter" => {
                self.strike(self.focused, 0.9);
            }
            _ => return false,
        }
        true
    }
}
