//! Dibujo del timeline: cabeceras de pista, clips, loop y playhead.

use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stop, Stroke};
use crate::draw_editors::{beat_grid, beat_ruler, editor_frame, editor_label, playhead, RULER_H};
use crate::editors::EditorDoc;
use crate::theme::Theme;

/// Ancho de la cabecera de pista.
pub const HEADER_W: f32 = 104.0;

/// Área de clips (sin cabeceras ni regla).
#[must_use]
pub fn timeline_area(cell: Rect) -> Rect {
    Rect::new(
        cell.x + HEADER_W,
        cell.y + RULER_H,
        cell.w - HEADER_W - 6.0,
        cell.h - RULER_H - 24.0,
    )
}

/// Alto de una pista según cuántas haya.
#[must_use]
pub fn track_h(cell: Rect, tracks: usize) -> f32 {
    timeline_area(cell).h / tracks.max(1) as f32
}

#[must_use]
pub fn draw_timeline(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let mut shapes = editor_frame(theme, cell);
    let Some(EditorDoc::Timeline(doc)) = &comp.editor else {
        return shapes;
    };
    let area = timeline_area(cell);
    let th = track_h(cell, doc.tracks.len());
    // Bandas de pista alternas y separadores.
    for (i, track) in doc.tracks.iter().enumerate() {
        let y = area.y + i as f32 * th;
        if i % 2 == 1 {
            shapes.push(Shape::Rect {
                rect: Rect::new(area.x, y, area.w, th),
                radius: 0.0,
                fill: Some(Paint::solid(Color::rgba(255, 255, 255, 14))),
                stroke: None,
            });
        }
        shapes.push(Shape::Line {
            from: Point::new(cell.x + 4.0, y + th),
            to: Point::new(area.x + area.w, y + th),
            stroke: Stroke::new(theme.label_dim.with_alpha(70), 0.8),
        });
        // Cabecera: chip de color, nombre y mute.
        shapes.push(Shape::Rect {
            rect: Rect::new(cell.x + 8.0, y + 7.0, 10.0, th - 14.0),
            radius: 3.0,
            fill: Some(Paint::Linear {
                from: Point::new(cell.x, y),
                to: Point::new(cell.x, y + th),
                stops: vec![
                    Stop::new(0.0, track.color.lighten(0.25)),
                    Stop::new(1.0, track.color.darken(0.25)),
                ],
            }),
            stroke: Some(Stroke::new(track.color.darken(0.55), 0.8)),
        });
        shapes.push(Shape::Text {
            pos: Point::new(cell.x + 26.0, y + th / 2.0 + 4.0),
            content: track.name.to_uppercase(),
            size: 12.0,
            color: if track.muted {
                theme.label_dim
            } else {
                theme.label
            },
            anchor: Anchor::Start,
            bold: true,
            letter_spacing: 1.2,
        });
        if track.muted {
            shapes.push(Shape::Text {
                pos: Point::new(cell.x + HEADER_W - 12.0, y + th / 2.0 + 4.0),
                content: "M".into(),
                size: 11.0,
                color: theme.danger,
                anchor: Anchor::Middle,
                bold: true,
                letter_spacing: 0.0,
            });
        }
    }
    shapes.extend(beat_grid(theme, area, &doc.view));
    // Clips con nombre; seleccionado con borde claro.
    let mut clips = Vec::new();
    for (ti, track) in doc.tracks.iter().enumerate() {
        for (ci, clip) in track.clips.iter().enumerate() {
            let x = area.x + doc.view.beat_to_x(clip.start_beats);
            let w = (clip.len_beats * doc.view.px_per_beat - 3.0).max(8.0);
            let y = area.y + ti as f32 * th + 4.0;
            let base = if track.muted {
                clip.color.mix(Color::rgb(90, 90, 90), 0.65)
            } else {
                clip.color
            };
            clips.push(Shape::Rect {
                rect: Rect::new(x + 1.5, y + 2.5, w, th - 8.0),
                radius: 5.0,
                fill: Some(Paint::solid(Color::rgba(0, 0, 0, 100))),
                stroke: None,
            });
            clips.push(Shape::Rect {
                rect: Rect::new(x, y, w, th - 8.0),
                radius: 5.0,
                fill: Some(Paint::Linear {
                    from: Point::new(x, y),
                    to: Point::new(x, y + th),
                    stops: vec![
                        Stop::new(0.0, base.lighten(0.22)),
                        Stop::new(1.0, base.darken(0.25)),
                    ],
                }),
                stroke: Some(Stroke::new(
                    if doc.selected == Some((ti, ci)) {
                        Color::rgb(255, 255, 255)
                    } else {
                        base.darken(0.55)
                    },
                    if doc.selected == Some((ti, ci)) {
                        1.8
                    } else {
                        1.0
                    },
                )),
            });
            clips.push(Shape::Line {
                from: Point::new(x + 5.0, y + 1.6),
                to: Point::new(x + w - 5.0, y + 1.6),
                stroke: Stroke::new(Color::rgba(255, 255, 255, 95), 1.3),
            });
            clips.push(Shape::Line {
                from: Point::new(x + 5.0, y + th - 9.6),
                to: Point::new(x + w - 5.0, y + th - 9.6),
                stroke: Stroke::new(Color::rgba(0, 0, 0, 70), 1.2),
            });
            for k in 0..((w / 14.0) as usize).min(40) {
                let lx = x + 6.0 + k as f32 * 14.0;
                let lh = 4.0 + ((k * 37 + ti * 11) % 9) as f32;
                clips.push(Shape::Line {
                    from: Point::new(lx, y + th - 16.0 - lh),
                    to: Point::new(lx, y + th - 16.0),
                    stroke: Stroke::new(Color::rgba(0, 0, 0, 55), 2.2),
                });
            }
            if w > 44.0 {
                clips.push(Shape::Text {
                    pos: Point::new(x + 8.0, y + 17.2),
                    content: clip.name.clone(),
                    size: 11.0,
                    color: Color::rgba(0, 0, 0, 120),
                    anchor: Anchor::Start,
                    bold: true,
                    letter_spacing: 0.4,
                });
                clips.push(Shape::Text {
                    pos: Point::new(x + 8.0, y + 16.0),
                    content: clip.name.clone(),
                    size: 11.0,
                    color: Color::rgba(255, 255, 255, 235),
                    anchor: Anchor::Start,
                    bold: true,
                    letter_spacing: 0.4,
                });
            }
        }
    }
    shapes.push(Shape::Clip {
        rect: area,
        radius: 0.0,
        shapes: clips,
    });
    shapes.extend(beat_ruler(
        theme,
        Rect::new(area.x, cell.y, area.w, RULER_H),
        &doc.view,
    ));
    // Región de loop sobre la regla y el área.
    if let Some((a, b)) = doc.loop_region {
        let x = area.x + doc.view.beat_to_x(a);
        let w = (b - a) * doc.view.px_per_beat;
        shapes.push(Shape::Rect {
            rect: Rect::new(x, cell.y + 2.0, w, RULER_H - 4.0),
            radius: 4.0,
            fill: Some(Paint::solid(theme.accent.with_alpha(90))),
            stroke: Some(Stroke::new(theme.accent, 1.2)),
        });
        shapes.push(Shape::Rect {
            rect: Rect::new(x, area.y, w, area.h),
            radius: 0.0,
            fill: Some(Paint::solid(theme.accent.with_alpha(22))),
            stroke: None,
        });
    }
    shapes.extend(playhead(
        theme,
        Rect::new(area.x, cell.y, area.w, area.h + RULER_H),
        area.x + doc.view.beat_to_x(doc.playhead_beats),
    ));
    shapes.push(editor_label(theme, cell, &comp.label));
    shapes
}
