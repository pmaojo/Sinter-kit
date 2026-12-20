//! Campo numérico editable de la capa aplicación.

/// Campo numérico: arrastre vertical, tecleo con Enter/Esc, flechas.
#[derive(Debug, Clone, PartialEq)]
pub struct NumberFieldDoc {
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub unit: String,
    pub decimals: u8,
    /// Buffer de tecleo; `Some` mientras se edita.
    pub editing: Option<String>,
}

impl Default for NumberFieldDoc {
    fn default() -> Self {
        Self {
            value: 120.0,
            min: 20.0,
            max: 400.0,
            step: 1.0,
            unit: "BPM".into(),
            decimals: 0,
            editing: None,
        }
    }
}

impl NumberFieldDoc {
    #[must_use]
    pub fn new(value: f64, min: f64, max: f64, step: f64, unit: &str) -> Self {
        let mut doc = Self {
            value,
            min,
            max,
            step: step.abs().max(f64::EPSILON),
            unit: unit.into(),
            decimals: 0,
            editing: None,
        };
        doc.set_value(value);
        doc
    }
    pub fn set_value(&mut self, value: f64) {
        self.value = value.clamp(self.min.min(self.max), self.min.max(self.max));
    }
    pub fn nudge(&mut self, steps: f64, fine: bool) {
        let factor = if fine { 0.1 } else { 1.0 };
        self.set_value(self.value + steps * self.step * factor);
    }
    /// Arrastre vertical: `dy_px` positivo = subir; 2 px por paso.
    pub fn drag(&mut self, start_value: f64, dy_px: f32, fine: bool) {
        let per_px = self.step * if fine { 0.05 } else { 0.5 };
        self.set_value(start_value + f64::from(dy_px) * per_px);
    }
    pub fn begin_edit(&mut self) {
        self.editing = Some(self.value_text());
    }
    /// Tecla durante el tecleo. `true` si confirmó (Enter).
    pub fn edit_key(&mut self, key: &str) -> bool {
        let Some(buf) = &mut self.editing else {
            return false;
        };
        match key {
            "Enter" => {
                if let Ok(v) = buf.replace(',', ".").parse::<f64>() {
                    self.set_value(v);
                }
                self.editing = None;
                true
            }
            "Escape" => {
                self.editing = None;
                false
            }
            "Backspace" => {
                buf.pop();
                false
            }
            k if k.len() == 1
                && k.chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-')) =>
            {
                buf.push_str(k);
                false
            }
            _ => false,
        }
    }
    #[must_use]
    pub fn value_text(&self) -> String {
        format!("{:.*}", usize::from(self.decimals), self.value)
    }
    #[must_use]
    pub fn display_text(&self) -> String {
        match &self.editing {
            Some(buf) => format!("{buf}▏"),
            None if self.unit.is_empty() => self.value_text(),
            None => format!("{} {}", self.value_text(), self.unit),
        }
    }
}
