//! Dibujo de displays en vivo: espectro (pantalla hundida, curva en
//! acento, picos retenidos), afinador (aguja en cents) y rejilla de
//! pads (caps mate que se encienden con la velocity).

use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, PathCmd, Point, Rect, Shape, Stroke};
use crate::draw_app_util::{plate, surface, text};
use crate::editors::EditorDoc;
use crate::live_displays::{PadGridDoc, SpectrumDoc, TunerDoc};
use crate::theme::Theme;

/// Área de la pantalla del espectro (compartida con lecturas).
#[must_use]
pub fn spectrum_area(cell: Rect) -> Rect {
    Rect::new(cell.x + 14.0, cell.y + 34.0, cell.w - 28.0, cell.h - 74.0)
}

/// Rect de un pad de la rejilla (compartido con el gesto).
#[must_use]
pub fn pad_grid_rect(cell: Rect, cols: usize, rows: usize, idx: usize) -> Rect {
    let area = Rect::new(cell.x + 14.0, cell.y + 34.0, cell.w - 28.0, cell.h - 48.0);
    let (cols, rows) = (cols.max(1), rows.max(1));
    let (w, h) = (area.w / cols as f32, area.h / rows as f32);
    // Fila 0 abajo, como en una groovebox.
    let (col, row) = (idx % cols, idx / cols);
    Rect::new(
        area.x + col as f32 * w + 5.0,
        area.y + (rows - 1 - row) as f32 * h + 5.0,
        w - 10.0,
        h - 10.0,
    )
}

fn screen(theme: &Theme, rect: Rect, out: &mut Vec<Shape>) {
    out.push(Shape::Rect {
        rect,
        radius: 8.0,
        fill: Some(Paint::solid(surface(theme).darken(0.25))),
        stroke: Some(Stroke::new(theme.panel_edge, 1.0)),
    });
}

#[must_use]
pub fn draw_spectrum(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let fallback = SpectrumDoc::default();
    let doc = match &comp.editor {
        Some(EditorDoc::Spectrum(d)) => d,
        _ => &fallback,
    };
    let mut out = Vec::new();
    plate(theme, cell, &comp.label, &mut out);
    let area = spectrum_area(cell);
    screen(theme, area, &mut out);
    let y_of =
        |db: f32| area.y + area.h * (1.0 - ((db - doc.floor_db) / -doc.floor_db).clamp(0.0, 1.0));
    // Rejilla dB y décadas de Hz.
    for db in [-60.0f32, -40.0, -20.0, -6.0] {
        out.push(Shape::Line {
            from: Point::new(area.x, y_of(db)),
            to: Point::new(area.x + area.w, y_of(db)),
            stroke: Stroke::new(theme.label_dim.with_alpha(40), 0.8),
        });
        out.push(text(
            Point::new(area.x + 4.0, y_of(db) - 3.0),
            &format!("{db:.0}"),
            9.0,
            theme.label_dim,
            Anchor::Start,
            false,
        ));
    }
    for hz in [100.0f32, 1_000.0, 10_000.0] {
        let x = area.x + area.w * doc.hz_to_t(hz);
        out.push(Shape::Line {
            from: Point::new(x, area.y),
            to: Point::new(x, area.y + area.h),
            stroke: Stroke::new(theme.label_dim.with_alpha(40), 0.8),
        });
        out.push(text(
            Point::new(x, area.y + area.h + 16.0),
            if hz >= 1000.0 { "1k" } else { "100" },
            10.0,
            theme.label_dim,
            Anchor::Middle,
            false,
        ));
    }
    let n = doc.bins_db.len().max(1);
    let x_of = |i: usize| area.x + area.w * (i as f32 + 0.5) / n as f32;
    // Relleno bajo la curva + curva + picos retenidos.
    let mut fill = vec![PathCmd::Move(Point::new(area.x, area.y + area.h))];
    let mut line = Vec::new();
    for (i, db) in doc.bins_db.iter().enumerate() {
        let p = Point::new(x_of(i), y_of(*db));
        fill.push(PathCmd::Line(p));
        line.push(if i == 0 {
            PathCmd::Move(p)
        } else {
            PathCmd::Line(p)
        });
    }
    fill.push(PathCmd::Line(Point::new(area.x + area.w, area.y + area.h)));
    fill.push(PathCmd::Close);
    out.push(Shape::Path {
        cmds: fill,
        fill: Some(Paint::solid(theme.accent.with_alpha(52))),
        stroke: None,
    });
    out.push(Shape::Path {
        cmds: line,
        fill: None,
        stroke: Some(Stroke::new(theme.accent, 1.8)),
    });
    for (i, db) in doc.peaks_db.iter().enumerate() {
        if *db > doc.floor_db + 1.0 {
            out.push(Shape::Line {
                from: Point::new(x_of(i) - 3.0, y_of(*db)),
                to: Point::new(x_of(i) + 3.0, y_of(*db)),
                stroke: Stroke::new(theme.led_display, 1.6),
            });
        }
    }
    if let Some((hz, db)) = doc.peak() {
        out.push(text(
            Point::new(area.x + area.w - 6.0, area.y + 16.0),
            &format!("{hz:.0} Hz  {db:.1} dB"),
            11.0,
            theme.label,
            Anchor::End,
            true,
        ));
    }
    out
}

#[must_use]
pub fn draw_tuner(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let fallback = TunerDoc::default();
    let doc = match &comp.editor {
        Some(EditorDoc::Tuner(d)) => d,
        _ => &fallback,
    };
    let mut out = Vec::new();
    plate(theme, cell, &comp.label, &mut out);
    let area = Rect::new(cell.x + 14.0, cell.y + 34.0, cell.w - 28.0, cell.h - 48.0);
    screen(theme, area, &mut out);
    let center = Point::new(area.center().x, area.y + area.h - 26.0);
    let radius = (area.w / 2.0 - 24.0).min(area.h - 70.0).max(30.0);
    let in_tune = doc.in_tune();
    let needle_color = if doc.freq_hz.is_none() {
        theme.label_dim
    } else if in_tune {
        theme.preset_palette[0]
    } else {
        theme.accent
    };
    // Escala de cents -50..+50 con zona central de afinación.
    for cents in (-50..=50).step_by(10) {
        let deg = cents as f32 / 50.0 * 60.0;
        let long = cents % 50 == 0 || cents == 0;
        out.push(Shape::Line {
            from: Point::polar(center, radius - if long { 14.0 } else { 8.0 }, deg),
            to: Point::polar(center, radius, deg),
            stroke: Stroke::new(
                if cents == 0 {
                    needle_color
                } else {
                    theme.label_dim
                },
                if long { 2.0 } else { 1.2 },
            ),
        });
        if long {
            let p = Point::polar(center, radius + 13.0, deg);
            out.push(text(
                Point::new(p.x, p.y + 4.0),
                &format!("{cents:+}"),
                10.0,
                theme.label_dim,
                Anchor::Middle,
                false,
            ));
        }
    }
    let tip = Point::polar(center, radius - 4.0, doc.needle_deg());
    out.push(Shape::Line {
        from: center,
        to: tip,
        stroke: Stroke::new(needle_color, 2.6),
    });
    out.push(Shape::Circle {
        center,
        radius: 6.0,
        fill: Some(Paint::solid(needle_color)),
        stroke: None,
    });
    // Nota grande y lectura en cents/Hz.
    out.push(text(
        Point::new(center.x, area.y + 44.0),
        &doc.note_text(),
        34.0,
        if in_tune { needle_color } else { theme.label },
        Anchor::Middle,
        true,
    ));
    let reading = match doc.freq_hz {
        Some(hz) => format!("{:+.0} cents · {hz:.1} Hz", doc.cents()),
        None => "sin señal".into(),
    };
    out.push(text(
        Point::new(center.x, area.y + 66.0),
        &reading,
        12.0,
        theme.label_dim,
        Anchor::Middle,
        false,
    ));
    out
}

#[must_use]
pub fn draw_pad_grid(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let fallback = PadGridDoc::default();
    let doc = match &comp.editor {
        Some(EditorDoc::PadGrid(d)) => d,
        _ => &fallback,
    };
    let mut out = Vec::new();
    plate(theme, cell, &comp.label, &mut out);
    for (i, pad) in doc.pads.iter().enumerate() {
        let rect = pad_grid_rect(cell, doc.cols, doc.rows(), i);
        let lit = if pad.active { pad.velocity } else { 0.0 };
        let base = surface(theme).lighten(0.08);
        let fill = base.mix(pad.color, lit * 0.85);
        out.push(Shape::Rect {
            rect: Rect::new(rect.x, rect.y + 3.0, rect.w, rect.h),
            radius: 10.0,
            fill: Some(Paint::solid(Color::rgba(0, 0, 0, 90))),
            stroke: None,
        });
        out.push(Shape::Rect {
            rect,
            radius: 10.0,
            fill: Some(Paint::solid(fill)),
            stroke: Some(Stroke::new(
                if i == doc.focused {
                    theme.accent
                } else {
                    theme.panel_edge
                },
                if i == doc.focused { 1.8 } else { 1.0 },
            )),
        });
        // Brillo cenital del cap y LED de golpe.
        out.push(Shape::Line {
            from: Point::new(rect.x + 10.0, rect.y + 2.0),
            to: Point::new(rect.x + rect.w - 10.0, rect.y + 2.0),
            stroke: Stroke::new(Color::rgba(255, 255, 255, 60), 1.2),
        });
        out.push(Shape::Circle {
            center: Point::new(rect.x + rect.w - 13.0, rect.y + 13.0),
            radius: 4.0,
            fill: Some(Paint::solid(pad.color.with_alpha(if pad.active {
                255
            } else {
                70
            }))),
            stroke: None,
        });
        out.push(text(
            Point::new(rect.x + 10.0, rect.y + rect.h - 10.0),
            &pad.label,
            10.5,
            if pad.active {
                Color::rgb(255, 255, 255)
            } else {
                theme.label_dim
            },
            Anchor::Start,
            true,
        ));
        if pad.choke_group != 0 {
            out.push(text(
                Point::new(rect.x + 10.0, rect.y + 16.0),
                &format!("CH{}", pad.choke_group),
                8.5,
                theme.label_dim,
                Anchor::Start,
                false,
            ));
        }
    }
    out
}
