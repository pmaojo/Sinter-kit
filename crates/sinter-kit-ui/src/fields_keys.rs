//! Teclado y edición en sitio de los campos (impl de `FieldDoc`).

use crate::color::Color;
use crate::fields::{FieldDoc, FieldKind};

impl FieldDoc {
    pub(crate) fn cycle_color(&mut self) {
        const PALETTE: [Color; 6] = crate::theme::PRESET_RAINBOW;
        let next = PALETTE
            .iter()
            .position(|c| *c == self.color)
            .map_or(0, |i| (i + 1) % PALETTE.len());
        self.color = PALETTE[next];
    }
    pub fn begin_edit(&mut self) {
        self.editing = Some(match self.kind {
            FieldKind::Text => self.text.clone(),
            FieldKind::Color => self.color.to_hex(),
            _ => self.format.format(self.value, self.decimals, ""),
        });
    }
    /// Tecla del campo enfocado. `true` si cambió algo.
    pub fn key(&mut self, key: &str, fine: bool) -> bool {
        if self.editing.is_some() {
            return self.edit_key(key);
        }
        let step = self.step.abs().max(f64::EPSILON) * if fine { 0.1 } else { 1.0 };
        if matches!(self.kind, FieldKind::Choice | FieldKind::Select) {
            match key {
                "ArrowDown" | "ArrowRight" => return self.nudge(1.0),
                "ArrowUp" | "ArrowLeft" => return self.nudge(-1.0),
                _ => {}
            }
        }
        match (self.kind, key) {
            (_, "ArrowUp" | "ArrowRight") => self.nudge(step),
            (_, "ArrowDown" | "ArrowLeft") => self.nudge(-step),
            (_, "PageUp") => self.nudge(step * 10.0),
            (_, "PageDown") => self.nudge(-step * 10.0),
            (_, "Home") => self.jump_edge(true),
            (_, "End") => self.jump_edge(false),
            (FieldKind::Switch | FieldKind::Action, " " | "Space" | "Enter") => self.press(0.5),
            (FieldKind::Select, " " | "Space" | "Enter") => {
                if self.open {
                    self.selected = self.highlighted.min(self.options.len().saturating_sub(1));
                    self.open = false;
                } else {
                    self.open = true;
                    self.highlighted = self.selected;
                }
                true
            }
            (FieldKind::Select, "Escape") => {
                self.open = false;
                true
            }
            (FieldKind::Parameter | FieldKind::Text | FieldKind::Color, "Enter" | "F2") => {
                self.begin_edit();
                true
            }
            _ => false,
        }
    }
    fn nudge(&mut self, delta: f64) -> bool {
        match self.kind {
            FieldKind::Choice | FieldKind::Select => {
                if self.options.is_empty() {
                    return false;
                }
                let last = self.options.len() - 1;
                if self.kind == FieldKind::Select && self.open {
                    self.highlighted = (self.highlighted as i64 + delta.signum() as i64)
                        .clamp(0, last as i64) as usize;
                } else {
                    self.selected = (self.selected as i64 + delta.signum() as i64)
                        .clamp(0, last as i64) as usize;
                }
                true
            }
            FieldKind::Switch => {
                self.on = delta > 0.0;
                true
            }
            FieldKind::Range => {
                self.lo = self.clamp(self.lo + delta).min(self.hi);
                self.hi = self.clamp(self.hi + delta).max(self.lo);
                true
            }
            FieldKind::Text | FieldKind::Color | FieldKind::Action => false,
            _ => {
                self.set_value(self.value + delta);
                true
            }
        }
    }
    fn jump_edge(&mut self, start: bool) -> bool {
        match self.kind {
            FieldKind::Choice | FieldKind::Select if !self.options.is_empty() => {
                self.selected = if start { 0 } else { self.options.len() - 1 };
                true
            }
            FieldKind::Parameter | FieldKind::Slider | FieldKind::ValueDisplay => {
                self.set_value(if start { self.min } else { self.max });
                true
            }
            _ => false,
        }
    }
    fn edit_key(&mut self, key: &str) -> bool {
        let Some(buf) = &mut self.editing else {
            return false;
        };
        match key {
            "Enter" if !(self.kind == FieldKind::Text && self.multiline) => {
                let buf = self.editing.take().unwrap_or_default();
                match self.kind {
                    FieldKind::Text => self.text = buf,
                    FieldKind::Color => {
                        if let Some(c) = Color::from_hex(buf.trim()) {
                            self.color = c;
                        }
                    }
                    _ => {
                        if let Some(v) = self.format.parse(&buf) {
                            self.set_value(v);
                        }
                    }
                }
                true
            }
            "Enter" => {
                buf.push('\n');
                true
            }
            "Escape" => {
                self.editing = None;
                true
            }
            "Backspace" => {
                buf.pop();
                true
            }
            k if k.chars().count() == 1 => {
                buf.push_str(k);
                true
            }
            _ => false,
        }
    }
}
