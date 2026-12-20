//! Qué se está arrastrando en un editor (gesto en curso).

/// Qué se está arrastrando en un editor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum EditorDrag {
    MoveNote {
        idx: usize,
        grab_offset: f32,
    },
    ResizeNote {
        idx: usize,
    },
    MoveClip {
        track: usize,
        clip: usize,
        grab_offset: f32,
    },
    ResizeClip {
        track: usize,
        clip: usize,
    },
    SelectWave {
        anchor_secs: f32,
    },
    TrimStart,
    TrimEnd,
    StripKnob {
        control: crate::mixer::StripControl,
        start_y: f32,
        start_value: f32,
    },
    StripFader,
    EnvNode(crate::envelope::EnvNode),
    EqBand(usize),
    TransportBpm {
        start_y: f32,
        start_bpm: f64,
    },
    /// Cable fantasma del patchbay siguiendo al puntero.
    PatchGhost,
    /// Cuerpo de cable agarrado (selección / arrancar).
    PatchCable {
        idx: usize,
    },
    /// Arrastre genérico de aplicación (browser/device/número).
    App {
        start_x: f32,
        start_y: f32,
        start_value: f64,
    },
    /// Breakpoint de automatización arrastrado.
    AppPoint(usize),
    /// Tirador de curva de automatización arrastrado.
    AppCurve(usize),
    /// Tallo del lane de velocidad pintado.
    VelocityNote {
        idx: usize,
    },
    /// Cabezal del scrubber arrastrado.
    Scrub {
        start_x: f32,
    },
    /// Macro del rack arrastrado en vertical.
    RackMacro {
        idx: usize,
        start_y: f32,
        start_value: f32,
    },
    /// Tarjeta de estantería en arrastre.
    ShelfDrag,
    /// Fader de la mesa arrastrado.
    MixerFader {
        idx: usize,
    },
}
