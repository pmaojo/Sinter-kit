//! Dibujo del piano roll: teclas laterales, rejilla, notas por velocidad.

use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stop, Stroke};
use crate::draw_editors::{beat_grid, beat_ruler, editor_frame, editor_label, playhead, RULER_H};
use crate::editors::{is_black_key, note_name, EditorDoc};
use crate::theme::Theme;

/// Ancho de la columna de teclas.
pub const KEYS_W: f32 = 48.0;

/// Área de edición (sin teclas ni regla) dentro de la celda.
#[must_use]
pub fn piano_area(cell: Rect) -> Rect {
    Rect::new(
        cell.x + KEYS_W,
        cell.y + RULER_H,
        cell.w - KEYS_W - 6.0,
        cell.h - RULER_H - 24.0,
    )
}

/// Alto de una fila de semitono.
#[must_use]
pub fn row_h(cell: Rect, rows: u8) -> f32 {
    piano_area(cell).h / f32::from(rows.max(1))
}

#[must_use]
pub fn draw_piano_roll(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let mut shapes = editor_frame(theme, cell);
    let Some(EditorDoc::PianoRoll(doc)) = &comp.editor else {
        return shapes;
    };
    let area = piano_area(cell);
    let rows = doc.high_midi - doc.low_midi + 1;
    let rh = row_h(cell, rows);
    // Filas: teclas negras más oscuras, C con línea de octava.
    for i in 0..rows {
        let midi = doc.high_midi - i;
        let y = area.y + i as f32 * rh;
        if is_black_key(midi) {
            shapes.push(Shape::Rect {
                rect: Rect::new(area.x, y, area.w, rh),
                radius: 0.0,
                fill: Some(Paint::solid(Color::rgba(0, 0, 0, 58))),
                stroke: None,
            });
        }
        shapes.push(Shape::Line {
            from: Point::new(area.x, y + rh),
            to: Point::new(area.x + area.w, y + rh),
            stroke: Stroke::new(Color::rgba(255, 255, 255, 13), 0.8),
        });
        if midi % 12 == 0 {
            shapes.push(Shape::Line {
                from: Point::new(area.x, y + rh),
                to: Point::new(area.x + area.w, y + rh),
                stroke: Stroke::new(theme.label_dim.with_alpha(120), 1.0),
            });
        }
    }
    shapes.extend(beat_grid(theme, area, &doc.view));
    // Notas: color por velocidad, borde claro si seleccionada.
    let clip = Shape::Clip {
        rect: area,
        radius: 0.0,
        shapes: doc
            .notes
            .iter()
            .enumerate()
            .flat_map(|(idx, note)| {
                let x = area.x + doc.view.beat_to_x(note.start_beats);
                let w = (note.len_beats * doc.view.px_per_beat - 2.0).max(4.0);
                let y = area.y + f32::from(doc.high_midi - note.midi) * rh + 1.0;
                let base = theme
                    .accent
                    .mix(Color::rgb(255, 176, 64), note.velocity * 0.45)
                    .darken(0.38 * (1.0 - note.velocity));
                let nh = (rh - 1.2).max(4.0);
                vec![
                    Shape::Rect {
                        rect: Rect::new(x + 1.2, y + 1.6, w, nh),
                        radius: 3.0,
                        fill: Some(Paint::solid(Color::rgba(0, 0, 0, 95))),
                        stroke: None,
                    },
                    Shape::Rect {
                        rect: Rect::new(x, y, w, nh),
                        radius: 3.0,
                        fill: Some(Paint::Linear {
                            from: Point::new(x, y),
                            to: Point::new(x, y + rh),
                            stops: vec![
                                Stop::new(0.0, base.lighten(0.30)),
                                Stop::new(0.4, base),
                                Stop::new(1.0, base.darken(0.28)),
                            ],
                        }),
                        stroke: Some(Stroke::new(
                            if doc.selected == Some(idx) {
                                Color::rgb(255, 255, 255)
                            } else {
                                base.darken(0.55)
                            },
                            if doc.selected == Some(idx) { 1.8 } else { 1.0 },
                        )),
                    },
                    Shape::Line {
                        from: Point::new(x + 3.0, y + 1.2),
                        to: Point::new(x + w - 3.0, y + 1.2),
                        stroke: Stroke::new(Color::rgba(255, 255, 255, 105), 1.0),
                    },
                ]
            })
            .collect(),
    };
    shapes.push(clip);
    // Teclas laterales con nombre en cada C.
    for i in 0..rows {
        let midi = doc.high_midi - i;
        let y = area.y + i as f32 * rh;
        let black = is_black_key(midi);
        let kw = if black { KEYS_W - 20.0 } else { KEYS_W - 6.0 };
        let kc = if black {
            Color::rgb(28, 27, 29)
        } else {
            Color::rgb(236, 233, 226)
        };
        shapes.push(Shape::Rect {
            rect: Rect::new(cell.x + 4.0, y, kw, rh - 0.6),
            radius: 2.0,
            fill: Some(Paint::Linear {
                from: Point::new(cell.x, y),
                to: Point::new(cell.x, y + rh),
                stops: vec![
                    Stop::new(0.0, kc.lighten(if black { 0.35 } else { 0.05 })),
                    Stop::new(1.0, kc.darken(if black { 0.3 } else { 0.14 })),
                ],
            }),
            stroke: Some(Stroke::new(theme.panel_edge, 0.7)),
        });
        if midi % 12 == 0 {
            shapes.push(Shape::Text {
                pos: Point::new(cell.x + KEYS_W - 10.0, y + rh - 2.5),
                content: note_name(midi),
                size: 9.5,
                color: Color::rgb(70, 66, 60),
                anchor: Anchor::End,
                bold: true,
                letter_spacing: 0.0,
            });
        }
    }
    shapes.extend(beat_ruler(
        theme,
        Rect::new(area.x, cell.y, area.w, RULER_H),
        &doc.view,
    ));
    shapes.extend(playhead(
        theme,
        Rect::new(area.x, cell.y, area.w, area.h + RULER_H),
        area.x + doc.view.beat_to_x(doc.playhead_beats),
    ));
    shapes.push(editor_label(theme, cell, &comp.label));
    shapes
}
