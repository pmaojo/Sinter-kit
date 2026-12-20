//! Dibujo de la barra de transporte: botones con icono serigrafiado,
//! LCD de posición, campo BPM con nudge/tap, segmentado de cuantización
//! y toggle de metrónomo. Vectorial sobre la display list común; los
//! colores salen de los tokens del tema (acento/peligro/etiqueta), así
//! que funciona en classic_synth y en el resto de temas.

use crate::color::Color;
use crate::component::Component;
use crate::display::{Paint, PathCmd, Point, Rect, Shape, Stop, Stroke};
use crate::draw_transport_groups::{
    caption, hw_button, lcd_screen, lcd_text, quantize_and_click, tempo_group, text, zone, AMBER,
    CREAM, DIM,
};
use crate::editors::EditorDoc;
use crate::theme::Theme;
use crate::transport_bar::{Quantize, TransportBarDoc, TransportControl};
use sinter_kit_logic::TransportState;

const GREEN: Color = Color::rgb(62, 204, 92);

/// Zonas tocables de la barra (dibujo y gesto comparten geometría).
/// Celda de diseño 1040×150, como el strip asume la suya.
#[must_use]
pub fn transport_zones(cell: Rect) -> Vec<(TransportControl, Rect)> {
    let y = cell.y + 36.0;
    let h = 64.0;
    let mut zones = vec![
        (TransportControl::Play, Rect::new(cell.x + 16.0, y, 64.0, h)),
        (TransportControl::Stop, Rect::new(cell.x + 88.0, y, 64.0, h)),
        (
            TransportControl::Record,
            Rect::new(cell.x + 160.0, y, 64.0, h),
        ),
        (
            TransportControl::Position,
            Rect::new(cell.x + 240.0, y, 200.0, h),
        ),
        (
            TransportControl::BpmDown,
            Rect::new(cell.x + 456.0, y, 30.0, h),
        ),
        (
            TransportControl::Bpm,
            Rect::new(cell.x + 492.0, y, 104.0, h),
        ),
        (
            TransportControl::BpmUp,
            Rect::new(cell.x + 602.0, y, 30.0, h),
        ),
        (TransportControl::Tap, Rect::new(cell.x + 638.0, y, 58.0, h)),
        (
            TransportControl::Metronome,
            Rect::new(cell.x + 932.0, y, 92.0, h),
        ),
    ];
    for i in 0..Quantize::ALL.len() {
        zones.push((
            TransportControl::Quantize(i),
            Rect::new(cell.x + 712.0 + i as f32 * 52.0, y, 52.0, h),
        ));
    }
    // Segunda fila: loop/punch/count-in y seek por compases.
    let y2 = cell.y + 108.0;
    let chip = |x: f32, w: f32| Rect::new(cell.x + x, y2, w, 32.0);
    zones.extend([
        (TransportControl::ToStart, chip(16.0, 64.0)),
        (TransportControl::SeekBack, chip(88.0, 64.0)),
        (TransportControl::SeekFwd, chip(160.0, 64.0)),
        (TransportControl::Loop, chip(240.0, 120.0)),
        (TransportControl::Punch, chip(368.0, 120.0)),
        (TransportControl::CountIn, chip(496.0, 200.0)),
    ]);
    zones
}

/// Chip de la segunda fila: encendido con acento si está activo.
fn chip(theme: &Theme, rect: Rect, label: &str, active: bool, out: &mut Vec<Shape>) {
    out.push(Shape::Rect {
        rect,
        radius: 6.0,
        fill: Some(Paint::solid(if active {
            theme.accent.with_alpha(70)
        } else {
            Color::rgba(0, 0, 0, 60)
        })),
        stroke: Some(Stroke::new(
            if active {
                theme.accent
            } else {
                theme.panel_edge
            },
            1.0,
        )),
    });
    out.push(text(
        Point::new(rect.center().x, rect.center().y + 4.0),
        label,
        11.0,
        if active { theme.accent } else { DIM },
        1.6,
    ));
}

fn group_label(theme: &Theme, cx: f32, y: f32, label: &str) -> Shape {
    text(Point::new(cx, y), label, 10.0, theme.label_dim, 2.2)
}

fn transport_buttons(
    theme: &Theme,
    zones: &[(TransportControl, Rect)],
    doc: &TransportBarDoc,
    out: &mut Vec<Shape>,
) {
    let state = doc.state();
    let moving = state != TransportState::Stopped;
    // Play: triángulo; verde encendido en reproducción/grabación.
    let rect = zone(zones, TransportControl::Play);
    let c = hw_button(theme, rect, moving.then_some(GREEN), out);
    let color = if moving { GREEN } else { CREAM };
    out.push(Shape::Path {
        cmds: vec![
            PathCmd::Move(Point::new(c.x - 8.0, c.y - 11.0)),
            PathCmd::Line(Point::new(c.x + 12.0, c.y)),
            PathCmd::Line(Point::new(c.x - 8.0, c.y + 11.0)),
            PathCmd::Close,
        ],
        fill: Some(Paint::solid(color)),
        stroke: None,
    });
    caption(rect, "PLAY", if moving { GREEN } else { DIM }, out);
    // Stop: cuadrado; crema en parado, atenuado en marcha.
    let rect = zone(zones, TransportControl::Stop);
    let c = hw_button(theme, rect, None, out);
    let color = if moving { DIM } else { CREAM };
    out.push(Shape::Rect {
        rect: Rect::new(c.x - 9.0, c.y - 9.0, 18.0, 18.0),
        radius: 2.0,
        fill: Some(Paint::solid(color)),
        stroke: None,
    });
    caption(rect, "STOP", color, out);
    // Record: círculo rojo; sólido grabando, parpadeo si armado en
    // parado/reproducción, anillo tenue en la fase apagada del parpadeo.
    let rect = zone(zones, TransportControl::Record);
    let recording = state == TransportState::Recording;
    let lit = recording || (doc.record_armed && doc.blink_on);
    let c = hw_button(theme, rect, lit.then_some(theme.danger), out);
    if lit {
        out.push(Shape::Circle {
            center: c,
            radius: 11.0,
            fill: Some(Paint::solid(theme.danger.lighten(0.12))),
            stroke: Some(Stroke::new(theme.danger.darken(0.4), 1.0)),
        });
        out.push(Shape::Circle {
            center: Point::new(c.x - 3.5, c.y - 3.5),
            radius: 3.2,
            fill: Some(Paint::solid(Color::rgba(255, 235, 230, 170))),
            stroke: None,
        });
    } else {
        out.push(Shape::Circle {
            center: c,
            radius: 11.0,
            fill: Some(Paint::solid(theme.danger.darken(0.62))),
            stroke: Some(Stroke::new(
                theme
                    .danger
                    .with_alpha(if doc.record_armed { 190 } else { 110 }),
                1.6,
            )),
        });
    }
    let label = if recording {
        "REC"
    } else if doc.record_armed {
        "ARMED"
    } else {
        "REC"
    };
    caption(
        rect,
        label,
        if lit { theme.danger.lighten(0.25) } else { DIM },
        out,
    );
}

/// Dibuja la barra completa.
#[must_use]
pub fn draw_transport_bar(theme: &Theme, cell: Rect, comp: &Component) -> Vec<Shape> {
    let fallback = TransportBarDoc::default();
    let doc = match &comp.editor {
        Some(EditorDoc::Transport(doc)) => doc,
        _ => &fallback,
    };
    let zones = transport_zones(cell);
    let mut out = vec![Shape::Rect {
        rect: cell,
        radius: 10.0,
        fill: Some(Paint::Linear {
            from: Point::new(cell.x, cell.y),
            to: Point::new(cell.x, cell.y + cell.h),
            stops: vec![
                Stop::new(0.0, theme.panel_top.lighten(0.05)),
                Stop::new(1.0, theme.panel_bottom.darken(0.10)),
            ],
        }),
        stroke: Some(Stroke::new(theme.panel_edge, 1.2)),
    }];
    let label_y = cell.y + 24.0;
    out.push(group_label(theme, cell.x + 120.0, label_y, "TRANSPORT"));
    out.push(group_label(theme, cell.x + 340.0, label_y, "POSITION"));
    out.push(group_label(theme, cell.x + 576.0, label_y, "TEMPO"));
    out.push(group_label(theme, cell.x + 816.0, label_y, "QUANTIZE"));
    out.push(group_label(theme, cell.x + 978.0, label_y, "METRONOME"));
    transport_buttons(theme, &zones, doc, &mut out);
    // LCD de posición compás.tiempo.semicorchea + compás.
    let lcd = zone(&zones, TransportControl::Position);
    lcd_screen(lcd, &mut out);
    lcd_text(lcd, &doc.position_text(), 34.0, 3.0, &mut out);
    out.push(text(
        Point::new(lcd.center().x, lcd.y + lcd.h - 11.0),
        &format!("BAR | BEAT | 16TH | {}", doc.signature_text()),
        9.0,
        AMBER.with_alpha(200),
        1.8,
    ));
    tempo_group(theme, &zones, doc, &mut out);
    quantize_and_click(theme, &zones, doc, &mut out);
    // Segunda fila: seek, loop, punch y count-in.
    chip(
        theme,
        zone(&zones, TransportControl::ToStart),
        "|<<",
        false,
        &mut out,
    );
    chip(
        theme,
        zone(&zones, TransportControl::SeekBack),
        "<< BAR",
        false,
        &mut out,
    );
    chip(
        theme,
        zone(&zones, TransportControl::SeekFwd),
        "BAR >>",
        false,
        &mut out,
    );
    chip(
        theme,
        zone(&zones, TransportControl::Loop),
        "LOOP",
        doc.transport.loop_region.is_some(),
        &mut out,
    );
    chip(
        theme,
        zone(&zones, TransportControl::Punch),
        if doc.transport.recording_active() {
            "PUNCH ●"
        } else {
            "PUNCH"
        },
        doc.transport.punch_region.is_some(),
        &mut out,
    );
    chip(
        theme,
        zone(&zones, TransportControl::CountIn),
        &format!("COUNT-IN {} BAR", doc.count_in_bars),
        doc.count_in_bars > 0,
        &mut out,
    );
    if doc.transport.in_count_in() {
        out.push(text(
            Point::new(cell.x + 760.0, cell.y + 128.0),
            &format!(
                "COUNT-IN {:.0}",
                doc.transport.count_in_remaining_beats().ceil()
            ),
            13.0,
            theme.danger,
            1.6,
        ));
    }
    // Etiqueta del componente bajo la placa, como el resto de editores
    // compuestos la llevan dentro; aquí la placa ya rotula los grupos.
    let _ = &comp.label;
    out
}
