//! Panel: filas de componentes, layout y validación.

use crate::component::Component;
use crate::display::Rect;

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
    use crate::color::Color;
    use crate::component::{ComponentKind, KnobModel};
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
