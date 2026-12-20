//! Scrubber: tira de seek con regla, loop, cues y arrastre tipo
//! jog/shuttle — arrastrar en horizontal busca; alejarse en vertical
//! del punto de agarre afina la velocidad (scrub fino de DAW).
//! Modelo en beats; el host sincroniza posición y reproducción.

/// Un marcador cue en la tira.
#[derive(Debug, Clone, PartialEq)]
pub struct Cue {
    pub beat: f32,
    pub label: String,
}

/// Documento del scrubber.
#[derive(Debug, Clone, PartialEq)]
pub struct ScrubberDoc {
    pub len_beats: f32,
    pub position_beats: f32,
    pub loop_region: Option<(f32, f32)>,
    pub cues: Vec<Cue>,
    pub playing: bool,
    /// Cue seleccionado (teclado salta entre cues).
    pub selected_cue: Option<usize>,
    /// Posición al agarrar y Y de agarre (gesto en curso).
    grab: Option<(f32, f32)>,
}

impl Default for ScrubberDoc {
    fn default() -> Self {
        Self {
            len_beats: 64.0,
            position_beats: 0.0,
            loop_region: Some((16.0, 32.0)),
            cues: vec![
                Cue {
                    beat: 0.0,
                    label: "Intro".into(),
                },
                Cue {
                    beat: 16.0,
                    label: "Verse".into(),
                },
                Cue {
                    beat: 32.0,
                    label: "Chorus".into(),
                },
                Cue {
                    beat: 48.0,
                    label: "Bridge".into(),
                },
            ],
            playing: false,
            selected_cue: None,
            grab: None,
        }
    }
}

impl ScrubberDoc {
    #[must_use]
    pub fn new(len_beats: f32) -> Self {
        Self {
            len_beats: len_beats.max(1.0),
            ..Self::default()
        }
    }

    /// Seek absoluto acotado a la longitud.
    pub fn seek(&mut self, beat: f32) {
        self.position_beats = beat.clamp(0.0, self.len_beats);
    }
    /// Seek relativo (flechas: compás; fino: beat).
    pub fn seek_by(&mut self, delta_beats: f32) {
        self.seek(self.position_beats + delta_beats);
    }
    /// Fracción 0..=1 de la posición (para el host y el dibujo).
    #[must_use]
    pub fn fraction(&self) -> f32 {
        (self.position_beats / self.len_beats.max(1.0)).clamp(0.0, 1.0)
    }
    pub fn seek_fraction(&mut self, fraction: f32) {
        self.seek(fraction.clamp(0.0, 1.0) * self.len_beats);
    }

    /// Agarra el cabezal: guarda posición y Y para el scrub fino.
    pub fn grab(&mut self, y_px: f32) {
        self.grab = Some((self.position_beats, y_px));
    }
    /// Arrastra: `dx_px` desde el agarre sobre un ancho de tira;
    /// alejarse en vertical divide la velocidad (hasta ×0,05).
    pub fn drag(&mut self, dx_px: f32, y_px: f32, width_px: f32) {
        let Some((start_beat, grab_y)) = self.grab else {
            return;
        };
        let fine = 1.0 / (1.0 + (y_px - grab_y).abs() / 40.0);
        let beats = dx_px / width_px.max(1.0) * self.len_beats * fine;
        self.seek(start_beat + beats);
    }
    pub fn release(&mut self) {
        self.grab = None;
    }
    #[must_use]
    pub fn scrubbing(&self) -> bool {
        self.grab.is_some()
    }

    /// Salta al cue siguiente/anterior desde la posición.
    pub fn step_cue(&mut self, delta: i32) -> bool {
        if self.cues.is_empty() {
            return false;
        }
        let mut sorted: Vec<usize> = (0..self.cues.len()).collect();
        sorted.sort_by(|&a, &b| self.cues[a].beat.total_cmp(&self.cues[b].beat));
        let current = sorted
            .iter()
            .rposition(|&i| self.cues[i].beat <= self.position_beats + 1e-4)
            .unwrap_or(0) as i32;
        let next = (current + delta).clamp(0, sorted.len() as i32 - 1) as usize;
        let idx = sorted[next];
        self.selected_cue = Some(idx);
        self.seek(self.cues[idx].beat);
        true
    }

    /// Fija el loop alrededor de la posición (un compás por defecto).
    pub fn set_loop_around(&mut self, len_beats: f32) {
        let start = (self.position_beats / len_beats).floor() * len_beats;
        self.loop_region = Some((start, (start + len_beats).min(self.len_beats)));
    }
    pub fn clear_loop(&mut self) {
        self.loop_region = None;
    }
    /// Avanza si reproduce, envolviendo en el loop.
    pub fn tick(&mut self, dt_beats: f32) {
        if !self.playing || self.scrubbing() {
            return;
        }
        self.position_beats += dt_beats;
        if let Some((a, b)) = self.loop_region {
            if self.position_beats >= b && b > a {
                self.position_beats = a + (self.position_beats - a) % (b - a);
            }
        }
        if self.position_beats >= self.len_beats {
            self.position_beats = self.len_beats;
            self.playing = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seek_scrub_cues_and_loop() {
        let mut doc = ScrubberDoc::new(64.0);
        doc.seek_fraction(0.5);
        assert_eq!(doc.position_beats, 32.0);
        doc.grab(100.0);
        doc.drag(160.0, 100.0, 640.0); // cuarto de tira = 16 beats
        assert_eq!(doc.position_beats, 48.0);
        doc.drag(160.0, 260.0, 640.0); // lejos en vertical: fino
        assert!(doc.position_beats < 36.0);
        doc.release();
        doc.seek(0.0);
        assert!(doc.step_cue(1));
        assert_eq!(doc.position_beats, 16.0);
        doc.playing = true;
        doc.seek(31.5);
        doc.tick(1.0);
        assert_eq!(doc.position_beats, 16.5, "envuelve en el loop");
    }
}
