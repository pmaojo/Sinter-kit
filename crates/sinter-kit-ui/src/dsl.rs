//! DSL v1 en Rust: builder tipado y macro `panel!` que compilan al mismo
//! modelo que el cargador YAML. El DSL declara; no programa.

use crate::color::Color;
use crate::component::{Component, ComponentKind, FaderModel, KnobModel, Panel, RockerModel};

/// Builder de un componente dentro de una fila.
pub struct ComponentBuilder {
    comp: Component,
}

impl ComponentBuilder {
    #[must_use]
    pub fn label(mut self, label: &str) -> Self {
        self.comp.label = label.into();
        self
    }
    #[must_use]
    pub fn bind(mut self, binding: &str) -> Self {
        self.comp.binding = Some(binding.into());
        self
    }
    #[must_use]
    pub fn value(mut self, value: f32) -> Self {
        self.comp.value = value.clamp(0.0, 1.0);
        self
    }
    #[must_use]
    pub fn value_r(mut self, value: f32) -> Self {
        self.comp.value_r = value.clamp(0.0, 1.0);
        self
    }
    #[must_use]
    pub fn default(mut self, default: f32) -> Self {
        self.comp.default = default.clamp(0.0, 1.0);
        self
    }
    #[must_use]
    pub fn build(self) -> Component {
        self.comp
    }
}

/// Builder de fila: añade componentes con modelo y binding.
#[derive(Default)]
pub struct RowBuilder {
    comps: Vec<Component>,
}

impl RowBuilder {
    fn add(&mut self, id: &str, kind: ComponentKind) -> &mut Self {
        self.comps.push(Component::new(id, kind));
        self
    }
    fn last(&mut self) -> &mut Component {
        self.comps.last_mut().expect("componente recién añadido")
    }
    pub fn knob(&mut self, id: &str, model: KnobModel) -> &mut Self {
        self.add(id, ComponentKind::Knob(model))
    }
    pub fn fader(&mut self, id: &str, model: FaderModel) -> &mut Self {
        self.add(id, ComponentKind::Fader(model))
    }
    pub fn vu_twin(&mut self, id: &str) -> &mut Self {
        self.add(id, ComponentKind::VuTwin)
    }
    pub fn button(&mut self, id: &str, color: Color) -> &mut Self {
        self.add(id, ComponentKind::Button(color))
    }
    pub fn rocker(&mut self, id: &str, model: RockerModel) -> &mut Self {
        self.add(id, ComponentKind::Rocker(model))
    }
    /// Etiqueta del último componente añadido.
    pub fn label(&mut self, label: &str) -> &mut Self {
        self.last().label = label.into();
        self
    }
    /// Binding del último componente añadido.
    pub fn bind(&mut self, binding: &str) -> &mut Self {
        self.last().binding = Some(binding.into());
        self
    }
    /// Valor del último componente añadido.
    pub fn value(&mut self, value: f32) -> &mut Self {
        self.last().value = value.clamp(0.0, 1.0);
        self
    }
    /// Segundo canal (VU) del último componente.
    pub fn value_r(&mut self, value: f32) -> &mut Self {
        self.last().value_r = value.clamp(0.0, 1.0);
        self
    }
}

/// Builder de panel.
pub struct PanelBuilder {
    panel: Panel,
}

impl PanelBuilder {
    #[must_use]
    pub fn new(title: &str) -> Self {
        Self {
            panel: Panel::new(title),
        }
    }
    #[must_use]
    pub fn theme(mut self, theme_name: &str) -> Self {
        self.panel.theme_name = theme_name.into();
        self
    }
    #[must_use]
    pub fn wood_cheeks(mut self, on: bool) -> Self {
        self.panel.wood_cheeks = on;
        self
    }
    #[must_use]
    pub fn row(mut self, build: impl FnOnce(&mut RowBuilder)) -> Self {
        let mut row = RowBuilder::default();
        build(&mut row);
        self.panel.rows.push(row.comps);
        self.panel.row_sections.push(None);
        self
    }
    /// Fila con etiqueta de sección serigrafiada sobre ella.
    #[must_use]
    pub fn section_row(mut self, name: &str, build: impl FnOnce(&mut RowBuilder)) -> Self {
        let mut row = RowBuilder::default();
        build(&mut row);
        self.panel.rows.push(row.comps);
        self.panel.row_sections.push(Some(name.into()));
        self
    }
    /// Cierra y valida; error legible si el panel es inválido.
    pub fn build(self) -> Result<Panel, String> {
        self.panel.validate()?;
        Ok(self.panel)
    }
}

/// DSL declarativo de panel. Ejemplo:
///
/// ```ignore
/// let panel = panel! {
///     title: "SINTER KIT",
///     theme: "classic",
///     row {
///         knob cutoff ChickenHead label "CUTOFF" bind "filter.cutoff" value 0.72;
///         vu master label "MASTER" value 0.8 value_r 0.74;
///     }
/// };
/// ```
#[macro_export]
macro_rules! panel {
    (title: $title:expr, theme: $theme:expr, $(row { $($body:tt)* })+) => {{
        let mut builder = $crate::dsl::PanelBuilder::new($title).theme($theme);
        $(builder = builder.row(|r| { $crate::panel_row!(r, $($body)*); });)+
        builder.build()
    }};
}

/// Interno de `panel!`: una fila de declaraciones terminadas en `;`.
#[macro_export]
macro_rules! panel_row {
    ($r:expr,) => {};
    ($r:expr, knob $id:ident $model:ident $($rest:tt)*) => {
        $r.knob(stringify!($id), $crate::component::KnobModel::$model);
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, knob_color $id:ident ($color:expr) $($rest:tt)*) => {
        $r.knob(stringify!($id), $crate::component::KnobModel::MiniColor($color));
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, fader $id:ident $model:ident $($rest:tt)*) => {
        $r.fader(stringify!($id), $crate::component::FaderModel::$model);
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, fader_color $id:ident ($color:expr) $($rest:tt)*) => {
        $r.fader(stringify!($id), $crate::component::FaderModel::ChunkyColor($color));
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, vu $id:ident $($rest:tt)*) => {
        $r.vu_twin(stringify!($id));
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, rocker $id:ident $model:ident $($rest:tt)*) => {
        $r.rocker(stringify!($id), $crate::component::RockerModel::$model);
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, button $id:ident ($color:expr) $($rest:tt)*) => {
        $r.button(stringify!($id), $color);
        $crate::panel_attrs!($r, $($rest)*);
    };
}

/// Interno: atributos `label/bind/value/value_r` hasta el `;`.
#[macro_export]
macro_rules! panel_attrs {
    ($r:expr, label $v:literal $($rest:tt)*) => { $r.label($v); $crate::panel_attrs!($r, $($rest)*); };
    ($r:expr, bind $v:literal $($rest:tt)*) => { $r.bind($v); $crate::panel_attrs!($r, $($rest)*); };
    ($r:expr, value $v:literal $($rest:tt)*) => { $r.value($v); $crate::panel_attrs!($r, $($rest)*); };
    ($r:expr, value_r $v:literal $($rest:tt)*) => { $r.value_r($v); $crate::panel_attrs!($r, $($rest)*); };
    ($r:expr, ; $($rest:tt)*) => { $crate::panel_row!($r, $($rest)*); };
    ($r:expr,) => {};
}

#[cfg(test)]
mod tests {
    use crate::color::Color;
    #[test]
    fn macro_builds_panel() {
        let panel = crate::panel! {
            title: "TEST",
            theme: "classic",
            row {
                knob cutoff ChickenHead label "CUTOFF" bind "filter.cutoff" value 0.72;
                knob_color drive (Color::rgb(210, 52, 44)) label "DRIVE" value 0.4;
                vu master label "MASTER" value 0.8 value_r 0.74;
            }
            row {
                fader level MixerConcave label "LEVEL" bind "amp.level" value 0.65;
                rocker glide Teal label "GLIDE" bind "osc.glide" value 1.0;
            }
        }
        .unwrap();
        assert_eq!(panel.rows.len(), 2);
        assert_eq!(panel.rows[0][0].binding.as_deref(), Some("filter.cutoff"));
        assert!((panel.rows[0][0].value - 0.72).abs() < 1e-6);
    }
}
