//! Ejemplo: componente personalizado por escape hatch Rust.
//!
//! Enseña el patrón de registro: un tipo propio implementa
//! [`CustomComponent`], se registra por nombre y dibuja primitivas en la
//! misma display list que los componentes del SDK. Hoy el registro vive en
//! la app (el SDK aún no expone un registry público); el contrato de dibujo
//! sí es el del SDK. Correr:
//! `cargo run -p sinter-kit-ui --example custom_component`
//! Salida esperada: `custom-component.svg` con un medidor de barras propio
//! junto a un knob del SDK.

use std::collections::HashMap;

use sinter_kit_ui::color::Color;
use sinter_kit_ui::display::{Anchor, DisplayList, Paint, Point, Rect, Shape, Stroke};
use sinter_kit_ui::{draw_panel, panel, Theme};

/// Contrato mínimo de un componente de la app: dibujar en la display list.
trait CustomComponent {
    fn draw(&self, dl: &mut DisplayList, area: Rect, theme: &Theme);
}

/// Medidor de barras vertical propio (no existe en el SDK: es de la app).
struct BarMeter {
    value: f32,
    segments: usize,
}

impl CustomComponent for BarMeter {
    fn draw(&self, dl: &mut DisplayList, area: Rect, theme: &Theme) {
        dl.push(Shape::Rect {
            rect: area,
            radius: 6.0,
            fill: Some(Paint::solid(Color::rgb(24, 24, 28))),
            stroke: Some(Stroke::new(theme.accent, 1.0)),
        });
        let lit = (self.value * self.segments as f32).round() as usize;
        let seg_h = (area.h - 16.0) / self.segments as f32;
        for i in 0..self.segments {
            let y = area.y + area.h - 8.0 - seg_h * (i as f32 + 1.0);
            let color = if i >= self.segments - 2 {
                Color::rgb(210, 52, 44)
            } else if i < lit {
                Color::rgb(52, 168, 84)
            } else {
                Color::rgb(52, 52, 58)
            };
            dl.push(Shape::Rect {
                rect: Rect::new(area.x + 8.0, y + 1.0, area.w - 16.0, seg_h - 2.0),
                radius: 2.0,
                fill: Some(Paint::solid(color)),
                stroke: None,
            });
        }
        dl.push(Shape::Text {
            pos: Point::new(area.center().x, area.y - 6.0),
            content: "BARS".into(),
            size: 11.0,
            color: theme.accent,
            anchor: Anchor::Middle,
            bold: true,
            letter_spacing: 1.0,
        });
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Registro por nombre, como haría una app con varios componentes propios.
    let mut registry: HashMap<&str, Box<dyn CustomComponent>> = HashMap::new();
    registry.insert(
        "bar_meter",
        Box::new(BarMeter {
            value: 0.72,
            segments: 12,
        }),
    );

    let panel = panel! {
        title: "CUSTOM",
        theme: "classic",
        row {
            knob cutoff ChickenHead label "CUTOFF" bind "filter.cutoff" value 0.72;
            vu master label "MASTER" value 0.8 value_r 0.74;
        }
    }?;
    let theme = Theme::classic_hardware();
    let mut dl = draw_panel(&panel, &theme);
    let area = Rect::new(dl.width + 16.0, 48.0, 56.0, dl.height - 72.0);
    dl.width = area.x + area.w + 16.0;
    registry["bar_meter"].draw(&mut dl, area, &theme);

    let svg = sinter_kit_ui::svg::render_svg(&dl, &theme.font_family);
    std::fs::write("custom-component.svg", &svg)?;
    println!(
        "knob+VU del SDK + bar_meter propio: {} primitivas, custom-component.svg {} bytes",
        dl.shapes.len(),
        svg.len()
    );
    Ok(())
}
