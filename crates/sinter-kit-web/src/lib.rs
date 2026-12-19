//! Renderer Canvas2D en WASM de la display list de `sinter-kit-ui`.
//! El plan de comandos es puro y testeable en nativo; el ejecutor y los
//! bindings JS solo existen en wasm32. React es carcasa fina.

#![forbid(unsafe_code)]

pub mod plan;

#[cfg(target_arch = "wasm32")]
mod canvas;
#[cfg(target_arch = "wasm32")]
mod exec;
#[cfg(target_arch = "wasm32")]
mod pattern;
#[cfg(target_arch = "wasm32")]
mod bindings {
    use crate::canvas::CanvasRenderer;
    use crate::plan::plan;
    use sinter_kit_ui::gesture::GesturePhase;
    use sinter_kit_ui::theme::Theme;
    use sinter_kit_ui::yaml::load_panel;
    use sinter_kit_ui::{PanelController, PanelEvent};
    use wasm_bindgen::prelude::*;
    use web_sys::HtmlCanvasElement;

    /// Panel vivo en un canvas: gesto, balística y dibujo en Rust.
    #[wasm_bindgen]
    pub struct SinterPanelWeb {
        controller: PanelController,
        renderer: CanvasRenderer,
        on_change: Option<js_sys::Function>,
    }

    #[wasm_bindgen]
    impl SinterPanelWeb {
        /// Crea el panel desde YAML (panel + tema opcional) sobre un canvas.
        #[wasm_bindgen(constructor)]
        pub fn new(
            canvas: HtmlCanvasElement,
            panel_yaml: &str,
            theme_yaml: Option<String>,
        ) -> Result<SinterPanelWeb, JsValue> {
            let (panel, theme) =
                load_panel(panel_yaml, theme_yaml.as_deref()).map_err(|e| JsValue::from_str(&e))?;
            Ok(Self {
                controller: PanelController::new(panel, theme),
                renderer: CanvasRenderer::new(canvas)?,
                on_change: None,
            })
        }
        /// Callback JS `(id, value, phase)`: begin/change/end/cancel.
        pub fn set_on_change(&mut self, callback: js_sys::Function) {
            self.on_change = Some(callback);
        }
        /// Tamaño CSS y densidad de píxel; redimensiona el canvas.
        pub fn set_viewport(&mut self, css_w: f64, css_h: f64, dpr: f64) {
            self.renderer.set_viewport(css_w, css_h, dpr);
            self.draw();
        }
        /// Tamaño natural del panel `[ancho, alto]`.
        pub fn panel_size(&self) -> Vec<f64> {
            let (w, h) = self.controller.panel.size();
            vec![f64::from(w), f64::from(h)]
        }
        pub fn is_dirty(&self) -> bool {
            self.controller.is_dirty()
        }
        /// Pinta si hay cambios; en reposo no toca el canvas.
        pub fn draw(&mut self) {
            if !self.controller.is_dirty() {
                return;
            }
            let dl = self.controller.display_list();
            let commands = plan(&dl);
            let font = self.controller.theme.font_family.clone();
            self.renderer.draw(&commands, dl.width, dl.height, &font);
            self.controller.mark_clean();
        }
        pub fn pointer_down(&mut self, css_x: f64, css_y: f64, now_ms: f64) {
            let (x, y) = self.coords(css_x, css_y);
            let events = self.controller.pointer_down(x, y, now_ms as u64);
            self.emit(events);
            self.draw();
        }
        pub fn pointer_move(&mut self, css_x: f64, css_y: f64, fine: bool) {
            let (x, y) = self.coords(css_x, css_y);
            let events = self.controller.pointer_move(x, y, fine);
            self.emit(events);
            self.draw();
        }
        pub fn pointer_up(&mut self) {
            let events = self.controller.pointer_up();
            self.emit(events);
            self.draw();
        }
        pub fn wheel(&mut self, css_x: f64, css_y: f64, notches: f64, fine: bool) {
            let (x, y) = self.coords(css_x, css_y);
            let events = self.controller.wheel(x, y, notches as f32, fine);
            self.emit(events);
            self.draw();
        }
        pub fn key(&mut self, name: &str, fine: bool) {
            let events = self.controller.key(name, fine);
            self.emit(events);
            self.draw();
        }
        /// Valor externo (host/automatización): snap sin rampa.
        pub fn set_value(&mut self, id: &str, value: f64) {
            self.controller.set_external(id, value as f32);
            self.draw();
        }
        /// Cambia de tema por nombre (`classic`/`modern`).
        pub fn set_theme(&mut self, name: &str) -> Result<(), JsValue> {
            let theme = Theme::by_name(name)
                .ok_or_else(|| JsValue::from_str(&format!("tema desconocido: {name}")))?;
            self.controller.set_theme(theme);
            self.draw();
            Ok(())
        }
        /// Avanza las agujas VU con RMS lineal L/R. True si repintó.
        pub fn tick(&mut self, dt: f64, rms_l: f64, rms_r: f64) -> bool {
            let moved = self
                .controller
                .tick_vu(dt as f32, rms_l as f32, rms_r as f32);
            if moved {
                self.draw();
            }
            moved
        }
    }

    impl SinterPanelWeb {
        fn coords(&self, css_x: f64, css_y: f64) -> (f32, f32) {
            let (w, h) = self.controller.panel.size();
            self.renderer.panel_coords(css_x, css_y, w, h)
        }
        fn emit(&self, events: Vec<PanelEvent>) {
            let Some(callback) = &self.on_change else {
                return;
            };
            for event in events {
                let phase = match event.phase {
                    GesturePhase::Begin => "begin",
                    GesturePhase::Change => "change",
                    GesturePhase::End => "end",
                    GesturePhase::Cancel => "cancel",
                };
                let _ = callback.call3(
                    &JsValue::NULL,
                    &JsValue::from_str(&event.id),
                    &JsValue::from_f64(f64::from(event.value)),
                    &JsValue::from_str(phase),
                );
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub use bindings::SinterPanelWeb;
