//! Dibujo de la forma de onda: peaks, selección, marcadores, trim.

use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stop, Stroke};
use crate::draw_editors::{editor_frame, editor_label, RULER_H};
use crate::editors::EditorDoc;
use crate::theme::Theme;

/// Área de onda (sin regla ni etiqueta).
#[must_use]
pub fn wave_area(cell: Rect) -> Rect {
    Rect::new(
        cell.x + 8.0,
        cell.y + RULER_H,
        cell.w - 16.0,
        cell.h - RULER_H - 24.0,
    )
}

#[must_use]
pub fn draw_waveform(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let mut shapes = editor_frame(theme, cell);
    let Some(EditorDoc::Waveform(doc)) = &comp.editor else {
        return shapes;
    };
    let area = wave_area(cell);
    let mid = area.y + area.h / 2.0;
    let amp = area.h / 2.0 - 8.0;
    // Regla de segundos.
    shapes.push(Shape::Rect {
        rect: Rect::new(area.x, cell.y, area.w, RULER_H),
        radius: 0.0,
        fill: Some(Paint::Linear {
            from: Point::new(area.x, cell.y),
            to: Point::new(area.x, cell.y + RULER_H),
            stops: vec![
                Stop::new(0.0, theme.panel_top.lighten(0.06)),
                Stop::new(1.0, theme.panel_top.darken(0.28)),
            ],
        }),
        stroke: None,
    });
    let step = if doc.px_per_sec > 300.0 { 0.5 } else { 1.0 };
    let first = (doc.scroll_secs / step).floor() as i32;
    for i in 0..((area.w / (doc.px_per_sec * step)).ceil() as i32 + 2) {
        let sec = (first + i) as f32 * step;
        if sec < 0.0 {
            continue;
        }
        let x = area.x + doc.sec_to_x(sec);
        if x < area.x || x > area.x + area.w {
            continue;
        }
        shapes.push(Shape::Line {
            from: Point::new(x, cell.y + RULER_H - 7.0),
            to: Point::new(x, cell.y + RULER_H),
            stroke: Stroke::new(theme.tick, 1.2),
        });
        shapes.push(Shape::Text {
            pos: Point::new(x + 5.0, cell.y + 15.0),
            content: format!("{sec:.0}s"),
            size: 11.0,
            color: theme.label,
            anchor: Anchor::Start,
            bold: true,
            letter_spacing: 0.5,
        });
    }
    // Rejilla: vertical por segundo y horizontales de amplitud.
    for f in [0.25f32, 0.75] {
        shapes.push(Shape::Line {
            from: Point::new(area.x, area.y + area.h * f),
            to: Point::new(area.x + area.w, area.y + area.h * f),
            stroke: Stroke::new(Color::rgba(255, 255, 255, 16), 0.8),
        });
    }
    let mut gx = area.x + doc.sec_to_x(doc.scroll_secs.ceil());
    while gx < area.x + area.w {
        if gx > area.x {
            shapes.push(Shape::Line {
                from: Point::new(gx, area.y),
                to: Point::new(gx, area.y + area.h),
                stroke: Stroke::new(Color::rgba(255, 255, 255, 22), 0.8),
            });
        }
        gx += doc.px_per_sec;
    }
    // Espectrograma: celdas de calor fondo→acento→lectura.
    if doc.mode == crate::waveform::WaveformMode::Spectrogram {
        let cols = (area.w / 6.0) as usize;
        let bands = 40usize;
        let start = doc.scroll_secs;
        let end = doc.scroll_secs + area.w / doc.px_per_sec;
        let grid = doc.spectrogram(start, end, cols, bands);
        let (cw, ch) = (area.w / cols.max(1) as f32, area.h / bands as f32);
        let mut cells = Vec::new();
        for (col, levels) in grid.iter().enumerate() {
            for (band, level) in levels.iter().enumerate() {
                if *level < 0.04 {
                    continue;
                }
                let color = if *level < 0.6 {
                    theme.panel_bottom.mix(theme.accent, level / 0.6)
                } else {
                    theme.accent.mix(theme.led_display, (level - 0.6) / 0.4)
                };
                cells.push(Shape::Rect {
                    rect: Rect::new(
                        area.x + col as f32 * cw,
                        area.y + area.h - (band + 1) as f32 * ch,
                        cw + 0.5,
                        ch + 0.5,
                    ),
                    radius: 0.0,
                    fill: Some(Paint::solid(color)),
                    stroke: None,
                });
            }
        }
        shapes.push(Shape::Clip {
            rect: area,
            radius: 0.0,
            shapes: cells,
        });
    }
    // Fuera de trim: atenuado.
    for (a, b) in [(0.0, doc.trim.0), (doc.trim.1, doc.len_secs())] {
        let x = area.x + doc.sec_to_x(a);
        let w = (b - a) * doc.px_per_sec;
        if w > 0.5 {
            shapes.push(Shape::Rect {
                rect: Rect::new(x.max(area.x), area.y, w, area.h),
                radius: 0.0,
                fill: Some(Paint::solid(Color::rgba(0, 0, 0, 110))),
                stroke: None,
            });
        }
    }
    // Selección.
    if let Some((a, b)) = doc.selection {
        let x = area.x + doc.sec_to_x(a);
        shapes.push(Shape::Rect {
            rect: Rect::new(x, area.y, (b - a) * doc.px_per_sec, area.h),
            radius: 0.0,
            fill: Some(Paint::solid(theme.accent.with_alpha(52))),
            stroke: Some(Stroke::new(theme.accent.with_alpha(170), 1.0)),
        });
        for ex in [x, x + (b - a) * doc.px_per_sec] {
            shapes.push(Shape::Rect {
                rect: Rect::new(ex - 2.5, area.y + area.h / 2.0 - 13.0, 5.0, 26.0),
                radius: 2.5,
                fill: Some(Paint::solid(theme.accent)),
                stroke: None,
            });
        }
    }
    // Línea cero y peaks por columna.
    shapes.push(Shape::Line {
        from: Point::new(area.x, mid),
        to: Point::new(area.x + area.w, mid),
        stroke: Stroke::new(theme.label_dim.with_alpha(90), 0.9),
    });
    let columns = if doc.mode == crate::waveform::WaveformMode::Spectrogram {
        0
    } else {
        area.w as usize
    };
    let start = doc.scroll_secs;
    let end = doc.scroll_secs + area.w / doc.px_per_sec;
    let peaks = doc.peaks(start, end, columns);
    let wave_color = theme.accent.mix(Color::rgb(80, 200, 160), 0.35);
    let mut lines = Vec::with_capacity(peaks.len());
    for (i, (lo, hi)) in peaks.iter().enumerate() {
        let x = area.x + i as f32 + 0.5;
        let sec = doc.x_to_sec(i as f32);
        let in_trim = sec >= doc.trim.0 && sec <= doc.trim.1;
        let c = if in_trim {
            wave_color
        } else {
            wave_color.darken(0.55)
        };
        lines.push(Shape::Line {
            from: Point::new(x, mid - hi * amp),
            to: Point::new(x, mid - lo * amp),
            stroke: Stroke::new(c.with_alpha(165), 1.0),
        });
        lines.push(Shape::Line {
            from: Point::new(x, mid - hi * amp * 0.55),
            to: Point::new(x, mid - lo * amp * 0.55),
            stroke: Stroke::new(c.lighten(0.30), 1.0),
        });
    }
    shapes.push(Shape::Clip {
        rect: area,
        radius: 0.0,
        shapes: lines,
    });
    // Marcadores con banderita.
    for (i, marker) in doc.markers.iter().enumerate() {
        let x = area.x + doc.sec_to_x(*marker);
        if x < area.x || x > area.x + area.w {
            continue;
        }
        shapes.push(Shape::Line {
            from: Point::new(x, area.y),
            to: Point::new(x, area.y + area.h),
            stroke: Stroke::new(Color::rgb(250, 200, 60).with_alpha(200), 1.2),
        });
        shapes.push(Shape::Rect {
            rect: Rect::new(x, area.y + 2.0, 13.0, 13.0),
            radius: 2.5,
            fill: Some(Paint::solid(Color::rgb(250, 200, 60).darken(0.12))),
            stroke: Some(Stroke::new(Color::rgb(250, 200, 60).darken(0.5), 0.8)),
        });
        shapes.push(Shape::Text {
            pos: Point::new(x + 4.0, area.y + 13.0),
            content: format!("{}", i + 1),
            size: 10.5,
            color: Color::rgb(40, 30, 4),
            anchor: Anchor::Start,
            bold: true,
            letter_spacing: 0.0,
        });
    }
    // Handles de trim y playhead.
    for sec in [doc.trim.0, doc.trim.1] {
        let x = area.x + doc.sec_to_x(sec);
        if x >= area.x && x <= area.x + area.w {
            shapes.push(Shape::Rect {
                rect: Rect::new(x - 3.0, area.y, 6.0, area.h),
                radius: 3.0,
                fill: Some(Paint::Linear {
                    from: Point::new(x - 3.0, area.y),
                    to: Point::new(x + 3.0, area.y),
                    stops: vec![
                        Stop::new(0.0, theme.label.darken(0.35)),
                        Stop::new(0.45, theme.label),
                        Stop::new(1.0, theme.label.darken(0.4)),
                    ],
                }),
                stroke: Some(Stroke::new(theme.panel_edge, 0.8)),
            });
            for k in -1..=1 {
                shapes.push(Shape::Line {
                    from: Point::new(x - 1.6, mid + k as f32 * 7.0),
                    to: Point::new(x + 1.6, mid + k as f32 * 7.0),
                    stroke: Stroke::new(Color::rgba(0, 0, 0, 110), 1.4),
                });
            }
        }
    }
    let px = area.x + doc.sec_to_x(doc.playhead_secs);
    if px >= area.x && px <= area.x + area.w {
        shapes.push(Shape::Line {
            from: Point::new(px, cell.y),
            to: Point::new(px, area.y + area.h),
            stroke: Stroke::new(theme.danger, 1.8),
        });
    }
    shapes.push(editor_label(theme, cell, &comp.label));
    shapes
}
