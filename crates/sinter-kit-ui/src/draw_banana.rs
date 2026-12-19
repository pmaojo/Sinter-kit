//! Banana jack de color: tuerca hexagonal, collar de plástico y agujero.
//! Codificación por color típica del modular west coast (negro/rojo/
//! azul/verde según señal), dibujado vectorial con la luz del tema.

use crate::color::Color;
use crate::component::Component;
use crate::display::{Paint, Point, Rect, Shape, Stroke};
use crate::draw_rotary::jack_hole;
use crate::draw_switches::hex_nut;
use crate::draw_util::{contact_shadow, cylinder, label, specular_arc};
use crate::theme::Theme;

/// Colores habituales de banana jack por tipo de señal.
pub mod colors {
    use crate::color::Color;
    /// Masa / referencia.
    pub const BLACK: Color = Color::rgb(34, 34, 36);
    /// Salida de audio.
    pub const RED: Color = Color::rgb(198, 44, 36);
    /// Entrada CV.
    pub const BLUE: Color = Color::rgb(30, 84, 178);
    /// Entrada de audio / gate según convención del panel.
    pub const GREEN: Color = Color::rgb(38, 142, 74);
}

/// Dibuja un banana jack en su celda; no interactivo (conexión).
#[must_use]
pub fn draw_banana_jack(theme: &Theme, cell: Rect, comp: &Component, color: Color) -> Vec<Shape> {
    let center = Point::new(cell.center().x, cell.y + 44.0);
    let mut out = vec![contact_shadow(theme, center, 30.0, 25.0)];
    // Tuerca hexagonal de montaje tras el collar de color.
    out.extend(hex_nut(theme, center, 27.0));
    // Collar de plástico de color con pared y cara superior biselada.
    out.push(Shape::Circle {
        center: Point::new(center.x, center.y + 2.0),
        radius: 21.5,
        fill: Some(Paint::solid(color.darken(0.55))),
        stroke: None,
    });
    out.extend(cylinder(theme, center, 21.5, color));
    out.push(Shape::Circle {
        center,
        radius: 16.5,
        fill: Some(Paint::lit(
            center,
            16.5,
            theme.light.direction(),
            color.lighten(0.16),
            color.darken(0.30),
        )),
        stroke: Some(Stroke::new(color.darken(0.52), 0.9)),
    });
    // Boca metálica interior y agujero con profundidad.
    out.extend(cylinder(theme, center, 11.0, Color::rgb(168, 166, 160)));
    out.extend(jack_hole(center, 8.6));
    out.push(specular_arc(theme, center, 20.0, 2.0));
    out.push(label(theme, cell, &comp.label));
    out
}
