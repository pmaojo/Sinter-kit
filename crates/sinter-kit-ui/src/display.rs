//! Display list vectorial común: lo que los modelos emiten y cada renderer
//! (SVG hoy, wgpu/canvas después) interpreta. Sin estado, sin assets.

use crate::color::Color;

/// Punto en coordenadas de panel (origen arriba-izquierda, y hacia abajo).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    #[must_use]
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    /// Punto polar alrededor de un centro; ángulo en grados, 0 = arriba,
    /// positivo en sentido horario (convención de knob).
    #[must_use]
    pub fn polar(center: Point, radius: f32, angle_deg: f32) -> Point {
        let a = angle_deg.to_radians();
        Point::new(center.x + radius * a.sin(), center.y - radius * a.cos())
    }
}

/// Rectángulo de layout/dibujo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    #[must_use]
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    #[must_use]
    pub fn center(&self) -> Point {
        Point::new(self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
    #[must_use]
    pub fn inset(&self, d: f32) -> Rect {
        Rect::new(self.x + d, self.y + d, self.w - 2.0 * d, self.h - 2.0 * d)
    }
}

/// Parada de gradiente: posición 0..=1 y color.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stop {
    pub at: f32,
    pub color: Color,
}

impl Stop {
    #[must_use]
    pub fn new(at: f32, color: Color) -> Self {
        Self { at, color }
    }
}

/// Textura procedural que el renderer genera; nunca un bitmap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Texture {
    /// Moleteado: rombos de agarre.
    Knurl { base: Color, pitch: f32 },
    /// Estrías horizontales (cap de fader).
    Ribbed { base: Color, pitch: f32 },
    /// Aluminio cepillado concéntrico.
    Brushed { base: Color },
    /// Papel envejecido (cara VU): grano fino.
    Paper { base: Color },
}

/// Relleno de una forma.
#[derive(Debug, Clone, PartialEq)]
pub enum Paint {
    Solid(Color),
    Linear {
        from: Point,
        to: Point,
        stops: Vec<Stop>,
    },
    Radial {
        center: Point,
        radius: f32,
        stops: Vec<Stop>,
    },
    Textured(Texture),
}

impl Paint {
    #[must_use]
    pub fn solid(c: Color) -> Paint {
        Paint::Solid(c)
    }
    /// Gradiente lineal entre dos colores a lo largo de la luz del tema.
    #[must_use]
    pub fn lit(center: Point, radius: f32, light_dir: (f32, f32), hi: Color, lo: Color) -> Paint {
        Paint::Linear {
            from: Point::new(
                center.x + light_dir.0 * radius,
                center.y + light_dir.1 * radius,
            ),
            to: Point::new(
                center.x - light_dir.0 * radius,
                center.y - light_dir.1 * radius,
            ),
            stops: vec![
                Stop::new(0.0, hi),
                Stop::new(0.55, hi.mix(lo, 0.55)),
                Stop::new(1.0, lo),
            ],
        }
    }
}

/// Trazo de una forma.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stroke {
    pub color: Color,
    pub width: f32,
}

impl Stroke {
    #[must_use]
    pub fn new(color: Color, width: f32) -> Self {
        Self { color, width }
    }
}

/// Comando de path.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathCmd {
    Move(Point),
    Line(Point),
    Quad(Point, Point),
    Cubic(Point, Point, Point),
    Close,
}

/// Alineación horizontal de texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    Start,
    Middle,
    End,
}

/// Primitiva de dibujo.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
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
        color: Color,
        anchor: Anchor,
        bold: bool,
        letter_spacing: f32,
    },
    /// Sombra de contacto: elipse difuminada bajo el componente.
    Shadow {
        center: Point,
        rx: f32,
        ry: f32,
        alpha: f32,
    },
    /// Grupo con recorte a un rectángulo redondeado (cara VU, ranuras).
    Clip {
        rect: Rect,
        radius: f32,
        shapes: Vec<Shape>,
    },
    /// Capa cacheable: la estática se rasteriza una vez (fondo, serigrafía);
    /// la dinámica se repinta solo cuando su contenido cambia (un control).
    Layer {
        id: String,
        dynamic: bool,
        shapes: Vec<Shape>,
    },
}

/// Lista de dibujo completa de un panel o componente.
#[derive(Debug, Clone, PartialEq)]
pub struct DisplayList {
    pub width: f32,
    pub height: f32,
    pub shapes: Vec<Shape>,
}

impl DisplayList {
    #[must_use]
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width,
            height,
            shapes: Vec::new(),
        }
    }
    pub fn push(&mut self, shape: Shape) {
        self.shapes.push(shape);
    }
    pub fn extend(&mut self, shapes: impl IntoIterator<Item = Shape>) {
        self.shapes.extend(shapes);
    }
}

/// Arco como path poligonal (los renderers sin arco nativo lo agradecen).
#[must_use]
pub fn arc_path(center: Point, radius: f32, from_deg: f32, to_deg: f32) -> Vec<PathCmd> {
    let steps = ((to_deg - from_deg).abs() / 4.0).ceil().max(2.0) as usize;
    let mut cmds = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let a = from_deg + (to_deg - from_deg) * i as f32 / steps as f32;
        let p = Point::polar(center, radius, a);
        cmds.push(if i == 0 {
            PathCmd::Move(p)
        } else {
            PathCmd::Line(p)
        });
    }
    cmds
}

/// Sector anular cerrado (escala graduada, zona roja del VU).
#[must_use]
pub fn ring_sector(
    center: Point,
    r_inner: f32,
    r_outer: f32,
    from_deg: f32,
    to_deg: f32,
) -> Vec<PathCmd> {
    let mut cmds = arc_path(center, r_outer, from_deg, to_deg);
    let inner = arc_path(center, r_inner, to_deg, from_deg);
    cmds.extend(inner);
    cmds.push(PathCmd::Close);
    cmds
}
