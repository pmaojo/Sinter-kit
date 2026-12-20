//! Lane de automatización: breakpoints arrastrables con curva por
//! segmento, añadir/quitar puntos y valor bajo el puntero (tooltip).
//! El valor se evalúa en el núcleo: la app lo lee con `value_at`.

/// Un breakpoint: posición en beats, valor 0..=1 y curva hacia el
/// siguiente punto (-1 cóncava fuerte .. 1 convexa fuerte, 0 lineal).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AutomationPoint {
    pub beat: f32,
    pub value: f32,
    pub curve: f32,
}

impl AutomationPoint {
    #[must_use]
    pub fn new(beat: f32, value: f32) -> Self {
        Self {
            beat: beat.max(0.0),
            value: value.clamp(0.0, 1.0),
            curve: 0.0,
        }
    }
}

/// Documento de una lane de automatización.
#[derive(Debug, Clone, PartialEq)]
pub struct AutomationLaneDoc {
    /// Parámetro automatizado, p. ej. `filter.cutoff`.
    pub param: String,
    pub points: Vec<AutomationPoint>,
    pub len_beats: f32,
    pub selected: Option<usize>,
    /// (beat, valor) bajo el puntero para el tooltip; `None` fuera.
    pub hover: Option<(f32, f32)>,
    /// Beat del playhead; negativo = oculto.
    pub playhead_beat: f32,
}

impl Default for AutomationLaneDoc {
    fn default() -> Self {
        Self {
            param: "filter.cutoff".into(),
            points: vec![
                AutomationPoint::new(0.0, 0.25),
                AutomationPoint::new(4.0, 0.8),
                AutomationPoint::new(8.0, 0.45),
                AutomationPoint::new(12.0, 0.9),
                AutomationPoint::new(16.0, 0.6),
            ],
            len_beats: 16.0,
            selected: None,
            hover: None,
            playhead_beat: -1.0,
        }
    }
}

impl AutomationLaneDoc {
    #[must_use]
    pub fn new(param: &str, len_beats: f32) -> Self {
        Self {
            param: param.into(),
            points: Vec::new(),
            len_beats: len_beats.max(1.0),
            selected: None,
            hover: None,
            playhead_beat: -1.0,
        }
    }
    fn sort(&mut self) {
        self.points.sort_by(|a, b| {
            a.beat
                .partial_cmp(&b.beat)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }
    /// Valor interpolado en un beat, con la curva de cada segmento.
    #[must_use]
    pub fn value_at(&self, beat: f32) -> f32 {
        let Some(first) = self.points.first() else {
            return 0.5;
        };
        if beat <= first.beat {
            return first.value;
        }
        for pair in self.points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if beat <= b.beat {
                let span = (b.beat - a.beat).max(f32::EPSILON);
                let t = ((beat - a.beat) / span).clamp(0.0, 1.0);
                // Curva: exponente 2^curve; 0 = lineal.
                let shaped = t.powf(2f32.powf(a.curve.clamp(-1.0, 1.0)));
                return a.value + (b.value - a.value) * shaped;
            }
        }
        self.points.last().map_or(0.5, |p| p.value)
    }
    /// Añade un punto y lo selecciona; devuelve su índice.
    pub fn add_point(&mut self, beat: f32, value: f32) -> usize {
        let p = AutomationPoint::new(beat.min(self.len_beats), value);
        self.points.push(p);
        self.sort();
        let idx = self
            .points
            .iter()
            .position(|q| q.beat == p.beat && q.value == p.value)
            .unwrap_or(0);
        self.selected = Some(idx);
        idx
    }
    /// Mueve un punto sin cruzar a sus vecinos.
    pub fn move_point(&mut self, idx: usize, beat: f32, value: f32) {
        let lo = if idx == 0 {
            0.0
        } else {
            self.points[idx - 1].beat + 0.01
        };
        let hi = self
            .points
            .get(idx + 1)
            .map_or(self.len_beats, |p| p.beat - 0.01);
        if let Some(p) = self.points.get_mut(idx) {
            p.beat = beat.clamp(lo, hi.max(lo));
            p.value = value.clamp(0.0, 1.0);
        }
    }
    /// Curva del segmento que sale del punto `idx`.
    pub fn set_curve(&mut self, idx: usize, curve: f32) {
        if let Some(p) = self.points.get_mut(idx) {
            p.curve = curve.clamp(-1.0, 1.0);
        }
    }
    /// Quita un punto (nunca deja la lane vacía si había uno solo).
    pub fn remove_point(&mut self, idx: usize) -> bool {
        if idx >= self.points.len() || self.points.len() <= 1 {
            return false;
        }
        self.points.remove(idx);
        self.selected = None;
        true
    }
    /// Punto más cercano a (beat, valor) dentro de tolerancias.
    #[must_use]
    pub fn point_near(
        &self,
        beat: f32,
        value: f32,
        beat_tol: f32,
        value_tol: f32,
    ) -> Option<usize> {
        self.points
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                (p.beat - beat).abs() <= beat_tol && (p.value - value).abs() <= value_tol
            })
            .min_by(|(_, a), (_, b)| {
                let da = (a.beat - beat).abs() + (a.value - value).abs();
                let db = (b.beat - beat).abs() + (b.value - value).abs();
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(i, _)| i)
    }
}
