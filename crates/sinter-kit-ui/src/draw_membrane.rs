//! Botón de membrana táctil sellada con LED.
use crate::color::Color;
use crate::component::Component;
use crate::display::{Paint, Point, Rect, Shape, Stop, Stroke};
use crate::draw_buttons::{hline, rr};
use crate::draw_switches::led_shapes;
use crate::draw_util::label;
use crate::theme::Theme;

/// Membrana enrasada con el panel: lámina sellada casi coplanaria,
/// zona táctil impresa y LED punto. Sin cúpula ni volumen de tecla:
/// al pulsar solo cambia la depresión óptica de la zona y el LED.
#[must_use]
pub fn draw_membrane_button(
    theme: &Theme,
    cell: Rect,
    comp: &Component,
    color: Color,
) -> Vec<Shape> {
    let pressed = comp.value >= 0.5;
    let sheet = Rect::new(cell.x + 4.0, cell.y + 15.0, cell.w - 8.0, 61.0);
    let mut out = sheet_shapes(theme, sheet, pressed);
    out.extend(touch_zone_shapes(theme, sheet, pressed));
    // LED punto integrado en la serigrafía, no lente sobresaliente.
    let led = Point::new(
        sheet.center().x,
        sheet.y + 18.0 + if pressed { 1.0 } else { 0.0 },
    );
    out.extend(led_shapes(
        theme,
        led,
        3.4,
        color,
        if pressed { 1.0 } else { 0.0 },
    ));
    out.push(label(theme, cell, &comp.label));
    out
}

/// Lámina de policarbonato adherida al panel. El borde sellado se lee
/// por dos filetes concéntricos y un brillo rasante muy contenido;
/// deliberadamente no proyecta sombra de componente montado.
fn sheet_shapes(theme: &Theme, sheet: Rect, pressed: bool) -> Vec<Shape> {
    let base = theme.panel_top;
    let lift = if pressed { 0.02 } else { 0.07 };
    vec![
        rr(
            sheet,
            7.0,
            Some(Paint::Linear {
                from: Point::new(sheet.x, sheet.y),
                to: Point::new(sheet.x + sheet.w, sheet.y + sheet.h),
                stops: vec![
                    Stop::new(0.0, base.lighten(lift)),
                    Stop::new(0.55, base.darken(0.04)),
                    Stop::new(1.0, base.darken(0.16)),
                ],
            }),
            Some(Stroke::new(theme.panel_edge, 1.2)),
        ),
        // Junta perimetral sellada.
        rr(
            sheet.inset(2.5),
            5.5,
            None,
            Some(Stroke::new(Color::rgba(0, 0, 0, 92), 1.0)),
        ),
        rr(
            sheet.inset(4.0),
            4.5,
            None,
            Some(Stroke::new(theme.label.with_alpha(34), 0.9)),
        ),
        // Reflejo de lámina, pegado al borde superior.
        hline(
            sheet.x + 9.0,
            sheet.x + sheet.w - 9.0,
            sheet.y + 1.7,
            Color::rgba(255, 255, 255, 54),
            1.2,
        ),
    ]
}

/// Zona táctil delimitada solo por impresión. En reposo el filete
/// inferior recoge luz; pulsada se invierte el relieve óptico y la
/// superficie baja un píxel, sin fingir recorrido mecánico.
fn touch_zone_shapes(theme: &Theme, sheet: Rect, pressed: bool) -> Vec<Shape> {
    let zone = Rect::new(
        sheet.x + 13.0,
        sheet.y + 10.0 + if pressed { 1.0 } else { 0.0 },
        sheet.w - 26.0,
        41.0,
    );
    let smoked = Color::rgb(43, 50, 56);
    let fill = if pressed { smoked.darken(0.34) } else { smoked };
    let mut out = vec![
        rr(
            zone,
            6.0,
            Some(Paint::solid(fill.with_alpha(205))),
            Some(Stroke::new(theme.label.with_alpha(118), 1.2)),
        ),
        hline(
            zone.x + 7.0,
            zone.x + zone.w - 7.0,
            zone.y + 1.6,
            Color::rgba(255, 255, 255, if pressed { 18 } else { 62 }),
            1.2,
        ),
        hline(
            zone.x + 7.0,
            zone.x + zone.w - 7.0,
            zone.y + zone.h - 1.8,
            Color::rgba(0, 0, 0, if pressed { 92 } else { 42 }),
            1.4,
        ),
    ];
    if pressed {
        // Sombra interior superior: depresión mínima de la lámina.
        out.push(rr(
            Rect::new(zone.x + 2.0, zone.y + 2.0, zone.w - 4.0, 7.0),
            4.0,
            Some(Paint::Linear {
                from: Point::new(zone.x, zone.y),
                to: Point::new(zone.x, zone.y + 9.0),
                stops: vec![
                    Stop::new(0.0, Color::rgba(0, 0, 0, 88)),
                    Stop::new(1.0, Color::rgba(0, 0, 0, 0)),
                ],
            }),
            None,
        ));
    }
    out
}
