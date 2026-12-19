//! Display list → plan de comandos Canvas2D. Puro y testeable en nativo:
//! el ejecutor WASM solo interpreta este plan, sin lógica propia.

use sinter_kit_ui::display::{DisplayList, Paint, PathCmd, Point, Rect, Shape, Stroke};
use sinter_kit_ui::fingerprint::fingerprint;

/// Comando de dibujo para Canvas2D, en coordenadas de panel.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Path {
        cmds: Vec<PathCmd>,
        fill: Option<Paint>,
        stroke: Option<Stroke>,
    },
    Circle {
        center: Point,
        radius: f32,
        fill: Option<Paint>,
        stroke: Option<Stroke>,
    },
    Ellipse {
        center: Point,
        rx: f32,
        ry: f32,
        fill: Option<Paint>,
        stroke: Option<Stroke>,
    },
    Rect {
        rect: Rect,
        radius: f32,
        fill: Option<Paint>,
        stroke: Option<Stroke>,
    },
    Line {
        from: Point,
        to: Point,
        stroke: Stroke,
    },
    Text {
        pos: Point,
        content: String,
        size: f32,
        color: sinter_kit_ui::color::Color,
        anchor: sinter_kit_ui::display::Anchor,
        bold: bool,
        letter_spacing: f32,
    },
    Shadow {
        center: Point,
        rx: f32,
        ry: f32,
        alpha: f32,
    },
    ClipPush {
        rect: Rect,
        radius: f32,
    },
    ClipPop,
    /// Inicio de capa; la estática se cachea en canvas offscreen por huella.
    LayerStart {
        id: String,
        dynamic: bool,
        hash: u64,
    },
    LayerEnd,
}

fn push_shape(out: &mut Vec<Command>, shape: &Shape) {
    match shape {
        Shape::Path { cmds, fill, stroke } => out.push(Command::Path {
            cmds: cmds.clone(),
            fill: fill.clone(),
            stroke: *stroke,
        }),
        Shape::Circle {
            center,
            radius,
            fill,
            stroke,
        } => out.push(Command::Circle {
            center: *center,
            radius: *radius,
            fill: fill.clone(),
            stroke: *stroke,
        }),
        Shape::Ellipse {
            center,
            rx,
            ry,
            fill,
            stroke,
        } => out.push(Command::Ellipse {
            center: *center,
            rx: *rx,
            ry: *ry,
            fill: fill.clone(),
            stroke: *stroke,
        }),
        Shape::Rect {
            rect,
            radius,
            fill,
            stroke,
        } => out.push(Command::Rect {
            rect: *rect,
            radius: *radius,
            fill: fill.clone(),
            stroke: *stroke,
        }),
        Shape::Line { from, to, stroke } => out.push(Command::Line {
            from: *from,
            to: *to,
            stroke: *stroke,
        }),
        Shape::Text {
            pos,
            content,
            size,
            color,
            anchor,
            bold,
            letter_spacing,
        } => out.push(Command::Text {
            pos: *pos,
            content: content.clone(),
            size: *size,
            color: *color,
            anchor: *anchor,
            bold: *bold,
            letter_spacing: *letter_spacing,
        }),
        Shape::Shadow {
            center,
            rx,
            ry,
            alpha,
        } => out.push(Command::Shadow {
            center: *center,
            rx: *rx,
            ry: *ry,
            alpha: *alpha,
        }),
        Shape::Clip {
            rect,
            radius,
            shapes,
        } => {
            out.push(Command::ClipPush {
                rect: *rect,
                radius: *radius,
            });
            for s in shapes {
                push_shape(out, s);
            }
            out.push(Command::ClipPop);
        }
        Shape::Layer {
            id,
            dynamic,
            shapes,
        } => {
            out.push(Command::LayerStart {
                id: id.clone(),
                dynamic: *dynamic,
                hash: fingerprint(shapes),
            });
            for s in shapes {
                push_shape(out, s);
            }
            out.push(Command::LayerEnd);
        }
    }
}

/// Plan completo de la display list, en orden de pintado.
#[must_use]
pub fn plan(dl: &DisplayList) -> Vec<Command> {
    let mut out = Vec::new();
    for shape in &dl.shapes {
        push_shape(&mut out, shape);
    }
    out
}

/// Conteo de comandos de dibujo (sin marcadores de capa/recorte):
/// debe igualar el censo de la display list (paridad SVG/wgpu/canvas).
#[must_use]
pub fn drawable_count(commands: &[Command]) -> usize {
    commands
        .iter()
        .filter(|c| {
            !matches!(
                c,
                Command::ClipPush { .. }
                    | Command::ClipPop
                    | Command::LayerStart { .. }
                    | Command::LayerEnd
            )
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use sinter_kit_ui::component::{Component, ComponentKind, KnobModel};
    use sinter_kit_ui::draw_panel::draw_panel;
    use sinter_kit_ui::fingerprint::census;
    use sinter_kit_ui::panel::Panel;
    use sinter_kit_ui::svg::render_svg;
    use sinter_kit_ui::theme::Theme;

    #[test]
    fn plan_matches_display_list_census_and_svg() {
        let mut p = Panel::new("SINTER KIT");
        p.rows.push(vec![
            Component::new("k", ComponentKind::Knob(KnobModel::Skirted)),
            Component::new("vu", ComponentKind::VuTwin),
        ]);
        let theme = Theme::classic_hardware();
        let dl = draw_panel(&p, &theme);
        let commands = plan(&dl);
        assert_eq!(drawable_count(&commands), census(&dl).total());
        // El SVG de la misma lista contiene los textos del plan.
        let svg = render_svg(&dl, &theme.font_family);
        for cmd in &commands {
            if let Command::Text { content, .. } = cmd {
                assert!(svg.contains(content.as_str()), "falta {content} en SVG");
            }
        }
        // Una capa estática con huella estable entre frames idénticos.
        let hashes: Vec<u64> = commands
            .iter()
            .filter_map(|c| match c {
                Command::LayerStart { hash, .. } => Some(*hash),
                _ => None,
            })
            .collect();
        let again = plan(&draw_panel(&p, &theme));
        let hashes2: Vec<u64> = again
            .iter()
            .filter_map(|c| match c {
                Command::LayerStart { hash, .. } => Some(*hash),
                _ => None,
            })
            .collect();
        assert_eq!(hashes, hashes2);
        assert_eq!(hashes.len(), 3);
    }
}
