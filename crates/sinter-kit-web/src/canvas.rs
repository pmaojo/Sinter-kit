//! Ejecutor Canvas2D del plan de comandos (solo wasm32). La capa
//! estática se cachea en un canvas offscreen por huella y tamaño.

use crate::pattern::make_canvas;
use crate::plan::Command;
use std::collections::HashMap;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasPattern, CanvasRenderingContext2d, HtmlCanvasElement};

pub struct CanvasRenderer {
    pub(crate) canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    static_cache: Option<(u64, u32, u32, HtmlCanvasElement)>,
    pub(crate) patterns: HashMap<String, CanvasPattern>,
}

impl CanvasRenderer {
    pub fn new(canvas: HtmlCanvasElement) -> Result<Self, JsValue> {
        let ctx = canvas
            .get_context("2d")?
            .ok_or_else(|| JsValue::from_str("sin contexto 2d"))?
            .dyn_into::<CanvasRenderingContext2d>()?;
        Ok(Self {
            canvas,
            ctx,
            static_cache: None,
            patterns: HashMap::new(),
        })
    }

    pub fn set_viewport(&mut self, css_w: f64, css_h: f64, dpr: f64) {
        self.canvas.set_width((css_w * dpr) as u32);
        self.canvas.set_height((css_h * dpr) as u32);
        self.static_cache = None;
    }

    /// Transformación contain panel→píxeles de canvas.
    fn transform(&self, panel_w: f32, panel_h: f32) -> (f64, f64, f64) {
        let (w, h) = (
            f64::from(self.canvas.width()),
            f64::from(self.canvas.height()),
        );
        let scale = (w / f64::from(panel_w)).min(h / f64::from(panel_h));
        (
            scale,
            (w - f64::from(panel_w) * scale) / 2.0,
            (h - f64::from(panel_h) * scale) / 2.0,
        )
    }

    pub fn panel_coords(&self, css_x: f64, css_y: f64, panel_w: f32, panel_h: f32) -> (f32, f32) {
        let (scale, ox, oy) = self.transform(panel_w, panel_h);
        let dpr = f64::from(self.canvas.width()) / (self.canvas.client_width().max(1) as f64);
        (
            ((css_x * dpr - ox) / scale) as f32,
            ((css_y * dpr - oy) / scale) as f32,
        )
    }

    pub fn draw(&mut self, commands: &[Command], panel_w: f32, panel_h: f32, font: &str) {
        let (w, h) = (self.canvas.width(), self.canvas.height());
        let (scale, ox, oy) = self.transform(panel_w, panel_h);
        self.ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0).ok();
        self.ctx.clear_rect(0.0, 0.0, f64::from(w), f64::from(h));
        let mut i = 0;
        while i < commands.len() {
            if let Command::LayerStart {
                dynamic: false,
                hash,
                ..
            } = commands[i]
            {
                let end = layer_end(commands, i);
                self.draw_static(&commands[i + 1..end], hash, scale, ox, oy, font);
                i = end + 1;
            } else {
                self.exec_one(&self.ctx.clone(), &commands[i], scale, ox, oy, font);
                i += 1;
            }
        }
    }

    fn draw_static(
        &mut self,
        commands: &[Command],
        hash: u64,
        scale: f64,
        ox: f64,
        oy: f64,
        font: &str,
    ) {
        let (w, h) = (self.canvas.width(), self.canvas.height());
        let hit = self
            .static_cache
            .as_ref()
            .is_some_and(|(hh, cw, ch, _)| *hh == hash && *cw == w && *ch == h);
        if !hit {
            let Some(offscreen) = make_canvas(w, h) else {
                return;
            };
            let Ok(Some(ctx)) = offscreen.get_context("2d") else {
                return;
            };
            let Ok(ctx) = ctx.dyn_into::<CanvasRenderingContext2d>() else {
                return;
            };
            for cmd in commands {
                self.exec_one(&ctx, cmd, scale, ox, oy, font);
            }
            self.static_cache = Some((hash, w, h, offscreen));
        }
        if let Some((_, _, _, cached)) = &self.static_cache {
            self.ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0).ok();
            let _ = self
                .ctx
                .draw_image_with_html_canvas_element(cached, 0.0, 0.0);
        }
    }
}

fn layer_end(commands: &[Command], start: usize) -> usize {
    let mut depth = 0usize;
    for (i, cmd) in commands.iter().enumerate().skip(start) {
        match cmd {
            Command::LayerStart { .. } => depth += 1,
            Command::LayerEnd => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
            }
            _ => {}
        }
    }
    commands.len().saturating_sub(1)
}
