//! Grupos de la barra de transporte: campo BPM con nudge/tap, segmentado
//! de cuantización, toggle de metrónomo y primitivas compartidas
//! (botón hardware, LCD ámbar, textos). Los consume `draw_transport`.

use crate::color::Color;
use crate::display::{Anchor, Paint, PathCmd, Point, Rect, Shape, Stop, Stroke};
use crate::theme::Theme;
use crate::transport_bar::{Quantize, TransportBarDoc, TransportControl};

pub(crate) const CREAM: Color = Color::rgb(238, 234, 224);
pub(crate) const DIM: Color = Color::rgb(168, 164, 156);
pub(crate) const AMBER: Color = Color::rgb(255, 178, 72);

pub(crate) fn zone(zones: &[(TransportControl, Rect)], control: TransportControl) -> Rect {
    zones.iter().find(|(k, _)| *k == control).unwrap().1
}

pub(crate) fn text(pos: Point, content: &str, size: f32, color: Color, spacing: f32) -> Shape {
    Shape::Text {
        pos,
        content: content.into(),
        size,
        color,
        anchor: Anchor::Middle,
        bold: true,
        letter_spacing: spacing,
    }
}

/// Botón hardware oscuro con glow opcional; devuelve el centro del icono.
pub(crate) fn hw_button(
    theme: &Theme,
    rect: Rect,
    glow: Option<Color>,
    out: &mut Vec<Shape>,
) -> Point {
    if let Some(color) = glow {
        out.push(Shape::Rect {
            rect: rect.inset(-3.0),
            radius: 11.0,
            fill: Some(Paint::solid(color.with_alpha(46))),
            stroke: None,
        });
    }
    let base = Color::rgb(42, 41, 44);
    out.push(Shape::Rect {
        rect: Rect::new(rect.x, rect.y + 2.5, rect.w, rect.h),
        radius: 9.0,
        fill: Some(Paint::solid(Color::rgba(0, 0, 0, 130))),
        stroke: None,
    });
    out.push(Shape::Rect {
        rect,
        radius: 9.0,
        fill: Some(Paint::lit(
            rect.center(),
            rect.w / 2.0,
            theme.light.direction(),
            base.lighten(0.20),
            base.darken(0.34),
        )),
        stroke: Some(Stroke::new(base.darken(0.6), 1.1)),
    });
    out.push(Shape::Line {
        from: Point::new(rect.x + 8.0, rect.y + 2.0),
        to: Point::new(rect.x + rect.w - 8.0, rect.y + 2.0),
        stroke: Stroke::new(Color::rgba(255, 255, 255, 52), 1.2),
    });
    Point::new(rect.center().x, rect.y + 26.0)
}

pub(crate) fn caption(rect: Rect, label: &str, color: Color, out: &mut Vec<Shape>) {
    out.push(text(
        Point::new(rect.center().x, rect.y + rect.h - 9.0),
        label,
        10.5,
        color,
        1.6,
    ));
}

/// Pantalla hundida tipo LCD ámbar (posición y BPM comparten lenguaje).
pub(crate) fn lcd_screen(rect: Rect, out: &mut Vec<Shape>) {
    out.push(Shape::Rect {
        rect,
        radius: 8.0,
        fill: Some(Paint::lit(
            rect.center(),
            rect.w / 2.0,
            (-0.6, -0.8),
            Color::rgb(52, 50, 48),
            Color::rgb(12, 12, 12),
        )),
        stroke: Some(Stroke::new(Color::rgb(6, 6, 6), 1.3)),
    });
    let screen = rect.inset(6.0);
    out.push(Shape::Rect {
        rect: screen,
        radius: 5.0,
        fill: Some(Paint::Radial {
            center: screen.center(),
            radius: screen.w * 0.62,
            stops: vec![
                Stop::new(0.0, Color::rgb(92, 58, 16)),
                Stop::new(0.7, Color::rgb(58, 36, 10)),
                Stop::new(1.0, Color::rgb(34, 20, 5)),
            ],
        }),
        stroke: Some(Stroke::new(Color::rgb(0, 0, 0), 1.0)),
    });
    let mut scan = Vec::new();
    let mut sy = screen.y + 2.0;
    while sy < screen.y + screen.h - 1.0 {
        scan.push(Shape::Line {
            from: Point::new(screen.x + 2.0, sy),
            to: Point::new(screen.x + screen.w - 2.0, sy),
            stroke: Stroke::new(Color::rgba(20, 8, 0, 40), 1.0),
        });
        sy += 3.0;
    }
    out.push(Shape::Clip {
        rect: screen,
        radius: 5.0,
        shapes: scan,
    });
}

pub(crate) fn lcd_text(rect: Rect, content: &str, size: f32, dy: f32, out: &mut Vec<Shape>) {
    for (alpha, s) in [(40u8, size + 0.7), (255, size)] {
        out.push(text(
            Point::new(rect.center().x, rect.center().y + dy),
            content,
            s,
            AMBER.with_alpha(alpha),
            2.0,
        ));
    }
}

pub(crate) fn tempo_group(
    theme: &Theme,
    zones: &[(TransportControl, Rect)],
    doc: &TransportBarDoc,
    out: &mut Vec<Shape>,
) {
    for (control, glyph) in [
        (TransportControl::BpmDown, "−"),
        (TransportControl::BpmUp, "+"),
    ] {
        let rect = zone(zones, control);
        let c = hw_button(theme, rect, None, out);
        out.push(text(Point::new(c.x, c.y + 16.0), glyph, 24.0, CREAM, 0.0));
    }
    let field = zone(zones, TransportControl::Bpm);
    lcd_screen(field, out);
    lcd_text(field, &doc.bpm_text(), 31.0, 4.0, out);
    out.push(text(
        Point::new(field.center().x, field.y + field.h - 11.0),
        "BPM",
        9.0,
        AMBER.with_alpha(200),
        2.4,
    ));
    let tap = zone(zones, TransportControl::Tap);
    let c = hw_button(theme, tap, None, out);
    out.push(text(Point::new(c.x, c.y + 7.0), "TAP", 15.0, CREAM, 1.8));
    caption(tap, "TEMPO", DIM, out);
}

fn on_accent(accent: Color) -> Color {
    let lum =
        (u32::from(accent.r) * 299 + u32::from(accent.g) * 587 + u32::from(accent.b) * 114) / 1000;
    if lum > 125 {
        Color::rgb(22, 20, 18)
    } else {
        Color::rgb(246, 246, 244)
    }
}

pub(crate) fn quantize_and_click(
    theme: &Theme,
    zones: &[(TransportControl, Rect)],
    doc: &TransportBarDoc,
    out: &mut Vec<Shape>,
) {
    // Segmentado excluyente: cápsula única, segmento elegido en acento.
    let first = zone(zones, TransportControl::Quantize(0));
    let capsule = Rect::new(first.x, first.y, 52.0 * 4.0, first.h);
    out.push(Shape::Rect {
        rect: Rect::new(capsule.x, capsule.y + 2.5, capsule.w, capsule.h),
        radius: 9.0,
        fill: Some(Paint::solid(Color::rgba(0, 0, 0, 130))),
        stroke: None,
    });
    out.push(Shape::Rect {
        rect: capsule,
        radius: 9.0,
        fill: Some(Paint::solid(Color::rgb(30, 29, 32))),
        stroke: Some(Stroke::new(Color::rgb(10, 10, 10), 1.1)),
    });
    for (i, q) in Quantize::ALL.iter().enumerate() {
        let seg = zone(zones, TransportControl::Quantize(i));
        let selected = *q == doc.quantize;
        if selected {
            out.push(Shape::Rect {
                rect: seg.inset(3.0),
                radius: 7.0,
                fill: Some(Paint::lit(
                    seg.center(),
                    seg.w / 2.0,
                    theme.light.direction(),
                    theme.accent.lighten(0.16),
                    theme.accent.darken(0.22),
                )),
                stroke: None,
            });
        } else if i > 0 {
            out.push(Shape::Line {
                from: Point::new(seg.x, seg.y + 10.0),
                to: Point::new(seg.x, seg.y + seg.h - 10.0),
                stroke: Stroke::new(Color::rgba(255, 255, 255, 34), 1.0),
            });
        }
        out.push(text(
            Point::new(seg.center().x, seg.center().y + 6.0),
            q.label(),
            16.0,
            if selected {
                on_accent(theme.accent)
            } else {
                DIM
            },
            0.6,
        ));
    }
    // Metrónomo: trapecio con péndulo; encendido en acento.
    let rect = zone(zones, TransportControl::Metronome);
    let c = hw_button(theme, rect, doc.metronome.then_some(theme.accent), out);
    let ink = if doc.metronome {
        theme.accent.lighten(0.2)
    } else {
        CREAM
    };
    out.push(Shape::Path {
        cmds: vec![
            PathCmd::Move(Point::new(c.x - 13.0, c.y + 13.0)),
            PathCmd::Line(Point::new(c.x - 7.0, c.y - 14.0)),
            PathCmd::Line(Point::new(c.x + 7.0, c.y - 14.0)),
            PathCmd::Line(Point::new(c.x + 13.0, c.y + 13.0)),
            PathCmd::Close,
        ],
        fill: None,
        stroke: Some(Stroke::new(ink, 2.0)),
    });
    let bob = Point::new(c.x + 6.5, c.y - 8.0);
    out.push(Shape::Line {
        from: Point::new(c.x, c.y + 11.0),
        to: bob,
        stroke: Stroke::new(ink, 2.2),
    });
    out.push(Shape::Circle {
        center: bob,
        radius: 3.4,
        fill: Some(Paint::solid(ink)),
        stroke: None,
    });
    caption(
        rect,
        "CLICK",
        if doc.metronome {
            theme.accent.lighten(0.25)
        } else {
            DIM
        },
        out,
    );
}
