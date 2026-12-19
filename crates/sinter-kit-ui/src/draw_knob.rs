//! Modelos de knob dibujados desde cero como vector, luz fija del tema.

use crate::color::Color;
use crate::component::{Component, KnobModel};
use crate::display::{Paint, PathCmd, Point, Rect, Shape, Stroke, Texture};
use crate::draw_util::{brushed_disc, contact_shadow, cylinder, label, specular_arc, tick_ring};
use crate::theme::Theme;

const BLACK: Color = Color::rgb(28, 27, 29);
const BAKELITE: Color = Color::rgb(36, 30, 28);
const ALU: Color = Color::rgb(196, 198, 202);
const WHITE_LINE: Color = Color::rgb(245, 242, 235);

/// Dibuja un knob en su celda según el modelo.
#[must_use]
pub fn draw_knob(theme: &Theme, cell: Rect, comp: &Component, model: KnobModel) -> Vec<Shape> {
    let angle = comp.knob_angle();
    let mut shapes = Vec::new();
    match model {
        KnobModel::ChickenHead => chicken_head(theme, cell, angle, &mut shapes),
        KnobModel::KnurledAlu => knurled_alu(theme, cell, angle, &mut shapes),
        KnobModel::Skirted => skirted(theme, cell, angle, &mut shapes),
        KnobModel::StarBakelite => star(theme, cell, angle, &mut shapes),
        KnobModel::MiniColor(color) => mini(theme, cell, angle, color, &mut shapes),
    }
    shapes.push(label(theme, cell, &comp.label));
    shapes
}

fn center_of(cell: Rect, dy: f32) -> Point {
    Point::new(cell.center().x, cell.y + dy)
}

fn indicator(center: Point, r0: f32, r1: f32, angle: f32, color: Color, width: f32) -> Shape {
    Shape::Line {
        from: Point::polar(center, r0, angle),
        to: Point::polar(center, r1, angle),
        stroke: Stroke::new(color, width),
    }
}

fn chicken_head(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 56.0);
    out.extend(tick_ring(theme, c, 44.0, 5));
    out.push(contact_shadow(theme, c, 40.0, 36.0));
    // Silueta de púa del chicken-head: redonda detrás, punta delante en la
    // dirección del valor, sobre falda circular.
    out.extend(cylinder(theme, c, 31.0, BLACK.darken(0.1)));
    let mut cmds = Vec::new();
    for i in 0..=72 {
        let t = i as f32 / 72.0 * 360.0;
        let r = 28.0 + 11.0 * ((t.to_radians().cos() + 1.0) / 2.0).powf(1.6);
        let p = Point::polar(c, r, angle + t);
        cmds.push(if i == 0 {
            PathCmd::Move(p)
        } else {
            PathCmd::Line(p)
        });
    }
    cmds.push(PathCmd::Close);
    let (lx, ly) = theme.light.direction();
    out.push(Shape::Path {
        cmds,
        fill: Some(Paint::lit(
            c,
            36.0,
            (lx, ly),
            BLACK.lighten(0.4),
            BLACK.darken(0.42),
        )),
        stroke: Some(Stroke::new(BLACK.darken(0.65), 1.3)),
    });
    // Aleta puntero clásica: cresta estrecha y elevada del eje a la punta,
    // con gradiente de la luz del tema y filo claro en el lado iluminado.
    let a = angle.to_radians();
    let (ux, uy) = (a.sin(), -a.cos());
    let (vx, vy) = (a.cos(), a.sin());
    let p = |along: f32, side: f32| {
        Point::new(c.x + ux * along + vx * side, c.y + uy * along + vy * side)
    };
    out.push(Shape::Path {
        cmds: vec![
            PathCmd::Move(p(37.0, 0.0)),
            PathCmd::Cubic(p(28.0, 5.5), p(16.0, 8.5), p(4.0, 8.5)),
            PathCmd::Cubic(p(-5.0, 8.5), p(-12.0, 5.0), p(-13.0, 0.0)),
            PathCmd::Cubic(p(-12.0, -5.0), p(-5.0, -8.5), p(4.0, -8.5)),
            PathCmd::Cubic(p(16.0, -8.5), p(28.0, -5.5), p(37.0, 0.0)),
            PathCmd::Close,
        ],
        fill: Some(Paint::lit(
            c,
            34.0,
            (lx, ly),
            BLACK.lighten(0.52),
            BLACK.darken(0.35),
        )),
        stroke: Some(Stroke::new(BLACK.darken(0.65), 1.2)),
    });
    // Filo de la cresta hacia la luz.
    let lit_side = if vx * lx + vy * ly >= 0.0 { 1.0 } else { -1.0 };
    out.push(Shape::Path {
        cmds: vec![
            PathCmd::Move(p(35.0, 0.0)),
            PathCmd::Cubic(
                p(27.0, 5.0 * lit_side),
                p(16.0, 7.8 * lit_side),
                p(4.0, 7.8 * lit_side),
            ),
        ],
        fill: None,
        stroke: Some(Stroke::new(Color::rgba(255, 255, 255, 110), 1.6)),
    });
    // Cúpula central y línea blanca grabada sobre la cresta hasta la punta.
    out.extend(cylinder(theme, c, 6.5, BLACK.lighten(0.16)));
    out.push(indicator(c, 2.0, 36.0, angle, WHITE_LINE, 3.4));
    out.push(specular_arc(theme, c, 32.5, 2.6));
}

fn knurled_alu(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 56.0);
    out.extend(tick_ring(theme, c, 44.0, 5));
    out.push(contact_shadow(theme, c, 40.0, 36.0));
    // Anillo moleteado oscuro.
    out.push(Shape::Circle {
        center: c,
        radius: 36.0,
        fill: Some(Paint::Textured(Texture::Knurl {
            base: BLACK.lighten(0.06),
            pitch: 3.4,
        })),
        stroke: Some(Stroke::new(BLACK.darken(0.6), 1.4)),
    });
    out.push(specular_arc(theme, c, 34.5, 3.2));
    // Tapa de aluminio cepillado con marca fina.
    out.extend(brushed_disc(theme, c, 26.0, ALU));
    out.push(indicator(c, 6.0, 23.0, angle, Color::rgb(30, 30, 34), 2.6));
    out.push(Shape::Circle {
        center: c,
        radius: 3.2,
        fill: Some(Paint::solid(ALU.darken(0.35))),
        stroke: None,
    });
}

fn skirted(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 58.0);
    out.push(contact_shadow(theme, c, 46.0, 42.0));
    // Falda de aluminio que gira con el knob; índice fijo arriba.
    out.extend(brushed_disc(theme, c, 46.0, ALU.darken(0.06)));
    for n in 0..=10 {
        let a = angle - 135.0 + n as f32 * 27.0;
        let p = Point::polar(c, 38.5, a);
        out.push(Shape::Text {
            pos: Point::new(p.x, p.y + 4.0),
            content: n.to_string(),
            size: 11.0,
            color: Color::rgb(38, 38, 42),
            anchor: crate::display::Anchor::Middle,
            bold: true,
            letter_spacing: 0.0,
        });
        out.push(Shape::Line {
            from: Point::polar(c, 43.5, a),
            to: Point::polar(c, 45.5, a),
            stroke: Stroke::new(Color::rgb(38, 38, 42), 1.6),
        });
    }
    // Índice fijo del panel.
    out.push(Shape::Path {
        cmds: vec![
            PathCmd::Move(Point::new(c.x - 5.0, c.y - 52.0)),
            PathCmd::Line(Point::new(c.x + 5.0, c.y - 52.0)),
            PathCmd::Line(Point::new(c.x, c.y - 45.0)),
            PathCmd::Close,
        ],
        fill: Some(Paint::solid(theme.accent)),
        stroke: None,
    });
    // Cuerpo moleteado y tapa.
    out.push(Shape::Circle {
        center: c,
        radius: 29.0,
        fill: Some(Paint::Textured(Texture::Knurl {
            base: BLACK.lighten(0.1),
            pitch: 2.8,
        })),
        stroke: Some(Stroke::new(BLACK.darken(0.6), 1.3)),
    });
    out.push(specular_arc(theme, c, 27.5, 2.8));
    out.extend(brushed_disc(theme, c, 19.0, ALU));
    out.push(indicator(c, 4.0, 16.5, angle, Color::rgb(30, 30, 34), 2.2));
}

fn star(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 64.0);
    out.extend(tick_ring(theme, c, 56.0, 5));
    out.push(contact_shadow(theme, c, 52.0, 47.0));
    // Base circular con punto de índice.
    out.extend(cylinder(theme, c, 47.0, BAKELITE.darken(0.15)));
    let dot = Point::polar(c, 41.0, angle);
    out.push(Shape::Circle {
        center: dot,
        radius: 3.0,
        fill: Some(Paint::solid(WHITE_LINE)),
        stroke: None,
    });
    // Cuerpo estrellado de 7 lóbulos que gira con el valor.
    let mut cmds = Vec::new();
    for i in 0..=140 {
        let t = i as f32 / 140.0 * 360.0;
        let r = 40.0 + 6.5 * (7.0 * t.to_radians()).cos();
        let p = Point::polar(c, r, angle + t);
        cmds.push(if i == 0 {
            PathCmd::Move(p)
        } else {
            PathCmd::Line(p)
        });
    }
    cmds.push(PathCmd::Close);
    let (lx, ly) = theme.light.direction();
    out.push(Shape::Path {
        cmds,
        fill: Some(Paint::lit(
            c,
            46.0,
            (lx, ly),
            BAKELITE.lighten(0.45),
            BAKELITE.darken(0.45),
        )),
        stroke: Some(Stroke::new(BAKELITE.darken(0.65), 1.4)),
    });
    out.extend(cylinder(theme, c, 17.0, BAKELITE.lighten(0.1)));
    out.push(indicator(c, 10.0, 42.0, angle, WHITE_LINE, 4.0));
    out.push(specular_arc(theme, c, 43.0, 3.4));
}

fn mini(theme: &Theme, cell: Rect, angle: f32, color: Color, out: &mut Vec<Shape>) {
    let c = center_of(cell, 42.0);
    out.extend(tick_ring(theme, c, 30.0, 10));
    out.push(contact_shadow(theme, c, 27.0, 24.0));
    out.push(Shape::Circle {
        center: c,
        radius: 24.0,
        fill: Some(Paint::Textured(Texture::Knurl {
            base: BLACK.lighten(0.14),
            pitch: 3.0,
        })),
        stroke: Some(Stroke::new(BLACK.darken(0.6), 1.2)),
    });
    out.push(specular_arc(theme, c, 22.5, 2.4));
    // Cap de color con luz del tema.
    let (lx, ly) = theme.light.direction();
    out.push(Shape::Circle {
        center: c,
        radius: 15.0,
        fill: Some(Paint::lit(
            c,
            15.0,
            (lx, ly),
            color.lighten(0.4),
            color.darken(0.35),
        )),
        stroke: Some(Stroke::new(color.darken(0.55), 1.0)),
    });
    out.push(indicator(c, 3.0, 13.0, angle, WHITE_LINE, 2.6));
}
