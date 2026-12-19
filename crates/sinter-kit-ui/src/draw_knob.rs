//! Modelos de knob dibujados desde cero como vector, luz fija del tema.
//! Moleteado y cepillado se dibujan con geometría fina de bajo contraste
//! (dientes radiales, cuñas cónicas, anillos), no con textura punteada.

use crate::color::Color;
use crate::component::{Component, KnobModel};
use crate::display::{arc_path, Anchor, Paint, PathCmd, Point, Rect, Shape, Stop, Stroke};
use crate::draw_chicken::chicken_head;
use crate::draw_knob_star::{mini, star};
use crate::draw_util::{contact_shadow, label, tick_ring};
use crate::theme::Theme;

pub(crate) const BLACK: Color = Color::rgb(30, 29, 31);
pub(crate) const BAKELITE: Color = Color::rgb(38, 32, 30);
pub(crate) const ALU: Color = Color::rgb(172, 175, 180);
pub(crate) const WHITE_LINE: Color = Color::rgb(245, 242, 235);
pub(crate) const INK: Color = Color::rgb(34, 34, 38);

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
        KnobModel::FacetedSkirt => {
            crate::draw_knob_catalog::faceted_skirt(theme, cell, angle, &mut shapes)
        }
        KnobModel::FacetedAluTop => {
            crate::draw_knob_catalog::faceted_alu_top(theme, cell, angle, &mut shapes)
        }
        KnobModel::WedgePointer => {
            crate::draw_knob_catalog::wedge_pointer(theme, cell, angle, &mut shapes)
        }
        KnobModel::FineRibbed => {
            crate::draw_knob_catalog::fine_ribbed(theme, cell, angle, &mut shapes)
        }
        KnobModel::ConicalSkirtAlu => {
            crate::draw_knob_pedal::conical_skirt_alu(theme, cell, angle, &mut shapes)
        }
        KnobModel::Winged => crate::draw_knob_pedal::winged(theme, cell, angle, &mut shapes),
        KnobModel::RibbedSilverTop => {
            crate::draw_knob_pedal::ribbed_silver_top(theme, cell, angle, &mut shapes)
        }
        KnobModel::ChromeSkirt => {
            crate::draw_knob_metal::chrome_skirt(theme, cell, angle, &mut shapes)
        }
        KnobModel::SmoothMatte => {
            crate::draw_knob_metal::smooth_matte(theme, cell, angle, &mut shapes)
        }
        KnobModel::SolidAlu => crate::draw_knob_metal::solid_alu(theme, cell, angle, &mut shapes),
        KnobModel::AluSkirtTriangle => {
            crate::draw_knob_metal::alu_skirt_triangle(theme, cell, angle, &mut shapes)
        }
        KnobModel::KnurledMetalSlot => {
            crate::draw_knob_metal::knurled_metal_slot(theme, cell, angle, &mut shapes)
        }
        KnobModel::BoneFaceted => {
            crate::draw_knob_metal::bone_faceted(theme, cell, angle, &mut shapes)
        }
    }
    shapes.push(label(theme, cell, &comp.label));
    shapes
}

pub(crate) fn center_of(cell: Rect, dy: f32) -> Point {
    Point::new(cell.center().x, cell.y + dy)
}

pub(crate) fn indicator(
    center: Point,
    r0: f32,
    r1: f32,
    angle: f32,
    color: Color,
    width: f32,
) -> Shape {
    Shape::Line {
        from: Point::polar(center, r0, angle),
        to: Point::polar(center, r1, angle),
        stroke: Stroke::new(color, width),
    }
}

/// Arco especular contenido (el de draw_util es demasiado ancho/brillante).
pub(crate) fn sheen(theme: &Theme, c: Point, r: f32, alpha: u8, width: f32) -> Shape {
    let mid = theme.light.angle_deg + 90.0;
    Shape::Path {
        cmds: arc_path(c, r, mid - 48.0, mid + 48.0),
        fill: None,
        stroke: Some(Stroke::new(Color::rgba(255, 255, 255, alpha), width)),
    }
}

/// Disco de aluminio torneado: reflejo cónico en dos lóbulos opuestos
/// orientados por la luz (fijos en el panel) + anillos de cepillado.
pub(crate) fn alu_disc(theme: &Theme, c: Point, r: f32, base: Color) -> Vec<Shape> {
    let mut out = vec![
        Shape::Circle {
            center: Point::new(c.x, c.y + 1.6),
            radius: r,
            fill: Some(Paint::solid(base.darken(0.52))),
            stroke: None,
        },
        Shape::Circle {
            center: c,
            radius: r,
            fill: Some(Paint::Radial {
                center: c,
                radius: r,
                stops: vec![
                    Stop::new(0.0, base.darken(0.03)),
                    Stop::new(0.72, base),
                    Stop::new(1.0, base.darken(0.20)),
                ],
            }),
            stroke: None,
        },
    ];
    let mid = theme.light.angle_deg + 90.0;
    for i in 0..36 {
        let a0 = i as f32 * 10.0;
        let d = ((a0 + 5.0 - mid).to_radians()).cos().abs();
        let color = if d > 0.45 {
            Color::rgba(255, 255, 255, (88.0 * d.powi(3)) as u8)
        } else {
            Color::rgba(18, 20, 26, (54.0 * (1.0 - d * 2.0).max(0.0)) as u8)
        };
        let mut cmds = vec![PathCmd::Move(c)];
        cmds.extend(arc_path(c, r - 0.8, a0, a0 + 10.5));
        cmds.push(PathCmd::Close);
        out.push(Shape::Path {
            cmds,
            fill: Some(Paint::solid(color)),
            stroke: None,
        });
    }
    let mut ring = r - 2.2;
    while ring > 3.0 {
        out.push(Shape::Circle {
            center: c,
            radius: ring,
            fill: None,
            stroke: Some(Stroke::new(Color::rgba(30, 32, 38, 13), 0.6)),
        });
        ring -= 2.3;
    }
    out.push(Shape::Circle {
        center: c,
        radius: r - 0.8,
        fill: None,
        stroke: Some(Stroke::new(Color::rgba(255, 255, 255, 52), 0.9)),
    });
    out.push(Shape::Circle {
        center: c,
        radius: r,
        fill: None,
        stroke: Some(Stroke::new(base.darken(0.55), 1.1)),
    });
    out
}

/// Cuerpo con moleteado fino: dientes radiales de bajo contraste cuya
/// luz sigue al tema, cara superior mate y pared inferior.
pub(crate) fn knurled_body(theme: &Theme, c: Point, r: f32, base: Color) -> Vec<Shape> {
    let (lx, ly) = theme.light.direction();
    let mut out = vec![
        Shape::Circle {
            center: Point::new(c.x, c.y + 2.2),
            radius: r,
            fill: Some(Paint::solid(base.darken(0.58))),
            stroke: None,
        },
        Shape::Circle {
            center: c,
            radius: r,
            fill: Some(Paint::lit(
                c,
                r,
                (lx, ly),
                base.lighten(0.20),
                base.darken(0.42),
            )),
            stroke: Some(Stroke::new(base.darken(0.62), 1.1)),
        },
    ];
    let mid = theme.light.angle_deg + 90.0;
    let teeth = (r * 3.1) as usize;
    for i in 0..teeth {
        let a = i as f32 * 360.0 / teeth as f32;
        let facing = 0.5 + 0.5 * (a - mid).to_radians().cos();
        let color = if i % 2 == 0 {
            Color::rgba(255, 255, 255, (6.0 + 17.0 * facing) as u8)
        } else {
            Color::rgba(0, 0, 0, (15.0 + 22.0 * (1.0 - facing)) as u8)
        };
        out.push(Shape::Line {
            from: Point::polar(c, r - 5.0, a),
            to: Point::polar(c, r - 0.7, a),
            stroke: Stroke::new(color, 1.15),
        });
    }
    out.push(Shape::Circle {
        center: c,
        radius: r - 5.2,
        fill: Some(Paint::lit(
            c,
            r,
            (lx, ly),
            base.lighten(0.13),
            base.darken(0.34),
        )),
        stroke: Some(Stroke::new(base.darken(0.5), 0.8)),
    });
    out.push(sheen(theme, c, r - 1.6, 58, 1.5));
    out
}

fn knurled_alu(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 56.0);
    out.extend(tick_ring(theme, c, 44.0, 5));
    out.push(contact_shadow(theme, c, 40.0, 36.0));
    out.extend(knurled_body(theme, c, 36.0, ALU.darken(0.34)));
    out.extend(alu_disc(theme, c, 25.5, ALU.darken(0.13)));
    out.push(indicator(c, 5.0, 21.5, angle, INK, 2.2));
    out.push(Shape::Circle {
        center: c,
        radius: 2.6,
        fill: Some(Paint::solid(ALU.darken(0.38))),
        stroke: Some(Stroke::new(ALU.darken(0.55), 0.7)),
    });
}

fn skirted(theme: &Theme, cell: Rect, angle: f32, out: &mut Vec<Shape>) {
    let c = center_of(cell, 58.0);
    out.push(contact_shadow(theme, c, 46.0, 42.0));
    // Falda de aluminio cepillado que gira; números siempre derechos
    // (solo se mueve su posición), grabados con luz inferior.
    out.extend(alu_disc(theme, c, 46.0, ALU.darken(0.10)));
    for n in 0..=20 {
        let a = angle + 135.0 - n as f32 * 13.5;
        let major = n % 2 == 0;
        out.push(Shape::Line {
            from: Point::polar(c, if major { 42.0 } else { 43.4 }, a),
            to: Point::polar(c, 45.2, a),
            stroke: Stroke::new(
                INK.with_alpha(if major { 220 } else { 130 }),
                if major { 1.5 } else { 1.0 },
            ),
        });
        if major {
            let p = Point::polar(c, 37.0, a);
            for (dy, color) in [(4.3, Color::rgba(255, 255, 255, 105)), (3.6, INK)] {
                out.push(Shape::Text {
                    pos: Point::new(p.x, p.y + dy),
                    content: (n / 2).to_string(),
                    size: 10.0,
                    color,
                    anchor: Anchor::Middle,
                    bold: true,
                    letter_spacing: 0.0,
                });
            }
        }
    }
    // Índice fijo del panel: triángulo con contorno y línea de lectura.
    out.push(Shape::Path {
        cmds: vec![
            PathCmd::Move(Point::new(c.x - 5.5, c.y - 54.0)),
            PathCmd::Line(Point::new(c.x + 5.5, c.y - 54.0)),
            PathCmd::Line(Point::new(c.x, c.y - 45.5)),
            PathCmd::Close,
        ],
        fill: Some(Paint::solid(theme.accent)),
        stroke: Some(Stroke::new(theme.accent.darken(0.55), 1.0)),
    });
    out.extend(knurled_body(theme, c, 29.0, BLACK));
    out.extend(alu_disc(theme, c, 18.5, ALU.darken(0.11)));
    out.push(indicator(c, 3.5, 15.5, angle, INK, 2.0));
}
