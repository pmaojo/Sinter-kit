//! Superficie del editor sin ventana: panel + parámetros del host.
//!
//! Gesto del panel → automatización saliente (`ParamSetter` con
//! begin/set/end por gesto) y automatización entrante → panel
//! (`set_external`, snap; el gesto en curso manda). Separada de
//! baseview para poder probarla sin DAW ni pantalla.

use super::super::params::DynamicParams;
use crate::HostParam;
use nice_plug::context::gui::GuiContext;
use sinter_kit_ui::gesture::GesturePhase;
use sinter_kit_ui::yaml::load_panel;
use sinter_kit_ui::{PanelController, PanelEvent};
use std::sync::Arc;

pub struct PanelSurface {
    controller: PanelController,
    descriptors: &'static [HostParam],
    params: Arc<DynamicParams>,
    gui: GuiContext,
    /// (id de componente, índice de parámetro host) por binding.
    bindings: Vec<(String, usize)>,
    /// Parámetro con gesto de automatización abierto (begin sin end).
    open_gesture: Option<usize>,
}

impl PanelSurface {
    pub fn new(
        panel_yaml: &str,
        theme_yaml: Option<&str>,
        descriptors: &'static [HostParam],
        params: Arc<DynamicParams>,
        gui: GuiContext,
    ) -> Result<Self, String> {
        let (panel, theme) = load_panel(panel_yaml, theme_yaml)?;
        let bindings = panel
            .rows
            .iter()
            .flatten()
            .filter_map(|comp| {
                let binding = comp.binding.as_ref()?;
                let index = descriptors.iter().position(|d| d.id == binding)?;
                Some((comp.id.clone(), index))
            })
            .collect();
        let mut surface = Self {
            controller: PanelController::new(panel, theme),
            descriptors,
            params,
            gui,
            bindings,
            open_gesture: None,
        };
        surface.sync_from_host();
        Ok(surface)
    }

    /// Tamaño lógico del panel (coordenadas de la display list).
    #[must_use]
    pub fn panel_size(&self) -> (f32, f32) {
        self.controller.panel.size()
    }

    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.controller.is_dirty()
    }

    pub fn mark_clean(&mut self) {
        self.controller.mark_clean();
    }

    /// Display list actual para el raster.
    #[must_use]
    pub fn display_list(&self) -> sinter_kit_ui::display::DisplayList {
        self.controller.display_list()
    }

    /// Automatización entrante: refleja los valores del host en el
    /// panel. Se sondea en cada `on_frame` (temporizador baseview)
    /// y tras `param_value_changed`; coste: un atómico por binding.
    pub fn sync_from_host(&mut self) {
        for (id, index) in &self.bindings {
            let normalized = self.descriptors[*index].to_normalized(self.params.value(*index));
            self.controller.set_external(id, normalized);
        }
    }

    /// Avanza agujas VU (sin nivel del instrumento en plugin: caen
    /// a reposo; el nivel real exigiría telemetría del adaptador).
    pub fn tick(&mut self, dt: f32) {
        self.controller.tick_vu(dt, 0.0, 0.0);
    }

    pub fn pointer_down(&mut self, x: f32, y: f32, now_ms: u64) {
        let events = self.controller.pointer_down(x, y, now_ms);
        self.emit(events);
    }

    pub fn pointer_move(&mut self, x: f32, y: f32, fine: bool) {
        let events = self.controller.pointer_move(x, y, fine);
        self.emit(events);
    }

    pub fn pointer_up(&mut self) {
        let events = self.controller.pointer_up();
        self.emit(events);
        self.close_gesture();
    }

    pub fn wheel(&mut self, x: f32, y: f32, notches: f32, fine: bool) {
        let events = self.controller.wheel(x, y, notches, fine);
        self.emit(events);
    }

    pub fn key(&mut self, name: &str, fine: bool) {
        let events = self.controller.key(name, fine);
        self.emit(events);
        if name == "Escape" {
            self.close_gesture();
        }
    }

    /// Eventos del panel → automatización del host. Un `Change`
    /// suelto (rueda, tecla, botón, doble clic) se envuelve en su
    /// propio begin/end para que el DAW lo grabe como gesto.
    fn emit(&mut self, events: Vec<PanelEvent>) {
        for event in events {
            let Some(index) = self
                .bindings
                .iter()
                .find(|(id, _)| *id == event.id)
                .map(|(_, index)| *index)
            else {
                continue;
            };
            // Cerrar gesto ajeno antes de tomar el setter (préstamos).
            let wrap = match event.phase {
                GesturePhase::Begin => {
                    if self.open_gesture != Some(index) {
                        self.close_gesture();
                        self.open_gesture = Some(index);
                        true
                    } else {
                        false
                    }
                }
                GesturePhase::Change => {
                    if self.open_gesture == Some(index) {
                        false
                    } else {
                        self.close_gesture();
                        true
                    }
                }
                GesturePhase::End | GesturePhase::Cancel => {
                    if self.open_gesture == Some(index) {
                        self.open_gesture = None;
                        false
                    } else {
                        true
                    }
                }
            };
            let setter = self.gui.param_setter();
            let param = self.params.param(index);
            let plain = self.descriptors[index].from_normalized(event.value);
            if wrap {
                setter.begin_set_parameter(param);
            }
            setter.set_parameter(param, plain);
            if (wrap && event.phase == GesturePhase::Change)
                || matches!(event.phase, GesturePhase::End | GesturePhase::Cancel)
            {
                setter.end_set_parameter(param);
            }
        }
    }

    fn close_gesture(&mut self) {
        if let Some(index) = self.open_gesture.take() {
            self.gui
                .param_setter()
                .end_set_parameter(self.params.param(index));
        }
    }
}

impl Drop for PanelSurface {
    fn drop(&mut self) {
        // Cerrar el editor a mitad de gesto no deja al host esperando.
        self.close_gesture();
    }
}
