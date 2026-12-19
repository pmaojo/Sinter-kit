//! Dibujo de envolvente AHDSR y curva EQ: rejilla, relleno y nodos.
//! Las áreas y conversiones se comparten con el gesto.

use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, PathCmd, Point, Rect, Shape, Stop, Stroke};
use crate::draw_editors::{editor_frame, editor_label};
use crate::editors::EditorDoc;
use crate::envelope::{EnvNode, EnvelopeDoc};
use crate::eq::EqDoc;
use crate::theme::Theme;

/// Área de curva dentro de la celda (márgenes para ejes y etiqueta).
#[must_use]
pub fn curve_area(cell: Rect) -> Rect {
    Rect::new(cell.x + 46.0, cell.y + 26.0, cell.w - 66.0, cell.h - 62.0)
}

fn node_dot(theme: &Theme, p: Point, selected: bool, color: Color) -> Vec<Shape> {
    vec![
        Shape::Circle {
            center: Point::new(p.x, p.y + 2.0),
            radius: 8.0,
            fill: Some(Paint::solid(Color::rgba(0, 0, 0, 110))),
            stroke: None,
        },
        Shape::Circle {
            center: p,
            radius: if selected { 8.5 } else { 7.0 },
            fill: Some(Paint::lit(
                p,
                8.0,
                theme.light.direction(),
                color.lighten(0.25),
                color.darken(0.3),
            )),
            stroke: Some(Stroke::new(
                Color::rgb(245, 242, 235),
                if selected { 2.2 } else { 1.4 },
            )),
        },
    ]
}

fn axis_text(theme: &Theme, x: f32, y: f32, text: &str, anchor: Anchor) -> Shape {
    Shape::Text {
        pos: Point::new(x, y),
        content: text.into(),
        size: 9.5,
        color: theme.label_dim,
        anchor,
        bold: false,
        letter_spacing: 0.0,
    }
}

/// (t, nivel) -> píxel en el área de envolvente.
#[must_use]
pub fn env_to_px(area: Rect, doc: &EnvelopeDoc, t: f32, level: f32) -> Point {
    Point::new(
        area.x + t / doc.total_secs().max(0.01) * area.w,
        area.y + area.h - level.clamp(0.0, 1.0) * area.h,
    )
}
/// Píxel -> (t, nivel) en el área de envolvente.
#[must_use]
pub fn px_to_env(area: Rect, doc: &EnvelopeDoc, x: f32, y: f32) -> (f32, f32) {
    (
        (x - area.x) / area.w.max(1.0) * doc.total_secs(),
        1.0 - (y - area.y) / area.h.max(1.0),
    )
}

/// Dibuja la envolvente con relleno bajo la curva evaluada de verdad.
#[must_use]
pub fn draw_envelope(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let fallback = EnvelopeDoc::default();
    let doc = match &comp.editor {
        Some(EditorDoc::Envelope(doc)) => doc,
        _ => &fallback,
    };
    let area = curve_area(cell);
    let mut out = editor_frame(theme, cell);
    // Rejilla de niveles y tiempos.
    for i in 0..=4 {
        let level = i as f32 / 4.0;
        let y = env_to_px(area, doc, 0.0, level).y;
        out.push(Shape::Line {
            from: Point::new(area.x, y),
            to: Point::new(area.x + area.w, y),
            stroke: Stroke::new(theme.tick.with_alpha(if i == 0 { 110 } else { 42 }), 0.9),
        });
        out.push(axis_text(
            theme,
            area.x - 6.0,
            y + 3.0,
            &format!("{level:.2}"),
            Anchor::End,
        ));
    }
    let total = doc.total_secs();
    for i in 0..=4 {
        let t = total * i as f32 / 4.0;
        let x = env_to_px(area, doc, t, 0.0).x;
        out.push(axis_text(
            theme,
            x,
            area.y + area.h + 15.0,
            &format!("{t:.2}s"),
            Anchor::Middle,
        ));
    }
    // Curva muestreada de level_at + release_at.
    let sustain_end = doc.attack + doc.hold + doc.decay + doc.sustain_hold();
    let steps = 140;
    let mut cmds = vec![PathCmd::Move(env_to_px(area, doc, 0.0, 0.0))];
    for i in 1..=steps {
        let t = total * i as f32 / steps as f32;
        let level = if t <= sustain_end {
            doc.level_at(t.min(doc.attack + doc.hold + doc.decay + 0.001))
        } else {
            doc.release_at(t - sustain_end)
        };
        cmds.push(PathCmd::Line(env_to_px(area, doc, t, level)));
    }
    let mut fill = cmds.clone();
    fill.push(PathCmd::Line(Point::new(area.x + area.w, area.y + area.h)));
    fill.push(PathCmd::Line(Point::new(area.x, area.y + area.h)));
    fill.push(PathCmd::Close);
    out.push(Shape::Path {
        cmds: fill,
        fill: Some(Paint::Linear {
            from: Point::new(area.x, area.y),
            to: Point::new(area.x, area.y + area.h),
            stops: vec![
                Stop::new(0.0, theme.accent.with_alpha(120)),
                Stop::new(1.0, theme.accent.with_alpha(18)),
            ],
        }),
        stroke: None,
    });
    out.push(Shape::Path {
        cmds,
        fill: None,
        stroke: Some(Stroke::new(theme.accent.lighten(0.15), 2.4)),
    });
    // Letras de fase y nodos.
    for (node, t, level) in doc.nodes() {
        let p = env_to_px(area, doc, t, level);
        let letter = match node {
            EnvNode::Attack => "A",
            EnvNode::Hold => "H",
            EnvNode::Decay => "D",
            EnvNode::Sustain => "S",
            EnvNode::Release => "R",
        };
        out.push(axis_text(theme, p.x, area.y - 8.0, letter, Anchor::Middle));
        out.extend(node_dot(theme, p, doc.selected == Some(node), theme.accent));
    }
    out.push(editor_label(theme, cell, &comp.label));
    out
}

/// Frecuencia -> x logarítmica 20 Hz..20 kHz.
#[must_use]
pub fn freq_to_x(area: Rect, freq: f32) -> f32 {
    let t = (freq.clamp(20.0, 20_000.0).log10() - 20f32.log10()) / 3.0;
    area.x + t * area.w
}
/// x -> frecuencia logarítmica.
#[must_use]
pub fn x_to_freq(area: Rect, x: f32) -> f32 {
    let t = ((x - area.x) / area.w.max(1.0)).clamp(0.0, 1.0);
    10f32.powf(20f32.log10() + t * 3.0)
}
/// Ganancia dB -> y.
#[must_use]
pub fn db_to_y(area: Rect, doc: &EqDoc, db: f32) -> f32 {
    area.y + area.h / 2.0 - db / doc.range_db.max(1.0) * (area.h / 2.0)
}
/// y -> ganancia dB.
#[must_use]
pub fn y_to_db(area: Rect, doc: &EqDoc, y: f32) -> f32 {
    (area.y + area.h / 2.0 - y) / (area.h / 2.0).max(1.0) * doc.range_db
}

/// Dibuja la respuesta EQ calculada desde los coeficientes biquad.
#[must_use]
pub fn draw_eq(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let fallback = EqDoc::default();
    let doc = match &comp.editor {
        Some(EditorDoc::Eq(doc)) => doc,
        _ => &fallback,
    };
    let area = curve_area(cell);
    let mut out = editor_frame(theme, cell);
    for db in [-15.0f32, -10.0, -5.0, 0.0, 5.0, 10.0, 15.0] {
        if db.abs() > doc.range_db {
            continue;
        }
        let y = db_to_y(area, doc, db);
        out.push(Shape::Line {
            from: Point::new(area.x, y),
            to: Point::new(area.x + area.w, y),
            stroke: Stroke::new(
                theme.tick.with_alpha(if db == 0.0 { 130 } else { 42 }),
                if db == 0.0 { 1.2 } else { 0.9 },
            ),
        });
        out.push(axis_text(
            theme,
            area.x - 6.0,
            y + 3.0,
            &format!("{db:+.0}"),
            Anchor::End,
        ));
    }
    for (freq, text) in [
        (20.0, "20"),
        (50.0, "50"),
        (100.0, "100"),
        (200.0, "200"),
        (500.0, "500"),
        (1_000.0, "1k"),
        (2_000.0, "2k"),
        (5_000.0, "5k"),
        (10_000.0, "10k"),
        (20_000.0, "20k"),
    ] {
        let x = freq_to_x(area, freq);
        out.push(Shape::Line {
            from: Point::new(x, area.y),
            to: Point::new(x, area.y + area.h),
            stroke: Stroke::new(theme.tick.with_alpha(34), 0.9),
        });
        out.push(axis_text(
            theme,
            x,
            area.y + area.h + 15.0,
            text,
            Anchor::Middle,
        ));
    }
    // Respuesta muestreada en log-frecuencia.
    let steps = 160;
    let mut cmds = Vec::new();
    for i in 0..=steps {
        let freq = x_to_freq(area, area.x + area.w * i as f32 / steps as f32);
        let p = Point::new(
            freq_to_x(area, freq),
            db_to_y(area, doc, doc.response_db(freq)),
        );
        cmds.push(if i == 0 {
            PathCmd::Move(p)
        } else {
            PathCmd::Line(p)
        });
    }
    let zero_y = db_to_y(area, doc, 0.0);
    let mut fill = cmds.clone();
    fill.push(PathCmd::Line(Point::new(area.x + area.w, zero_y)));
    fill.push(PathCmd::Line(Point::new(area.x, zero_y)));
    fill.push(PathCmd::Close);
    out.push(Shape::Path {
        cmds: fill,
        fill: Some(Paint::solid(theme.accent.with_alpha(52))),
        stroke: None,
    });
    out.push(Shape::Path {
        cmds,
        fill: None,
        stroke: Some(Stroke::new(theme.accent.lighten(0.15), 2.4)),
    });
    // Nodos de banda con su tipo.
    for (i, band) in doc.bands.iter().enumerate() {
        let gain = if band.kind == crate::eq::BandKind::HighPass {
            doc.response_db(band.freq)
        } else {
            band.gain_db
        };
        let p = Point::new(freq_to_x(area, band.freq), db_to_y(area, doc, gain));
        let color = if band.enabled {
            theme.accent
        } else {
            theme.label_dim
        };
        out.push(axis_text(
            theme,
            p.x,
            p.y - 14.0,
            band.kind.name(),
            Anchor::Middle,
        ));
        out.extend(node_dot(theme, p, doc.selected == Some(i), color));
    }
    out.push(editor_label(theme, cell, &comp.label));
    out
}
