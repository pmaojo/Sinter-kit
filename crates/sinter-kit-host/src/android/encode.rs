//! Display list → flujo binario para el Canvas de Android.
//!
//! Formato v1, little-endian, espejo exacto del decodificador Java
//! (`DisplayDecoder.java` que genera la CLI): cabecera
//! `u8 versión, f32 ancho, f32 alto` y operaciones con opcode `u8`.
//! Las texturas procedurales viajan como tipo+color+paso y Java las
//! aproxima (patrón de líneas/puntos); el resto es fiel: paths,
//! gradientes, texto, recorte y sombra.

use sinter_kit_ui::color::Color;
use sinter_kit_ui::display::{Anchor, DisplayList, Paint, PathCmd, Shape, Stroke, Texture};

const OP_END: u8 = 0;
const OP_PATH: u8 = 1;
const OP_CIRCLE: u8 = 2;
const OP_ELLIPSE: u8 = 3;
const OP_RECT: u8 = 4;
const OP_LINE: u8 = 5;
const OP_TEXT: u8 = 6;
const OP_SHADOW: u8 = 7;
const OP_CLIP: u8 = 8;
const OP_LAYER: u8 = 9;

/// Codifica la lista completa. El decodificador Java dibuja en el
/// mismo orden (pintor), escalando a la vista con letterbox.
#[must_use]
pub fn encode_display_list(list: &DisplayList) -> Vec<u8> {
    let mut out = Vec::with_capacity(16 + list.shapes.len() * 48);
    out.push(1);
    put_f32(&mut out, list.width);
    put_f32(&mut out, list.height);
    for shape in &list.shapes {
        put_shape(&mut out, shape);
    }
    out.push(OP_END);
    out
}

fn put_f32(out: &mut Vec<u8>, value: f32) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn put_color(out: &mut Vec<u8>, color: Color) {
    out.extend_from_slice(&[color.r, color.g, color.b, color.a]);
}

fn put_paint(out: &mut Vec<u8>, paint: &Option<Paint>) {
    match paint {
        None => out.push(0),
        Some(Paint::Solid(color)) => {
            out.push(1);
            put_color(out, *color);
        }
        Some(Paint::Linear { from, to, stops }) => {
            out.push(2);
            put_f32(out, from.x);
            put_f32(out, from.y);
            put_f32(out, to.x);
            put_f32(out, to.y);
            put_stops(out, stops);
        }
        Some(Paint::Radial {
            center,
            radius,
            stops,
        }) => {
            out.push(3);
            put_f32(out, center.x);
            put_f32(out, center.y);
            put_f32(out, *radius);
            put_stops(out, stops);
        }
        Some(Paint::Textured(texture)) => {
            out.push(4);
            let (kind, base, pitch) = match *texture {
                Texture::Knurl { base, pitch } => (0, base, pitch),
                Texture::Ribbed { base, pitch } => (1, base, pitch),
                Texture::Brushed { base } => (2, base, 0.0),
                Texture::Paper { base } => (3, base, 0.0),
            };
            out.push(kind);
            put_color(out, base);
            put_f32(out, pitch);
        }
    }
}

fn put_stops(out: &mut Vec<u8>, stops: &[sinter_kit_ui::display::Stop]) {
    out.push(stops.len().min(255) as u8);
    for stop in stops.iter().take(255) {
        put_f32(out, stop.at);
        put_color(out, stop.color);
    }
}

fn put_stroke(out: &mut Vec<u8>, stroke: &Option<Stroke>) {
    match stroke {
        None => out.push(0),
        Some(stroke) => {
            out.push(1);
            put_color(out, stroke.color);
            put_f32(out, stroke.width);
        }
    }
}

fn put_shape(out: &mut Vec<u8>, shape: &Shape) {
    match shape {
        Shape::Path { cmds, fill, stroke } => {
            out.push(OP_PATH);
            out.extend_from_slice(&(cmds.len().min(u16::MAX as usize) as u16).to_le_bytes());
            for cmd in cmds {
                match *cmd {
                    PathCmd::Move(p) => {
                        out.push(0);
                        put_f32(out, p.x);
                        put_f32(out, p.y);
                    }
                    PathCmd::Line(p) => {
                        out.push(1);
                        put_f32(out, p.x);
                        put_f32(out, p.y);
                    }
                    PathCmd::Quad(c, p) => {
                        out.push(2);
                        for v in [c.x, c.y, p.x, p.y] {
                            put_f32(out, v);
                        }
                    }
                    PathCmd::Cubic(a, b, p) => {
                        out.push(3);
                        for v in [a.x, a.y, b.x, b.y, p.x, p.y] {
                            put_f32(out, v);
                        }
                    }
                    PathCmd::Close => out.push(4),
                }
            }
            put_paint(out, fill);
            put_stroke(out, stroke);
        }
        Shape::Circle {
            center,
            radius,
            fill,
            stroke,
        } => {
            out.push(OP_CIRCLE);
            put_f32(out, center.x);
            put_f32(out, center.y);
            put_f32(out, *radius);
            put_paint(out, fill);
            put_stroke(out, stroke);
        }
        Shape::Ellipse {
            center,
            rx,
            ry,
            fill,
            stroke,
        } => {
            out.push(OP_ELLIPSE);
            for v in [center.x, center.y, *rx, *ry] {
                put_f32(out, v);
            }
            put_paint(out, fill);
            put_stroke(out, stroke);
        }
        Shape::Rect {
            rect,
            radius,
            fill,
            stroke,
        } => {
            out.push(OP_RECT);
            for v in [rect.x, rect.y, rect.w, rect.h, *radius] {
                put_f32(out, v);
            }
            put_paint(out, fill);
            put_stroke(out, stroke);
        }
        Shape::Line { from, to, stroke } => {
            out.push(OP_LINE);
            for v in [from.x, from.y, to.x, to.y] {
                put_f32(out, v);
            }
            put_stroke(out, &Some(*stroke));
        }
        Shape::Text {
            pos,
            content,
            size,
            color,
            anchor,
            bold,
            letter_spacing,
        } => {
            out.push(OP_TEXT);
            put_f32(out, pos.x);
            put_f32(out, pos.y);
            put_f32(out, *size);
            put_color(out, *color);
            out.push(match anchor {
                Anchor::Start => 0,
                Anchor::Middle => 1,
                Anchor::End => 2,
            });
            out.push(u8::from(*bold));
            put_f32(out, *letter_spacing);
            let bytes = content.as_bytes();
            out.extend_from_slice(&(bytes.len().min(u16::MAX as usize) as u16).to_le_bytes());
            out.extend_from_slice(&bytes[..bytes.len().min(u16::MAX as usize)]);
        }
        Shape::Shadow {
            center,
            rx,
            ry,
            alpha,
        } => {
            out.push(OP_SHADOW);
            for v in [center.x, center.y, *rx, *ry, *alpha] {
                put_f32(out, v);
            }
        }
        Shape::Clip {
            rect,
            radius,
            shapes,
        } => {
            out.push(OP_CLIP);
            for v in [rect.x, rect.y, rect.w, rect.h, *radius] {
                put_f32(out, v);
            }
            put_group(out, shapes);
        }
        Shape::Layer {
            dynamic, shapes, ..
        } => {
            out.push(OP_LAYER);
            out.push(u8::from(*dynamic));
            put_group(out, shapes);
        }
    }
}

fn put_group(out: &mut Vec<u8>, shapes: &[Shape]) {
    out.extend_from_slice(&(shapes.len().min(u16::MAX as usize) as u16).to_le_bytes());
    for shape in shapes {
        put_shape(out, shape);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sinter_kit_ui::display::{Point, Rect};

    #[test]
    fn cabecera_y_ops() {
        let mut list = DisplayList::new(100.0, 50.0);
        list.push(Shape::Rect {
            rect: Rect::new(0.0, 0.0, 100.0, 50.0),
            radius: 4.0,
            fill: Some(Paint::solid(Color::rgb(10, 20, 30))),
            stroke: None,
        });
        list.push(Shape::Text {
            pos: Point::new(50.0, 25.0),
            content: "CUTOFF".into(),
            size: 11.0,
            color: Color::rgb(255, 255, 255),
            anchor: Anchor::Middle,
            bold: true,
            letter_spacing: 0.5,
        });
        let bytes = encode_display_list(&list);
        assert_eq!(bytes[0], 1);
        assert_eq!(f32::from_le_bytes(bytes[1..5].try_into().unwrap()), 100.0);
        assert_eq!(bytes[9], OP_RECT);
        assert_eq!(*bytes.last().unwrap(), OP_END);
        assert!(bytes.windows(6).any(|w| w == b"CUTOFF"));
    }
}
