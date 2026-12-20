//! Campos de ajuste (familia fields): un solo documento con la
//! variante declarada. Nombre a la izquierda, valor a la derecha;
//! gesto y teclado editan el mismo estado que dibuja `draw_fields`.
//! Implementación propia sobre el modelo de documentos del kit.

use crate::color::Color;
use crate::value_format::ValueFormat;

/// Variante de campo declarada en DSL/YAML.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    /// Valor tecleado, paso a paso o scrub arrastrando.
    Parameter,
    /// El campo es su slider: relleno hasta el valor.
    Slider,
    /// Pocas opciones en fila, la elegida hundida.
    Choice,
    /// On/off con interruptor al final; pulsar bascula.
    Switch,
    /// Muchas opciones: pulsar abre el menú.
    Select,
    /// Dos extremos con relleno entre ellos.
    Range,
    /// Texto editado en sitio (una o varias líneas).
    Text,
    /// Color como texto hex + muestra que cicla la paleta.
    Color,
    /// Botón único o fila de acciones.
    Action,
    /// Solo lectura: valor formateado (Value Display).
    ValueDisplay,
}

impl FieldKind {
    #[must_use]
    pub fn from_name(name: &str) -> Option<FieldKind> {
        Some(match name {
            "parameter_field" => Self::Parameter,
            "slider_field" => Self::Slider,
            "choice_field" => Self::Choice,
            "switch_field" => Self::Switch,
            "select_field" => Self::Select,
            "range_field" => Self::Range,
            "text_field" => Self::Text,
            "color_field" => Self::Color,
            "action_field" => Self::Action,
            "value_display" => Self::ValueDisplay,
            _ => return None,
        })
    }
}

/// Documento de un campo. Los campos ajenos a la variante se ignoran.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldDoc {
    pub kind: FieldKind,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub unit: String,
    pub decimals: u8,
    pub format: ValueFormat,
    /// Opciones de choice/select o botones de action.
    pub options: Vec<String>,
    pub selected: usize,
    pub on: bool,
    /// Extremos de range (reales, `lo <= hi`).
    pub lo: f64,
    pub hi: f64,
    pub text: String,
    pub multiline: bool,
    pub color: Color,
    /// Menú de select abierto / resaltado.
    pub open: bool,
    pub highlighted: usize,
    /// Buffer de tecleo; `Some` mientras se edita.
    pub editing: Option<String>,
    /// Última acción pulsada (la consume la app).
    pub last_action: Option<String>,
}

impl FieldDoc {
    #[must_use]
    pub fn new(kind: FieldKind) -> FieldDoc {
        let mut doc = FieldDoc {
            kind,
            value: 0.5,
            min: 0.0,
            max: 1.0,
            step: 0.01,
            unit: String::new(),
            decimals: 2,
            format: ValueFormat::Plain,
            options: Vec::new(),
            selected: 0,
            on: false,
            lo: 0.25,
            hi: 0.75,
            text: String::new(),
            multiline: false,
            color: Color::rgb(232, 140, 48),
            open: false,
            highlighted: 0,
            editing: None,
            last_action: None,
        };
        match kind {
            FieldKind::Choice | FieldKind::Select => {
                doc.options = ["Saw", "Square", "Triangle", "Noise"]
                    .iter()
                    .map(|s| (*s).into())
                    .collect();
            }
            FieldKind::Action => doc.options = vec!["Apply".into()],
            FieldKind::Text => doc.text = "Untitled".into(),
            _ => {}
        }
        doc
    }
    pub(crate) fn clamp(&self, v: f64) -> f64 {
        v.clamp(self.min.min(self.max), self.min.max(self.max))
    }
    pub fn set_value(&mut self, v: f64) {
        self.value = self.clamp(v);
    }
    /// Posición normalizada del valor (relleno del slider).
    #[must_use]
    pub fn norm(&self) -> f32 {
        let span = (self.max - self.min).abs().max(f64::EPSILON);
        (((self.value - self.min) / span).clamp(0.0, 1.0)) as f32
    }
    fn value_at_norm(&self, t: f32) -> f64 {
        self.min + (self.max - self.min) * f64::from(t.clamp(0.0, 1.0))
    }
    /// Lectura del valor según formato (o buffer de tecleo).
    #[must_use]
    pub fn display_text(&self) -> String {
        if let Some(buf) = &self.editing {
            return format!("{buf}▏");
        }
        match self.kind {
            FieldKind::Choice | FieldKind::Select => {
                self.options.get(self.selected).cloned().unwrap_or_default()
            }
            FieldKind::Switch => if self.on { "On" } else { "Off" }.into(),
            FieldKind::Range => format!(
                "{} – {}",
                self.format.format(self.lo, self.decimals, &self.unit),
                self.format.format(self.hi, self.decimals, &self.unit)
            ),
            FieldKind::Text => self.text.clone(),
            FieldKind::Color => self.color.to_hex(),
            FieldKind::Action => self.options.join(" · "),
            _ => self.format.format(self.value, self.decimals, &self.unit),
        }
    }
    /// Valor normalizado que viaja en `PanelEvent`.
    #[must_use]
    pub fn event_value(&self) -> f32 {
        match self.kind {
            FieldKind::Switch => f32::from(u8::from(self.on)),
            FieldKind::Choice | FieldKind::Select if self.options.len() > 1 => {
                self.selected as f32 / (self.options.len() - 1) as f32
            }
            FieldKind::Range => {
                let span = (self.max - self.min).abs().max(f64::EPSILON);
                (((self.lo - self.min) / span).clamp(0.0, 1.0)) as f32
            }
            _ => self.norm(),
        }
    }
    /// Pulsación en `t` (0..=1 a lo ancho del campo). `true` si cambió.
    pub fn press(&mut self, t: f32) -> bool {
        match self.kind {
            FieldKind::Slider => {
                self.set_value(self.value_at_norm(t));
                true
            }
            FieldKind::Range => {
                let v = self.value_at_norm(t);
                if (v - self.lo).abs() <= (v - self.hi).abs() {
                    self.lo = v.min(self.hi);
                } else {
                    self.hi = v.max(self.lo);
                }
                true
            }
            FieldKind::Switch => {
                self.on = !self.on;
                true
            }
            FieldKind::Choice if !self.options.is_empty() => {
                // Las opciones ocupan la mitad derecha del campo.
                let n = self.options.len();
                let idx = (((t - 0.5) * 2.0).clamp(0.0, 0.999) * n as f32) as usize;
                self.selected = idx.min(n - 1);
                true
            }
            FieldKind::Select => {
                self.open = !self.open;
                self.highlighted = self.selected;
                true
            }
            FieldKind::Action if !self.options.is_empty() => {
                let n = self.options.len();
                let idx = if n == 1 {
                    0
                } else {
                    (((t - 0.5) * 2.0).clamp(0.0, 0.999) * n as f32) as usize
                };
                self.last_action = Some(self.options[idx.min(n - 1)].clone());
                true
            }
            FieldKind::Color if t > 0.82 => {
                self.cycle_color();
                true
            }
            FieldKind::Parameter | FieldKind::Text | FieldKind::Color => {
                self.begin_edit();
                true
            }
            FieldKind::ValueDisplay | FieldKind::Choice | FieldKind::Action => false,
        }
    }
    /// Scrub/arrastre: parameter y slider siguen el puntero o el delta.
    pub fn drag(&mut self, start_value: f64, dx_px: f32, dy_px: f32, fine: bool) {
        let span = (self.max - self.min).abs();
        let per_px = span / 240.0 * if fine { 0.1 } else { 1.0 };
        match self.kind {
            FieldKind::Parameter | FieldKind::ValueDisplay => {
                self.set_value(start_value + f64::from(dx_px - dy_px) * per_px);
            }
            FieldKind::Slider => {
                self.set_value(start_value + f64::from(dx_px) * per_px);
            }
            FieldKind::Range => {
                let v = start_value + f64::from(dx_px) * per_px;
                if (start_value - self.lo).abs() <= (start_value - self.hi).abs() {
                    self.lo = self.clamp(v).min(self.hi);
                } else {
                    self.hi = self.clamp(v).max(self.lo);
                }
            }
            _ => {}
        }
    }
}
