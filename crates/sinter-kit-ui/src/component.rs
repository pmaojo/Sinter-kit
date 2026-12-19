//! Modelo de componentes y panel: lo que el DSL declara y el dibujo consume.

use crate::color::Color;
use crate::display::Rect;
use crate::param::ParamSpec;

/// Modelos de knob pedidos por Pelayo (referencias 2026-12-18).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnobModel {
    /// Puntero clásico negro con línea blanca.
    ChickenHead,
    /// Cilíndrico moleteado, tapa de aluminio cepillado.
    KnurledAlu,
    /// Falda graduada 0-10 de aluminio.
    Skirted,
    /// Estrella de baquelita grande con línea blanca.
    StarBakelite,
    /// Mini con cap de color intercambiable.
    MiniColor(Color),
}

impl KnobModel {
    /// Nombre en el DSL/YAML.
    #[must_use]
    pub fn from_name(name: &str, color: Option<Color>) -> Option<KnobModel> {
        match name {
            "chicken_head" => Some(Self::ChickenHead),
            "knurled_alu" => Some(Self::KnurledAlu),
            "skirted" => Some(Self::Skirted),
            "star_bakelite" => Some(Self::StarBakelite),
            "mini_color" => Some(Self::MiniColor(color.unwrap_or(Color::rgb(210, 52, 44)))),
            _ => None,
        }
    }
}

/// Modelos de fader pedidos por Pelayo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaderModel {
    /// Cap cóncavo estriado de mesa de mezclas.
    MixerConcave,
    /// Cap robusto negro con línea de color.
    ChunkyColor(Color),
    /// Banco de panel: cuatro faders con serigrafía F1-F4.
    PanelBank,
}

impl FaderModel {
    #[must_use]
    pub fn from_name(name: &str, color: Option<Color>) -> Option<FaderModel> {
        match name {
            "mixer_concave" => Some(Self::MixerConcave),
            "chunky_color" => Some(Self::ChunkyColor(color.unwrap_or(Color::rgb(232, 140, 48)))),
            "panel_bank" => Some(Self::PanelBank),
            _ => None,
        }
    }
}

/// Variantes de color del interruptor balancín (rocker).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RockerModel {
    Orange,
    Teal,
    Custom(Color),
}

impl RockerModel {
    #[must_use]
    pub fn color(self) -> Color {
        match self {
            Self::Orange => Color::rgb(238, 106, 32),
            Self::Teal => Color::rgb(62, 143, 138),
            Self::Custom(c) => c,
        }
    }
    #[must_use]
    pub fn from_name(name: &str, color: Option<Color>) -> Option<RockerModel> {
        match name {
            "orange" => Some(Self::Orange),
            "teal" => Some(Self::Teal),
            "custom" => Some(Self::Custom(color.unwrap_or(Color::rgb(238, 106, 32)))),
            _ => None,
        }
    }
}

/// Tipo de componente con su modelo visual.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ComponentKind {
    Knob(KnobModel),
    Fader(FaderModel),
    /// VU doble crema, bisel negro, zona roja. Valor = posición aguja L.
    VuTwin,
    Button(Color),
    /// Interruptor balancín on/off; valor 0 o 1.
    Rocker(RockerModel),
}

/// Un componente declarado: identidad, etiqueta, binding y valor.
#[derive(Debug, Clone, PartialEq)]
pub struct Component {
    pub id: String,
    pub label: String,
    /// Ruta del parámetro enlazado, p. ej. `filter.cutoff`.
    pub binding: Option<String>,
    pub kind: ComponentKind,
    /// Valor normalizado 0..=1 (en VU: posición de la aguja izquierda).
    pub value: f32,
    /// Segundo canal en VU doble.
    pub value_r: f32,
    pub default: f32,
    pub param: ParamSpec,
}

impl Component {
    #[must_use]
    pub fn new(id: &str, kind: ComponentKind) -> Component {
        Component {
            id: id.into(),
            label: id.to_uppercase(),
            binding: None,
            kind,
            value: 0.5,
            value_r: 0.5,
            default: 0.5,
            param: ParamSpec::default(),
        }
    }
    /// Tamaño de celda de layout según el tipo.
    #[must_use]
    pub fn cell_size(&self) -> (f32, f32) {
        match self.kind {
            ComponentKind::Knob(KnobModel::MiniColor(_)) => (74.0, 104.0),
            ComponentKind::Knob(KnobModel::StarBakelite) => (132.0, 150.0),
            ComponentKind::Knob(_) => (112.0, 134.0),
            ComponentKind::Fader(FaderModel::PanelBank) => (210.0, 196.0),
            ComponentKind::Fader(_) => (84.0, 196.0),
            ComponentKind::VuTwin => (300.0, 150.0),
            ComponentKind::Button(_) | ComponentKind::Rocker(_) => (84.0, 104.0),
        }
    }
    /// Ángulo del indicador de knob: -135°..=+135°.
    #[must_use]
    pub fn knob_angle(&self) -> f32 {
        -135.0 + self.value.clamp(0.0, 1.0) * 270.0
    }
}

/// Panel: título, tema por nombre y filas de componentes.
#[derive(Debug, Clone, PartialEq)]
pub struct Panel {
    pub title: String,
    pub theme_name: String,
    pub rows: Vec<Vec<Component>>,
    /// Laterales de madera (cheeks) a ambos lados del panel.
    pub wood_cheeks: bool,
    /// Etiqueta de sección por fila (`None` = fila sin sección).
    pub row_sections: Vec<Option<String>>,
}

/// Separación entre celdas y margen del panel.
pub const GAP: f32 = 14.0;
pub const MARGIN: f32 = 26.0;
pub const TITLE_H: f32 = 44.0;
pub const CHEEK_W: f32 = 36.0;
pub const SECTION_H: f32 = 30.0;

impl Panel {
    #[must_use]
    pub fn new(title: &str) -> Panel {
        Panel {
            title: title.into(),
            theme_name: "classic".into(),
            rows: Vec::new(),
            wood_cheeks: false,
            row_sections: Vec::new(),
        }
    }
    /// Etiqueta de sección de una fila, si la tiene.
    #[must_use]
    pub fn section(&self, row: usize) -> Option<&str> {
        self.row_sections.get(row).and_then(|s| s.as_deref())
    }
    fn cheek_w(&self) -> f32 {
        if self.wood_cheeks {
            CHEEK_W
        } else {
            0.0
        }
    }
    /// Tamaño total del panel según el layout por filas.
    #[must_use]
    pub fn size(&self) -> (f32, f32) {
        let mut w = 0.0f32;
        let mut h = TITLE_H;
        for (i, row) in self.rows.iter().enumerate() {
            if self.section(i).is_some() {
                h += SECTION_H;
            }
            let row_w: f32 = row.iter().map(|c| c.cell_size().0).sum::<f32>()
                + GAP * (row.len().saturating_sub(1)) as f32;
            let row_h = row.iter().map(|c| c.cell_size().1).fold(0.0, f32::max);
            w = w.max(row_w);
            h += row_h + GAP;
        }
        (w + MARGIN * 2.0 + self.cheek_w() * 2.0, h + MARGIN)
    }
    /// Rectángulo de cada componente, en orden de filas.
    #[must_use]
    pub fn layout(&self) -> Vec<Rect> {
        let mut rects = Vec::new();
        let mut y = TITLE_H;
        for (i, row) in self.rows.iter().enumerate() {
            if self.section(i).is_some() {
                y += SECTION_H;
            }
            let row_h = row.iter().map(|c| c.cell_size().1).fold(0.0, f32::max);
            let mut x = MARGIN + self.cheek_w();
            for c in row {
                let (w, h) = c.cell_size();
                rects.push(Rect::new(x, y + (row_h - h) / 2.0, w, h));
                x += w + GAP;
            }
            y += row_h + GAP;
        }
        rects
    }
    /// Busca un componente por id.
    pub fn get_mut(&mut self, id: &str) -> Option<&mut Component> {
        self.rows.iter_mut().flatten().find(|c| c.id == id)
    }
    /// Valida ids únicos y valores en rango; error legible si no.
    pub fn validate(&self) -> Result<(), String> {
        if self.row_sections.len() > self.rows.len() {
            return Err("más secciones que filas en el panel".into());
        }
        let mut seen = std::collections::HashSet::new();
        for c in self.rows.iter().flatten() {
            if c.id.is_empty() {
                return Err("componente sin id".into());
            }
            if !seen.insert(c.id.clone()) {
                return Err(format!("id de componente duplicado: '{}'", c.id));
            }
            if !(0.0..=1.0).contains(&c.value) || !c.value.is_finite() {
                return Err(format!("valor fuera de 0..=1 en '{}': {}", c.id, c.value));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_and_validation() {
        let mut p = Panel::new("T");
        p.rows.push(vec![
            Component::new("a", ComponentKind::Knob(KnobModel::ChickenHead)),
            Component::new("b", ComponentKind::VuTwin),
        ]);
        assert_eq!(p.layout().len(), 2);
        assert!(p.validate().is_ok());
        p.rows[0].push(Component::new(
            "a",
            ComponentKind::Button(Color::rgb(0, 0, 0)),
        ));
        assert!(p.validate().is_err());
    }
}
