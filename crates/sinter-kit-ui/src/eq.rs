//! EQ paramétrico: bandas shelf/peak/highpass y respuesta en magnitud
//! calculada desde los coeficientes biquad RBJ de verdad (la misma
//! fórmula que procesaría el audio), no una curva dibujada a ojo.

/// Tipo de banda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BandKind {
    HighPass,
    LowShelf,
    Peak,
    HighShelf,
}

impl BandKind {
    #[must_use]
    pub fn from_name(name: &str) -> Option<BandKind> {
        match name {
            "highpass" | "hp" => Some(Self::HighPass),
            "lowshelf" | "low_shelf" => Some(Self::LowShelf),
            "peak" | "bell" => Some(Self::Peak),
            "highshelf" | "high_shelf" => Some(Self::HighShelf),
            _ => None,
        }
    }
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::HighPass => "HP",
            Self::LowShelf => "LS",
            Self::Peak => "PK",
            Self::HighShelf => "HS",
        }
    }
}

/// Una banda: frecuencia, ganancia dB y Q.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EqBand {
    pub kind: BandKind,
    pub freq: f32,
    pub gain_db: f32,
    pub q: f32,
    pub enabled: bool,
}

impl EqBand {
    #[must_use]
    pub fn new(kind: BandKind, freq: f32, gain_db: f32, q: f32) -> Self {
        Self {
            kind,
            freq: freq.clamp(20.0, 20_000.0),
            gain_db: gain_db.clamp(-18.0, 18.0),
            q: q.clamp(0.3, 12.0),
            enabled: true,
        }
    }
    /// Coeficientes biquad RBJ normalizados (b0,b1,b2,a1,a2).
    #[must_use]
    pub fn coeffs(&self, sample_rate: f32) -> [f64; 5] {
        let f = f64::from(self.freq.clamp(10.0, sample_rate * 0.49));
        let w = 2.0 * std::f64::consts::PI * f / f64::from(sample_rate);
        let (sin, cos) = (w.sin(), w.cos());
        let alpha = sin / (2.0 * f64::from(self.q.max(0.05)));
        let a = 10f64.powf(f64::from(self.gain_db) / 40.0);
        let (b0, b1, b2, a0, a1, a2) = match self.kind {
            BandKind::Peak => (
                1.0 + alpha * a,
                -2.0 * cos,
                1.0 - alpha * a,
                1.0 + alpha / a,
                -2.0 * cos,
                1.0 - alpha / a,
            ),
            BandKind::LowShelf => {
                let s = 2.0 * a.sqrt() * alpha;
                (
                    a * ((a + 1.0) - (a - 1.0) * cos + s),
                    2.0 * a * ((a - 1.0) - (a + 1.0) * cos),
                    a * ((a + 1.0) - (a - 1.0) * cos - s),
                    (a + 1.0) + (a - 1.0) * cos + s,
                    -2.0 * ((a - 1.0) + (a + 1.0) * cos),
                    (a + 1.0) + (a - 1.0) * cos - s,
                )
            }
            BandKind::HighShelf => {
                let s = 2.0 * a.sqrt() * alpha;
                (
                    a * ((a + 1.0) + (a - 1.0) * cos + s),
                    -2.0 * a * ((a - 1.0) + (a + 1.0) * cos),
                    a * ((a + 1.0) + (a - 1.0) * cos - s),
                    (a + 1.0) - (a - 1.0) * cos + s,
                    2.0 * ((a - 1.0) - (a + 1.0) * cos),
                    (a + 1.0) - (a - 1.0) * cos - s,
                )
            }
            BandKind::HighPass => (
                (1.0 + cos) / 2.0,
                -(1.0 + cos),
                (1.0 + cos) / 2.0,
                1.0 + alpha,
                -2.0 * cos,
                1.0 - alpha,
            ),
        };
        [b0 / a0, b1 / a0, b2 / a0, a1 / a0, a2 / a0]
    }
    /// Magnitud en dB a una frecuencia, desde los coeficientes.
    #[must_use]
    pub fn response_db(&self, freq: f32, sample_rate: f32) -> f32 {
        if !self.enabled {
            return 0.0;
        }
        let [b0, b1, b2, a1, a2] = self.coeffs(sample_rate);
        let w = 2.0 * std::f64::consts::PI * f64::from(freq) / f64::from(sample_rate);
        let (c1, s1) = (w.cos(), -w.sin());
        let (c2, s2) = ((2.0 * w).cos(), -(2.0 * w).sin());
        let num = (b0 + b1 * c1 + b2 * c2).hypot(b1 * s1 + b2 * s2);
        let den = (1.0 + a1 * c1 + a2 * c2).hypot(a1 * s1 + a2 * s2);
        (20.0 * (num / den.max(1e-12)).log10()) as f32
    }
}

/// Documento EQ: bandas + rango de dibujo.
#[derive(Debug, Clone, PartialEq)]
pub struct EqDoc {
    pub bands: Vec<EqBand>,
    pub sample_rate: f32,
    /// Rango vertical ±dB del editor.
    pub range_db: f32,
    pub selected: Option<usize>,
}

impl Default for EqDoc {
    fn default() -> Self {
        Self {
            bands: vec![
                EqBand::new(BandKind::HighPass, 60.0, 0.0, 0.7),
                EqBand::new(BandKind::LowShelf, 150.0, 2.0, 0.8),
                EqBand::new(BandKind::Peak, 800.0, -3.0, 1.2),
                EqBand::new(BandKind::Peak, 3_500.0, 2.5, 1.0),
                EqBand::new(BandKind::HighShelf, 9_000.0, 3.0, 0.8),
            ],
            sample_rate: 48_000.0,
            range_db: 15.0,
            selected: None,
        }
    }
}

impl EqDoc {
    /// Respuesta total en dB: suma de bandas en cascada.
    #[must_use]
    pub fn response_db(&self, freq: f32) -> f32 {
        self.bands
            .iter()
            .map(|b| b.response_db(freq, self.sample_rate))
            .sum()
    }
    /// Arrastra el nodo de una banda a frecuencia/ganancia nuevas.
    pub fn drag_band(&mut self, idx: usize, freq: f32, gain_db: f32) {
        if let Some(band) = self.bands.get_mut(idx) {
            band.freq = freq.clamp(20.0, 20_000.0);
            if band.kind != BandKind::HighPass {
                band.gain_db = gain_db.clamp(-self.range_db, self.range_db);
            }
            self.selected = Some(idx);
        }
    }
    /// Rueda sobre un nodo: ajusta Q.
    pub fn adjust_q(&mut self, idx: usize, factor: f32) {
        if let Some(band) = self.bands.get_mut(idx) {
            band.q = (band.q * factor).clamp(0.3, 12.0);
            self.selected = Some(idx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn response_matches_band_gain() {
        let peak = EqBand::new(BandKind::Peak, 1_000.0, 6.0, 1.0);
        assert!((peak.response_db(1_000.0, 48_000.0) - 6.0).abs() < 0.15);
        assert!(peak.response_db(100.0, 48_000.0).abs() < 0.4);
        let hp = EqBand::new(BandKind::HighPass, 100.0, 0.0, 0.7);
        assert!(hp.response_db(25.0, 48_000.0) < -12.0);
        assert!(hp.response_db(1_000.0, 48_000.0).abs() < 0.1);
        let mut doc = EqDoc::default();
        doc.drag_band(2, 1_200.0, -5.0);
        assert_eq!(doc.bands[2].freq, 1_200.0);
        assert!(doc.response_db(1_200.0) < -3.0);
    }
}
