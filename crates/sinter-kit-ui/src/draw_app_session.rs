//! Dibujo de la matriz de sesión: cabeceras de pista, clips con estado
//! y botones de escena. Geometría compartida con el gesto.

use crate::app_session::{ClipState, SessionGridDoc};
use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, PathCmd, Point, Rect, Shape, Stroke};
use crate::draw_app_util::{plate, small_button, surface, text, truncate};
use crate::editors::EditorDoc;
use crate::theme::Theme;

const GREEN: Color = Color::rgb(62, 204, 92);
const HEADER_H: f32 = 58.0;
const SCENE_W: f32 = 66.0;

/// Zona tocable de la matriz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionZone {
    Clip(usize, usize),
    Scene(usize),
    Mute(usize),
    Solo(usize),
    Arm(usize),
}

/// Zonas de la matriz para `tracks`×`scenes` (dibujo y gesto).
#[must_use]
pub fn session_zones(cell: Rect, tracks: usize, scenes: usize) -> Vec<(SessionZone, Rect)> {
    let mut zones = Vec::new();
    if tracks == 0 || scenes == 0 {
        return zones;
    }
    let grid_x = cell.x + 14.0 + SCENE_W + 8.0;
    let grid_w = cell.x + cell.w - 14.0 - grid_x;
    let col_w = (grid_w - 6.0 * (tracks - 1) as f32) / tracks as f32;
    let head_y = cell.y + 32.0;
    for t in 0..tracks {
        let x = grid_x + t as f32 * (col_w + 6.0);
        for (i, zone) in [
            SessionZone::Mute(t),
            SessionZone::Solo(t),
            SessionZone::Arm(t),
        ]
        .into_iter()
        .enumerate()
        {
            zones.push((
                zone,
                Rect::new(x + 8.0 + i as f32 * 30.0, head_y + 30.0, 26.0, 20.0),
            ));
        }
    }
    let grid_y = head_y + HEADER_H + 6.0;
    let grid_h = cell.y + cell.h - 14.0 - grid_y;
    let row_h = (grid_h - 6.0 * (scenes - 1) as f32) / scenes as f32;
    for s in 0..scenes {
        let y = grid_y + s as f32 * (row_h + 6.0);
        zones.push((
            SessionZone::Scene(s),
            Rect::new(cell.x + 14.0, y, SCENE_W, row_h),
        ));
        for t in 0..tracks {
            let x = grid_x + t as f32 * (col_w + 6.0);
            zones.push((SessionZone::Clip(t, s), Rect::new(x, y, col_w, row_h)));
        }
    }
    zones
}

fn zone_rect(zones: &[(SessionZone, Rect)], want: SessionZone) -> Rect {
    zones
        .iter()
        .find(|(z, _)| *z == want)
        .map_or(Rect::new(0.0, 0.0, 0.0, 0.0), |(_, r)| *r)
}

fn clip_icon(state: ClipState, center: Point, color: Color, out: &mut Vec<Shape>) {
    match state {
        ClipState::Playing | ClipState::Queued => out.push(Shape::Path {
            cmds: vec![
                PathCmd::Move(Point::new(center.x - 5.0, center.y - 7.0)),
                PathCmd::Line(Point::new(center.x + 8.0, center.y)),
                PathCmd::Line(Point::new(center.x - 5.0, center.y + 7.0)),
                PathCmd::Close,
            ],
            fill: Some(Paint::solid(color)),
            stroke: None,
        }),
        ClipState::Stopped | ClipState::QueuedStop => out.push(Shape::Rect {
            rect: Rect::new(center.x - 6.0, center.y - 6.0, 12.0, 12.0),
            radius: 2.0,
            fill: Some(Paint::solid(color)),
            stroke: None,
        }),
        ClipState::Recording => out.push(Shape::Circle {
            center,
            radius: 7.0,
            fill: Some(Paint::solid(Color::rgb(232, 48, 38))),
            stroke: None,
        }),
    }
}

/// Dibuja la matriz de sesión completa.
#[must_use]
pub fn draw_session_grid(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let fallback = SessionGridDoc::default();
    let doc = match &comp.editor {
        Some(EditorDoc::SessionGrid(d)) => d,
        _ => &fallback,
    };
    let mut out = Vec::new();
    plate(theme, cell, "SESSION", &mut out);
    let zones = session_zones(cell, doc.tracks.len(), doc.scenes.len());
    // Cabeceras de pista: color, nombre, M/S/A y medidor.
    for (t, track) in doc.tracks.iter().enumerate() {
        let mute = zone_rect(&zones, SessionZone::Mute(t));
        let col_w = zone_rect(&zones, SessionZone::Clip(t, 0)).w;
        let head = Rect::new(mute.x - 8.0, cell.y + 32.0, col_w, HEADER_H);
        out.push(Shape::Rect {
            rect: head,
            radius: 7.0,
            fill: Some(Paint::solid(surface(theme))),
            stroke: Some(Stroke::new(theme.panel_edge, 1.0)),
        });
        out.push(Shape::Rect {
            rect: Rect::new(head.x, head.y, head.w, 6.0),
            radius: 3.0,
            fill: Some(Paint::solid(track.color)),
            stroke: None,
        });
        out.push(text(
            Point::new(head.x + 10.0, head.y + 24.0),
            &truncate(&track.name, 14),
            12.0,
            theme.label,
            Anchor::Start,
            true,
        ));
        small_button(
            theme,
            mute,
            "M",
            track.muted.then_some(theme.accent),
            &mut out,
        );
        small_button(
            theme,
            zone_rect(&zones, SessionZone::Solo(t)),
            "S",
            track.solo.then_some(Color::rgb(246, 196, 36)),
            &mut out,
        );
        small_button(
            theme,
            zone_rect(&zones, SessionZone::Arm(t)),
            "●",
            track.armed.then_some(theme.danger),
            &mut out,
        );
        // Medidor mini a la derecha de los botones.
        let meter = Rect::new(head.x + head.w - 34.0, head.y + 32.0, 26.0, 7.0);
        out.push(Shape::Rect {
            rect: meter,
            radius: 3.0,
            fill: Some(Paint::solid(theme.label_dim.with_alpha(60))),
            stroke: None,
        });
        let level = if doc.audible(t) {
            track.level.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if level > 0.01 {
            out.push(Shape::Rect {
                rect: Rect::new(meter.x, meter.y, meter.w * level, meter.h),
                radius: 3.0,
                fill: Some(Paint::solid(if level > 0.85 {
                    theme.danger
                } else {
                    GREEN
                })),
                stroke: None,
            });
        }
    }
    // Botones de escena y clips.
    for (s, scene) in doc.scenes.iter().enumerate() {
        let rect = zone_rect(&zones, SessionZone::Scene(s));
        small_button(theme, rect, "▶", None, &mut out);
        out.push(text(
            Point::new(rect.center().x, rect.y + rect.h - 7.0),
            &truncate(scene, 9),
            8.5,
            theme.label_dim,
            Anchor::Middle,
            true,
        ));
        for (t, track) in doc.tracks.iter().enumerate() {
            let rect = zone_rect(&zones, SessionZone::Clip(t, s));
            let selected = doc.selected == Some((t, s));
            match track.clips.get(s).and_then(|c| c.as_ref()) {
                None => {
                    out.push(Shape::Rect {
                        rect,
                        radius: 7.0,
                        fill: Some(Paint::solid(surface(theme).with_alpha(120))),
                        stroke: Some(Stroke::new(theme.label_dim.with_alpha(70), 1.0)),
                    });
                    if track.armed {
                        out.push(text(
                            Point::new(rect.center().x, rect.center().y + 5.0),
                            "●",
                            13.0,
                            theme.danger.with_alpha(150),
                            Anchor::Middle,
                            true,
                        ));
                    }
                }
                Some(clip) => {
                    let queued = matches!(clip.state, ClipState::Queued | ClipState::QueuedStop);
                    let alpha = if queued && !doc.blink_on { 110 } else { 235 };
                    let base = track.color.darken(match clip.state {
                        ClipState::Playing | ClipState::Recording => 0.05,
                        ClipState::Stopped => 0.45,
                        _ => 0.25,
                    });
                    out.push(Shape::Rect {
                        rect,
                        radius: 7.0,
                        fill: Some(Paint::solid(base.with_alpha(alpha))),
                        stroke: Some(Stroke::new(
                            if selected {
                                Color::rgb(255, 255, 255)
                            } else {
                                base.darken(0.4)
                            },
                            if selected { 2.0 } else { 1.0 },
                        )),
                    });
                    clip_icon(
                        clip.state,
                        Point::new(rect.x + 18.0, rect.center().y - 4.0),
                        Color::rgb(255, 255, 255),
                        &mut out,
                    );
                    out.push(text(
                        Point::new(rect.x + 34.0, rect.center().y),
                        &truncate(&clip.name, 13),
                        11.5,
                        Color::rgb(255, 255, 255),
                        Anchor::Start,
                        true,
                    ));
                    if matches!(clip.state, ClipState::Playing | ClipState::Recording) {
                        let bar =
                            Rect::new(rect.x + 8.0, rect.y + rect.h - 10.0, rect.w - 16.0, 4.0);
                        out.push(Shape::Rect {
                            rect: bar,
                            radius: 2.0,
                            fill: Some(Paint::solid(Color::rgba(0, 0, 0, 90))),
                            stroke: None,
                        });
                        out.push(Shape::Rect {
                            rect: Rect::new(
                                bar.x,
                                bar.y,
                                bar.w * clip.progress.clamp(0.0, 1.0),
                                bar.h,
                            ),
                            radius: 2.0,
                            fill: Some(Paint::solid(Color::rgb(255, 255, 255))),
                            stroke: None,
                        });
                    }
                }
            }
        }
    }
    out
}
