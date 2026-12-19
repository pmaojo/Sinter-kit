//! Secuenciador de 16 pasos: tempo, swing, gate y slide.

use crate::acid::AcidEngine;

impl AcidEngine {
    /// Nota manual (teclado/MIDI): suena mientras se mantiene y el
    /// secuenciador cede la voz.
    pub fn manual_on(&mut self, note: u8, accent: bool) {
        self.manual_note = Some(note);
        self.manual_hold = true;
        self.trigger(note, accent, false);
        self.gate_left = f32::INFINITY;
    }

    /// Preescucha desde el piano de edición: gate corto y la voz
    /// vuelve al secuenciador sola. Sin esto la nota manual quedaba
    /// clavada (gate infinito sin note-off del panel) y el
    /// secuenciador cedía la voz para siempre.
    pub fn preview_on(&mut self, note: u8) {
        self.manual_note = Some(note);
        self.manual_hold = false;
        self.trigger(note, false, false);
        self.gate_left = 0.3 * 48_000.0;
    }

    /// ¿Hay nota manual/preescucha ocupando la voz?
    #[must_use]
    pub fn manual_active(&self) -> bool {
        self.manual_note.is_some()
    }

    pub fn manual_off(&mut self, note: u8) {
        if self.manual_note == Some(note) {
            self.manual_note = None;
            self.manual_hold = false;
            self.gate_on = false;
        }
    }

    pub(crate) fn advance_step(&mut self, sample_rate: f32) {
        let step = self.pattern[self.step];
        let base = sample_rate * 60.0 / self.params.tempo.clamp(40.0, 300.0) / 4.0;
        // Swing: los pasos impares llegan tarde, el par conserva total.
        let swing = self.params.swing.clamp(0.0, 1.0) * 0.45;
        let len = if !self.step.is_multiple_of(2) {
            base * (1.0 - swing)
        } else {
            base * (1.0 + swing)
        };
        self.samples_to_step = len;
        if self.manual_note.is_none() {
            if step.gate {
                self.trigger(step.note, step.accent, step.slide);
                // Gate ~55 % del paso; si el siguiente desliza, se
                // mantiene abierto para que el glide tenga señal.
                let next = self.pattern[(self.step + 1) % 16];
                self.gate_left = if next.gate && next.slide {
                    len * 1.05
                } else {
                    len * 0.55
                };
            } else if !step.slide {
                self.gate_left = 0.0;
                self.gate_on = false;
            }
        }
        self.step = (self.step + 1) % 16;
    }

    /// Paso que suena ahora (para LED/playhead), 0..16.
    #[must_use]
    pub fn current_step(&self) -> usize {
        (self.step + 15) % 16
    }
}
