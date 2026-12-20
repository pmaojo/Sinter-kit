//! Plot genérico: curva o barras normalizadas 0..=1 con ejes
//! etiquetados. Lo usan los paneles de dispositivo (transferencia,
//! respuesta, ecos, modulación, imagen estéreo); los puntos los
//! calcula quien declara el panel, el dibujo solo los pinta.

/// Documento de un plot.
#[derive(Debug, Clone, PartialEq)]
pub struct PlotDoc {
    pub title: String,
    pub x_label: String,
    pub y_label: String,
    /// Puntos (x, y) normalizados 0..=1, ordenados por x.
    pub points: Vec<(f32, f32)>,
    /// Barras verticales en vez de línea (ecos, imagen estéreo).
    pub bars: bool,
    /// Línea de referencia horizontal (p. ej. 0 dB), si la hay.
    pub reference_y: Option<f32>,
}
impl Default for PlotDoc {
    fn default() -> Self {
        Self {
            title: String::new(),
            x_label: String::new(),
            y_label: String::new(),
            points: vec![(0.0, 0.0), (1.0, 1.0)],
            bars: false,
            reference_y: None,
        }
    }
}
impl PlotDoc {
    #[must_use]
    pub fn new(title: &str, x_label: &str, y_label: &str, points: Vec<(f32, f32)>) -> Self {
        Self {
            title: title.into(),
            x_label: x_label.into(),
            y_label: y_label.into(),
            points: points
                .into_iter()
                .map(|(x, y)| (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)))
                .collect(),
            bars: false,
            reference_y: None,
        }
    }
    #[must_use]
    pub fn bars(mut self) -> Self {
        self.bars = true;
        self
    }
    #[must_use]
    pub fn reference(mut self, y: f32) -> Self {
        self.reference_y = Some(y.clamp(0.0, 1.0));
        self
    }
}
