//! Dibujo de la mesa completa: canales con sends, retornos y master.

use crate::color::Color;
use crate::component::Component;
use crate::display::{Anchor, Paint, Point, Rect, Shape, Stroke};
use crate::draw_editors::{editor_frame, editor_label};
use crate::draw_rack::{chip, text};
use crate::editors::EditorDoc;
use crate::mixer::StripKind;
use crate::theme::Theme;

/// Zona de un strip de la mesa completa.
#[must_use]
pub fn mixer_strip_zone(cell: Rect, idx: usize, strips: usize) -> Rect {
    let w = (cell.w - 32.0) / strips.max(1) as f32;
    Rect::new(
        cell.x + 16.0 + idx as f32 * w,
        cell.y + 36.0,
        w - 8.0,
        cell.h - 64.0,
    )
}

#[must_use]
pub fn draw_mixer(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let mut out = editor_frame(theme, cell);
    let Some(EditorDoc::MixerDesk(doc)) = &comp.editor else {
        return out;
    };
    let strips = doc.strips();
    let any_solo = doc.any_solo();
    for (i, strip) in strips.iter().enumerate() {
        let zone = mixer_strip_zone(cell, i, strips.len());
        let selected = doc.selected == i;
        out.push(Shape::Rect {
            rect: zone,
            radius: 8.0,
            fill: Some(Paint::solid(strip.color.with_alpha(match strip.kind {
                StripKind::Channel => 26,
                StripKind::Return => 44,
                StripKind::Master => 60,
            }))),
            stroke: Some(Stroke::new(
                if selected {
                    theme.accent
                } else {
                    theme.panel_edge
                },
                if selected { 2.0 } else { 1.0 },
            )),
        });
        out.push(text(
            Point::new(zone.center().x, zone.y + 22.0),
            &strip.name,
            13.0,
            theme.label,
            Anchor::Middle,
        ));
        out.push(text(
            Point::new(zone.center().x, zone.y + 38.0),
            match strip.kind {
                StripKind::Channel => "CH",
                StripKind::Return => "RETURN",
                StripKind::Master => "MASTER",
            },
            8.5,
            strip.color,
            Anchor::Middle,
        ));
        // Sends A/B como mini barras (solo canales).
        if strip.kind == StripKind::Channel {
            for (row, (amount, pre)) in [
                (strip.send_a, strip.send_pre_a),
                (strip.send_b, strip.send_pre_b),
            ]
            .iter()
            .enumerate()
            {
                let y = zone.y + 52.0 + row as f32 * 22.0;
                out.push(text(
                    Point::new(zone.x + 10.0, y + 10.0),
                    &format!(
                        "{}{}",
                        if row == 0 { "A" } else { "B" },
                        if *pre { "·pre" } else { "" }
                    ),
                    9.0,
                    theme.label_dim,
                    Anchor::Start,
                ));
                let bar = Rect::new(zone.x + 44.0, y, zone.w - 56.0, 9.0);
                out.push(Shape::Rect {
                    rect: bar,
                    radius: 4.0,
                    fill: Some(Paint::solid(Color::rgba(0, 0, 0, 90))),
                    stroke: None,
                });
                out.push(Shape::Rect {
                    rect: Rect::new(bar.x, bar.y, bar.w * amount.clamp(0.0, 1.0), bar.h),
                    radius: 4.0,
                    fill: Some(Paint::solid(theme.accent.with_alpha(200))),
                    stroke: None,
                });
            }
        }
        // Fader vertical + medidor.
        let track = Rect::new(zone.center().x - 4.0, zone.y + 110.0, 8.0, zone.h - 190.0);
        out.push(Shape::Rect {
            rect: track,
            radius: 4.0,
            fill: Some(Paint::solid(Color::rgba(0, 0, 0, 110))),
            stroke: None,
        });
        let fy = track.y + track.h * (1.0 - strip.fader.clamp(0.0, 1.0));
        out.push(Shape::Rect {
            rect: Rect::new(zone.center().x - 22.0, fy - 7.0, 44.0, 14.0),
            radius: 4.0,
            fill: Some(Paint::solid(theme.panel_top.lighten(0.15))),
            stroke: Some(Stroke::new(theme.panel_edge, 1.0)),
        });
        let meter_h = track.h * strip.level.clamp(0.0, 1.0);
        out.push(Shape::Rect {
            rect: Rect::new(
                zone.x + zone.w - 18.0,
                track.y + track.h - meter_h,
                7.0,
                meter_h,
            ),
            radius: 3.0,
            fill: Some(Paint::solid(
                if strip.level > 0.9 {
                    theme.danger
                } else {
                    Color::rgb(62, 204, 92)
                }
                .with_alpha(210),
            )),
            stroke: None,
        });
        let audible = strip.audible(any_solo) || strip.kind == StripKind::Master;
        chip(
            Rect::new(zone.x + 10.0, zone.y + zone.h - 64.0, 38.0, 22.0),
            "M",
            strip.mute,
            theme,
            &mut out,
        );
        chip(
            Rect::new(zone.x + zone.w - 48.0, zone.y + zone.h - 64.0, 38.0, 22.0),
            "S",
            strip.solo,
            theme,
            &mut out,
        );
        out.push(text(
            Point::new(zone.center().x, zone.y + zone.h - 14.0),
            &format!("{:.1} dB", strip.fader_db()),
            10.5,
            if audible {
                theme.label
            } else {
                theme.label_dim
            },
            Anchor::Middle,
        ));
    }
    out.push(editor_label(theme, cell, &comp.label));
    out
}
